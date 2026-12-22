<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { api, errorText } from '../services/ipc';
  import Icon from '../components/Icon.svelte';
  import Modal from '../components/settings/Modal.svelte';
  import ConfirmDialog from '../components/settings/ConfirmDialog.svelte';
  import Select from '../components/settings/Select.svelte';
  import Switch from '../components/settings/Switch.svelte';
  import KeyRecorder from '../components/settings/KeyRecorder.svelte';
  import { showSettingsToast } from './toast.svelte.js';
  import { t } from '../i18n/index.svelte.js';
  import { relativeTime } from '../format';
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

  let quicklinks = $state<Quicklink[]>([]);
  let loading = $state(true);
  let loadError = $state<string | null>(null);

  let notice = $state<string | null>(null);
  let transferBusy = $state(false);
  let busy = $state(false);
  let pendingDelete = $state<Quicklink | null>(null);

  let modalOpen = $state(false);
  let editingId = $state<string | null>(null);
  let formKeyword = $state('');
  let formTitle = $state('');
  let formSubtitle = $state('');
  let formIcon = $state('');
  let formHotkey = $state<string | null>(null);
  let formIsFallback = $state(false);
  let formKind = $state<QuicklinkKind>('search');
  let formTarget = $state('');
  let formSampleArg = $state('rust');
  let formError = $state<string | null>(null);
  let saving = $state(false);
  let targetInputEl = $state<HTMLInputElement | null>(null);

  const editingQuicklink = $derived(
    editingId ? (quicklinks.find((item) => item.id === editingId) ?? null) : null,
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
    formKeyword = '';
    formTitle = '';
    formSubtitle = '';
    formIcon = '';
    formHotkey = null;
    formIsFallback = false;
    formKind = 'search';
    formTarget = '';
    formSampleArg = 'rust';
    formError = null;
    modalOpen = true;
  }

  function openEdit(quicklink: Quicklink) {
    editingId = quicklink.id;
    formKeyword = quicklink.keyword;
    formTitle = quicklink.title;
    formSubtitle = quicklink.subtitle ?? '';
    formIcon = quicklink.icon ?? '';
    formHotkey = quicklink.hotkey ?? null;
    formIsFallback = quicklink.isFallback;
    formKind = quicklink.kind;
    formTarget = quicklink.target;
    formSampleArg = 'rust';
    formError = null;
    modalOpen = true;
  }

  function closeModal() {
    if (saving) return;
    modalOpen = false;
    formError = null;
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
    const input: QuicklinkInput = {
      keyword: formKeyword,
      title: formTitle,
      subtitle: formSubtitle.trim() || null,
      icon: formIcon.trim() || null,
      hotkey: formHotkey,
      kind: formKind,
      target: formTarget,
    };
    try {
      const saved = editingId
        ? await api.quicklinkUpdate(editingId, input)
        : await api.quicklinkCreate(input);
      const wantFallback = formKind === 'search' && formIsFallback;
      if (saved && Boolean(saved.isFallback) !== wantFallback) {
        await api.quicklinkSetFallback(saved.id, wantFallback);
      }
      modalOpen = false;
      await load();
    } catch (err) {
      formError = errorText(err);
    } finally {
      saving = false;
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
    <div class="table" data-setting-id="quicklinks-list">
      <div class="row head">
        <span>{t('quicklink.colName')}</span>
        <span>{t('quicklink.colKeyword')}</span>
        <span>{t('quicklink.field.type')}</span>
        <span>{t('quicklink.field.target')}</span>
        <span></span>
      </div>
      {#each quicklinks as quicklink, index (quicklink.id)}
        <div class="row">
          <span class="cell-title">
            <span class="kind-icon"><Icon name={displayIcon(quicklink)} size={16} /></span>
            <span class="names">
              <span class="name-line">
                <span class="name">{quicklink.title}</span>
                {#if quicklink.isFallback}
                  <span class="badge">{t('quicklink.fallbackBadge')}</span>
                {/if}
              </span>
              {#if quicklink.subtitle}
                <span class="subtitle">{quicklink.subtitle}</span>
              {/if}
              {#if quicklink.useCount > 0 && quicklink.lastUsedAt}
                <span class="usage">
                  {t('quicklink.usageLine', {
                    count: quicklink.useCount,
                    time: relativeTime(quicklink.lastUsedAt),
                  })}
                </span>
              {/if}
            </span>
          </span>
          <span class="keyword-cell"><code class="chip">{quicklink.keyword}</code></span>
          <span class="muted">{KIND_META[quicklink.kind].label}</span>
          <span class="target" title={quicklink.target}>{quicklink.target}</span>
          <span class="actions">
            <button
              type="button"
              class="btn small icon-btn"
              title={t('quicklink.moveUp')}
              aria-label={t('quicklink.moveUp')}
              disabled={busy || index === 0}
              onclick={() => void move(quicklink, 'up')}
            >
              ↑
            </button>
            <button
              type="button"
              class="btn small icon-btn"
              title={t('quicklink.moveDown')}
              aria-label={t('quicklink.moveDown')}
              disabled={busy || index === quicklinks.length - 1}
              onclick={() => void move(quicklink, 'down')}
            >
              ↓
            </button>
            {#if quicklink.kind === 'search'}
              <button
                type="button"
                class={['btn small icon-btn', quicklink.isFallback && 'active-star']}
                title={t('quicklink.field.fallback')}
                aria-label={t('quicklink.field.fallback')}
                disabled={busy}
                onclick={() => void setFallback(quicklink, !quicklink.isFallback)}
              >
                {quicklink.isFallback ? '★' : '☆'}
              </button>
            {/if}
            <button type="button" class="btn small" onclick={() => openEdit(quicklink)}>{t('common.edit')}</button>
            <button type="button" class="btn small danger" onclick={() => void remove(quicklink)}>{t('common.delete')}</button>
          </span>
        </div>
      {/each}
    </div>
  {/if}
</div>

{#if modalOpen}
  <Modal title={editingId ? t('quicklink.modal.edit') : t('quicklink.modal.create')} onclose={closeModal}>
    <label class="field">
      <span>{t('quicklink.field.keyword')}</span>
      <input
        bind:value={formKeyword}
        placeholder={t('quicklink.field.keywordPlaceholder')}
        spellcheck="false"
        autocomplete="off"
      />
    </label>
    <label class="field">
      <span>{t('quicklink.field.name')}</span>
      <input bind:value={formTitle} placeholder={t('quicklink.field.namePlaceholder')} />
    </label>
    <div class="field">
      <span>{t('quicklink.field.type')}</span>
      <Select
        bind:value={formKind}
        options={KIND_OPTIONS}
        onchange={() => {
          if (formKind !== 'search') formIsFallback = false;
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
    <div class="field">
      <span>{t('quicklink.field.target')}</span>
      <input
        bind:this={targetInputEl}
        bind:value={formTarget}
        placeholder={KIND_META[formKind].placeholder}
        spellcheck="false"
        autocomplete="off"
      />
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
    </div>
    <p class="hint">{KIND_META[formKind].hint}</p>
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
          onclear={() => (formHotkey = null)}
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
    gap: 16px;
  }

  .header-actions {
    display: flex;
    gap: 8px;
    flex: none;
  }

  .notice {
    font-size: 12px;
    color: var(--fg-muted);
    overflow-wrap: anywhere;
  }

  .page-header {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 16px;
  }

  h1 {
    margin: 0;
    font-size: 17px;
    font-weight: 600;
  }

  .desc {
    margin: 4px 0 0;
    font-size: 12px;
    color: var(--fg-muted);
  }

  .btn {
    height: 28px;
    padding: 0 12px;
    border: 1px solid var(--kbd-border);
    border-radius: 6px;
    background: var(--chip-bg);
    color: var(--fg);
    font: inherit;
    font-size: 12px;
    cursor: default;
  }

  .btn:hover:not(:disabled) {
    background: var(--hover-bg);
  }

  .btn:disabled {
    opacity: 0.5;
  }

  .btn.primary {
    border-color: transparent;
    background: var(--accent);
    color: var(--accent-text);
    font-weight: 600;
  }

  .btn.small {
    height: 24px;
    padding: 0 8px;
    font-size: 11px;
  }

  .btn.icon-btn {
    width: 24px;
    padding: 0;
  }

  .btn.active-star {
    color: var(--accent);
    border-color: var(--accent);
  }

  .btn.danger {
    color: var(--accent-danger);
  }

  .state {
    padding: 32px 0;
    font-size: 13px;
    color: var(--fg-muted);
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .state.error,
  .form-error {
    color: var(--accent-danger);
  }

  .table {
    display: flex;
    flex-direction: column;
    border: 1px solid var(--line-soft);
    border-radius: 8px;
    overflow: hidden;
  }

  .row {
    display: grid;
    grid-template-columns: minmax(100px, 1.2fr) 72px 48px minmax(0, 1.3fr) 176px;
    align-items: center;
    gap: 12px;
    min-height: 44px;
    padding: 6px 12px;
    border-top: 1px solid var(--chip-bg);
    font-size: 12px;
  }

  .row.head {
    border-top: none;
    min-height: 32px;
    background: var(--surface-soft);
    color: var(--fg-subtle);
    font-size: 11px;
  }

  .cell-title {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }

  .kind-icon {
    display: flex;
    flex: none;
    color: var(--fg-muted);
  }

  .names {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  .name-line {
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
  }

  .name {
    font-size: 13px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .badge {
    flex: none;
    padding: 1px 6px;
    border-radius: 999px;
    background: var(--sel-bg);
    color: var(--accent);
    font-size: 10px;
  }

  .subtitle {
    font-size: 11px;
    color: var(--fg-subtle);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .usage {
    font-size: 10px;
    color: var(--fg-subtle);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .keyword-cell {
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
  }

  .chip {
    max-width: 100%;
    padding: 1px 5px;
    border-radius: 4px;
    background: var(--chip-bg);
    color: var(--fg-muted);
    font-family: var(--font-mono);
    font-size: 11px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .muted {
    color: var(--fg-muted);
  }

  .target {
    font-family: var(--font-mono);
    font-size: 11px;
    color: var(--fg-muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .actions {
    display: flex;
    justify-content: flex-end;
    gap: 5px;
  }

  .field {
    display: flex;
    flex-direction: column;
    gap: 6px;
    font-size: 12px;
    color: var(--fg-muted);
  }

  .field input {
    height: 30px;
    padding: 0 8px;
    border: 1px solid rgba(255, 255, 255, 0.12);
    border-radius: 6px;
    background: var(--field-bg);
    color: var(--fg);
    font: inherit;
    font-size: 13px;
    outline: none;
  }

  .field input:focus {
    border-color: var(--accent);
  }

  .icon-picker {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .icon-choice {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 30px;
    height: 28px;
    padding: 0;
    border: 1px solid var(--kbd-border);
    border-radius: 6px;
    background: var(--field-bg);
    color: var(--fg-muted);
    font: inherit;
    font-size: 11px;
    cursor: default;
  }

  .icon-choice.text-choice {
    width: auto;
    padding: 0 8px;
  }

  .icon-choice.selected {
    border-color: var(--accent);
    background: var(--sel-bg);
    color: var(--accent);
  }

  .placeholder-row {
    display: flex;
    gap: 6px;
  }

  .token-btn {
    height: 22px;
    padding: 0 8px;
    border: 1px solid var(--kbd-border);
    border-radius: 5px;
    background: var(--chip-bg);
    color: var(--fg-muted);
    font-family: var(--font-mono);
    font-size: 11px;
    cursor: default;
  }

  .token-btn:hover {
    color: var(--accent);
    border-color: var(--accent);
  }

  .preview-box {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 8px 10px;
    border: 1px solid var(--line-soft);
    border-radius: 6px;
    background: var(--surface-soft);
  }

  .preview-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    font-size: 11px;
    color: var(--fg-muted);
  }

  .sample-field {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .sample-field input {
    width: 120px;
    height: 24px;
    padding: 0 6px;
    border: 1px solid rgba(255, 255, 255, 0.12);
    border-radius: 5px;
    background: var(--field-bg);
    color: var(--fg);
    font: inherit;
    font-size: 11px;
    outline: none;
  }

  .preview-text {
    font-family: var(--font-mono);
    font-size: 11px;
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
    font-size: 12px;
    color: var(--fg-muted);
  }

  .hotkey-row {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .usage-reset {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
  }

  .hint {
    margin: -6px 0 0;
    font-size: 11px;
    color: var(--fg-subtle);
  }

  .form-error {
    font-size: 12px;
  }
</style>
