<script lang="ts">
  import { onMount } from 'svelte';
  import { ACCENT_SWATCHES, themeStore } from '../stores/theme.svelte.js';
  import { api, errorText } from '../services/ipc';
  import { showSettingsToast } from './toast.svelte.js';
  import { t } from '../i18n/index.svelte.js';
  import SegmentedControl from '../components/settings/SegmentedControl.svelte';
  import Modal from '../components/settings/Modal.svelte';
  import ConfirmDialog from '../components/settings/ConfirmDialog.svelte';
  import Switch from '../components/settings/Switch.svelte';
  import NumberStepper from '../components/settings/NumberStepper.svelte';
  import { settingsStore } from '../stores/settingsStore.svelte.js';
  import type {
    ThemeBase,
    ThemeCustomInput,
    ThemeDefinition,
    ThemeMaterial,
    ThemeMode,
    ThemeTokens,
  } from '../bindings';

  const MODE_OPTIONS = $derived([
    { value: 'system' as ThemeMode, label: t('appearance.modeSystem') },
    { value: 'light' as ThemeMode, label: t('appearance.modeLight') },
    { value: 'dark' as ThemeMode, label: t('appearance.modeDark') },
  ]);

  const MATERIAL_VALUES: ThemeMaterial[] = ['hud', 'popover', 'sidebar', 'window'];

  const PALETTE_COLORS = [
    '#2ec4b6',
    '#4c8dff',
    '#a78bfa',
    '#f472b6',
    '#e8a64d',
    '#ff5f56',
    '#9ca3af',
    '#ffffff',
    '#000000',
  ];

  const DENSITY_OPTIONS = $derived([
    { value: 'compact', label: t('appearance.densityCompact') },
    { value: 'balanced', label: t('appearance.densityBalanced') },
    { value: 'comfortable', label: t('appearance.densityComfortable') },
    { value: 'custom', label: t('appearance.densityCustom') },
  ]);

  const TOKEN_FIELDS: { key: keyof ThemeTokens }[] = [
    { key: 'bgTint' },
    { key: 'fg' },
    { key: 'fgMuted' },
    { key: 'fgSubtle' },
    { key: 'selBg' },
    { key: 'border' },
    { key: 'accent' },
    { key: 'danger' },
  ];

  const themeState = $derived(themeStore.state);
  const appearance = $derived(settingsStore.settings?.appearance ?? null);
  let activeToken = $state<keyof ThemeTokens>('accent');
  let error = $state<string | null>(null);
  let message = $state<string | null>(null);
  let busy = $state(false);
  let pendingDeleteTheme = $state<ThemeDefinition | null>(null);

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
    if (!settingsStore.settings) {
      void settingsStore.refresh().catch((err) => (error = errorText(err)));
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

  async function updateAppearance(patch: Record<string, unknown>) {
    const current = settingsStore.settings;
    if (!current || busy) return;
    const previous = current;
    settingsStore.settings = {
      ...current,
      appearance: { ...current.appearance, ...patch },
    } as typeof current;
    busy = true;
    message = null;
    error = null;
    try {
      await settingsStore.updateSection('appearance', patch);
      showSettingsToast(t('toast.saved'));
    } catch (err) {
      settingsStore.settings = previous;
      error = errorText(err);
      showSettingsToast(errorText(err), 'error');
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
    formName = t('appearance.defaultName');
    formBase = themeState.active.base;
    formMaterial = themeState.active.material;
    formTokens = { ...themeState.active.tokens };
    activeToken = 'accent';
    formError = null;
    editorOpen = true;
  }

  function openEditCustom(theme: ThemeDefinition) {
    editingId = theme.id;
    formName = theme.name;
    formBase = theme.base;
    formMaterial = theme.material;
    formTokens = { ...theme.tokens };
    activeToken = 'accent';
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
      notify(t('appearance.savedToast'));
    } catch (err) {
      formError = errorText(err);
    } finally {
      formSaving = false;
    }
  }

  async function duplicateCustom(theme: ThemeDefinition) {
    if (busy) return;
    busy = true;
    try {
      await themeStore.saveCustom({
        id: null,
        name: `${theme.name} ${t('appearance.copySuffix')}`,
        base: theme.base,
        material: theme.material,
        tokens: { ...theme.tokens },
      });
      notify(t('appearance.duplicatedToast'));
    } catch (err) {
      error = errorText(err);
    } finally {
      busy = false;
    }
  }

  async function renameCustom(theme: ThemeDefinition) {
    const next = window.prompt(t('appearance.renamePrompt'), theme.name);
    if (next === null) return;
    const name = next.trim();
    if (!name || name === theme.name) return;
    try {
      await themeStore.saveCustom({
        id: theme.id,
        name,
        base: theme.base,
        material: theme.material,
        tokens: { ...theme.tokens },
      });
      notify(t('appearance.renamedToast'));
    } catch (err) {
      error = errorText(err);
    }
  }

  function deleteCustom(theme: ThemeDefinition) {
    pendingDeleteTheme = theme;
  }

  async function confirmDeleteCustom() {
    const theme = pendingDeleteTheme;
    pendingDeleteTheme = null;
    if (!theme) return;
    try {
      await themeStore.deleteCustom(theme.id);
      notify(t('appearance.deletedToast'));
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
      if (path) notify(t('appearance.exportedTo', { path }));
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
        notify(t('appearance.importedToast', { count: result.imported }));
      }
    } catch (err) {
      error = errorText(err);
    }
  }
