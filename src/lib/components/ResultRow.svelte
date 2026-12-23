<script lang="ts">
  import Icon from './Icon.svelte';
  import { iconTone } from '../iconTone';
  import type { IconName } from '../types';

  let {
    selected = false,
    marked = false,
    twoLine = false,
    option = false,
    rowIndex,
    icon,
    thumb = null,
    thumbContain = false,
    thumbBare = false,
    title,
    chunks = null,
    meta,
    metaTitle,
    chip,
    right,
    rightKey,
    indexKey,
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
    rowIndex?: number;
    icon: IconName;
    thumb?: string | null;
    thumbContain?: boolean;
    thumbBare?: boolean;
    title: string;
    chunks?: { text: string; match?: boolean }[] | null;
    meta?: string;
    metaTitle?: string;
    chip?: string;
    right?: string;
    rightKey?: string;
    indexKey?: string;
    keyHint?: boolean;
    danger?: boolean;
    onclick?: () => void;
    onmouseenter?: () => void;
    onthumbfail?: () => void;
  } = $props();

  const tone = $derived(iconTone(icon));
</script>

<button
  type="button"
  role={option ? 'option' : undefined}
  aria-selected={option ? selected : undefined}
  class={['row', selected && 'selected', option && 'option', danger && 'danger', twoLine && 'two-line']}
  data-beam-index={rowIndex}
  style:--row-index={rowIndex ?? 0}
  {onclick}
  {onmouseenter}
>
  <span
    class={['row-icon', thumb && 'has-thumb', thumbBare && 'bare']}
    style={thumb ? undefined : `--tone:${tone}`}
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
  {#if right || rightKey || indexKey}
    <span class="row-tail">
      {#if right}
        {#if keyHint}
          <kbd class="row-key">{right}</kbd>
        {:else}
          <span class="row-right">{right}</span>
        {/if}
      {/if}
      {#if rightKey}
        <kbd class="row-key">{rightKey}</kbd>
      {/if}
      {#if indexKey}
        <span class="row-index">{indexKey}</span>
      {/if}
    </span>
  {/if}
</button>

<style>
  .row {
    position: relative;
    display: flex;
    align-items: center;
    gap: 12px;
    width: calc(100% - 16px);
    height: var(--row-h, 42px);
    margin: 0 8px;
    padding: 0 12px;
    border: none;
    border-radius: 10px;
    background: transparent;
    color: var(--fg);
    font: inherit;
    text-align: left;
    cursor: pointer;
    transition:
      background 0.14s ease,
      box-shadow 0.14s ease;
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
    background:
      linear-gradient(
        90deg,
        color-mix(in srgb, var(--accent) 16%, transparent),
        color-mix(in srgb, var(--accent) 5%, transparent) 48%,
        transparent 85%
      ),
      var(--sel-bg);
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--accent) 22%, transparent);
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
    border-radius: calc(var(--row-icon-size, 26px) * 0.3);
    background: color-mix(in srgb, var(--tone, #94a3b8) 16%, transparent);
    color: color-mix(in srgb, var(--tone, #94a3b8) 62%, var(--fg));
    box-shadow:
      inset 0 0 0 1px color-mix(in srgb, var(--tone, #94a3b8) 24%, transparent),
      inset 0 1px 0 color-mix(in srgb, var(--fg) 14%, transparent);
    transition: box-shadow 0.14s ease;
  }

  .row-icon :global(svg) {
    width: calc(var(--row-icon-size, 26px) * 0.58);
    height: calc(var(--row-icon-size, 26px) * 0.58);
  }

  .row-icon.has-thumb {
    overflow: hidden;
    background: color-mix(in srgb, var(--fg) 7%, transparent);
    color: var(--fg);
    box-shadow: inset 0 0 0 1px var(--line-soft);
  }

  .row.selected .row-icon {
    box-shadow:
      inset 0 0 0 1px color-mix(in srgb, var(--tone, #94a3b8) 38%, transparent),
      0 0 0 2px color-mix(in srgb, var(--accent) 55%, transparent),
      0 0 14px -2px var(--accent-glow);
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

  .row-icon.has-thumb.bare {
    overflow: visible;
    background: transparent;
    box-shadow: none;
  }

  .row-icon.has-thumb.bare .row-thumb {
    border-radius: 0;
    object-fit: contain;
  }

  .row.selected .row-icon.has-thumb.bare {
    box-shadow: none;
  }

  .row-title {
    flex: 0 1 auto;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: var(--row-font-size, 13px);
    font-weight: 500;
    line-height: 1.35;
  }

  .row.selected .row-title {
    font-weight: 600;
  }

  .title-match {
    color: color-mix(in srgb, var(--accent) 78%, var(--fg));
    font-weight: 650;
  }

  .row-chip {
    flex: none;
    padding: 1px 6px;
    border-radius: 5px;
    background: var(--accent-soft);
    color: color-mix(in srgb, var(--accent) 70%, var(--fg));
    font-family: var(--font-mono);
    font-size: 10.5px;
    font-weight: 500;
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
    box-shadow: 0 0 8px var(--accent-glow);
  }

  .row-index {
    display: none;
  }

  .row-tail {
    display: inline-flex;
    align-items: center;
    flex: none;
    gap: 8px;
  }

  .row-right {
    flex: none;
    font-size: 11px;
    color: var(--fg-subtle);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  .row.selected .row-right {
    color: var(--fg-muted);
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

  .row.danger .row-icon {
    background: color-mix(in srgb, var(--accent-danger) 14%, transparent);
    color: var(--accent-danger);
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--accent-danger) 24%, transparent);
  }
</style>
