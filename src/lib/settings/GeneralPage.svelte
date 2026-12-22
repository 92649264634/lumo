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
  import { showSettingsToast } from './toast.svelte.js';
  import { t } from '../i18n/index.svelte.js';
  import { DEFAULT_ACCELERATOR, formatAccelerator } from '../hotkey';
  import { IS_MAC } from '../platform';
  import type { AppInfo } from '../bindings';
  import type { RecorderConflict } from '../types';
  import { findHotkeyConflict, quicklinkIdFromConflict } from './hotkeyConflict';

  let autostart = $state(false);
  let loading = $state(true);
  let busy = $state(false);
  let error = $state<string | null>(null);
  let info = $state<AppInfo | null>(null);
  let spotlightHotkey = $state<string | null>(null);
  let accessibilityTrusted = $state(true);
  let replacingSpotlight = $state(false);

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
    Promise.all([api.autostartGet(), api.appInfo(), settingsStore.refresh()])
      .then(([enabled, appInfo]) => {
        autostart = enabled;
        info = appInfo;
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
    }
    return () => {
      if (IS_MAC) window.removeEventListener('focus', refreshPermission);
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
  <header class="page-header">
    <div>
      <h1>{t('general.title')}</h1>
      <p class="desc">{t('general.desc')}</p>
    </div>
  </header>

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
          <button
            type="button"
            class="btn warn"
            title={t('general.hotkeyPermissionDesc')}
            onclick={() => void openAccessibilityPermission()}
          >
            {t('general.hotkeyPermissionGrant')}
          </button>
        {/if}
        {#if IS_MAC && spotlightHotkey}
          <button
            type="button"
            class="btn"
            title={formatAccelerator(spotlightHotkey)}
            onclick={() => void replaceSpotlight()}
            disabled={busy || replacingSpotlight}
          >
            {replacingSpotlight ? t('general.replacingSpotlight') : t('general.replaceSpotlight')}
          </button>
        {/if}
        <button
          type="button"
          class="btn"
          onclick={() => void changeHotkey(DEFAULT_ACCELERATOR)}
          disabled={busy || settings.general.hotkey === DEFAULT_ACCELERATOR}
        >
          {t('general.hotkeyReset')}
        </button>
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
    <span class="sr-meta">{info?.version ?? ''}</span>
  {/if}
</div>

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
    opacity: 0.45;
  }

  .message.error {
    font-size: 12px;
    color: var(--accent-danger);
  }

  .syntax {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 14px 16px;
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

  .sr-meta {
    display: none;
  }
</style>
