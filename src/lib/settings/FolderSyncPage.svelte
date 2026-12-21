<script lang="ts">
  import { t } from '../i18n/index.svelte.js';
  import { onMount } from 'svelte';
  import { folderSyncStore } from '../stores/folderSync.svelte';
  import { errorText } from '../services/ipc';
  import Switch from '../components/settings/Switch.svelte';

  const CATEGORIES = $derived([
    {
      id: 'quicklinks',
      label: t('folderSyncPage.catQuicklinks'),
      desc: t('folderSyncPage.catQuicklinksDesc'),
    },
    {
      id: 'themes',
      label: t('folderSyncPage.catThemes'),
      desc: t('folderSyncPage.catThemesDesc'),
    },
  ]);

  const config = $derived(folderSyncStore.config);
  let peersCount = $state<number | null>(null);
  let peersForPath = $state<string | null>(null);
  let busy = $state(false);
  let localError = $state<string | null>(null);

  async function refreshPeers(path: string | null) {
    if (!path) {
      peersCount = null;
      peersForPath = null;
      return;
    }
    try {
      const report = await folderSyncStore.validate(path);
      peersCount = report.peers.length;
      peersForPath = path;
    } catch {
      peersCount = null;
      peersForPath = path;
    }
  }

  onMount(() => {
    folderSyncStore
      .refreshConfig()
      .then((cfg) => refreshPeers(cfg.folderPath))
      .catch((err) => (localError = errorText(err)));
  });

  async function toggleEnabled() {
    if (!config || busy) return;
    busy = true;
    localError = null;
    try {
      await folderSyncStore.updateConfig({ enabled: !config.enabled });
    } catch (err) {
      localError = errorText(err);
    } finally {
      busy = false;
    }
  }

  async function chooseFolder() {
    if (busy) return;
    busy = true;
    localError = null;
    try {
      const path = await folderSyncStore.pickFolder();
      await refreshPeers(path);
    } catch (err) {
      localError = errorText(err);
    } finally {
      busy = false;
    }
  }

  async function toggleCategory(id: string) {
    if (!config || busy) return;
    busy = true;
    localError = null;
    try {
      const next = config.categories.includes(id)
        ? config.categories.filter((category) => category !== id)
        : [...config.categories, id];
      await folderSyncStore.updateConfig({ categories: next });
    } catch (err) {
      localError = errorText(err);
    } finally {
      busy = false;
    }
  }

  async function syncNow() {
    await folderSyncStore.syncNow();
  }

  function formatTime(ts: number | null | undefined): string {
    if (!ts) return t('folderSyncPage.never');
    return new Date(ts).toLocaleString();
  }
</script>

