<script lang="ts">
  import BrandMark from './BrandMark.svelte';
  import Icon from './Icon.svelte';
  import { t } from '../i18n/index.svelte.js';

  let {
    value = $bindable(''),
    ref = $bindable<HTMLInputElement | null>(null),
    placeholder = '',
    oninput,
    onsettings,
    settingsTitle = '',
  }: {
    value?: string;
    ref?: HTMLInputElement | null;
    placeholder?: string;
    oninput?: () => void;
    onsettings?: () => void;
    settingsTitle?: string;
  } = $props();
</script>

<header class="search">
  <span class="search-mark" aria-hidden="true"><BrandMark size={19} /></span>
  <span class="search-glyph" aria-hidden="true"><Icon name="search" size={20} /></span>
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
  {#if onsettings}
    <button
      type="button"
      class="search-settings"
      aria-label={settingsTitle}
      title={settingsTitle}
      onclick={() => onsettings?.()}
    >
      <Icon name="sliders" size={17} />
    </button>
  {/if}
</header>

<style>
  .search {
    position: relative;
    display: flex;
    align-items: center;
    gap: 11px;
    flex: none;
    height: 56px;
    padding: 0 14px 0 18px;
    border-bottom: 1px solid var(--separator);
    background: linear-gradient(180deg, color-mix(in srgb, var(--fg) 4%, transparent), transparent);
  }

  .search::after {
    content: '';
    position: absolute;
    left: 18px;
    bottom: -1px;
    width: 96px;
    height: 1px;
    background: linear-gradient(90deg, var(--accent), transparent);
    opacity: 0.7;
    pointer-events: none;
  }

  .search-mark {
    display: flex;
    flex: none;
    color: var(--accent);
    opacity: 0.92;
    filter: drop-shadow(0 0 8px var(--accent-ring));
  }

  .search-glyph {
    display: none;
    flex: none;
  }

  .search-clear {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex: none;
    width: 24px;
    height: 24px;
    padding: 0;
    border: none;
    border-radius: 50%;
    background: var(--chip-bg);
    color: var(--fg-muted);
    font: inherit;
    font-size: 15px;
    line-height: 1;
    cursor: pointer;
    transition:
      background 0.12s ease,
      color 0.12s ease;
  }

  .search-clear:hover {
    background: color-mix(in srgb, var(--accent) 18%, transparent);
    color: var(--fg);
  }

  .search-settings {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex: none;
    width: 28px;
    height: 28px;
    padding: 0;
    border: none;
    border-radius: 8px;
    background: transparent;
    color: var(--fg-subtle);
    cursor: pointer;
    opacity: 0.55;
    transition:
      opacity 0.12s ease,
      background 0.12s ease,
      color 0.12s ease;
  }

  .search-settings:hover,
  .search-settings:focus-visible {
    opacity: 1;
    background: var(--chip-bg);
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
    font-size: 16.5px;
    font-weight: 450;
    line-height: 22px;
    letter-spacing: -0.015em;
    caret-color: var(--accent);
  }

  .search-input::placeholder {
    color: var(--fg-subtle);
  }

  .search-input:focus-visible {
    outline: none;
  }
</style>
