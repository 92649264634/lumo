<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { api, errorText } from '../services/ipc';
  import Icon from '../components/Icon.svelte';
  import BrowserIcon from '../components/BrowserIcon.svelte';
  import Modal from '../components/settings/Modal.svelte';
  import ConfirmDialog from '../components/settings/ConfirmDialog.svelte';
  import Select from '../components/settings/Select.svelte';
  import OpenWithSelect from '../components/settings/OpenWithSelect.svelte';
  import Switch from '../components/settings/Switch.svelte';
  import KeyRecorder from '../components/settings/KeyRecorder.svelte';
  import { showSettingsToast } from './toast.svelte.js';
  import { faviconStore } from '../stores/faviconStore.svelte.js';
  import { t } from '../i18n/index.svelte.js';
  import { relativeTime } from '../format';
  import { formatAccelerator } from '../hotkey';
  import { iconTint } from '../iconTint';
  import type { RecorderConflict } from '../types';
  import { findHotkeyConflict, quicklinkIdFromConflict } from './hotkeyConflict';
  import type { Quicklink, QuicklinkInput, QuicklinkKind } from '../bindings';
  import type { IconName } from '../types';

  const KIND_ORDER: QuicklinkKind[] = ['search', 'link', 'app', 'file', 'command'];

  const ICON_CHOICES: IconName[] = [
    'search',
    'link',
    'globe',
    'app',
    'folder',
    'terminal',
    'bolt',
    'clipboard',
    'pin',
    'copy',
  ];

  const KIND_META = $derived.by<
    Record<QuicklinkKind, { label: string; icon: IconName; hint: string; placeholder: string }>
  >(() => ({
    search: {
      label: t('quicklink.kind.search'),
      icon: 'search',
      hint: t('quicklink.hint.search'),
      placeholder: 'https://github.com/search?q={query}',
    },
    link: {
      label: t('quicklink.kind.link'),
      icon: 'globe',
      hint: t('quicklink.hint.link'),
      placeholder: 'https://github.com',
    },
    app: {
      label: t('quicklink.kind.app'),
      icon: 'app',
      hint: t('quicklink.hint.app'),
      placeholder: '/Applications/Visual Studio Code.app',
    },
    file: {
      label: t('quicklink.kind.file'),
      icon: 'folder',
      hint: t('quicklink.hint.file'),
      placeholder: '~/Documents/Notes',
    },
    command: {
      label: t('quicklink.kind.command'),
      icon: 'terminal',
      hint: t('quicklink.hint.command'),
      placeholder: 'echo {query}',
    },
  }));

  const KIND_OPTIONS = $derived(
    KIND_ORDER.map((kind) => ({
      value: kind,
      label: KIND_META[kind].label,
    })),
  );

  const OPEN_WITH_OPTIONS = $derived([
    { value: '', label: t('quicklink.openWith.default'), icon: 'default' },
    { value: 'edge', label: 'Microsoft Edge', icon: 'edge' },
    { value: 'chrome', label: 'Google Chrome', icon: 'chrome' },
    { value: 'firefox', label: 'Mozilla Firefox', icon: 'firefox' },
  ]);

  const OPEN_WITH_CACHE_KEY = 'lumo.quicklink.lastOpenWith';
  const OPEN_WITH_VALUES = ['', 'edge', 'chrome', 'firefox'];

  function readCachedOpenWith(): string {
    try {
      const cached = localStorage.getItem(OPEN_WITH_CACHE_KEY);
      return cached !== null && OPEN_WITH_VALUES.includes(cached) ? cached : '';
    } catch {
      return '';
    }
  }

  function rememberOpenWith(value: string): void {
    if (!OPEN_WITH_VALUES.includes(value)) return;
    try {
      localStorage.setItem(OPEN_WITH_CACHE_KEY, value);
    } catch {
      // 存储不可用时仅跳过记忆，不影响本次选择
    }
  }

  let quicklinks = $state<Quicklink[]>([]);
  let loading = $state(true);
  let loadError = $state<string | null>(null);

  let notice = $state<string | null>(null);
  let transferBusy = $state(false);
  let busy = $state(false);
  let pendingDelete = $state<Quicklink | null>(null);
  let openMenuId = $state<string | null>(null);
  let replacedHotkeys = $state<{ id: string; hotkey: string }[]>([]);

  let modalOpen = $state(false);
  let editingId = $state<string | null>(null);
  let formAlias = $state('');
  let formTitle = $state('');
  let formSubtitle = $state('');
  let formIcon = $state('');
  let formHotkey = $state<string | null>(null);
  let formIsFallback = $state(false);
  let formKind = $state<QuicklinkKind>('search');
  let formTarget = $state('');
  let formOpenWith = $state('');
  let formSampleArg = $state('rust');
  let formError = $state<string | null>(null);
  let saving = $state(false);
  let advancedOpen = $state(false);
  let targetInputEl = $state<HTMLInputElement | HTMLTextAreaElement | null>(null);

  const editingQuicklink = $derived(
    editingId ? (quicklinks.find((item) => item.id === editingId) ?? null) : null,
  );
  const faviconTargets = $derived(
    quicklinks
      .filter((item) => (item.kind === 'search' || item.kind === 'link') && !item.icon)
      .map((item) => item.target),
  );

  $effect(() => {
    faviconStore.request(faviconTargets);
  });

  function faviconFor(quicklink: Quicklink): string | undefined {
    if (quicklink.icon) return undefined;
    if (quicklink.kind !== 'search' && quicklink.kind !== 'link') return undefined;
    return faviconStore.icon(quicklink.target);
  }

  function openWithLabel(value: string | null | undefined): string {
    return (
      OPEN_WITH_OPTIONS.find((option) => option.value === (value ?? ''))?.label ??
      t('quicklink.openWith.default')
    );
  }

  const quicklinkRows = $derived(
    quicklinks.map((quicklink) => ({ quicklink, favicon: faviconFor(quicklink) })),
  );
  const isUrlKind = $derived(formKind === 'search' || formKind === 'link');
  const targetLabel = $derived(
    isUrlKind
      ? t('quicklink.field.link')
      : formKind === 'command'
        ? t('quicklink.field.command')
        : t('quicklink.field.target'),
  );
  const supportsPlaceholders = $derived(
    formKind === 'search' || formKind === 'link' || formKind === 'command',
  );
  const previewText = $derived.by(() => {
    const target = formTarget.trim();
    if (!target || !supportsPlaceholders) return '';
    const arg = formSampleArg.trim() || 'lumo';
    const clipboardLabel = t('quicklink.previewClipboard');
    if (formKind === 'command') {
      const quoted = `'${arg.replaceAll("'", "'\\''")}'`;
      return target
        .replaceAll('{query}', quoted)
        .replaceAll('{clipboard}', `'${clipboardLabel}'`);
    }
    const encoded = encodeURIComponent(arg);
    return target
      .replaceAll('{query}', encoded)
      .replaceAll('{clipboard}', encodeURIComponent(clipboardLabel));
  });

  function displayIcon(quicklink: Quicklink): IconName {
    if (quicklink.icon && (ICON_CHOICES as string[]).includes(quicklink.icon)) {
      return quicklink.icon as IconName;
    }
    return KIND_META[quicklink.kind].icon;
  }

  function iconStyle(quicklink: Quicklink): string {
    const tint = iconTint(displayIcon(quicklink));
    return `background:${tint.background};color:${tint.foreground}`;
  }

  async function load() {
    loading = true;
    loadError = null;
    try {
      quicklinks = await api.quicklinkList();
    } catch (err) {
      loadError = errorText(err);
    } finally {
      loading = false;
    }
  }

  onMount(() => {
    void load();
  });

  function openCreate() {
    editingId = null;
    formAlias = '';
    formTitle = '';
    formSubtitle = '';
    formIcon = '';
    formHotkey = null;
    formIsFallback = false;
    formKind = 'search';
    formTarget = '';
    formOpenWith = readCachedOpenWith();
    formSampleArg = 'rust';
    formError = null;
    advancedOpen = false;
    replacedHotkeys = [];
    modalOpen = true;
  }

  function openEdit(quicklink: Quicklink) {
    editingId = quicklink.id;
    formAlias = quicklink.alias ?? '';
    formTitle = quicklink.title;
    formSubtitle = quicklink.subtitle ?? '';
    formIcon = quicklink.icon ?? '';
    formHotkey = quicklink.hotkey ?? null;
    formIsFallback = quicklink.isFallback;
    formKind = quicklink.kind;
    formTarget = quicklink.target;
    formOpenWith = quicklink.openWith ?? '';
    formSampleArg = 'rust';
    formError = null;
    advancedOpen =
      (quicklink.kind !== 'search' && quicklink.kind !== 'link') ||
      Boolean(quicklink.icon) ||
      Boolean(quicklink.hotkey) ||
      Boolean(quicklink.subtitle) ||
      quicklink.isFallback;
    replacedHotkeys = [];
    modalOpen = true;
  }

  async function restoreReplacedHotkeys() {
    const pending = replacedHotkeys;
    replacedHotkeys = [];
    if (pending.length === 0) return;
    for (const item of pending) {
      try {
        await api.quicklinkSetHotkey(item.id, item.hotkey);
      } catch (err) {
        console.warn('restore replaced hotkey failed', err);
      }
    }
  }

  function closeModal() {
    if (saving) return;
    modalOpen = false;
    formError = null;
    if (replacedHotkeys.length > 0) {
      void restoreReplacedHotkeys().then(() => load());
    }
  }

  async function clearFormHotkey() {
    formHotkey = null;
    if (replacedHotkeys.length > 0) {
      await restoreReplacedHotkeys();
      await load();
    }
  }

  async function checkQuicklinkHotkeyConflict(accelerator: string) {
    return findHotkeyConflict(accelerator, { target: 'quicklink', quicklinkId: editingId });
  }

  async function replaceQuicklinkHotkeyConflict(
    _accelerator: string,
    conflict: RecorderConflict,
  ): Promise<boolean> {
    const id = quicklinkIdFromConflict(conflict);
    if (!id) return false;
    const target = quicklinks.find((item) => item.id === id);
    if (!target?.hotkey) return false;
    try {
      quicklinks = await api.quicklinkSetHotkey(id, null);
      if (!replacedHotkeys.some((item) => item.id === id)) {
        replacedHotkeys = [...replacedHotkeys, { id, hotkey: target.hotkey }];
      }
      return true;
    } catch (err) {
      formError = errorText(err);
      return false;
    }
  }

  function insertPlaceholder(token: string) {
    const el = targetInputEl;
    if (!el) {
      formTarget = `${formTarget}${token}`;
      return;
    }
    const start = el.selectionStart ?? formTarget.length;
    const end = el.selectionEnd ?? start;
    formTarget = `${formTarget.slice(0, start)}${token}${formTarget.slice(end)}`;
    void tick().then(() => {
      el.focus();
      const pos = start + token.length;
      el.setSelectionRange(pos, pos);
    });
  }

  async function save() {
    if (saving) return;
    saving = true;
    formError = null;
    const target = formTarget.trim();
    const kind =
      formKind === 'search' || formKind === 'link'
        ? target.includes('{query}')
          ? 'search'
          : 'link'
        : formKind;
    const input: QuicklinkInput = {
      alias: formAlias.trim() || null,
      title: formTitle,
      subtitle: formSubtitle.trim() || null,
      icon: formIcon.trim() || null,
      hotkey: formHotkey,
      kind,
      target: formTarget,
      openWith: kind === 'search' || kind === 'link' ? formOpenWith || null : null,
    };
    try {
      const saved = editingId
        ? await api.quicklinkUpdate(editingId, input)
        : await api.quicklinkCreate(input);
      const wantFallback = kind === 'search' && formIsFallback;
      if (saved && Boolean(saved.isFallback) !== wantFallback) {
        await api.quicklinkSetFallback(saved.id, wantFallback);
      }
      replacedHotkeys = [];
      modalOpen = false;
      await load();
    } catch (err) {
      formError = errorText(err);
      advancedOpen = true;
    } finally {
      saving = false;
    }
  }

  function toggleMenu(id: string) {
    openMenuId = openMenuId === id ? null : id;
  }

  function closeMenu() {
    openMenuId = null;
  }

  function runMenuAction(action: () => void | Promise<void>) {
    openMenuId = null;
    void action();
  }

  function handleMenuKeydown(event: KeyboardEvent) {
    if (event.key === 'Escape' && openMenuId) {
      event.preventDefault();
      openMenuId = null;
    }
  }

  async function move(quicklink: Quicklink, direction: 'up' | 'down') {
    if (busy) return;
    busy = true;
    try {
      quicklinks = await api.quicklinkMove(quicklink.id, direction);
    } catch (err) {
      showSettingsToast(errorText(err), 'error');
    } finally {
      busy = false;
    }
  }

  async function resetUsage(id?: string) {
    if (busy) return;
    busy = true;
    try {
      quicklinks = await api.quicklinkResetUsage(id);
      showSettingsToast(
        t(id ? 'quicklink.usageResetToast' : 'quicklink.statsResetToast'),
      );
    } catch (err) {
      showSettingsToast(errorText(err), 'error');
    } finally {
      busy = false;
    }
  }

  async function setFallback(quicklink: Quicklink, fallback: boolean) {
    if (busy) return;
    busy = true;
    try {
      quicklinks = await api.quicklinkSetFallback(quicklink.id, fallback);
      showSettingsToast(t('toast.saved'));
    } catch (err) {
      showSettingsToast(errorText(err), 'error');
    } finally {
      busy = false;
    }
  }

  async function exportFile() {
    if (transferBusy) return;
    transferBusy = true;
    notice = null;
    try {
      const path = await api.quicklinkExportFile();
      if (path) {
        notice = t('quicklink.exportedTo', { path });
        showSettingsToast(t('quicklink.exportedToast'));
      }
    } catch (err) {
      const detail = errorText(err);
      showSettingsToast(detail, 'error');
    } finally {
      transferBusy = false;
    }
  }

  async function importFile() {
    if (transferBusy) return;
    transferBusy = true;
    notice = null;
    try {
      const report = await api.quicklinkImportFile();
      if (report) {
        await load();
        const errorsText = report.errors.length ? ` (${report.errors.join('; ')})` : '';
        notice = t('quicklink.importedSummary', {
          imported: report.imported,
          skipped: report.skipped,
          errors: errorsText,
        });
        showSettingsToast(
          t('quicklink.importedToast', { imported: report.imported, skipped: report.skipped }),
        );
      }
    } catch (err) {
      showSettingsToast(errorText(err), 'error');
    } finally {
      transferBusy = false;
    }
  }

  function remove(quicklink: Quicklink) {
    pendingDelete = quicklink;
  }

  async function confirmRemove() {
    const quicklink = pendingDelete;
    pendingDelete = null;
    if (!quicklink) return;
    try {
      await api.quicklinkDelete(quicklink.id);
      await load();
    } catch (err) {
      loadError = errorText(err);
    }
  }
