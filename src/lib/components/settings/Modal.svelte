<script module lang="ts">
  const modalStack: symbol[] = [];
  let modalSeq = 0;
</script>

<script lang="ts">
  import type { Snippet } from 'svelte';
  import { onMount, tick } from 'svelte';

  let {
    title,
    onclose,
    children,
    footer,
    width = '460px',
    closeOnOverlay = true,
  }: {
    title: string;
    onclose: () => void;
    children?: Snippet;
    footer?: Snippet;
    width?: string;
    closeOnOverlay?: boolean;
  } = $props();

  const titleId = `modal-title-${++modalSeq}`;
  const token = Symbol('modal');
  const FOCUSABLE =
    'a[href], button:not([disabled]), textarea:not([disabled]), input:not([disabled]), select:not([disabled]), [tabindex]:not([tabindex="-1"])';

  let dialogEl = $state<HTMLDivElement | null>(null);
  let previousFocus: HTMLElement | null = null;

  function focusableItems(): HTMLElement[] {
    if (!dialogEl) return [];
    return Array.from(dialogEl.querySelectorAll<HTMLElement>(FOCUSABLE)).filter(
      (el) => !el.hasAttribute('disabled') && el.getAttribute('aria-hidden') !== 'true',
    );
  }

  function focusInitial() {
    const items = focusableItems();
    const target =
      items.find((el) => el.hasAttribute('data-autofocus')) ??
      items.find((el) => el.matches('input:not([type="hidden"]), textarea, select')) ??
      items[0] ??
      dialogEl;
    target?.focus();
  }

  function trapFocus(event: KeyboardEvent) {
    const items = focusableItems();
    if (items.length === 0) {
      event.preventDefault();
      dialogEl?.focus();
      return;
    }
    const first = items[0];
    const last = items[items.length - 1];
    const active = document.activeElement;
    if (!dialogEl?.contains(active)) {
      event.preventDefault();
      (event.shiftKey ? last : first).focus();
      return;
    }
    if (event.shiftKey && active === first) {
      event.preventDefault();
      last.focus();
    } else if (!event.shiftKey && active === last) {
      event.preventDefault();
      first.focus();
    }
  }

  function handleKeydown(event: KeyboardEvent) {
    if (event.isComposing) return;
    if (modalStack[modalStack.length - 1] !== token) return;
    if (event.key === 'Escape') {
      event.preventDefault();
      onclose();
    } else if (event.key === 'Tab') {
      trapFocus(event);
    }
  }

  onMount(() => {
    modalStack.push(token);
    previousFocus = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    void tick().then(focusInitial);
    return () => {
      const index = modalStack.lastIndexOf(token);
      if (index !== -1) modalStack.splice(index, 1);
      if (previousFocus && document.contains(previousFocus)) {
        previousFocus.focus();
      }
    };
  });
</script>

<svelte:window onkeydown={handleKeydown} />

<div
  class="overlay"
  role="presentation"
  onclick={(e) => {
    if (closeOnOverlay && e.target === e.currentTarget) onclose();
  }}
>
  <div
    bind:this={dialogEl}
    class="modal"
    role="dialog"
    aria-modal="true"
    aria-labelledby={titleId}
    tabindex="-1"
    style={`width:${width}`}
  >
    <h2 id={titleId}>{title}</h2>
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
    z-index: var(--layer-modal, 80);
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 24px;
    background: rgba(16, 16, 20, 0.42);
    backdrop-filter: blur(3px);
    animation: overlay-in 0.14s ease;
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
    outline: none;
    animation: modal-in 0.16s ease;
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

  @keyframes overlay-in {
    from {
      opacity: 0;
    }
    to {
      opacity: 1;
    }
  }

  @keyframes modal-in {
    from {
      opacity: 0;
      transform: translateY(6px) scale(0.985);
    }
    to {
      opacity: 1;
      transform: translateY(0) scale(1);
    }
  }
</style>
