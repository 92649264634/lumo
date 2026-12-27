<script lang="ts">
  import { listen } from '@tauri-apps/api/event';
  import { onMount, tick } from 'svelte';
  import SearchInput from './lib/components/SearchInput.svelte';
  import ResultList from './lib/components/ResultList.svelte';
  import ActionPanel from './lib/components/ActionPanel.svelte';
  import ItemDetail from './lib/components/ItemDetail.svelte';
  import { actionsForItem } from './lib/search';
  import { api, errorText } from './lib/services/ipc';
  import { logFrontend } from './lib/services/frontendLog';
  import { settingsStore } from './lib/stores/settingsStore.svelte.js';
  import { themeStore } from './lib/stores/theme.svelte.js';
  import { t } from './lib/i18n/index.svelte.js';
  import type { ClipboardChangedEvent, ClipboardStats, SearchOutcome } from './lib/bindings';
  import type { ResultItem, ResultSection } from './lib/types';

  let { mode = 'quicklinks' }: { mode?: 'quicklinks' | 'clipboard' } = $props();

  import { IS_MAC } from './lib/platform';
  import { rowIndexFromKey } from './lib/rowShortcuts';
  const isMac = IS_MAC;
  const isClipboard = $derived(mode === 'clipboard');
  const searchScope = $derived<'quicklinks' | 'clipboard'>(
    mode === 'clipboard' ? 'clipboard' : 'quicklinks',
  );

  const HEADER_H = 56;
  const BORDER_H = 2;
  const SECTION_HEADER_H = 24;
  const LIST_PAD_H = 16;
  const NO_RESULTS_H = 112;
  const FILTER_H = 40;
  const TOAST_MS = 1800;
  const HINT_FLAG = 'lumo.hint.tabActions';

  type ClipboardKindFilter = 'all' | 'text' | 'image';

  let query = $state('');
  let selected = $state(0);
  let viewMode = $state<'list' | 'actions'>('list');
  let actionIndex = $state(0);
  let toast = $state<string | null>(null);
  interface PreviewState {
    item: ResultItem;
    imageUrl: string | null;
    loading: boolean;
  }
  let preview = $state<PreviewState | null>(null);
  let inputEl = $state<HTMLInputElement | null>(null);
  let toastTimer: ReturnType<typeof setTimeout> | null = null;
  let refreshTick = $state(0);
  let markedIds = $state<number[]>([]);
  let clipboardKind = $state<ClipboardKindFilter>('all');
  let clipboardStats = $state<ClipboardStats | null>(null);

  const CLIPBOARD_KIND_OPTIONS = $derived([
    { value: 'all' as ClipboardKindFilter, label: t('clipboardFilter.all') },
    { value: 'text' as ClipboardKindFilter, label: t('clipboardFilter.text') },
    { value: 'image' as ClipboardKindFilter, label: t('clipboardFilter.image') },
  ]);

  const appearance = $derived(
    settingsStore.settings?.appearance ?? {
      windowOpacity: 100,
      density: 'balanced',
      customRowHeight: 42,
      customIconSize: 26,
      customFontSize: 13,
      customTwoLine: false,
      reduceMotion: false,
    },
  );
  const alfredTheme = $derived(themeStore.state?.active.themeId === 'builtin:alfred');
  const densityStyle = $derived.by(() => {
    switch (appearance.density) {
      case 'compact':
        return { rowHeight: 34, iconSize: 20, fontSize: 12, twoLine: false };
      case 'comfortable':
        return { rowHeight: 50, iconSize: 30, fontSize: 14, twoLine: false };
      case 'custom':
        return {
          rowHeight: appearance.customRowHeight,
          iconSize: appearance.customIconSize,
          fontSize: appearance.customFontSize,
          twoLine: appearance.customTwoLine,
        };
      default:
        // Alfred 主题默认密度：两行（标题 + 路径/说明）、系统字体、更大字号，贴近 Alfred 列表观感
        if (alfredTheme) {
          return { rowHeight: 46, iconSize: 28, fontSize: 16, twoLine: true };
        }
        return { rowHeight: 42, iconSize: 26, fontSize: 13, twoLine: false };
    }
  });
  const rowH = $derived(
    densityStyle.twoLine
      ? Math.max(
          densityStyle.rowHeight,
          alfredTheme && appearance.density === 'balanced' ? 44 : 50,
        )
      : densityStyle.rowHeight,
  );
  const maxListH = $derived((settingsStore.settings?.general.maxRows ?? 10) * rowH + LIST_PAD_H);
  const hideAfterAction = $derived(settingsStore.settings?.general.hideAfterAction ?? true);

  let entering = $state(false);
  let enterTimer: ReturnType<typeof setTimeout> | null = null;
  let quickOutcome = $state<{
    query: string;
    scope: 'quicklinks' | 'clipboard';
    clipboardKind: ClipboardKindFilter;
    outcome: SearchOutcome;
  } | null>(null);

  const activeClipboardKind = $derived<ClipboardKindFilter>(isClipboard ? clipboardKind : 'all');
  const matchedOutcome = $derived(
    quickOutcome &&
      quickOutcome.query === query &&
      quickOutcome.scope === searchScope &&
      quickOutcome.clipboardKind === activeClipboardKind
      ? quickOutcome.outcome
      : null,
  );
  const argInfo = $derived(!isClipboard && matchedOutcome?.mode === 'arg' ? matchedOutcome : null);
  const resultArgPreview = $derived(
    argInfo?.argQuicklink
      ? {
          quicklinkId: argInfo.argQuicklink.id,
          arg: argInfo.argText ?? '',
          previewUrl: argInfo.argPreviewUrl ?? '',
        }
      : null,
  );

  const sections = $derived.by<ResultSection[]>(() => {
    const outcome = matchedOutcome;
    if (!outcome) return [];
    return outcome.sections as ResultSection[];
  });

  const flatItems = $derived(sections.flatMap((section) => section.items));
  const currentItem = $derived<ResultItem | null>(
    flatItems.length === 0 ? null : flatItems[Math.min(selected, flatItems.length - 1)],
  );
  const actions = $derived(currentItem ? actionsForItem(currentItem, isMac, markedIds.length) : []);

  const listContentHeight = $derived.by(() => {
    if (viewMode === 'actions') {
      return Math.min(SECTION_HEADER_H + actions.length * rowH + LIST_PAD_H, maxListH);
    }
    if (sections.length === 0) return NO_RESULTS_H;
    let height = LIST_PAD_H;
    for (const section of sections) {
      if (section.id !== 'launcher') height += SECTION_HEADER_H;
      height += section.items.length * rowH;
    }
    return Math.min(height, maxListH);
  });

  const PREVIEW_HEIGHT = 480;
  const filterH = $derived(isClipboard ? FILTER_H : 0);
  const showDetail = $derived(
    viewMode === 'list' &&
      currentItem !== null &&
      currentItem.type !== 'formatTool' &&
      !preview &&
      !(alfredTheme && !isClipboard),
  );
  function detailHeightFor(item: ResultItem): number {
    if (item.type === 'application') return 54;
    if (item.type === 'clipboard') return item.clip.kind === 'image' ? 110 : 86;
    if (item.type === 'snippet') return 110;
    return 86;
  }
  const detailH = $derived(showDetail && currentItem ? detailHeightFor(currentItem) : 0);
  const windowHeight = $derived(
    preview
      ? PREVIEW_HEIGHT
      : HEADER_H + BORDER_H + filterH + listContentHeight + detailH,
  );

  function filterCount(kind: ClipboardKindFilter): number | null {
    const stats = clipboardStats;
    if (!stats) return null;
    if (kind === 'all') return stats.total;
    if (kind === 'text') return stats.textCount;
    return stats.imageCount;
  }

  const placeholder = $derived(
    argInfo?.argQuicklink
      ? t('launcher.argPlaceholder', { title: argInfo.argQuicklink.title })
      : isClipboard
        ? t('launcher.clipboardPlaceholder')
        : t('launcher.placeholder'),
  );

  // 使用某条历史后，待列表刷新完成把高亮移到该条的新位置
  let pendingFocusClipId: number | null = null;

  function indexOfClipboardItem(outcome: SearchOutcome, id: number): number {
    let index = 0;
    for (const section of outcome.sections as ResultSection[]) {
      for (const item of section.items) {
        if (item.type === 'clipboard' && item.clip.id === id) return index;
        index += 1;
      }
    }
    return -1;
  }

  $effect(() => {
    const q = query;
    const scope = searchScope;
    const kind = activeClipboardKind;
    const maxRows = isClipboard ? null : (settingsStore.settings?.general.maxRows ?? 10);
    void refreshTick;
    void maxRows;
    let cancelled = false;
    api
      .searchItems(q, scope, kind === 'all' ? undefined : kind)
      .then((outcome) => {
        if (cancelled) return;
        quickOutcome = { query: q, scope, clipboardKind: kind, outcome };
        if (pendingFocusClipId !== null) {
          const index = indexOfClipboardItem(outcome, pendingFocusClipId);
          if (index >= 0) selected = index;
          pendingFocusClipId = null;
        }
      })
      .catch((err) => {
        if (!cancelled) {
          console.error('search_items failed', err);
          logFrontend('error', `search_items failed: ${errorText(err)}`);
        }
      });
    return () => {
      cancelled = true;
    };
  });

  $effect(() => {
    void api.setLauncherHeight(windowHeight).catch(() => {});
  });

  $effect(() => {
    if (!isClipboard) return;
    void refreshTick;
    api
      .clipboardStats()
      .then((value) => (clipboardStats = value))
      .catch((err) => logFrontend('warn', `clipboard_stats failed: ${errorText(err)}`));
  });

  // 结果数量变化后收紧选中索引，避免列表变短后没有高亮项
  $effect(() => {
    const length = flatItems.length;
    if (length === 0) {
      if (selected !== 0) selected = 0;
    } else if (selected >= length) {
      selected = length - 1;
    }
  });

  $effect(() => {
    const length = actions.length;
    if (length === 0) {
      if (actionIndex !== 0) actionIndex = 0;
    } else if (actionIndex >= length) {
      actionIndex = length - 1;
    }
  });

  $effect(() => {
    void selected;
    void actionIndex;
    void viewMode;
    const row = document.querySelector<HTMLElement>('.list .row.selected');
    row?.scrollIntoView({ block: 'nearest' });
  });

  function focusInput() {
    void tick().then(() => inputEl?.focus());
  }

  function showToast(message: string) {
    toast = message;
    if (toastTimer) clearTimeout(toastTimer);
    toastTimer = setTimeout(() => {
      toast = null;
      toastTimer = null;
    }, TOAST_MS);
  }

  function maybeShowHint() {
    try {
      if (localStorage.getItem(HINT_FLAG)) return;
      localStorage.setItem(HINT_FLAG, '1');
    } catch {
      // localStorage 不可用时跳过首次提示
    }
    showToast(t('launcher.hintTabActions'));
  }

  function handleQueryInput() {
    selected = 0;
    viewMode = 'list';
    actionIndex = 0;
    markedIds = [];
  }

  function changeClipboardKind(kind: ClipboardKindFilter) {
    if (clipboardKind === kind) return;
    clipboardKind = kind;
    selected = 0;
    viewMode = 'list';
    actionIndex = 0;
    focusInput();
  }

  function runActionById(id: string) {
    const index = actions.findIndex((action) => action.id === id);
    if (index >= 0) void runAction(index);
  }

  function toggleMark(clipId: number) {
    markedIds = markedIds.includes(clipId)
      ? markedIds.filter((id) => id !== clipId)
      : [...markedIds, clipId];
  }

  async function pasteMerged() {
    const orderedIds = flatItems
      .filter(
        (item): item is Extract<ResultItem, { type: 'clipboard' }> =>
          item.type === 'clipboard' &&
          item.clip.kind === 'text' &&
          markedIds.includes(item.clip.id),
      )
      .map((item) => item.clip.id);
    if (orderedIds.length < 2) return;
    try {
      const result = await api.clipboardPasteMerged(orderedIds);
      markedIds = [];
      if (result.pasted) return; // Rust 已隐藏窗口并完成粘贴
      if (result.permissionGranted) {
        showToast(t('launcher.copied'));
      } else if (import.meta.env.DEV) {
        showToast(t('launcher.copiedNeedPermissionDev'));
      } else {
        showToast(t('launcher.copiedNeedPermission'));
      }
    } catch (err) {
      const detail = errorText(err);
      showToast(t('launcher.pasteFailed', { error: detail }));
      logFrontend('warn', `clipboard paste merged failed: ${detail}`);
    }
  }

  function clampIndex(index: number, length: number): number {
    if (length <= 0) return 0;
    return ((index % length) + length) % length;
  }

  function moveCursor(delta: number) {
    if (viewMode === 'actions') {
      if (actions.length > 0) actionIndex = clampIndex(actionIndex + delta, actions.length);
    } else if (flatItems.length > 0) {
      selected = clampIndex(selected + delta, flatItems.length);
    }
  }

  function toggleActionMode() {
    if (viewMode === 'actions') {
      viewMode = 'list';
      actionIndex = 0;
      return;
    }
    if (!currentItem || actions.length === 0) return;
    viewMode = 'actions';
    actionIndex = 0;
  }

  async function openPreview(item: ResultItem) {
    if (item.type !== 'clipboard') return;
    const clip = item.clip;
    if (clip.kind === 'image') {
      preview = { item, imageUrl: null, loading: true };
      try {
        const url = await api.clipboardGetImage(clip.id);
        if (preview?.item.id === item.id) preview = { item, imageUrl: url, loading: false };
      } catch (err) {
        preview = null;
        const detail = errorText(err);
        showToast(t('launcher.imageLoadFailed', { error: detail }));
        logFrontend('warn', `clipboard image load failed: ${detail}`);
      }
    } else {
      preview = { item, imageUrl: null, loading: false };
    }
  }

  function closePreview() {
    preview = null;
  }

  async function pasteClipboardItem(clipId: number, copyOnly: boolean) {
    try {
      const result = await api.clipboardPaste(clipId, copyOnly ? 'copy' : 'paste');
      if (result.pasted) return; // Rust 已隐藏窗口并完成模拟粘贴
      if (copyOnly || result.permissionGranted) {
        showToast(t('launcher.copied'));
      } else if (import.meta.env.DEV) {
        showToast(t('launcher.copiedNeedPermissionDev'));
      } else {
        showToast(t('launcher.copiedNeedPermission'));
      }
    } catch (err) {
      const detail = errorText(err);
      showToast(t('launcher.pasteFailed', { error: detail }));
      logFrontend('warn', `clipboard paste failed: ${detail}`);
    }
  }

  async function pasteSnippetItem(snippetId: string, copyOnly: boolean) {
    try {
      const result = await api.snippetPaste(snippetId, copyOnly ? 'copy' : 'paste');
      if (result.pasted) return;
      if (copyOnly || result.permissionGranted) {
        showToast(t('launcher.copied'));
      } else if (import.meta.env.DEV) {
        showToast(t('launcher.copiedNeedPermissionDev'));
      } else {
        showToast(t('launcher.copiedNeedPermission'));
      }
      refreshTick++;
    } catch (err) {
      const detail = errorText(err);
      showToast(t('launcher.pasteFailed', { error: detail }));
      logFrontend('warn', `snippet paste failed: ${detail}`);
    }
  }

  async function runCurrent(altKey: boolean) {
    if (!currentItem) return;
    if (currentItem.type === 'formatTool') {
      try {
        await api.openFormatTool(currentItem.tool);
      } catch (err) {
        const detail = errorText(err);
        showToast(t('launcher.runFailed', { error: detail }));
        logFrontend('warn', `format tool open failed (${currentItem.tool}): ${detail}`);
      }
      return;
    }
    if (currentItem.type === 'clipboard') {
      await pasteClipboardItem(currentItem.clip.id, altKey);
      return;
    }
    if (currentItem.type === 'snippet') {
      await pasteSnippetItem(currentItem.snippet.id, altKey);
      return;
    }
    if (currentItem.type === 'application') {
      try {
        await api.openApplication(currentItem.application.id);
        if (hideAfterAction) await api.hideLauncher();
      } catch (err) {
        const detail = errorText(err);
        showToast(t('launcher.runFailed', { error: detail }));
        logFrontend('warn', `application open failed (${currentItem.application.name}): ${detail}`);
      }
      return;
    }
    const quicklink = currentItem.quicklink;
    const directArg = currentItem.arg ?? null;
    try {
      if (directArg) {
        await api.quicklinkExecute(quicklink.id, directArg);
        if (hideAfterAction) await api.hideLauncher();
        return;
      }
      if (argInfo?.argQuicklink?.id === quicklink.id) {
        const arg = (argInfo.argText ?? '').trim();
        if (arg === '') {
          const example = quicklink.alias ?? quicklink.title;
          showToast(t('launcher.argHint', { example: `${example} rust` }));
          return;
        }
        await api.quicklinkExecute(quicklink.id, arg);
        if (hideAfterAction) await api.hideLauncher();
        return;
      }
      if (quicklink.kind === 'search') {
        const example = quicklink.alias ?? quicklink.title;
        showToast(t('launcher.argHint', { example: `${example} rust` }));
        return;
      }
      await api.quicklinkExecute(quicklink.id);
      if (hideAfterAction) await api.hideLauncher();
    } catch (err) {
      const detail = errorText(err);
      showToast(t('launcher.runFailed', { error: detail }));
      logFrontend('warn', `quicklink execute failed (${quicklink.title}): ${detail}`);
    }
  }

  async function runAction(index: number) {
    if (!currentItem) return;
    const action = actions[index];
    if (!action) return;

    if (currentItem.type === 'formatTool') {
      viewMode = 'list';
      actionIndex = 0;
      if (action.id === 'run') await runCurrent(false);
      return;
    }

    if (currentItem.type === 'clipboard') {
      const clip = currentItem.clip;
      viewMode = 'list';
      actionIndex = 0;
      if (action.id === 'paste') {
        await pasteClipboardItem(clip.id, false);
        return;
      }
      if (action.id === 'copy') {
        await pasteClipboardItem(clip.id, true);
        return;
      }
      if (action.id === 'preview') {
        await openPreview(currentItem);
        return;
      }
      if (action.id === 'merge') {
        await pasteMerged();
        return;
      }
      if (action.id === 'pin') {
        try {
          const updated = await api.clipboardTogglePin(clip.id);
          refreshTick++;
          showToast(updated.pinned ? t('launcher.pinned') : t('launcher.unpinned'));
        } catch (err) {
          const detail = errorText(err);
          showToast(t('launcher.actionFailed', { error: detail }));
          logFrontend('warn', `clipboard pin toggle failed: ${detail}`);
        }
        return;
      }
      if (action.id === 'delete') {
        try {
          await api.clipboardDelete(clip.id);
          markedIds = markedIds.filter((id) => id !== clip.id);
          refreshTick++;
          showToast(t('launcher.clipDeleted'));
        } catch (err) {
          const detail = errorText(err);
          showToast(t('launcher.deleteFailed', { error: detail }));
          logFrontend('warn', `clipboard delete failed: ${detail}`);
        }
        return;
      }
      return;
    }

    if (currentItem.type === 'snippet') {
      const snippet = currentItem.snippet;
      viewMode = 'list';
      actionIndex = 0;
      if (action.id === 'paste') {
        await pasteSnippetItem(snippet.id, false);
        return;
      }
      if (action.id === 'copy') {
        await pasteSnippetItem(snippet.id, true);
        return;
      }
      if (action.id === 'edit') {
        await openSettings('snippets');
        return;
      }
      if (action.id === 'delete') {
        try {
          await api.snippetDelete(snippet.id);
          refreshTick++;
          showToast(t('launcher.deleted', { title: snippet.title }));
        } catch (err) {
          const detail = errorText(err);
          showToast(t('launcher.deleteFailed', { error: detail }));
          logFrontend('warn', `snippet delete failed: ${snippet.title}: ${detail}`);
        }
        return;
      }
      return;
    }

    if (currentItem.type === 'application') {
      const application = currentItem.application;
      viewMode = 'list';
      actionIndex = 0;
      if (action.id === 'run') {
        await runCurrent(false);
        return;
      }
      if (action.id === 'reveal') {
        try {
          await api.revealApplication(application.id);
          if (hideAfterAction) await api.hideLauncher();
        } catch (err) {
          const detail = errorText(err);
          showToast(t('launcher.actionFailed', { error: detail }));
          logFrontend('warn', `application reveal failed (${application.name}): ${detail}`);
        }
        return;
      }
      if (action.id === 'copy-path') {
        try {
          await api.copyApplicationPath(application.id);
          showToast(t('launcher.pathCopied'));
        } catch (err) {
          const detail = errorText(err);
          showToast(t('launcher.actionFailed', { error: detail }));
          logFrontend('warn', `application copy path failed (${application.name}): ${detail}`);
        }
        return;
      }
      if (action.id === 'create-quicklink') {
        try {
          const created = await api.createQuicklinkFromApplication(application.id);
          refreshTick++;
          showToast(t('launcher.quicklinkCreated', { title: created.title }));
        } catch (err) {
          const detail = errorText(err);
          showToast(t('launcher.actionFailed', { error: detail }));
          logFrontend('warn', `quicklink from application failed (${application.name}): ${detail}`);
        }
        return;
      }
      return;
    }

    const quicklink = currentItem.quicklink;
    if (action.id === 'run') {
      await runCurrent(false);
      viewMode = 'list';
      actionIndex = 0;
      return;
    }
    if (action.id === 'edit') {
      viewMode = 'list';
      actionIndex = 0;
      await openSettings('quicklinks');
      return;
    }
    if (action.id === 'delete') {
      try {
        await api.quicklinkDelete(quicklink.id);
        refreshTick++;
        showToast(t('launcher.deleted', { title: quicklink.title }));
      } catch (err) {
        const detail = errorText(err);
        showToast(t('launcher.deleteFailed', { error: detail }));
        logFrontend('warn', `quicklink delete failed (${quicklink.title}): ${detail}`);
      }
      viewMode = 'list';
      actionIndex = 0;
    }
  }

  function activateListIndex(index: number) {
    selected = index;
    void runCurrent(false);
  }

  async function openSettings(tab?: string) {
    try {
      await api.openSettings(tab);
    } catch (err) {
      const detail = errorText(err);
      showToast(t('launcher.settingsOpenFailed', { error: detail }));
      logFrontend('warn', `settings open failed: ${detail}`);
    }
  }

  function handleKeydown(e: KeyboardEvent) {
    if (e.isComposing || e.keyCode === 229) return;

    if (preview) {
      if (e.key === 'Escape' || e.key === 'Enter' || e.key === ' ') {
        e.preventDefault();
        closePreview();
      }
      return;
    }

    const primaryMod = isMac ? e.metaKey : e.ctrlKey;
    if (primaryMod && !e.shiftKey && !e.altKey && !e.repeat && e.key === ',') {
      e.preventDefault();
      void openSettings();
      return;
    }

    if (primaryMod && !e.shiftKey && !e.altKey && !e.repeat && viewMode === 'list') {
      const index = rowIndexFromKey(e.key);
      if (index !== null) {
        if (index < flatItems.length) {
          e.preventDefault();
          activateListIndex(index);
        }
        return;
      }
    }

    if (e.key === 'ArrowDown' || (e.ctrlKey && e.key === 'n')) {
      e.preventDefault();
      moveCursor(1);
      return;
    }
    if (e.key === 'ArrowUp' || (e.ctrlKey && e.key === 'p')) {
      e.preventDefault();
      moveCursor(-1);
      return;
    }
    if (viewMode === 'list' && currentItem && !e.repeat) {
      const primary = isMac ? e.metaKey : e.ctrlKey;
      const key = e.key.toLowerCase();
      if (primary && !e.shiftKey && !e.altKey) {
        if (e.key === 'Backspace') {
          e.preventDefault();
          runActionById('delete');
          return;
        }
        if (key === 'e' && (currentItem.type === 'quicklink' || currentItem.type === 'snippet')) {
          e.preventDefault();
          runActionById('edit');
          return;
        }
        if (key === 'y' && currentItem.type === 'clipboard') {
          e.preventDefault();
          void openPreview(currentItem);
          return;
        }
      }
      if (
        primary &&
        e.shiftKey &&
        !e.altKey &&
        key === 'p' &&
        currentItem.type === 'clipboard'
      ) {
        e.preventDefault();
        runActionById('pin');
        return;
      }
    }
    if (e.key === 'Tab') {
      e.preventDefault();
      toggleActionMode();
      return;
    }
    if (e.key === 'Enter') {
      if (
        viewMode === 'list' &&
        (e.metaKey || e.ctrlKey) &&
        currentItem?.type === 'clipboard' &&
        currentItem.clip.kind === 'text'
      ) {
        e.preventDefault();
        toggleMark(currentItem.clip.id);
        return;
      }
      e.preventDefault();
      if (viewMode === 'actions') {
        void runAction(actionIndex);
      } else {
        void runCurrent(e.altKey);
      }
      return;
    }
    if (e.key === 'Escape') {
      e.preventDefault();
      if (viewMode === 'actions') {
        viewMode = 'list';
        actionIndex = 0;
        return;
      }
      if (query !== '') {
        query = '';
        selected = 0;
        actionIndex = 0;
        return;
      }
      void api.hideLauncher();
      return;
    }
    if (viewMode === 'actions' && e.key === 'Backspace') {
      e.preventDefault();
      viewMode = 'list';
      actionIndex = 0;
    }
  }

  function playEnterAnimation() {
    entering = false;
    void tick().then(() => {
      entering = true;
      if (enterTimer) clearTimeout(enterTimer);
      enterTimer = setTimeout(() => {
        entering = false;
        enterTimer = null;
      }, 440);
    });
  }

  onMount(() => {
    focusInput();
    playEnterAnimation();
    const resetForShow = () => {
      query = '';
      selected = 0;
      viewMode = 'list';
      actionIndex = 0;
      toast = null;
      preview = null;
      markedIds = [];
      clipboardKind = 'all';
      pendingFocusClipId = null;
      refreshTick++;
      focusInput();
      maybeShowHint();
      playEnterAnimation();
      void tick().then(() => {
        void api.setLauncherHeight(windowHeight).catch(() => {});
      });
    };
    const unlisteners: Promise<() => void>[] = [];
    if (isClipboard) {
      unlisteners.push(listen('clipboard://shown', resetForShow));
      unlisteners.push(
        listen<ClipboardChangedEvent>('clipboard://changed', (event) => {
          if (event.payload.reason === 'used') pendingFocusClipId = event.payload.id;
          refreshTick++;
        }),
      );
    } else {
      unlisteners.push(listen('launcher://shown', resetForShow));
      unlisteners.push(
        listen('quicklinks://changed', () => {
          refreshTick++;
        }),
      );
      unlisteners.push(
        listen('snippets://changed', () => {
          refreshTick++;
        }),
      );
      unlisteners.push(
        listen('folder-sync://completed', () => {
          refreshTick++;
        }),
      );
    }
    return () => {
      for (const unlisten of unlisteners) {
        void unlisten.then((release) => release());
      }
      if (toastTimer) clearTimeout(toastTimer);
      if (enterTimer) clearTimeout(enterTimer);
    };
  });
