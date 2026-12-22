<script lang="ts">
  import Icon from '../Icon.svelte';
  import BrowserIcon from '../BrowserIcon.svelte';
  import QuicklinkMenu from './QuicklinkMenu.svelte';
  import { t } from '../../i18n/index.svelte.js';
  import { relativeTime } from '../../format';
  import { formatAccelerator } from '../../hotkey';
  import { iconTint } from '../../iconTint';
  import { faviconStore } from '../../stores/faviconStore.svelte.js';
  import { kindLabel, openWithLabel, type QuicklinkMenuAction } from '../../settings/quicklinkMeta';
  import type { Quicklink } from '../../bindings';
  import type { IconName } from '../../types';

  let {
    quicklink,
    icon,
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
    favicon?: string;
    index: number;
    total: number;
    menuOpen: boolean;
    busy: boolean;
    ontogglemenu: () => void;
    onaction: (action: QuicklinkMenuAction) => void;
  } = $props();

  const iconStyle = $derived.by(() => {
    const tint = iconTint(icon);
    return `background:${tint.background};color:${tint.foreground}`;
  });
</script>

<article class="q-card">
  <span class={['q-icon', favicon && 'has-favicon']} style={favicon ? undefined : iconStyle}>
    {#if favicon}
      <img
        class="favicon"
        src={favicon}
        alt=""
        draggable="false"
        onerror={() => faviconStore.reject(quicklink.target)}
      />
    {:else}
      <Icon name={icon} size={20} />
    {/if}
  </span>
  <div class="q-main">
    <div class="q-top">
      <span class="q-name">{quicklink.title}</span>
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
    {#if quicklink.subtitle}
      <div class="q-subtitle">{quicklink.subtitle}</div>
    {/if}
    <div class="q-target">
      {#if quicklink.openWith}
        <span class="target-browser" title={openWithLabel(quicklink.openWith)}>
          <BrowserIcon name={quicklink.openWith} size={13} />
        </span>
      {/if}
      <span class="q-target-text">{quicklink.target}</span>
    </div>
    {#if quicklink.useCount > 0 && quicklink.lastUsedAt}
      <div class="q-usage">
        {t('quicklink.usageLine', {
          count: quicklink.useCount,
          time: relativeTime(quicklink.lastUsedAt),
        })}
      </div>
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
      onclick={(event) => {
        event.stopPropagation();
        ontogglemenu();
      }}
    >
      <Icon name="more" size={18} />
    </button>
    {#if menuOpen}
      <QuicklinkMenu {quicklink} {index} {total} {busy} {onaction} />
    {/if}
  </div>
</article>

<style>
  .q-card {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    align-items: center;
    gap: 12px;
    padding: 12px 14px;
    border: 1px solid var(--line-soft);
    border-radius: 14px;
    background: var(--bg-card);
    box-shadow: var(--card-shadow);
    transition:
      border-color 0.12s ease,
      background 0.12s ease;
  }

  .q-card:hover {
    border-color: var(--kbd-border);
    background: var(--surface-soft);
  }

  .q-icon {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex: none;
    width: 42px;
    height: 42px;
    border-radius: 12px;
    box-shadow:
      inset 0 1px 0 rgba(255, 255, 255, 0.18),
      0 2px 6px -2px rgba(0, 0, 0, 0.35);
  }

  .q-icon.has-favicon {
    background: #fff;
    box-shadow: inset 0 0 0 1px rgba(20, 20, 24, 0.06);
  }

  .favicon {
    display: block;
    width: 26px;
    height: 26px;
    border-radius: 7px;
    object-fit: contain;
  }

  .q-main {
    display: flex;
    flex-direction: column;
    gap: 3px;
    min-width: 0;
  }

  .q-top {
    display: flex;
    align-items: center;
    gap: 7px;
    min-width: 0;
    flex-wrap: wrap;
    row-gap: 3px;
  }

  .q-name {
    font-size: 14px;
    font-weight: 600;
    line-height: 1.3;
    color: var(--fg);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    max-width: 100%;
  }

  .alias-chip {
    flex: none;
    padding: 1px 7px;
    border: 1px solid var(--kbd-border);
    border-radius: 6px;
    background: var(--kbd-bg);
    color: var(--fg-muted);
    font-family: var(--font-mono);
    font-size: 11px;
    line-height: 16px;
  }

  .kind-tag {
    flex: none;
    padding: 1px 7px;
    border-radius: 999px;
    background: var(--surface-soft);
    color: var(--fg-subtle);
    font-size: 10.5px;
    line-height: 16px;
  }

  .badge {
    flex: none;
    padding: 1px 7px;
    border-radius: 999px;
    background: var(--accent-soft);
    color: var(--accent);
    font-size: 10.5px;
    font-weight: 600;
    line-height: 16px;
  }

  .hotkey-chip {
    flex: none;
    padding: 1px 6px;
    border: 1px solid var(--kbd-border);
    border-radius: 5px;
    background: var(--kbd-bg);
    color: var(--fg-muted);
    font-family: var(--font-ui);
    font-size: 10.5px;
    line-height: 16px;
  }

  .q-subtitle {
    font-size: 11.5px;
    color: var(--fg-muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .q-target {
    display: flex;
    align-items: center;
    gap: 5px;
    min-width: 0;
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
    font-size: 10.5px;
    color: var(--fg-subtle);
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
    width: 34px;
    height: 34px;
    padding: 0;
    border: 1px solid var(--line-soft);
    border-radius: 10px;
    background: var(--surface-soft);
    color: var(--fg-muted);
    cursor: pointer;
    transition:
      background 0.12s ease,
      border-color 0.12s ease,
      color 0.12s ease;
  }

  .menu-trigger:hover,
  .menu-trigger[aria-expanded='true'] {
    border-color: var(--kbd-border);
    background: var(--hover-bg);
    color: var(--fg);
  }
</style>
