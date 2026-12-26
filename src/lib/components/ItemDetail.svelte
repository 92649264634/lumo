<script lang="ts">
  import { relativeTime } from '../format';
  import { formatAccelerator } from '../hotkey';
  import { clipDisplayTitle } from '../search';
  import { t } from '../i18n/index.svelte.js';
  import type { ResultItem } from '../types';

  let {
    item,
    argPreview = null,
    height = 80,
  }: {
    item: ResultItem;
    argPreview?: { quicklinkId: string; arg: string; previewUrl: string } | null;
    height?: number;
  } = $props();

  const applicationView = $derived.by(() => {
    if (item.type !== 'application') return null;
    return {
      app: item.application,
      kindLabel: t('quicklink.kind.app'),
    };
  });

  const clipView = $derived.by(() => {
    if (item.type !== 'clipboard') return null;
    const clip = item.clip;
    const chars =
      clip.kind === 'text' && clip.text ? Array.from(clip.text).length : null;
    return {
      clip,
      chars,
      time: relativeTime(clip.createdAt),
      kindLabel: clip.kind === 'image' ? t('clipboardFilter.image') : t('clipboardFilter.text'),
    };
  });

  const snippetView = $derived.by(() => {
    if (item.type !== 'snippet') return null;
    const sn = item.snippet;
    return {
      sn,
      chars: Array.from(sn.content).length,
    };
  });

  const quicklinkView = $derived.by(() => {
    if (item.type !== 'quicklink') return null;
    const ql = item.quicklink;
    const fromArgInfo = argPreview?.quicklinkId === ql.id ? argPreview : null;
    const arg = fromArgInfo?.arg ?? item.arg ?? null;
    let target = ql.target;
    if (fromArgInfo?.previewUrl) {
      target = fromArgInfo.previewUrl;
    } else if (arg && (ql.kind === 'search' || ql.kind === 'link')) {
      const encoded = encodeURIComponent(arg);
      target = ql.target
        .replaceAll('{query}', encoded)
        .replaceAll('{clipboard}', encodeURIComponent(t('detail.clipboardPlaceholder')));
    }
    return {
      ql,
      target,
      kindLabel: t(`quicklink.kind.${ql.kind}`),
      hotkey: ql.hotkey ? formatAccelerator(ql.hotkey) : null,
    };
  });
</script>

<div
  class={['detail', applicationView && 'compact']}
  style:--detail-height={`${height}px`}
  role="region"
  aria-label={t('detail.title')}
