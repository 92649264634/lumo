<script lang="ts">
  import { onMount } from 'svelte';
  import { api, errorText } from '../services/ipc';
  import PageHeader from '../components/settings/PageHeader.svelte';
  import Button from '../components/settings/Button.svelte';
  import ConfirmDialog from '../components/settings/ConfirmDialog.svelte';
  import SnippetCard from '../components/settings/SnippetCard.svelte';
  import SnippetFormModal from './SnippetFormModal.svelte';
  import { showSettingsToast } from './toast.svelte.js';
  import { logFrontend } from '../services/frontendLog';
  import { t } from '../i18n/index.svelte.js';
  import type { Snippet } from '../bindings';

  let snippets = $state<Snippet[]>([]);
  let loading = $state(true);
  let loadError = $state<string | null>(null);
  let busy = $state(false);
  let pendingDelete = $state<Snippet | null>(null);
  let openMenuId = $state<string | null>(null);

  let modalOpen = $state(false);
  let editingId = $state<string | null>(null);

  const editingSnippet = $derived(
    editingId ? (snippets.find((item) => item.id === editingId) ?? null) : null,
  );

  async function load() {
    loading = true;
    loadError = null;
    try {
      snippets = await api.snippetList();
    } catch (err) {
      loadError = errorText(err);
      logFrontend('error', `snippet list load failed: ${loadError}`);
    } finally {
      loading = false;
    }
  }

  async function refresh() {
    try {
      snippets = await api.snippetList();
    } catch (err) {
      const detail = errorText(err);
      showSettingsToast(detail, 'error');
      logFrontend('warn', `snippet list refresh failed: ${detail}`);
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

  function openEdit(snippet: Snippet) {
    openMenuId = null;
    editingId = snippet.id;
    modalOpen = true;
  }

  function closeModal() {
    modalOpen = false;
    editingId = null;
  }

  async function handleSaved() {
    await refresh();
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

  async function move(snippet: Snippet, direction: 'up' | 'down') {
    if (busy) return;
    busy = true;
    try {
      snippets = await api.snippetMove(snippet.id, direction);
    } catch (err) {
      const detail = errorText(err);
      showSettingsToast(detail, 'error');
      logFrontend('warn', `snippet move failed: ${detail}`);
    } finally {
      busy = false;
    }
  }

  function remove(snippet: Snippet) {
    pendingDelete = snippet;
  }

  async function confirmRemove() {
    const snippet = pendingDelete;
    pendingDelete = null;
    if (!snippet) return;
    try {
      await api.snippetDelete(snippet.id);
      await refresh();
    } catch (err) {
      const detail = errorText(err);
      showSettingsToast(detail, 'error');
      logFrontend('warn', `snippet delete failed: ${detail}`);
    }
  }

  function handleCardAction(snippet: Snippet, action: 'up' | 'down' | 'edit' | 'delete') {
    openMenuId = null;
    switch (action) {
      case 'up':
        void move(snippet, 'up');
        break;
      case 'down':
        void move(snippet, 'down');
        break;
      case 'edit':
        openEdit(snippet);
        break;
      case 'delete':
        remove(snippet);
        break;
    }
  }
</script>

<svelte:window onclick={closeMenu} onkeydown={handleMenuKeydown} />

<div class="page">
  <PageHeader title={t('snippet.title')} description={t('snippet.desc')} stacked>
    <div class="header-actions">
      <Button variant="primary" onclick={openCreate}>{t('snippet.add')}</Button>
    </div>
  </PageHeader>

  {#if loading}
    <div class="state">{t('common.loading')}</div>
  {:else if loadError}
    <div class="state error">
      {loadError}
      <Button onclick={() => void load()}>{t('common.retry')}</Button>
    </div>
  {:else if snippets.length === 0}
    <div class="state">{t('snippet.empty')}</div>
  {:else}
    <div class="cards" data-setting-id="snippets-list">
      {#each snippets as snippet, index (snippet.id)}
        <SnippetCard
          {snippet}
          {index}
          total={snippets.length}
          menuOpen={openMenuId === snippet.id}
          {busy}
          ontogglemenu={() => toggleMenu(snippet.id)}
          onaction={(action) => handleCardAction(snippet, action)}
        />
      {/each}
    </div>
  {/if}
</div>

{#if modalOpen}
  <SnippetFormModal
    editing={editingSnippet}
    onclose={closeModal}
    onsaved={handleSaved}
  />
{/if}

{#if pendingDelete}
  <ConfirmDialog
    title={t('confirm.title')}
    message={t('snippet.deleteConfirm', { title: pendingDelete.title })}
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
