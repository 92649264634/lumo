<script lang="ts">
  import { onMount } from 'svelte';

  let {
    value = $bindable(''),
    id,
    type = 'text',
    placeholder = '',
    disabled = false,
    invalid = false,
    multiline = false,
    rows = 3,
    spellcheck = false,
    ariaDescribedby,
    ariaLabel,
    oninput,
    onkeydown,
    onready,
  }: {
    value?: string;
    id?: string;
    type?: string;
    placeholder?: string;
    disabled?: boolean;
    invalid?: boolean;
    multiline?: boolean;
    rows?: number;
    spellcheck?: boolean;
    ariaDescribedby?: string;
    ariaLabel?: string;
    oninput?: (event: Event) => void;
    onkeydown?: (event: KeyboardEvent) => void;
    onready?: (el: HTMLInputElement | HTMLTextAreaElement) => void;
  } = $props();

  let el = $state<HTMLInputElement | HTMLTextAreaElement | null>(null);

  onMount(() => {
    if (el) onready?.(el);
  });

  function handleInput(event: Event) {
    value = (event.currentTarget as HTMLInputElement | HTMLTextAreaElement).value;
    oninput?.(event);
  }
</script>

{#if multiline}
  <textarea
    bind:this={el}
    {id}
    class={['control', 'multiline', invalid && 'invalid']}
    value={value}
    {placeholder}
    {rows}
    {disabled}
    {spellcheck}
    aria-label={ariaLabel}
    aria-describedby={ariaDescribedby}
    aria-invalid={invalid || undefined}
    oninput={handleInput}
    {onkeydown}
  ></textarea>
{:else}
  <input
    bind:this={el}
    {id}
    {type}
    class={['control', invalid && 'invalid']}
    value={value}
    {placeholder}
    {disabled}
    {spellcheck}
    autocomplete="off"
    aria-label={ariaLabel}
    aria-describedby={ariaDescribedby}
    aria-invalid={invalid || undefined}
    oninput={handleInput}
    {onkeydown}
  />
{/if}

<style>
  .control {
    width: 100%;
    border: 1px solid var(--field-border);
    border-radius: 10px;
    background: var(--field-bg);
    color: var(--fg);
    font: inherit;
    font-weight: 400;
    font-size: 13px;
    outline: none;
    transition:
      border-color 0.14s ease,
      box-shadow 0.14s ease;
  }

  input.control {
    height: 38px;
    padding: 0 12px;
  }

  textarea.control {
    min-height: 88px;
    padding: 10px 12px;
    font-family: var(--font-mono);
    font-size: 12px;
    line-height: 1.55;
    resize: vertical;
  }

  .control::placeholder {
    color: var(--fg-subtle);
  }

  .control:hover:not(:focus):not(:disabled) {
    border-color: var(--kbd-border);
  }

  .control:focus {
    outline: none;
    border-color: var(--accent);
    box-shadow: 0 0 0 3px var(--accent-ring);
  }

  .control:disabled {
    opacity: 0.55;
  }

  .control.invalid {
    border-color: var(--accent-danger);
  }

  .control.invalid:focus {
    border-color: var(--accent-danger);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--accent-danger) 22%, transparent);
  }
</style>
