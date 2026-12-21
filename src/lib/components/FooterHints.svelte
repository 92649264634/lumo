<script lang="ts">
  let {
    hints,
    toast = null,
    showHints = true,
  }: {
    hints: { key?: string; label: string }[];
    toast?: string | null;
    showHints?: boolean;
  } = $props();
</script>

<footer class="footer">
  <div class="hints">
    {#if showHints}
      {#each hints as hint, i (hint.label)}
        {#if i > 0}<span class="dot">·</span>{/if}
        <span class="hint">
          {#if hint.key}<kbd>{hint.key}</kbd>{/if}
          <span>{hint.label}</span>
        </span>
      {/each}
    {/if}
  </div>
  {#if toast}
    <span class="toast">{toast}</span>
  {/if}
</footer>

<style>
  .footer {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    flex: none;
    height: 28px;
    padding: 0 14px;
    color: var(--fg-subtle);
    font-size: 11px;
    user-select: none;
  }

  .hints {
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
    overflow: hidden;
    white-space: nowrap;
  }

  .hint {
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }

  kbd {
    padding: 0 4px;
    border: 1px solid var(--kbd-border);
    border-radius: 4px;
    background: var(--kbd-bg);
    font-family: inherit;
    font-size: 10px;
    line-height: 15px;
    color: var(--fg-muted);
  }

  .dot {
    opacity: 0.5;
  }

  .toast {
    flex: none;
    max-width: 55%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--accent);
  }
</style>
