<script lang="ts">
  import { onMount } from 'svelte';
  import { api, errorText } from '../services/ipc';
  import { themeStore } from '../stores/theme.svelte';
  import { showSettingsToast } from './toast.svelte.js';
  import { t } from '../i18n/index.svelte.js';
  import ConfirmDialog from '../components/settings/ConfirmDialog.svelte';
  import type { AppInfo, UpdateInfo } from '../bindings';

  import { IS_MAC } from '../platform';
  const isMac = IS_MAC;

  let info = $state<AppInfo | null>(null);
  let accessibilityTrusted = $state(false);
  let error = $state<string | null>(null);
  let loading = $state(true);
  let busy = $state(false);
  let pendingClear = $state<'quicklinks' | 'clipboard' | null>(null);
  let updateInfo = $state<UpdateInfo | null>(null);
  let updateChecking = $state(false);
  let updateError = $state<string | null>(null);
  let exportingDiagnostics = $state(false);
  let diagnosticsPath = $state<string | null>(null);

  async function refresh() {
    try {
      const [appInfo, permission] = await Promise.all([api.appInfo(), api.permissionStatus()]);
      info = appInfo;
      accessibilityTrusted = permission.accessibility;
      error = null;
    } catch (err) {
      error = errorText(err);
    } finally {
      loading = false;
    }
  }

  onMount(() => {
    void refresh();
    void checkUpdate(true);
  });

  async function checkUpdate(silent = false) {
    if (updateChecking) return;
    updateChecking = true;
    if (!silent) updateError = null;
    try {
      updateInfo = await api.checkUpdate();
      updateError = null;
    } catch (err) {
      if (silent) {
        updateInfo = null;
      } else {
        updateInfo = null;
        updateError = errorText(err);
      }
    } finally {
      updateChecking = false;
    }
  }

  async function openReleases() {
    try {
      await api.openReleasesPage();
    } catch (err) {
      error = errorText(err);
    }
  }

  async function openFeedback() {
    try {
      await api.openFeedbackPage();
    } catch (err) {
      error = errorText(err);
    }
  }

  async function exportDiagnostics() {
    if (exportingDiagnostics) return;
    exportingDiagnostics = true;
    try {
      const path = await api.exportDiagnostics();
      if (path) {
        diagnosticsPath = path;
        showSettingsToast(t('about.diagnosticsToast'));
      }
    } catch (err) {
      showSettingsToast(errorText(err), 'error');
    } finally {
      exportingDiagnostics = false;
    }
  }

  async function openDataDir() {
    try {
      await api.openDataDir();
    } catch (err) {
      error = errorText(err);
    }
  }

  async function openLogDir() {
    try {
      await api.openLogDir();
    } catch (err) {
      error = errorText(err);
    }
  }

  async function openAccessibility() {
    try {
      await api.openAccessibilitySettings();
    } catch (err) {
      error = errorText(err);
    }
  }

  async function resetAppearance() {
    if (busy) return;
    busy = true;
    try {
      await themeStore.setPreferences({
        mode: 'system',
        darkThemeId: 'builtin:noir',
        lightThemeId: 'builtin:frost',
        accent: null,
      });
      showSettingsToast(t('about.resetAppearanceDone'));
    } catch (err) {
      showSettingsToast(errorText(err), 'error');
    } finally {
      busy = false;
    }
  }

  function clearQuicklinks() {
    if (busy) return;
    pendingClear = 'quicklinks';
  }

  function clearClipboard() {
    if (busy) return;
    pendingClear = 'clipboard';
  }

  async function confirmClear() {
    const target = pendingClear;
    pendingClear = null;
    if (!target || busy) return;
    busy = true;
    try {
      if (target === 'quicklinks') {
        await api.quicklinkClear();
        showSettingsToast(t('about.clearQuicklinksDone'));
      } else {
        await api.clipboardClear();
        showSettingsToast(t('about.clearClipboardDone'));
      }
    } catch (err) {
      showSettingsToast(errorText(err), 'error');
    } finally {
      busy = false;
    }
  }
