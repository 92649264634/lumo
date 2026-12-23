<script lang="ts">
  import type { Snippet } from 'svelte';

  let {
    title,
    description,
    settingId,
    children,
  }: {
    title: string;
    description?: string;
    settingId?: string;
    children?: Snippet;
  } = $props();
</script>

<div class="setting-row" data-setting-id={settingId}>
  <div class="setting-text">
    <span class="setting-title">{title}</span>
    {#if description}
      <span class="setting-desc">{description}</span>
    {/if}
  </div>
  {#if children}
    <div class="setting-control">{@render children()}</div>
  {/if}
</div>

<style>
  .setting-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 20px;
    padding: 15px 18px;
    border-top: 1px solid var(--separator);
  }

  .setting-row:first-child {
    border-top: none;
  }

  .setting-text {
    display: flex;
    flex-direction: column;
    gap: 3px;
    min-width: 0;
  }

  .setting-title {
    font-size: 13.5px;
    font-weight: 550;
    line-height: 1.35;
    color: var(--fg);
  }

  .setting-desc {
    font-size: 12px;
    line-height: 1.55;
    color: var(--fg-muted);
  }

  .setting-control {
    display: flex;
    align-items: center;
    gap: 8px;
    flex: none;
  }
</style>
