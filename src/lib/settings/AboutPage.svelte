<script lang="ts">
  import { onMount } from 'svelte';
  import { api, errorText } from '../services/ipc';
  import { themeStore } from '../stores/theme.svelte';
  import { showSettingsToast } from './toast.svelte.js';
  import type { AppInfo } from '../bindings';

  const isMac = /Mac/i.test(navigator.userAgent);

  let info = $state<AppInfo | null>(null);
  let accessibilityTrusted = $state(false);
  let error = $state<string | null>(null);
  let loading = $state(true);
  let busy = $state(false);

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
  });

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
      showSettingsToast('已重置外观为默认');
    } catch (err) {
      showSettingsToast(errorText(err), 'error');
    } finally {
      busy = false;
    }
  }

  async function clearQuicklinks() {
    if (busy) return;
    if (!window.confirm('确定清空全部 Quicklink？此操作不可恢复，建议先导出备份。')) return;
    busy = true;
    try {
      await api.quicklinkClear();
      showSettingsToast('已清空 Quicklink');
    } catch (err) {
      showSettingsToast(errorText(err), 'error');
    } finally {
      busy = false;
    }
  }

  async function clearClipboard() {
    if (busy) return;
    if (!window.confirm('确定清空未置顶的剪贴板历史？')) return;
    busy = true;
    try {
      await api.clipboardClear();
      showSettingsToast('已清空剪贴板历史');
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
      <h1>关于</h1>
      <p class="desc">版本信息、数据与日志目录、权限状态</p>
    </div>
  </header>

  {#if loading}
    <div class="state">加载中…</div>
  {:else if info}
    <section class="card">
      <div class="row" data-setting-id="about-version">
        <span class="row-title">Lumo</span>
        <span class="row-value">v{info.version}</span>
      </div>
      <div class="row">
        <span class="row-title">唤起热键</span>
        <span class="row-value">{info.hotkey}</span>
      </div>
      <div class="row" data-setting-id="about-dirs">
        <div class="row-text">
          <span class="row-title">数据目录</span>
          <span class="row-path">{info.dataDir}</span>
        </div>
        <button type="button" class="btn" onclick={() => void openDataDir()}>打开</button>
      </div>
      <div class="row">
        <div class="row-text">
          <span class="row-title">日志目录</span>
          <span class="row-path">{info.logDir}</span>
        </div>
        <button type="button" class="btn" onclick={() => void openLogDir()}>打开</button>
      </div>
      {#if isMac}
        <div class="row" data-setting-id="about-permission">
          <div class="row-text">
            <span class="row-title">辅助功能权限</span>
            <span class="row-desc">自动粘贴（模拟 ⌘V）所需；未授权时回车仅复制回剪贴板</span>
          </div>
          <span class={['status', accessibilityTrusted ? 'ok' : 'warn']}>
            {accessibilityTrusted ? '已授权' : '未授权'}
          </span>
          <button type="button" class="btn" onclick={() => void openAccessibility()}>
            去授权
          </button>
        </div>
      {/if}
    </section>
    <section class="card danger-card" data-setting-id="about-danger">
      <div class="row">
        <div class="row-text">
          <span class="row-title">重置外观</span>
          <span class="row-desc">恢复跟随系统与默认主题、清除强调色覆盖</span>
        </div>
        <button type="button" class="btn" onclick={() => void resetAppearance()} disabled={busy}>
          重置
        </button>
      </div>
      <div class="row">
        <div class="row-text">
          <span class="row-title">清空 Quicklink</span>
          <span class="row-desc">删除全部 Quicklink 配置（不可恢复，可先导出备份）</span>
        </div>
        <button type="button" class="btn danger" onclick={() => void clearQuicklinks()} disabled={busy}>
          清空
        </button>
      </div>
      <div class="row">
        <div class="row-text">
          <span class="row-title">清空剪贴板历史</span>
          <span class="row-desc">删除所有未置顶的剪贴板记录与图片文件</span>
        </div>
        <button type="button" class="btn danger" onclick={() => void clearClipboard()} disabled={busy}>
          清空
        </button>
      </div>
    </section>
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
    gap: 12px;
    padding: 12px 14px;
    border-top: 1px solid var(--separator);
  }

  .row:first-child {
    border-top: none;
  }

  .row-text {
    display: flex;
    flex-direction: column;
    gap: 3px;
    min-width: 0;
    flex: 1;
  }

  .row-title {
    font-size: 13px;
    flex: none;
  }

  .row-value {
    font-size: 12px;
    color: var(--fg-muted);
    font-family: var(--font-mono);
  }

  .row-path {
    font-size: 11px;
    color: var(--fg-muted);
    font-family: var(--font-mono);
    overflow-wrap: anywhere;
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

  .btn.danger {
    color: var(--accent-danger);
  }

  .danger-card {
    margin-top: 2px;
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

  .message.error {
    font-size: 12px;
    color: var(--accent-danger);
  }
</style>
