<script lang="ts">
  import Icon from '../Icon.svelte';
  import { t } from '../../i18n/index.svelte.js';
  import { relativeTime } from '../../format';
  import { iconTone } from '../../iconTone';
  import type { Snippet } from '../../bindings';

  let {
    snippet,
    index,
    total,
    menuOpen,
    busy,
    ontogglemenu,
    onaction,
  }: {
    snippet: Snippet;
    index: number;
    total: number;
    menuOpen: boolean;
    busy: boolean;
    ontogglemenu: () => void;
    onaction: (action: 'up' | 'down' | 'edit' | 'delete') => void;
  } = $props();

  const tone = $derived(iconTone('snippet'));
  const summary = $derived(snippet.content.replace(/\s+/g, ' ').trim());
  let menuPlacement = $state<'bottom' | 'top'>('bottom');

  function toggleMenu(event: MouseEvent) {
    event.stopPropagation();
    if (!menuOpen) {
      const rect = (event.currentTarget as HTMLElement).getBoundingClientRect();
      const menuHeight = 4 * 34 + 21;
      const spaceBelow = window.innerHeight - rect.bottom;
      const spaceAbove = rect.top;
      menuPlacement =
        spaceBelow < menuHeight + 16 && spaceAbove > menuHeight + 16 ? 'top' : 'bottom';
    }
    ontogglemenu();
  }

  function stop(event: MouseEvent) {
    event.stopPropagation();
  }
</script>

