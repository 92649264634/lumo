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
  <div class="launcher-live" style={base === 'dark' ? 'background:#0f1117' : 'background:#f1f3f7'}>
    <div
      class="live-shell"
      style={`background:${tokens.bgTint};color:${tokens.fg};border-color:${tokens.border};`}
    >
      <div class="live-search" style={`color:${tokens.fgSubtle};border-color:${tokens.border};`}>
        <span class="live-spark" style={`background:${tokens.accent};box-shadow:0 0 8px ${tokens.accent}`}></span>
        {t('appearance.livePreview')}
      </div>
      <div class="live-row">
        <span class="live-icon" style={`background:color-mix(in srgb, ${tokens.accent} 18%, transparent);color:${tokens.accent};`}></span>
        <span class="live-title" style={`color:${tokens.fg};`}>GitHub</span>
        <span class="live-chip" style={`color:${tokens.accent};background:color-mix(in srgb, ${tokens.accent} 18%, transparent);`}>gh</span>
      </div>
      <div class="live-row selected" style={`background:${tokens.selBg};`}>
        <span class="live-beam" style={`background:${tokens.accent};box-shadow:0 0 8px ${tokens.accent}`}></span>
        <span class="live-icon" style={`background:color-mix(in srgb, ${tokens.accent} 18%, transparent);color:${tokens.accent};`}></span>
        <span class="live-title" style={`color:${tokens.fg};`}>Google</span>
        <span class="live-chip" style={`color:${tokens.fgMuted};`}>g</span>
      </div>
      <div class="live-row">
        <span class="live-icon" style={`background:color-mix(in srgb, ${tokens.fgMuted} 18%, transparent);color:${tokens.fgMuted};`}></span>
        <span class="live-title" style={`color:${tokens.fgMuted};`}>Bing</span>
      </div>
    </div>
  </div>
</div>

<style>
  .token-preview {
    display: flex;
    justify-content: center;
  }

  .launcher-live {
    padding: 14px;
    border-radius: 14px;
  }

  .live-shell {
    display: flex;
    flex-direction: column;
    width: 320px;
    max-width: 100%;
    padding: 0 0 7px;
    border: 1px solid;
    border-radius: 14px;
    overflow: hidden;
    box-shadow: 0 12px 30px -12px rgba(0, 0, 0, 0.5);
  }

  .live-search {
    display: flex;
    align-items: center;
    gap: 7px;
    margin-bottom: 4px;
    padding: 11px 12px;
    border-bottom: 1px solid;
    font-size: 12px;
  }

  .live-spark {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    flex: none;
  }

  .live-row {
    position: relative;
    display: flex;
    align-items: center;
    gap: 8px;
    margin: 2px 7px;
    padding: 6px 9px;
    border-radius: 8px;
  }

  .live-beam {
    position: absolute;
    left: 2px;
    top: 50%;
    width: 2px;
    height: 14px;
    border-radius: 2px;
    transform: translateY(-50%);
  }

  .live-icon {
    width: 16px;
    height: 16px;
    border-radius: 5px;
    flex: none;
  }

  .live-title {
    font-size: 12px;
    font-weight: 500;
    flex: 1;
  }

  .live-chip {
    padding: 0 4px;
    border-radius: 4px;
    font-size: 9px;
    font-family: var(--font-mono);
  }
</style>
