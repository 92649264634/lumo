<script lang="ts">
  import Icon from './Icon.svelte';
  import type { IconName } from '../types';

  let {
    selected = false,
    marked = false,
    icon,
    thumb = null,
    title,
    chunks = null,
    meta,
    chip,
    right,
    danger = false,
    onclick,
    onmouseenter,
  }: {
    selected?: boolean;
    marked?: boolean;
    icon: IconName;
    thumb?: string | null;
    title: string;
    chunks?: { text: string; match?: boolean }[] | null;
    meta?: string;
    chip?: string;
    right?: string;
    danger?: boolean;
    onclick?: () => void;
    onmouseenter?: () => void;
  } = $props();
</script>

<button
  type="button"
  class={['row', selected && 'selected', danger && 'danger']}
  {onclick}
  {onmouseenter}
>
  <span class="row-icon">
    {#if thumb}
      <img class="row-thumb" src={thumb} alt="" draggable="false" />
    {:else}
      <Icon name={icon} />
    {/if}
  </span>
  <span class="row-title">
    {#if chunks}
      {#each chunks as chunk, index (index)}
        <span class={chunk.match ? 'title-match' : ''}>{chunk.text}</span>
      {/each}
    {:else}
      {title}
    {/if}
  </span>
  {#if chip}
    <span class="row-chip">{chip}</span>
  {/if}
  {#if meta}
    <span class="row-meta">{meta}</span>
  {/if}
  <span class="row-spacer"></span>
  {#if marked}
    <span class="row-mark" aria-hidden="true"></span>
  {/if}
  {#if right}
    <span class="row-right">{right}</span>
  {/if}
</button>

<style>
  .row {
    display: flex;
    align-items: center;
    gap: 10px;
    width: calc(100% - 12px);
    height: 32px;
    margin: 0 6px;
    padding: 0 8px;
    border: none;
    border-radius: 6px;
    background: transparent;
    color: var(--fg);
    font: inherit;
    text-align: left;
    cursor: default;
  }

  .row.selected {
    background: var(--sel-bg);
  }

  .row:not(.selected):hover {
    background: var(--hover-bg);
  }

  .row-icon {
    display: flex;
    align-items: center;
    justify-content: center;
    flex: none;
    width: 18px;
    height: 18px;
    color: var(--fg-muted);
  }

  .row-thumb {
    display: block;
    width: 18px;
    height: 18px;
    border-radius: 4px;
    object-fit: cover;
  }

  .row.selected .row-icon {
    color: var(--fg);
  }

  .row-title {
    flex: 0 1 auto;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 13px;
    line-height: 18px;
  }

  .title-match {
    color: var(--accent);
    font-weight: 600;
  }

  .row-chip {
    flex: none;
    padding: 1px 5px;
    border-radius: 4px;
    background: var(--chip-bg);
    color: var(--fg-subtle);
    font-family: ui-monospace, 'SF Mono', Menlo, Consolas, monospace;
    font-size: 11px;
    line-height: 15px;
  }

  .row-meta {
    flex: 0 1 auto;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 11px;
    color: var(--fg-subtle);
  }

  .row-spacer {
    flex: 1;
  }

  .row-mark {
    flex: none;
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--accent);
    box-shadow: 0 0 0 2px var(--accent-fill-ring, transparent);
  }

  .row-right {
    flex: none;
    font-size: 11px;
    color: var(--fg-subtle);
    font-variant-numeric: tabular-nums;
  }

  .row.danger .row-title,
  .row.danger .row-icon {
    color: var(--accent-danger);
  }
</style>
