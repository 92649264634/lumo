<script lang="ts">
  import { onMount } from 'svelte';
  import { api, errorText } from '../services/ipc';
  import Icon from '../components/Icon.svelte';
  import Modal from '../components/settings/Modal.svelte';
  import Select from '../components/settings/Select.svelte';
  import { showSettingsToast } from './toast.svelte.js';
  import { t } from '../i18n/index.svelte.js';
  import type { Quicklink, QuicklinkInput, QuicklinkKind } from '../bindings';
  import type { IconName } from '../types';

  const KIND_ORDER: QuicklinkKind[] = ['search', 'link', 'app', 'file', 'command'];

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

  let modalOpen = $state(false);
  let editingId = $state<string | null>(null);
  let formKeyword = $state('');
  let formTitle = $state('');
  let formSubtitle = $state('');
  let formKind = $state<QuicklinkKind>('search');
  let formTarget = $state('');
  let formError = $state<string | null>(null);
  let saving = $state(false);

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
    formKind = 'search';
    formTarget = '';
    formError = null;
    modalOpen = true;
  }

  function openEdit(quicklink: Quicklink) {
    editingId = quicklink.id;
    formKeyword = quicklink.keyword;
    formTitle = quicklink.title;
    formSubtitle = quicklink.subtitle ?? '';
    formKind = quicklink.kind;
    formTarget = quicklink.target;
    formError = null;
    modalOpen = true;
  }

  function closeModal() {
    if (saving) return;
    modalOpen = false;
    formError = null;
  }

  async function save() {
    if (saving) return;
    saving = true;
    formError = null;
    const input: QuicklinkInput = {
      keyword: formKeyword,
      title: formTitle,
      subtitle: formSubtitle.trim() || null,
      kind: formKind,
      target: formTarget,
    };
    try {
      if (editingId) {
        await api.quicklinkUpdate(editingId, input);
      } else {
        await api.quicklinkCreate(input);
      }
      modalOpen = false;
      await load();
    } catch (err) {
      formError = errorText(err);
    } finally {
      saving = false;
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

  async function remove(quicklink: Quicklink) {
    if (!window.confirm(t('quicklink.deleteConfirm', { title: quicklink.title }))) return;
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
      {#each quicklinks as quicklink (quicklink.id)}
        <div class="row">
          <span class="cell-title">
            <span class="kind-icon"><Icon name={KIND_META[quicklink.kind].icon} size={16} /></span>
            <span class="names">
              <span class="name">{quicklink.title}</span>
              {#if quicklink.subtitle}
                <span class="subtitle">{quicklink.subtitle}</span>
              {/if}
            </span>
          </span>
          <span><code class="chip">{quicklink.keyword}</code></span>
          <span class="muted">{KIND_META[quicklink.kind].label}</span>
          <span class="target" title={quicklink.target}>{quicklink.target}</span>
          <span class="actions">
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
    <label class="field">
      <span>{t('quicklink.field.type')}</span>
      <Select bind:value={formKind} options={KIND_OPTIONS} />
    </label>
    <label class="field">
      <span>{t('quicklink.field.target')}</span>
      <input
        bind:value={formTarget}
        placeholder={KIND_META[formKind].placeholder}
        spellcheck="false"
        autocomplete="off"
      />
    </label>
    <p class="hint">{KIND_META[formKind].hint}</p>
    <label class="field">
      <span>{t('quicklink.field.subtitle')}</span>
      <input bind:value={formSubtitle} placeholder={t('quicklink.field.subtitlePlaceholder')} />
    </label>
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
    grid-template-columns: minmax(180px, 1.2fr) 100px 70px minmax(160px, 1.6fr) 110px;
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

  .name {
    font-size: 13px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .subtitle {
    font-size: 11px;
    color: var(--fg-subtle);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .chip {
    padding: 1px 5px;
    border-radius: 4px;
    background: var(--chip-bg);
    color: var(--fg-muted);
    font-family: var(--font-mono);
    font-size: 11px;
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
    gap: 6px;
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

  .hint {
    margin: -6px 0 0;
    font-size: 11px;
    color: var(--fg-subtle);
  }

  .form-error {
    font-size: 12px;
  }

</style>
