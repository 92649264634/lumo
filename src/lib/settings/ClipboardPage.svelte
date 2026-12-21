<script lang="ts">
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
      message = paused ? '已暂停记录剪贴板' : '已恢复记录剪贴板';
    } catch (err) {
      error = errorText(err);
    } finally {
      busy = false;
    }
  }

  async function clearHistory() {
    if (busy) return;
    if (!window.confirm('清空所有未置顶的剪贴板历史？置顶项会保留。')) return;
    busy = true;
    try {
      await api.clipboardClear();
      message = '已清空未置顶的剪贴板历史';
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
      <h1>剪贴板</h1>
      <p class="desc">监听系统剪贴板，保存文本与图片历史</p>
    </div>
  </header>

  {#if loading}
    <div class="state">加载中…</div>
  {:else}
    <section class="card">
      <div class="row" data-setting-id="clipboard-pause">
        <div class="row-text">
          <span class="row-title">暂停记录</span>
          <span class="row-desc">开启后新的复制内容不会写入历史（已有历史保留）</span>
        </div>
        <Switch checked={paused} onchange={() => void togglePaused()} disabled={busy} label="暂停记录" />
      </div>
      <div class="row" data-setting-id="clipboard-clear">
        <div class="row-text">
          <span class="row-title">清空历史</span>
          <span class="row-desc">删除所有未置顶的记录及图片文件，置顶项保留</span>
        </div>
        <button type="button" class="btn danger" onclick={() => void clearHistory()} disabled={busy}>
          清空
        </button>
      </div>
    </section>

    {#if isMac}
      <section class="card" data-setting-id="clipboard-permission">
        <div class="row">
          <div class="row-text">
            <span class="row-title">辅助功能权限</span>
            <span class="row-desc">用于回车后自动粘贴（模拟 ⌘V）；未授权时回车仅把内容复制回剪贴板</span>
          </div>
          <span class={['status', accessibilityTrusted ? 'ok' : 'warn']}>
            {accessibilityTrusted ? '已授权' : '未授权'}
          </span>
        </div>
        <div class="row">
          <div class="row-text">
            <span class="row-desc">
              在「系统设置 → 隐私与安全性 → 辅助功能」中勾选 Lumo，然后回到这里刷新
            </span>
          </div>
          <div class="actions">
            <button type="button" class="btn" onclick={() => void refresh()}>刷新状态</button>
            <button type="button" class="btn primary" onclick={() => void openAccessibilitySettings()}>
              打开系统设置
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
