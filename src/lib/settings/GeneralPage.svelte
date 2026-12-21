<script lang="ts">
  import { onMount } from 'svelte';
  import { api, errorText } from '../services/ipc';
  import SectionCard from '../components/settings/SectionCard.svelte';
  import SettingRow from '../components/settings/SettingRow.svelte';
  import Switch from '../components/settings/Switch.svelte';
  import { showSettingsToast } from './toast.svelte.js';
  import type { AppSettings } from '../bindings';
  import type { AppInfo } from '../bindings';

  let autostart = $state(false);
  let loading = $state(true);
  let busy = $state(false);
  let error = $state<string | null>(null);
  let settings = $state<AppSettings | null>(null);
  let info = $state<AppInfo | null>(null);

  async function refresh() {
    try {
      const [enabled, appSettings, appInfo] = await Promise.all([
        api.autostartGet(),
        api.settingsGet(),
        api.appInfo(),
      ]);
      autostart = enabled;
      settings = appSettings;
      info = appInfo;
      error = null;
    } catch (err) {
      error = errorText(err);
    } finally {
      loading = false;
    }
  }

  onMount(() => {
    void refresh();
  });

  async function toggleAutostart(next: boolean) {
    if (busy) return;
    busy = true;
    const previous = autostart;
    autostart = next; // 乐观更新
    try {
      autostart = await api.autostartSet(next);
      showSettingsToast(autostart ? '已开启开机自启' : '已关闭开机自启');
    } catch (err) {
      autostart = previous; // 失败回滚
      showSettingsToast(errorText(err), 'error');
    } finally {
      busy = false;
    }
  }

  async function toggleHideOnBlur(next: boolean) {
    if (!settings || busy) return;
    busy = true;
    const previous = settings;
    settings = { ...settings, general: { ...settings.general, hideOnBlur: next } }; // 乐观更新
    try {
      settings = await api.settingsUpdateSection('general', { hideOnBlur: next });
      showSettingsToast(next ? '已开启失焦自动隐藏' : '已关闭失焦自动隐藏');
    } catch (err) {
      settings = previous; // 失败回滚
      showSettingsToast(errorText(err), 'error');
    } finally {
      busy = false;
    }
  }
</script>

<div class="page">
  <header class="page-header">
    <div>
      <h1>通用</h1>
      <p class="desc">基础行为与启动设置</p>
    </div>
  </header>

  {#if loading || !settings}
    <div class="state">加载中…</div>
  {:else}
    <SectionCard>
      <SettingRow
        title="开机自启"
        description="登录系统后自动启动 Lumo，常驻菜单栏监听全局热键与剪贴板"
        settingId="general-autostart"
      >
        <Switch checked={autostart} onchange={toggleAutostart} disabled={busy} label="开机自启" />
      </SettingRow>
      <SettingRow
        title="失焦自动隐藏"
        description="点击其他应用时自动收起启动器面板"
        settingId="general-hide-on-blur"
      >
        <Switch
          checked={settings.general.hideOnBlur}
          onchange={toggleHideOnBlur}
          disabled={busy}
          label="失焦自动隐藏"
        />
      </SettingRow>
      <SettingRow
        title="唤起热键"
        description={`当前内置热键：${settings.general.hotkey || info?.hotkey || ''}（自定义热键在下一阶段提供）`}
        settingId="general-hotkey"
      />
    </SectionCard>

    {#if error}<div class="message error">{error}</div>{/if}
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

  .message.error {
    font-size: 12px;
    color: var(--accent-danger);
  }
</style>
