<script lang="ts">
  import ResultRow from './ResultRow.svelte';
  import SectionHeader from './SectionHeader.svelte';
  import { itemTitle } from '../search';
  import { relativeTime } from '../format';
  import { t } from '../i18n/index.svelte.js';
  import type { IconName, ResultItem, ResultSection } from '../types';

  let {
    sections,
    selectedIndex,
    onhover,
    onactivate,
    argPreview = null,
    markedIds = [],
  }: {
    sections: ResultSection[];
    selectedIndex: number;
    onhover: (index: number) => void;
    onactivate: (index: number) => void;
    argPreview?: { quicklinkId: string; arg: string; previewUrl: string } | null;
    markedIds?: number[];
  } = $props();

  interface RowView {
    index: number;
    item: ResultItem;
    icon: IconName;
    thumb?: string | null;
    title: string;
    meta?: string;
    chip?: string;
    right?: string;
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
          return {
            index,
            item,
            icon: quicklinkIcon(ql.kind),
            title: isArg && argPreview?.arg ? `${ql.title}：${argPreview.arg}` : ql.title,
            chip: ql.keyword,
            meta: isArg ? argPreview?.previewUrl : undefined,
          };
        }
        const clip = item.clip;
        const time = relativeTime(clip.createdAt);
        return {
          index,
          item,
          icon: clip.kind === 'image' ? 'image' : 'clipboard',
          thumb: clip.kind === 'image' ? clip.thumbDataUrl : null,
          title: itemTitle(item),
          meta: clip.sourceApp ?? undefined,
          right: clip.pinned ? t('result.pinnedPrefix', { time }) : time,
        };
      });
      return { section, rows };
    });
  });
</script>

{#if sections.length === 0}
  <div class="no-results">
    <div class="no-results-title">{t('result.noResults')}</div>
    <div class="no-results-hint">{t('result.noResultsHint')}</div>
  </div>
{:else}
  {#each rowsBySection as { section, rows } (section.id)}
    <SectionHeader title={section.title} />
    {#each rows as row (row.item.id)}
      <ResultRow
        selected={row.index === selectedIndex}
        marked={row.item.type === 'clipboard' && markedIds.includes(row.item.clip.id)}
        icon={row.icon}
        thumb={row.thumb}
        title={row.title}
        meta={row.meta}
        chip={row.chip}
        right={row.right}
        onclick={() => onactivate(row.index)}
        onmouseenter={() => onhover(row.index)}
      />
    {/each}
  {/each}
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
