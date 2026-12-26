<script lang="ts">
  import { onMount } from 'svelte';
  import { api, errorText } from '../services/ipc';
  import { settingsStore } from '../stores/settingsStore.svelte';
  import SectionCard from '../components/settings/SectionCard.svelte';
  import SettingRow from '../components/settings/SettingRow.svelte';
  import Switch from '../components/settings/Switch.svelte';
  import NumberStepper from '../components/settings/NumberStepper.svelte';
  import TextListEditor from '../components/settings/TextListEditor.svelte';
  import KeyRecorder from '../components/settings/KeyRecorder.svelte';
  import { DEFAULT_CLIPBOARD_ACCELERATOR } from '../hotkey';
  import ConfirmDialog from '../components/settings/ConfirmDialog.svelte';
  import PageHeader from '../components/settings/PageHeader.svelte';
  import Button from '../components/settings/Button.svelte';
  import { showSettingsToast } from './toast.svelte.js';
  import { t } from '../i18n/index.svelte.js';
  import type { ClipboardStats } from '../bindings';
  import type { RecorderConflict } from '../types';
  import { findHotkeyConflict, quicklinkIdFromConflict } from './hotkeyConflict';

  import { IS_MAC } from '../platform';
  const isMac = IS_MAC;

  let paused = $state(false);
  let accessibilityTrusted = $state(false);
  let stats = $state<ClipboardStats | null>(null);
  let loading = $state(true);
  let busy = $state(false);
  let error = $state<string | null>(null);
  let pendingClear = $state(false);
  let refreshTimer: ReturnType<typeof setInterval> | null = null;

  const clip = $derived(settingsStore.settings?.clipboard ?? null);
  const clipboardHotkey = $derived(settingsStore.settings?.general.clipboardHotkey ?? '');

  async function changeClipboardHotkey(accelerator: string) {
    if (busy) return;
    busy = true;
    try {
      await settingsStore.updateSection('general', { clipboardHotkey: accelerator });
      showSettingsToast(t('toast.hotkeySaved'));
    } catch (err) {
      showSettingsToast(errorText(err), 'error');
    } finally {
      busy = false;
    }
  }

  async function replaceClipboardHotkeyConflict(
    accelerator: string,
    conflict: RecorderConflict,
  ): Promise<boolean> {
    const general = settingsStore.settings?.general;
    if (!general) return false;
    const quicklinkId = quicklinkIdFromConflict(conflict);
    if (quicklinkId) {
      try {
        await api.quicklinkSetHotkey(quicklinkId, null);
        return true;
      } catch (err) {
        showSettingsToast(errorText(err), 'error');
        return false;
      }
    }
    if (conflict.key === 'launcher' || conflict.key === 'settings') {
      if (busy) return false;
      busy = true;
      try {
        await settingsStore.updateSection(
          'general',
          conflict.key === 'launcher'
            ? { clipboardHotkey: accelerator, hotkey: general.clipboardHotkey }
            : { clipboardHotkey: accelerator, settingsHotkey: general.clipboardHotkey },
        );
        return true;
      } catch (err) {
        showSettingsToast(errorText(err), 'error');
        return false;
      } finally {
        busy = false;
      }
    }
    return false;
  }

  function formatBytes(bytes: number): string {
    if (bytes < 1024) return `${bytes} B`;
    if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
    return `${(bytes / 1024 / 1024).toFixed(1)} MB`;
  }

  async function refreshStats() {
    try {
      stats = await api.clipboardStats();
    } catch {
      // 统计失败不影响设置页
    }
  }

  async function refreshRuntimeState(silent = false) {
    try {
      const [pausedState, permission] = await Promise.all([
        api.clipboardPaused(),
        api.permissionStatus(),
      ]);
      paused = pausedState;
      accessibilityTrusted = permission.accessibility;
      if (!silent) error = null;
    } catch (err) {
      if (!silent) error = errorText(err);
    }
  }

  onMount(() => {
    Promise.all([settingsStore.refresh(), refreshRuntimeState(), refreshStats()])
      .catch((err) => (error = errorText(err)))
      .finally(() => (loading = false));
    // 从系统设置授权回来无需手动刷新：静默轮询状态
    refreshTimer = setInterval(() => {
      if (document.visibilityState !== 'visible') return;
      void refreshRuntimeState(true);
    }, 1500);
    return () => {
      if (refreshTimer) clearInterval(refreshTimer);
    };
  });

  // 设置变更（如保留策略收紧触发清理）后刷新统计
  $effect(() => {
    const current = clip;
    if (current) void refreshStats();
  });

  async function updateClipboard(patch: Record<string, unknown>, successKey?: string) {
    if (!settingsStore.settings || busy) return;
    const previous = settingsStore.settings;
    settingsStore.settings = {
      ...previous,
      clipboard: { ...previous.clipboard, ...patch },
    } as typeof previous;
    busy = true;
    try {
      await settingsStore.updateSection('clipboard', patch);
      if (successKey) showSettingsToast(t(successKey));
    } catch (err) {
      settingsStore.settings = previous;
      showSettingsToast(errorText(err), 'error');
    } finally {
      busy = false;
    }
  }

  async function togglePaused(next: boolean) {
    if (busy) return;
    busy = true;
    const previous = paused;
    paused = next;
    try {
      await api.clipboardSetPaused(next);
      showSettingsToast(
        paused ? t('clipboardPage.pausedToast') : t('clipboardPage.resumedToast'),
      );
    } catch (err) {
      paused = previous;
      showSettingsToast(errorText(err), 'error');
    } finally {
      busy = false;
    }
  }

  function clearHistory() {
    if (busy) return;
    pendingClear = true;
  }

  async function confirmClear() {
    pendingClear = false;
    if (busy) return;
    busy = true;
    try {
      await api.clipboardClear();
      await refreshStats();
      showSettingsToast(t('clipboardPage.clearedToast'));
    } catch (err) {
      showSettingsToast(errorText(err), 'error');
    } finally {
      busy = false;
    }
  }

  async function cleanupCache() {
    if (busy) return;
    busy = true;
    try {
      const report = await api.clipboardCleanupCache();
      await refreshStats();
      showSettingsToast(
        t('clipboardPage.cleanupDone', {
          files: report.removedFiles,
          bytes: formatBytes(report.freedBytes),
        }),
      );
    } catch (err) {
      showSettingsToast(errorText(err), 'error');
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

  const statsText = $derived(
    stats
      ? t('clipboardPage.stats', {
          total: stats.total,
          text: stats.textCount,
          image: stats.imageCount,
          pinned: stats.pinnedCount,
          textBytes: formatBytes(stats.textBytes),
          imageBytes: formatBytes(stats.imageBytes),
          diskBytes: formatBytes(stats.diskBytes),
        })
      : t('clipboardPage.statsLoading'),
  );
</script>

<div class="page">
  <PageHeader title={t('clipboardPage.title')} description={t('clipboardPage.desc')} />

  {#if loading || !clip}
    <div class="state">{t('common.loading')}</div>
  {:else}
    <SectionCard title={t('clipboardPage.captureTitle')}>
      <SettingRow
        title={t('clipboardPage.clipboardHotkey')}
        description={t('clipboardPage.clipboardHotkeyDesc')}
        settingId="clipboard-hotkey"
      >
        <KeyRecorder
          value={clipboardHotkey}
          onchange={(accelerator) => void changeClipboardHotkey(accelerator)}
          checkConflict={(accelerator) =>
            findHotkeyConflict(accelerator, { target: 'clipboard' })}
          onReplace={(accelerator, conflict) =>
            replaceClipboardHotkeyConflict(accelerator, conflict)}
          disabled={busy}
        />
        <Button
          onclick={() => void changeClipboardHotkey(DEFAULT_CLIPBOARD_ACCELERATOR)}
          disabled={busy || clipboardHotkey === DEFAULT_CLIPBOARD_ACCELERATOR}
        >
          {t('general.hotkeyReset')}
        </Button>
      </SettingRow>
      <SettingRow
        title={t('clipboardPage.pause')}
        description={t('clipboardPage.pauseDesc')}
        settingId="clipboard-pause"
      >
        <Switch
          checked={paused}
          onchange={(next) => void togglePaused(next)}
          disabled={busy}
          label={t('clipboardPage.pause')}
        />
      </SettingRow>
      <SettingRow
        title={t('clipboardPage.captureImages')}
        description={t('clipboardPage.captureImagesDesc')}
        settingId="clipboard-capture-images"
      >
        <Switch
          checked={clip.captureImages}
          onchange={(next) => void updateClipboard({ captureImages: next }, 'toast.saved')}
          disabled={busy}
          label={t('clipboardPage.captureImages')}
        />
      </SettingRow>
      <div class="block" data-setting-id="clipboard-ignore-apps">
        <span class="block-title">{t('clipboardPage.ignoreApps')}</span>
        <span class="block-desc">{t('clipboardPage.ignoreAppsDesc')}</span>
        <TextListEditor
          value={clip.ignoreApps}
          placeholder={t('clipboardPage.ignorePlaceholder')}
          onchange={(next) => void updateClipboard({ ignoreApps: next }, 'toast.saved')}
          disabled={busy}
        />
      </div>
    </SectionCard>

    <SectionCard title={t('clipboardPage.retention')}>
      <SettingRow
        title={t('clipboardPage.maxText')}
        description={t('clipboardPage.maxTextDesc')}
        settingId="clipboard-max-text"
      >
        <NumberStepper
          value={clip.maxTextItems}
          min={50}
          max={5000}
          step={50}
          onchange={(value) => void updateClipboard({ maxTextItems: value })}
          disabled={busy}
        />
      </SettingRow>
      <SettingRow
        title={t('clipboardPage.maxImage')}
        description={t('clipboardPage.maxImageDesc')}
        settingId="clipboard-max-image"
      >
        <NumberStepper
          value={clip.maxImageMb}
          min={50}
          max={2000}
          step={50}
          suffix=" MB"
          onchange={(value) => void updateClipboard({ maxImageMb: value })}
          disabled={busy}
        />
      </SettingRow>
      <SettingRow
        title={t('clipboardPage.retentionDays')}
        description={t('clipboardPage.retentionDaysDesc')}
        settingId="clipboard-retention-days"
      >
        <NumberStepper
          value={clip.retentionDays}
          min={1}
          max={90}
          step={1}
          suffix={t('clipboardPage.daysSuffix')}
          onchange={(value) => void updateClipboard({ retentionDays: value })}
          disabled={busy}
        />
      </SettingRow>
      <SettingRow
        title={t('clipboardPage.maxTextKb')}
        description={t('clipboardPage.maxTextKbDesc')}
        settingId="clipboard-max-text-kb"
      >
        <NumberStepper
          value={clip.maxTextKb}
          min={16}
          max={4096}
          step={16}
          suffix=" KB"
          onchange={(value) => void updateClipboard({ maxTextKb: value })}
          disabled={busy}
        />
      </SettingRow>
    </SectionCard>

    <SectionCard title={t('clipboardPage.pasteTitle')}>
      <SettingRow
        title={t('clipboardPage.autoPaste')}
        description={t('clipboardPage.autoPasteDesc')}
        settingId="clipboard-auto-paste"
      >
        <Switch
          checked={clip.autoPaste}
          onchange={(next) => void updateClipboard({ autoPaste: next }, 'toast.saved')}
          disabled={busy}
          label={t('clipboardPage.autoPaste')}
        />
      </SettingRow>
      <SettingRow
        title={t('clipboardPage.restoreClipboard')}
        description={t('clipboardPage.restoreClipboardDesc')}
        settingId="clipboard-restore-clipboard"
      >
        <Switch
          checked={clip.restoreClipboard}
          onchange={(next) => void updateClipboard({ restoreClipboard: next }, 'toast.saved')}
          disabled={busy}
          label={t('clipboardPage.restoreClipboard')}
        />
      </SettingRow>
    </SectionCard>

    <SectionCard title={t('clipboardPage.storageTitle')}>
      <SettingRow
        title={t('clipboardPage.statsLabel')}
        description={statsText}
        settingId="clipboard-stats"
      />
      <SettingRow
        title={t('clipboardPage.cleanupCache')}
        description={t('clipboardPage.cleanupCacheDesc')}
        settingId="clipboard-cleanup-cache"
      >
        <Button onclick={() => void cleanupCache()} disabled={busy}>
          {t('common.clear')}
        </Button>
      </SettingRow>
      <SettingRow
        title={t('clipboardPage.clear')}
        description={t('clipboardPage.clearDesc')}
        settingId="clipboard-clear"
      >
        <Button variant="danger" onclick={() => void clearHistory()} disabled={busy}>
          {t('common.clear')}
        </Button>
      </SettingRow>
    </SectionCard>

    {#if isMac}
      <SectionCard>
        <SettingRow
          title={t('clipboardPage.permission')}
          description={t('clipboardPage.permissionDesc')}
          settingId="clipboard-permission"
        >
          <span class={['status', accessibilityTrusted ? 'ok' : 'warn']}>
            {accessibilityTrusted ? t('about.granted') : t('about.notGranted')}
          </span>
        </SettingRow>
        <div class="block">
          <span class="block-desc">{t('clipboardPage.permissionHint')}</span>
          <div class="actions">
            <Button onclick={() => void refreshRuntimeState()}>
              {t('clipboardPage.refresh')}
            </Button>
            <Button variant="primary" onclick={() => void openAccessibilitySettings()}>
              {t('clipboardPage.openSettings')}
            </Button>
          </div>
        </div>
      </SectionCard>
    {/if}

    {#if error}
      <div class="message error">{error}</div>
    {/if}
  {/if}
</div>

{#if pendingClear}
  <ConfirmDialog
    title={t('confirm.title')}
    message={t('clipboardPage.clearConfirm')}
    confirmLabel={t('common.clear')}
    danger
    onconfirm={() => void confirmClear()}
    oncancel={() => (pendingClear = false)}
  />
{/if}

<style>
  .page {
    display: flex;
    flex-direction: column;
    gap: 20px;
  }

  .state {
    padding: 32px 0;
    font-size: 13px;
    color: var(--fg-muted);
  }

  .block {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 15px 18px;
    border-top: 1px solid var(--separator);
  }

  .block-title {
    font-size: 13.5px;
    font-weight: 550;
    color: var(--fg);
  }

  .block-desc {
    font-size: 12px;
    color: var(--fg-muted);
    line-height: 1.55;
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    margin-top: 4px;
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