</script>

<div class="page">
  <header class="page-header">
    <div>
      <h1>{t('about.title')}</h1>
      <p class="desc">{t('about.desc')}</p>
    </div>
  </header>

  {#if loading}
    <div class="state">{t('common.loading')}</div>
  {:else if info}
    <section class="card">
      <div class="row" data-setting-id="about-version">
        <span class="row-title">Lumo</span>
        <span class="row-value">v{info.version}</span>
      </div>
      <div class="row" data-setting-id="about-update">
        <div class="row-text">
          <span class="row-title">{t('about.checkUpdate')}</span>
          <span class="row-desc">
            {#if updateChecking}
              {t('about.updateChecking')}
            {:else if updateInfo?.hasUpdate}
              {t('about.updateAvailable', {
                latest: updateInfo.latestVersion,
                current: info.version,
              })}
            {:else if updateInfo}
              {t('about.upToDate', { current: info.version })}
            {:else if updateError}
              {t('about.updateFailed', { error: updateError })}
            {:else}
              {t('about.updateHint')}
            {/if}
          </span>
          {#if updateInfo?.hasUpdate && updateInfo.releaseNotes}
            <span class="row-desc update-notes">{updateInfo.releaseNotes}</span>
          {/if}
        </div>
        <div class="row-actions">
          {#if updateInfo?.hasUpdate}
            <button type="button" class="btn primary" onclick={() => void openReleases()}>
              {t('about.openReleases')}
            </button>
          {/if}
          <button
            type="button"
            class="btn"
            onclick={() => void checkUpdate(false)}
            disabled={updateChecking}
          >
            {t('about.checkUpdateBtn')}
          </button>
        </div>
      </div>
      <div class="row">
        <span class="row-title">{t('about.hotkey')}</span>
        <span class="row-value">{info.hotkey}</span>
      </div>
      <div class="row" data-setting-id="about-dirs">
        <div class="row-text">
          <span class="row-title">{t('about.dataDir')}</span>
          <span class="row-path">{info.dataDir}</span>
        </div>
        <button type="button" class="btn" onclick={() => void openDataDir()}>{t('about.open')}</button>
      </div>
      <div class="row">
        <div class="row-text">
          <span class="row-title">{t('about.logDir')}</span>
          <span class="row-path">{info.logDir}</span>
        </div>
        <button type="button" class="btn" onclick={() => void openLogDir()}>{t('about.open')}</button>
      </div>
      <div class="row" data-setting-id="about-diagnostics">
        <div class="row-text">
          <span class="row-title">{t('about.diagnostics')}</span>
          <span class="row-desc">
            {diagnosticsPath
              ? t('about.diagnosticsSaved', { path: diagnosticsPath })
              : t('about.diagnosticsDesc')}
          </span>
        </div>
        <div class="row-actions">
          <button
            type="button"
            class="btn"
            onclick={() => void exportDiagnostics()}
            disabled={exportingDiagnostics}
          >
            {t('about.exportDiagnostics')}
          </button>
          <button type="button" class="btn" onclick={() => void openFeedback()}>
            {t('about.feedback')}
          </button>
        </div>
      </div>
      {#if isMac}
        <div class="row" data-setting-id="about-permission">
          <div class="row-text">
            <span class="row-title">{t('about.permission')}</span>
            <span class="row-desc">{t('about.permissionDesc')}</span>
          </div>
          <span class={['status', accessibilityTrusted ? 'ok' : 'warn']}>
            {accessibilityTrusted ? t('about.granted') : t('about.notGranted')}
          </span>
          <button type="button" class="btn" onclick={() => void openAccessibility()}>
            {t('about.authorize')}
          </button>
        </div>
      {/if}
    </section>
    <section class="card danger-card" data-setting-id="about-danger">
      <div class="row">
        <div class="row-text">
          <span class="row-title">{t('about.resetAppearance')}</span>
          <span class="row-desc">{t('about.resetAppearanceDesc')}</span>
        </div>
        <button type="button" class="btn" onclick={() => void resetAppearance()} disabled={busy}>
          {t('common.reset')}
        </button>
      </div>
      <div class="row">
        <div class="row-text">
          <span class="row-title">{t('about.clearQuicklinks')}</span>
          <span class="row-desc">{t('about.clearQuicklinksDesc')}</span>
        </div>
        <button type="button" class="btn danger" onclick={() => void clearQuicklinks()} disabled={busy}>
          {t('common.clear')}
        </button>
      </div>
      <div class="row">
        <div class="row-text">
          <span class="row-title">{t('about.clearClipboard')}</span>
          <span class="row-desc">{t('about.clearClipboardDesc')}</span>
        </div>
        <button type="button" class="btn danger" onclick={() => void clearClipboard()} disabled={busy}>
          {t('common.clear')}
        </button>
      </div>
    </section>
    {#if error}<div class="message error">{error}</div>{/if}
  {/if}
</div>

{#if pendingClear}
  <ConfirmDialog
    title={t('confirm.title')}
    message={t(
      pendingClear === 'quicklinks'
        ? 'about.clearQuicklinksConfirm'
        : 'about.clearClipboardConfirm',
    )}
    confirmLabel={t('common.clear')}
    danger
    onconfirm={() => void confirmClear()}
    oncancel={() => (pendingClear = null)}
  />
{/if}

<style>
  .page {
    display: flex;
    flex-direction: column;
    gap: 20px;
  }

  .page-header h1 {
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

  .state {
    padding: 32px 0;
    font-size: 13px;
    color: var(--fg-muted);
  }

  .card {
    display: flex;
    flex-direction: column;
    border: 1px solid var(--line-soft);
    border-radius: 14px;
    background: var(--bg-card);
    box-shadow: var(--card-shadow);
    overflow: hidden;
  }

  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    padding: 14px 16px;
    border-top: 1px solid var(--separator);
  }

  .row:first-child {
    border-top: none;
  }

  .row-actions {
    display: flex;
    flex: none;
    gap: 8px;
  }

  .update-notes {
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    max-height: 96px;
    overflow: auto;
  }

  .row-text {
    display: flex;
    flex-direction: column;
    gap: 3px;
    min-width: 0;
    flex: 1;
  }

  .row-title {
    font-size: 13.5px;
    font-weight: 500;
    flex: none;
  }

  .row-value {
    font-size: 12px;
    color: var(--fg-muted);
    font-family: var(--font-mono);
  }

  .row-path {
    font-size: 12px;
    color: var(--fg-muted);
    font-family: var(--font-mono);
    overflow-wrap: anywhere;
  }

  .row-desc {
    font-size: 12px;
    line-height: 1.5;
    color: var(--fg-muted);
  }

  .btn {
    flex: none;
    height: 32px;
    padding: 0 13px;
    border: 1px solid var(--field-border);
    border-radius: 9px;
    background: var(--bg-card);
    color: var(--fg);
    font: inherit;
    font-size: 12.5px;
    font-weight: 500;
    cursor: default;
    transition: background 0.12s ease, border-color 0.12s ease;
  }

  .btn:hover:not(:disabled) {
    background: var(--hover-bg);
    border-color: var(--kbd-border);
  }

  .btn:disabled {
    opacity: 0.5;
  }

  .btn.danger {
    color: var(--accent-danger);
  }

  .btn.danger:hover:not(:disabled) {
    border-color: rgba(217, 48, 37, 0.28);
    background: rgba(217, 48, 37, 0.08);
  }

  .danger-card {
    margin-top: 2px;
  }

  .status {
    flex: none;
    padding: 2px 9px;
    border-radius: 999px;
    font-size: 11px;
    font-weight: 500;
  }

  .status.ok {
    background: var(--success-bg);
    color: var(--success-fg);
  }

  .status.warn {
    background: var(--warning-bg);
    color: var(--warning-fg);
  }

  .message.error {
    font-size: 12px;
    color: var(--accent-danger);
  }
</style>
