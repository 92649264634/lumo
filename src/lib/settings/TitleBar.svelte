<script lang="ts">
  import { onMount } from 'svelte';
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import { t } from '../i18n/index.svelte.js';
  import BrandMark from '../components/BrandMark.svelte';

  function hasTauriWindow(): boolean {
    const internals = (
      window as unknown as {
        __TAURI_INTERNALS__?: { metadata?: { currentWindow?: { label?: string } } };
      }
    ).__TAURI_INTERNALS__;
    return Boolean(internals?.metadata?.currentWindow?.label);
  }

  const appWindow = hasTauriWindow() ? getCurrentWindow() : null;

  let maximized = $state(false);

  onMount(() => {
    const win = appWindow;
    if (!win) return;
    let active = true;
    let unlisten: (() => void) | undefined;
    const sync = () => {
      win
        .isMaximized()
        .then((value) => {
          if (active) maximized = value;
        })
        .catch(() => {});
    };
    sync();
    win
      .onResized(sync)
      .then((fn) => {
        if (active) unlisten = fn;
        else fn();
      })
      .catch(() => {});
    return () => {
      active = false;
      unlisten?.();
    };
  });

  function minimize() {
    void appWindow?.minimize().catch(() => {});
  }

  function toggleMaximize() {
    void appWindow?.toggleMaximize().catch(() => {});
  }

  function close() {
    void appWindow?.close().catch(() => {});
  }
</script>

<header class="titlebar" data-tauri-drag-region="deep">
  <div class="brand">
    <span class="brand-mark" aria-hidden="true"><BrandMark size={22} /></span>
    <span class="brand-name">Lumo</span>
    <span class="brand-sub">{t('app.settingsSubtitle')}</span>
  </div>

  <div class="controls">
    <button
      type="button"
      class="ctrl"
      aria-label={t('window.minimize')}
      title={t('window.minimize')}
      onclick={minimize}
    >
      <svg viewBox="0 0 12 12" aria-hidden="true">
        <path d="M2.2 6h7.6" />
      </svg>
    </button>
    <button
      type="button"
      class="ctrl"
      aria-label={maximized ? t('window.restore') : t('window.maximize')}
      title={maximized ? t('window.restore') : t('window.maximize')}
      onclick={toggleMaximize}
    >
      {#if maximized}
        <svg viewBox="0 0 12 12" aria-hidden="true">
          <rect x="2.7" y="4.1" width="6.6" height="6.6" rx="1.3" />
          <path d="M5 4.1V3.3a1.2 1.2 0 0 1 1.2-1.2h3a1.2 1.2 0 0 1 1.2 1.2v3a1.2 1.2 0 0 1-1.2 1.2h-.8" />
        </svg>
      {:else}
        <svg viewBox="0 0 12 12" aria-hidden="true">
          <rect x="2.2" y="2.2" width="7.6" height="7.6" rx="1.3" />
        </svg>
      {/if}
    </button>
    <button
      type="button"
      class="ctrl close"
      aria-label={t('window.close')}
      title={t('window.close')}
      onclick={close}
    >
      <svg viewBox="0 0 12 12" aria-hidden="true">
        <path d="M2.6 2.6l6.8 6.8M9.4 2.6l-6.8 6.8" />
      </svg>
    </button>
  </div>
</header>

<style>
  .titlebar {
    position: relative;
    z-index: 2;
    display: flex;
    flex: none;
    align-items: center;
    justify-content: space-between;
    height: 40px;
    padding: 0 10px 0 22px;
    user-select: none;
  }

  .brand {
    display: flex;
    align-items: center;
    gap: 8px;
    color: var(--fg);
  }

  .brand-mark {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex: none;
    color: var(--accent);
    filter: drop-shadow(0 0 10px var(--accent-ring));
  }

  .brand-name {
    font-family: var(--font-display);
    font-style: italic;
    font-size: 21px;
    font-weight: 400;
    line-height: 1;
    letter-spacing: -0.01em;
    padding-bottom: 2px;
  }

  .brand-sub {
    margin-left: 2px;
    padding-left: 9px;
    border-left: 1px solid var(--line-soft);
    font-size: 11.5px;
    font-weight: 500;
    letter-spacing: 0.04em;
    color: var(--fg-subtle);
  }

  .controls {
    display: flex;
    align-items: center;
    gap: 2px;
  }

  .ctrl {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 36px;
    height: 28px;
    padding: 0;
    border: none;
    border-radius: 8px;
    background: transparent;
    color: var(--fg-muted);
    transition:
      background 0.12s ease,
      color 0.12s ease,
      transform 0.1s ease;
  }

  .ctrl:hover {
    background: var(--hover-bg);
    color: var(--fg);
  }

  .ctrl:active {
    transform: scale(0.94);
  }

  .ctrl.close:hover {
    background: #e5484d;
    color: #ffffff;
  }

  .ctrl svg {
    display: block;
    width: 12px;
    height: 12px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.35;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
</style>
