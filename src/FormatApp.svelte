<script lang="ts">
  import { listen } from '@tauri-apps/api/event';
  import { onMount, tick, untrack } from 'svelte';
  import FormatTree from './FormatTree.svelte';
  import { api, errorText } from './lib/services/ipc';
  import { settingsStore } from './lib/stores/settingsStore.svelte.js';
  import { IS_MAC } from './lib/platform';
  import {
    buildTree,
    collectContainerIds,
    escapeSource,
    highlightJson,
    highlightYaml,
  } from './lib/formatText';
  import type { FormatToolKind, FormatConfig } from './lib/bindings';

  const DEFAULT_CONFIG: FormatConfig = {
    indent: '2',
    yamlIndent: '2',
    arrayLayout: 'multiline',
    sortKeys: false,
    repair: true,
    trailingNewline: false,
    yamlKeepComments: true,
    jsonView: 'text',
  };
  const TOAST_MS = 1800;

  let kind = $state<FormatToolKind>('json');
  let input = $state('');
  let lastOutput = $state('');
  let statusKind = $state<'ok' | 'warn' | 'err' | ''>('');
  let statusMsg = $state('就绪');
  let busy = $state(false);
  let ready = $state(false);
  let toast = $state<string | null>(null);
  let toastTimer: ReturnType<typeof setTimeout> | null = null;
  let collapsedPaths = $state<Set<string>>(new Set());
  let configOpen = $state(false);
  let configTrigger = $state<HTMLElement | null>(null);
  let closeConfigBtn = $state<HTMLButtonElement | null>(null);
  let configPanel = $state<HTMLDivElement | null>(null);
  let inputEl = $state<HTMLTextAreaElement | null>(null);
  let inputGutter = $state<HTMLDivElement | null>(null);
  let outputGutter = $state<HTMLDivElement | null>(null);

  const config = $derived(settingsStore.settings?.format ?? DEFAULT_CONFIG);
  const isJson = $derived(kind === 'json');
  const parsed = $derived.by(() => {
    if (!isJson || !lastOutput) return null;
    try {
      return JSON.parse(lastOutput);
    } catch {
      return null;
    }
  });
  const treeMode = $derived(
    isJson && config.jsonView === 'tree' && parsed !== null && parsed !== undefined,
  );
  const outputLines = $derived(
    isJson ? highlightJson(lastOutput) : highlightYaml(lastOutput),
  );
  const treeNodes = $derived(
    parsed !== null && parsed !== undefined ? buildTree(parsed) : [],
  );
  const configSummary = $derived.by(() => {
    const indentLabel = (value: string) => (value === 'tab' ? 'Tab' : `${value} 空格`);
    const arrLabel =
      config.arrayLayout === 'single'
        ? '单行'
        : config.arrayLayout === 'auto'
          ? '自动'
          : '逐行';
    return isJson
      ? `缩进 ${indentLabel(config.indent)} · 数组 ${arrLabel} · 修复 ${config.repair ? '开' : '关'}`
      : `缩进 ${indentLabel(config.yamlIndent)} · 注释 ${config.yamlKeepComments ? '保留' : '移除'}`;
  });
  const statusRight = $derived(
    isJson
      ? `缩进 ${config.indent === 'tab' ? 'Tab' : config.indent + ' 空格'} · 数组${config.arrayLayout === 'multiline' ? '逐行' : config.arrayLayout === 'single' ? '单行' : '自动'}${config.jsonView === 'tree' ? ' · 折叠树' : ''}`
      : `缩进 ${config.yamlIndent === 'tab' ? 'Tab' : config.yamlIndent + ' 空格'} · 注释 ${config.yamlKeepComments ? '保留' : '移除'}`,
  );
  const inputLineNumbers = $derived(
    Array.from({ length: input ? input.split('\n').length : 1 }, (_, i) => i + 1),
  );
  const outputLineNumbers = $derived(
    lastOutput ? Array.from({ length: lastOutput.split('\n').length }, (_, i) => i + 1) : [],
  );
  const errorLine = $derived(
    statusKind === 'err'
      ? Number(statusMsg.match(/第\s*(\d+)\s*行/)?.[1] ?? 0) || null
      : null,
  );

  function gotoErrorLine() {
    if (!errorLine || !inputEl) return;
    const lines = input.split('\n');
    const target = Math.min(errorLine, lines.length);
    let pos = 0;
    for (let i = 0; i < target - 1; i++) pos += lines[i].length + 1;
    inputEl.focus();
    inputEl.setSelectionRange(pos, pos + (lines[target - 1]?.length ?? 0));
    const lineHeight = 21;
    inputEl.scrollTop = Math.max(0, (target - 3) * lineHeight);
    if (inputGutter) inputGutter.scrollTop = inputEl.scrollTop;
  }

  function showToast(message: string) {
    toast = message;
    if (toastTimer) clearTimeout(toastTimer);
    toastTimer = setTimeout(() => {
      toast = null;
      toastTimer = null;
    }, TOAST_MS);
  }

  async function doFormat(minify = false) {
    const src = input;
    if (!src.trim()) {
      lastOutput = '';
      statusKind = '';
      statusMsg = '输入为空：直接粘贴内容到输入区';
      return;
    }
    busy = true;
    try {
      const result = await api.formatText(kind, src, minify);
      lastOutput = result.output;
      statusKind = result.fixNotes.length > 0 ? 'warn' : 'ok';
      statusMsg = result.message;
    } catch (err) {
      lastOutput = '';
      statusKind = 'err';
      statusMsg = errorText(err);
    } finally {
      busy = false;
    }
  }

  // 配置变更后自动重新格式化；untrack 防止输入内容变化触发即时 IPC
  $effect(() => {
    const current = config;
    void current;
    untrack(() => {
      if (ready) void doFormat();
    });
  });

  async function patchConfig(patch: Record<string, unknown>) {
    try {
      await settingsStore.updateSection('format', patch);
    } catch (err) {
      showToast(`配置保存失败：${errorText(err)}`);
    }
  }

  async function doEscape(mode: 'escape' | 'unescape') {
    const src = escapeSource(input, lastOutput);
    if (!src) {
      lastOutput = '';
      statusKind = '';
      statusMsg = '输入为空：直接粘贴内容到输入区';
      return;
    }
    busy = true;
    try {
      const text = await api.formatJsonEscape(src, mode);
      if (mode === 'escape') {
        lastOutput = text;
        collapsedPaths = new Set();
        statusKind = 'ok';
        statusMsg = 'JSON 已转义为字符串字面量';
        return;
      }
      // 去转义后若还原出合法 JSON，按当前配置直接格式化输出；否则输出纯文本
      try {
        const result = await api.formatText('json', text, false);
        lastOutput = result.output;
        collapsedPaths = new Set();
        statusKind = result.fixNotes.length > 0 ? 'warn' : 'ok';
        statusMsg = '已去转义并格式化';
      } catch {
        lastOutput = text;
        collapsedPaths = new Set();
        statusKind = 'ok';
        statusMsg = '已去转义（纯文本，非 JSON）';
      }
    } catch (err) {
      lastOutput = '';
      statusKind = 'err';
      statusMsg = errorText(err);
    } finally {
      busy = false;
    }
  }

  async function copyResult() {
    if (!lastOutput) {
      showToast('暂无可复制的结果');
      return;
    }
    try {
      await api.formatClipboardWrite(lastOutput);
      showToast(treeMode ? '已复制纯文本结果' : '结果已复制到剪贴板');
    } catch (err) {
      showToast(`复制失败：${errorText(err)}`);
    }
  }

  function clearAll() {
    input = '';
    lastOutput = '';
    collapsedPaths = new Set();
    statusKind = '';
    statusMsg = '输入已清空';
    void tick().then(() => inputEl?.focus());
  }

  function toggleNode(id: string) {
    const next = new Set(collapsedPaths);
    if (next.has(id)) next.delete(id);
    else next.add(id);
    collapsedPaths = next;
  }

  function expandAll() {
    collapsedPaths = new Set();
  }

  function collapseAll() {
    collapsedPaths = new Set(collectContainerIds(treeNodes));
  }

  function openConfig(event: MouseEvent) {
    configTrigger = event.currentTarget as HTMLElement;
    configOpen = true;
    void tick().then(() => closeConfigBtn?.focus());
  }

  function closeConfig() {
    configOpen = false;
    void tick().then(() => configTrigger?.focus());
  }

  function handleInputKeydown(event: KeyboardEvent) {
    if (event.key !== 'Tab') return;
    event.preventDefault();
    const el = event.currentTarget as HTMLTextAreaElement;
    const indent = isJson ? config.indent : config.yamlIndent;
    const unit = indent === 'tab' ? '\t' : ' '.repeat(Number(indent));
    const start = el.selectionStart;
    const end = el.selectionEnd;
    const selected = input.slice(start, end);
    const insertion = selected.includes('\n')
      ? selected.split('\n').map((line) => unit + line).join('\n')
      : unit;
    input = input.slice(0, start) + insertion + input.slice(end);
    collapsedPaths = new Set();
    void tick().then(() => {
      el.selectionStart = el.selectionEnd = start + insertion.length;
    });
  }

  function handleKeydown(event: KeyboardEvent) {
    if (event.isComposing || event.keyCode === 229) return;
    const primary = event.metaKey || event.ctrlKey;
    if (primary && !event.shiftKey && !event.altKey && event.key === 'Enter') {
      event.preventDefault();
      void doFormat();
      return;
    }
    if (event.key === 'Escape') {
      event.preventDefault();
      if (configOpen) closeConfig();
      else void api.hideFormatTool();
      return;
    }
    if (event.key === 'Tab' && configOpen && configPanel) {
      const focusables = [
        ...configPanel.querySelectorAll<HTMLElement>(
          'button:not([disabled]), select:not([disabled]), [tabindex]:not([tabindex="-1"])',
        ),
      ];
      if (focusables.length === 0) return;
      const first = focusables[0];
      const last = focusables[focusables.length - 1];
      if (event.shiftKey && document.activeElement === first) {
        event.preventDefault();
        last.focus();
      } else if (!event.shiftKey && document.activeElement === last) {
        event.preventDefault();
        first.focus();
      }
    }
  }

  onMount(() => {
    const params = new URLSearchParams(window.location.search);
    const initial = params.get('kind');
    if (initial === 'json' || initial === 'yaml') kind = initial;
    ready = true;
    void tick().then(() => inputEl?.focus());
    const unlisteners = [
      listen<{ kind: FormatToolKind }>('format://open', (event) => {
        const nextKind = event.payload.kind;
        // JSON / YAML 完全解耦：切换工具时清空上一工具的输入与输出，避免残留错误格式的结果
        if (nextKind !== kind) {
          kind = nextKind;
          input = '';
          lastOutput = '';
          statusKind = '';
          statusMsg = '就绪';
        }
        configOpen = false;
        collapsedPaths = new Set();
        void tick().then(() => inputEl?.focus());
      }),
      // 剪贴板历史窗口选中条目后由 Rust 直接投递文本，不依赖系统模拟按键
      listen<{ text: string }>('format://paste-text', (event) => {
        input = event.payload.text;
        collapsedPaths = new Set();
        void doFormat();
        showToast('已从剪贴板历史载入');
        void tick().then(() => inputEl?.focus());
      }),
    ];
    return () => {
      for (const release of unlisteners) void release.then((fn) => fn());
      if (toastTimer) clearTimeout(toastTimer);
    };
  });
