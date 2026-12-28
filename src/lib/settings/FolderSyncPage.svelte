<script lang="ts">
  import { t } from '../i18n/index.svelte.js';
  import { onMount } from 'svelte';
  import { folderSyncStore } from '../stores/folderSync.svelte';
  import { api, errorText } from '../services/ipc';
  import { showSettingsToast } from './toast.svelte.js';
  import Switch from '../components/settings/Switch.svelte';
  import PageHeader from '../components/settings/PageHeader.svelte';
  import SectionCard from '../components/settings/SectionCard.svelte';
  import SettingRow from '../components/settings/SettingRow.svelte';
  import Button from '../components/settings/Button.svelte';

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
    {
      id: 'snippets',
      label: t('folderSyncPage.catSnippets'),
      desc: t('folderSyncPage.catSnippetsDesc'),
    },
  ]);

  const config = $derived(folderSyncStore.config);
  const lastReport = $derived(folderSyncStore.lastReport);
  let peersCount = $state<number | null>(null);
  let peersForPath = $state<string | null>(null);
  let busy = $state(false);
  let localError = $state<string | null>(null);

  const peerState = $derived.by(() => {
    const path = config?.folderPath;
    if (!path) return null;
    if (peersForPath !== path) return { label: t('folderSyncPage.checking'), tone: 'muted' };
    if (peersCount === null) return { label: t('folderSyncPage.unreadable'), tone: 'warn' };
    if (peersCount > 0) {
      return { label: t('folderSyncPage.peersFound', { count: peersCount }), tone: 'ok' };
    }
    return { label: t('folderSyncPage.noPeers'), tone: 'muted' };
  });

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

  async function openFolder() {
    const path = config?.folderPath;
    if (!path) return;
    try {
      await api.openFolderPath(path);
    } catch (err) {
      localError = errorText(err);
    }
  }

  async function copyPath() {
    const path = config?.folderPath;
    if (!path) return;
    try {
      await api.copyText(path);
      showSettingsToast(t('folderSyncPage.pathCopied'));
    } catch (err) {
      localError = errorText(err);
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
  <PageHeader title={t('folderSyncPage.title')} description={t('folderSyncPage.desc')} />

  <details class="banner">
    <summary>{t('folderSyncPage.bannerTitle')}</summary>
    <p>{t('folderSyncPage.banner')}</p>
  </details>

  {#if !config}
    <div class="state">{t('common.loading')}</div>
  {:else}
    <SectionCard>
      <SettingRow
        title={t('folderSyncPage.enable')}
        description={t('folderSyncPage.enableDesc')}
        settingId="folder-sync-enable"
      >
        <Switch
          checked={config.enabled}
          onchange={() => void toggleEnabled()}
          disabled={busy}
          label={t('folderSyncPage.enable')}
        />
      </SettingRow>

      <SettingRow
        title={t('folderSyncPage.folder')}
        description={t('folderSyncPage.folderDesc')}
        settingId="folder-sync-folder"
      >
        <Button onclick={() => void chooseFolder()} disabled={busy}>
          {config.folderPath ? t('folderSyncPage.change') : t('folderSyncPage.choose')}
        </Button>
      </SettingRow>

      {#if config.folderPath}
        <div class="folder-meta">
          <div class="folder-line">
            <span class="folder-path" title={config.folderPath}>{config.folderPath}</span>
            {#if peerState}
              <span class={['peer-chip', peerState.tone]}>{peerState.label}</span>
            {/if}
          </div>
          <div class="folder-actions">
            <Button size="sm" onclick={() => void openFolder()}>
              {t('folderSyncPage.openFolder')}
            </Button>
            <Button size="sm" onclick={() => void copyPath()}>
              {t('folderSyncPage.copyPath')}
            </Button>
          </div>
        </div>
      {/if}

      <div class="block" data-setting-id="folder-sync-categories">
        <span class="block-title">{t('folderSyncPage.categories')}</span>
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

      <SettingRow
        title={t('folderSyncPage.syncNow')}
        description={t('folderSyncPage.lastSyncLine', {
          time: formatTime(config.lastSyncedAtMs),
          id: config.deviceId.slice(0, 8),
        })}
        settingId="folder-sync-now"
      >
        <Button
          variant="primary"
          onclick={() => void syncNow()}
          disabled={busy || folderSyncStore.status === 'syncing' || !folderSyncStore.isReady()}
        >
          {folderSyncStore.status === 'syncing'
            ? t('folderSyncPage.syncing')
            : t('folderSyncPage.syncNow')}
        </Button>
      </SettingRow>
    </SectionCard>

    {#if lastReport}
      <div class="report">
        <div class="report-summary">
          <span>
            {t('folderSyncPage.lastReport', {
              applied: lastReport.appliedRecords.length,
              peers: lastReport.peerCount,
            })}
          </span>
          {#if lastReport.conflicts > 0}
            <span class="report-chip warn">
              {t('folderSyncPage.conflicts', { count: lastReport.conflicts })}
            </span>
          {/if}
        </div>
        {#if lastReport.warnings.length > 0}
          <details class="warnings" open={lastReport.warnings.length <= 2}>
            <summary>{t('folderSyncPage.warnings', { count: lastReport.warnings.length })}</summary>
            <ul>
              {#each lastReport.warnings as warning (warning)}
                <li>{warning}</li>
              {/each}
            </ul>
          </details>
        {/if}
      </div>
    {/if}

    {#if folderSyncStore.lastError}
      <div class="error-banner" role="alert">
        <span>{folderSyncStore.lastError}</span>
        <div class="error-actions">
          {#if folderSyncStore.isReady()}
            <Button
              size="sm"
              onclick={() => void syncNow()}
              disabled={folderSyncStore.status === 'syncing'}
            >
              {t('common.retry')}
            </Button>
          {/if}
          <Button size="sm" onclick={() => folderSyncStore.clearError()}>
            {t('common.close')}
          </Button>
        </div>
      </div>
    {/if}
    {#if localError}
      <div class="error-banner" role="alert">
        <span>{localError}</span>
        <div class="error-actions">
          <Button size="sm" onclick={() => (localError = null)}>{t('common.close')}</Button>
        </div>
      </div>
    {/if}
  {/if}
</div>

<style>
  .page {
    display: flex;
    flex-direction: column;
    gap: 20px;
  }

  .banner {
    border: 1px solid rgba(255, 149, 0, 0.22);
    border-radius: 12px;
    background: var(--warning-bg);
    color: var(--fg);
    font-size: 12px;
    line-height: 1.55;
  }

  .banner summary {
    padding: 8px 12px;
    cursor: pointer;
    font-weight: 500;
    list-style-position: inside;
  }

  .banner p {
    margin: 0;
    padding: 0 12px 10px;
    color: var(--fg-muted);
  }

  .state {
    padding: 32px 0;
    font-size: 13px;
    color: var(--fg-muted);
  }

  .folder-meta {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 0 18px 15px;
  }

  .folder-line {
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 0;
  }

  .folder-path {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-family: var(--font-mono);
    font-size: 12px;
    color: var(--fg-muted);
  }

  .peer-chip,
  .report-chip {
    flex: none;
    padding: 2px 8px;
    border-radius: 999px;
    font-size: 11px;
    font-weight: 500;
    line-height: 1.4;
  }

  .peer-chip.ok {
    background: var(--success-bg);
    color: var(--success-fg);
  }

  .peer-chip.warn,
  .report-chip.warn {
    background: var(--warning-bg);
    color: var(--warning-fg);
  }

  .peer-chip.muted {
    background: var(--chip-bg);
    color: var(--fg-muted);
  }

  .folder-actions {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .block {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 15px 18px;
    border-top: 1px solid var(--separator);
  }

  .block-title {
    font-size: 13.5px;
    font-weight: 500;
    color: var(--fg);
  }

  .categories {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .category {
    display: flex;
    align-items: flex-start;
    gap: 9px;
    font-size: 12.5px;
    cursor: pointer;
  }

  .category input {
    margin-top: 2px;
    accent-color: var(--accent);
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
    font-size: 12px;
    line-height: 1.5;
    color: var(--fg-muted);
  }

  .report {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 0 2px;
    font-size: 12.5px;
    color: var(--fg-muted);
    line-height: 1.7;
  }

  .report-summary {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 8px;
  }

  .warnings summary {
    cursor: pointer;
    color: var(--warning-fg);
  }

  .warnings ul {
    margin: 4px 0 0;
    padding-left: 18px;
    font-size: 12px;
    line-height: 1.5;
    color: var(--fg-muted);
  }

  .error-banner {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 10px 12px;
    border: 1px solid rgba(217, 48, 37, 0.28);
    border-radius: 10px;
    background: rgba(217, 48, 37, 0.08);
    font-size: 12px;
    line-height: 1.5;
    color: var(--accent-danger);
    overflow-wrap: anywhere;
  }

  .error-actions {
    display: flex;
    flex: none;
    gap: 6px;
  }
</style>
