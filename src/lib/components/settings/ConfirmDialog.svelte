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
    font-size: 12px;
    line-height: 1.6;
    color: var(--fg-muted);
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
  }

  .btn:hover:not(:disabled) {
    background: var(--hover-bg);
  }

  .btn:disabled {
    opacity: 0.5;
  }

  .btn.primary {
    border-color: transparent;
    background: var(--accent);
    color: var(--accent-text);
    font-weight: 600;
  }

  .btn.danger {
    color: var(--accent-danger);
  }
</style>
