<script lang="ts">
  import { settingsToast } from '../../settings/toast.svelte.js';
</script>

{#if settingsToast.message}
  <div class={['settings-toast', settingsToast.kind]} role="status">{settingsToast.message}</div>
{/if}

<style>
  .settings-toast {
    position: fixed;
    right: 20px;
    bottom: 18px;
    z-index: 100;
    max-width: 60vw;
    padding: 8px 12px;
    border: 1px solid var(--kbd-border);
    border-radius: 8px;
    background: var(--bg-card);
    color: var(--fg);
    font-size: 12px;
    box-shadow: 0 12px 32px -8px var(--shadow-color);
    overflow-wrap: anywhere;
  }

  .settings-toast.error {
    border-color: var(--accent-danger);
    color: var(--accent-danger);
  }
</style>
