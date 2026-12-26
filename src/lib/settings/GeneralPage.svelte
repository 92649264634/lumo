<script lang="ts">
  import { onMount } from 'svelte';
  import { api, errorText } from '../services/ipc';
  import { settingsStore } from '../stores/settingsStore.svelte';
  import SectionCard from '../components/settings/SectionCard.svelte';
  import SettingRow from '../components/settings/SettingRow.svelte';
  import Switch from '../components/settings/Switch.svelte';
  import Select from '../components/settings/Select.svelte';
  import NumberStepper from '../components/settings/NumberStepper.svelte';
  import KeyRecorder from '../components/settings/KeyRecorder.svelte';
  import PageHeader from '../components/settings/PageHeader.svelte';
  import Button from '../components/settings/Button.svelte';
  import { showSettingsToast } from './toast.svelte.js';
  import { t } from '../i18n/index.svelte.js';
  import {
    DEFAULT_ACCELERATOR,
    DEFAULT_SETTINGS_ACCELERATOR,
    formatAccelerator,
  } from '../hotkey';
  import { IS_MAC } from '../platform';
  import type { RecorderConflict } from '../types';
  import { findHotkeyConflict, quicklinkIdFromConflict } from './hotkeyConflict';

  let autostart = $state(false);
  let loading = $state(true);
  let busy = $state(false);
  let error = $state<string | null>(null);
  let spotlightHotkey = $state<string | null>(null);
  let accessibilityTrusted = $state(true);
  let replacingSpotlight = $state(false);
  let permissionTimer: ReturnType<typeof setInterval> | null = null;

  const settings = $derived(settingsStore.settings);

  const SCREEN_OPTIONS = $derived([
    { value: 'cursor', label: t('general.launchScreenCursor') },
    { value: 'primary', label: t('general.launchScreenPrimary') },
  ]);

  const LANGUAGE_OPTIONS = $derived([
    { value: 'zh-CN', label: t('lang.zh') },
    { value: 'en', label: t('lang.en') },
  ]);

  onMount(() => {
    Promise.all([api.autostartGet(), settingsStore.refresh()])
      .then(([enabled]) => {
        autostart = enabled;
        error = null;
      })
      .catch((err) => {
        error = errorText(err);
      })
      .finally(() => {
        loading = false;
      });
    if (IS_MAC) {
      void api
        .spotlightHotkey()
        .then((value) => (spotlightHotkey = value))
        .catch(() => {});
      void refreshPermission();
      window.addEventListener('focus', refreshPermission);
      permissionTimer = setInterval(() => {
        if (document.visibilityState === 'visible') void refreshPermission();
      }, 1500);
    }
    return () => {
      if (IS_MAC) {
        window.removeEventListener('focus', refreshPermission);
        if (permissionTimer) clearInterval(permissionTimer);
      }
    };
  });

  async function refreshPermission() {
    if (!IS_MAC) return;
    try {
      const status = await api.permissionStatus();
      accessibilityTrusted = status.accessibility;
    } catch {
      // 权限查询失败时保持当前状态
    }
  }

  async function openAccessibilityPermission() {
    try {
      await api.openAccessibilitySettings();
    } catch (err) {
      showSettingsToast(errorText(err), 'error');
    }
  }

  async function updateGeneral(patch: Record<string, unknown>): Promise<boolean> {
    if (busy) return false;
    busy = true;
    try {
      await settingsStore.updateSection('general', patch);
      return true;
    } catch (err) {
      showSettingsToast(errorText(err), 'error');
      return false;
    } finally {
      busy = false;
    }
  }

  async function toggleAutostart(next: boolean) {
    if (busy) return;
    busy = true;
    const previous = autostart;
    autostart = next;
    try {
      autostart = await api.autostartSet(next);
      showSettingsToast(autostart ? t('toast.autostartOn') : t('toast.autostartOff'));
    } catch (err) {
      autostart = previous;
      showSettingsToast(errorText(err), 'error');
    } finally {
      busy = false;
    }
  }

  async function toggleFlag(
    field: 'hideOnBlur' | 'hideAfterAction',
    next: boolean,
    okKey: string,
  ) {
    if (!settings || busy) return;
    const previous = settings;
    settingsStore.settings = {
      ...settings,
      general: { ...settings.general, [field]: next },
    };
    const ok = await updateGeneral({ [field]: next });
    if (!ok) {
      settingsStore.settings = previous;
      return;
    }
    showSettingsToast(t(okKey));
  }

  async function changeHotkey(accelerator: string) {
    if (await updateGeneral({ hotkey: accelerator })) {
      showSettingsToast(t('toast.hotkeySaved'));
    }
  }

  async function changeSettingsHotkey(accelerator: string) {
    if (await updateGeneral({ settingsHotkey: accelerator })) {
      showSettingsToast(t('toast.hotkeySaved'));
    }
  }

  async function replaceSpotlight() {
    if (!spotlightHotkey || busy || replacingSpotlight) return;
    const accelerator = spotlightHotkey;
    const conflict = await findHotkeyConflict(accelerator, { target: 'launcher' });
    if (conflict) {
      showSettingsToast(
        t('hotkey.conflict', {
          shortcut: formatAccelerator(accelerator),
          name: conflict.label,
        }),
        'error',
      );
      return;
    }
    replacingSpotlight = true;
    busy = true;
    try {
      await api.disableSpotlightHotkey();
      await settingsStore.updateSection('general', { hotkey: accelerator });
      spotlightHotkey = null;
      showSettingsToast(t('general.replacedSpotlightToast'));
    } catch (err) {
      showSettingsToast(
        t('general.spotlightReplaceFailed', { error: errorText(err) }),
        'error',
      );
    } finally {
      replacingSpotlight = false;
      busy = false;
    }
  }

  async function replaceHotkeyConflict(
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
    if (conflict.key === 'clipboard') {
      // 与剪贴板主热键冲突时交换两者
      return updateGeneral({ hotkey: accelerator, clipboardHotkey: general.hotkey });
    }
    if (conflict.key === 'settings') {
      // 与设置页热键冲突时交换两者
      return updateGeneral({ hotkey: accelerator, settingsHotkey: general.hotkey });
    }
    return false;
  }

  async function replaceSettingsHotkeyConflict(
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
    if (conflict.key === 'launcher') {
      return updateGeneral({ settingsHotkey: accelerator, hotkey: general.settingsHotkey });
    }
    if (conflict.key === 'clipboard') {
      return updateGeneral({
        settingsHotkey: accelerator,
        clipboardHotkey: general.settingsHotkey,
      });
    }
    return false;
  }


  async function changeSelect(field: 'launchScreen' | 'language', value: string) {
    if (await updateGeneral({ [field]: value })) {
      showSettingsToast(t('toast.saved'));
    }
  }

  async function changeNumber(
    field: 'verticalPosition' | 'windowWidth' | 'maxRows',
    value: number,
  ) {
    if (await updateGeneral({ [field]: value })) {
      showSettingsToast(t('toast.saved'));
    }
  }
