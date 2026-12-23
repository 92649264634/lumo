<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { ACCENT_SWATCHES, themeStore } from '../stores/theme.svelte.js';
  import { api, errorText } from '../services/ipc';
  import { showSettingsToast } from './toast.svelte.js';
  import { t } from '../i18n/index.svelte.js';
  import SegmentedControl from '../components/settings/SegmentedControl.svelte';
  import Modal from '../components/settings/Modal.svelte';
  import ConfirmDialog from '../components/settings/ConfirmDialog.svelte';
  import Switch from '../components/settings/Switch.svelte';
  import NumberStepper from '../components/settings/NumberStepper.svelte';
  import PageHeader from '../components/settings/PageHeader.svelte';
  import Button from '../components/settings/Button.svelte';
  import FormField from '../components/settings/FormField.svelte';
  import TextField from '../components/settings/TextField.svelte';
  import ThemeCard from './ThemeCard.svelte';
  import ThemeEditor from './ThemeEditor.svelte';
  import { settingsStore } from '../stores/settingsStore.svelte.js';
  import type { ThemeDefinition, ThemeMode } from '../bindings';

  const MODE_OPTIONS = $derived([
    { value: 'system' as ThemeMode, label: t('appearance.modeSystem') },
    { value: 'light' as ThemeMode, label: t('appearance.modeLight') },
    { value: 'dark' as ThemeMode, label: t('appearance.modeDark') },
  ]);

  const DENSITY_OPTIONS = $derived([
    { value: 'compact', label: t('appearance.densityCompact') },
    { value: 'balanced', label: t('appearance.densityBalanced') },
    { value: 'comfortable', label: t('appearance.densityComfortable') },
    { value: 'custom', label: t('appearance.densityCustom') },
  ]);

  const themeState = $derived(themeStore.state);
  const appearance = $derived(settingsStore.settings?.appearance ?? null);
  let busy = $state(false);
  let error = $state<string | null>(null);
  let message = $state<string | null>(null);
  let pendingDeleteTheme = $state<ThemeDefinition | null>(null);

  let editorInitial = $state<ThemeDefinition | null>(null);
  let editingId = $state<string | null>(null);

  let renameTarget = $state<ThemeDefinition | null>(null);
  let renameName = $state('');
  let renameError = $state<string | null>(null);
  let renameSaving = $state(false);
  let renameInputEl = $state<HTMLInputElement | HTMLTextAreaElement | null>(null);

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
  // Alfred 主题使用固定配色（灰色底 + 紫色选中），不应用强调色覆盖，避免与启动台不一致
  const alfredActive = $derived(themeState?.active.themeId === 'builtin:alfred');
  const accentLocked = $derived(alfredActive);
  const displayedAccent = $derived(accentLocked ? null : (themeState?.accent ?? null));
  const otherThemeNames = $derived(
    (themeState?.themes ?? []).filter((theme) => theme.id !== editingId).map((theme) => theme.name),
  );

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

  function openCreateCustom() {
    if (!themeState) return;
    editingId = null;
    editorInitial = {
      id: 'draft',
      name: t('appearance.defaultName'),
      base: themeState.active.base,
      material: themeState.active.material,
      tokens: { ...themeState.active.tokens },
      builtin: false,
    };
  }

  function openEditCustom(theme: ThemeDefinition) {
    editingId = theme.id;
    editorInitial = theme;
  }

  function closeEditor() {
    editorInitial = null;
    editingId = null;
  }

  async function handleThemeSaved() {
    closeEditor();
    notify(t('appearance.savedToast'));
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

  function openRename(theme: ThemeDefinition) {
    renameTarget = theme;
    renameName = theme.name;
    renameError = null;
  }

  function closeRename() {
    if (renameSaving) return;
    renameTarget = null;
    renameError = null;
  }

  function validateRename(): string | null {
    const name = renameName.trim();
    if (!name) return t('appearance.nameRequired');
    const duplicate = (themeState?.themes ?? []).some(
      (theme) =>
        theme.id !== renameTarget?.id && theme.name.trim().toLowerCase() === name.toLowerCase(),
    );
    if (duplicate) return t('appearance.nameExists', { name });
    return null;
  }

  async function saveRename() {
    const target = renameTarget;
    if (!target || renameSaving) return;
    const validation = validateRename();
    if (validation) {
      renameError = validation;
      await tick();
      renameInputEl?.focus();
      return;
    }
    const name = renameName.trim();
    renameSaving = true;
    try {
      if (name !== target.name) {
        await themeStore.saveCustom({
          id: target.id,
          name,
          base: target.base,
          material: target.material,
          tokens: { ...target.tokens },
        });
        notify(t('appearance.renamedToast'));
      }
      renameTarget = null;
      renameError = null;
    } catch (err) {
      renameError = errorText(err);
    } finally {
      renameSaving = false;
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
  <PageHeader title={t('appearance.title')} description={t('appearance.desc')} />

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
              <ThemeCard
                {theme}
                selected={themeState.darkThemeId === theme.id}
                disabled={busy}
                onselect={() => void updatePrefs({ darkThemeId: theme.id, accent: null })}
              />
            {/each}
          </div>
        </div>
      {/if}

      {#if themeState.mode !== 'dark'}
        <div class="row-block">
          <div class="block-title">{t('appearance.lightTheme')}</div>
          <div class="theme-grid">
            {#each lightThemes as theme (theme.id)}
              <ThemeCard
                {theme}
                selected={themeState.lightThemeId === theme.id}
                disabled={busy}
                onselect={() => void updatePrefs({ lightThemeId: theme.id, accent: null })}
              />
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
                  min={28}
                  max={60}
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
                  min={16}
                  max={36}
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
      </section>
    {/if}

    <section class="card">
      <div class="row-block" data-setting-id="appearance-accent">
        <div class="block-title">{t('appearance.accent')}</div>
        <div class="accent-row">
          <button
            type="button"
            class={['accent-follow', displayedAccent === null && 'active']}
            aria-pressed={displayedAccent === null}
            onclick={() => void chooseAccent(null)}
            disabled={busy || accentLocked}
          >
            {t('appearance.followTheme')}
          </button>
          {#each ACCENT_SWATCHES as swatch (swatch.value)}
            <button
              type="button"
              class={['swatch', displayedAccent === swatch.value && 'active']}
              style={`background:${swatch.value}`}
              title={t(swatch.labelKey)}
              aria-label={t(swatch.labelKey)}
              aria-pressed={displayedAccent === swatch.value}
              onclick={() => void chooseAccent(swatch.value)}
              disabled={busy || accentLocked}
            ></button>
          {/each}
          <label class="accent-custom" title={t('appearance.customAccent')}>
            <input
              type="color"
              value={displayedAccent ?? themeState.active.tokens.accent}
              onchange={(e) => void chooseAccent(e.currentTarget.value)}
              disabled={busy || accentLocked}
            />
            <span>{t('common.custom')}</span>
          </label>
        </div>
        {#if accentLocked}
          <span class="block-hint">{t('appearance.accentLocked')}</span>
        {/if}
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
                <span class="custom-base">
                  {theme.base === 'dark' ? t('appearance.dark') : t('appearance.light')}
                </span>
                <span class="custom-actions">
                  <Button size="sm" disabled={busy} onclick={() => openRename(theme)}>
                    {t('appearance.rename')}
                  </Button>
                  <Button size="sm" disabled={busy} onclick={() => void duplicateCustom(theme)}>
                    {t('appearance.duplicate')}
                  </Button>
                  <Button size="sm" onclick={() => openEditCustom(theme)}>
                    {t('common.edit')}
                  </Button>
                  <Button size="sm" variant="danger" onclick={() => void deleteCustom(theme)}>
                    {t('common.delete')}
                  </Button>
                </span>
              </div>
            {/each}
          </div>
        {/if}
        <div class="custom-toolbar">
          <Button onclick={() => void exportThemes()}>{t('appearance.exportThemes')}</Button>
          <Button onclick={() => void importThemes()}>{t('appearance.importThemes')}</Button>
          <Button variant="primary" onclick={openCreateCustom}>{t('appearance.newCustom')}</Button>
        </div>
      </div>
    </section>

    {#if message}<div class="message">{message}</div>{/if}
    {#if error}<div class="message error">{error}</div>{/if}
  {/if}
</div>

{#if editorInitial}
  <ThemeEditor
    initial={editorInitial}
    {editingId}
    existingNames={otherThemeNames}
    onclose={closeEditor}
    onsaved={handleThemeSaved}
  />
{/if}

{#if renameTarget}
  <Modal
    title={t('appearance.renameTitle')}
    onclose={closeRename}
    closeOnOverlay={false}
    width="400px"
  >
    <FormField id="theme-rename" label={t('appearance.field.name')} error={renameError}>
      <TextField
        id="theme-rename"
        bind:value={renameName}
        placeholder={t('appearance.field.namePlaceholder')}
        invalid={Boolean(renameError)}
        ariaDescribedby={renameError ? 'theme-rename-error' : undefined}
        oninput={() => {
          if (renameError) renameError = null;
        }}
        onkeydown={(event) => {
          if (event.key === 'Enter') {
            event.preventDefault();
            void saveRename();
          }
        }}
        onready={(el) => (renameInputEl = el)}
      />
    </FormField>
    {#snippet footer()}
      <Button onclick={closeRename} disabled={renameSaving}>{t('common.cancel')}</Button>
      <Button variant="primary" onclick={() => void saveRename()} disabled={renameSaving}>
        {renameSaving ? t('common.saving') : t('common.save')}
      </Button>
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

  .state {
    padding: 32px 0;
    font-size: 13px;
    color: var(--fg-muted);
  }

  .card {
    display: flex;
    flex-direction: column;
    border: 1px solid var(--line-soft);
    border-radius: 16px;
    background: var(--bg-card);
    box-shadow:
      var(--card-shadow),
      inset 0 1px 0 var(--card-highlight);
    overflow: hidden;
  }

  .row-block {
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 15px 18px;
    border-top: 1px solid var(--separator);
  }

  .row-block:first-child {
    border-top: none;
  }

  .block-title {
    font-size: 13.5px;
    font-weight: 550;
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
    padding: 13px;
    border: 1px solid var(--line-soft);
    border-radius: 12px;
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
    height: 32px;
    padding: 0 12px;
    border: 1px solid var(--field-border);
    border-radius: 10px;
    background: var(--bg-card);
    color: var(--fg);
    font: inherit;
    font-size: 12px;
    font-weight: 500;
    cursor: pointer;
    box-shadow: inset 0 1px 0 var(--card-highlight);
    transition: background 0.14s ease, border-color 0.14s ease, box-shadow 0.14s ease;
  }

  .accent-follow:hover:not(:disabled) {
    border-color: var(--kbd-border);
    background: var(--hover-bg);
  }

  .accent-follow.active {
    border-color: color-mix(in srgb, var(--accent) 48%, transparent);
    background: var(--accent-soft);
    color: color-mix(in srgb, var(--accent) 72%, var(--fg));
    box-shadow: 0 0 0 2px var(--accent-ring);
  }

  .accent-follow:disabled {
    opacity: 0.5;
  }

  .swatch {
    width: 26px;
    height: 26px;
    border: 2px solid transparent;
    border-radius: 50%;
    padding: 0;
    cursor: pointer;
    box-shadow: inset 0 0 0 1px rgba(0, 0, 0, 0.08);
    transition: transform 0.14s cubic-bezier(0.22, 1, 0.36, 1), border-color 0.14s ease;
  }

  .swatch:hover:not(:disabled) {
    transform: scale(1.08);
  }

  .swatch:disabled {
    opacity: 0.5;
  }

  .swatch.active {
    border-color: var(--bg-card);
    box-shadow:
      inset 0 0 0 1px rgba(0, 0, 0, 0.08),
      0 0 0 2px var(--accent);
  }

  .accent-custom {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font-size: 12px;
    color: var(--fg-muted);
  }

  .accent-custom input[type='color'] {
    width: 30px;
    height: 28px;
    padding: 0;
    border: 1px solid var(--field-border);
    border-radius: 8px;
    background: transparent;
  }

  .custom-list {
    display: flex;
    flex-direction: column;
    border: 1px solid var(--line-soft);
    border-radius: 12px;
    overflow: hidden;
    background: var(--surface-soft);
  }

  .custom-row {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 8px 10px;
    padding: 10px 12px;
    border-top: 1px solid var(--separator);
    font-size: 12.5px;
  }

  .custom-row:first-child {
    border-top: none;
  }

  .custom-name {
    flex: 1;
    min-width: 120px;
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
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: 6px;
  }

  .custom-toolbar {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-start;
    gap: 8px;
  }

  .message {
    font-size: 12px;
    color: var(--fg-muted);
  }

  .message.error {
    color: var(--accent-danger);
  }

  @media (max-width: 720px) {
    .custom-actions {
      width: 100%;
      justify-content: flex-start;
    }
  }
</style>
