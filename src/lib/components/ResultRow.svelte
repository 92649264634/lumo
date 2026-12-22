<script lang="ts">
  import Icon from './Icon.svelte';
  import { iconTint } from '../iconTint';
  import type { IconName } from '../types';

  let {
    selected = false,
    marked = false,
    twoLine = false,
    option = false,
    icon,
    thumb = null,
    thumbContain = false,
    title,
    chunks = null,
    meta,
    metaTitle,
    chip,
    right,
    keyHint = false,
    danger = false,
    onclick,
    onmouseenter,
    onthumbfail,
  }: {
    selected?: boolean;
    marked?: boolean;
    twoLine?: boolean;
    option?: boolean;
    icon: IconName;
    thumb?: string | null;
    thumbContain?: boolean;
    title: string;
    chunks?: { text: string; match?: boolean }[] | null;
    meta?: string;
    metaTitle?: string;
    chip?: string;
    right?: string;
    keyHint?: boolean;
    danger?: boolean;
    onclick?: () => void;
    onmouseenter?: () => void;
    onthumbfail?: () => void;
  } = $props();

  const tint = $derived(iconTint(icon));
</script>

<button
  type="button"
  role={option ? 'option' : undefined}
  aria-selected={option ? selected : undefined}
  class={['row', selected && 'selected', danger && 'danger', twoLine && 'two-line']}
  {onclick}
  {onmouseenter}
>
  <span
    class={['row-icon', thumb && 'has-thumb']}
    style={thumb ? undefined : `background:${tint.background};color:${tint.foreground}`}
  >
    {#if thumb}
      <img
        class={['row-thumb', thumbContain && 'contain']}
        src={thumb}
        alt=""
        draggable="false"
        onerror={onthumbfail}
      />
    {:else}
      <Icon name={icon} />
    {/if}
  </span>
  {#if twoLine}
    <span class="row-body">
      <span class="row-title">
        {#if chunks}
          {#each chunks as chunk, index (index)}
            <span class={chunk.match ? 'title-match' : ''}>{chunk.text}</span>
          {/each}
        {:else}
          {title}
        {/if}
      </span>
      <span class="row-sub">
        {#if chip}
          <span class="row-chip">{chip}</span>
        {/if}
        {#if meta}
          <span class="row-meta" title={metaTitle}>{meta}</span>
        {/if}
      </span>
    </span>
  {:else}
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
      <span class="row-meta" title={metaTitle}>{meta}</span>
    {/if}
  {/if}
  <span class="row-spacer"></span>
  {#if marked}
    <span class="row-mark" aria-hidden="true"></span>
  {/if}
  {#if right}
    {#if keyHint}
      <kbd class="row-key">{right}</kbd>
    {:else}
      <span class="row-right">{right}</span>
    {/if}
  {/if}
</button>

<style>
  .row {
    display: flex;
    align-items: center;
    gap: 12px;
    width: calc(100% - 16px);
    height: var(--row-h, 42px);
    margin: 0 8px;
    padding: 0 10px;
    border: none;
    border-radius: 7px;
    background: transparent;
    color: var(--fg);
    font: inherit;
    text-align: left;
    cursor: pointer;
  }

  .row.two-line {
    height: auto;
    min-height: var(--row-h, 48px);
    padding-top: 4px;
    padding-bottom: 4px;
  }

  .row-body {
    display: flex;
    flex-direction: column;
    gap: 1px;
    min-width: 0;
    flex: 0 1 auto;
  }

  .row-sub {
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
    overflow: hidden;
  }

  .row-sub:empty {
    display: none;
  }

  .row.selected {
    background: var(--sel-bg);
  }

  .row:not(.selected):hover {
    background: var(--hover-bg);
  }

  .row-icon {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex: none;
    width: var(--row-icon-size, 26px);
    height: var(--row-icon-size, 26px);
    border-radius: calc(var(--row-icon-size, 26px) * 0.28);
    box-shadow:
      inset 0 1px 0 rgba(255, 255, 255, 0.18),
      0 2px 6px -2px rgba(0, 0, 0, 0.4);
  }

  .row-icon :global(svg) {
    width: calc(var(--row-icon-size, 26px) * 0.6);
    height: calc(var(--row-icon-size, 26px) * 0.6);
  }

  .row-icon.has-thumb {
    overflow: hidden;
    background: transparent;
    box-shadow: 0 0 0 1px var(--line-soft);
  }

  .row.selected .row-icon {
    box-shadow:
      0 0 0 2px color-mix(in srgb, var(--fg) 45%, transparent),
      0 3px 8px -2px rgba(0, 0, 0, 0.45);
  }

  .row-thumb {
    display: block;
    width: 100%;
    height: 100%;
    border-radius: inherit;
    object-fit: cover;
  }

  .row-thumb.contain {
    box-sizing: border-box;
    padding: 4px;
    border-radius: inherit;
    background: #fff;
    object-fit: contain;
  }

  .row-title {
    flex: 0 1 auto;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: var(--row-font-size, 13px);
    line-height: 1.3;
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

  .row-key {
    flex: none;
    padding: 1px 7px;
    border: 1px solid var(--kbd-border);
    border-radius: 5px;
    background: var(--kbd-bg);
    color: var(--fg-muted);
    font-family: var(--font-ui);
    font-size: 10.5px;
    line-height: 16px;
    letter-spacing: 0.01em;
    white-space: nowrap;
  }

  .row.danger .row-title {
    color: var(--accent-danger);
  }
</style>
