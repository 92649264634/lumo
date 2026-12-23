<script lang="ts">
  import { onMount } from 'svelte';
  import { api, errorText } from '../services/ipc';
  import PageHeader from '../components/settings/PageHeader.svelte';
  import Button from '../components/settings/Button.svelte';
  import ConfirmDialog from '../components/settings/ConfirmDialog.svelte';
  import QuicklinkCard from '../components/settings/QuicklinkCard.svelte';
  import QuicklinkFormModal from './QuicklinkFormModal.svelte';
  import { showSettingsToast } from './toast.svelte.js';
  import { faviconStore } from '../stores/faviconStore.svelte.js';
  import { t } from '../i18n/index.svelte.js';
  import { displayIcon, quicklinkIconUrl, type QuicklinkMenuAction } from './quicklinkMeta';
  import type { Quicklink } from '../bindings';

  let quicklinks = $state<Quicklink[]>([]);
  let loading = $state(true);
  let loadError = $state<string | null>(null);

  let notice = $state<string | null>(null);
  let transferBusy = $state(false);
  let busy = $state(false);
  let pendingDelete = $state<Quicklink | null>(null);
  let openMenuId = $state<string | null>(null);

  let modalOpen = $state(false);
  let editingId = $state<string | null>(null);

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
    openMenuId = null;
    editingId = null;
    modalOpen = true;
  }

  function openEdit(quicklink: Quicklink) {
    openMenuId = null;
    editingId = quicklink.id;
    modalOpen = true;
  }

  function closeModal() {
    modalOpen = false;
    editingId = null;
  }

  async function handleSaved() {
    await load();
    closeModal();
  }

  function toggleMenu(id: string) {
    openMenuId = openMenuId === id ? null : id;
  }

  function closeMenu() {
    openMenuId = null;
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
      showSettingsToast(t(id ? 'quicklink.usageResetToast' : 'quicklink.statsResetToast'));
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

  function handleCardAction(quicklink: Quicklink, action: QuicklinkMenuAction) {
    openMenuId = null;
    switch (action) {
      case 'up':
        void move(quicklink, 'up');
        break;
      case 'down':
        void move(quicklink, 'down');
        break;
      case 'fallback':
        void setFallback(quicklink, !quicklink.isFallback);
        break;
      case 'edit':
        openEdit(quicklink);
        break;
      case 'delete':
        remove(quicklink);
        break;
    }
  }
</script>

<svelte:window onclick={closeMenu} onkeydown={handleMenuKeydown} />

<div class="page">
  <PageHeader title={t('quicklink.title')} description={t('quicklink.desc')} stacked>
    <div class="header-actions" data-setting-id="quicklinks-import-export">
      <Button
        onclick={() => void resetUsage()}
        disabled={transferBusy || busy || quicklinks.length === 0}
      >
        {t('quicklink.resetStats')}
      </Button>
      <Button onclick={() => void exportFile()} disabled={transferBusy}>
        {t('quicklink.export')}
      </Button>
      <Button onclick={() => void importFile()} disabled={transferBusy}>
        {t('quicklink.import')}
      </Button>
      <Button variant="primary" onclick={openCreate}>{t('quicklink.add')}</Button>
    </div>
  </PageHeader>
  {#if notice}<div class="notice">{notice}</div>{/if}

  {#if loading}
    <div class="state">{t('common.loading')}</div>
  {:else if loadError}
    <div class="state error">
      {loadError}
      <Button onclick={() => void load()}>{t('common.retry')}</Button>
    </div>
  {:else if quicklinks.length === 0}
    <div class="state">{t('quicklink.empty')}</div>
  {:else}
    <div class="cards" data-setting-id="quicklinks-list">
      {#each quicklinks as quicklink, index (quicklink.id)}
        <QuicklinkCard
          {quicklink}
          icon={displayIcon(quicklink)}
          iconUrl={quicklinkIconUrl(quicklink)}
          favicon={faviconFor(quicklink)}
          {index}
          total={quicklinks.length}
          menuOpen={openMenuId === quicklink.id}
          {busy}
          ontogglemenu={() => toggleMenu(quicklink.id)}
          onaction={(action) => handleCardAction(quicklink, action)}
        />
      {/each}
    </div>
  {/if}
</div>

{#if modalOpen}
  <QuicklinkFormModal
    editing={editingQuicklink}
    {quicklinks}
    onclose={closeModal}
    onsaved={handleSaved}
    onchanged={load}
  />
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

  .header-actions {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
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
    color: var(--accent-danger);
  }

  .cards {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
</style>
