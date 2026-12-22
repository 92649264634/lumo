<script lang="ts">
  import ResultRow from './ResultRow.svelte';
  import SectionHeader from './SectionHeader.svelte';
  import { itemTitle, splitHighlight } from '../search';
  import { relativeTime } from '../format';
  import { faviconStore } from '../stores/faviconStore.svelte.js';
  import { appIconStore } from '../stores/appIconStore.svelte.js';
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

  interface RowView {
    index: number;
    item: ResultItem;
    icon: IconName;
    thumb?: string | null;
    thumbContain?: boolean;
    thumbFail?: () => void;
    title: string;
    chunks?: { text: string; match?: boolean }[];
    meta?: string;
    metaTitle?: string;
    chip?: string;
    right?: string;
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
        if (item.type === 'quicklink') {
          const ql = item.quicklink;
          const isArg = argPreview?.quicklinkId === ql.id;
          let title = ql.title;
          if (isArg && argPreview?.arg) title = `${ql.title}：${argPreview.arg}`;
          else if (item.arg) title = `${ql.title}：${item.arg}`;
          const favicon =
            (ql.kind === 'search' || ql.kind === 'link') && !ql.icon
              ? faviconStore.icon(ql.target)
              : undefined;
          return {
            index,
            item,
            icon: resolveQuicklinkIcon(ql.kind, ql.icon),
            thumb: favicon ?? null,
            thumbContain: Boolean(favicon),
            thumbFail: favicon ? () => faviconStore.reject(ql.target) : undefined,
            title,
            chunks: splitHighlight(title, highlightQuery),
            chip: ql.alias ?? undefined,
            meta: isArg ? argPreview?.previewUrl : ql.subtitle ?? undefined,
            metaTitle: isArg ? argPreview?.previewUrl : ql.subtitle ?? undefined,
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
            title,
            chunks: splitHighlight(title, highlightQuery),
            meta: t('result.applicationLabel'),
            metaTitle: item.application.path,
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
    <div class="no-results-title">{t('result.noResults')}</div>
    <div class="no-results-hint">{t('result.noResultsHint')}</div>
  </div>
{:else}
  <div role="listbox" aria-label={t('result.listLabel')}>
    {#each rowsBySection as { section, rows } (section.id)}
      <SectionHeader title={sectionLabel(section)} />
      {#each rows as row (row.item.id)}
        <ResultRow
          selected={row.index === selectedIndex}
          option
          marked={row.item.type === 'clipboard' && markedIds.includes(row.item.clip.id)}
          icon={row.icon}
          thumb={row.thumb}
          thumbContain={row.thumbContain}
          title={row.title}
          chunks={row.chunks}
          {twoLine}
          meta={row.meta}
          metaTitle={row.metaTitle}
          chip={row.chip}
          right={row.right}
          onclick={() => onactivate(row.index)}
          onmouseenter={() => onhover(row.index)}
          onthumbfail={row.thumbFail}
        />
      {/each}
    {/each}
  </div>
{/if}

<style>
  .no-results {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 4px;
    height: 72px;
    color: var(--fg-subtle);
  }

  .no-results-title {
    font-size: 13px;
    color: var(--fg-muted);
  }

  .no-results-hint {
    font-size: 11px;
  }
</style>
