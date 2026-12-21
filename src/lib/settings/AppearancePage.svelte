<script lang="ts">
  import { onMount } from 'svelte';
  import { ACCENT_SWATCHES, themeStore } from '../stores/theme.svelte.js';
  import { api, errorText } from '../services/ipc';
  import { showSettingsToast } from './toast.svelte.js';
  import SegmentedControl from '../components/settings/SegmentedControl.svelte';
  import Modal from '../components/settings/Modal.svelte';
  import type {
    ThemeBase,
    ThemeCustomInput,
    ThemeDefinition,
    ThemeMaterial,
    ThemeMode,
    ThemeTokens,
  } from '../bindings';

  const MODES: { value: ThemeMode; label: string }[] = [
    { value: 'system', label: '跟随系统' },
    { value: 'light', label: '浅色' },
    { value: 'dark', label: '深色' },
  ];

  const MATERIALS: { value: ThemeMaterial; label: string }[] = [
    { value: 'hud', label: 'HUD（深色浮层）' },
    { value: 'popover', label: 'Popover（浅色浮层）' },
    { value: 'sidebar', label: 'Sidebar' },
    { value: 'window', label: 'Window' },
  ];

  const TOKEN_FIELDS: { key: keyof ThemeTokens; label: string }[] = [
    { key: 'bgTint', label: '背景底色' },
    { key: 'fg', label: '主文字' },
    { key: 'fgMuted', label: '次级文字' },
    { key: 'fgSubtle', label: '弱文字' },
    { key: 'selBg', label: '选中底色' },
    { key: 'border', label: '边框' },
    { key: 'accent', label: '强调色' },
    { key: 'danger', label: '危险色' },
  ];

  const themeState = $derived(themeStore.state);
  let error = $state<string | null>(null);
  let message = $state<string | null>(null);
  let busy = $state(false);

  let editorOpen = $state(false);
  let editingId = $state<string | null>(null);
  let formName = $state('');
  let formBase = $state<ThemeBase>('dark');
  let formMaterial = $state<ThemeMaterial>('hud');
  let formTokens = $state<ThemeTokens>({
    bgTint: '',
    fg: '',
    fgMuted: '',
    fgSubtle: '',
    selBg: '',
    border: '',
    accent: '',
    danger: '',
  });
  let formError = $state<string | null>(null);
  let formSaving = $state(false);

  onMount(() => {
    if (!themeStore.state) {
      void themeStore.refresh().catch((err) => (error = errorText(err)));
    }
  });

  const darkThemes = $derived(themeState?.themes.filter((theme) => theme.base === 'dark') ?? []);
  const lightThemes = $derived(themeState?.themes.filter((theme) => theme.base === 'light') ?? []);
  const customThemes = $derived(themeState?.themes.filter((theme) => !theme.builtin) ?? []);

  function notify(text: string) {
    message = text;
    error = null;
    showSettingsToast(text);
  }

  async function updatePrefs(patch: {
    mode?: ThemeMode;
    darkThemeId?: string;
    lightThemeId?: string;
    accent?: string | null;
  }) {
    if (!themeState || busy) return;
    busy = true;
    message = null;
    error = null;
    try {
      await themeStore.setPreferences({
        mode: patch.mode ?? themeState.mode,
        darkThemeId: patch.darkThemeId ?? themeState.darkThemeId,
        lightThemeId: patch.lightThemeId ?? themeState.lightThemeId,
        accent: 'accent' in patch ? patch.accent ?? null : themeState.accent,
      });
    } catch (err) {
      error = errorText(err);
    } finally {
      busy = false;
    }
  }

  function previewOuter(theme: ThemeDefinition) {
    return `background:${theme.base === 'dark' ? '#1c1c21' : '#f4f4f6'};`;
  }

  function previewInner(theme: ThemeDefinition) {
    return `background:${theme.tokens.bgTint};color:${theme.tokens.fg};border-color:${theme.tokens.border};`;
  }

  function hexFallback(value: string): string {
    const trimmed = value.trim();
    if (/^#[0-9a-fA-F]{6}/.test(trimmed)) return trimmed.slice(0, 7);
    if (/^#[0-9a-fA-F]{3}$/.test(trimmed)) {
      const h = trimmed.slice(1);
      return `#${h
        .split('')
        .map((c) => c + c)
        .join('')}`;
    }
    const m = trimmed.match(/^rgba?\(\s*(\d+)\s*,\s*(\d+)\s*,\s*(\d+)/);
    if (m) {
      const hex = (n: string) => Number(n).toString(16).padStart(2, '0');
      return `#${hex(m[1])}${hex(m[2])}${hex(m[3])}`;
    }
    return '#000000';
  }

  function openCreateCustom() {
    if (!themeState) return;
    editingId = null;
    formName = '自定义主题';
    formBase = themeState.active.base;
    formMaterial = themeState.active.material;
    formTokens = { ...themeState.active.tokens };
    formError = null;
    editorOpen = true;
  }

  function openEditCustom(theme: ThemeDefinition) {
    editingId = theme.id;
    formName = theme.name;
    formBase = theme.base;
    formMaterial = theme.material;
    formTokens = { ...theme.tokens };
    formError = null;
    editorOpen = true;
  }

  function closeEditor() {
    if (formSaving) return;
    editorOpen = false;
    formError = null;
  }

  async function saveCustom() {
    if (formSaving) return;
    formSaving = true;
    formError = null;
    const input: ThemeCustomInput = {
      id: editingId,
      name: formName,
      base: formBase,
      material: formMaterial,
      tokens: { ...formTokens },
    };
    try {
      await themeStore.saveCustom(input);
      editorOpen = false;
      notify('已保存自定义主题');
    } catch (err) {
      formError = errorText(err);
    } finally {
      formSaving = false;
    }
  }

  async function deleteCustom(theme: ThemeDefinition) {
    if (!window.confirm(`删除自定义主题「${theme.name}」？`)) return;
    try {
      await themeStore.deleteCustom(theme.id);
      notify('已删除自定义主题');
    } catch (err) {
      error = errorText(err);
    }
  }

  async function chooseAccent(value: string | null) {
    await updatePrefs({ accent: value });
  }

  async function exportThemes() {
    message = null;
    error = null;
    try {
      const path = await api.themeExportFile();
      if (path) notify(`已导出到：${path}`);
    } catch (err) {
      error = errorText(err);
    }
  }

  async function importThemes() {
    message = null;
    error = null;
    try {
      const result = await api.themeImportFile();
      if (result) {
        await themeStore.refresh();
        notify(`已导入 ${result.imported} 个自定义主题`);
      }
    } catch (err) {
      error = errorText(err);
    }
  }
</script>

<div class="page">
  <header class="page-header">
    <div>
      <h1>外观</h1>
      <p class="desc">明暗模式、主题预设、自定义主题与强调色</p>
    </div>
  </header>

  {#if !themeState}
    <div class="state">加载中…</div>
  {:else}
    <section class="card">
      <div class="row-block" data-setting-id="appearance-mode">
        <div class="block-title">模式</div>
        <SegmentedControl
          value={themeState.mode}
          options={MODES}
          onchange={(value) => void updatePrefs({ mode: value as ThemeMode })}
          disabled={busy}
        />
        {#if themeState.mode === 'system'}
          <div class="block-hint">
            当前系统外观：{themeState.systemBase === 'dark' ? '深色' : '浅色'}，随系统切换自动切换
          </div>
        {/if}
      </div>

      {#if themeState.mode !== 'light'}
        <div class="row-block" data-setting-id="appearance-themes">
          <div class="block-title">深色主题</div>
          <div class="theme-grid">
            {#each darkThemes as theme (theme.id)}
              <button
                type="button"
                class={['theme-card', themeState.darkThemeId === theme.id && 'selected']}
                onclick={() => void updatePrefs({ darkThemeId: theme.id })}
                disabled={busy}
              >
                <span class="theme-preview" style={previewOuter(theme)}>
                  <span class="theme-preview-inner" style={previewInner(theme)}>
                    <span class="preview-line" style="background:currentColor"></span>
                    <span class="preview-line short" style={`background:${theme.tokens.fgMuted}`}></span>
                    <span class="preview-dot" style={`background:${theme.tokens.accent}`}></span>
                  </span>
                </span>
                <span class="theme-name">{theme.name}</span>
              </button>
            {/each}
          </div>
        </div>
      {/if}

      {#if themeState.mode !== 'dark'}
        <div class="row-block">
          <div class="block-title">浅色主题</div>
          <div class="theme-grid">
            {#each lightThemes as theme (theme.id)}
              <button
                type="button"
                class={['theme-card', themeState.lightThemeId === theme.id && 'selected']}
                onclick={() => void updatePrefs({ lightThemeId: theme.id })}
                disabled={busy}
              >
                <span class="theme-preview" style={previewOuter(theme)}>
                  <span class="theme-preview-inner" style={previewInner(theme)}>
                    <span class="preview-line" style="background:currentColor"></span>
                    <span class="preview-line short" style={`background:${theme.tokens.fgMuted}`}></span>
                    <span class="preview-dot" style={`background:${theme.tokens.accent}`}></span>
                  </span>
                </span>
                <span class="theme-name">{theme.name}</span>
              </button>
            {/each}
          </div>
        </div>
      {/if}
    </section>

    <section class="card">
      <div class="row-block" data-setting-id="appearance-accent">
        <div class="block-title">强调色</div>
        <div class="accent-row">
          <button
            type="button"
            class={['accent-follow', themeState.accent === null && 'active']}
            onclick={() => void chooseAccent(null)}
            disabled={busy}
          >
            跟随主题
          </button>
          {#each ACCENT_SWATCHES as swatch (swatch.value)}
            <button
              type="button"
              class={['swatch', themeState.accent === swatch.value && 'active']}
              style={`background:${swatch.value}`}
              title={swatch.label}
              aria-label={swatch.label}
              onclick={() => void chooseAccent(swatch.value)}
              disabled={busy}
            ></button>
          {/each}
          <label class="accent-custom" title="自定义强调色">
            <input
              type="color"
              value={themeState.accent ?? themeState.active.tokens.accent}
              onchange={(e) => void chooseAccent(e.currentTarget.value)}
            />
            <span>自定义</span>
          </label>
        </div>
      </div>

      <div class="row-block" data-setting-id="appearance-custom">
        <div class="block-title">自定义主题</div>
        {#if customThemes.length === 0}
          <div class="block-hint">还没有自定义主题，可基于当前主题新建一份再编辑各颜色。</div>
        {:else}
          <div class="custom-list">
            {#each customThemes as theme (theme.id)}
              <div class="custom-row">
                <span class="custom-name">{theme.name}</span>
                <span class="custom-base">{theme.base === 'dark' ? '深色' : '浅色'}</span>
                <span class="custom-actions">
                  <button type="button" class="btn small" onclick={() => openEditCustom(theme)}>
                    编辑
                  </button>
                  <button
                    type="button"
                    class="btn small danger"
                    onclick={() => void deleteCustom(theme)}
                  >
                    删除
                  </button>
                </span>
              </div>
            {/each}
          </div>
        {/if}
        <div class="custom-toolbar">
          <button type="button" class="btn" onclick={() => void exportThemes()}>导出主题</button>
          <button type="button" class="btn" onclick={() => void importThemes()}>导入主题</button>
          <button type="button" class="btn primary" onclick={openCreateCustom}>新建自定义主题</button>
        </div>
      </div>
    </section>

    {#if message}<div class="message">{message}</div>{/if}
    {#if error}<div class="message error">{error}</div>{/if}
  {/if}
</div>

{#if editorOpen}
  <Modal title={editingId ? '编辑自定义主题' : '新建自定义主题'} onclose={closeEditor} width="560px">
      <div class="modal-grid">
        <label class="field">
          <span>名称</span>
          <input bind:value={formName} placeholder="主题名称" />
        </label>
        <label class="field">
          <span>基础明暗</span>
          <select bind:value={formBase}>
            <option value="dark">深色</option>
            <option value="light">浅色</option>
          </select>
        </label>
        <label class="field">
          <span>窗口材质（macOS）</span>
          <select bind:value={formMaterial}>
            {#each MATERIALS as material (material.value)}
              <option value={material.value}>{material.label}</option>
            {/each}
          </select>
        </label>
      </div>

      <div class="token-preview">
        <div class="theme-preview" style={formBase === 'dark' ? 'background:#1c1c21' : 'background:#f4f4f6'}>
          <div
            class="theme-preview-inner"
            style={`background:${formTokens.bgTint};color:${formTokens.fg};border-color:${formTokens.border};`}
          >
            <span class="preview-line" style="background:currentColor"></span>
            <span class="preview-line short" style={`background:${formTokens.fgMuted}`}></span>
            <span class="preview-dot" style={`background:${formTokens.accent}`}></span>
          </div>
        </div>
      </div>

      <div class="token-grid">
        {#each TOKEN_FIELDS as field (field.key)}
          <label class="token-field">
            <span>{field.label}</span>
            <span class="token-inputs">
              <input
                type="color"
                value={hexFallback(formTokens[field.key])}
                oninput={(e) =>
                  (formTokens = { ...formTokens, [field.key]: e.currentTarget.value })}
              />
              <input
                class="token-text"
                value={formTokens[field.key]}
                spellcheck="false"
                autocomplete="off"
                oninput={(e) =>
                  (formTokens = { ...formTokens, [field.key]: e.currentTarget.value })}
              />
            </span>
          </label>
        {/each}
      </div>
      <p class="hint">颜色支持 #hex、rgb()、rgba()；背景底色/选中底色/边框可用 rgba() 控制透明度</p>
      {#if formError}
        <div class="form-error">{formError}</div>
      {/if}
      
    {#snippet footer()}
      <button type="button" class="btn" onclick={closeEditor} disabled={formSaving}>取消</button>
      <button type="button" class="btn primary" onclick={() => void saveCustom()} disabled={formSaving}>
        {formSaving ? '保存中…' : '保存'}
      </button>
    {/snippet}
  </Modal>
{/if}

<style>
  .page {
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .page-header h1 {
    margin: 0;
    font-size: 17px;
    font-weight: 600;
  }

  .desc {
    margin: 4px 0 0;
    font-size: 12px;
    color: var(--fg-muted);
  }

  .state {
    padding: 32px 0;
    font-size: 13px;
    color: var(--fg-muted);
  }

  .card {
    display: flex;
    flex-direction: column;
    border: 1px solid var(--line-soft);
    border-radius: 8px;
    overflow: hidden;
  }

  .row-block {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 12px 14px;
    border-top: 1px solid var(--separator);
  }

  .row-block:first-child {
    border-top: none;
  }

  .block-title {
    font-size: 13px;
  }

  .block-hint {
    font-size: 11px;
    color: var(--fg-muted);
  }

  .theme-grid {
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
  }

  .theme-card {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 6px;
    border: 1px solid var(--line-soft);
    border-radius: 8px;
    background: transparent;
    color: var(--fg);
    font: inherit;
    font-size: 11px;
    cursor: default;
    text-align: left;
  }

  .theme-card.selected {
    border-color: var(--accent);
    box-shadow: 0 0 0 1px var(--accent);
  }

  .theme-preview {
    display: block;
    width: 108px;
    height: 58px;
    border-radius: 6px;
    overflow: hidden;
  }

  .theme-preview-inner {
    display: flex;
    flex-direction: column;
    gap: 4px;
    width: 100%;
    height: 100%;
    padding: 8px;
    border: 1px solid;
    border-radius: 6px;
    box-sizing: border-box;
  }

  .preview-line {
    display: block;
    height: 4px;
    width: 70%;
    border-radius: 2px;
    opacity: 0.92;
  }

  .preview-line.short {
    width: 46%;
    opacity: 0.75;
  }

  .preview-dot {
    display: block;
    width: 10px;
    height: 10px;
    border-radius: 50%;
    margin-top: 2px;
  }

  .theme-name {
    font-size: 12px;
  }

  .accent-row {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 8px;
  }

  .accent-follow {
    height: 26px;
    padding: 0 10px;
    border: 1px solid var(--kbd-border);
    border-radius: 6px;
    background: var(--chip-bg);
    color: var(--fg);
    font: inherit;
    font-size: 11px;
    cursor: default;
  }

  .accent-follow.active {
    border-color: var(--accent);
    box-shadow: 0 0 0 1px var(--accent);
  }

  .swatch {
    width: 22px;
    height: 22px;
    border: 2px solid transparent;
    border-radius: 50%;
    padding: 0;
    cursor: default;
  }

  .swatch.active {
    border-color: var(--fg);
  }

  .accent-custom {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font-size: 11px;
    color: var(--fg-muted);
  }

  .accent-custom input[type='color'] {
    width: 24px;
    height: 22px;
    padding: 0;
    border: 1px solid var(--kbd-border);
    border-radius: 5px;
    background: transparent;
  }

  .custom-list {
    display: flex;
    flex-direction: column;
    border: 1px solid var(--line-soft);
    border-radius: 7px;
    overflow: hidden;
  }

  .custom-row {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 8px 10px;
    border-top: 1px solid var(--separator);
    font-size: 12px;
  }

  .custom-row:first-child {
    border-top: none;
  }

  .custom-name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .custom-base {
    color: var(--fg-muted);
    font-size: 11px;
  }

  .custom-actions {
    display: flex;
    gap: 6px;
  }

  .custom-toolbar {
    display: flex;
    justify-content: flex-start;
    gap: 8px;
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

  .message {
    font-size: 12px;
    color: var(--fg-muted);
  }

  .message.error,
  .form-error {
    color: var(--accent-danger);
  }

  .modal-grid {
    display: grid;
    grid-template-columns: 1.4fr 1fr 1fr;
    gap: 10px;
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
    border: 1px solid var(--kbd-border);
    border-radius: 6px;
    background: var(--field-bg);
    color: var(--fg);
    font: inherit;
    font-size: 13px;
    outline: none;
  }

  .token-preview {
    display: flex;
    justify-content: center;
  }

  .token-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px 12px;
  }

  .token-field {
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: 11px;
    color: var(--fg-muted);
  }

  .token-inputs {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .token-inputs input[type='color'] {
    flex: none;
    width: 26px;
    height: 26px;
    padding: 0;
    border: 1px solid var(--kbd-border);
    border-radius: 5px;
    background: transparent;
  }

  .token-text {
    flex: 1;
    min-width: 0;
    height: 26px;
    padding: 0 6px;
    border: 1px solid var(--kbd-border);
    border-radius: 5px;
    background: var(--field-bg);
    color: var(--fg);
    font-family: var(--font-mono);
    font-size: 11px;
    outline: none;
  }

  .hint {
    margin: 0;
    font-size: 11px;
    color: var(--fg-subtle);
  }

</style>
