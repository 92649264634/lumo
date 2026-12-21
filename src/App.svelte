<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { onMount, tick } from 'svelte';
  import SearchInput from './lib/components/SearchInput.svelte';
  import ResultList from './lib/components/ResultList.svelte';
  import ActionPanel from './lib/components/ActionPanel.svelte';
  import FooterHints from './lib/components/FooterHints.svelte';
  import { MOCK_CLIPBOARD, MOCK_QUICKLINKS } from './lib/mockData';
  import { actionsForItem, runMockAction, searchMock } from './lib/search';
  import type { ClipboardItem, ResultItem } from './lib/types';

  const isMac = /Mac/i.test(navigator.userAgent);

  const HEADER_H = 48;
  const FOOTER_H = 28;
  const BORDER_H = 2;
  const SECTION_HEADER_H = 22;
  const ROW_H = 32;
  const LIST_PAD_H = 12;
  const MAX_LIST_H = 342;
  const NO_RESULTS_H = 72;
  const TOAST_MS = 1600;

  let query = $state('');
  let selected = $state(0);
  let viewMode = $state<'list' | 'actions'>('list');
  let actionIndex = $state(0);
  let toast = $state<string | null>(null);
  let inputEl = $state<HTMLInputElement | null>(null);
  let toastTimer: ReturnType<typeof setTimeout> | null = null;

  const outcome = $derived(searchMock(query, MOCK_QUICKLINKS, MOCK_CLIPBOARD));
  const flatItems = $derived(outcome.sections.flatMap((section) => section.items));
  const currentItem = $derived<ResultItem | null>(
    flatItems.length === 0 ? null : flatItems[Math.min(selected, flatItems.length - 1)],
  );
  const actions = $derived(currentItem ? actionsForItem(currentItem, isMac) : []);

  const listContentHeight = $derived.by(() => {
    if (viewMode === 'actions') {
      return Math.min(SECTION_HEADER_H + actions.length * ROW_H + LIST_PAD_H, MAX_LIST_H);
    }
    if (outcome.sections.length === 0) return NO_RESULTS_H;
    let height = LIST_PAD_H;
    for (const section of outcome.sections) {
      height += SECTION_HEADER_H + section.items.length * ROW_H;
    }
    return Math.min(height, MAX_LIST_H);
  });

  const windowHeight = $derived(HEADER_H + FOOTER_H + BORDER_H + listContentHeight);

  const placeholder = $derived(
    outcome.mode === 'arg' && outcome.argQuicklink
      ? `${outcome.argQuicklink.title} · 输入内容后回车`
      : '搜索 Quicklink 与剪贴板…',
  );

  const footerHints = $derived.by(() => {
    if (viewMode === 'actions') {
      return [
        { key: '↵', label: '执行' },
        { key: 'Tab', label: '返回' },
        { key: 'esc', label: '返回' },
      ];
    }
    const escLabel = query !== '' ? '清空' : '关闭';
    if (currentItem?.type === 'clipboard') {
      return [
        { key: '↵', label: '粘贴' },
        { key: isMac ? '⌥↵' : 'Ctrl+↵', label: '仅复制' },
        { key: 'Tab', label: '动作' },
        { key: 'esc', label: escLabel },
      ];
    }
    return [
      { key: '↵', label: '执行' },
      { key: 'Tab', label: '动作' },
      { key: 'esc', label: escLabel },
    ];
  });

  $effect(() => {
    void invoke('set_launcher_height', { height: windowHeight }).catch(() => {});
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

  function handleQueryInput() {
    selected = 0;
    viewMode = 'list';
    actionIndex = 0;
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

  function describeClipboardAction(clip: ClipboardItem, copyOnly: boolean): string {
    const text = clip.kind === 'image' ? '图片' : (clip.text ?? '').trim();
    const preview = text.length > 26 ? `${text.slice(0, 26)}…` : text;
    return copyOnly ? `已复制：${preview}` : `已粘贴：${preview}`;
  }

  function runCurrent(altKey: boolean) {
    if (!currentItem) return;
    if (currentItem.type === 'clipboard') {
      showToast(describeClipboardAction(currentItem.clip, altKey));
      return;
    }
    const quicklink = currentItem.quicklink;
    if (outcome.mode === 'arg' && outcome.argQuicklink?.id === quicklink.id) {
      const arg = (outcome.argText ?? '').trim();
      if (arg === '') {
        showToast(`输入参数后回车，例如 ${quicklink.keyword} rust`);
      } else {
        showToast(`已打开：${outcome.argPreviewUrl}`);
      }
      return;
    }
    if (quicklink.kind === 'search') {
      showToast(`输入参数后回车，例如 ${quicklink.keyword} rust`);
      return;
    }
    showToast(`已打开：${quicklink.title}`);
  }

  function runAction(index: number) {
    if (!currentItem) return;
    const action = actions[index];
    if (!action) return;
    showToast(runMockAction(currentItem, action.id));
    viewMode = 'list';
    actionIndex = 0;
  }

  function activateListIndex(index: number) {
    selected = index;
    runCurrent(false);
  }

  function handleKeydown(e: KeyboardEvent) {
    if (e.isComposing || e.keyCode === 229) return;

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
    if (e.key === 'Tab') {
      e.preventDefault();
      toggleActionMode();
      return;
    }
    if (e.key === 'Enter') {
      e.preventDefault();
      if (viewMode === 'actions') {
        runAction(actionIndex);
      } else {
        runCurrent(e.altKey);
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
      void invoke('hide_launcher_cmd');
      return;
    }
    if (viewMode === 'actions' && e.key === 'Backspace') {
      e.preventDefault();
      viewMode = 'list';
      actionIndex = 0;
    }
  }

  onMount(() => {
    focusInput();
    const unlistenPromise = listen('launcher://shown', () => {
      query = '';
      selected = 0;
      viewMode = 'list';
      actionIndex = 0;
      toast = null;
      focusInput();
    });
    return () => {
      void unlistenPromise.then((unlisten) => unlisten());
      if (toastTimer) clearTimeout(toastTimer);
    };
  });
</script>

<svelte:window onkeydown={handleKeydown} />

<main class="shell">
  <SearchInput
    bind:value={query}
    bind:ref={inputEl}
    {placeholder}
    oninput={handleQueryInput}
  />
  <div class="list">
    {#if viewMode === 'actions'}
      <ActionPanel
        {actions}
        selectedIndex={actionIndex}
        onhover={(index) => (actionIndex = index)}
        onactivate={runAction}
      />
    {:else}
      <ResultList
        sections={outcome.sections}
        selectedIndex={selected}
        onhover={(index) => (selected = index)}
        onactivate={activateListIndex}
      />
    {/if}
  </div>
  <FooterHints hints={footerHints} {toast} />
</main>

<style>
  .shell {
    display: flex;
    flex-direction: column;
    width: 100vw;
    height: 100vh;
    border-radius: var(--radius);
    border: 1px solid var(--border);
    background: rgba(24, 24, 28, 0.55);
    overflow: hidden;
  }

  .list {
    flex: 1 1 auto;
    min-height: 0;
    max-height: 342px;
    overflow-y: auto;
    padding: 6px 0;
  }

  .list::-webkit-scrollbar {
    width: 6px;
  }

  .list::-webkit-scrollbar-thumb {
    background: rgba(255, 255, 255, 0.16);
    border-radius: 3px;
  }

  .list::-webkit-scrollbar-track {
    background: transparent;
  }
</style>