</script>

<svelte:window onclick={closeMenu} onkeydown={handleMenuKeydown} />

<div class="page">
  <header class="page-header">
    <div>
      <h1>{t('quicklink.title')}</h1>
      <p class="desc">{t('quicklink.desc')}</p>
    </div>
    <div class="header-actions" data-setting-id="quicklinks-import-export">
      <button
        type="button"
        class="btn"
        onclick={() => void resetUsage()}
        disabled={transferBusy || busy || quicklinks.length === 0}
      >
        {t('quicklink.resetStats')}
      </button>
      <button type="button" class="btn" onclick={() => void exportFile()} disabled={transferBusy}>
        {t('quicklink.export')}
      </button>
      <button type="button" class="btn" onclick={() => void importFile()} disabled={transferBusy}>
        {t('quicklink.import')}
      </button>
      <button type="button" class="btn primary" onclick={openCreate}>{t('quicklink.add')}</button>
    </div>
  </header>
  {#if notice}<div class="notice">{notice}</div>{/if}

  {#if loading}
    <div class="state">{t('common.loading')}</div>
  {:else if loadError}
    <div class="state error">
      {loadError}
      <button type="button" class="btn" onclick={() => void load()}>{t('common.retry')}</button>
    </div>
  {:else if quicklinks.length === 0}
    <div class="state">{t('quicklink.empty')}</div>
  {:else}
    <div class="cards" data-setting-id="quicklinks-list">
      {#each quicklinkRows as { quicklink, favicon }, index (quicklink.id)}
        <article class="q-card">
          <span class={['q-icon', favicon && 'has-favicon']} style={favicon ? undefined : iconStyle(quicklink)}>
            {#if favicon}
              <img
                class="favicon"
                src={favicon}
                alt=""
                draggable="false"
                onerror={() => faviconStore.reject(quicklink.target)}
              />
            {:else}
              <Icon name={displayIcon(quicklink)} size={20} />
            {/if}
          </span>
          <div class="q-main">
            <div class="q-top">
              <span class="q-name">{quicklink.title}</span>
              {#if quicklink.alias}
                <code class="alias-chip">{quicklink.alias}</code>
              {/if}
              <span class="kind-tag">{KIND_META[quicklink.kind].label}</span>
              {#if quicklink.isFallback}
                <span class="badge">{t('quicklink.fallbackBadge')}</span>
              {/if}
              {#if quicklink.hotkey}
                <kbd class="hotkey-chip">{formatAccelerator(quicklink.hotkey)}</kbd>
              {/if}
            </div>
            {#if quicklink.subtitle}
              <div class="q-subtitle">{quicklink.subtitle}</div>
            {/if}
            <div class="q-target">
              {#if quicklink.openWith}
                <span class="target-browser" title={openWithLabel(quicklink.openWith)}>
                  <BrowserIcon name={quicklink.openWith} size={13} />
                </span>
              {/if}
              <span class="q-target-text">{quicklink.target}</span>
            </div>
            {#if quicklink.useCount > 0 && quicklink.lastUsedAt}
              <div class="q-usage">
                {t('quicklink.usageLine', {
                  count: quicklink.useCount,
                  time: relativeTime(quicklink.lastUsedAt),
                })}
              </div>
            {/if}
          </div>
          <div class="q-actions">
            <button
              type="button"
              class="menu-trigger"
              aria-haspopup="menu"
              aria-expanded={openMenuId === quicklink.id}
              aria-label={t('quicklink.moreActions')}
              title={t('quicklink.moreActions')}
              onclick={(event) => {
                event.stopPropagation();
                toggleMenu(quicklink.id);
              }}
            >
              <Icon name="more" size={18} />
            </button>
            {#if openMenuId === quicklink.id}
              <div class="q-menu" role="menu">
                <button
                  type="button"
                  role="menuitem"
                  class="menu-item"
                  disabled={busy || index === 0}
                  onclick={() => runMenuAction(() => move(quicklink, 'up'))}
                >
                  <Icon name="arrowUp" size={14} />
                  <span>{t('quicklink.moveUp')}</span>
                </button>
                <button
                  type="button"
                  role="menuitem"
                  class="menu-item"
                  disabled={busy || index === quicklinks.length - 1}
                  onclick={() => runMenuAction(() => move(quicklink, 'down'))}
                >
                  <Icon name="arrowDown" size={14} />
                  <span>{t('quicklink.moveDown')}</span>
                </button>
                {#if quicklink.kind === 'search'}
                  <button
                    type="button"
                    role="menuitem"
                    class={['menu-item', quicklink.isFallback && 'active-star']}
                    disabled={busy}
                    onclick={() =>
                      runMenuAction(() => setFallback(quicklink, !quicklink.isFallback))}
                  >
                    <Icon name={quicklink.isFallback ? 'starFilled' : 'star'} size={14} />
                    <span>
                      {quicklink.isFallback
                        ? t('quicklink.unsetFallback')
                        : t('quicklink.field.fallback')}
                    </span>
                  </button>
                {/if}
                <div class="menu-sep"></div>
                <button
                  type="button"
                  role="menuitem"
                  class="menu-item"
                  onclick={() => runMenuAction(() => openEdit(quicklink))}
                >
                  <Icon name="edit" size={14} />
                  <span>{t('common.edit')}</span>
                </button>
                <button
                  type="button"
                  role="menuitem"
                  class="menu-item danger"
                  onclick={() => runMenuAction(() => remove(quicklink))}
                >
                  <Icon name="trash" size={14} />
                  <span>{t('common.delete')}</span>
                </button>
              </div>
            {/if}
          </div>
        </article>
      {/each}
    </div>
  {/if}
</div>

{#if modalOpen}
  <Modal
    title={editingId ? t('quicklink.modal.edit') : t('quicklink.modal.create')}
    onclose={closeModal}
    width="500px"
  >
    <div class="field">
      <span>{targetLabel}</span>
      <textarea
        bind:this={targetInputEl}
        bind:value={formTarget}
        rows="3"
        placeholder={KIND_META[formKind].placeholder}
        spellcheck="false"
        autocomplete="off"
      ></textarea>
      {#if supportsPlaceholders}
        <div class="placeholder-row">
          <button type="button" class="token-btn" onclick={() => insertPlaceholder('{query}')}>
            {'{query}'}
          </button>
          <button type="button" class="token-btn" onclick={() => insertPlaceholder('{clipboard}')}>
            {'{clipboard}'}
          </button>
        </div>
      {/if}
      <p class="hint">{KIND_META[formKind].hint}</p>
    </div>
    <label class="field">
      <span>{t('quicklink.field.name')}</span>
      <input bind:value={formTitle} placeholder={t('quicklink.field.namePlaceholder')} />
    </label>
    <label class="field">
      <span>{t('quicklink.field.keyword')}</span>
      <input
        bind:value={formAlias}
        placeholder={t('quicklink.field.keywordPlaceholder')}
        spellcheck="false"
        autocomplete="off"
      />
      <p class="hint">{t('quicklink.field.aliasHint')}</p>
    </label>
    {#if isUrlKind}
      <div class="field">
        <div class="field-label-row">
          <span>{t('quicklink.field.openWith')}</span>
          {#if !editingId}
            <span class="field-aside">{t('quicklink.openWith.rememberedHint')}</span>
          {/if}
        </div>
        <OpenWithSelect
          value={formOpenWith}
          options={OPEN_WITH_OPTIONS}
          onchange={(next) => {
            formOpenWith = next;
            rememberOpenWith(next);
          }}
          disabled={saving}
          label={t('quicklink.field.openWith')}
        />
      </div>
    {/if}
    <div class="advanced-section">
      <button
        type="button"
        class="advanced-toggle"
        aria-expanded={advancedOpen}
        onclick={() => (advancedOpen = !advancedOpen)}
      >
        <span class={['advanced-chevron', advancedOpen && 'open']} aria-hidden="true"></span>
        <span>{t('quicklink.advanced')}</span>
      </button>
      {#if advancedOpen}
      <div class="advanced">
        <div class="field">
          <span>{t('quicklink.field.type')}</span>
          <Select
            bind:value={formKind}
            options={KIND_OPTIONS}
            onchange={() => {
              if (formKind !== 'search') formIsFallback = false;
              if (formKind !== 'search' && formKind !== 'link') formOpenWith = '';
            }}
          />
        </div>
        <div class="field">
          <span>{t('quicklink.field.icon')}</span>
          <div class="icon-picker">
            <button
              type="button"
              class={['icon-choice', 'text-choice', formIcon === '' && 'selected']}
              onclick={() => (formIcon = '')}
            >
              {t('quicklink.icon.auto')}
            </button>
            {#each ICON_CHOICES as iconName (iconName)}
              <button
                type="button"
                class={['icon-choice', formIcon === iconName && 'selected']}
                aria-label={iconName}
                title={iconName}
                onclick={() => (formIcon = iconName)}
              >
                <Icon name={iconName} size={15} />
              </button>
            {/each}
          </div>
        </div>
        {#if supportsPlaceholders}
          <div class="preview-box">
            <div class="preview-head">
              <span>{t('quicklink.preview')}</span>
              <label class="sample-field">
                <span>{t('quicklink.sampleArg')}</span>
                <input bind:value={formSampleArg} spellcheck="false" autocomplete="off" />
              </label>
            </div>
            <code class="preview-text">{previewText || '—'}</code>
          </div>
        {/if}
        {#if formKind === 'search'}
          <div class="fallback-row">
            <span class="fallback-text">
              <span>{t('quicklink.field.fallback')}</span>
              <span class="subtitle">{t('quicklink.field.fallbackDesc')}</span>
            </span>
            <Switch
              checked={formIsFallback}
              onchange={(next) => (formIsFallback = next)}
              disabled={saving}
              label={t('quicklink.field.fallback')}
            />
          </div>
        {/if}
        <label class="field">
          <span>{t('quicklink.field.subtitle')}</span>
          <input bind:value={formSubtitle} placeholder={t('quicklink.field.subtitlePlaceholder')} />
        </label>
        <div class="field">
          <span>{t('quicklink.field.hotkey')}</span>
          <div class="hotkey-row">
            <KeyRecorder
              value={formHotkey ?? ''}
              placeholder={t('quicklink.field.hotkeyUnset')}
              onchange={(accelerator) => (formHotkey = accelerator)}
              onclear={() => void clearFormHotkey()}
              checkConflict={(accelerator) => checkQuicklinkHotkeyConflict(accelerator)}
              onReplace={(accelerator, conflict) =>
                replaceQuicklinkHotkeyConflict(accelerator, conflict)}
              disabled={saving}
            />
          </div>
        </div>
        {#if editingQuicklink && editingQuicklink.useCount > 0}
          <div class="usage-reset">
            <span class="subtitle">
              {t('quicklink.usageLine', {
                count: editingQuicklink.useCount,
                time: editingQuicklink.lastUsedAt ? relativeTime(editingQuicklink.lastUsedAt) : '—',
              })}
            </span>
            <button
              type="button"
              class="btn small"
              disabled={busy}
              onclick={() => editingId && void resetUsage(editingId)}
            >
              {t('quicklink.resetUsage')}
            </button>
          </div>
        {/if}
      </div>
      {/if}
    </div>
    {#if formError}
      <div class="form-error">{formError}</div>
    {/if}
    {#snippet footer()}
      <button type="button" class="btn" onclick={closeModal} disabled={saving}>{t('common.cancel')}</button>
      <button type="button" class="btn primary" onclick={() => void save()} disabled={saving}>
        {saving ? t('common.saving') : t('common.save')}
      </button>
    {/snippet}
  </Modal>
{/if}

{#if pendingDelete}
  <ConfirmDialog
    title={t('confirm.title')}
    message={t('quicklink.deleteConfirm', { title: pendingDelete.title })}
    confirmLabel={t('common.delete')}
    danger
    onconfirm={() => void confirmRemove()}
    oncancel={() => (pendingDelete = null)}
  />
{/if}

<style>
  .page {
    display: flex;
    flex-direction: column;
    gap: 20px;
  }

  .page-header {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 20px;
  }

  h1 {
    margin: 0;
    font-size: 22px;
    font-weight: 650;
    line-height: 1.25;
    letter-spacing: -0.02em;
    color: var(--fg);
  }

  .desc {
    margin: 6px 0 0;
    font-size: 13px;
    line-height: 1.5;
    color: var(--fg-muted);
  }

  .header-actions {
    display: flex;
    align-items: center;
    flex: none;
    gap: 8px;
  }

  .notice {
    padding: 9px 12px;
    border-radius: 9px;
    background: var(--surface-soft);
    font-size: 12px;
    line-height: 1.5;
    color: var(--fg-muted);
    overflow-wrap: anywhere;
  }

  .btn {
    height: 32px;
    padding: 0 13px;
    border: 1px solid var(--field-border);
    border-radius: 9px;
    background: var(--bg-card);
    color: var(--fg);
    font: inherit;
    font-size: 12.5px;
    font-weight: 500;
    white-space: nowrap;
    cursor: default;
    transition: background 0.12s ease, border-color 0.12s ease, box-shadow 0.12s ease, filter 0.12s ease;
  }

  .btn:hover:not(:disabled) {
    background: var(--hover-bg);
    border-color: var(--kbd-border);
  }

  .btn:disabled {
    opacity: 0.45;
  }

  .btn.primary {
    border-color: transparent;
    background: var(--accent);
    color: var(--accent-text);
    font-weight: 600;
    box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.18), 0 1px 2px rgba(0, 0, 0, 0.08);
  }

  .btn.primary:hover:not(:disabled) {
    background: var(--accent);
    border-color: transparent;
    filter: brightness(1.05);
  }

  .btn.small {
    height: 28px;
    padding: 0 9px;
    border-radius: 8px;
    font-size: 11.5px;
    box-shadow: none;
  }

  .state {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 10px;
    padding: 40px 16px;
    border: 1px dashed var(--line-soft);
    border-radius: 14px;
    font-size: 13px;
    color: var(--fg-muted);
  }

  .state.error {
    border-style: solid;
  }

  .state.error,
  .form-error {
    color: var(--accent-danger);
  }

  .cards {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .q-card {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    align-items: center;
    gap: 12px;
    padding: 12px 14px;
    border: 1px solid var(--line-soft);
    border-radius: 14px;
    background: var(--bg-card);
    box-shadow: var(--card-shadow);
    transition:
      border-color 0.12s ease,
      background 0.12s ease;
  }

  .q-card:hover {
    border-color: var(--kbd-border);
    background: var(--surface-soft);
  }

  .q-icon {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex: none;
    width: 42px;
    height: 42px;
    border-radius: 12px;
    box-shadow:
      inset 0 1px 0 rgba(255, 255, 255, 0.18),
      0 2px 6px -2px rgba(0, 0, 0, 0.35);
  }

  .q-icon.has-favicon {
    background: #fff;
    box-shadow: inset 0 0 0 1px rgba(20, 20, 24, 0.06);
  }

  .favicon {
    display: block;
    width: 26px;
    height: 26px;
    border-radius: 7px;
    object-fit: contain;
  }

  .q-main {
    display: flex;
    flex-direction: column;
    gap: 3px;
    min-width: 0;
  }

  .q-top {
    display: flex;
    align-items: center;
    gap: 7px;
    min-width: 0;
    flex-wrap: wrap;
    row-gap: 3px;
  }

  .q-name {
    font-size: 14px;
    font-weight: 600;
    line-height: 1.3;
    color: var(--fg);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    max-width: 100%;
  }

  .alias-chip {
    flex: none;
    padding: 1px 7px;
    border: 1px solid var(--kbd-border);
    border-radius: 6px;
    background: var(--kbd-bg);
    color: var(--fg-muted);
    font-family: var(--font-mono);
    font-size: 11px;
    line-height: 16px;
  }

  .kind-tag {
    flex: none;
    padding: 1px 7px;
    border-radius: 999px;
    background: var(--surface-soft);
    color: var(--fg-subtle);
    font-size: 10.5px;
    line-height: 16px;
  }

  .badge {
    flex: none;
    padding: 1px 7px;
    border-radius: 999px;
    background: var(--accent-soft);
    color: var(--accent);
    font-size: 10.5px;
    font-weight: 600;
    line-height: 16px;
  }

  .hotkey-chip {
    flex: none;
    padding: 1px 6px;
    border: 1px solid var(--kbd-border);
    border-radius: 5px;
    background: var(--kbd-bg);
    color: var(--fg-muted);
    font-family: var(--font-ui);
    font-size: 10.5px;
    line-height: 16px;
  }

  .q-subtitle {
    font-size: 11.5px;
    color: var(--fg-muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .q-target {
    display: flex;
    align-items: center;
    gap: 5px;
    min-width: 0;
    font-family: var(--font-mono);
    font-size: 11px;
    color: var(--fg-subtle);
  }

  .target-browser {
    display: inline-flex;
    flex: none;
    align-items: center;
  }

  .q-target-text {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .q-usage {
    font-size: 10.5px;
    color: var(--fg-subtle);
  }

  .q-actions {
    position: relative;
    display: flex;
    flex: none;
  }

  .menu-trigger {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 34px;
    height: 34px;
    padding: 0;
    border: 1px solid var(--line-soft);
    border-radius: 10px;
    background: var(--surface-soft);
    color: var(--fg-muted);
    cursor: pointer;
    transition:
      background 0.12s ease,
      border-color 0.12s ease,
      color 0.12s ease;
  }

  .menu-trigger:hover,
  .menu-trigger[aria-expanded='true'] {
    border-color: var(--kbd-border);
    background: var(--hover-bg);
    color: var(--fg);
  }

  .q-menu {
    position: absolute;
    top: calc(100% + 6px);
    right: 0;
    z-index: 30;
    display: flex;
    flex-direction: column;
    gap: 1px;
    min-width: 172px;
    padding: 5px;
    border: 1px solid var(--line-soft);
    border-radius: 11px;
    background: var(--bg-card);
    box-shadow:
      0 2px 6px rgba(0, 0, 0, 0.1),
      0 14px 34px -10px var(--shadow-color);
  }

  .menu-item {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    height: 32px;
    padding: 0 9px;
    border: none;
    border-radius: 7px;
    background: transparent;
    color: var(--fg);
    font: inherit;
    font-size: 12.5px;
    text-align: left;
    cursor: pointer;
    white-space: nowrap;
    transition: background 0.1s ease;
  }

  .menu-item :global(svg) {
    flex: none;
    color: var(--fg-muted);
  }

  .menu-item:hover:not(:disabled) {
    background: var(--hover-bg);
  }

  .menu-item:disabled {
    opacity: 0.34;
  }

  .menu-item.active-star :global(svg) {
    color: var(--accent);
  }

  .menu-item.danger {
    color: var(--accent-danger);
  }

  .menu-item.danger :global(svg) {
    color: currentColor;
  }

  .menu-item.danger:hover:not(:disabled) {
    background: rgba(217, 48, 37, 0.08);
  }

  .menu-sep {
    height: 1px;
    margin: 4px 4px;
    background: var(--separator);
  }

  .subtitle {
    font-size: 11.5px;
    color: var(--fg-subtle);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .field {
    display: flex;
    flex-direction: column;
    gap: 7px;
    font-size: 12px;
    font-weight: 500;
    color: var(--fg-muted);
  }

  .field-label-row {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 8px;
  }

  .field-aside {
    font-size: 11.5px;
    font-weight: 400;
    color: var(--fg-subtle);
  }

  .field input,
  .field textarea {
    width: 100%;
    border: 1px solid var(--field-border);
    border-radius: 9px;
    background: var(--field-bg);
    color: var(--fg);
    font: inherit;
    font-weight: 400;
    font-size: 13px;
    outline: none;
    transition: border-color 0.12s ease, box-shadow 0.12s ease;
  }

  .field input {
    height: 36px;
    padding: 0 11px;
  }

  .field textarea {
    min-height: 86px;
    padding: 10px 11px;
    font-family: var(--font-mono);
    font-size: 12px;
    line-height: 1.55;
    resize: vertical;
  }

  .field input::placeholder,
  .field textarea::placeholder {
    color: var(--fg-subtle);
  }

  .field input:hover:not(:focus),
  .field textarea:hover:not(:focus) {
    border-color: var(--kbd-border);
  }

  .field input:focus,
  .field textarea:focus {
    outline: none;
    border-color: var(--accent);
    box-shadow: 0 0 0 3px var(--accent-ring);
  }

  .advanced-section {
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding-top: 12px;
    border-top: 1px solid var(--separator);
  }

  .advanced-toggle {
    display: inline-flex;
    align-items: center;
    align-self: flex-start;
    gap: 7px;
    height: 24px;
    padding: 0 2px;
    border: none;
    border-radius: 6px;
    background: transparent;
    color: var(--fg-muted);
    font: inherit;
    font-size: 12px;
    font-weight: 500;
    cursor: pointer;
    transition: color 0.12s ease;
  }

  .advanced-toggle:hover {
    color: var(--fg);
  }

  .advanced-chevron {
    flex: none;
    width: 6px;
    height: 6px;
    border-right: 1.5px solid currentColor;
    border-bottom: 1.5px solid currentColor;
    transform: rotate(-45deg);
    transition: transform 0.15s ease;
  }

  .advanced-chevron.open {
    transform: rotate(45deg);
  }

  .advanced {
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  .icon-picker {
    display: flex;
    flex-wrap: wrap;
    gap: 7px;
  }

  .icon-choice {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 34px;
    height: 34px;
    padding: 0;
    border: 1px solid transparent;
    border-radius: 9px;
    background: var(--field-bg);
    color: var(--fg-muted);
    font: inherit;
    font-size: 11.5px;
    font-weight: 500;
    cursor: default;
    transition: background 0.12s ease, border-color 0.12s ease, color 0.12s ease;
  }

  .icon-choice:hover {
    color: var(--fg);
  }

  .icon-choice.text-choice {
    width: auto;
    padding: 0 11px;
  }

  .icon-choice.selected {
    border-color: var(--accent);
    background: var(--accent-soft);
    color: var(--accent);
  }

  .placeholder-row {
    display: flex;
    gap: 6px;
  }

  .token-btn {
    height: 24px;
    padding: 0 9px;
    border: 1px solid transparent;
    border-radius: 7px;
    background: var(--chip-bg);
    color: var(--fg-muted);
    font-family: var(--font-mono);
    font-size: 11.5px;
    cursor: default;
    transition: background 0.12s ease, color 0.12s ease;
  }

  .token-btn:hover {
    background: var(--accent-soft);
    color: var(--accent);
  }

  .preview-box {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px 12px;
    border: 1px solid var(--line-soft);
    border-radius: 10px;
    background: var(--surface-soft);
  }

  .preview-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    font-size: 11.5px;
    color: var(--fg-muted);
  }

  .sample-field {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .sample-field input {
    width: 120px;
    height: 26px;
    padding: 0 8px;
    border: 1px solid var(--field-border);
    border-radius: 7px;
    background: var(--field-bg);
    color: var(--fg);
    font: inherit;
    font-size: 11.5px;
    outline: none;
  }

  .sample-field input:focus {
    border-color: var(--accent);
    box-shadow: 0 0 0 2px var(--accent-ring);
  }

  .preview-text {
    font-family: var(--font-mono);
    font-size: 11.5px;
    line-height: 1.5;
    color: var(--fg);
    word-break: break-all;
  }

  .fallback-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
  }

  .fallback-text {
    display: flex;
    flex-direction: column;
    gap: 2px;
    font-size: 12.5px;
    color: var(--fg);
  }

  .hotkey-row {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .usage-reset {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
  }

  .hint {
    margin: 0;
    font-size: 11.5px;
    line-height: 1.5;
    color: var(--fg-subtle);
  }

  .form-error {
    padding: 8px 11px;
    border-radius: 9px;
    background: rgba(217, 48, 37, 0.08);
    font-size: 12px;
    line-height: 1.5;
  }
</style>
