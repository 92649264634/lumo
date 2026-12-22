<script lang="ts">
  import { t } from '../i18n/index.svelte.js';
  import { onMount } from 'svelte';
  import { api, errorText } from '../services/ipc';
  import Button from '../components/settings/Button.svelte';

  let { oncomplete }: { oncomplete: () => void } = $props();

  import { IS_MAC } from '../platform';
  const isMac = IS_MAC;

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
        <Button onclick={() => void openAccessibility()}>
          {t('onboarding.openSettings')}
        </Button>
      </div>
    </div>
  {/if}

  {#if error}<div class="error">{error}</div>{/if}

  <div class="actions">
    <Button variant="primary" size="lg" onclick={() => void complete()} disabled={completing}>
      {completing ? t('onboarding.starting') : t('onboarding.start')}
    </Button>
  </div>
</div>

<style>
  .onboarding {
    display: flex;
    flex-direction: column;
    gap: 22px;
    width: 100%;
    max-width: 660px;
    margin: 0 auto;
    padding: 32px 28px;
    box-sizing: border-box;
  }

  .hero {
    display: flex;
    align-items: center;
    gap: 14px;
  }

  .brand-mark {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 42px;
    height: 42px;
    border-radius: 12px;
    background: var(--accent);
    color: var(--accent-text);
    font-size: 23px;
    font-weight: 700;
    box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.25), 0 6px 16px -6px var(--accent-ring);
  }

  h1 {
    margin: 0;
    font-size: 24px;
    font-weight: 650;
    line-height: 1.25;
    letter-spacing: -0.02em;
  }

  .hero p {
    margin: 4px 0 0;
    font-size: 13px;
    color: var(--fg-muted);
  }

  .cards {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 12px;
  }

  .feature {
    padding: 16px;
    border: 1px solid var(--line-soft);
    border-radius: 14px;
    background: var(--bg-card);
    box-shadow: var(--card-shadow);
  }

  .feature h3,
  .permission h3 {
    margin: 0 0 6px;
    font-size: 14px;
    font-weight: 600;
  }

  .feature p,
  .permission p {
    margin: 0;
    font-size: 12px;
    line-height: 1.55;
    color: var(--fg-muted);
  }

  .permission {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    padding: 14px 16px;
    border: 1px solid var(--line-soft);
    border-radius: 14px;
    background: var(--bg-card);
    box-shadow: var(--card-shadow);
  }

  .perm-actions {
    display: flex;
    align-items: center;
    gap: 10px;
    flex: none;
  }

  .status {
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

  .actions {
    display: flex;
    justify-content: flex-end;
  }

  .error {
    font-size: 12px;
    color: var(--accent-danger);
  }
</style>
