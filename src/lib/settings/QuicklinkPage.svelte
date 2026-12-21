<script lang="ts">
  import { onMount } from 'svelte';
  import { api, errorText } from '../services/ipc';
  import Icon from '../components/Icon.svelte';
  import type { Quicklink, QuicklinkInput, QuicklinkKind } from '../bindings';
  import type { IconName } from '../types';

  const KIND_ORDER: QuicklinkKind[] = ['search', 'link', 'app', 'file', 'command'];

  const KIND_META: Record<
    QuicklinkKind,
    { label: string; icon: IconName; hint: string; placeholder: string }
  > = {
    search: {
      label: '搜索',
      icon: 'search',
      hint: '关键词 + 空格 + 参数触发；目标为 URL 模板，必须包含 {query}，也可用 {clipboard}',
      placeholder: 'https://github.com/search?q={query}',
    },
    link: {
      label: '链接',
      icon: 'globe',
      hint: '直接打开固定网址',
      placeholder: 'https://github.com',
    },
    app: {
      label: '应用',
      icon: 'app',
      hint: '打开应用：macOS 应用路径或 Windows 可执行文件路径',
      placeholder: '/Applications/Visual Studio Code.app',
    },
    file: {
      label: '文件 / 目录',
      icon: 'folder',
      hint: '打开文件或目录，支持 ~ 开头路径',
      placeholder: '~/Documents/Notes',
    },
    command: {
      label: '命令',
      icon: 'terminal',
      hint: '执行 shell 命令，可用 {query} 传入参数（自动加引号）',
      placeholder: 'echo {query}',
    },
  };

  let quicklinks = $state<Quicklink[]>([]);
  let loading = $state(true);
  let loadError = $state<string | null>(null);

  let notice = $state<string | null>(null);
  let transferBusy = $state(false);

  let modalOpen = $state(false);
  let editingId = $state<string | null>(null);
  let formKeyword = $state('');
  let formTitle = $state('');
  let formSubtitle = $state('');
  let formKind = $state<QuicklinkKind>('search');
  let formTarget = $state('');
  let formError = $state<string | null>(null);
  let saving = $state(false);

  async function load() {
    loading = true;
    loadError = null;
    try {
      quicklinks = await api.quicklinkList();
    } catch (err) {
      loadError = errorText(err);
    } finally {
      loading = false;
    }
  }

  onMount(() => {
    void load();
  });

  function openCreate() {
    editingId = null;
    formKeyword = '';
    formTitle = '';
    formSubtitle = '';
    formKind = 'search';
    formTarget = '';
    formError = null;
    modalOpen = true;
  }

  function openEdit(quicklink: Quicklink) {
    editingId = quicklink.id;
    formKeyword = quicklink.keyword;
    formTitle = quicklink.title;
    formSubtitle = quicklink.subtitle ?? '';
    formKind = quicklink.kind;
    formTarget = quicklink.target;
    formError = null;
    modalOpen = true;
  }

  function closeModal() {
    if (saving) return;
    modalOpen = false;
    formError = null;
  }

  async function save() {
    if (saving) return;
    saving = true;
    formError = null;
    const input: QuicklinkInput = {
      keyword: formKeyword,
      title: formTitle,
      subtitle: formSubtitle.trim() || null,
      kind: formKind,
      target: formTarget,
    };
    try {
      if (editingId) {
        await api.quicklinkUpdate(editingId, input);
      } else {
        await api.quicklinkCreate(input);
      }
      modalOpen = false;
      await load();
    } catch (err) {
      formError = errorText(err);
    } finally {
      saving = false;
    }
  }

  async function exportFile() {
    if (transferBusy) return;
    transferBusy = true;
    notice = null;
    try {
      const path = await api.quicklinkExportFile();
      if (path) notice = `已导出到：${path}`;
    } catch (err) {
      loadError = errorText(err);
    } finally {
      transferBusy = false;
    }
  }

  async function importFile() {
    if (transferBusy) return;
    transferBusy = true;
    notice = null;
    try {
      const report = await api.quicklinkImportFile();
      if (report) {
        await load();
        notice = `导入完成：新增 ${report.imported} 条，跳过 ${report.skipped} 条${
          report.errors.length ? `（${report.errors.join('；')}）` : ''
        }`;
      }
    } catch (err) {
      loadError = errorText(err);
    } finally {
      transferBusy = false;
    }
  }

  async function remove(quicklink: Quicklink) {
    if (!window.confirm(`删除 Quicklink「${quicklink.title}」？`)) return;
    try {
      await api.quicklinkDelete(quicklink.id);
      await load();
    } catch (err) {
      loadError = errorText(err);
    }
  }