>
  {#if applicationView}
    <div class="detail-compact">
      <span class="detail-chip">{applicationView.kindLabel}</span>
      <span class="detail-path">{applicationView.app.path}</span>
    </div>
  {:else if clipView}
    <div class="detail-head">
      <span class="detail-chip">{clipView.kindLabel}</span>
      {#if clipView.clip.sourceApp}
        <span class="detail-chip truncate">
          {t('detail.fromApp', { app: clipView.clip.sourceApp })}
        </span>
      {/if}
      {#if clipView.clip.pinned}
        <span class="detail-chip accent">{t('detail.pinned')}</span>
      {/if}
      {#if clipView.chars !== null}
        <span class="detail-chip">{t('detail.chars', { count: clipView.chars })}</span>
      {/if}
      <span class="detail-spacer"></span>
      <span class="detail-time">{clipView.time}</span>
    </div>
    <div class="detail-body">
      {#if clipView.clip.kind === 'image'}
        {#if clipView.clip.thumbDataUrl}
          <img class="detail-image" src={clipView.clip.thumbDataUrl} alt="" draggable="false" />
        {/if}
        <span class="detail-image-label">{clipDisplayTitle(clipView.clip)}</span>
      {:else}
        <pre class="detail-excerpt">{clipView.clip.text ?? ''}</pre>
      {/if}
    </div>
  {:else if snippetView}
    <div class="detail-head">
      {#if snippetView.sn.keyword}
        <code class="detail-chip mono">{snippetView.sn.keyword}</code>
      {/if}
      <span class="detail-chip">{t('result.snippetLabel')}</span>
      <span class="detail-chip">{t('detail.chars', { count: snippetView.chars })}</span>
      <span class="detail-spacer"></span>
    </div>
    <div class="detail-body">
      <pre class="detail-excerpt">{snippetView.sn.content}</pre>
    </div>
  {:else if quicklinkView}
    <div class="detail-head">
      {#if quicklinkView.ql.alias}
        <code class="detail-chip mono">{quicklinkView.ql.alias}</code>
      {/if}
      <span class="detail-chip">{quicklinkView.kindLabel}</span>
      {#if quicklinkView.ql.isFallback}
        <span class="detail-chip accent">{t('quicklink.fallbackBadge')}</span>
      {/if}
      {#if quicklinkView.hotkey}
        <span class="detail-chip">{t('detail.hotkey', { hotkey: quicklinkView.hotkey })}</span>
      {/if}
      <span class="detail-spacer"></span>
      {#if quicklinkView.ql.subtitle}
        <span class="detail-subtitle truncate">{quicklinkView.ql.subtitle}</span>
      {/if}
    </div>
    <div class="detail-body">
      <code class="detail-target">{quicklinkView.target}</code>
    </div>
  {/if}
</div>

<style>
  .detail {
    position: relative;
    display: flex;
    flex: none;
    flex-direction: column;
    gap: 7px;
    height: var(--detail-height, 80px);
    padding: 10px 18px 11px;
    border-top: 1px solid var(--separator);
    background: linear-gradient(180deg, color-mix(in srgb, var(--fg) 2.5%, transparent), transparent);
    overflow: hidden;
  }

  .detail::before {
    content: '';
    position: absolute;
    top: -1px;
    left: 18px;
    right: 18px;
    height: 1px;
    background: linear-gradient(
      90deg,
      var(--accent),
      color-mix(in srgb, var(--accent) 20%, transparent) 32%,
      transparent
    );
    opacity: 0.6;
    pointer-events: none;
  }

  .detail.compact {
    justify-content: center;
    padding-top: 0;
    padding-bottom: 0;
  }

  .detail-compact {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }

  .detail-path {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-family: var(--font-mono);
    font-size: 11.5px;
    color: var(--fg-muted);
  }

  .detail-head {
    display: flex;
    align-items: center;
    gap: 6px;
    height: 18px;
    min-width: 0;
    overflow: hidden;
  }

  .detail-chip {
    flex: none;
    padding: 1px 7px;
    border-radius: 6px;
    background: var(--chip-bg);
    color: var(--fg-muted);
    font-size: 10.5px;
    font-weight: 500;
    line-height: 15px;
    white-space: nowrap;
  }

  .detail-chip.mono {
    background: var(--accent-soft);
    color: color-mix(in srgb, var(--accent) 70%, var(--fg));
    font-family: var(--font-mono);
  }

  .detail-chip.accent {
    background: var(--accent-soft);
    color: color-mix(in srgb, var(--accent) 70%, var(--fg));
    font-weight: 600;
  }

  .detail-chip.truncate,
  .detail-subtitle.truncate {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .detail-subtitle {
    flex: 0 1 auto;
    font-size: 11px;
    color: var(--fg-subtle);
    white-space: nowrap;
  }

  .detail-spacer {
    flex: 1;
  }

  .detail-time {
    flex: none;
    font-size: 10.5px;
    color: var(--fg-subtle);
    font-variant-numeric: tabular-nums;
  }

  .detail-body {
    display: flex;
    align-items: flex-start;
    gap: 10px;
    flex: 1;
    min-height: 0;
    overflow: hidden;
  }

  .detail-image {
    flex: none;
    width: 58px;
    height: 58px;
    border: 1px solid var(--line-soft);
    border-radius: 10px;
    object-fit: cover;
  }

  .detail-image-label {
    padding-top: 2px;
    font-size: 12px;
    color: var(--fg-muted);
  }

  .detail-excerpt,
  .detail-target {
    margin: 0;
    width: 100%;
    padding-left: 10px;
    border-left: 2px solid color-mix(in srgb, var(--accent) 45%, transparent);
    overflow: hidden;
    display: -webkit-box;
    line-clamp: 2;
    -webkit-line-clamp: 2;
    -webkit-box-orient: vertical;
    white-space: pre-wrap;
    word-break: break-word;
    font-family: var(--font-mono);
    font-size: 11.5px;
    line-height: 1.5;
    color: var(--fg-muted);
  }
</style>
