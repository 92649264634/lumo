<script lang="ts">
  import { t } from '../../i18n/index.svelte.js';

  let {
    value,
    placeholder = '',
    onchange,
    disabled = false,
  }: {
    value: string[];
    placeholder?: string;
    onchange: (next: string[]) => void;
    disabled?: boolean;
  } = $props();

  let draft = $state('');

  function add() {
    const next = draft.trim();
    if (!next) return;
    if (!value.some((item) => item.toLowerCase() === next.toLowerCase())) {
      onchange([...value, next]);
    }
    draft = '';
  }

  function remove(item: string) {
    onchange(value.filter((entry) => entry !== item));
  }
</script>

<div class="editor">
  {#if value.length > 0}
    <div class="items">
      {#each value as item (item)}
        <span class="item">
          <span class="item-text">{item}</span>
          <button
            type="button"
            class="item-remove"
            onclick={() => remove(item)}
            disabled={disabled}
            aria-label="remove"
          >
            ×
          </button>
        </span>
      {/each}
    </div>
  {/if}
  <div class="add-row">
    <input
      class="add-input"
      value={draft}
      oninput={(event) => (draft = event.currentTarget.value)}
      onkeydown={(event) => {
        if (event.key === 'Enter') {
          event.preventDefault();
          add();
        }
      }}
      {placeholder}
      {disabled}
      spellcheck="false"
      autocomplete="off"
    />
    <button type="button" class="add-btn" onclick={add} disabled={disabled || !draft.trim()}>
      {t('clipboardPage.add')}
    </button>
  </div>
</div>

<style>
  .editor {
    display: flex;
    flex-direction: column;
    gap: 6px;
    width: 100%;
  }

  .items {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .item {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    height: 26px;
    padding: 0 5px 0 9px;
    border: 1px solid transparent;
    border-radius: 999px;
    background: var(--chip-bg);
    font-size: 11.5px;
    color: var(--fg);
  }

  .item-text {
    max-width: 220px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-family: var(--font-mono);
  }

  .item-remove {
    border: none;
    background: transparent;
    color: var(--fg-muted);
    font-size: 13px;
    line-height: 1;
    cursor: default;
    padding: 0 3px;
  }

  .item-remove:hover {
    color: var(--accent-danger);
  }

  .add-row {
    display: flex;
    gap: 8px;
  }

  .add-input {
    flex: 1;
    min-width: 0;
    height: 32px;
    padding: 0 10px;
    border: 1px solid var(--field-border);
    border-radius: 9px;
    background: var(--field-bg);
    color: var(--fg);
    font: inherit;
    font-size: 12.5px;
    outline: none;
    transition: border-color 0.12s ease, box-shadow 0.12s ease;
  }

  .add-input:focus {
    outline: none;
    border-color: var(--accent);
    box-shadow: 0 0 0 3px var(--accent-ring);
  }

  .add-btn {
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
    cursor: default;
    transition: background 0.12s ease, border-color 0.12s ease;
  }

  .add-btn:hover:not(:disabled) {
    background: var(--hover-bg);
    border-color: var(--kbd-border);
  }

  .add-btn:disabled {
    opacity: 0.45;
  }
</style>
