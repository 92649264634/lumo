<script lang="ts">
  import { onMount } from 'svelte';
  import { api, errorText } from '../services/ipc';
  import type { AppInfo } from '../bindings';

  let autostart = $state(false);
  let loading = $state(true);
  let busy = $state(false);
  let error = $state<string | null>(null);
  let message = $state<string | null>(null);
  let info = $state<AppInfo | null>(null);

  async function refresh() {
    try {
      const [enabled, appInfo] = await Promise.all([api.autostartGet(), api.appInfo()]);
      autostart = enabled;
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

  async function toggleAutostart() {
    if (busy) return;
    busy = true;
    error = null;
    message = null;
    try {
      const next = await api.autostartSet(!autostart);
      autostart = next;
      message = next ? '已开启开机自启' : '已关闭开机自启';
    } catch (err) {
      error = errorText(err);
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

  {#if loading}
    <div class="state">加载中…</div>
  {:else}
    <section class="card">
      <div class="row">
        <div class="row-text">
          <span class="row-title">开机自启</span>
          <span class="row-desc">登录系统后自动启动 Lumo，常驻菜单栏监听全局热键与剪贴板</span>
        </div>
        <button
          type="button"
          class={['btn', autostart && 'active']}
          onclick={() => void toggleAutostart()}
          disabled={busy}
        >
          {autostart ? '已开启' : '已关闭'}
        </button>
      </div>
      <div class="row">
        <div class="row-text">
          <span class="row-title">唤起热键</span>
          <span class="row-desc">当前内置热键：{info?.hotkey ?? ''}（自定义热键在后续版本提供）</span>
        </div>
      </div>
    </section>

    {#if message}<div class="message">{message}</div>{/if}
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
    gap: 16px;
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
  }

  .row-title {
    font-size: 13px;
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

  .btn.active {
    border-color: var(--accent);
    color: var(--accent);
  }

  .btn:disabled {
    opacity: 0.5;
  }

  .message {
    font-size: 12px;
    color: var(--fg-muted);
  }

  .message.error {
    color: var(--accent-danger);
  }
</style>
