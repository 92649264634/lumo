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
    padding: 24px;
    background: rgba(16, 16, 20, 0.42);
    backdrop-filter: blur(3px);
  }

  .modal {
    display: flex;
    flex-direction: column;
    gap: 14px;
    max-width: calc(100vw - 48px);
    max-height: calc(100vh - 48px);
    overflow-y: auto;
    padding: 24px;
    border: 1px solid var(--line-soft);
    border-radius: 16px;
    background: var(--bg-card);
    box-shadow: 0 24px 64px -16px var(--shadow-color), 0 2px 6px rgba(0, 0, 0, 0.06);
  }

  .modal h2 {
    margin: 0 0 2px;
    font-size: 16px;
    font-weight: 600;
    letter-spacing: -0.01em;
    color: var(--fg);
  }

  .modal-actions {
    display: flex;
    justify-content: flex-end;
    gap: 10px;
    margin-top: 6px;
  }
</style>
