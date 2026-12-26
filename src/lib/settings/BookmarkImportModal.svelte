<script lang="ts">
  import Modal from '../components/settings/Modal.svelte';
  import Button from '../components/settings/Button.svelte';
  import TextField from '../components/settings/TextField.svelte';
  import Icon from '../components/Icon.svelte';
  import { api, errorText } from '../services/ipc';
  import { showSettingsToast } from './toast.svelte.js';
  import { readCachedOpenWith } from './quicklinkMeta';
  import { logFrontend } from '../services/frontendLog';
  import { t } from '../i18n/index.svelte.js';
  import type {
    BookmarkImportItem,
    BookmarkImportPreview,
    BookmarkSource,
    QuicklinkImportReport,
  } from '../bindings';

  let {
    sources,
    onclose,
    onimported,
  }: {
    sources: BookmarkSource[];
    onclose: () => void;
    onimported: (report: QuicklinkImportReport) => Promise<void> | void;
  } = $props();

  interface FolderNode {
    key: string;
    name: string;
    folders: FolderNode[];
    bookmarks: BookmarkImportItem[];
    selectableIds: string[];
    total: number;
  }

  type Row =
    | { type: 'folder'; key: string; node: FolderNode; depth: number; expanded: boolean }
    | {
        type: 'bookmark';
        key: string;
        item: BookmarkImportItem;
        depth: number;
        folderLabel: string;
      };

  const HTML_LOADING_KEY = '__html__';

  function buildTree(bookmarks: BookmarkImportItem[]): FolderNode {
    const root: FolderNode = {
      key: '',
      name: '',
      folders: [],
      bookmarks: [],
      selectableIds: [],
      total: 0,
    };
    const folders = new Map<string, FolderNode>([['', root]]);
    for (const bookmark of bookmarks) {
      let node = root;
      const path: string[] = [];
      for (const segment of bookmark.folderPath) {
        path.push(segment);
        const key = path.join('\u0000');
        let child = folders.get(key);
        if (!child) {
          child = {
            key,
            name: segment,
            folders: [],
            bookmarks: [],
            selectableIds: [],
            total: 0,
          };
          folders.set(key, child);
          node.folders.push(child);
        }
        node = child;
      }
      node.bookmarks.push(bookmark);
    }
    const collect = (node: FolderNode): string[] => {
      const ids = node.bookmarks.filter((bookmark) => !bookmark.exists).map((bookmark) => bookmark.id);
      let total = node.bookmarks.length;
      for (const child of node.folders) {
        ids.push(...collect(child));
        total += child.total;
      }
      node.selectableIds = ids;
      node.total = total;
      return ids;
    };
    collect(root);
    return root;
  }

  function browserBadge(browser: string): string {
    const words = browser.trim().split(/\s+/);
    return (words[words.length - 1] ?? browser).slice(0, 1).toUpperCase();
  }

  let preview = $state<BookmarkImportPreview | null>(null);
  let sourceLabel = $state('');
  let sourcePath = $state<string | null>(null);
  let loadingKey = $state<string | null>(null);
  let selected = $state<Record<string, boolean>>({});
  let collapsed = $state<Record<string, boolean>>({});
  let query = $state('');
  let busy = $state(false);

  const tree = $derived(preview ? buildTree(preview.bookmarks) : null);
  const selectableBookmarks = $derived(preview ? preview.bookmarks.filter((bookmark) => !bookmark.exists) : []);
  const selectedItems = $derived(selectableBookmarks.filter((bookmark) => selected[bookmark.id]));
  const selectedCount = $derived(selectedItems.length);
  const existingCount = $derived(preview ? preview.bookmarks.length - selectableBookmarks.length : 0);

  const rows = $derived.by<Row[]>(() => {
    if (!preview || !tree) return [];
    const q = query.trim().toLowerCase();
    if (q) {
      const matched: Row[] = [];
      for (const bookmark of preview.bookmarks) {
        if (matchesQuery(bookmark, q)) {
          matched.push({
            type: 'bookmark',
            key: bookmark.id,
            item: bookmark,
            depth: 0,
            folderLabel: bookmark.folderPath.join(' / '),
          });
        }
      }
      return matched;
    }
    const out: Row[] = [];
    const walk = (node: FolderNode, depth: number) => {
      for (const child of node.folders) {
        const expanded = !collapsed[child.key];
        out.push({ type: 'folder', key: child.key, node: child, depth, expanded });
        if (expanded) walk(child, depth + 1);
      }
      for (const bookmark of node.bookmarks) {
        out.push({ type: 'bookmark', key: bookmark.id, item: bookmark, depth, folderLabel: '' });
      }
    };
    walk(tree, 0);
    return out;
  });

  function matchesQuery(bookmark: BookmarkImportItem, q: string): boolean {
    return `${bookmark.title}\n${bookmark.url}\n${bookmark.folderPath.join(' / ')}`
      .toLowerCase()
      .includes(q);
  }

  function folderSelectedCount(node: FolderNode): number {
    let count = 0;
    for (const id of node.selectableIds) {
      if (selected[id]) count += 1;
    }
    return count;
  }

  function folderState(node: FolderNode): 'none' | 'some' | 'all' {
    const count = folderSelectedCount(node);
    if (count === 0) return 'none';
    return count === node.selectableIds.length ? 'all' : 'some';
  }

  function applyPreview(next: BookmarkImportPreview, label: string, path: string | null) {
    selected = {};
    collapsed = {};
    query = '';
    sourceLabel = label;
    sourcePath = path;
    preview = next;
  }

  async function openSource(source: BookmarkSource) {
    if (busy || loadingKey) return;
    loadingKey = source.path;
    try {
      const result = await api.quicklinkPreviewBookmarksSource(source.path);
      applyPreview(result, `${source.browser} · ${source.profile}`, source.path);
    } catch (err) {
      const detail = errorText(err);
      showSettingsToast(detail, 'error');
      logFrontend('warn', `bookmark source preview failed: ${detail}`);
    } finally {
      loadingKey = null;
    }
  }

  async function pickHtmlFile() {
    if (busy || loadingKey) return;
    loadingKey = HTML_LOADING_KEY;
    try {
      const result = await api.quicklinkPickBookmarksFile();
      if (result) {
        applyPreview(result, t('quicklink.bookmarksHtmlSource'), null);
      }
    } catch (err) {
      const detail = errorText(err);
      showSettingsToast(detail, 'error');
      logFrontend('warn', `bookmark html pick failed: ${detail}`);
    } finally {
      loadingKey = null;
    }
  }

  function backToSources() {
    if (busy) return;
    preview = null;
    sourceLabel = '';
    sourcePath = null;
    selected = {};
    collapsed = {};
    query = '';
  }

  function toggleBookmark(item: BookmarkImportItem) {
    if (busy || item.exists) return;
    const next = { ...selected };
    if (next[item.id]) delete next[item.id];
    else next[item.id] = true;
    selected = next;
  }

  function toggleFolder(node: FolderNode) {
    if (busy || node.selectableIds.length === 0) return;
    const select = folderState(node) !== 'all';
    const next = { ...selected };
    for (const id of node.selectableIds) {
      if (select) next[id] = true;
      else delete next[id];
    }
    selected = next;
  }

  function toggleCollapse(key: string) {
    collapsed = { ...collapsed, [key]: !collapsed[key] };
  }

  function selectAll() {
    if (busy) return;
    const q = query.trim().toLowerCase();
    const next = { ...selected };
    for (const bookmark of selectableBookmarks) {
      if (!q || matchesQuery(bookmark, q)) next[bookmark.id] = true;
    }
    selected = next;
  }

  function clearSelection() {
    if (busy) return;
    selected = {};
  }

  function close() {
    if (!busy && !loadingKey) onclose();
  }

  async function confirmImport() {
    if (busy || selectedItems.length === 0) return;
    busy = true;
    try {
      const report = await api.quicklinkImportBookmarks(
        selectedItems.map(({ title, url }) => ({ title, url })),
        readCachedOpenWith() || null,
        sourcePath,
      );
      await onimported(report);
    } catch (err) {
      const detail = errorText(err);
      showSettingsToast(detail, 'error');
      logFrontend('error', `bookmark import failed: ${detail}`);
    } finally {
      busy = false;
    }
  }
