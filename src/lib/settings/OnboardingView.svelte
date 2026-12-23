<script lang="ts">
  import { t } from '../i18n/index.svelte.js';
  import { onMount } from 'svelte';
  import { api, errorText } from '../services/ipc';
  import Button from '../components/settings/Button.svelte';
  import Icon from '../components/Icon.svelte';
  import BrandMark from '../components/BrandMark.svelte';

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
    <span class="hero-mark" aria-hidden="true"><BrandMark size={36} /></span>
    <div class="hero-text">
      <h1>{t('onboarding.welcome')}</h1>
      <p>{t('onboarding.tagline')}</p>
    </div>
  </div>

  <div class="cards">
    <div class="feature" style:--i={0}>
      <span class="feature-icon tone-blue" aria-hidden="true"><Icon name="bolt" size={19} /></span>
      <h3>{t('onboarding.hotkeyTitle')}</h3>
      <p>{t('onboarding.hotkeyDesc', { hotkey: hotkey || '⌥Space' })}</p>
    </div>
    <div class="feature" style:--i={1}>
      <span class="feature-icon tone-amber" aria-hidden="true"><Icon name="search" size={19} /></span>
      <h3>{t('onboarding.quicklinkTitle')}</h3>
      <p>{t('onboarding.quicklinkDesc')}</p>
    </div>
    <div class="feature" style:--i={2}>
      <span class="feature-icon tone-teal" aria-hidden="true"><Icon name="clipboard" size={19} /></span>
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
    position: relative;
    display: flex;
    flex-direction: column;
    gap: 24px;
    width: 100%;
    max-width: 700px;
    margin: 0 auto;
    padding: 40px 32px;
    box-sizing: border-box;
  }

  .onboarding::before {
    content: '';
    position: absolute;
    top: -120px;
    left: -60px;
    width: 520px;
    height: 360px;
    background: radial-gradient(
      closest-side,
      color-mix(in srgb, var(--accent) 22%, transparent),
      transparent
    );
    opacity: 0.55;
    pointer-events: none;
  }

  .hero {
    position: relative;
    display: flex;
    align-items: center;
    gap: 18px;
    animation: rise-in 0.32s cubic-bezier(0.16, 1, 0.3, 1) both;
  }

  .hero-mark {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex: none;
    width: 58px;
    height: 58px;
    border-radius: 18px;
    color: var(--accent);
    background: linear-gradient(
      145deg,
      color-mix(in srgb, var(--accent) 22%, transparent),
      color-mix(in srgb, var(--accent) 6%, transparent)
    );
    box-shadow:
      inset 0 0 0 1px color-mix(in srgb, var(--accent) 24%, transparent),
      0 14px 32px -14px var(--accent-glow);
  }

  .hero-text {
    min-width: 0;
  }

  h1 {
    margin: 0;
    font-size: 30px;
    font-weight: 660;
    line-height: 1.18;
    letter-spacing: -0.03em;
  }

  .hero p {
    margin: 6px 0 0;
    font-size: 13.5px;
    line-height: 1.5;
    color: var(--fg-muted);
  }

  .cards {
    position: relative;
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 12px;
  }

  .feature {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 18px 18px 16px;
    border: 1px solid var(--line-soft);
    border-radius: 16px;
    background: var(--bg-card);
    box-shadow:
      var(--card-shadow),
      inset 0 1px 0 var(--card-highlight);
    animation: rise-in 0.34s cubic-bezier(0.16, 1, 0.3, 1) both;
    animation-delay: calc(80ms + var(--i, 0) * 50ms);
    transition:
      border-color 0.16s ease,
      transform 0.16s cubic-bezier(0.22, 1, 0.36, 1);
  }

  .feature:hover {
    border-color: color-mix(in srgb, var(--accent) 26%, var(--line-soft));
    transform: translateY(-2px);
  }

  .feature-icon {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 36px;
    height: 36px;
    margin-bottom: 6px;
    border-radius: 11px;
    background: color-mix(in srgb, var(--tone, var(--accent)) 16%, transparent);
    color: color-mix(in srgb, var(--tone, var(--accent)) 62%, var(--fg));
    box-shadow:
      inset 0 0 0 1px color-mix(in srgb, var(--tone, var(--accent)) 24%, transparent),
      inset 0 1px 0 color-mix(in srgb, var(--fg) 14%, transparent);
  }

  .tone-blue {
    --tone: #5b8cff;
  }

  .tone-amber {
    --tone: #f59e0b;
  }

  .tone-teal {
    --tone: #2dd4bf;
  }

  .feature h3,
  .permission h3 {
    margin: 0;
    font-size: 14.5px;
    font-weight: 600;
    letter-spacing: -0.01em;
  }

  .feature p,
  .permission p {
    margin: 0;
    font-size: 12.5px;
    line-height: 1.6;
    color: var(--fg-muted);
  }

  .permission {
    position: relative;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    padding: 16px 18px;
    border: 1px solid var(--line-soft);
    border-radius: 16px;
    background: var(--bg-card);
    box-shadow:
      var(--card-shadow),
      inset 0 1px 0 var(--card-highlight);
    animation: rise-in 0.34s cubic-bezier(0.16, 1, 0.3, 1) both;
    animation-delay: 240ms;
  }

  .perm-text {
    display: flex;
    flex-direction: column;
    gap: 5px;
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
    position: relative;
    display: flex;
    justify-content: flex-end;
    animation: rise-in 0.34s cubic-bezier(0.16, 1, 0.3, 1) both;
    animation-delay: 300ms;
  }

  .error {
    font-size: 12px;
    color: var(--accent-danger);
  }

  @keyframes rise-in {
    from {
      opacity: 0;
      transform: translateY(10px);
    }
    to {
      opacity: 1;
      transform: none;
    }
  }

  @media (max-width: 640px) {
    .cards {
      grid-template-columns: 1fr;
    }
  }
</style>
