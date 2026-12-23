<script lang="ts">
  import { tick, untrack } from 'svelte';
  import Icon from '../components/Icon.svelte';
  import Modal from '../components/settings/Modal.svelte';
  import FormField from '../components/settings/FormField.svelte';
  import TextField from '../components/settings/TextField.svelte';
  import Button from '../components/settings/Button.svelte';
  import Select from '../components/settings/Select.svelte';
  import OpenWithSelect from '../components/settings/OpenWithSelect.svelte';
  import Switch from '../components/settings/Switch.svelte';
  import KeyRecorder from '../components/settings/KeyRecorder.svelte';
  import { api, errorText } from '../services/ipc';
  import { showSettingsToast } from './toast.svelte.js';
  import { t } from '../i18n/index.svelte.js';
  import { relativeTime } from '../format';
  import { findHotkeyConflict, quicklinkIdFromConflict } from './hotkeyConflict';
  import {
    ICON_CHOICES,
    KIND_HINT_KEY,
    KIND_ORDER,
    KIND_PLACEHOLDER,
    isIconUrl,
    kindLabel,
    openWithOptions,
    readCachedOpenWith,
    rememberOpenWith,
  } from './quicklinkMeta';
  import type { Quicklink, QuicklinkInput, QuicklinkKind } from '../bindings';
  import type { IconName, RecorderConflict } from '../types';

  let {
    editing,
    quicklinks,
    onclose,
    onsaved,
    onchanged,
  }: {
    editing: Quicklink | null;
    quicklinks: Quicklink[];
    onclose: () => void;
    onsaved: () => Promise<void> | void;
    onchanged: () => Promise<void> | void;
  } = $props();

  interface FormErrors {
    target?: string;
    title?: string;
    alias?: string;
    icon?: string;
    hotkey?: string;
    openWith?: string;
  }

  const initialEditing = untrack(() => editing);
  const editingId = $derived(editing?.id ?? null);
  const initialOpenWith = initialEditing ? (initialEditing.openWith ?? '') : readCachedOpenWith();
  const initialIcon = initialEditing?.icon ?? '';
  const initialIconIsUrl = isIconUrl(initialIcon);

  let formAlias = $state(initialEditing?.alias ?? '');
  let formTitle = $state(initialEditing?.title ?? '');
  let formSubtitle = $state(initialEditing?.subtitle ?? '');
  let formIcon = $state(initialIconIsUrl ? '' : initialIcon);
  let formIconUrl = $state(initialIconIsUrl ? initialIcon : '');
  let formHotkey = $state<string | null>(initialEditing?.hotkey ?? null);
  let formIsFallback = $state(initialEditing?.isFallback ?? false);
  let formKind = $state<QuicklinkKind>(initialEditing?.kind ?? 'search');
  let formTarget = $state(initialEditing?.target ?? '');
  let formOpenWith = $state(initialOpenWith);
  let formSampleArg = $state('rust');
  let formError = $state<string | null>(null);
  let errors = $state<FormErrors>({});
  let saving = $state(false);
  let advancedOpen = $state(
    initialEditing
      ? (initialEditing.kind !== 'search' && initialEditing.kind !== 'link') ||
          Boolean(initialEditing.icon) ||
          Boolean(initialEditing.hotkey) ||
          Boolean(initialEditing.subtitle) ||
          initialEditing.isFallback
      : false,
  );
  let replacedHotkeys = $state<{ id: string; hotkey: string }[]>([]);

  let targetInputEl = $state<HTMLInputElement | HTMLTextAreaElement | null>(null);
  let titleInputEl = $state<HTMLInputElement | HTMLTextAreaElement | null>(null);
  let aliasInputEl = $state<HTMLInputElement | HTMLTextAreaElement | null>(null);
  let hotkeyInputEl = $state<HTMLElement | null>(null);
  let iconUrlInputEl = $state<HTMLInputElement | HTMLTextAreaElement | null>(null);

  const kindOptions = $derived(
    KIND_ORDER.map((kind) => ({ value: kind, label: kindLabel(kind) })),
  );
  const openWithOpts = $derived(openWithOptions());
  const isUrlKind = $derived(formKind === 'search' || formKind === 'link');
  const targetLabel = $derived(
    isUrlKind
      ? t('quicklink.field.link')
      : formKind === 'command'
        ? t('quicklink.field.command')
        : t('quicklink.field.target'),
  );
  const supportsPlaceholders = $derived(
    formKind === 'search' || formKind === 'link' || formKind === 'command',
  );
  const currentIcon = $derived(formIconUrl.trim() || formIcon);
  const dirty = $derived(
    formAlias !== (initialEditing?.alias ?? '') ||
      formTitle !== (initialEditing?.title ?? '') ||
      formSubtitle !== (initialEditing?.subtitle ?? '') ||
      currentIcon !== initialIcon ||
      formHotkey !== (initialEditing?.hotkey ?? null) ||
      formIsFallback !== (initialEditing?.isFallback ?? false) ||
      formKind !== (initialEditing?.kind ?? 'search') ||
      formTarget !== (initialEditing?.target ?? '') ||
      formOpenWith !== initialOpenWith,
  );
  const previewText = $derived.by(() => {
    const target = formTarget.trim();
    if (!target || !supportsPlaceholders) return '';
    const arg = formSampleArg.trim() || 'lumo';
    const clipboardLabel = t('quicklink.previewClipboard');
    if (formKind === 'command') {
      const quoted = `'${arg.replaceAll("'", "'\\''")}'`;
      return target
        .replaceAll('{query}', quoted)
        .replaceAll('{clipboard}', `'${clipboardLabel}'`);
    }
    const encoded = encodeURIComponent(arg);
    return target
      .replaceAll('{query}', encoded)
      .replaceAll('{clipboard}', encodeURIComponent(clipboardLabel));
  });

  function describedBy(id: string, hasHint: boolean, hasError: boolean): string | undefined {
    const ids: string[] = [];
    if (hasHint) ids.push(`${id}-hint`);
    if (hasError) ids.push(`${id}-error`);
    return ids.length > 0 ? ids.join(' ') : undefined;
  }

  function clearError(field: keyof FormErrors) {
    if (!errors[field]) return;
    errors = { ...errors, [field]: undefined };
  }

  function validate(): FormErrors {
    const next: FormErrors = {};
    if (!formTarget.trim()) next.target = t('quicklink.validation.targetRequired');
    if (!formTitle.trim()) next.title = t('quicklink.validation.nameRequired');
    const alias = formAlias.trim();
    if (alias && Array.from(alias).length > 32) {
      next.alias = t('quicklink.validation.aliasTooLong');
    }
    const iconUrl = formIconUrl.trim();
    if (iconUrl) {
      if (Array.from(iconUrl).length > 2048) {
        next.icon = t('quicklink.validation.iconUrlTooLong');
      } else if (!isIconUrl(iconUrl)) {
        next.icon = t('quicklink.validation.iconUrlInvalid');
      }
    }
    return next;
  }

  async function focusFieldError(field: keyof FormErrors) {
    await tick();
    if (field === 'hotkey') {
      hotkeyInputEl?.closest('.form-field')?.scrollIntoView({ block: 'nearest' });
      hotkeyInputEl?.querySelector<HTMLButtonElement>('.key-button')?.focus();
      return;
    }
    if (field === 'icon') {
      iconUrlInputEl?.closest('.form-field')?.scrollIntoView({ block: 'nearest' });
      iconUrlInputEl?.focus();
      return;
    }
    const el =
      field === 'target'
        ? targetInputEl
        : field === 'title'
          ? titleInputEl
          : field === 'alias'
            ? aliasInputEl
            : null;
    if (!el) return;
    el.closest('.form-field')?.scrollIntoView({ block: 'nearest' });
    el.focus();
  }

  async function focusFirstError(next: FormErrors) {
    const field: keyof FormErrors | null = next.target
      ? 'target'
      : next.title
        ? 'title'
        : next.alias
          ? 'alias'
          : next.hotkey
            ? 'hotkey'
            : next.openWith
              ? 'openWith'
              : next.icon
                ? 'icon'
                : null;
    if (field) await focusFieldError(field);
  }

  function fieldForServerError(message: string): keyof FormErrors | null {
    if (message.includes('目标') || message.includes('占位符') || message.includes('模板')) {
      return 'target';
    }
    if (message.includes('别名')) return 'alias';
    if (message.includes('名称')) return 'title';
    if (message.includes('图标')) return 'icon';
    if (message.includes('热键')) return 'hotkey';
    if (message.includes('打开方式')) return 'openWith';
    return null;
  }

  async function showFieldError(field: keyof FormErrors, message: string) {
    formError = null;
    errors = { ...errors, [field]: message };
    if (field === 'hotkey' || field === 'icon' || field === 'openWith') advancedOpen = true;
    await focusFieldError(field);
  }

  async function restoreReplacedHotkeys() {
    const pending = replacedHotkeys;
    replacedHotkeys = [];
    if (pending.length === 0) return;
    for (const item of pending) {
      try {
        await api.quicklinkSetHotkey(item.id, item.hotkey);
      } catch (err) {
        console.warn('restore replaced hotkey failed', err);
      }
    }
  }

  function closeModal() {
    if (saving) return;
    const pending = replacedHotkeys;
    replacedHotkeys = [];
    onclose();
    if (pending.length > 0) {
      void (async () => {
        for (const item of pending) {
          try {
            await api.quicklinkSetHotkey(item.id, item.hotkey);
          } catch (err) {
            console.warn('restore replaced hotkey failed', err);
          }
        }
        await onchanged();
      })();
    }
  }

  async function clearFormHotkey() {
    formHotkey = null;
    if (replacedHotkeys.length > 0) {
      await restoreReplacedHotkeys();
      await onchanged();
    }
  }

  async function checkQuicklinkHotkeyConflict(accelerator: string) {
    return findHotkeyConflict(accelerator, { target: 'quicklink', quicklinkId: editingId });
  }

  async function replaceQuicklinkHotkeyConflict(
    _accelerator: string,
    conflict: RecorderConflict,
  ): Promise<boolean> {
    const id = quicklinkIdFromConflict(conflict);
    if (!id) return false;
    const target = quicklinks.find((item) => item.id === id);
    if (!target?.hotkey) return false;
    try {
      await api.quicklinkSetHotkey(id, null);
      if (!replacedHotkeys.some((item) => item.id === id)) {
        replacedHotkeys = [...replacedHotkeys, { id, hotkey: target.hotkey }];
      }
      return true;
    } catch (err) {
      formError = errorText(err);
      return false;
    }
  }

  function insertPlaceholder(token: string) {
    const el = targetInputEl;
    if (!el) {
      formTarget = `${formTarget}${token}`;
      return;
    }
    const start = el.selectionStart ?? formTarget.length;
    const end = el.selectionEnd ?? start;
    formTarget = `${formTarget.slice(0, start)}${token}${formTarget.slice(end)}`;
    void tick().then(() => {
      el.focus();
      const pos = start + token.length;
      el.setSelectionRange(pos, pos);
    });
  }

  async function resetUsage() {
    if (!editingId) return;
    try {
      await api.quicklinkResetUsage(editingId);
      showSettingsToast(t('quicklink.usageResetToast'));
      await onchanged();
    } catch (err) {
      showSettingsToast(errorText(err), 'error');
    }
  }

  async function save() {
    if (saving) return;
    const nextErrors = validate();
    if (Object.keys(nextErrors).length > 0) {
      errors = nextErrors;
      formError = null;
      void focusFirstError(nextErrors);
      return;
    }
    errors = {};
    saving = true;
    formError = null;
    const target = formTarget.trim();
    const kind =
      formKind === 'search' || formKind === 'link'
        ? target.includes('{query}')
          ? 'search'
          : 'link'
        : formKind;
    const input: QuicklinkInput = {
      alias: formAlias.trim() || null,
      title: formTitle,
      subtitle: formSubtitle.trim() || null,
      icon: currentIcon.trim() || null,
      hotkey: formHotkey,
      kind,
      target: formTarget,
      openWith: kind === 'search' || kind === 'link' ? formOpenWith || null : null,
    };
    try {
      const saved = editingId
        ? await api.quicklinkUpdate(editingId, input)
        : await api.quicklinkCreate(input);
      const wantFallback = kind === 'search' && formIsFallback;
      if (saved && Boolean(saved.isFallback) !== wantFallback) {
        await api.quicklinkSetFallback(saved.id, wantFallback);
      }
      replacedHotkeys = [];
      await onsaved();
    } catch (err) {
      const message = errorText(err);
      const field = fieldForServerError(message);
      if (field) {
        void showFieldError(field, message);
      } else {
        formError = message;
      }
    } finally {
      saving = false;
    }
  }
