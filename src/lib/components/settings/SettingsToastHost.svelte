<script lang="ts">
  import { settingsToast } from '../../settings/toast.svelte.js';
</script>

{#if settingsToast.message}
  <div class={['settings-toast', settingsToast.kind]} role="status">{settingsToast.message}</div>
{/if}

<style>
  .settings-toast {
    position: fixed;
    right: 26px;
    bottom: 24px;
    z-index: var(--layer-toast, 100);
    display: inline-flex;
    align-items: center;
    gap: 8px;
    max-width: 60vw;
    padding: 10px 15px;
    border: 1px solid var(--line-soft);
    border-radius: 12px;
    background: var(--bg-card);
    color: var(--fg);
    font-size: 12.5px;
    font-weight: 500;
    box-shadow:
      0 14px 36px -10px var(--shadow-color),
      inset 0 1px 0 var(--card-highlight);
    overflow-wrap: anywhere;
    animation: toast-in 0.2s cubic-bezier(0.16, 1, 0.3, 1);
  }

  .settings-toast::before {
    content: '';
    flex: none;
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--accent);
    box-shadow: 0 0 8px var(--accent-glow);
  }

  .settings-toast.error {
    border-color: color-mix(in srgb, var(--accent-danger) 35%, transparent);
    color: var(--accent-danger);
  }

  .settings-toast.error::before {
    background: var(--accent-danger);
    box-shadow: none;
  }

  @keyframes toast-in {
    from {
      opacity: 0;
      transform: translateY(8px) scale(0.97);
    }
    to {
      opacity: 1;
      transform: none;
    }
  }
</style>
