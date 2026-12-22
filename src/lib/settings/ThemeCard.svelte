<script lang="ts">
  import type { ThemeDefinition } from '../bindings';

  let {
    theme,
    selected,
    disabled = false,
    onselect,
  }: {
    theme: ThemeDefinition;
    selected: boolean;
    disabled?: boolean;
    onselect: () => void;
  } = $props();

  function previewOuter(theme: ThemeDefinition) {
    return `background:${theme.base === 'dark' ? '#1c1c21' : '#f4f4f6'};`;
  }

  function previewInner(theme: ThemeDefinition) {
    return `background:${theme.tokens.bgTint};color:${theme.tokens.fg};border-color:${theme.tokens.border};`;
  }
</script>

<button
  type="button"
  class={['theme-card', selected && 'selected']}
  onclick={onselect}
  {disabled}
  aria-pressed={selected}
>
  <span class="theme-preview" style={previewOuter(theme)}>
    <span class="theme-preview-inner" style={previewInner(theme)}>
      <span class="preview-line" style="background:currentColor"></span>
      <span class="preview-line short" style={`background:${theme.tokens.fgMuted}`}></span>
      <span class="preview-dot" style={`background:${theme.tokens.accent}`}></span>
    </span>
  </span>
  <span class="theme-name">{theme.name}</span>
</button>

<style>
  .theme-card {
    display: flex;
    flex-direction: column;
    gap: 7px;
    padding: 7px;
    border: 1px solid var(--line-soft);
    border-radius: 11px;
    background: var(--bg-card);
    color: var(--fg);
    font: inherit;
    font-size: 11px;
    cursor: pointer;
    text-align: left;
    transition: border-color 0.12s ease, box-shadow 0.12s ease;
  }

  .theme-card:hover:not(:disabled) {
    border-color: var(--kbd-border);
  }

  .theme-card:disabled {
    opacity: 0.55;
  }

  .theme-card.selected {
    border-color: var(--accent);
    box-shadow: 0 0 0 2px var(--accent-ring);
  }

  .theme-preview {
    display: block;
    width: 108px;
    height: 58px;
    border-radius: 8px;
    overflow: hidden;
  }

  .theme-preview-inner {
    display: flex;
    flex-direction: column;
    gap: 4px;
    width: 100%;
    height: 100%;
    padding: 8px;
    border: 1px solid;
    border-radius: 8px;
    box-sizing: border-box;
  }

  .preview-line {
    display: block;
    height: 4px;
    width: 70%;
    border-radius: 2px;
    opacity: 0.92;
  }

  .preview-line.short {
    width: 46%;
    opacity: 0.75;
  }

  .preview-dot {
    display: block;
    width: 10px;
    height: 10px;
    border-radius: 50%;
    margin-top: 2px;
  }

  .theme-name {
    padding: 0 2px 2px;
    font-size: 12px;
    font-weight: 500;
  }
</style>