<article class={['q-card', menuOpen && 'menu-open']}>
  <span class="q-icon" style={`--tone:${tone}`}>
    <Icon name="snippet" size={17} />
  </span>
  <div class="q-main">
    <span class="q-name" title={snippet.title}>{snippet.title}</span>
    {#if snippet.keyword}
      <code class="alias-chip">{snippet.keyword}</code>
    {/if}
  </div>
  <div class="q-summary" title={snippet.content}>{summary}</div>
  <div class="q-usage">
    {#if snippet.useCount > 0 && snippet.lastUsedAt}
      {t('quicklink.usageLine', {
        count: snippet.useCount,
        time: relativeTime(snippet.lastUsedAt),
      })}
    {/if}
  </div>
  <div class="q-actions">
    <button
      type="button"
      class="menu-trigger"
      aria-haspopup="menu"
      aria-expanded={menuOpen}
      aria-label={t('snippet.moreActions')}
      title={t('snippet.moreActions')}
      onclick={toggleMenu}
    >
      <Icon name="more" size={18} />
    </button>
    {#if menuOpen}
      <div
        class={['q-menu', menuPlacement === 'top' && 'top']}
        role="menu"
        tabindex="-1"
        onclick={stop}
        onkeydown={(event) => event.stopPropagation()}
      >
        <button
          type="button"
          role="menuitem"
          class="menu-item"
          disabled={busy || index === 0}
          onclick={() => onaction('up')}
        >
          <Icon name="arrowUp" size={14} />
          <span>{t('quicklink.moveUp')}</span>
        </button>
        <button
          type="button"
          role="menuitem"
          class="menu-item"
          disabled={busy || index === total - 1}
          onclick={() => onaction('down')}
        >
          <Icon name="arrowDown" size={14} />
          <span>{t('quicklink.moveDown')}</span>
        </button>
        <div class="menu-sep"></div>
        <button type="button" role="menuitem" class="menu-item" onclick={() => onaction('edit')}>
          <Icon name="edit" size={14} />
          <span>{t('common.edit')}</span>
        </button>
        <button
          type="button"
          role="menuitem"
          class="menu-item danger"
          onclick={() => onaction('delete')}
        >
          <Icon name="trash" size={14} />
          <span>{t('common.delete')}</span>
        </button>
      </div>
    {/if}
  </div>
</article>

<style>
  .q-card {
    position: relative;
    display: flex;
    align-items: center;
    gap: 12px;
    min-height: 52px;
    padding: 7px 12px 7px 13px;
    border: 1px solid var(--line-soft);
    border-radius: 14px;
    background: var(--bg-card);
    box-shadow:
      var(--card-shadow),
      inset 0 1px 0 var(--card-highlight);
    transition:
      border-color 0.16s ease,
      transform 0.16s cubic-bezier(0.22, 1, 0.36, 1),
      box-shadow 0.16s ease;
  }

  .q-card:hover {
    border-color: color-mix(in srgb, var(--accent) 26%, var(--line-soft));
    transform: translateY(-1px);
  }

  .q-card.menu-open {
    z-index: 20;
  }

  .q-icon {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex: none;
    width: 36px;
    height: 36px;
    border-radius: 11px;
    background: color-mix(in srgb, var(--tone, #94a3b8) 16%, transparent);
    color: color-mix(in srgb, var(--tone, #94a3b8) 62%, var(--fg));
    box-shadow:
      inset 0 0 0 1px color-mix(in srgb, var(--tone, #94a3b8) 24%, transparent),
      inset 0 1px 0 color-mix(in srgb, var(--fg) 14%, transparent);
  }

  .q-main {
    display: flex;
    align-items: center;
    gap: 6px;
    flex: 0 1 auto;
    min-width: 0;
  }

  .q-name {
    flex: 0 1 auto;
    min-width: 0;
    font-size: 14px;
    font-weight: 600;
    line-height: 1.3;
    letter-spacing: -0.01em;
    color: var(--fg);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .alias-chip {
    flex: none;
    max-width: 180px;
    padding: 1px 6px;
    border-radius: 6px;
    background: var(--accent-soft);
    color: color-mix(in srgb, var(--accent) 70%, var(--fg));
    font-family: var(--font-mono);
    font-size: 10px;
    font-weight: 500;
    line-height: 15px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .q-summary {
    flex: 1 1 auto;
    min-width: 60px;
    margin-left: 8px;
    font-family: var(--font-mono);
    font-size: 11px;
    color: var(--fg-subtle);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .q-usage {
    flex: none;
    min-width: 116px;
    font-size: 10.5px;
    color: var(--fg-subtle);
    font-variant-numeric: tabular-nums;
    text-align: right;
    white-space: nowrap;
  }

  @media (max-width: 980px) {
    .q-usage {
      display: none;
    }
  }

  .q-actions {
    position: relative;
    display: flex;
    flex: none;
  }

  .menu-trigger {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 30px;
    height: 30px;
    padding: 0;
    border: 1px solid transparent;
    border-radius: 9px;
    background: transparent;
    color: var(--fg-subtle);
    cursor: pointer;
    transition:
      background 0.14s ease,
      border-color 0.14s ease,
      color 0.14s ease;
  }

  .q-card:hover .menu-trigger {
    color: var(--fg-muted);
  }

  .menu-trigger:hover,
  .menu-trigger[aria-expanded='true'] {
    border-color: var(--line-soft);
    background: var(--hover-bg);
    color: var(--fg);
  }

  .q-menu {
    position: absolute;
    top: calc(100% + 8px);
    right: 0;
    z-index: 30;
    display: flex;
    flex-direction: column;
    gap: 1px;
    min-width: 152px;
    padding: 5px;
    border: 1px solid var(--line-soft);
    border-radius: 12px;
    background: var(--bg-card);
    box-shadow:
      0 2px 6px rgba(0, 0, 0, 0.1),
      0 18px 40px -12px var(--shadow-color),
      inset 0 1px 0 var(--card-highlight);
    animation: menu-in 0.14s cubic-bezier(0.16, 1, 0.3, 1);
  }

  .q-menu.top {
    top: auto;
    bottom: calc(100% + 8px);
    animation-name: menu-in-top;
  }

  @keyframes menu-in {
    from {
      opacity: 0;
      transform: translateY(-4px) scale(0.98);
    }
    to {
      opacity: 1;
      transform: none;
    }
  }

  @keyframes menu-in-top {
    from {
      opacity: 0;
      transform: translateY(4px) scale(0.98);
    }
    to {
      opacity: 1;
      transform: none;
    }
  }

  .menu-item {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    height: 33px;
    padding: 0 9px;
    border: none;
    border-radius: 8px;
    background: transparent;
    color: var(--fg);
    font: inherit;
    font-size: 12.5px;
    text-align: left;
    cursor: pointer;
    white-space: nowrap;
    transition: background 0.1s ease;
  }

  .menu-item :global(svg) {
    flex: none;
    color: var(--fg-muted);
  }

  .menu-item:hover:not(:disabled) {
    background: var(--hover-bg);
  }

  .menu-item:disabled {
    opacity: 0.34;
  }

  .menu-item.danger {
    color: var(--accent-danger);
  }

  .menu-item.danger :global(svg) {
    color: currentColor;
  }

  .menu-item.danger:hover:not(:disabled) {
    background: color-mix(in srgb, var(--accent-danger) 9%, transparent);
  }

  .menu-sep {
    height: 1px;
    margin: 4px 4px;
    background: var(--separator);
  }
</style>
