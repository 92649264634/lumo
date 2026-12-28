<script lang="ts">
  import { onMount } from 'svelte';
  import { listen } from '@tauri-apps/api/event';
  import { api, errorText } from '../services/ipc';
  import { settingsStore } from '../stores/settingsStore.svelte';
  import { showSettingsToast } from './toast.svelte.js';
  import { t } from '../i18n/index.svelte.js';
  import Icon from '../components/Icon.svelte';
  import PageHeader from '../components/settings/PageHeader.svelte';
  import SectionCard from '../components/settings/SectionCard.svelte';
  import SettingRow from '../components/settings/SettingRow.svelte';
  import Switch from '../components/settings/Switch.svelte';
  import Select from '../components/settings/Select.svelte';
  import Button from '../components/settings/Button.svelte';
  import ConfirmDialog from '../components/settings/ConfirmDialog.svelte';
  import Modal from '../components/settings/Modal.svelte';
  import ReleaseNotes from './ReleaseNotes.svelte';
  import { stripLeadingReleaseHeading } from '../markdown';
  import type { UpdateReleaseNotes, UpdateState } from '../bindings';

  let update = $state<UpdateState | null>(null);
  let pageError = $state<string | null>(null);
  let checking = $state(false);
  let busy = $state(false);
  let notesLoading = $state(false);
  let notes = $state<UpdateReleaseNotes | null>(null);
  let notesOpen = $state(false);
  let confirmInstall = $state(false);
  let installing = $state(false);

  const updateSettings = $derived(settingsStore.settings?.update ?? null);
  const notesMarkdown = $derived(
    notes ? stripLeadingReleaseHeading(notes.notes, notes.version) : '',
  );
  const channel = $derived(updateSettings?.channel ?? 'stable');
  const route = $derived(updateSettings?.downloadRoute ?? 'auto');
  const proxy = $derived(updateSettings?.proxy ?? 'gh-proxy.com');
  const statusBusy = $derived(
    checking || update?.status === 'checking' || update?.status === 'downloading',
  );
  const latestIsNewer = $derived(
    Boolean(update?.latest && update.latest.version !== update.currentVersion),
  );
  const channelLabel = $derived(
    channel === 'beta' ? t('update.channelBeta') : t('update.channelStable'),
  );

  const statusTone = $derived.by(() => {
    if (checking) return 'idle';
    switch (update?.status) {
      case 'up_to_date':
        return 'ok';
      case 'downloaded':
      case 'available':
        return 'ready';
      case 'error':
        return 'error';
      default:
        return 'idle';
    }
  });

  const statusTitle = $derived.by(() => {
    if (checking) return t('update.checking');
    if (!update) return t('update.loading');
    const version = update.latest?.version ?? '';
    switch (update.status) {
      case 'checking':
        return t('update.checking');
      case 'up_to_date':
        return t('update.upToDate');
      case 'available':
        return t('update.available', { version });
      case 'downloading':
        return t('update.downloading', { version });
      case 'downloaded':
        return t('update.downloadedReady');
      case 'error':
        return t('update.failedTitle');
      default:
        return t('update.notChecked');
    }
  });

  const currentLine = $derived(
    update
      ? t('update.currentVersion', { version: update.currentVersion, channel: channelLabel })
      : '',
  );

  const checkedLine = $derived.by(() => {
    if (!update) return '';
    if (!update.lastCheckedAt) return t('update.notCheckedHint');
    return t('update.lastChecked', {
      time: formatCheckedAt(update.lastCheckedAt),
      source: update.lastCheckSource || 'GitHub',
    });
  });

  const percent = $derived.by(() => {
    if (!update || update.totalBytes <= 0) return null;
    return Math.min(100, Math.max(0, Math.round((update.downloadedBytes / update.totalBytes) * 100)));
  });

  const progressLine = $derived.by(() => {
    if (!update || update.status !== 'downloading') return '';
    const version = update.latest?.version ?? '';
    if (percent === null) return t('update.progressUnknown', { version });
    return t('update.progress', {
      version,
      percent,
      downloaded: megabytes(update.downloadedBytes),
      total: megabytes(update.totalBytes),
    });
  });

  const checkButtonLabel = $derived(
    checking || update?.status === 'checking'
      ? t('update.checkingBtn')
      : update?.status === 'downloading'
        ? t('update.downloadingBtn')
        : t('update.checkNow'),
  );

  const canDownload = $derived(
    Boolean(
      update?.latest?.asset &&
        latestIsNewer &&
        (update.status === 'available' || update.status === 'error'),
    ),
  );

  const channelOptions = $derived([
    { value: 'stable', label: t('update.channelStableOption') },
    { value: 'beta', label: t('update.channelBetaOption') },
  ]);

  const routeOptions = $derived([
    { value: 'auto', label: t('update.routeAuto') },
    { value: 'github', label: t('update.routeGithub') },
    { value: 'proxy', label: t('update.routeProxy') },
  ]);

  const proxyOptions = $derived([{ value: 'gh-proxy.com', label: 'gh-proxy.com' }]);

  function pad(value: number): string {
    return String(value).padStart(2, '0');
  }

  function formatCheckedAt(timestamp: number): string {
    const date = new Date(timestamp);
    if (Number.isNaN(date.getTime())) return '';
    return `${pad(date.getMonth() + 1)}-${pad(date.getDate())} ${pad(date.getHours())}:${pad(date.getMinutes())}`;
  }

  function formatDateTime(value: string): string {
    const date = new Date(value);
    if (Number.isNaN(date.getTime())) return value;
    return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())} ${pad(date.getHours())}:${pad(date.getMinutes())}`;
  }

  function megabytes(bytes: number): string {
    return (bytes / (1024 * 1024)).toFixed(1);
  }

  onMount(() => {
    let disposed = false;
    let unlisten: (() => void) | null = null;
    void (async () => {
      try {
        if (!settingsStore.settings) await settingsStore.refresh();
        const state = await api.updateGetState();
        if (disposed) return;
        update = state;
        unlisten = await listen<UpdateState>('update://state', (event) => {
          update = event.payload;
        });
        if (disposed) {
          if (unlisten) unlisten();
          unlisten = null;
          return;
        }
        if (state.pendingReleaseNotes && settingsStore.settings?.update.showReleaseNotes) {
          void loadNotes(null, true, false);
        }
      } catch (err) {
        pageError = errorText(err);
      }
    })();
    return () => {
      disposed = true;
      if (unlisten) unlisten();
    };
  });

  async function saveUpdatePatch(patch: Record<string, unknown>): Promise<boolean> {
    if (busy) return false;
    busy = true;
    pageError = null;
    try {
      await settingsStore.updateSection('update', patch);
      return true;
    } catch (err) {
      showSettingsToast(errorText(err), 'error');
      return false;
    } finally {
      busy = false;
    }
  }

  async function toggleAutoCheck(next: boolean) {
    const saved = await saveUpdatePatch({ autoCheck: next });
    if (saved && next && update?.status !== 'downloaded' && !statusBusy) {
      void checkNow();
    }
  }

  async function changeChannel(next: string) {
    const saved = await saveUpdatePatch({ channel: next });
    if (saved) void checkNow();
  }

  function changeRoute(next: string) {
    void saveUpdatePatch({ downloadRoute: next });
  }

  function changeProxy(next: string) {
    void saveUpdatePatch({ proxy: next });
  }

  async function checkNow() {
    if (statusBusy) return;
    checking = true;
    pageError = null;
    try {
      update = await api.updateCheck();
    } catch (err) {
      try {
        update = await api.updateGetState();
      } catch {
        pageError = errorText(err);
      }
    } finally {
      checking = false;
    }
  }

  async function downloadNow() {
    if (!update || statusBusy) return;
    pageError = null;
    try {
      update = await api.updateDownload();
    } catch (err) {
      pageError = errorText(err);
      try {
        update = await api.updateGetState();
      } catch {
        // keep the error banner
      }
    }
  }

  function requestInstall() {
    if (!update?.canInstall || installing) return;
    confirmInstall = true;
  }

  async function installNow() {
    confirmInstall = false;
    if (installing) return;
    installing = true;
    try {
      await api.updateInstall();
    } catch (err) {
      installing = false;
      showSettingsToast(errorText(err), 'error');
    }
  }

  function openLatestNotes() {
    const latest = update?.latest;
    if (!latest) return;
    notes = {
      version: latest.version,
      tagName: latest.tagName,
      htmlUrl: latest.htmlUrl,
      notes: latest.notes,
      publishedAt: latest.publishedAt,
    };
    notesOpen = true;
  }

  function openCurrentNotes() {
    void loadNotes(null, Boolean(update?.pendingReleaseNotes), false);
  }

  async function loadNotes(version: string | null, ackPending: boolean, silent: boolean) {
    if (notesLoading) return;
    notesLoading = true;
    try {
      notes = await api.updateGetVersionNotes(version);
      notesOpen = true;
    } catch (err) {
      if (!silent) {
        showSettingsToast(
          t('update.notesLoadFailed', { error: errorText(err) }),
          'error',
        );
      }
    } finally {
      if (ackPending && update?.pendingReleaseNotes) {
        try {
          update = await api.updateAckReleaseNotes();
        } catch {
          // non-fatal; the pending flag stays for the next launch
        }
      }
      notesLoading = false;
    }
  }

  function closeNotes() {
    notesOpen = false;
    notes = null;
  }
</script>

<div class="page">
  <PageHeader title={t('update.title')} description={t('update.desc')} />

  {#if !update && !pageError}
    <div class="state">{t('update.loading')}</div>
  {:else}
    <SectionCard>
      <div class="status-row" data-setting-id="update-status">
        <span class={['status-icon', statusTone]} aria-hidden="true">
          <Icon name="update" size={22} />
        </span>
        <div class="status-text">
          <span class="status-title">{statusTitle}</span>
          {#if update}
            <span class="status-meta">{currentLine}</span>
            <span class="status-meta">{checkedLine}</span>
            {#if update.status === 'downloading'}
              <div class="progress" role="progressbar" aria-valuemin="0" aria-valuemax="100" aria-valuenow={percent ?? undefined}>
                <div
                  class={['progress-bar', percent === null && 'indeterminate']}
                  style={`width:${percent ?? 0}%`}
                ></div>
              </div>
              <span class="status-meta">{progressLine}</span>
            {:else if update.error}
              <span class="status-error" role="alert">{update.error}</span>
            {/if}
          {/if}
        </div>
        {#if update}
          <div class="status-actions">
            {#if update.status === 'downloaded' && update.canInstall}
              <Button variant="primary" onclick={requestInstall} disabled={installing}>
                {t('update.installNow')}
              </Button>
            {:else if canDownload}
              <Button variant="primary" onclick={() => void downloadNow()} disabled={statusBusy}>
                {update.status === 'error' ? t('update.retryDownload') : t('update.downloadNow')}
              </Button>
            {/if}
            {#if latestIsNewer && !statusBusy}
              <Button onclick={openLatestNotes}>{t('update.viewUpdateNotes')}</Button>
            {/if}
            <Button onclick={() => void checkNow()} disabled={statusBusy}>
              {checkButtonLabel}
            </Button>
          </div>
        {/if}
      </div>

      {#if updateSettings}
        <SettingRow
          title={t('update.autoCheck')}
          description={t('update.autoCheckDesc')}
          settingId="update-auto-check"
        >
          <Switch
            checked={updateSettings.autoCheck}
            onchange={(next) => void toggleAutoCheck(next)}
            disabled={busy}
            label={t('update.autoCheck')}
          />
        </SettingRow>

        <SettingRow
          title={t('update.notify')}
          description={t('update.notifyDesc')}
          settingId="update-notify"
        >
          <Switch
            checked={updateSettings.notifyOnUpdate}
            onchange={(next) => void saveUpdatePatch({ notifyOnUpdate: next })}
            disabled={busy}
            label={t('update.notify')}
          />
        </SettingRow>

        <SettingRow
          title={t('update.showReleaseNotes')}
          description={t('update.showReleaseNotesDesc')}
          settingId="update-release-notes"
        >
          <Button size="sm" onclick={openCurrentNotes} disabled={notesLoading}>
            {t('update.viewCurrentNotes')}
          </Button>
          <Switch
            checked={updateSettings.showReleaseNotes}
            onchange={(next) => void saveUpdatePatch({ showReleaseNotes: next })}
            disabled={busy}
            label={t('update.showReleaseNotes')}
          />
        </SettingRow>

        <SettingRow
          title={t('update.channel')}
          description={t('update.channelDesc')}
          settingId="update-channel"
        >
          <Select
            value={channel}
            options={channelOptions}
            onchange={(next) => void changeChannel(next)}
            disabled={busy || statusBusy}
            ariaLabel={t('update.channel')}
          />
        </SettingRow>

        <SettingRow
          title={t('update.downloadRoute')}
          description={t('update.downloadRouteDesc')}
          settingId="update-download-route"
        >
          <Select
            value={route}
            options={routeOptions}
            onchange={changeRoute}
            disabled={busy}
            ariaLabel={t('update.downloadRoute')}
          />
        </SettingRow>

        <SettingRow
          title={t('update.proxy')}
          description={t('update.proxyDesc')}
          settingId="update-proxy"
        >
          <Select
            value={proxy}
            options={proxyOptions}
            onchange={changeProxy}
            disabled={busy || route === 'github'}
            ariaLabel={t('update.proxy')}
          />
        </SettingRow>
      {/if}
    </SectionCard>

    {#if pageError}
      <div class="error-banner" role="alert">
        <span>{pageError}</span>
        <Button size="sm" onclick={() => (pageError = null)}>{t('common.close')}</Button>
      </div>
    {/if}
  {/if}
</div>

{#if notesOpen && notes}
  <Modal
    title={t('update.notesTitle', { version: notes.version || '' })}
    onclose={closeNotes}
    width="560px"
  >
    {#if notes.publishedAt}
      <span class="notes-meta">
        {t('update.notesPublished', { time: formatDateTime(notes.publishedAt) })}
      </span>
    {/if}
    {#if notesMarkdown.trim()}
      <ReleaseNotes markdown={notesMarkdown} />
    {:else}
      <div class="notes-empty">{t('update.notesEmpty')}</div>
    {/if}
    {#snippet footer()}
      <Button onclick={closeNotes}>{t('common.close')}</Button>
    {/snippet}
  </Modal>
{/if}

{#if confirmInstall && update?.latest}
  <ConfirmDialog
    title={t('update.installConfirmTitle')}
    message={t('update.installConfirm', { version: update.latest.version })}
    confirmLabel={t('update.installConfirmBtn')}
    confirmDisabled={installing}
    onconfirm={() => void installNow()}
    oncancel={() => (confirmInstall = false)}
  />
{/if}

<style>
  .page {
    display: flex;
    flex-direction: column;
    gap: 20px;
  }

  .state {
    padding: 24px 0;
    font-size: 13px;
    color: var(--fg-muted);
  }

  .status-row {
    display: flex;
    align-items: flex-start;
    flex-wrap: wrap;
    gap: 14px;
    padding: 18px;
    border-bottom: 1px solid var(--separator);
  }

  .status-icon {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex: none;
    width: 42px;
    height: 42px;
    border-radius: 12px;
    transition:
      background 0.16s ease,
      color 0.16s ease;
  }

  .status-icon.idle {
    background: var(--chip-bg);
    color: var(--fg-muted);
  }

  .status-icon.ok {
    background: var(--success-bg);
    color: var(--success-fg);
  }

  .status-icon.ready {
    background: var(--accent-soft);
    color: var(--accent);
  }

  .status-icon.error {
    background: color-mix(in srgb, var(--accent-danger) 14%, transparent);
    color: var(--accent-danger);
  }

  .status-text {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: 4px;
    min-width: 200px;
  }

  .status-title {
    font-size: 15px;
    font-weight: 600;
    line-height: 1.35;
    letter-spacing: -0.01em;
    color: var(--fg);
  }

  .status-meta {
    font-size: 12px;
    line-height: 1.45;
    color: var(--fg-muted);
    font-variant-numeric: tabular-nums;
  }

  .status-error {
    font-size: 12px;
    line-height: 1.5;
    color: var(--accent-danger);
    overflow-wrap: anywhere;
  }

  .status-actions {
    display: flex;
    flex: none;
    flex-wrap: wrap;
    align-items: center;
    justify-content: flex-end;
    gap: 8px;
  }

  .progress {
    width: min(420px, 100%);
    height: 6px;
    margin-top: 3px;
    border-radius: 999px;
    background: var(--chip-bg);
    overflow: hidden;
  }

  .progress-bar {
    height: 100%;
    border-radius: inherit;
    background: linear-gradient(90deg, var(--accent), color-mix(in srgb, var(--accent) 70%, #fff));
    transition: width 0.25s ease;
  }

  .progress-bar.indeterminate {
    width: 36% !important;
    animation: progress-slide 1.25s ease-in-out infinite;
  }

  .notes-meta {
    font-size: 11.5px;
    color: var(--fg-muted);
    font-variant-numeric: tabular-nums;
  }

  .notes-empty {
    padding: 18px 14px;
    border: 1px dashed var(--line-soft);
    border-radius: 12px;
    color: var(--fg-muted);
    font-size: 12.5px;
    line-height: 1.6;
    text-align: center;
  }

  .error-banner {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 10px 12px 10px 14px;
    border: 1px solid color-mix(in srgb, var(--accent-danger) 35%, transparent);
    border-radius: 12px;
    background: color-mix(in srgb, var(--accent-danger) 10%, transparent);
    color: var(--accent-danger);
    font-size: 12px;
    line-height: 1.5;
  }

  @keyframes progress-slide {
    0% {
      transform: translateX(-110%);
    }
    100% {
      transform: translateX(320%);
    }
  }

  @media (max-width: 720px) {
    .status-actions {
      width: 100%;
      justify-content: flex-start;
    }
  }
</style>