</script>

<svelte:window onkeydown={handleKeydown} />

<div class={['format-app', isJson && 'format-json']}>
  <header class="wb-titlebar" data-tauri-drag-region>
    <span class="dot"></span>
    <span>Lumo · {isJson ? 'JSON' : 'YAML'} 格式化工具</span>
    <button
      class="back"
      type="button"
      onmousedown={(event) => event.stopPropagation()}
      onclick={() => void api.backToLauncherFromFormat()}
    >
      ← 返回启动台
    </button>
    <button
      class="win-close"
      type="button"
      aria-label="关闭窗口"
      onmousedown={(event) => event.stopPropagation()}
      onclick={() => void api.hideFormatTool()}
    >
      ×
    </button>
  </header>

  <div class="wb-toolbar">
    <div class="toolbar-actions">
      <button class="btn primary" type="button" disabled={busy} onclick={() => void doFormat()}>
        格式化 {IS_MAC ? '⌘↵' : 'Ctrl+↵'}
      </button>
      <button class="btn" type="button" disabled={busy} onclick={() => void doFormat(true)}>
        {isJson ? '压缩' : '去注释'}
      </button>
      {#if isJson}
        <button
          class="btn"
          type="button"
          disabled={busy}
          title="把当前结果转成 JSON 字符串字面量（无输出时取输入区）"
          onclick={() => void doEscape('escape')}
        >
          转义
        </button>
        <button
          class="btn"
          type="button"
          disabled={busy}
          title="还原当前结果的转义序列，若是 JSON 则一并格式化"
          onclick={() => void doEscape('unescape')}
        >
          去转义
        </button>
      {/if}
      <button class="btn" type="button" title="复制格式化后的纯文本" onclick={() => void copyResult()}>
        复制结果
      </button>
      <button class="btn" type="button" onclick={clearAll}>清空</button>
    </div>
    <span class="spacer"></span>
    <button
      class="config-summary"
      type="button"
      aria-haspopup="dialog"
      title="打开配置"
      onclick={openConfig}
    >
      {configSummary}
    </button>
  </div>

  <div class="panes">
    <div class="pane">
      <div class="pane-head">
        输入 <span class="pill">{input.length} 字符 · {input ? input.split('\n').length : 0} 行</span>
      </div>
      <div class="code-editor">
        <div class="gutter" bind:this={inputGutter} aria-hidden="true">
          {#each inputLineNumbers as line (line)}
            <div class={['gutter-line', errorLine === line && 'err-line']}>{line}</div>
          {/each}
        </div>
        <textarea
          class="code-area"
          bind:this={inputEl}
          bind:value={input}
          wrap="off"
          spellcheck="false"
          placeholder="粘贴或输入内容…"
          onkeydown={handleInputKeydown}
          onscroll={() => {
            if (inputGutter && inputEl) inputGutter.scrollTop = inputEl.scrollTop;
          }}
        ></textarea>
      </div>
    </div>
    <div class="pane">
      <div class="pane-head head-out">
        输出
        {#if isJson}
          <div class="view-switch" role="tablist" aria-label="JSON 输出视图">
            <button
              type="button"
              role="tab"
              aria-selected={config.jsonView === 'text'}
              class={config.jsonView === 'text' ? 'active' : undefined}
              onclick={() => void patchConfig({ jsonView: 'text' })}
            >
              纯文本
            </button>
            <button
              type="button"
              role="tab"
              aria-selected={config.jsonView === 'tree'}
              class={config.jsonView === 'tree' ? 'active' : undefined}
              onclick={() => void patchConfig({ jsonView: 'tree' })}
            >
              折叠树
            </button>
          </div>
        {/if}
        <span class="pill">{lastOutput.length} 字符 · {lastOutput ? lastOutput.split('\n').length : 0} 行</span>
      </div>
      <div class="output-panel" role="tabpanel" aria-label={treeMode ? '折叠树视图' : '纯文本视图'}>
        {#if treeMode}
          <div class="tree-view">
            <div class="tree-bar">
              <button type="button" onclick={expandAll}>全部展开</button>
              <button type="button" onclick={collapseAll}>全部折叠</button>
              <span class="tree-tip">点击 ▸ / ▾ 折叠节点 · 复制按钮始终输出纯文本</span>
            </div>
            <div class="tree-body">
              <FormatTree nodes={treeNodes} collapsed={collapsedPaths} onToggle={toggleNode} />
            </div>
          </div>
        {:else}
          <div class="code-editor">
            <div class="gutter" bind:this={outputGutter} aria-hidden="true">
              {#each outputLineNumbers as line (line)}
                <div class="gutter-line">{line}</div>
              {/each}
            </div>
            <pre
              class="code-output"
              onscroll={(event) => {
                if (outputGutter) outputGutter.scrollTop = event.currentTarget.scrollTop;
              }}
            ><code>{#each outputLines as line, i (i)}{#each line as token, j (j)}<span class={token.cls ? `tk-${token.cls}` : undefined}>{token.text}</span>{/each}{#if i < outputLines.length - 1}{'\n'}{/if}{/each}</code></pre>
          </div>
        {/if}
      </div>
    </div>
  </div>

  <div class={['statusbar', statusKind === 'ok' && 'ok', statusKind === 'warn' && 'warn', statusKind === 'err' && 'err']}>
    <span class="status-dot"></span>
    {#if errorLine}
      <button
        class="status-text status-jump"
        type="button"
        title="点击定位到第 {errorLine} 行"
        onclick={gotoErrorLine}
      >{statusMsg}</button>
    {:else}
      <span class="status-text">{statusMsg}</span>
    {/if}
    <span class="status-right">{statusRight}</span>
  </div>

  {#if toast}
    <div class="toast" role="status">{toast}</div>
  {/if}
</div>

{#if configOpen}
  <div
    class="config-backdrop"
    role="presentation"
    onclick={(event) => {
      if (event.target === event.currentTarget) closeConfig();
    }}
  >
    <div
      class="config-panel"
      role="dialog"
      aria-modal="true"
      aria-labelledby="formatConfigTitle"
      tabindex="-1"
      bind:this={configPanel}
    >
      <div class="config-head">
        <span id="formatConfigTitle">格式化配置</span>
        <button type="button" aria-label="关闭配置" bind:this={closeConfigBtn} onclick={closeConfig}>
          ×
        </button>
      </div>
      <div class="config-body">
        {#if isJson}
          <div class="cfg-group-title">JSON 选项</div>
          <div class="cfg-row">
            <div class="cfg-label"><b>缩进</b><small>嵌套层级使用的缩进宽度</small></div>
            <select
              value={config.indent}
              onchange={(e) => void patchConfig({ indent: e.currentTarget.value })}
            >
              <option value="2">2 空格</option>
              <option value="4">4 空格</option>
              <option value="tab">Tab</option>
            </select>
          </div>
          <div class="cfg-row">
            <div class="cfg-label"><b>数组排版</b><small>控制数组元素单行或逐行显示</small></div>
            <select
              value={config.arrayLayout}
              onchange={(e) => void patchConfig({ arrayLayout: e.currentTarget.value })}
            >
              <option value="multiline">每个元素独行</option>
              <option value="single">整行单行</option>
              <option value="auto">自动（短原始值数组单行）</option>
            </select>
          </div>
          <div class="cfg-row">
            <div class="cfg-label"><b>按键名排序</b><small>按字母序重排对象键</small></div>
            <button
              type="button"
              class={['switch', config.sortKeys && 'on']}
              role="switch"
              aria-checked={config.sortKeys}
              aria-label="按键名排序"
              onclick={() => void patchConfig({ sortKeys: !config.sortKeys })}
            ></button>
          </div>
          <div class="cfg-row">
            <div class="cfg-label"><b>修复模式</b><small>自动处理尾逗号、单引号 / 无引号键、注释</small></div>
            <button
              type="button"
              class={['switch', config.repair && 'on']}
              role="switch"
              aria-checked={config.repair}
              aria-label="修复模式"
              onclick={() => void patchConfig({ repair: !config.repair })}
            ></button>
          </div>
          <div class="cfg-row">
            <div class="cfg-label"><b>末尾换行</b><small>输出末尾追加一个换行符</small></div>
            <button
              type="button"
              class={['switch', config.trailingNewline && 'on']}
              role="switch"
              aria-checked={config.trailingNewline}
              aria-label="末尾换行"
              onclick={() => void patchConfig({ trailingNewline: !config.trailingNewline })}
            ></button>
          </div>
        {:else}
          <div class="cfg-group-title">YAML 选项</div>
          <div class="cfg-row">
            <div class="cfg-label"><b>缩进</b><small>嵌套层级使用的缩进宽度</small></div>
            <select
              value={config.yamlIndent}
              onchange={(e) => void patchConfig({ yamlIndent: e.currentTarget.value })}
            >
              <option value="2">2 空格</option>
              <option value="4">4 空格</option>
              <option value="tab">Tab</option>
            </select>
          </div>
          <div class="cfg-row">
            <div class="cfg-label"><b>保留注释</b><small>关闭后移除整行注释与行尾注释，键顺序始终保留</small></div>
            <button
              type="button"
              class={['switch', config.yamlKeepComments && 'on']}
              role="switch"
              aria-checked={config.yamlKeepComments}
              aria-label="保留注释"
              onclick={() => void patchConfig({ yamlKeepComments: !config.yamlKeepComments })}
            ></button>
          </div>
        {/if}
      </div>
      <div class="config-foot">
        <span>配置本地保存，修改后自动重新格式化</span>
        <button type="button" onclick={() => void patchConfig({ ...DEFAULT_CONFIG })}>
          恢复默认
        </button>
      </div>
    </div>
  </div>
{/if}

<style>
  .format-app {
    display: flex;
    flex-direction: column;
    width: 100vw;
    height: 100vh;
    background: var(--bg-window);
    color: var(--fg);
    overflow: hidden;
    --code-bg: color-mix(in srgb, var(--bg-card) 96%, var(--fg));
    --tk-key: #6f3a85;
    --tk-str: #2f6b58;
    --tk-num: #9a6224;
    --tk-bool: #3a5f96;
    --tk-cmt: #8a8a8a;
  }
  :global(:root[data-theme-id='builtin:alfred']) .format-app {
    --bg-window: #ededed;
    --bg-card: #f7f7f7;
    --code-bg: #f6f6f6;
  }
  :global(:root:not([data-theme-id='builtin:alfred'])) .format-app {
    --tk-key: #c792ea;
    --tk-str: #81c995;
    --tk-num: #f4b769;
    --tk-bool: #82aaff;
    --tk-cmt: #8b95a7;
  }
  .tk-key { color: var(--tk-key); }
  .tk-str { color: var(--tk-str); }
  .tk-num { color: var(--tk-num); }
  .tk-bool { color: var(--tk-bool); }
  .tk-cmt { color: var(--tk-cmt); font-style: italic; }
  .tk-punc { color: var(--fg-muted); }

  button:focus-visible, select:focus-visible, textarea:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 2px;
  }

  .wb-titlebar {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 38px;
    padding: 0 14px;
    flex: none;
    background: var(--bg-card);
    border-bottom: 1px solid var(--line-soft);
    font-size: 12px;
    font-weight: 600;
  }
  .wb-titlebar .dot {
    width: 9px;
    height: 9px;
    border-radius: 50%;
    background: var(--accent);
    flex: none;
  }
  .wb-titlebar .back,
  .wb-titlebar .win-close {
    border: 1px solid var(--line-soft);
    background: transparent;
    color: var(--fg-muted);
    border-radius: 6px;
    padding: 3px 9px;
    font: inherit;
    font-weight: 500;
    font-size: 11px;
    cursor: pointer;
  }
  .wb-titlebar .back { margin-left: auto; }
  .wb-titlebar .win-close { padding: 3px 9px; font-size: 15px; line-height: 1; }
  .wb-titlebar .back:hover,
  .wb-titlebar .win-close:hover { color: var(--accent); border-color: var(--accent); }

  .wb-toolbar {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 10px 14px;
    border-bottom: 1px solid var(--line-soft);
    flex-wrap: wrap;
    flex: none;
  }
  .toolbar-actions { display: flex; gap: 6px; flex-wrap: wrap; }
  .btn {
    font: 550 12.5px/1 var(--font-ui);
    border: 1px solid var(--field-border);
    background: var(--bg-card);
    color: var(--fg);
    padding: 8px 12px;
    border-radius: 8px;
    cursor: pointer;
  }
  .btn:hover:not(:disabled) { border-color: var(--accent); }
  .btn:disabled { opacity: 0.55; cursor: default; }
  .btn.primary { background: var(--accent); color: var(--accent-text); border-color: var(--accent); }
  .wb-toolbar .spacer { flex: 1; }
  .config-summary {
    font: 500 11px/1.3 var(--font-mono);
    color: var(--fg-muted);
    background: var(--surface-soft);
    padding: 6px 9px;
    border-radius: 7px;
    cursor: pointer;
    border: 1px solid transparent;
  }
  .config-summary:hover { border-color: var(--accent); color: var(--accent); }

  .panes {
    display: grid;
    grid-template-columns: 1fr 1fr;
    flex: 1;
    min-height: 0;
  }
  .pane { display: flex; flex-direction: column; min-width: 0; min-height: 0; }
  .pane + .pane { border-left: 1px solid var(--line-soft); }
  .pane-head {
    height: 34px;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0 14px;
    font-size: 11px;
    font-weight: 650;
    letter-spacing: 0.06em;
    color: var(--fg-muted);
    text-transform: uppercase;
    border-bottom: 1px solid var(--line-soft);
    flex: none;
  }
  .pane-head .pill {
    margin-left: auto;
    font: 500 10.5px/1 var(--font-mono);
    letter-spacing: 0;
    text-transform: none;
    color: var(--fg-subtle);
    background: var(--surface-soft);
    padding: 3px 7px;
    border-radius: 5px;
  }
  .pane-head.head-out .pill { margin-left: 0; }
  .view-switch {
    margin-left: auto;
    display: inline-flex;
    background: var(--surface-soft);
    border: 1px solid var(--line-soft);
    border-radius: 7px;
    padding: 2px;
    gap: 2px;
    text-transform: none;
    letter-spacing: 0;
  }
  .view-switch button {
    font: 550 11px/1 var(--font-ui);
    border: 0;
    background: transparent;
    color: var(--fg-muted);
    padding: 4px 9px;
    border-radius: 5px;
    cursor: pointer;
  }
  .view-switch button.active { background: var(--accent); color: var(--accent-text); }

  .output-panel {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
  }
  .code-editor {
    flex: 1;
    min-height: 0;
    display: flex;
    overflow: hidden;
  }
  .gutter {
    flex: none;
    width: 48px;
    overflow: hidden;
    padding: 14px 9px 14px 0;
    background: var(--surface-soft);
    border-right: 1px solid var(--line-soft);
    font: 400 12.5px/21px var(--font-mono);
    color: var(--fg-subtle);
    text-align: right;
    user-select: none;
  }
  .gutter-line {
    height: 21px;
    white-space: nowrap;
  }
  .gutter-line.err-line {
    color: var(--accent-danger);
    font-weight: 700;
    background: color-mix(in srgb, var(--accent-danger) 14%, transparent);
  }
  .code-area {
    flex: 1;
    min-height: 0;
    width: 100%;
    border: 0;
    outline: 0;
    resize: none;
    font: 400 12.5px/21px var(--font-mono);
    padding: 14px 16px;
    background: var(--code-bg);
    color: var(--fg);
    tab-size: 2;
    white-space: pre;
    overflow-x: auto;
  }
  .code-output {
    flex: 1;
    min-height: 0;
    overflow: auto;
    font: 400 12.5px/21px var(--font-mono);
    padding: 14px 16px;
    margin: 0;
    background: var(--code-bg);
    color: var(--fg);
    white-space: pre;
    tab-size: 2;
  }

  .tree-view {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    background: var(--code-bg);
  }
  .tree-bar {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 6px 14px;
    border-bottom: 1px solid var(--line-soft);
    background: var(--surface-soft);
    flex: none;
  }
  .tree-bar button {
    flex: none;
    font: 500 11px/1 var(--font-ui);
    border: 1px solid var(--line-soft);
    background: var(--bg-card);
    color: var(--fg-muted);
    padding: 4px 8px;
    border-radius: 6px;
    cursor: pointer;
  }
  .tree-bar button:hover { color: var(--accent); border-color: var(--accent); }
  .tree-bar .tree-tip {
    margin-left: auto;
    min-width: 0;
    font: 400 10.5px/1 var(--font-ui);
    color: var(--fg-subtle);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .tree-body {
    flex: 1;
    min-height: 0;
    overflow: auto;
    padding: 10px 0;
    font: 400 12.5px/1.75 var(--font-mono);
    color: var(--fg);
  }
  @media (max-width: 720px) {
    .tree-bar .tree-tip { display: none; }
  }

  .statusbar {
    display: flex;
    align-items: center;
    gap: 10px;
    min-height: 38px;
    padding: 0 14px;
    border-top: 1px solid var(--line-soft);
    background: var(--bg-card);
    font-size: 11.5px;
    color: var(--fg-muted);
    flex: none;
  }
  .status-dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--fg-subtle);
    flex: none;
  }
  .statusbar.ok .status-dot { background: #2b7a52; }
  .statusbar.warn .status-dot { background: #c47f00; }
  .statusbar.err .status-dot { background: var(--accent-danger); }
  .statusbar.err .status-text { color: var(--accent-danger); }
  .status-jump {
    border: 0;
    background: transparent;
    padding: 0;
    font: inherit;
    text-align: left;
    cursor: pointer;
    text-decoration: underline dotted;
    text-underline-offset: 3px;
  }
  .status-jump:hover { text-decoration-style: solid; }
  .statusbar .status-right {
    margin-left: auto;
    font: 500 11px/1 var(--font-mono);
    color: var(--fg-subtle);
  }

  .toast {
    position: absolute;
    left: 50%;
    bottom: 48px;
    transform: translateX(-50%);
    background: var(--bg-card);
    color: var(--fg);
    border: 1px solid var(--line-soft);
    box-shadow: var(--card-shadow);
    padding: 8px 14px;
    border-radius: 9px;
    font-size: 12px;
    pointer-events: none;
    z-index: 30;
  }

  .config-backdrop {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.18);
    display: flex;
    justify-content: center;
    align-items: center;
    z-index: 20;
  }
  .config-panel {
    width: 420px;
    max-width: calc(100vw - 32px);
    background: var(--bg-window);
    border: 1px solid var(--field-border);
    border-radius: 16px;
    box-shadow: var(--card-shadow);
    overflow: hidden;
  }
  .config-head {
    display: flex;
    align-items: center;
    padding: 14px 18px;
    border-bottom: 1px solid var(--line-soft);
    font-size: 14px;
    font-weight: 650;
  }
  .config-head button {
    margin-left: auto;
    border: 0;
    background: transparent;
    font-size: 18px;
    color: var(--fg-muted);
    cursor: pointer;
    line-height: 1;
  }
  .config-body { padding: 8px 18px 18px; max-height: 70vh; overflow: auto; }
  .cfg-group-title {
    font-size: 11px;
    font-weight: 650;
    letter-spacing: 0.05em;
    color: var(--accent);
    margin: 14px 0 8px;
  }
  .cfg-row {
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 10px 0;
    border-bottom: 1px solid var(--line-soft);
  }
  .cfg-label { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 3px; }
  .cfg-label b { font-size: 12.5px; font-weight: 600; }
  .cfg-label small { font-size: 10.5px; color: var(--fg-subtle); line-height: 1.4; }
  .cfg-row select {
    border: 1px solid var(--field-border);
    background: var(--bg-card);
    color: var(--fg);
    border-radius: 7px;
    padding: 6px 8px;
    font: 500 12px/1 var(--font-ui);
  }
  .switch {
    position: relative;
    width: 36px;
    height: 20px;
    flex: none;
    border: 0;
    border-radius: 999px;
    padding: 0;
    background: var(--switch-off, rgba(128, 128, 128, 0.35));
    cursor: pointer;
    transition: background 0.15s ease;
  }
  .switch::after {
    content: '';
    position: absolute;
    top: 2px;
    left: 2px;
    width: 16px;
    height: 16px;
    border-radius: 50%;
    background: #fff;
    box-shadow: 0 1px 3px rgba(0, 0, 0, 0.2);
    transition: transform 0.15s ease;
  }
  .switch.on { background: var(--accent); }
  .switch.on::after { transform: translateX(16px); }
  .config-foot {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 10px 18px;
    border-top: 1px solid var(--line-soft);
    font-size: 11px;
    color: var(--fg-subtle);
  }
  .config-foot button {
    font: 500 11px/1 var(--font-ui);
    border: 1px solid var(--field-border);
    background: var(--bg-card);
    color: var(--fg);
    padding: 5px 10px;
    border-radius: 6px;
    cursor: pointer;
  }
</style>
