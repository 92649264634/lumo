<script lang="ts">
  import type { Snippet } from 'svelte';

  let {
    title,
    onclose,
    children,
    footer,
    width = '460px',
  }: {
    title: string;
    onclose: () => void;
    children?: Snippet;
    footer?: Snippet;
    width?: string;
  } = $props();
</script>

<svelte:window
  onkeydown={(event) => {
    if (event.key === 'Escape' && !event.isComposing) {
      event.preventDefault();
      onclose();
    }
  }}
/>

<div
  class="overlay"
  role="presentation"
  onclick={(e) => {
    if (e.target === e.currentTarget) onclose();
  }}
>
  <div
    class="modal"
    role="dialog"
    aria-modal="true"
    aria-label={title}
    style={`width:${width}`}
  >
    <h2>{title}</h2>
    {@render children?.()}
    {#if footer}
      <div class="modal-actions">{@render footer()}</div>
    {/if}
  </div>
</div>

<style>
  .overlay {
    position: fixed;
    inset: 0;
    z-index: 50;
    display: flex;
    align-items: center;
    justify-content: center;
    background: rgba(0, 0, 0, 0.5);
  }

  .modal {
    display: flex;
    flex-direction: column;
    gap: 12px;
    max-width: calc(100vw - 48px);
    max-height: calc(100vh - 48px);
    overflow-y: auto;
    padding: 20px;
    border: 1px solid var(--line-soft);
    border-radius: 10px;
    background: var(--bg-card);
    box-shadow: 0 24px 56px -12px var(--shadow-color);
  }

  .modal h2 {
    margin: 0 0 4px;
    font-size: 15px;
  }

  .modal-actions {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    margin-top: 4px;
  }
</style>
