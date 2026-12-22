<script lang="ts">
  import { t } from '../i18n/index.svelte.js';
  import type { ThemeBase, ThemeTokens } from '../bindings';

  let {
    base,
    tokens,
  }: {
    base: ThemeBase;
    tokens: ThemeTokens;
  } = $props();
</script>

<div class="token-preview">
  <div class="launcher-live" style={base === 'dark' ? 'background:#1c1c21' : 'background:#f4f4f6'}>
    <div
      class="live-shell"
      style={`background:${tokens.bgTint};color:${tokens.fg};border-color:${tokens.border};`}
    >
      <div class="live-search" style={`color:${tokens.fgSubtle};border-color:${tokens.border};`}>
        {t('appearance.livePreview')}
      </div>
      <div class="live-row">
        <span class="live-icon" style={`background:${tokens.accent};`}></span>
        <span class="live-title" style={`color:${tokens.fg};`}>GitHub</span>
        <span class="live-chip" style={`color:${tokens.fgSubtle};`}>gh</span>
      </div>
      <div class="live-row" style={`background:${tokens.selBg};`}>
        <span class="live-icon" style={`background:${tokens.accent};`}></span>
        <span class="live-title" style={`color:${tokens.fg};`}>Google</span>
        <span class="live-chip" style={`color:${tokens.fgMuted};`}>g</span>
      </div>
      <div class="live-row">
        <span class="live-icon" style={`background:${tokens.fgMuted};`}></span>
        <span class="live-title" style={`color:${tokens.fgMuted};`}>Bing</span>
      </div>
      <div class="live-footer" style={`color:${tokens.fgSubtle};`}>↵ · Tab</div>
    </div>
  </div>
</div>

<style>
  .token-preview {
    display: flex;
    justify-content: center;
  }

  .launcher-live {
    padding: 12px;
    border-radius: 10px;
  }

  .live-shell {
    display: flex;
    flex-direction: column;
    width: 320px;
    max-width: 100%;
    border: 1px solid;
    border-radius: 10px;
    overflow: hidden;
    box-shadow: 0 8px 24px -8px rgba(0, 0, 0, 0.45);
  }

  .live-search {
    padding: 10px 12px;
    border-bottom: 1px solid;
    font-size: 12px;
  }

  .live-row {
    display: flex;
    align-items: center;
    gap: 8px;
    margin: 3px 5px;
    padding: 6px 8px;
    border-radius: 6px;
  }

  .live-icon {
    width: 12px;
    height: 12px;
    border-radius: 3px;
    flex: none;
  }

  .live-title {
    font-size: 12px;
    flex: 1;
  }

  .live-chip {
    font-size: 10px;
    font-family: var(--font-mono);
  }

  .live-footer {
    padding: 5px 12px 7px;
    font-size: 10px;
  }
</style>
