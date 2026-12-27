<script lang="ts">
  import ResultRow from './ResultRow.svelte';
  import SectionHeader from './SectionHeader.svelte';
  import SelectionBeam from './SelectionBeam.svelte';
  import BrandMark from './BrandMark.svelte';
  import { itemTitle, splitHighlight } from '../search';
  import { formatAccelerator } from '../hotkey';
  import { kindLabel, quicklinkIconUrl } from '../settings/quicklinkMeta';
  import { relativeTime } from '../format';
  import { faviconStore } from '../stores/faviconStore.svelte.js';
  import { FORMAT_TOOL_ICONS } from '../formatToolIcons';
  import { appIconStore } from '../stores/appIconStore.svelte.js';
  import { IS_MAC } from '../platform';
  import { rowIndexShortcut } from '../rowShortcuts';
  import { t } from '../i18n/index.svelte.js';
  import type { IconName, ResultItem, ResultSection } from '../types';

  let {
    sections,
    selectedIndex,
    onhover,
    onactivate,
    argPreview = null,
    markedIds = [],
    highlightQuery = '',
    twoLine = false,
  }: {
    sections: ResultSection[];
    selectedIndex: number;
    onhover: (index: number) => void;
    onactivate: (index: number) => void;
    argPreview?: { quicklinkId: string; arg: string; previewUrl: string } | null;
    markedIds?: number[];
    highlightQuery?: string;
    twoLine?: boolean;
  } = $props();

  let listboxEl = $state<HTMLElement | null>(null);
  let failedIconUrls = $state<Record<string, boolean>>({});
  const beamVersion = $derived(
    sections.map((section) => `${section.id}:${section.items.length}`).join('|') +
      `|${twoLine}`,
  );

  interface RowView {
    index: number;
    item: ResultItem;
    icon: IconName;
    thumb?: string | null;
    thumbContain?: boolean;
    thumbBare?: boolean;
    thumbFail?: () => void;
    title: string;
    chunks?: { text: string; match?: boolean }[];
    meta?: string;
    metaTitle?: string;
    chip?: string;
    right?: string;
    rightKey?: string;
    indexKey?: string;
  }

  const CUSTOM_ICONS: IconName[] = [
    'search',
    'link',
    'globe',
    'app',
    'folder',
    'terminal',
    'bolt',
    'clipboard',
    'pin',
    'copy',
  ];

  function resolveQuicklinkIcon(kind: string, custom: string | null | undefined): IconName {
    if (custom && (CUSTOM_ICONS as string[]).includes(custom)) return custom as IconName;
    return quicklinkIcon(kind);
  }

  function sectionLabel(section: ResultSection): string {
    switch (section.id) {
      case 'quicklinks':
        return t('result.sectionQuicklinks');
      case 'applications':
        return t('result.sectionApplications');
      case 'recent-applications':
        return t('result.sectionRecent');
      case 'clipboard':
        return t('result.sectionClipboard');
      default:
        return section.title;
    }
  }

  function quicklinkIcon(kind: string): IconName {
    switch (kind) {
      case 'search':
        return 'search';
      case 'link':
        return 'globe';
      case 'app':
        return 'app';
      case 'file':
        return 'folder';
      case 'command':
        return 'terminal';
      default:
        return 'link';
    }
  }

  const rowsBySection = $derived.by(() => {
    let cursor = 0;
    return sections.map((section) => {
      const rows: RowView[] = section.items.map((item) => {
        const index = cursor++;
        const indexKey = rowIndexShortcut(index, IS_MAC);
        if (item.type === 'quicklink') {
          const ql = item.quicklink;
          const isArg = argPreview?.quicklinkId === ql.id;
          let title = ql.title;
          if (isArg && argPreview?.arg) title = `${ql.title}：${argPreview.arg}`;
          else if (item.arg) title = `${ql.title}：${item.arg}`;
          const customIcon = quicklinkIconUrl(ql);
          const customIconSrc =
            customIcon && !failedIconUrls[customIcon] ? customIcon : undefined;
          const favicon =
            !customIconSrc && (ql.kind === 'search' || ql.kind === 'link') && !ql.icon
              ? faviconStore.icon(ql.target)
              : undefined;
          const thumb = customIconSrc ?? favicon;
          return {
            index,
            item,
            icon: resolveQuicklinkIcon(ql.kind, ql.icon),
            thumb: thumb ?? null,
            thumbContain: Boolean(thumb),
            thumbFail: customIconSrc
              ? () => {
                  failedIconUrls = { ...failedIconUrls, [customIconSrc]: true };
                }
              : favicon
                ? () => faviconStore.reject(ql.target)
                : undefined,
            title,
            chunks: splitHighlight(title, highlightQuery),
            chip: ql.alias ?? undefined,
            meta: isArg ? argPreview?.previewUrl : ql.subtitle ?? undefined,
            metaTitle: isArg ? argPreview?.previewUrl : ql.subtitle ?? undefined,
            right: kindLabel(ql.kind),
            rightKey: ql.hotkey ? formatAccelerator(ql.hotkey) : undefined,
            indexKey,
          };
        }
        if (item.type === 'formatTool') {
          const title = itemTitle(item);
          return {
            index,
            item,
            icon: item.tool === 'json' ? 'json' : 'yaml',
            thumb: FORMAT_TOOL_ICONS[item.tool],
            title,
            chunks: splitHighlight(title, highlightQuery),
            chip: item.tool,
            meta: item.tool === 'json' ? '格式化 / 修复 / 折叠树 / 压缩' : '保留注释的缩进规范化',
            right: '工具',
            indexKey,
          };
        }
        if (item.type === 'application') {
          const title = item.application.name;
          const iconUrl = appIconStore.icon(item.application.id);
          return {
            index,
            item,
            icon: 'app',
            thumb: iconUrl,
            thumbBare: true,
            title,
            chunks: splitHighlight(title, highlightQuery),
            meta: twoLine ? item.application.path : undefined,
            metaTitle: twoLine ? item.application.path : undefined,
            right: t('result.applicationLabel'),
            indexKey,
          };
        }
        if (item.type === 'snippet') {
          const sn = item.snippet;
          const title = sn.title;
          const summary = sn.content.replace(/\s+/g, ' ').trim();
          return {
            index,
            item,
            icon: 'snippet',
            title,
            chunks: splitHighlight(title, highlightQuery),
            chip: sn.keyword ?? undefined,
            meta: summary || undefined,
            metaTitle: sn.content,
            right: t('result.snippetLabel'),
            indexKey,
          };
        }
        const clip = item.clip;
        const time = relativeTime(clip.createdAt);
        const title = itemTitle(item);
        return {
          index,
          item,
          icon: clip.kind === 'image' ? 'image' : 'clipboard',
          thumb: clip.kind === 'image' ? clip.thumbDataUrl : null,
          title,
          chunks: splitHighlight(title, highlightQuery),
          meta: clip.sourceApp ?? undefined,
          right: clip.pinned ? t('result.pinnedPrefix', { time }) : time,
          indexKey,
        };
      });
      return { section, rows };
    });
  });

  $effect(() => {
    const targets: string[] = [];
    for (const { rows } of rowsBySection) {
      for (const row of rows) {
        if (row.item.type === 'application') {
          appIconStore.request(row.item.application.id);
          continue;
        }
        if (row.item.type !== 'quicklink') continue;
        const ql = row.item.quicklink;
        if ((ql.kind === 'search' || ql.kind === 'link') && !ql.icon) targets.push(ql.target);
      }
    }
    faviconStore.request(targets);
  });
