<script lang="ts">
  import { onMount } from 'svelte';
  import { api, errorText } from '../services/ipc';

  let { oncomplete }: { oncomplete: () => void } = $props();

  const isMac = /Mac/i.test(navigator.userAgent);

  let hotkey = $state('');
  let accessibilityTrusted = $state(false);
  let error = $state<string | null>(null);
  let completing = $state(false);
  let timer: ReturnType<typeof setInterval> | null = null;

  async function refresh() {
    try {
      const state = await api.onboardingState();
      hotkey = state.hotkey;
      if (isMac) {
        const permission = await api.permissionStatus();
        accessibilityTrusted = permission.accessibility;
      }
      error = null;
    } catch (err) {
      error = errorText(err);
    }
  }

  onMount(() => {
    void refresh();
    timer = setInterval(() => {
      void refresh();
    }, 1500);
    return () => {
      if (timer) clearInterval(timer);
    };
  });

  async function openAccessibility() {
    try {
      await api.openAccessibilitySettings();
    } catch (err) {
      error = errorText(err);
    }
  }

  async function complete() {
    if (completing) return;
    completing = true;
    try {
      await api.onboardingComplete();
      oncomplete();
    } catch (err) {
      error = errorText(err);
    } finally {
      completing = false;
    }
  }
</script>

<div class="onboarding">
  <div class="hero">
    <span class="brand-mark">L</span>
    <div>
      <h1>欢迎使用 Lumo</h1>
      <p>常驻后台的快捷启动器：Quicklink + 剪贴板历史</p>
    </div>
  </div>

  <div class="cards">
    <div class="feature">
      <h3>全局热键</h3>
      <p>按 <kbd>{hotkey || '⌥Space'}</kbd> 随时唤起或隐藏，<kbd>Esc</kbd> 或点击别处自动收起。</p>
    </div>
    <div class="feature">
      <h3>Quicklink</h3>
      <p>输入「关键词 + 空格 + 参数」直接搜索或打开应用/文件，例如 <code>gh rust</code>；也可按 Tab 管理。</p>
    </div>
    <div class="feature">
      <h3>剪贴板历史</h3>
      <p>自动记录复制的文本与图片；回车粘贴、⌥↵ 仅复制、Tab 打开动作面板（置顶/删除/预览）。</p>
    </div>
  </div>

  {#if isMac}
    <div class="permission">
      <div class="perm-text">
        <h3>辅助功能权限</h3>
        <p>用于回车后自动粘贴（模拟 ⌘V）。不授权也能用：回车会把内容复制回剪贴板，你手动按 ⌘V 即可。</p>
      </div>
      <div class="perm-actions">
        <span class={['status', accessibilityTrusted ? 'ok' : 'warn']}>
          {accessibilityTrusted ? '已授权' : '未授权'}
        </span>
        <button type="button" class="btn" onclick={() => void openAccessibility()}>
          打开系统设置
        </button>
      </div>
    </div>
  {/if}

  {#if error}<div class="error">{error}</div>{/if}

  <div class="actions">
    <button type="button" class="primary" onclick={() => void complete()} disabled={completing}>
      {completing ? '正在进入…' : '开始使用'}
    </button>
  </div>
</div>

<style>
  .onboarding {
    display: flex;
    flex-direction: column;
    gap: 18px;
    width: 100%;
    max-width: 640px;
    margin: 0 auto;
    padding: 28px 24px;
    box-sizing: border-box;
  }

  .hero {
    display: flex;
    align-items: center;
    gap: 12px;
  }

  .brand-mark {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 36px;
    height: 36px;
    border-radius: 10px;
    background: var(--accent);
    color: var(--accent-text);
    font-size: 20px;
    font-weight: 700;
  }

  h1 {
    margin: 0;
    font-size: 19px;
  }

  .hero p {
    margin: 3px 0 0;
    font-size: 12px;
    color: var(--fg-muted);
  }

  .cards {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 10px;
  }

  .feature {
    padding: 12px;
    border: 1px solid var(--line-soft);
    border-radius: 8px;
    background: var(--surface-soft);
  }

  .feature h3,
  .permission h3 {
    margin: 0 0 6px;
    font-size: 13px;
  }

  .feature p,
  .permission p {
    margin: 0;
    font-size: 11px;
    line-height: 1.6;
    color: var(--fg-muted);
  }

  kbd,
  code {
    padding: 0 4px;
    border: 1px solid var(--kbd-border);
    border-radius: 4px;
    background: var(--kbd-bg);
    font-family: var(--font-mono);
    font-size: 10px;
  }

  code {
    border: none;
    padding: 0 2px;
  }

  .permission {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    padding: 12px 14px;
    border: 1px solid var(--line-soft);
    border-radius: 8px;
  }

  .perm-actions {
    display: flex;
    align-items: center;
    gap: 8px;
    flex: none;
  }

  .status {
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
  }

  .btn:hover {
    background: var(--hover-bg);
  }

  .actions {
    display: flex;
    justify-content: flex-end;
  }

  .primary {
    height: 32px;
    padding: 0 20px;
    border: none;
    border-radius: 7px;
    background: var(--accent);
    color: var(--accent-text);
    font: inherit;
    font-size: 13px;
    font-weight: 600;
    cursor: default;
  }

  .primary:disabled {
    opacity: 0.6;
  }

  .error {
    font-size: 12px;
    color: var(--accent-danger);
  }
</style>