</script>

<svelte:window onkeydown={handleKeydown} />

<main
  class={['shell', isClipboard && 'clipboard-shell', entering && 'entering']}
  style:--win-opacity={appearance.windowOpacity / 100}
  style:--row-h={`${rowH}px`}
  style:--row-icon-size={`${densityStyle.iconSize}px`}
  style:--row-font-size={`${densityStyle.fontSize}px`}
>
  <SearchInput
    bind:value={query}
    bind:ref={inputEl}
    {placeholder}
    oninput={handleQueryInput}
    onsettings={() => void openSettings()}
    settingsTitle={`${t('launcher.openSettings')} (${isMac ? '⌘,' : 'Ctrl+,'})`}
  />
  {#if isClipboard}
    <div class="filter-bar" role="tablist" aria-label={t('clipboardFilter.label')}>
      {#each CLIPBOARD_KIND_OPTIONS as option (option.value)}
        <button
          type="button"
          role="tab"
          aria-selected={clipboardKind === option.value}
          class={['filter-tab', clipboardKind === option.value && 'active']}
          onclick={() => changeClipboardKind(option.value)}
        >
          {option.label}
          {#if filterCount(option.value) !== null}
            <span class="filter-count">{filterCount(option.value)}</span>
          {/if}
        </button>
      {/each}
      <span class="filter-syntax" title={t('clipboardFilter.syntaxHint')}>
        {t('clipboardFilter.syntaxHint')}
      </span>
    </div>
  {/if}
  <div class="list" style:max-height={`${maxListH}px`}>
    {#if viewMode === 'actions'}
      <ActionPanel
        {actions}
        selectedIndex={actionIndex}
        onhover={(index) => (actionIndex = index)}
        onactivate={runAction}
      />
    {:else}
      <ResultList
        {sections}
        selectedIndex={selected}
        onhover={(index) => (selected = index)}
        onactivate={activateListIndex}
        markedIds={markedIds}
        highlightQuery={query}
        twoLine={densityStyle.twoLine}
        argPreview={resultArgPreview}
      />
    {/if}
  </div>
  {#if showDetail && currentItem}
    <ItemDetail item={currentItem} argPreview={resultArgPreview} height={detailH} />
  {/if}

  {#if toast}
    <div class="launcher-toast" role="status">{toast}</div>
  {/if}

  {#if preview}
    <div
      class="preview-overlay"
      role="presentation"
      onclick={(e) => {
        if (e.target === e.currentTarget) closePreview();
      }}
    >
      <button type="button" class="preview-close" onclick={closePreview}>esc</button>
      {#if preview.loading}
        <div class="preview-loading">{t('launcher.loading')}</div>
      {:else if preview.item.type === 'clipboard' && preview.item.clip.kind === 'image'}
        {#if preview.imageUrl}
          <img class="preview-image" src={preview.imageUrl} alt="" draggable="false" />
        {/if}
      {:else if preview.item.type === 'clipboard'}
        <pre class="preview-text">{preview.item.clip.text ?? ''}</pre>
      {/if}
    </div>
  {/if}
</main>

<style>
  .shell {
    position: relative;
    display: flex;
    flex-direction: column;
    width: 100vw;
    height: 100vh;
    border-radius: var(--radius);
    border: 1px solid var(--border);
    background: var(--bg-tint);
    overflow: hidden;
    opacity: var(--win-opacity, 1);
    transform-origin: 50% 10%;
  }

  .shell::before {
    content: '';
    position: absolute;
    inset: 0;
    z-index: 30;
    border-radius: inherit;
    box-shadow:
      inset 0 1px 0 color-mix(in srgb, var(--fg) 13%, transparent),
      inset 0 0 0 1px color-mix(in srgb, var(--fg) 3%, transparent);
    pointer-events: none;
  }

  .shell.entering {
    animation: shell-enter 140ms cubic-bezier(0.16, 1, 0.3, 1);
  }

  /* Windows 移植自 asyar：DWM Acrylic/Mica 材质承担模糊与原生圆角（platform/chrome.rs），
     85% 主题 tint 覆盖其上保证可读，CSS 不再自画圆角（否则与 DWM 圆角边缘产生光晕） */
  :global(html[data-platform='windows']) .shell {
    background: var(--win-acrylic-tint);
    border-color: transparent;
    border-radius: 0;
  }

  :global(html[data-platform='windows']) .shell::before {
    display: none;
  }

  @keyframes shell-enter {
    from {
      opacity: 0;
      transform: translateY(-6px) scale(0.97);
    }
    to {
      opacity: var(--win-opacity, 1);
      transform: none;
    }
  }

  @keyframes row-in {
    from {
      opacity: 0;
      transform: translateY(7px);
    }
    to {
      opacity: 1;
      transform: none;
    }
  }

  .shell.entering :global(.listbox .row) {
    animation: row-in 220ms cubic-bezier(0.16, 1, 0.3, 1) both;
    animation-delay: calc(min(var(--row-index, 0), 10) * 12ms);
  }

  @media (prefers-reduced-motion: reduce) {
    .shell.entering {
      animation: none;
    }

    .shell.entering :global(.listbox .row) {
      animation: none;
    }
  }

  .filter-bar {
    display: flex;
    align-items: stretch;
    gap: 2px;
    flex: none;
    height: 40px;
    padding: 0 16px;
    border-bottom: 1px solid var(--separator);
  }

  .filter-tab {
    position: relative;
    display: inline-flex;
    align-items: center;
    gap: 5px;
    height: 100%;
    padding: 0 9px;
    border: none;
    background: transparent;
    color: var(--fg-muted);
    font: inherit;
    font-size: 12px;
    font-weight: 500;
    cursor: pointer;
    transition: color 0.14s ease;
  }

  .filter-tab::after {
    content: '';
    position: absolute;
    left: 9px;
    right: 9px;
    bottom: 0;
    height: 2px;
    border-radius: 2px 2px 0 0;
    background: linear-gradient(90deg, var(--accent), color-mix(in srgb, var(--accent) 35%, transparent));
    opacity: 0;
    transform: scaleX(0.55);
    transition:
      transform 0.18s cubic-bezier(0.22, 1, 0.36, 1),
      opacity 0.14s ease;
  }

  .filter-tab:hover:not(.active) {
    color: var(--fg);
  }

  .filter-tab.active {
    color: var(--fg);
    font-weight: 600;
  }

  .filter-tab.active::after {
    opacity: 1;
    transform: none;
    box-shadow: 0 0 10px var(--accent-glow);
  }

  .filter-count {
    padding: 1px 5px;
    border-radius: 999px;
    background: var(--chip-bg);
    font-size: 10px;
    font-weight: 500;
    font-variant-numeric: tabular-nums;
    line-height: 14px;
    color: var(--fg-subtle);
  }

  .filter-tab.active .filter-count {
    background: var(--accent-soft);
    color: color-mix(in srgb, var(--accent) 70%, var(--fg));
  }

  .filter-syntax {
    margin-left: auto;
    display: flex;
    align-items: center;
    font-family: var(--font-mono);
    font-size: 10px;
    color: var(--fg-subtle);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .list {
    flex: 1 1 auto;
    min-height: 0;
    overflow-y: auto;
    padding: 8px 0;
  }

  .list::-webkit-scrollbar {
    width: 6px;
  }

  .list::-webkit-scrollbar-thumb {
    background: color-mix(in srgb, var(--fg) 20%, transparent);
    border-radius: 3px;
  }

  .list::-webkit-scrollbar-thumb:hover {
    background: color-mix(in srgb, var(--fg) 32%, transparent);
  }

  .list::-webkit-scrollbar-track {
    background: transparent;
  }

  .launcher-toast {
    position: absolute;
    left: 50%;
    bottom: 14px;
    z-index: 20;
    display: inline-flex;
    align-items: center;
    gap: 8px;
    max-width: 80%;
    padding: 7px 14px 7px 12px;
    transform: translateX(-50%);
    border: 1px solid var(--line-soft);
    border-radius: 999px;
    background: color-mix(in srgb, var(--bg-card) 92%, transparent);
    color: var(--fg);
    font-size: 12px;
    font-weight: 500;
    box-shadow:
      0 10px 26px -10px var(--shadow-color),
      inset 0 1px 0 var(--card-highlight);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    pointer-events: none;
    animation: toast-pop 180ms cubic-bezier(0.16, 1, 0.3, 1);
  }

  .launcher-toast::before {
    content: '';
    flex: none;
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--accent);
    box-shadow: 0 0 8px var(--accent-glow);
  }

  @keyframes toast-pop {
    from {
      opacity: 0;
      transform: translate(-50%, 6px) scale(0.96);
    }
    to {
      opacity: 1;
      transform: translate(-50%, 0) scale(1);
    }
  }

  .preview-overlay {
    position: absolute;
    inset: 0;
    z-index: 10;
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 40px 22px 20px;
    background: var(--bg-overlay);
    backdrop-filter: blur(10px);
    border-radius: inherit;
    animation: overlay-in 160ms ease;
  }

  @keyframes overlay-in {
    from {
      opacity: 0;
    }
    to {
      opacity: 1;
    }
  }

  .preview-close {
    position: absolute;
    top: 12px;
    right: 14px;
    height: 22px;
    padding: 0 8px;
    border: 1px solid var(--kbd-border);
    border-radius: 6px;
    background: var(--kbd-bg);
    color: var(--fg-muted);
    font: inherit;
    font-size: 10px;
    letter-spacing: 0.04em;
    cursor: pointer;
    transition:
      background 0.12s ease,
      color 0.12s ease;
  }

  .preview-close:hover {
    background: var(--hover-bg);
    color: var(--fg);
  }

  .preview-loading {
    color: var(--fg-muted);
    font-size: 12px;
  }

  .preview-image {
    max-width: 100%;
    max-height: 100%;
    object-fit: contain;
    border-radius: 12px;
    box-shadow:
      0 24px 60px -18px rgba(0, 0, 0, 0.6),
      0 0 0 1px var(--line-soft);
    animation: preview-in 200ms cubic-bezier(0.16, 1, 0.3, 1);
  }

  @keyframes preview-in {
    from {
      opacity: 0;
      transform: scale(0.97);
    }
    to {
      opacity: 1;
      transform: none;
    }
  }

  .preview-text {
    margin: 0;
    width: 100%;
    max-height: 100%;
    padding: 12px 14px;
    border: 1px solid var(--line-soft);
    border-radius: 12px;
    background: color-mix(in srgb, var(--bg-card) 70%, transparent);
    overflow: auto;
    white-space: pre-wrap;
    word-break: break-word;
    font-family: var(--font-mono);
    font-size: 12px;
    line-height: 1.6;
    color: var(--fg);
    user-select: text;
  }

  .preview-text::-webkit-scrollbar {
    width: 6px;
  }

  .preview-text::-webkit-scrollbar-thumb {
    background: color-mix(in srgb, var(--fg) 20%, transparent);
    border-radius: 3px;
  }
</style>
