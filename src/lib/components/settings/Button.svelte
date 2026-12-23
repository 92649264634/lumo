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
    height: 34px;
    padding: 0 14px;
    border: 1px solid var(--field-border);
    border-radius: 10px;
    background: var(--bg-card);
    color: var(--fg);
    font: inherit;
    font-size: 12.5px;
    font-weight: 500;
    letter-spacing: -0.005em;
    white-space: nowrap;
    cursor: pointer;
    box-shadow: inset 0 1px 0 var(--card-highlight);
    transition:
      background 0.14s ease,
      border-color 0.14s ease,
      box-shadow 0.14s ease,
      filter 0.14s ease;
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
      inset 0 1px 0 rgba(255, 255, 255, 0.22),
      0 6px 16px -8px var(--accent-glow);
  }

  .btn-primary:hover:not(:disabled) {
    background: var(--accent);
    border-color: transparent;
    filter: brightness(1.06);
  }

  .btn-danger {
    color: var(--accent-danger);
  }

  .btn-danger:hover:not(:disabled) {
    border-color: color-mix(in srgb, var(--accent-danger) 32%, transparent);
    background: color-mix(in srgb, var(--accent-danger) 9%, transparent);
  }

  .btn-warn {
    border-color: color-mix(in srgb, var(--warning-fg) 30%, transparent);
    background: var(--warning-bg);
    color: var(--warning-fg);
  }

  .btn-warn:hover:not(:disabled) {
    border-color: color-mix(in srgb, var(--warning-fg) 46%, transparent);
    background: var(--warning-bg);
  }

  .btn-sm {
    height: 30px;
    padding: 0 11px;
    border-radius: 9px;
    font-size: 12px;
    box-shadow: none;
  }

  .btn-lg {
    height: 38px;
    padding: 0 24px;
    border-radius: 11px;
    font-size: 13.5px;
    font-weight: 600;
  }
</style>
