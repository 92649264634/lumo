<script lang="ts">
  import Icon from './Icon.svelte';
  import { t } from '../i18n/index.svelte.js';

  let {
    value = $bindable(''),
    ref = $bindable<HTMLInputElement | null>(null),
    placeholder = '',
    oninput,
  }: {
    value?: string;
    ref?: HTMLInputElement | null;
    placeholder?: string;
    oninput?: () => void;
  } = $props();
</script>

<header class="search">
  <span class="search-icon" aria-hidden="true"><Icon name="search" size={16} /></span>
  <input
    bind:this={ref}
    class="search-input"
    type="text"
    {placeholder}
    bind:value
    {oninput}
    spellcheck="false"
    autocomplete="off"
    autocapitalize="off"
  />
  {#if value}
    <button
      type="button"
      class="search-clear"
      aria-label={t('common.clear')}
      onclick={() => {
        value = '';
        oninput?.();
        ref?.focus();
      }}
    >
      ×
    </button>
  {/if}
</header>

<style>
  .search {
    display: flex;
    align-items: center;
    gap: 8px;
    flex: none;
    height: 48px;
    padding: 0 12px 0 14px;
    border-bottom: 1px solid var(--separator);
  }

  .search-icon {
    display: flex;
    flex: none;
    color: var(--fg-subtle);
  }

  .search-clear {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex: none;
    width: 22px;
    height: 22px;
    padding: 0;
    border: none;
    border-radius: 50%;
    background: var(--chip-bg);
    color: var(--fg-muted);
    font: inherit;
    font-size: 14px;
    line-height: 1;
    cursor: pointer;
  }

  .search-clear:hover {
    background: var(--hover-bg);
    color: var(--fg);
  }

  .search-input {
    flex: 1;
    min-width: 0;
    width: 100%;
    border: none;
    outline: none;
    background: transparent;
    color: var(--fg);
    font: inherit;
    font-size: 15px;
    line-height: 20px;
    caret-color: var(--accent);
  }

  .search-input::placeholder {
    color: var(--fg-subtle);
  }
</style>