<div class="page">
  <header class="page-header">
    <div>
      <h1>{t('folderSyncPage.title')}</h1>
      <p class="desc">{t('folderSyncPage.desc')}</p>
    </div>
  </header>

  <div class="banner">
    {t('folderSyncPage.banner')}
  </div>

  {#if !config}
    <div class="state">{t('common.loading')}</div>
  {:else}
    <section class="card">
      <div class="row" data-setting-id="folder-sync-enable">
        <div class="row-text">
          <span class="row-title">{t('folderSyncPage.enable')}</span>
          <span class="row-desc">{t('folderSyncPage.enableDesc')}</span>
        </div>
        <Switch
          checked={config.enabled}
          onchange={() => void toggleEnabled()}
          disabled={busy}
          label={t('folderSyncPage.enable')}
        />
      </div>

      <div class="row" data-setting-id="folder-sync-folder">
        <div class="row-text">
          <span class="row-title">{t('folderSyncPage.folder')}</span>
          <span class="row-desc">{t('folderSyncPage.folderDesc')}</span>
        </div>
        <button type="button" class="btn" onclick={() => void chooseFolder()} disabled={busy}>
          {config.folderPath ? t('folderSyncPage.change') : t('folderSyncPage.choose')}
        </button>
      </div>

      {#if config.folderPath}
        <div class="folder-meta">
          <span class="folder-path" title={config.folderPath}>{config.folderPath}</span>
          <span class="peers">
            {#if peersForPath === config.folderPath && peersCount !== null}
              {peersCount > 0 ? t('folderSyncPage.peersFound', { count: peersCount }) : t('folderSyncPage.noPeers')}
            {:else if peersForPath === config.folderPath}
              {t('folderSyncPage.unreadable')}
            {:else}
              {t('folderSyncPage.checking')}
            {/if}
          </span>
        </div>
      {/if}

      <div class="row-block" data-setting-id="folder-sync-categories">
        <span class="row-title">{t('folderSyncPage.categories')}</span>
        <div class="categories">
          {#each CATEGORIES as category (category.id)}
            <label class="category">
              <input
                type="checkbox"
                checked={config.categories.includes(category.id)}
                onchange={() => void toggleCategory(category.id)}
                disabled={busy}
              />
              <span class="category-text">
                <span class="category-name">{category.label}</span>
                <span class="category-desc">{category.desc}</span>
              </span>
            </label>
          {/each}
        </div>
      </div>

      <div class="row" data-setting-id="folder-sync-now">
        <div class="row-text">
          <span class="row-title">{t('folderSyncPage.syncNow')}</span>
          <span class="row-desc">
            {t('folderSyncPage.lastSyncLine', { time: formatTime(config.lastSyncedAtMs), id: config.deviceId.slice(0, 8) })}
          </span>
        </div>
        <button
          type="button"
          class="btn primary"
          onclick={() => void syncNow()}
          disabled={busy || folderSyncStore.status === 'syncing' || !folderSyncStore.isReady()}
        >
          {folderSyncStore.status === 'syncing' ? t('folderSyncPage.syncing') : t('folderSyncPage.syncNow')}
        </button>
      </div>
    </section>

    {#if folderSyncStore.lastReport}
      <div class="meta">
        {t('folderSyncPage.lastReport', {
          applied: folderSyncStore.lastReport.appliedRecords.length,
          peers: folderSyncStore.lastReport.peerCount,
        })}
        {#if folderSyncStore.lastReport.conflicts > 0}
          · <span class="warn">{t('folderSyncPage.conflicts', { count: folderSyncStore.lastReport.conflicts })}</span>
        {/if}
        {#if folderSyncStore.lastReport.warnings.length > 0}
          · <span class="warn">{t('folderSyncPage.warnings', { count: folderSyncStore.lastReport.warnings.length })}</span>
          <ul class="warnings">
            {#each folderSyncStore.lastReport.warnings as warning (warning)}
              <li>{warning}</li>
            {/each}
          </ul>
        {/if}
      </div>
    {/if}

    {#if folderSyncStore.lastError}
      <div class="message error">{folderSyncStore.lastError}</div>
    {/if}
    {#if localError}
      <div class="message error">{localError}</div>
    {/if}
  {/if}
</div>

<style>
  .page {
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .page-header h1 {
    margin: 0;
    font-size: 17px;
    font-weight: 600;
  }

  .desc {
    margin: 4px 0 0;
    font-size: 12px;
    color: var(--fg-muted);
  }

  .banner {
    padding: 10px 12px;
    border: 1px solid rgba(255, 149, 0, 0.3);
    border-radius: 8px;
    background: rgba(255, 149, 0, 0.1);
    color: var(--fg);
    font-size: 12px;
    line-height: 1.6;
  }

  .state {
    padding: 32px 0;
    font-size: 13px;
    color: var(--fg-muted);
  }

  .card {
    display: flex;
    flex-direction: column;
    border: 1px solid var(--line-soft);
    border-radius: 8px;
    overflow: hidden;
  }

  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    padding: 12px 14px;
    border-top: 1px solid var(--separator);
  }

  .row:first-child,
  .row-block + .row {
    border-top: 1px solid var(--separator);
  }

  .row:first-child {
    border-top: none;
  }

  .row-block {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 12px 14px;
    border-top: 1px solid var(--separator);
  }

  .row-text {
    display: flex;
    flex-direction: column;
    gap: 3px;
    min-width: 0;
  }

  .row-title {
    font-size: 13px;
  }

  .row-desc {
    font-size: 11px;
    color: var(--fg-muted);
  }

  .btn {
    flex: none;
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

  .folder-meta {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 0 14px 12px;
    font-size: 11px;
    color: var(--fg-muted);
  }

  .folder-path {
    font-family: var(--font-mono);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    min-width: 0;
  }

  .peers {
    flex: none;
    margin-left: auto;
  }

  .categories {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .category {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    font-size: 12px;
    cursor: default;
  }

  .category input {
    margin-top: 2px;
  }

  .category-text {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .category-name {
    color: var(--fg);
  }

  .category-desc {
    font-size: 11px;
    color: var(--fg-muted);
  }

  .meta {
    padding: 0 2px;
    font-size: 12px;
    color: var(--fg-muted);
    line-height: 1.7;
  }

  .warn {
    color: var(--accent-warning, #ffb44d);
  }

  .warnings {
    margin: 4px 0 0;
    padding-left: 18px;
    font-size: 11px;
    color: var(--fg-muted);
  }

  .message.error {
    font-size: 12px;
    color: var(--accent-danger);
  }
</style>
