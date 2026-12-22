<script lang="ts">
  import { onMount } from 'svelte';
  import Modal from './Modal.svelte';
  import { t } from '../../i18n/index.svelte.js';

  let {
    title,
    message,
    confirmLabel,
    cancelLabel = t('common.cancel'),
    danger = false,
    confirmDisabled = false,
    onconfirm,
    oncancel,
  }: {
    title: string;
    message: string;
    confirmLabel: string;
    cancelLabel?: string;
    danger?: boolean;
    confirmDisabled?: boolean;
    onconfirm: () => void;
    oncancel: () => void;
  } = $props();

  let cancelEl = $state<HTMLButtonElement | null>(null);

  onMount(() => {
    cancelEl?.focus();
  });

  function handleKeydown(event: KeyboardEvent) {
    if (event.isComposing) return;
    if (event.key === 'Escape') {
      event.preventDefault();
      oncancel();
    } else if (event.key === 'Enter') {
      event.preventDefault();
      if (!confirmDisabled) onconfirm();
    }
  }
</script>

<svelte:window onkeydown={handleKeydown} />

<Modal {title} onclose={oncancel} width="400px">
  <p class="message">{message}</p>
  {#snippet footer()}
    <button bind:this={cancelEl} type="button" class="btn" onclick={oncancel}>
      {cancelLabel}
    </button>
    <button
      type="button"
      class={['btn', danger ? 'danger' : 'primary']}
      onclick={onconfirm}
      disabled={confirmDisabled}
    >
      {confirmLabel}
    </button>
  {/snippet}
</Modal>

<style>
  .message {
    margin: 0;
    font-size: 13px;
    line-height: 1.6;
    color: var(--fg-muted);
  }

  .btn {
    height: 34px;
    padding: 0 14px;
    border: 1px solid var(--field-border);
    border-radius: 9px;
    background: var(--bg-card);
    color: var(--fg);
    font: inherit;
    font-size: 12.5px;
    font-weight: 500;
    cursor: default;
    transition: background 0.12s ease, border-color 0.12s ease;
  }

  .btn:hover:not(:disabled) {
    background: var(--hover-bg);
    border-color: var(--kbd-border);
  }

  .btn:disabled {
    opacity: 0.5;
  }

  .btn.primary {
    border-color: transparent;
    background: var(--accent);
    color: var(--accent-text);
    font-weight: 600;
    box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.18), 0 1px 2px rgba(0, 0, 0, 0.08);
  }

  .btn.primary:hover:not(:disabled) {
    background: var(--accent);
    filter: brightness(1.05);
  }

  .btn.danger {
    color: var(--accent-danger);
  }

  .btn.danger:hover:not(:disabled) {
    background: rgba(217, 48, 37, 0.08);
    border-color: rgba(217, 48, 37, 0.3);
  }
</style>
