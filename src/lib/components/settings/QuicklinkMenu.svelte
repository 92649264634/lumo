<script lang="ts">
  import Icon from '../Icon.svelte';
  import { t } from '../../i18n/index.svelte.js';
  import type { Quicklink } from '../../bindings';
  import type { QuicklinkMenuAction } from '../../settings/quicklinkMeta';

  let {
    quicklink,
    index,
    total,
    busy,
    onaction,
  }: {
    quicklink: Quicklink;
    index: number;
    total: number;
    busy: boolean;
    onaction: (action: QuicklinkMenuAction) => void;
  } = $props();

  function stop(event: MouseEvent) {
    event.stopPropagation();
  }
</script>

<div
  class="q-menu"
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
  {#if quicklink.kind === 'search'}
    <button
      type="button"
      role="menuitem"
      class={['menu-item', quicklink.isFallback && 'active-star']}
      disabled={busy}
      onclick={() => onaction('fallback')}
    >
      <Icon name={quicklink.isFallback ? 'starFilled' : 'star'} size={14} />
      <span>
        {quicklink.isFallback
          ? t('quicklink.unsetFallback')
          : t('quicklink.field.fallback')}
      </span>
    </button>
  {/if}
  <div class="menu-sep"></div>
  <button type="button" role="menuitem" class="menu-item" onclick={() => onaction('edit')}>
    <Icon name="edit" size={14} />
    <span>{t('common.edit')}</span>
  </button>
  <button type="button" role="menuitem" class="menu-item danger" onclick={() => onaction('delete')}>
    <Icon name="trash" size={14} />
    <span>{t('common.delete')}</span>
  </button>
</div>

<style>
  .q-menu {
    position: absolute;
    top: calc(100% + 6px);
    right: 0;
    z-index: 30;
    display: flex;
    flex-direction: column;
    gap: 1px;
    min-width: 172px;
    padding: 5px;
    border: 1px solid var(--line-soft);
    border-radius: 11px;
    background: var(--bg-card);
    box-shadow:
      0 2px 6px rgba(0, 0, 0, 0.1),
      0 14px 34px -10px var(--shadow-color);
  }

  .menu-item {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    height: 32px;
    padding: 0 9px;
    border: none;
    border-radius: 7px;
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

  .menu-item.active-star :global(svg) {
    color: var(--accent);
  }

  .menu-item.danger {
    color: var(--accent-danger);
  }

  .menu-item.danger :global(svg) {
    color: currentColor;
  }

  .menu-item.danger:hover:not(:disabled) {
    background: rgba(217, 48, 37, 0.08);
  }

  .menu-sep {
    height: 1px;
    margin: 4px 4px;
    background: var(--separator);
  }
</style>