</script>

<div class="page">
  <header class="page-header">
    <div>
      <h1>Quicklink</h1>
      <p class="desc">关键词唤醒的链接、应用、文件与命令</p>
    </div>
    <div class="header-actions">
      <button type="button" class="btn" onclick={() => void exportFile()} disabled={transferBusy}>
        导出
      </button>
      <button type="button" class="btn" onclick={() => void importFile()} disabled={transferBusy}>
        导入
      </button>
      <button type="button" class="btn primary" onclick={openCreate}>新增 Quicklink</button>
    </div>
  </header>
  {#if notice}<div class="notice">{notice}</div>{/if}

  {#if loading}
    <div class="state">加载中…</div>
  {:else if loadError}
    <div class="state error">
      {loadError}
      <button type="button" class="btn" onclick={() => void load()}>重试</button>
    </div>
  {:else if quicklinks.length === 0}
    <div class="state">还没有 Quicklink，点击右上角新增</div>
  {:else}
    <div class="table">
      <div class="row head">
        <span>名称</span>
        <span>关键词</span>
        <span>类型</span>
        <span>目标</span>
        <span></span>
      </div>
      {#each quicklinks as quicklink (quicklink.id)}
        <div class="row">
          <span class="cell-title">
            <span class="kind-icon"><Icon name={KIND_META[quicklink.kind].icon} size={16} /></span>
            <span class="names">
              <span class="name">{quicklink.title}</span>
              {#if quicklink.subtitle}
                <span class="subtitle">{quicklink.subtitle}</span>
              {/if}
            </span>
          </span>
          <span><code class="chip">{quicklink.keyword}</code></span>
          <span class="muted">{KIND_META[quicklink.kind].label}</span>
          <span class="target" title={quicklink.target}>{quicklink.target}</span>
          <span class="actions">
            <button type="button" class="btn small" onclick={() => openEdit(quicklink)}>编辑</button>
            <button type="button" class="btn small danger" onclick={() => void remove(quicklink)}>删除</button>
          </span>
        </div>
      {/each}
    </div>
  {/if}
</div>

{#if modalOpen}
  <div
    class="overlay"
    role="presentation"
    onclick={(e) => {
      if (e.target === e.currentTarget) closeModal();
    }}
  >
    <div class="modal" role="dialog" aria-modal="true">
      <h2>{editingId ? '编辑 Quicklink' : '新增 Quicklink'}</h2>
      <label class="field">
        <span>关键词</span>
        <input bind:value={formKeyword} placeholder="如 gh" spellcheck="false" autocomplete="off" />
      </label>
      <label class="field">
        <span>名称</span>
        <input bind:value={formTitle} placeholder="如 GitHub 搜索" />
      </label>
      <label class="field">
        <span>类型</span>
        <select bind:value={formKind}>
          {#each KIND_ORDER as kind (kind)}
            <option value={kind}>{KIND_META[kind].label}</option>
          {/each}
        </select>
      </label>
      <label class="field">
        <span>目标</span>
        <input
          bind:value={formTarget}
          placeholder={KIND_META[formKind].placeholder}
          spellcheck="false"
          autocomplete="off"
        />
      </label>
      <p class="hint">{KIND_META[formKind].hint}</p>
      <label class="field">
        <span>说明（可选）</span>
        <input bind:value={formSubtitle} placeholder="显示在名称下方的简短说明" />
      </label>
      {#if formError}
        <div class="form-error">{formError}</div>
      {/if}
      <div class="modal-actions">
        <button type="button" class="btn" onclick={closeModal} disabled={saving}>取消</button>
        <button type="button" class="btn primary" onclick={() => void save()} disabled={saving}>
          {saving ? '保存中…' : '保存'}
        </button>
      </div>
    </div>
  </div>
{/if}

<style>
  .page {
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .header-actions {
    display: flex;
    gap: 8px;
    flex: none;
  }

  .notice {
    font-size: 12px;
    color: var(--fg-muted);
    overflow-wrap: anywhere;
  }

  .page-header {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 16px;
  }

  h1 {
    margin: 0;
    font-size: 17px;
    font-weight: 600;
  }

  .desc {
    margin: 4px 0 0;
    font-size: 12px;
    color: var(--fg-muted);
  }

  .btn {
    height: 28px;
    padding: 0 12px;
    border: 1px solid var(--kbd-border);
    border-radius: 6px;
    background: var(--chip-bg);
    color: var(--fg);
    font: inherit;
    font-size: 12px;
    cursor: default;
  }

  .btn:hover:not(:disabled) {
    background: var(--hover-bg);
  }

  .btn:disabled {
    opacity: 0.5;
  }

  .btn.primary {
    border-color: transparent;
    background: var(--accent);
    color: var(--accent-text);
    font-weight: 600;
  }

  .btn.small {
    height: 24px;
    padding: 0 8px;
    font-size: 11px;
  }

  .btn.danger {
    color: var(--accent-danger);
  }

  .state {
    padding: 32px 0;
    font-size: 13px;
    color: var(--fg-muted);
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .state.error,
  .form-error {
    color: var(--accent-danger);
  }

  .table {
    display: flex;
    flex-direction: column;
    border: 1px solid var(--line-soft);
    border-radius: 8px;
    overflow: hidden;
  }

  .row {
    display: grid;
    grid-template-columns: minmax(180px, 1.2fr) 100px 70px minmax(160px, 1.6fr) 110px;
    align-items: center;
    gap: 12px;
    min-height: 44px;
    padding: 6px 12px;
    border-top: 1px solid var(--chip-bg);
    font-size: 12px;
  }

  .row.head {
    border-top: none;
    min-height: 32px;
    background: var(--surface-soft);
    color: var(--fg-subtle);
    font-size: 11px;
  }

  .cell-title {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }

  .kind-icon {
    display: flex;
    flex: none;
    color: var(--fg-muted);
  }

  .names {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  .name {
    font-size: 13px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .subtitle {
    font-size: 11px;
    color: var(--fg-subtle);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .chip {
    padding: 1px 5px;
    border-radius: 4px;
    background: var(--chip-bg);
    color: var(--fg-muted);
    font-family: var(--font-mono);
    font-size: 11px;
  }

  .muted {
    color: var(--fg-muted);
  }

  .target {
    font-family: var(--font-mono);
    font-size: 11px;
    color: var(--fg-muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .actions {
    display: flex;
    justify-content: flex-end;
    gap: 6px;
  }

  .overlay {
    position: fixed;
    inset: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    background: rgba(0, 0, 0, 0.5);
  }

  .modal {
    display: flex;
    flex-direction: column;
    gap: 12px;
    width: 460px;
    max-width: calc(100vw - 48px);
    padding: 20px;
    border: 1px solid var(--hover-bg);
    border-radius: 10px;
    background: var(--bg-card);
    box-shadow: 0 24px 56px -12px rgba(0, 0, 0, 0.5);
  }

  .modal h2 {
    margin: 0 0 4px;
    font-size: 15px;
  }

  .field {
    display: flex;
    flex-direction: column;
    gap: 6px;
    font-size: 12px;
    color: var(--fg-muted);
  }

  .field input,
  .field select {
    height: 30px;
    padding: 0 8px;
    border: 1px solid rgba(255, 255, 255, 0.12);
    border-radius: 6px;
    background: var(--field-bg);
    color: var(--fg);
    font: inherit;
    font-size: 13px;
    outline: none;
  }

  .field input:focus,
  .field select:focus {
    border-color: var(--accent);
  }

  .hint {
    margin: -6px 0 0;
    font-size: 11px;
    color: var(--fg-subtle);
  }

  .form-error {
    font-size: 12px;
  }

  .modal-actions {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    margin-top: 4px;
  }
</style>