</script>

<Modal
  title={editingId ? t('quicklink.modal.edit') : t('quicklink.modal.create')}
  onclose={closeModal}
  closeOnOverlay={!dirty}
  width="500px"
>
  {#if formError}
    <div class="form-error" role="alert">{formError}</div>
  {/if}

  <FormField
    id="ql-target"
    label={targetLabel}
    hint={t(KIND_HINT_KEY[formKind])}
    error={errors.target}
  >
    <TextField
      id="ql-target"
      bind:value={formTarget}
      multiline
      rows={3}
      placeholder={KIND_PLACEHOLDER[formKind]}
      invalid={Boolean(errors.target)}
      ariaDescribedby={describedBy(
        'ql-target',
        Boolean(t(KIND_HINT_KEY[formKind])),
        Boolean(errors.target),
      )}
      oninput={() => clearError('target')}
      onready={(el) => (targetInputEl = el)}
    />
    {#if supportsPlaceholders}
      <div class="placeholder-row">
        <button type="button" class="token-btn" onclick={() => insertPlaceholder('{query}')}>
          {'{query}'}
        </button>
        <button type="button" class="token-btn" onclick={() => insertPlaceholder('{clipboard}')}>
          {'{clipboard}'}
        </button>
      </div>
    {/if}
  </FormField>

  <FormField id="ql-title" label={t('quicklink.field.name')} error={errors.title}>
    <TextField
      id="ql-title"
      bind:value={formTitle}
      placeholder={t('quicklink.field.namePlaceholder')}
      invalid={Boolean(errors.title)}
      ariaDescribedby={describedBy('ql-title', false, Boolean(errors.title))}
      oninput={() => clearError('title')}
      onready={(el) => (titleInputEl = el)}
    />
  </FormField>

  <FormField
    id="ql-alias"
    label={t('quicklink.field.keyword')}
    hint={t('quicklink.field.aliasHint')}
    error={errors.alias}
  >
    <TextField
      id="ql-alias"
      bind:value={formAlias}
      placeholder={t('quicklink.field.keywordPlaceholder')}
      invalid={Boolean(errors.alias)}
      ariaDescribedby={describedBy('ql-alias', true, Boolean(errors.alias))}
      oninput={() => clearError('alias')}
      onready={(el) => (aliasInputEl = el)}
    />
  </FormField>

  {#if isUrlKind}
    <FormField
      label={t('quicklink.field.openWith')}
      aside={!editingId ? t('quicklink.openWith.rememberedHint') : undefined}
      error={errors.openWith}
    >
      <OpenWithSelect
        value={formOpenWith}
        options={openWithOpts}
        onchange={(next) => {
          formOpenWith = next;
          clearError('openWith');
          rememberOpenWith(next);
        }}
        disabled={saving}
        label={t('quicklink.field.openWith')}
      />
    </FormField>
  {/if}

  <div class="advanced-section">
    <button
      type="button"
      class="advanced-toggle"
      aria-expanded={advancedOpen}
      onclick={() => (advancedOpen = !advancedOpen)}
    >
      <span class={['advanced-chevron', advancedOpen && 'open']} aria-hidden="true"></span>
      <span>{t('quicklink.advanced')}</span>
    </button>
    {#if advancedOpen}
      <div class="advanced">
        <FormField id="ql-kind" label={t('quicklink.field.type')}>
          <Select
            id="ql-kind"
            ariaLabel={t('quicklink.field.type')}
            bind:value={formKind}
            options={kindOptions}
            onchange={() => {
              if (formKind !== 'search') formIsFallback = false;
              if (formKind !== 'search' && formKind !== 'link') formOpenWith = '';
            }}
            disabled={saving}
          />
        </FormField>
        <FormField label={t('quicklink.field.icon')}>
          <div class="icon-picker" role="group" aria-label={t('quicklink.field.icon')}>
            <button
              type="button"
              class={['icon-choice', 'text-choice', !formIconUrl.trim() && formIcon === '' && 'selected']}
              aria-pressed={!formIconUrl.trim() && formIcon === ''}
              onclick={() => {
                formIcon = '';
                formIconUrl = '';
                clearError('icon');
              }}
            >
              {t('quicklink.icon.auto')}
            </button>
            {#each ICON_CHOICES as iconName (iconName)}
              <button
                type="button"
                class={['icon-choice', !formIconUrl.trim() && formIcon === iconName && 'selected']}
                aria-label={iconName}
                aria-pressed={!formIconUrl.trim() && formIcon === iconName}
                title={iconName}
                onclick={() => {
                  formIcon = iconName;
                  formIconUrl = '';
                  clearError('icon');
                }}
              >
                <Icon name={iconName} size={15} />
              </button>
            {/each}
          </div>
        </FormField>
        <FormField
          id="ql-icon-url"
          label={t('quicklink.field.iconUrl')}
          hint={t('quicklink.field.iconUrlHint')}
          error={errors.icon}
        >
          <TextField
            id="ql-icon-url"
            bind:value={formIconUrl}
            placeholder={t('quicklink.field.iconUrlPlaceholder')}
            invalid={Boolean(errors.icon)}
            ariaDescribedby={describedBy('ql-icon-url', true, Boolean(errors.icon))}
            oninput={() => {
              formIcon = '';
              clearError('icon');
            }}
            onready={(el) => (iconUrlInputEl = el)}
          />
        </FormField>
        {#if supportsPlaceholders}
          <div class="preview-box">
            <div class="preview-head">
              <span>{t('quicklink.preview')}</span>
              <label class="sample-field">
                <span>{t('quicklink.sampleArg')}</span>
                <input bind:value={formSampleArg} spellcheck="false" autocomplete="off" />
              </label>
            </div>
            <code class="preview-text">{previewText || '—'}</code>
          </div>
        {/if}
        {#if formKind === 'search'}
          <div class="fallback-row">
            <span class="fallback-text">
              <span>{t('quicklink.field.fallback')}</span>
              <span class="subtitle">{t('quicklink.field.fallbackDesc')}</span>
            </span>
            <Switch
              checked={formIsFallback}
              onchange={(next) => (formIsFallback = next)}
              disabled={saving}
              label={t('quicklink.field.fallback')}
            />
          </div>
        {/if}
        <FormField id="ql-subtitle" label={t('quicklink.field.subtitle')}>
          <TextField
            id="ql-subtitle"
            bind:value={formSubtitle}
            placeholder={t('quicklink.field.subtitlePlaceholder')}
          />
        </FormField>
        <FormField label={t('quicklink.field.hotkey')} error={errors.hotkey}>
          <div class="hotkey-row" bind:this={hotkeyInputEl}>
            <KeyRecorder
              value={formHotkey ?? ''}
              placeholder={t('quicklink.field.hotkeyUnset')}
              onchange={(accelerator) => {
                formHotkey = accelerator;
                clearError('hotkey');
              }}
              onclear={() => {
                clearError('hotkey');
                void clearFormHotkey();
              }}
              checkConflict={(accelerator) => checkQuicklinkHotkeyConflict(accelerator)}
              onReplace={(accelerator, conflict) =>
                replaceQuicklinkHotkeyConflict(accelerator, conflict)}
              disabled={saving}
            />
          </div>
        </FormField>
        {#if editing && editing.useCount > 0}
          <div class="usage-reset">
            <span class="subtitle">
              {t('quicklink.usageLine', {
                count: editing.useCount,
                time: editing.lastUsedAt ? relativeTime(editing.lastUsedAt) : '—',
              })}
            </span>
            <Button size="sm" disabled={saving} onclick={() => void resetUsage()}>
              {t('quicklink.resetUsage')}
            </Button>
          </div>
        {/if}
      </div>
    {/if}
  </div>

  {#snippet footer()}
    <Button onclick={closeModal} disabled={saving}>{t('common.cancel')}</Button>
    <Button variant="primary" onclick={() => void save()} disabled={saving}>
      {saving ? t('common.saving') : t('common.save')}
    </Button>
  {/snippet}
</Modal>

<style>
  .advanced-section {
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding-top: 12px;
    border-top: 1px solid var(--separator);
  }

  .advanced-toggle {
    display: inline-flex;
    align-items: center;
    align-self: flex-start;
    gap: 7px;
    height: 24px;
    padding: 0 2px;
    border: none;
    border-radius: 6px;
    background: transparent;
    color: var(--fg-muted);
    font: inherit;
    font-size: 12px;
    font-weight: 500;
    cursor: pointer;
    transition: color 0.12s ease;
  }

  .advanced-toggle:hover {
    color: var(--fg);
  }

  .advanced-chevron {
    flex: none;
    width: 6px;
    height: 6px;
    border-right: 1.5px solid currentColor;
    border-bottom: 1.5px solid currentColor;
    transform: rotate(-45deg);
    transition: transform 0.15s ease;
  }

  .advanced-chevron.open {
    transform: rotate(45deg);
  }

  .advanced {
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  .icon-picker {
    display: flex;
    flex-wrap: wrap;
    gap: 7px;
  }

  .icon-choice {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 34px;
    height: 34px;
    padding: 0;
    border: 1px solid transparent;
    border-radius: 10px;
    background: var(--field-bg);
    color: var(--fg-muted);
    font: inherit;
    font-size: 11.5px;
    font-weight: 500;
    cursor: pointer;
    transition: background 0.12s ease, border-color 0.12s ease, color 0.12s ease;
  }

  .icon-choice:hover {
    color: var(--fg);
  }

  .icon-choice.text-choice {
    width: auto;
    padding: 0 11px;
  }

  .icon-choice.selected {
    border-color: color-mix(in srgb, var(--accent) 45%, transparent);
    background: var(--accent-soft);
    color: color-mix(in srgb, var(--accent) 72%, var(--fg));
    box-shadow: 0 0 0 2px var(--accent-ring);
  }

  .placeholder-row {
    display: flex;
    gap: 6px;
  }

  .token-btn {
    height: 24px;
    padding: 0 9px;
    border: 1px solid transparent;
    border-radius: 7px;
    background: var(--chip-bg);
    color: var(--fg-muted);
    font-family: var(--font-mono);
    font-size: 11.5px;
    cursor: pointer;
    transition: background 0.12s ease, color 0.12s ease;
  }

  .token-btn:hover {
    background: var(--accent-soft);
    color: color-mix(in srgb, var(--accent) 72%, var(--fg));
  }

  .preview-box {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 11px 12px;
    border: 1px solid var(--line-soft);
    border-radius: 12px;
    background: var(--surface-soft);
  }

  .preview-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    font-size: 11.5px;
    color: var(--fg-muted);
  }

  .sample-field {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .sample-field input {
    width: 120px;
    height: 28px;
    padding: 0 8px;
    border: 1px solid var(--field-border);
    border-radius: 8px;
    background: var(--field-bg);
    color: var(--fg);
    font: inherit;
    font-size: 11.5px;
    outline: none;
  }

  .sample-field input:focus {
    border-color: var(--accent);
    box-shadow: 0 0 0 2px var(--accent-ring);
  }

  .preview-text {
    font-family: var(--font-mono);
    font-size: 11.5px;
    line-height: 1.5;
    color: var(--fg);
    word-break: break-all;
  }

  .fallback-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
  }

  .fallback-text {
    display: flex;
    flex-direction: column;
    gap: 2px;
    font-size: 12.5px;
    color: var(--fg);
  }

  .subtitle {
    font-size: 11.5px;
    color: var(--fg-subtle);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .hotkey-row {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .usage-reset {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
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
