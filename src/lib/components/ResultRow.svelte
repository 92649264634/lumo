<script lang="ts">
  import Icon from './Icon.svelte';
  import type { IconName } from '../types';

  let {
    selected = false,
    icon,
    title,
    meta,
    chip,
    right,
    danger = false,
    onclick,
    onmouseenter,
  }: {
    selected?: boolean;
    icon: IconName;
    title: string;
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
  <span class="row-icon"><Icon name={icon} /></span>
  <span class="row-title">{title}</span>
  {#if chip}
    <span class="row-chip">{chip}</span>
  {/if}
  {#if meta}
    <span class="row-meta">{meta}</span>
  {/if}
  <span class="row-spacer"></span>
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
    background: rgba(255, 255, 255, 0.04);
  }

  .row-icon {
    display: flex;
    flex: none;
    width: 18px;
    height: 18px;
    color: var(--fg-muted);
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

  .row-chip {
    flex: none;
    padding: 1px 5px;
    border-radius: 4px;
    background: rgba(255, 255, 255, 0.06);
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
