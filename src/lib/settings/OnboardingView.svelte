<script lang="ts">
  import { t } from '../i18n/index.svelte.js';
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
      if (document.visibilityState !== 'visible') return;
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
      <h1>{t('onboarding.welcome')}</h1>
      <p>{t('onboarding.tagline')}</p>
    </div>
  </div>

  <div class="cards">
    <div class="feature">
      <h3>{t('onboarding.hotkeyTitle')}</h3>
      <p>{t('onboarding.hotkeyDesc', { hotkey: hotkey || '⌥Space' })}</p>
    </div>
    <div class="feature">
      <h3>{t('onboarding.quicklinkTitle')}</h3>
      <p>{t('onboarding.quicklinkDesc')}</p>
    </div>
    <div class="feature">
      <h3>{t('onboarding.clipboardTitle')}</h3>
      <p>{t('onboarding.clipboardDesc')}</p>
    </div>
  </div>

  {#if isMac}
    <div class="permission">
      <div class="perm-text">
        <h3>{t('onboarding.permissionTitle')}</h3>
        <p>{t('onboarding.permissionDesc')}</p>
      </div>
      <div class="perm-actions">
        <span class={['status', accessibilityTrusted ? 'ok' : 'warn']}>
          {accessibilityTrusted ? t('about.granted') : t('about.notGranted')}
        </span>
        <button type="button" class="btn" onclick={() => void openAccessibility()}>
          {t('onboarding.openSettings')}
        </button>
      </div>
    </div>
  {/if}

  {#if error}<div class="error">{error}</div>{/if}

  <div class="actions">
    <button type="button" class="primary" onclick={() => void complete()} disabled={completing}>
      {completing ? t('onboarding.starting') : t('onboarding.start')}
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