</script>

{#snippet checkMark(state: 'none' | 'some' | 'all')}
  <span
    class={['bm-check', state === 'all' && 'checked', state === 'some' && 'mixed']}
    aria-hidden="true"
  >
    {#if state === 'all'}
      <svg viewBox="0 0 12 12" width="10" height="10" aria-hidden="true">
        <path
          d="m2.6 6.2 2.2 2.2 4.6-4.7"
          fill="none"
          stroke="currentColor"
          stroke-width="1.8"
          stroke-linecap="round"
          stroke-linejoin="round"
        />
      </svg>
    {:else if state === 'some'}
      <span class="bm-dash"></span>
    {/if}
  </span>
{/snippet}

{#if !preview}
  <Modal title={t('quicklink.importBookmarksTitle')} width="620px" onclose={close}>
    <p class="bm-intro">{t('quicklink.bookmarksSourcesDesc')}</p>
    {#if sources.length === 0}
      <div class="bm-empty-box">{t('quicklink.bookmarksSourcesEmpty')}</div>
    {:else}
      <div class="bm-list bm-sources">
        {#each sources as source (source.path)}
          <button
            type="button"
            class="bm-source"
            disabled={busy || loadingKey !== null}
            onclick={() => void openSource(source)}
          >
            <span class="bm-source-badge" aria-hidden="true">{browserBadge(source.browser)}</span>
            <span class="bm-source-text">
              <span class="bm-source-name">{source.browser}</span>
              <span class="bm-source-profile">{source.profile}</span>
            </span>
            <span class="bm-source-count">
              {loadingKey === source.path
                ? t('quicklink.bookmarksLoading')
                : t('quicklink.bookmarksCount', { count: source.count })}
            </span>
            {#if loadingKey !== source.path}
              <svg class="bm-source-arrow" viewBox="0 0 12 12" width="11" height="11" aria-hidden="true">
                <path
                  d="m4.2 2.5 3.5 3.5-3.5 3.5"
                  fill="none"
                  stroke="currentColor"
                  stroke-width="1.5"
                  stroke-linecap="round"
                  stroke-linejoin="round"
                />
              </svg>
            {/if}
          </button>
        {/each}
      </div>
    {/if}
    <div class="bm-html-entry">
      <button
        type="button"
        class="bm-html-button"
        disabled={busy || loadingKey !== null}
        onclick={() => void pickHtmlFile()}
      >
        <Icon name="globe" size={13} />
        <span>
          {loadingKey === HTML_LOADING_KEY
            ? t('quicklink.bookmarksLoading')
            : t('quicklink.bookmarksFromHtml')}
        </span>
      </button>
      <span class="bm-html-hint">{t('quicklink.bookmarksFromHtmlHint')}</span>
    </div>
    {#snippet footer()}
      <Button onclick={close} disabled={busy || loadingKey !== null}>{t('common.cancel')}</Button>
    {/snippet}
  </Modal>
{:else}
  <Modal title={t('quicklink.importBookmarksTitle')} width="620px" onclose={close}>
    <div class="bm-source-bar">
      <button type="button" class="bm-back" disabled={busy} onclick={backToSources}>
        <svg viewBox="0 0 12 12" width="11" height="11" aria-hidden="true">
          <path
            d="m7.8 2.5-3.5 3.5 3.5 3.5"
            fill="none"
            stroke="currentColor"
            stroke-width="1.5"
            stroke-linecap="round"
            stroke-linejoin="round"
          />
        </svg>
        <span>{t('quicklink.bookmarksBack')}</span>
      </button>
      <span class="bm-source-chip">{sourceLabel}</span>
    </div>

    <div class="bm-top">
      <div class="bm-summary">
        <span class="bm-selected">
          {t('quicklink.bookmarksSelected', {
            selected: selectedCount,
            total: preview.bookmarks.length,
          })}
        </span>
        {#if existingCount > 0}
          <span class="bm-tag">
            {t('quicklink.bookmarksExistingCount', { count: existingCount })}
          </span>
        {/if}
        {#if preview.ignored > 0}
          <span class="bm-muted">{t('quicklink.bookmarksIgnored', { count: preview.ignored })}</span>
        {/if}
      </div>
      <div class="bm-toolbar">
        <div class="bm-search">
          <TextField
            bind:value={query}
            ariaLabel={t('quicklink.bookmarksSearch')}
            placeholder={t('quicklink.bookmarksSearch')}
            disabled={busy}
          />
        </div>
        <div class="bm-actions">
          <Button size="sm" onclick={selectAll} disabled={busy || selectableBookmarks.length === 0}>
            {t('quicklink.bookmarksSelectAll')}
          </Button>
          <Button size="sm" onclick={clearSelection} disabled={busy || selectedCount === 0}>
            {t('quicklink.bookmarksClear')}
          </Button>
        </div>
      </div>
    </div>

    <div class="bm-list">
      {#if rows.length === 0}
        <div class="bm-empty">{t('quicklink.bookmarksEmpty')}</div>
      {:else}
        {#each rows as row (row.key)}
          {#if row.type === 'folder'}
            <div class="bm-row bm-folder" style={`--depth:${row.depth}`}>
              <button
                type="button"
                class="bm-check-button"
                role="checkbox"
                aria-checked={folderState(row.node) === 'all'
                  ? 'true'
                  : folderState(row.node) === 'some'
                    ? 'mixed'
                    : 'false'}
                aria-label={row.node.name}
                disabled={busy || row.node.selectableIds.length === 0}
                onclick={() => toggleFolder(row.node)}
              >
                {@render checkMark(folderState(row.node))}
              </button>
              <button
                type="button"
                class="bm-folder-toggle"
                aria-expanded={row.expanded}
                onclick={() => toggleCollapse(row.key)}
              >
                <svg
                  class={['bm-chevron', row.expanded && 'open']}
                  viewBox="0 0 12 12"
                  width="10"
                  height="10"
                  aria-hidden="true"
                >
                  <path
                    d="m4.2 2.5 3.5 3.5-3.5 3.5"
                    fill="none"
                    stroke="currentColor"
                    stroke-width="1.5"
                    stroke-linecap="round"
                    stroke-linejoin="round"
                  />
                </svg>
                <span class="bm-folder-icon"><Icon name="folder" size={14} /></span>
                <span class="bm-folder-name">{row.node.name}</span>
              </button>
              <span class="bm-folder-count">
                {folderSelectedCount(row.node) > 0
                  ? `${folderSelectedCount(row.node)}/${row.node.total}`
                  : row.node.total}
              </span>
            </div>
          {:else}
            <button
              type="button"
              role="checkbox"
              aria-checked={selected[row.item.id] ? 'true' : 'false'}
              class={[
                'bm-row',
                'bm-bookmark',
                row.item.exists && 'existing',
                selected[row.item.id] && 'selected',
              ]}
              style={`--depth:${row.depth}`}
              title={row.item.url}
              disabled={busy || row.item.exists}
              onclick={() => toggleBookmark(row.item)}
            >
              {@render checkMark(selected[row.item.id] ? 'all' : 'none')}
              <span class="bm-link-icon"><Icon name="globe" size={13} /></span>
              <span class="bm-text">
                <span class="bm-title">{row.item.title}</span>
                <span class="bm-url">
                  {row.folderLabel ? `${row.folderLabel} · ` : ''}{row.item.url}
                </span>
              </span>
              {#if row.item.exists}
                <span class="bm-tag">{t('quicklink.bookmarksExisting')}</span>
              {/if}
            </button>
          {/if}
        {/each}
      {/if}
    </div>

    {#snippet footer()}
      <Button onclick={close} disabled={busy}>{t('common.cancel')}</Button>
      <Button
        variant="primary"
        onclick={() => void confirmImport()}
        disabled={busy || selectedCount === 0}
      >
        {busy
          ? t('quicklink.bookmarksImporting')
          : t('quicklink.bookmarksImportButton', { count: selectedCount })}
      </Button>
    {/snippet}
  </Modal>
{/if}

<style>
  .bm-intro {
    margin: 0;
    font-size: 12.5px;
    line-height: 1.55;
    color: var(--fg-muted);
  }

  .bm-sources {
    gap: 2px;
    max-height: 300px;
  }

  .bm-source {
    display: flex;
    align-items: center;
    gap: 10px;
    flex: none;
    width: 100%;
    min-height: 48px;
    padding: 6px 10px;
    border: none;
    border-radius: 9px;
    background: transparent;
    color: var(--fg);
    font: inherit;
    text-align: left;
    cursor: pointer;
    transition: background 0.12s ease;
  }

  .bm-source:hover:not(:disabled) {
    background: var(--hover-bg);
  }

  .bm-source:disabled {
    cursor: default;
    opacity: 0.72;
  }

  .bm-source-badge {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex: none;
    width: 28px;
    height: 28px;
    border-radius: 8px;
    background: var(--accent-soft);
    color: color-mix(in srgb, var(--accent) 72%, var(--fg));
    font-size: 13px;
    font-weight: 700;
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--accent) 18%, transparent);
  }

  .bm-source-text {
    display: flex;
    flex-direction: column;
    gap: 1px;
    flex: 1;
    min-width: 0;
  }

  .bm-source-name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 13px;
    font-weight: 600;
  }

  .bm-source-profile {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 11.5px;
    color: var(--fg-subtle);
  }

  .bm-source-count {
    flex: none;
    font-size: 11.5px;
    color: var(--fg-muted);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  .bm-source-arrow {
    flex: none;
    color: var(--fg-subtle);
  }

  .bm-html-entry {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 4px;
    padding-top: 2px;
  }

  .bm-html-button {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 0;
    border: none;
    background: transparent;
    color: var(--accent);
    font: inherit;
    font-size: 12px;
    font-weight: 550;
    cursor: pointer;
  }

  .bm-html-button:hover:not(:disabled) {
    text-decoration: underline;
  }

  .bm-html-button:disabled {
    opacity: 0.5;
    cursor: default;
  }

  .bm-html-hint {
    font-size: 11px;
    line-height: 1.45;
    color: var(--fg-subtle);
  }

  .bm-empty-box {
    padding: 34px 14px;
    border: 1px dashed var(--line-soft);
    border-radius: 12px;
    background: var(--surface-soft);
    text-align: center;
    font-size: 12.5px;
    color: var(--fg-subtle);
  }

  .bm-source-bar {
    display: flex;
    align-items: center;
    gap: 10px;
    margin-top: -8px;
  }

  .bm-back {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    flex: none;
    margin-left: -4px;
    padding: 2px 4px;
    border: none;
    border-radius: 6px;
    background: transparent;
    color: var(--fg-muted);
    font: inherit;
    font-size: 12px;
    font-weight: 500;
    cursor: pointer;
    transition:
      background 0.12s ease,
      color 0.12s ease;
  }

  .bm-back:hover:not(:disabled) {
    background: var(--hover-bg);
    color: var(--fg);
  }

  .bm-back:disabled {
    opacity: 0.5;
    cursor: default;
  }

  .bm-source-chip {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 11.5px;
    color: var(--fg-subtle);
  }

  .bm-top {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .bm-summary {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    font-size: 12px;
    line-height: 1.5;
    color: var(--fg-muted);
  }

  .bm-selected {
    font-weight: 550;
    color: var(--fg);
  }

  .bm-muted {
    color: var(--fg-subtle);
  }

  .bm-tag {
    display: inline-flex;
    align-items: center;
    flex: none;
    padding: 1px 7px;
    border-radius: 999px;
    background: var(--chip-bg);
    color: var(--fg-subtle);
    font-size: 10.5px;
    line-height: 16px;
    white-space: nowrap;
  }

  .bm-toolbar {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .bm-search {
    flex: 1;
    min-width: 0;
  }

  .bm-actions {
    display: flex;
    flex: none;
    gap: 6px;
  }

  .bm-list {
    display: flex;
    flex-direction: column;
    min-height: 120px;
    max-height: 360px;
    overflow-y: auto;
    padding: 4px;
    border: 1px solid var(--line-soft);
    border-radius: 12px;
    background: var(--surface-soft);
    box-shadow: inset 0 1px 0 var(--card-highlight);
  }

  .bm-row {
    display: flex;
    align-items: center;
    gap: 8px;
    flex: none;
    width: 100%;
    min-height: 32px;
    padding: 3px 8px 3px calc(8px + var(--depth, 0) * 16px);
    border: none;
    border-radius: 8px;
    background: transparent;
    color: var(--fg);
    font: inherit;
    text-align: left;
    cursor: pointer;
    transition:
      background 0.12s ease,
      box-shadow 0.12s ease;
  }

  .bm-row:hover:not(:disabled) {
    background: var(--hover-bg);
  }

  .bm-folder {
    cursor: default;
  }

  .bm-folder:hover {
    background: transparent;
  }

  .bm-check-button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex: none;
    padding: 0;
    border: none;
    background: transparent;
    cursor: pointer;
  }

  .bm-check-button:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }

  .bm-check {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex: none;
    box-sizing: border-box;
    width: 16px;
    height: 16px;
    border: 1.5px solid var(--field-border);
    border-radius: 5px;
    background: var(--field-bg);
    color: var(--accent-text);
    transition:
      background 0.12s ease,
      border-color 0.12s ease,
      box-shadow 0.12s ease;
  }

  .bm-check.checked,
  .bm-check.mixed {
    border-color: var(--accent);
    background: var(--accent);
    box-shadow: 0 2px 6px -3px var(--accent-glow);
  }

  .bm-dash {
    width: 8px;
    height: 1.8px;
    border-radius: 1px;
    background: currentColor;
  }

  .bm-folder-toggle {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    flex: 1;
    min-width: 0;
    padding: 0;
    border: none;
    background: transparent;
    color: inherit;
    font: inherit;
    font-size: 12.5px;
    font-weight: 600;
    text-align: left;
    cursor: pointer;
  }

  .bm-chevron {
    flex: none;
    color: var(--fg-subtle);
    transition: transform 0.14s ease;
  }

  .bm-chevron.open {
    transform: rotate(90deg);
  }

  .bm-folder-icon {
    display: inline-flex;
    flex: none;
    color: var(--fg-muted);
  }

  .bm-folder-name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .bm-folder-count {
    flex: none;
    font-size: 11px;
    color: var(--fg-subtle);
    font-variant-numeric: tabular-nums;
  }

  .bm-bookmark {
    min-height: 44px;
  }

  .bm-bookmark.selected {
    background: color-mix(in srgb, var(--accent) 12%, transparent);
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--accent) 22%, transparent);
  }

  .bm-bookmark.selected:hover:not(:disabled) {
    background: color-mix(in srgb, var(--accent) 15%, transparent);
  }

  .bm-bookmark.existing {
    cursor: default;
  }

  .bm-bookmark.existing .bm-title,
  .bm-bookmark.existing .bm-url {
    color: var(--fg-subtle);
  }

  .bm-bookmark.existing .bm-check {
    opacity: 0.45;
  }

  .bm-bookmark.existing .bm-link-icon {
    opacity: 0.6;
  }

  .bm-link-icon {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex: none;
    width: 22px;
    height: 22px;
    border-radius: 6px;
    background: color-mix(in srgb, var(--fg) 6%, transparent);
    color: var(--fg-subtle);
    box-shadow: inset 0 0 0 1px var(--line-soft);
  }

  .bm-text {
    display: flex;
    flex-direction: column;
    gap: 1px;
    flex: 1;
    min-width: 0;
  }

  .bm-title {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 12.5px;
    font-weight: 500;
    line-height: 1.4;
    color: var(--fg);
  }

  .bm-url {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-family: var(--font-mono);
    font-size: 10.5px;
    line-height: 1.35;
    color: var(--fg-subtle);
  }

  .bm-empty {
    padding: 40px 12px;
    text-align: center;
    font-size: 12.5px;
    color: var(--fg-subtle);
  }
</style>
