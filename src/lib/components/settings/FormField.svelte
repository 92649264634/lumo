<script lang="ts">
  import type { Snippet } from 'svelte';

  let {
    id,
    label,
    aside,
    hint,
    error,
    children,
  }: {
    id?: string;
    label?: string;
    aside?: string;
    hint?: string | null;
    error?: string | null;
    children?: Snippet;
  } = $props();

  const hintId = $derived(id ? `${id}-hint` : undefined);
  const errorId = $derived(id ? `${id}-error` : undefined);
</script>

<div class="form-field">
  {#if label || aside}
    <div class="field-label-row">
      {#if label}
        {#if id}
          <label class="field-label" for={id}>{label}</label>
        {:else}
          <span class="field-label">{label}</span>
        {/if}
      {/if}
      {#if aside}
        <span class="field-aside">{aside}</span>
      {/if}
    </div>
  {/if}
  {@render children?.()}
  {#if hint}
    <p class="hint" id={hintId}>{hint}</p>
  {/if}
  {#if error}
    <p class="field-error" id={errorId} role="alert">{error}</p>
  {/if}
</div>

<style>
  .form-field {
    display: flex;
    flex-direction: column;
    gap: 7px;
    min-width: 0;
  }

  .field-label-row {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 8px;
  }

  .field-label {
    font-size: 12px;
    font-weight: 500;
    color: var(--fg-muted);
  }

  .field-aside {
    font-size: 11.5px;
    font-weight: 400;
    color: var(--fg-subtle);
  }

  .hint {
    margin: 0;
    font-size: 11.5px;
    line-height: 1.5;
    color: var(--fg-subtle);
  }

  .field-error {
    margin: 0;
    font-size: 11.5px;
    line-height: 1.5;
    color: var(--accent-danger);
  }
</style>
