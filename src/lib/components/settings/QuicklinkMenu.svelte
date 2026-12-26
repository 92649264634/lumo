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
    placement = 'bottom',
    onaction,
  }: {
    quicklink: Quicklink;
    index: number;
    total: number;
    busy: boolean;
    placement?: 'bottom' | 'top';
    onaction: (action: QuicklinkMenuAction) => void;
  } = $props();

  function stop(event: MouseEvent) {
    event.stopPropagation();
  }
</script>

<div
  class={['q-menu', placement === 'top' && 'top']}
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
    top: calc(100% + 8px);
    right: 0;
    z-index: 30;
    display: flex;
    flex-direction: column;
    gap: 1px;
    min-width: 176px;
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
    background: color-mix(in srgb, var(--accent-danger) 9%, transparent);
  }

  .menu-sep {
    height: 1px;
    margin: 4px 4px;
    background: var(--separator);
  }
</style>
