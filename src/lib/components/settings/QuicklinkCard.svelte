<script lang="ts">
  import Icon from '../Icon.svelte';
  import BrowserIcon from '../BrowserIcon.svelte';
  import QuicklinkMenu from './QuicklinkMenu.svelte';
  import { t } from '../../i18n/index.svelte.js';
  import { relativeTime } from '../../format';
  import { formatAccelerator } from '../../hotkey';
  import { iconTone } from '../../iconTone';
  import { faviconStore } from '../../stores/faviconStore.svelte.js';
  import { kindLabel, openWithLabel, type QuicklinkMenuAction } from '../../settings/quicklinkMeta';
  import type { Quicklink } from '../../bindings';
  import type { IconName } from '../../types';

  let {
    quicklink,
    icon,
    iconUrl,
    favicon,
    index,
    total,
    menuOpen,
    busy,
    ontogglemenu,
    onaction,
  }: {
    quicklink: Quicklink;
    icon: IconName;
    iconUrl?: string;
    favicon?: string;
    index: number;
    total: number;
    menuOpen: boolean;
    busy: boolean;
    ontogglemenu: () => void;
    onaction: (action: QuicklinkMenuAction) => void;
  } = $props();

  const tone = $derived(iconTone(icon));
  let customIconFailed = $state(false);
  let menuPlacement = $state<'bottom' | 'top'>('bottom');
  $effect(() => {
    void iconUrl;
    customIconFailed = false;
  });
  const imageSrc = $derived(iconUrl && !customIconFailed ? iconUrl : favicon);

  function toggleMenu(event: MouseEvent) {
    event.stopPropagation();
    if (!menuOpen) {
      const rect = (event.currentTarget as HTMLElement).getBoundingClientRect();
      const itemCount = quicklink.kind === 'search' ? 5 : 4;
      const menuHeight = itemCount * 34 + 21;
      const spaceBelow = window.innerHeight - rect.bottom;
      const spaceAbove = rect.top;
      menuPlacement =
        spaceBelow < menuHeight + 16 && spaceAbove > menuHeight + 16 ? 'top' : 'bottom';
    }
    ontogglemenu();
  }
</script>

<article class={['q-card', menuOpen && 'menu-open']}>
  <span
    class={['q-icon', imageSrc && 'has-favicon']}
    style={imageSrc ? undefined : `--tone:${tone}`}
  >
    {#if imageSrc}
      <img
        class="favicon"
        src={imageSrc}
        alt=""
        draggable="false"
        onerror={() => {
          if (iconUrl && !customIconFailed) customIconFailed = true;
          else faviconStore.reject(quicklink.target);
        }}
      />
    {:else}
      <Icon name={icon} size={17} />
    {/if}
  </span>
  <div class="q-main">
    <span class="q-name" title={quicklink.subtitle ?? undefined}>{quicklink.title}</span>
    {#if quicklink.alias}
      <code class="alias-chip">{quicklink.alias}</code>
    {/if}
    <span class="kind-tag">{kindLabel(quicklink.kind)}</span>
    {#if quicklink.isFallback}
      <span class="badge">{t('quicklink.fallbackBadge')}</span>
    {/if}
    {#if quicklink.hotkey}
      <kbd class="hotkey-chip">{formatAccelerator(quicklink.hotkey)}</kbd>
    {/if}
  </div>
  <div class="q-target" title={quicklink.target}>
    {#if quicklink.openWith}
      <span class="target-browser" title={openWithLabel(quicklink.openWith)}>
        <BrowserIcon name={quicklink.openWith} size={13} />
      </span>
    {/if}
    <span class="q-target-text">{quicklink.target}</span>
  </div>
  <div class="q-usage">
    {#if quicklink.useCount > 0 && quicklink.lastUsedAt}
      {t('quicklink.usageLine', {
        count: quicklink.useCount,
        time: relativeTime(quicklink.lastUsedAt),
      })}
    {/if}
  </div>
  <div class="q-actions">
    <button
      type="button"
      class="menu-trigger"
      aria-haspopup="menu"
      aria-expanded={menuOpen}
      aria-label={t('quicklink.moreActions')}
      title={t('quicklink.moreActions')}
      onclick={toggleMenu}
    >
      <Icon name="more" size={18} />
    </button>
    {#if menuOpen}
      <QuicklinkMenu {quicklink} {index} {total} {busy} {onaction} placement={menuPlacement} />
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

  .q-icon.has-favicon {
    background: #fff;
    box-shadow: inset 0 0 0 1px rgba(20, 24, 38, 0.08);
  }

  .favicon {
    display: block;
    width: 22px;
    height: 22px;
    border-radius: 6px;
    object-fit: contain;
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

  .kind-tag {
    flex: none;
    padding: 1px 6px;
    border-radius: 999px;
    background: var(--chip-bg);
    color: var(--fg-muted);
    font-size: 10.5px;
    line-height: 15px;
  }

  .badge {
    flex: none;
    padding: 1px 6px;
    border-radius: 999px;
    background: var(--accent-soft);
    color: color-mix(in srgb, var(--accent) 70%, var(--fg));
    font-size: 10.5px;
    font-weight: 600;
    line-height: 15px;
  }

  .hotkey-chip {
    flex: none;
    padding: 1px 6px;
    border: 1px solid var(--kbd-border);
    border-radius: 5px;
    background: var(--kbd-bg);
    color: var(--fg-muted);
    font-family: var(--font-mono);
    font-size: 10px;
    line-height: 15px;
  }

  .q-target {
    display: flex;
    align-items: center;
    gap: 5px;
    flex: 0 1 260px;
    min-width: 80px;
    max-width: 260px;
    margin-left: auto;
    font-family: var(--font-mono);
    font-size: 11px;
    color: var(--fg-subtle);
  }

  .target-browser {
    display: inline-flex;
    flex: none;
    align-items: center;
  }

  .q-target-text {
    min-width: 0;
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
</style>
