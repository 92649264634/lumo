<script lang="ts">
  import { settingsToast } from '../../settings/toast.svelte.js';
</script>

{#if settingsToast.message}
  <div class={['settings-toast', settingsToast.kind]} role="status">{settingsToast.message}</div>
{/if}

<style>
  .settings-toast {
    position: fixed;
    right: 24px;
    bottom: 22px;
    z-index: 100;
    max-width: 60vw;
    padding: 10px 14px;
    border: 1px solid var(--line-soft);
    border-radius: 10px;
    background: var(--bg-card);
    color: var(--fg);
    font-size: 12.5px;
    font-weight: 500;
    box-shadow: 0 12px 32px -8px var(--shadow-color), 0 2px 6px rgba(0, 0, 0, 0.05);
    overflow-wrap: anywhere;
  }

  .settings-toast.error {
    border-color: rgba(217, 48, 37, 0.35);
    color: var(--accent-danger);
  }
</style>
