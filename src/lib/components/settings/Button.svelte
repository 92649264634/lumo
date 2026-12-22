<script lang="ts">
  import type { Snippet } from 'svelte';

  let {
    variant = 'default',
    size = 'md',
    type = 'button',
    disabled = false,
    title,
    ariaLabel,
    onclick,
    children,
  }: {
    variant?: 'default' | 'primary' | 'danger' | 'warn';
    size?: 'sm' | 'md' | 'lg';
    type?: 'button' | 'submit' | 'reset';
    disabled?: boolean;
    title?: string;
    ariaLabel?: string;
    onclick?: (event: MouseEvent) => void;
    children?: Snippet;
  } = $props();
</script>

<button
  {type}
  class={[
    'btn',
    variant !== 'default' && `btn-${variant}`,
    size !== 'md' && `btn-${size}`,
  ]}
  {disabled}
  {title}
  aria-label={ariaLabel}
  {onclick}
>
  {@render children?.()}
</button>

<style>
  .btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    flex: none;
    height: 32px;
    padding: 0 13px;
    border: 1px solid var(--field-border);
    border-radius: 9px;
    background: var(--bg-card);
    color: var(--fg);
    font: inherit;
    font-size: 12.5px;
    font-weight: 500;
    white-space: nowrap;
    cursor: pointer;
    transition:
      background 0.12s ease,
      border-color 0.12s ease,
      box-shadow 0.12s ease,
      filter 0.12s ease;
  }

  .btn:hover:not(:disabled) {
    background: var(--hover-bg);
    border-color: var(--kbd-border);
  }

  .btn:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .btn-primary {
    border-color: transparent;
    background: var(--accent);
    color: var(--accent-text);
    font-weight: 600;
    box-shadow:
      inset 0 1px 0 rgba(255, 255, 255, 0.18),
      0 1px 2px rgba(0, 0, 0, 0.08);
  }

  .btn-primary:hover:not(:disabled) {
    background: var(--accent);
    border-color: transparent;
    filter: brightness(1.05);
  }

  .btn-danger {
    color: var(--accent-danger);
  }

  .btn-danger:hover:not(:disabled) {
    border-color: rgba(217, 48, 37, 0.28);
    background: rgba(217, 48, 37, 0.08);
  }

  .btn-warn {
    border-color: rgba(255, 149, 0, 0.3);
    background: var(--warning-bg);
    color: var(--warning-fg);
  }

  .btn-warn:hover:not(:disabled) {
    border-color: rgba(255, 149, 0, 0.45);
    background: var(--warning-bg);
  }

  .btn-sm {
    height: 28px;
    padding: 0 10px;
    border-radius: 8px;
    font-size: 12px;
    box-shadow: none;
  }

  .btn-lg {
    height: 36px;
    padding: 0 22px;
    border-radius: 10px;
    font-size: 13px;
    font-weight: 600;
  }
</style>