</script>

<div class="page">
  <PageHeader title={t('general.title')} description={t('general.desc')} />

  {#if loading || !settings}
    <div class="state">{t('common.loading')}</div>
  {:else}
    <SectionCard>
      <SettingRow
        title={t('general.autostart')}
        description={t('general.autostartDesc')}
        settingId="general-autostart"
      >
        <Switch
          checked={autostart}
          onchange={(next) => void toggleAutostart(next)}
          disabled={busy}
          label={t('general.autostart')}
        />
      </SettingRow>

      <SettingRow
        title={t('general.hotkey')}
        description={t('general.hotkeyDesc')}
        settingId="general-hotkey"
      >
        <KeyRecorder
          value={settings.general.hotkey}
          onchange={(accelerator) => void changeHotkey(accelerator)}
          checkConflict={(accelerator) => findHotkeyConflict(accelerator, { target: 'launcher' })}
          onReplace={(accelerator, conflict) => replaceHotkeyConflict(accelerator, conflict)}
          disabled={busy}
        />
        {#if IS_MAC && !accessibilityTrusted}
          <Button
            variant="warn"
            title={t('general.hotkeyPermissionDesc')}
            onclick={() => void openAccessibilityPermission()}
          >
            {t('general.hotkeyPermissionGrant')}
          </Button>
        {/if}
        {#if IS_MAC && spotlightHotkey}
          <Button
            title={formatAccelerator(spotlightHotkey)}
            onclick={() => void replaceSpotlight()}
            disabled={busy || replacingSpotlight}
          >
            {replacingSpotlight ? t('general.replacingSpotlight') : t('general.replaceSpotlight')}
          </Button>
        {/if}
        <Button
          onclick={() => void changeHotkey(DEFAULT_ACCELERATOR)}
          disabled={busy || settings.general.hotkey === DEFAULT_ACCELERATOR}
        >
          {t('general.hotkeyReset')}
        </Button>
      </SettingRow>

      <SettingRow
        title={t('general.settingsHotkey')}
        description={t('general.settingsHotkeyDesc')}
        settingId="general-settings-hotkey"
      >
        <KeyRecorder
          value={settings.general.settingsHotkey}
          onchange={(accelerator) => void changeSettingsHotkey(accelerator)}
          checkConflict={(accelerator) =>
            findHotkeyConflict(accelerator, { target: 'settings' })}
          onReplace={(accelerator, conflict) =>
            replaceSettingsHotkeyConflict(accelerator, conflict)}
          disabled={busy}
        />
        <Button
          onclick={() => void changeSettingsHotkey(DEFAULT_SETTINGS_ACCELERATOR)}
          disabled={busy ||
            settings.general.settingsHotkey === DEFAULT_SETTINGS_ACCELERATOR}
        >
          {t('general.hotkeyReset')}
        </Button>
      </SettingRow>

      <SettingRow
        title={t('general.hideOnBlur')}
        description={t('general.hideOnBlurDesc')}
        settingId="general-hide-on-blur"
      >
        <Switch
          checked={settings.general.hideOnBlur}
          onchange={(next) =>
            void toggleFlag('hideOnBlur', next, next ? 'toast.blurOn' : 'toast.blurOff')}
          disabled={busy}
          label={t('general.hideOnBlur')}
        />
      </SettingRow>

      <SettingRow
        title={t('general.hideAfterAction')}
        description={t('general.hideAfterActionDesc')}
        settingId="general-hide-after-action"
      >
        <Switch
          checked={settings.general.hideAfterAction}
          onchange={(next) => void toggleFlag('hideAfterAction', next, 'toast.saved')}
          disabled={busy}
          label={t('general.hideAfterAction')}
        />
      </SettingRow>

      <SettingRow
        title={t('general.language')}
        description={t('general.languageDesc')}
        settingId="general-language"
      >
        <Select
          value={settings.general.language}
          options={LANGUAGE_OPTIONS}
          onchange={(value) => void changeSelect('language', value)}
          disabled={busy}
        />
      </SettingRow>
    </SectionCard>

    <SectionCard>
      <SettingRow
        title={t('general.launchScreen')}
        description={t('general.launchScreenDesc')}
        settingId="general-launch-screen"
      >
        <Select
          value={settings.general.launchScreen}
          options={SCREEN_OPTIONS}
          onchange={(value) => void changeSelect('launchScreen', value)}
          disabled={busy}
        />
      </SettingRow>

      <SettingRow
        title={t('general.verticalPosition')}
        description={t('general.verticalPositionDesc')}
        settingId="general-vertical-position"
      >
        <NumberStepper
          value={settings.general.verticalPosition}
          min={5}
          max={50}
          step={1}
          suffix="%"
          onchange={(value) => void changeNumber('verticalPosition', value)}
          disabled={busy}
        />
      </SettingRow>

      <SettingRow
        title={t('general.windowWidth')}
        description={t('general.windowWidthDesc')}
        settingId="general-window-width"
      >
        <NumberStepper
          value={settings.general.windowWidth}
          min={480}
          max={900}
          step={40}
          suffix="px"
          onchange={(value) => void changeNumber('windowWidth', value)}
          disabled={busy}
        />
      </SettingRow>

      <SettingRow
        title={t('general.maxRows')}
        description={t('general.maxRowsDesc')}
        settingId="general-max-rows"
      >
        <NumberStepper
          value={settings.general.maxRows}
          min={4}
          max={20}
          step={1}
          suffix={t('general.rowsSuffix')}
          onchange={(value) => void changeNumber('maxRows', value)}
          disabled={busy}
        />
      </SettingRow>
    </SectionCard>

    <SectionCard title={t('general.searchSyntax')}>
      <div class="syntax" data-setting-id="general-search-syntax">
        <p class="syntax-desc">{t('general.searchSyntaxDesc')}</p>
        <ul class="syntax-list">
          <li><code>type:image</code> / <code>type:text</code><span>{t('general.searchSyntaxType')}</span></li>
          <li><code>app:微信</code><span>{t('general.searchSyntaxApp')}</span></li>
          <li><code>gh rust</code><span>{t('general.searchSyntaxArg')}</span></li>
          <li><span>{t('general.searchSyntaxPinyin')}</span></li>
        </ul>
      </div>
    </SectionCard>

    {#if error}<div class="message error">{error}</div>{/if}
  {/if}
</div>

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

  .message.error {
    font-size: 12px;
    color: var(--accent-danger);
  }

  .syntax {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 15px 18px;
  }

  .syntax-desc {
    margin: 0;
    font-size: 12.5px;
    line-height: 1.55;
    color: var(--fg-muted);
  }

  .syntax-list {
    display: flex;
    flex-direction: column;
    gap: 8px;
    margin: 0;
    padding: 0;
    list-style: none;
    font-size: 12.5px;
    color: var(--fg-muted);
  }

  .syntax-list li {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 8px;
  }

  .syntax-list code {
    padding: 2px 6px;
    border-radius: 6px;
    background: var(--chip-bg);
    color: var(--fg);
    font-family: var(--font-mono);
    font-size: 11.5px;
  }
</style>