</script>

{#if sections.length === 0}
  <div class="no-results">
    <span class="no-results-mark" aria-hidden="true"><BrandMark size={18} /></span>
    <div class="no-results-title">{t('result.noResults')}</div>
    <div class="no-results-hint">{t('result.noResultsHint')}</div>
  </div>
{:else}
  <div class="listbox" role="listbox" aria-label={t('result.listLabel')} bind:this={listboxEl}>
    <SelectionBeam container={listboxEl} selectedIndex={selectedIndex} version={beamVersion} />
    {#each rowsBySection as { section, rows } (section.id)}
      {#if section.id !== 'launcher'}
        <SectionHeader title={sectionLabel(section)} />
      {/if}
      {#each rows as row (row.item.id)}
        <ResultRow
          selected={row.index === selectedIndex}
          option
          rowIndex={row.index}
          marked={row.item.type === 'clipboard' && markedIds.includes(row.item.clip.id)}
          icon={row.icon}
          thumb={row.thumb}
          thumbContain={row.thumbContain}
          thumbBare={row.thumbBare}
          title={row.title}
          chunks={row.chunks}
          {twoLine}
          meta={row.meta}
          metaTitle={row.metaTitle}
          chip={row.chip}
          right={row.right}
          rightKey={row.rightKey}
          indexKey={row.indexKey}
          onclick={() => onactivate(row.index)}
          onmouseenter={() => onhover(row.index)}
          onthumbfail={row.thumbFail}
        />
      {/each}
    {/each}
  </div>
{/if}

<style>
  .listbox {
    position: relative;
  }

  .no-results {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 5px;
    height: 112px;
    color: var(--fg-subtle);
  }

  .no-results-mark {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 38px;
    height: 38px;
    margin-bottom: 3px;
    border-radius: 50%;
    background: var(--accent-soft);
    color: var(--accent);
    box-shadow:
      0 0 0 1px color-mix(in srgb, var(--accent) 20%, transparent),
      0 0 24px -4px var(--accent-glow);
  }

  .no-results-title {
    font-size: 13px;
    font-weight: 550;
    color: var(--fg-muted);
  }

  .no-results-hint {
    font-size: 11px;
  }
</style>
