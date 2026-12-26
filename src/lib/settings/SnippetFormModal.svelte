<script lang="ts">
  import { tick, untrack } from 'svelte';
  import Modal from '../components/settings/Modal.svelte';
  import FormField from '../components/settings/FormField.svelte';
  import TextField from '../components/settings/TextField.svelte';
  import Button from '../components/settings/Button.svelte';
  import { api, errorText } from '../services/ipc';
  import { t } from '../i18n/index.svelte.js';
  import type { Snippet, SnippetInput } from '../bindings';

  let {
    editing,
    onclose,
    onsaved,
  }: {
    editing: Snippet | null;
    onclose: () => void;
    onsaved: () => Promise<void> | void;
  } = $props();

  interface FormErrors {
    title?: string;
    keyword?: string;
    content?: string;
  }

  const initialEditing = untrack(() => editing);
  const editingId = $derived(editing?.id ?? null);

  let formTitle = $state(initialEditing?.title ?? '');
  let formKeyword = $state(initialEditing?.keyword ?? '');
  let formContent = $state(initialEditing?.content ?? '');
  let formError = $state<string | null>(null);
  let errors = $state<FormErrors>({});
  let saving = $state(false);

  let titleInputEl = $state<HTMLInputElement | HTMLTextAreaElement | null>(null);
  let keywordInputEl = $state<HTMLInputElement | HTMLTextAreaElement | null>(null);
  let contentInputEl = $state<HTMLInputElement | HTMLTextAreaElement | null>(null);

  const dirty = $derived(
    formTitle !== (initialEditing?.title ?? '') ||
      formKeyword !== (initialEditing?.keyword ?? '') ||
      formContent !== (initialEditing?.content ?? ''),
  );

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
    const title = formTitle.trim();
    if (!title) next.title = t('snippet.validation.nameRequired');
    else if (Array.from(title).length > 120) next.title = t('snippet.validation.nameTooLong');
    const keyword = formKeyword.trim();
    if (keyword && Array.from(keyword).length > 32) {
      next.keyword = t('snippet.validation.keywordTooLong');
    }
    if (!formContent.trim()) next.content = t('snippet.validation.contentRequired');
    else if (Array.from(formContent).length > 100000) {
      next.content = t('snippet.validation.contentTooLong');
    }
    return next;
  }

  async function focusFieldError(field: keyof FormErrors) {
    await tick();
    const el =
      field === 'title' ? titleInputEl : field === 'keyword' ? keywordInputEl : contentInputEl;
    if (!el) return;
    el.closest('.form-field')?.scrollIntoView({ block: 'nearest' });
    el.focus();
  }

  async function focusFirstError(next: FormErrors) {
    const field: keyof FormErrors | null = next.title
      ? 'title'
      : next.keyword
        ? 'keyword'
        : next.content
          ? 'content'
          : null;
    if (field) await focusFieldError(field);
  }

  function fieldForServerError(message: string): keyof FormErrors | null {
    if (message.includes('名称')) return 'title';
    if (message.includes('触发词')) return 'keyword';
    if (message.includes('内容')) return 'content';
    return null;
  }

  function closeModal() {
    if (saving) return;
    onclose();
  }

  function insertVariable(token: string) {
    const el = contentInputEl;
    if (!el) {
      formContent = `${formContent}${token}`;
      return;
    }
    const start = el.selectionStart ?? formContent.length;
    const end = el.selectionEnd ?? start;
    formContent = `${formContent.slice(0, start)}${token}${formContent.slice(end)}`;
    clearError('content');
    void tick().then(() => {
      el.focus();
      const pos = start + token.length;
      el.setSelectionRange(pos, pos);
    });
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
    const input: SnippetInput = {
      title: formTitle.trim(),
      keyword: formKeyword.trim() || null,
      content: formContent,
    };
    try {
      if (editingId) {
        await api.snippetUpdate(editingId, input);
      } else {
        await api.snippetCreate(input);
      }
      await onsaved();
    } catch (err) {
      const message = errorText(err);
      const field = fieldForServerError(message);
      if (field) {
        formError = null;
        errors = { ...errors, [field]: message };
        void focusFieldError(field);
      } else {
        formError = message;
      }
    } finally {
      saving = false;
    }
  }
</script>

<Modal
  title={editingId ? t('snippet.modal.edit') : t('snippet.modal.create')}
  onclose={closeModal}
  closeOnOverlay={!dirty}
  width="560px"
>
  {#if formError}
    <div class="form-error" role="alert">{formError}</div>
  {/if}

  <FormField id="sn-title" label={t('snippet.field.name')} error={errors.title}>
    <TextField
      id="sn-title"
      bind:value={formTitle}
      placeholder={t('snippet.field.namePlaceholder')}
      invalid={Boolean(errors.title)}
      ariaDescribedby={describedBy('sn-title', false, Boolean(errors.title))}
      oninput={() => clearError('title')}
      onready={(el) => (titleInputEl = el)}
    />
  </FormField>

  <FormField
    id="sn-keyword"
    label={t('snippet.field.keyword')}
    hint={t('snippet.field.keywordHint')}
    error={errors.keyword}
  >
    <TextField
      id="sn-keyword"
      bind:value={formKeyword}
      placeholder={t('snippet.field.keywordPlaceholder')}
      invalid={Boolean(errors.keyword)}
      ariaDescribedby={describedBy('sn-keyword', true, Boolean(errors.keyword))}
      oninput={() => clearError('keyword')}
      onready={(el) => (keywordInputEl = el)}
    />
  </FormField>

  <FormField
    id="sn-content"
    label={t('snippet.field.content')}
    hint={t('snippet.field.contentHint')}
    error={errors.content}
  >
    <TextField
      id="sn-content"
      bind:value={formContent}
      multiline
      rows={8}
      placeholder={t('snippet.field.contentPlaceholder')}
      invalid={Boolean(errors.content)}
      ariaDescribedby={describedBy('sn-content', true, Boolean(errors.content))}
      oninput={() => clearError('content')}
      onready={(el) => (contentInputEl = el)}
    />
    <div class="placeholder-row" role="group" aria-label={t('snippet.variablesLabel')}>
      <button type="button" class="token-btn" onclick={() => insertVariable('{date}')}>
        {'{date}'}
      </button>
      <button type="button" class="token-btn" onclick={() => insertVariable('{time}')}>
        {'{time}'}
      </button>
      <button type="button" class="token-btn" onclick={() => insertVariable('{clipboard}')}>
        {'{clipboard}'}
      </button>
    </div>
  </FormField>

  {#snippet footer()}
    <Button onclick={closeModal} disabled={saving}>{t('common.cancel')}</Button>
    <Button variant="primary" onclick={() => void save()} disabled={saving}>
      {saving ? t('common.saving') : t('common.save')}
    </Button>
  {/snippet}
</Modal>

<style>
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

  .form-error {
    padding: 8px 11px;
    border-radius: 10px;
    background: color-mix(in srgb, var(--accent-danger) 9%, transparent);
    font-size: 12px;
    line-height: 1.5;
    color: var(--accent-danger);
  }
</style>
