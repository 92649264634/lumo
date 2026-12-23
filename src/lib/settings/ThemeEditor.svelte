<script lang="ts">
  import { tick, untrack } from 'svelte';
  import Modal from '../components/settings/Modal.svelte';
  import FormField from '../components/settings/FormField.svelte';
  import TextField from '../components/settings/TextField.svelte';
  import Button from '../components/settings/Button.svelte';
  import LauncherPreview from './LauncherPreview.svelte';
  import { themeStore } from '../stores/theme.svelte.js';
  import { errorText } from '../services/ipc';
  import { t } from '../i18n/index.svelte.js';
  import type {
    ThemeBase,
    ThemeCustomInput,
    ThemeDefinition,
    ThemeMaterial,
    ThemeTokens,
  } from '../bindings';

  let {
    initial,
    editingId,
    existingNames,
    onclose,
    onsaved,
  }: {
    initial: ThemeDefinition;
    editingId: string | null;
    existingNames: string[];
    onclose: () => void;
    onsaved: () => Promise<void> | void;
  } = $props();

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

  const initialTheme = untrack(() => initial);

  let formName = $state(initialTheme.name);
  let formBase = $state<ThemeBase>(initialTheme.base);
  let formMaterial = $state<ThemeMaterial>(initialTheme.material);
  let formTokens = $state<ThemeTokens>({ ...initialTheme.tokens });
  let activeToken = $state<keyof ThemeTokens>('accent');
  let nameError = $state<string | null>(null);
  let formError = $state<string | null>(null);
  let formSaving = $state(false);
  let nameInputEl = $state<HTMLInputElement | HTMLTextAreaElement | null>(null);

  const dirty = $derived(
    formName !== initialTheme.name ||
      formBase !== initialTheme.base ||
      formMaterial !== initialTheme.material ||
      TOKEN_FIELDS.some((field) => formTokens[field.key] !== initialTheme.tokens[field.key]),
  );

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

  function validateName(): string | null {
    const name = formName.trim();
    if (!name) return t('appearance.nameRequired');
    const duplicate = existingNames.some(
      (existing) => existing.trim().toLowerCase() === name.toLowerCase(),
    );
    if (duplicate) return t('appearance.nameExists', { name });
    return null;
  }

  function closeEditor() {
    if (formSaving) return;
    onclose();
  }

  async function save() {
    if (formSaving) return;
    const error = validateName();
    if (error) {
      nameError = error;
      await tick();
      nameInputEl?.closest('.form-field')?.scrollIntoView({ block: 'nearest' });
      nameInputEl?.focus();
      return;
    }
    nameError = null;
    formSaving = true;
    formError = null;
    const input: ThemeCustomInput = {
      id: editingId,
      name: formName.trim(),
      base: formBase,
      material: formMaterial,
      tokens: { ...formTokens },
    };
    try {
      await themeStore.saveCustom(input);
      await onsaved();
    } catch (err) {
      formError = errorText(err);
    } finally {
      formSaving = false;
    }
  }
</script>

<Modal
  title={editingId ? t('appearance.modal.edit') : t('appearance.modal.create')}
  onclose={closeEditor}
  closeOnOverlay={!dirty}
  width="560px"
>
  <div class="modal-grid">
    <FormField id="theme-name" label={t('appearance.field.name')} error={nameError}>
      <TextField
        id="theme-name"
        bind:value={formName}
        placeholder={t('appearance.field.namePlaceholder')}
        invalid={Boolean(nameError)}
        ariaDescribedby={nameError ? 'theme-name-error' : undefined}
        oninput={() => {
          if (nameError) nameError = null;
        }}
        onready={(el) => (nameInputEl = el)}
      />
    </FormField>
    <FormField id="theme-base" label={t('appearance.field.base')}>
      <select id="theme-base" class="native-select" bind:value={formBase}>
        <option value="dark">{t('appearance.dark')}</option>
        <option value="light">{t('appearance.light')}</option>
      </select>
    </FormField>
    <FormField id="theme-material" label={t('appearance.field.material')}>
      <select id="theme-material" class="native-select" bind:value={formMaterial}>
        {#each MATERIAL_VALUES as material (material)}
          <option value={material}>{t(`material.${material}`)}</option>
        {/each}
      </select>
    </FormField>
  </div>

  <LauncherPreview base={formBase} tokens={formTokens} />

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
            aria-label={t(`token.${field.key}`)}
            oninput={(e) =>
              (formTokens = { ...formTokens, [field.key]: e.currentTarget.value })}
          />
          <input
            class="token-text"
            value={formTokens[field.key]}
            spellcheck="false"
            autocomplete="off"
            aria-label={t(`token.${field.key}`)}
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
    <div class="form-error" role="alert">{formError}</div>
  {/if}

  {#snippet footer()}
    <Button onclick={closeEditor} disabled={formSaving}>{t('common.cancel')}</Button>
    <Button variant="primary" onclick={() => void save()} disabled={formSaving}>
      {formSaving ? t('common.saving') : t('common.save')}
    </Button>
  {/snippet}
</Modal>

<style>
  .modal-grid {
    display: grid;
    grid-template-columns: 1.4fr 1fr 1fr;
    gap: 12px;
  }

  .native-select {
    width: 100%;
    height: 38px;
    padding: 0 30px 0 12px;
    border: 1px solid var(--field-border);
    border-radius: 10px;
    background-color: var(--field-bg);
    background-image: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='10' height='6' viewBox='0 0 10 6'%3E%3Cpath d='M1 1l4 4 4-4' fill='none' stroke='%238a8a93' stroke-width='1.6' stroke-linecap='round' stroke-linejoin='round'/%3E%3C/svg%3E");
    background-repeat: no-repeat;
    background-position: right 10px center;
    color: var(--fg);
    font: inherit;
    font-weight: 400;
    font-size: 13px;
    outline: none;
    appearance: none;
    transition: border-color 0.12s ease, box-shadow 0.12s ease;
  }

  .native-select:hover:not(:focus) {
    border-color: var(--kbd-border);
  }

  .native-select:focus {
    outline: none;
    border-color: var(--accent);
    box-shadow: 0 0 0 3px var(--accent-ring);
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
    cursor: pointer;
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
    width: 32px;
    height: 32px;
    padding: 0;
    border: 1px solid var(--field-border);
    border-radius: 8px;
    background: transparent;
  }

  .token-text {
    flex: 1;
    min-width: 0;
    height: 32px;
    padding: 0 9px;
    border: 1px solid var(--field-border);
    border-radius: 8px;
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

  .form-error {
    padding: 8px 11px;
    border-radius: 10px;
    background: color-mix(in srgb, var(--accent-danger) 9%, transparent);
    font-size: 12px;
    line-height: 1.5;
    color: var(--accent-danger);
  }
</style>
