<script lang="ts">
  import { t } from '../i18n/index.svelte.js';
  import { onMount } from 'svelte';
  import { api, errorText } from '../services/ipc';
  import Switch from '../components/settings/Switch.svelte';

  const isMac = /Mac/i.test(navigator.userAgent);

  let paused = $state(false);
  let accessibilityTrusted = $state(false);
  let loading = $state(true);
  let message = $state<string | null>(null);
  let error = $state<string | null>(null);
  let busy = $state(false);

  let refreshTimer: ReturnType<typeof setInterval> | null = null;

  async function refresh(silent = false) {
    if (!silent) loading = true;
    try {
      const [pausedState, permission] = await Promise.all([
        api.clipboardPaused(),
        api.permissionStatus(),
      ]);
      paused = pausedState;
      accessibilityTrusted = permission.accessibility;
      if (!silent) error = null;
      else error = null;
    } catch (err) {
      if (!silent) error = errorText(err);
    } finally {
      if (!silent) loading = false;
    }
  }

  onMount(() => {
    void refresh();
    // 从系统设置授权回来无需手动刷新：静默轮询状态
    refreshTimer = setInterval(() => {
      void refresh(true);
    }, 1500);
    return () => {
      if (refreshTimer) clearInterval(refreshTimer);
    };
  });

  async function togglePaused() {
    if (busy) return;
    busy = true;
    try {
      await api.clipboardSetPaused(!paused);
      paused = !paused;
      message = paused ? t('clipboardPage.pausedToast') : t('clipboardPage.resumedToast');
    } catch (err) {
      error = errorText(err);
    } finally {
      busy = false;
    }
  }

  async function clearHistory() {
    if (busy) return;
    if (!window.confirm(t('clipboardPage.clearConfirm'))) return;
    busy = true;
    try {
      await api.clipboardClear();
      message = t('clipboardPage.clearedToast');
    } catch (err) {
      error = errorText(err);
    } finally {
      busy = false;
    }
  }

  async function openAccessibilitySettings() {
    try {
      await api.openAccessibilitySettings();
    } catch (err) {
      error = errorText(err);
    }
  }
</script>

<div class="page">
  <header class="page-header">
    <div>
      <h1>{t('clipboardPage.title')}</h1>
      <p class="desc">{t('clipboardPage.desc')}</p>
    </div>
  </header>

  {#if loading}
    <div class="state">{t('common.loading')}</div>
  {:else}
    <section class="card">
      <div class="row" data-setting-id="clipboard-pause">
        <div class="row-text">
          <span class="row-title">{t('clipboardPage.pause')}</span>
          <span class="row-desc">{t('clipboardPage.pauseDesc')}</span>
        </div>
        <Switch checked={paused} onchange={() => void togglePaused()} disabled={busy} label={t('clipboardPage.pause')} />
      </div>
      <div class="row" data-setting-id="clipboard-clear">
        <div class="row-text">
          <span class="row-title">{t('clipboardPage.clear')}</span>
          <span class="row-desc">{t('clipboardPage.clearDesc')}</span>
        </div>
        <button type="button" class="btn danger" onclick={() => void clearHistory()} disabled={busy}>
          {t('common.clear')}
        </button>
      </div>
    </section>

    {#if isMac}
      <section class="card" data-setting-id="clipboard-permission">
        <div class="row">
          <div class="row-text">
            <span class="row-title">{t('clipboardPage.permission')}</span>
            <span class="row-desc">{t('clipboardPage.permissionDesc')}</span>
          </div>
          <span class={['status', accessibilityTrusted ? 'ok' : 'warn']}>
            {accessibilityTrusted ? t('about.granted') : t('about.notGranted')}
          </span>
        </div>
        <div class="row">
          <div class="row-text">
            <span class="row-desc">
              {t('clipboardPage.permissionHint')}
            </span>
          </div>
          <div class="actions">
            <button type="button" class="btn" onclick={() => void refresh()}>{t('clipboardPage.refresh')}</button>
            <button type="button" class="btn primary" onclick={() => void openAccessibilitySettings()}>
              {t('clipboardPage.openSettings')}
            </button>
          </div>
        </div>
      </section>
    {/if}

    {#if message}
      <div class="message">{message}</div>
    {/if}
    {#if error}
      <div class="message error">{error}</div>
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
    border-top: 1px solid var(--chip-bg);
  }

  .row:first-child {
    border-top: none;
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

  .actions {
    display: flex;
    gap: 8px;
    flex: none;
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
    flex: none;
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

  .btn.danger {
    color: var(--accent-danger);
  }

  .status {
    flex: none;
    padding: 1px 8px;
    border-radius: 999px;
    font-size: 11px;
  }

  .status.ok {
    background: rgba(40, 205, 65, 0.16);
    color: #5ee07a;
  }

  .status.warn {
    background: rgba(255, 149, 0, 0.16);
    color: #ffb44d;
  }

  .message {
    font-size: 12px;
    color: var(--fg-muted);
  }

  .message.error {
    color: var(--accent-danger);
  }
</style>
