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
    return `background:${theme.base === 'dark' ? '#0f1117' : '#f1f3f7'};`;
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
      <span class="preview-search">
        <span class="preview-dot" style={`background:${theme.tokens.accent}`}></span>
        <span class="preview-line" style="background:currentColor"></span>
      </span>
      <span class="preview-row selected" style={`background:${theme.tokens.selBg}`}>
        <span class="preview-beam" style={`background:${theme.tokens.accent}`}></span>
        <span class="preview-line short" style={`background:${theme.tokens.fgMuted}`}></span>
      </span>
      <span class="preview-row">
        <span class="preview-line short" style={`background:${theme.tokens.fgSubtle}`}></span>
      </span>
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
    border-radius: 13px;
    background: var(--bg-card);
    color: var(--fg);
    font: inherit;
    font-size: 11px;
    cursor: pointer;
    text-align: left;
    box-shadow: inset 0 1px 0 var(--card-highlight);
    transition:
      border-color 0.14s ease,
      box-shadow 0.14s ease,
      transform 0.16s cubic-bezier(0.22, 1, 0.36, 1);
  }

  .theme-card:hover:not(:disabled) {
    border-color: var(--kbd-border);
    transform: translateY(-1px);
  }

  .theme-card:disabled {
    opacity: 0.55;
  }

  .theme-card.selected {
    border-color: var(--accent);
    box-shadow:
      0 0 0 2px var(--accent-ring),
      0 8px 20px -12px var(--accent-glow);
  }

  .theme-preview {
    display: block;
    width: 116px;
    height: 62px;
    border-radius: 9px;
    overflow: hidden;
  }

  .theme-preview-inner {
    display: flex;
    flex-direction: column;
    gap: 5px;
    width: 100%;
    height: 100%;
    padding: 8px;
    border: 1px solid;
    border-radius: 9px;
    box-sizing: border-box;
  }

  .preview-search {
    display: flex;
    align-items: center;
    gap: 5px;
    padding-bottom: 4px;
    border-bottom: 1px solid color-mix(in srgb, currentColor 12%, transparent);
  }

  .preview-row {
    position: relative;
    display: flex;
    align-items: center;
    gap: 5px;
    height: 12px;
    padding: 0 5px;
    border-radius: 4px;
  }

  .preview-beam {
    flex: none;
    width: 2px;
    height: 7px;
    border-radius: 2px;
  }

  .preview-dot {
    display: block;
    width: 6px;
    height: 6px;
    border-radius: 50%;
    flex: none;
  }

  .preview-line {
    display: block;
    height: 3px;
    width: 46%;
    border-radius: 2px;
    opacity: 0.85;
  }

  .preview-line.short {
    width: 54%;
    opacity: 0.7;
  }

  .theme-name {
    padding: 0 3px 3px;
    font-size: 12px;
    font-weight: 550;
  }
</style>
