<script lang="ts">
  import Modal from './Modal.svelte';
  import Button from './Button.svelte';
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

  function handleKeydown(event: KeyboardEvent) {
    if (event.isComposing || event.key !== 'Enter') return;
    const target = event.target as HTMLElement | null;
    if (target?.closest('button, a, input, textarea, select')) return;
    event.preventDefault();
    if (!confirmDisabled) onconfirm();
  }
</script>

<svelte:window onkeydown={handleKeydown} />

<Modal {title} onclose={oncancel} width="400px">
  <p class="message">{message}</p>
  {#snippet footer()}
    <Button onclick={oncancel}>{cancelLabel}</Button>
    <Button variant={danger ? 'danger' : 'primary'} onclick={onconfirm} disabled={confirmDisabled}>
      {confirmLabel}
    </Button>
  {/snippet}
</Modal>

<style>
  .message {
    margin: 0;
    font-size: 13px;
    line-height: 1.6;
    color: var(--fg-muted);
  }
</style>