</script>

<div class="page">
  <header class="page-header">
    <div>
      <h1>{t('appearance.title')}</h1>
      <p class="desc">{t('appearance.desc')}</p>
    </div>
  </header>

  {#if !themeState}
    <div class="state">{t('common.loading')}</div>
  {:else}
    <section class="card">
      <div class="row-block" data-setting-id="appearance-mode">
        <div class="block-title">{t('appearance.mode')}</div>
        <SegmentedControl
          value={themeState.mode}
          options={MODE_OPTIONS}
          onchange={(value) => void updatePrefs({ mode: value as ThemeMode })}
          disabled={busy}
        />
        {#if themeState.mode === 'system'}
          <div class="block-hint">
            {t('appearance.systemHint', {
              base: themeState.systemBase === 'dark' ? t('appearance.dark') : t('appearance.light'),
            })}
          </div>
        {/if}
      </div>

      {#if themeState.mode !== 'light'}
        <div class="row-block" data-setting-id="appearance-themes">
          <div class="block-title">{t('appearance.darkTheme')}</div>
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
          <div class="block-title">{t('appearance.lightTheme')}</div>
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

    {#if appearance}
      <section class="card">
        <div class="row-block" data-setting-id="appearance-window-opacity">
          <div class="row-line">
            <span class="row-text">
              <span class="block-title">{t('appearance.windowOpacity')}</span>
              <span class="block-hint">{t('appearance.windowOpacityDesc')}</span>
            </span>
            <NumberStepper
              value={appearance.windowOpacity}
              min={60}
              max={100}
              step={5}
              suffix="%"
              onchange={(value) => void updateAppearance({ windowOpacity: value })}
              disabled={busy}
            />
          </div>
        </div>
        <div class="row-block" data-setting-id="appearance-density">
          <div class="row-text">
            <span class="block-title">{t('appearance.density')}</span>
            <span class="block-hint">{t('appearance.densityDesc')}</span>
          </div>
          <SegmentedControl
            value={appearance.density}
            options={DENSITY_OPTIONS}
            onchange={(value) => void updateAppearance({ density: value })}
            disabled={busy}
          />
          {#if appearance.density === 'custom'}
            <div class="custom-density">
              <div class="row-line">
                <span class="custom-density-label">{t('appearance.customRowHeight')}</span>
                <NumberStepper
                  value={appearance.customRowHeight}
                  min={24}
                  max={48}
                  step={2}
                  suffix="px"
                  onchange={(value) => void updateAppearance({ customRowHeight: value })}
                  disabled={busy}
                />
              </div>
              <div class="row-line">
                <span class="custom-density-label">{t('appearance.customIconSize')}</span>
                <NumberStepper
                  value={appearance.customIconSize}
                  min={12}
                  max={24}
                  step={1}
                  suffix="px"
                  onchange={(value) => void updateAppearance({ customIconSize: value })}
                  disabled={busy}
                />
              </div>
              <div class="row-line">
                <span class="custom-density-label">{t('appearance.customFontSize')}</span>
                <NumberStepper
                  value={appearance.customFontSize}
                  min={11}
                  max={16}
                  step={1}
                  suffix="px"
                  onchange={(value) => void updateAppearance({ customFontSize: value })}
                  disabled={busy}
                />
              </div>
              <div class="row-line">
                <span class="custom-density-label">{t('appearance.customTwoLine')}</span>
                <Switch
                  checked={appearance.customTwoLine}
                  onchange={(next) => void updateAppearance({ customTwoLine: next })}
                  disabled={busy}
                  label={t('appearance.customTwoLine')}
                />
              </div>
            </div>
          {/if}
        </div>
        <div class="row-block" data-setting-id="appearance-motion">
          <div class="row-line">
            <span class="row-text">
              <span class="block-title">{t('appearance.reduceMotion')}</span>
              <span class="block-hint">{t('appearance.reduceMotionDesc')}</span>
            </span>
            <Switch
              checked={appearance.reduceMotion}
              onchange={(next) => void updateAppearance({ reduceMotion: next })}
              disabled={busy}
              label={t('appearance.reduceMotion')}
            />
          </div>
        </div>
        <div class="row-block" data-setting-id="appearance-footer">
          <div class="row-line">
            <span class="row-text">
              <span class="block-title">{t('appearance.showFooterHints')}</span>
              <span class="block-hint">{t('appearance.showFooterHintsDesc')}</span>
            </span>
            <Switch
              checked={appearance.showFooterHints}
              onchange={(next) => void updateAppearance({ showFooterHints: next })}
              disabled={busy}
              label={t('appearance.showFooterHints')}
            />
          </div>
        </div>
      </section>
    {/if}

    <section class="card">
      <div class="row-block" data-setting-id="appearance-accent">
        <div class="block-title">{t('appearance.accent')}</div>
        <div class="accent-row">
          <button
            type="button"
            class={['accent-follow', themeState.accent === null && 'active']}
            onclick={() => void chooseAccent(null)}
            disabled={busy}
          >
            {t('appearance.followTheme')}
          </button>
          {#each ACCENT_SWATCHES as swatch (swatch.value)}
            <button
              type="button"
              class={['swatch', themeState.accent === swatch.value && 'active']}
              style={`background:${swatch.value}`}
              title={t(swatch.labelKey)}
              aria-label={t(swatch.labelKey)}
              onclick={() => void chooseAccent(swatch.value)}
              disabled={busy}
            ></button>
          {/each}
          <label class="accent-custom" title={t('appearance.customAccent')}>
            <input
              type="color"
              value={themeState.accent ?? themeState.active.tokens.accent}
              onchange={(e) => void chooseAccent(e.currentTarget.value)}
            />
            <span>{t('common.custom')}</span>
          </label>
        </div>
      </div>

      <div class="row-block" data-setting-id="appearance-custom">
        <div class="block-title">{t('appearance.customThemes')}</div>
        {#if customThemes.length === 0}
          <div class="block-hint">{t('appearance.customEmpty')}</div>
        {:else}
          <div class="custom-list">
            {#each customThemes as theme (theme.id)}
              <div class="custom-row">
                <span class="custom-name">{theme.name}</span>
                <span class="custom-base">{theme.base === 'dark' ? t('appearance.dark') : t('appearance.light')}</span>
                <span class="custom-actions">
                  <button
                    type="button"
                    class="btn small"
                    disabled={busy}
                    onclick={() => void renameCustom(theme)}
                  >
                    {t('appearance.rename')}
                  </button>
                  <button
                    type="button"
                    class="btn small"
                    disabled={busy}
                    onclick={() => void duplicateCustom(theme)}
                  >
                    {t('appearance.duplicate')}
                  </button>
                  <button type="button" class="btn small" onclick={() => openEditCustom(theme)}>
                    {t('common.edit')}
                  </button>
                  <button
                    type="button"
                    class="btn small danger"
                    onclick={() => void deleteCustom(theme)}
                  >
                    {t('common.delete')}
                  </button>
                </span>
              </div>
            {/each}
          </div>
        {/if}
        <div class="custom-toolbar">
          <button type="button" class="btn" onclick={() => void exportThemes()}>{t('appearance.exportThemes')}</button>
          <button type="button" class="btn" onclick={() => void importThemes()}>{t('appearance.importThemes')}</button>
          <button type="button" class="btn primary" onclick={openCreateCustom}>{t('appearance.newCustom')}</button>
        </div>
      </div>
    </section>

    {#if message}<div class="message">{message}</div>{/if}
    {#if error}<div class="message error">{error}</div>{/if}
  {/if}
</div>

{#if editorOpen}
  <Modal title={editingId ? t('appearance.modal.edit') : t('appearance.modal.create')} onclose={closeEditor} width="560px">
      <div class="modal-grid">
        <label class="field">
          <span>{t('appearance.field.name')}</span>
          <input bind:value={formName} placeholder={t('appearance.field.namePlaceholder')} />
        </label>
        <label class="field">
          <span>{t('appearance.field.base')}</span>
          <select bind:value={formBase}>
            <option value="dark">{t('appearance.dark')}</option>
            <option value="light">{t('appearance.light')}</option>
          </select>
        </label>
        <label class="field">
          <span>{t('appearance.field.material')}</span>
          <select bind:value={formMaterial}>
            {#each MATERIAL_VALUES as material (material)}
              <option value={material}>{t(`material.${material}`)}</option>
            {/each}
          </select>
        </label>
      </div>

      <div class="token-preview">
        <div
          class="launcher-live"
          style={formBase === 'dark' ? 'background:#1c1c21' : 'background:#f4f4f6'}
        >
          <div
            class="live-shell"
            style={`background:${formTokens.bgTint};color:${formTokens.fg};border-color:${formTokens.border};`}
          >
            <div class="live-search" style={`color:${formTokens.fgSubtle};border-color:${formTokens.border};`}>
              {t('appearance.livePreview')}
            </div>
            <div class="live-row">
              <span class="live-icon" style={`background:${formTokens.accent};`}></span>
              <span class="live-title" style={`color:${formTokens.fg};`}>GitHub</span>
              <span class="live-chip" style={`color:${formTokens.fgSubtle};`}>gh</span>
            </div>
            <div class="live-row" style={`background:${formTokens.selBg};`}>
              <span class="live-icon" style={`background:${formTokens.accent};`}></span>
              <span class="live-title" style={`color:${formTokens.fg};`}>Google</span>
              <span class="live-chip" style={`color:${formTokens.fgMuted};`}>g</span>
            </div>
            <div class="live-row">
              <span class="live-icon" style={`background:${formTokens.fgMuted};`}></span>
              <span class="live-title" style={`color:${formTokens.fgMuted};`}>Bing</span>
            </div>
            <div class="live-footer" style={`color:${formTokens.fgSubtle};`}>↵ · Tab</div>
          </div>
        </div>
      </div>

      <div class="token-grid">
        {#each TOKEN_FIELDS as field (field.key)}
          <div
            class={['token-field', activeToken === field.key && 'active']}
            role="presentation"
            onclick={() => (activeToken = field.key)}
          >
            <span>{t(`token.${field.key}`)}</span>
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
          </div>
        {/each}
      </div>
      <div class="palette-row">
        <span class="palette-label">
          {t('appearance.quickPalette')} · {t(`token.${activeToken}`)}
        </span>
        <div class="palette-swatches">
          {#each PALETTE_COLORS as color (color)}
            <button
              type="button"
              class={['palette-swatch', formTokens[activeToken] === color && 'active']}
              style={`background:${color}`}
              title={color}
              aria-label={color}
              onclick={() => (formTokens = { ...formTokens, [activeToken]: color })}
            ></button>
          {/each}
        </div>
      </div>
      <p class="hint">{t('appearance.colorsHint')}</p>
      {#if formError}
        <div class="form-error">{formError}</div>
      {/if}
      
    {#snippet footer()}
      <button type="button" class="btn" onclick={closeEditor} disabled={formSaving}>{t('common.cancel')}</button>
      <button type="button" class="btn primary" onclick={() => void saveCustom()} disabled={formSaving}>
        {formSaving ? t('common.saving') : t('common.save')}
      </button>
    {/snippet}
  </Modal>
{/if}

{#if pendingDeleteTheme}
  <ConfirmDialog
    title={t('confirm.title')}
    message={t('appearance.deleteConfirm', { name: pendingDeleteTheme.name })}
    confirmLabel={t('common.delete')}
    danger
    onconfirm={() => void confirmDeleteCustom()}
    oncancel={() => (pendingDeleteTheme = null)}
  />
{/if}

<style>
  .page {
    display: flex;
    flex-direction: column;
    gap: 20px;
  }

  .page-header h1 {
    margin: 0;
    font-size: 22px;
    font-weight: 650;
    line-height: 1.25;
    letter-spacing: -0.02em;
    color: var(--fg);
  }

  .desc {
    margin: 6px 0 0;
    font-size: 13px;
    line-height: 1.5;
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
    border-radius: 14px;
    background: var(--bg-card);
    box-shadow: var(--card-shadow);
    overflow: hidden;
  }

  .row-block {
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 14px 16px;
    border-top: 1px solid var(--separator);
  }

  .row-block:first-child {
    border-top: none;
  }

  .block-title {
    font-size: 13.5px;
    font-weight: 500;
  }

  .block-hint {
    font-size: 12px;
    line-height: 1.5;
    color: var(--fg-muted);
  }

  .theme-grid {
    display: flex;
    flex-wrap: wrap;
    gap: 12px;
  }

  .theme-card {
    display: flex;
    flex-direction: column;
    gap: 7px;
    padding: 7px;
    border: 1px solid var(--line-soft);
    border-radius: 11px;
    background: var(--bg-card);
    color: var(--fg);
    font: inherit;
    font-size: 11px;
    cursor: default;
    text-align: left;
    transition: border-color 0.12s ease, box-shadow 0.12s ease;
  }

  .theme-card:hover {
    border-color: var(--kbd-border);
  }

  .theme-card.selected {
    border-color: var(--accent);
    box-shadow: 0 0 0 2px var(--accent-ring);
  }

  .theme-preview {
    display: block;
    width: 108px;
    height: 58px;
    border-radius: 8px;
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
    border-radius: 8px;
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
    padding: 0 2px 2px;
    font-size: 12px;
    font-weight: 500;
  }

  .row-line {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
  }

  .row-text {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }

  .custom-density {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 12px;
    border: 1px solid var(--line-soft);
    border-radius: 10px;
    background: var(--surface-soft);
  }

  .custom-density-label {
    font-size: 12px;
    color: var(--fg-muted);
  }

  .accent-row {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 8px;
  }

  .accent-follow {
    height: 30px;
    padding: 0 11px;
    border: 1px solid var(--field-border);
    border-radius: 8px;
    background: var(--bg-card);
    color: var(--fg);
    font: inherit;
    font-size: 12px;
    font-weight: 500;
    cursor: default;
    transition: background 0.12s ease, border-color 0.12s ease, box-shadow 0.12s ease;
  }

  .accent-follow:hover {
    border-color: var(--kbd-border);
    background: var(--hover-bg);
  }

  .accent-follow.active {
    border-color: var(--accent);
    background: var(--accent-soft);
    color: var(--accent);
    box-shadow: 0 0 0 2px var(--accent-ring);
  }

  .swatch {
    width: 24px;
    height: 24px;
    border: 2px solid transparent;
    border-radius: 50%;
    padding: 0;
    cursor: default;
    box-shadow: inset 0 0 0 1px rgba(0, 0, 0, 0.08);
    transition: transform 0.12s ease, border-color 0.12s ease;
  }

  .swatch:hover {
    transform: scale(1.08);
  }

  .swatch.active {
    border-color: var(--fg);
  }

  .accent-custom {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font-size: 12px;
    color: var(--fg-muted);
  }

  .accent-custom input[type='color'] {
    width: 28px;
    height: 26px;
    padding: 0;
    border: 1px solid var(--field-border);
    border-radius: 7px;
    background: transparent;
  }

  .custom-list {
    display: flex;
    flex-direction: column;
    border: 1px solid var(--line-soft);
    border-radius: 10px;
    overflow: hidden;
  }

  .custom-row {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 10px 12px;
    border-top: 1px solid var(--separator);
    font-size: 12.5px;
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
    height: 32px;
    padding: 0 13px;
    border: 1px solid var(--field-border);
    border-radius: 9px;
    background: var(--bg-card);
    color: var(--fg);
    font: inherit;
    font-size: 12.5px;
    font-weight: 500;
    cursor: default;
    transition: background 0.12s ease, border-color 0.12s ease, box-shadow 0.12s ease, filter 0.12s ease;
  }

  .btn:hover:not(:disabled) {
    background: var(--hover-bg);
    border-color: var(--kbd-border);
  }

  .btn:disabled {
    opacity: 0.5;
  }

  .btn.primary {
    border-color: transparent;
    background: var(--accent);
    color: var(--accent-text);
    font-weight: 600;
    box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.18), 0 1px 2px rgba(0, 0, 0, 0.08);
  }

  .btn.primary:hover:not(:disabled) {
    background: var(--accent);
    border-color: transparent;
    filter: brightness(1.05);
  }

  .btn.small {
    height: 28px;
    padding: 0 10px;
    border-radius: 8px;
    font-size: 12px;
    box-shadow: none;
  }

  .btn.danger {
    color: var(--accent-danger);
  }

  .btn.danger:hover:not(:disabled) {
    border-color: rgba(217, 48, 37, 0.28);
    background: rgba(217, 48, 37, 0.08);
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
    gap: 12px;
  }

  .field {
    display: flex;
    flex-direction: column;
    gap: 7px;
    font-size: 12px;
    font-weight: 500;
    color: var(--fg-muted);
  }

  .field input,
  .field select {
    height: 36px;
    padding: 0 11px;
    border: 1px solid var(--field-border);
    border-radius: 9px;
    background: var(--field-bg);
    color: var(--fg);
    font: inherit;
    font-weight: 400;
    font-size: 13px;
    outline: none;
    transition: border-color 0.12s ease, box-shadow 0.12s ease;
  }

  .field select {
    padding-right: 28px;
    background-image: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='10' height='6' viewBox='0 0 10 6'%3E%3Cpath d='M1 1l4 4 4-4' fill='none' stroke='%238a8a93' stroke-width='1.6' stroke-linecap='round' stroke-linejoin='round'/%3E%3C/svg%3E");
    background-repeat: no-repeat;
    background-position: right 10px center;
    appearance: none;
  }

  .field input:hover:not(:focus),
  .field select:hover:not(:focus) {
    border-color: var(--kbd-border);
  }

  .field input:focus,
  .field select:focus {
    outline: none;
    border-color: var(--accent);
    box-shadow: 0 0 0 3px var(--accent-ring);
  }

  .token-preview {
    display: flex;
    justify-content: center;
  }

  .launcher-live {
    padding: 12px;
    border-radius: 10px;
  }

  .live-shell {
    display: flex;
    flex-direction: column;
    width: 320px;
    border: 1px solid;
    border-radius: 10px;
    overflow: hidden;
    box-shadow: 0 8px 24px -8px rgba(0, 0, 0, 0.45);
  }

  .live-search {
    padding: 10px 12px;
    border-bottom: 1px solid;
    font-size: 12px;
  }

  .live-row {
    display: flex;
    align-items: center;
    gap: 8px;
    margin: 3px 5px;
    padding: 6px 8px;
    border-radius: 6px;
  }

  .live-icon {
    width: 12px;
    height: 12px;
    border-radius: 3px;
    flex: none;
  }

  .live-title {
    font-size: 12px;
    flex: 1;
  }

  .live-chip {
    font-size: 10px;
    font-family: var(--font-mono);
  }

  .live-footer {
    padding: 5px 12px 7px;
    font-size: 10px;
  }

  .palette-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
  }

  .palette-label {
    font-size: 11px;
    color: var(--fg-muted);
  }

  .palette-swatches {
    display: flex;
    gap: 5px;
  }

  .palette-swatch {
    width: 18px;
    height: 18px;
    padding: 0;
    border: 2px solid transparent;
    border-radius: 50%;
    cursor: default;
  }

  .palette-swatch.active {
    border-color: var(--fg);
  }

  .token-field.active > span:first-child {
    color: var(--accent);
    font-weight: 600;
  }

  .token-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 10px 14px;
  }

  .token-field {
    display: flex;
    flex-direction: column;
    gap: 5px;
    font-size: 11.5px;
    color: var(--fg-muted);
  }

  .token-inputs {
    display: flex;
    align-items: center;
    gap: 7px;
  }

  .token-inputs input[type='color'] {
    flex: none;
    width: 30px;
    height: 30px;
    padding: 0;
    border: 1px solid var(--field-border);
    border-radius: 7px;
    background: transparent;
  }

  .token-text {
    flex: 1;
    min-width: 0;
    height: 30px;
    padding: 0 8px;
    border: 1px solid var(--field-border);
    border-radius: 7px;
    background: var(--field-bg);
    color: var(--fg);
    font-family: var(--font-mono);
    font-size: 11.5px;
    outline: none;
  }

  .token-text:focus {
    border-color: var(--accent);
    box-shadow: 0 0 0 3px var(--accent-ring);
  }

  .hint {
    margin: 0;
    font-size: 11.5px;
    line-height: 1.5;
    color: var(--fg-subtle);
  }

</style>
