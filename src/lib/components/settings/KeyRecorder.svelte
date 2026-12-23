<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import { listen } from '@tauri-apps/api/event';
  import { eventToAccelerator, formatAccelerator, isModifierKey } from '../../hotkey';
  import { t } from '../../i18n/index.svelte.js';
  import { api, errorText } from '../../services/ipc';
  import { IS_MAC, IS_WINDOWS } from '../../platform';
  import type { RecorderConflict } from '../../types';
  import Modal from './Modal.svelte';
  import { showSettingsToast } from '../../settings/toast.svelte.js';

  type NativeCapturePayload =
    | { kind: 'modifiers'; modifiers: string[] }
    | { kind: 'captured'; accelerator: string }
    | { kind: 'invalid' }
    | { kind: 'cancel' };

  let {
    value,
    onchange,
    onclear,
    placeholder = '',
    disabled = false,
    checkConflict,
    onReplace,
  }: {
    value: string;
    onchange: (accelerator: string) => void;
    onclear?: () => void;
    placeholder?: string;
    disabled?: boolean;
    checkConflict?: (accelerator: string) => Promise<RecorderConflict | null>;
    onReplace?: (accelerator: string, conflict: RecorderConflict) => Promise<boolean>;
  } = $props();

  let recording = $state(false);
  let modifierPreview = $state('');
  let conflict = $state<RecorderConflict | null>(null);
  let pendingAccelerator = $state<string | null>(null);
  let conflictError = $state<string | null>(null);
  let replacing = $state(false);
  let nativeCapture = false;
  let suspendedGlobally = false;
  let starting = false;
  let captureGeneration = 0;
  let captureError = $state<string | null>(null);
  let permissionPrompt = $state(false);
  let unlistenCapture: (() => void) | null = null;

  const MODIFIER_LABELS: Record<string, string> = IS_MAC
    ? { Control: '⌃', Alt: '⌥', Shift: '⇧', Meta: '⌘' }
    : { Control: 'Ctrl', Alt: 'Alt', Shift: 'Shift', Meta: 'Win' };

  function formatModifierTokens(tokens: string[]): string {
    return tokens
      .map((token) => MODIFIER_LABELS[token] ?? token)
      .join(IS_MAC ? '' : '+');
  }

  function isPermissionError(message: string): boolean {
    return /辅助功能|accessibility/i.test(message);
  }

  function modifiersPreview(event: KeyboardEvent): string {
    const parts: string[] = [];
    if (event.ctrlKey) parts.push(IS_MAC ? '⌃' : 'Ctrl');
    if (event.altKey) parts.push(IS_MAC ? '⌥' : 'Alt');
    if (event.shiftKey) parts.push(IS_MAC ? '⇧' : 'Shift');
    if (event.metaKey) parts.push(IS_MAC ? '⌘' : 'Win');
    return parts.join(IS_MAC ? '' : '+');
  }

  // 录制期间在 window 捕获阶段挂监听，先于页面其他 handler 拿到按键并 preventDefault + stopPropagation
  function attachListeners() {
    window.addEventListener('keydown', handleKeydown, true);
    window.addEventListener('keyup', handleKeyup, true);
    window.addEventListener('blur', handleWindowBlur);
  }

  function detachListeners() {
    window.removeEventListener('keydown', handleKeydown, true);
    window.removeEventListener('keyup', handleKeyup, true);
    window.removeEventListener('blur', handleWindowBlur);
  }

  async function startRecording() {
    if (disabled || starting) return;
    if (recording) {
      cancelRecording('toggle');
      return;
    }
    starting = true;
    const generation = ++captureGeneration;
    try {
      // 仅在录制期间挂起 Lumo 全局热键（设置窗口打开不再影响热键）
      await api.hotkeysSuspend();
      suspendedGlobally = true;
    } catch (err) {
      starting = false;
      showSettingsToast(errorText(err), 'error');
      return;
    }
    starting = false;
    if (generation !== captureGeneration) {
      void releaseGlobalHotkeysAsync();
      return;
    }
    conflict = null;
    pendingAccelerator = null;
    conflictError = null;
    captureError = null;
    modifierPreview = '';
    recording = true;
    // DOM 监听始终挂载作为降级路径；原生捕获生效时事件会在系统层被吞掉
    attachListeners();
    void api.setHotkeyRecording(true).catch(() => {});
    void api.frontendLog('info', 'keyrecorder: start').catch(() => {});
    try {
      await api.hotkeyCaptureStart();
      if (generation !== captureGeneration || !recording) {
        void api.hotkeyCaptureStop().catch(() => {});
        return;
      }
      nativeCapture = true;
      void api.frontendLog('info', 'keyrecorder: native capture active').catch(() => {});
    } catch (err) {
      const message = errorText(err);
      void api
        .frontendLog('warn', `keyrecorder: native capture failed: ${message}`)
        .catch(() => {});
      if (isPermissionError(message)) {
        cancelRecording('permission');
        captureError = message;
        permissionPrompt = true;
        return;
      }
      captureError = message;
      showSettingsToast(t('general.hotkeyNativeUnavailable', { error: message }), 'error');
    }
  }

  async function openPermissionSettings() {
    permissionPrompt = false;
    try {
      await api.openAccessibilitySettings();
    } catch (err) {
      showSettingsToast(errorText(err), 'error');
    }
  }

  async function useWindowFallback() {
    permissionPrompt = false;
    if (recording) return;
    const generation = ++captureGeneration;
    try {
      await api.hotkeysSuspend();
      suspendedGlobally = true;
    } catch (err) {
      showSettingsToast(errorText(err), 'error');
      return;
    }
    if (generation !== captureGeneration) {
      void releaseGlobalHotkeysAsync();
      return;
    }
    conflict = null;
    pendingAccelerator = null;
    conflictError = null;
    modifierPreview = '';
    recording = true;
    attachListeners();
    void api.setHotkeyRecording(true).catch(() => {});
    void api.frontendLog('info', `keyrecorder: window fallback (${generation})`).catch(() => {});
  }

  async function stopNativeCaptureAsync() {
    if (!nativeCapture) return;
    nativeCapture = false;
    try {
      await api.hotkeyCaptureStop();
    } catch (err) {
      console.error('hotkey_capture_stop failed', err);
    }
  }

  async function releaseGlobalHotkeysAsync() {
    if (!suspendedGlobally) return;
    suspendedGlobally = false;
    try {
      await api.hotkeysResume();
    } catch (err) {
      console.error('hotkeys_resume failed', err);
    }
  }

  function cancelRecording(reason: string) {
    if (!recording) return;
    captureGeneration++;
    recording = false;
    modifierPreview = '';
    detachListeners();
    void api.setHotkeyRecording(false).catch(() => {});
    void api.frontendLog('info', `keyrecorder: cancel (${reason})`).catch(() => {});
    void (async () => {
      await stopNativeCaptureAsync();
      await releaseGlobalHotkeysAsync();
    })();
  }

  function completeRecording(accelerator: string) {
    captureGeneration++;
    recording = false;
    modifierPreview = '';
    detachListeners();
    void api.setHotkeyRecording(false).catch(() => {});
    void api.frontendLog('info', `keyrecorder: captured ${accelerator}`).catch(() => {});
    void (async () => {
      await stopNativeCaptureAsync();
      await releaseGlobalHotkeysAsync();
      await submitAccelerator(accelerator);
    })();
  }

  function handleNativeCapture(event: { payload: NativeCapturePayload }) {
    if (!recording) return;
    const payload = event.payload;
    if (payload.kind === 'modifiers') {
      modifierPreview = formatModifierTokens(payload.modifiers);
      return;
    }
    if (payload.kind === 'cancel') {
      cancelRecording('native-escape');
      return;
    }
    if (payload.kind === 'invalid') {
      showSettingsToast(t('general.hotkeyInvalid'), 'error');
      return;
    }
    if (payload.kind === 'captured') {
      completeRecording(payload.accelerator);
    }
  }

  async function submitAccelerator(accelerator: string) {
    if (checkConflict) {
      try {
        const found = await checkConflict(accelerator);
        if (found) {
          pendingAccelerator = accelerator;
          conflict = found;
          conflictError = null;
          return;
        }
      } catch (err) {
        void api
          .frontendLog('warn', `keyrecorder: conflict check failed ${String(err)}`)
          .catch(() => {});
      }
    }
    onchange(accelerator);
  }

  async function resolveReplace() {
    if (!conflict || !pendingAccelerator || !onReplace || replacing) return;
    replacing = true;
    conflictError = null;
    const accelerator = pendingAccelerator;
    try {
      const ok = await onReplace(accelerator, conflict);
      if (!ok) {
        conflictError = t('common.retry');
        return;
      }
      conflict = null;
      pendingAccelerator = null;
      onchange(accelerator);
    } catch (err) {
      conflictError = errorText(err);
    } finally {
      replacing = false;
    }
  }

  function dismissConflict() {
    conflict = null;
    pendingAccelerator = null;
    conflictError = null;
  }

  function handleClear() {
    dismissConflict();
    onclear?.();
  }

  function handleKeydown(event: KeyboardEvent) {
    if (!recording) return;
    event.preventDefault();
    event.stopPropagation();
    modifierPreview = modifiersPreview(event);
    if (event.key === 'Escape') {
      cancelRecording('escape');
      return;
    }
    if (isModifierKey(event)) return;
    const accelerator = eventToAccelerator(event);
    if (!accelerator) {
      showSettingsToast(t('general.hotkeyInvalid'), 'error');
      return;
    }
    completeRecording(accelerator);
  }

  function handleKeyup(event: KeyboardEvent) {
    if (!recording) return;
    event.preventDefault();
    event.stopPropagation();
    modifierPreview = modifiersPreview(event);
    // macOS 以 keydown 为准；仅 Windows 需要 keyup 兜底（Space 的 keydown 可能被系统吞掉）
    if (IS_MAC || event.key === 'Escape' || isModifierKey(event)) return;
    const accelerator = eventToAccelerator(event);
    if (accelerator) completeRecording(accelerator);
  }

  // Windows：松开 Alt 会激活窗口系统菜单（盖住设置页）；即使录制已结束也要拦住 Alt keyup
  function handleWindowKeyup(event: KeyboardEvent) {
    if (!IS_WINDOWS) return;
    if (!recording && event.key !== 'Alt') return;
    event.preventDefault();
    event.stopPropagation();
  }

  function friendlyFrontmostApp(app: string | null): string {
    if (!app) return t('general.hotkeyInterrupted');
    if (/universalAccessAuthWarn|SecurityAgent|UserNotificationCenter|System Settings|System Preferences/i.test(app)) {
      return t('general.hotkeyInterruptedPermission');
    }
    return t('general.hotkeyInterruptedBy', { app });
  }

  function handleWindowBlur() {
    if (!recording) return;
    cancelRecording('blur');
    void (async () => {
      try {
        const app = await api.frontmostApp();
        const message = friendlyFrontmostApp(app);
        showSettingsToast(message, 'error');
        void api
          .frontendLog('warn', `keyrecorder: interrupted by ${app ?? 'unknown'}`)
          .catch(() => {});
      } catch {
        showSettingsToast(t('general.hotkeyInterrupted'), 'error');
      }
    })();
  }

  onMount(() => {
    void listen<NativeCapturePayload>('hotkey://capture', handleNativeCapture).then((unlisten) => {
      unlistenCapture = unlisten;
    });
  });

  onDestroy(() => {
    captureGeneration++;
    detachListeners();
    if (unlistenCapture) {
      unlistenCapture();
      unlistenCapture = null;
    }
    if (nativeCapture) {
      nativeCapture = false;
      void api.hotkeyCaptureStop().catch(() => {});
    }
    if (recording) {
      recording = false;
      void api.setHotkeyRecording(false).catch(() => {});
    }
    if (suspendedGlobally) {
      suspendedGlobally = false;
      void api.hotkeysResume().catch(() => {});
    }
  });
</script>

<svelte:window onkeyup={handleWindowKeyup} />

<div class="recorder">
  <button
    type="button"
    class={['key-button', recording && 'recording']}
    onclick={() => void startRecording()}
    {disabled}
  >
    {recording
      ? modifierPreview
        ? `${modifierPreview}…`
        : t('general.hotkeyRecording')
      : value
        ? formatAccelerator(value)
        : placeholder}
  </button>
  {#if value && onclear}
    <button
      type="button"
      class="key-clear"
      onclick={handleClear}
      disabled={disabled}
      aria-label={t('common.clear')}
    >
      ×
    </button>
  {/if}
  {#if captureError}
    <span class="recorder-warn-wrap">
      <button
        type="button"
        class="recorder-warn"
        aria-label={t('general.hotkeyNativeUnavailable', { error: captureError })}
      >
        !
      </button>
      <span class="recorder-tip" role="tooltip">
        {t('general.hotkeyNativeUnavailable', { error: captureError })}
      </span>
    </span>
  {/if}
</div>

{#if permissionPrompt}
  <Modal
    title={t('general.hotkeyPermissionTitle')}
    onclose={() => (permissionPrompt = false)}
    width="420px"
  >
    <p class="conflict-text">{t('general.hotkeyPermissionDesc')}</p>
    {#if import.meta.env.DEV}
      <p class="conflict-hint">{t('general.hotkeyDevPermissionHint')}</p>
    {/if}
    {#snippet footer()}
      <button type="button" class="conflict-btn" onclick={() => (permissionPrompt = false)}>
        {t('common.cancel')}
      </button>
      <button type="button" class="conflict-btn" onclick={useWindowFallback}>
        {t('general.hotkeyPermissionFallback')}
      </button>
      <button type="button" class="conflict-btn primary" onclick={() => void openPermissionSettings()}>
        {t('general.hotkeyPermissionOpen')}
      </button>
    {/snippet}
  </Modal>
{/if}

{#if conflict && pendingAccelerator}
  <Modal title={t('hotkey.conflictTitle')} onclose={dismissConflict} width="380px">
    <p class="conflict-text">
      {t('hotkey.conflict', {
        shortcut: formatAccelerator(pendingAccelerator),
        name: conflict.label,
      })}
    </p>
    {#if !conflict.replaceable}
      <p class="conflict-hint">{t('hotkey.notReplaceable')}</p>
    {/if}
    {#if conflictError}
      <p class="conflict-error">{conflictError}</p>
    {/if}
    {#snippet footer()}
      <button type="button" class="conflict-btn" disabled={replacing} onclick={dismissConflict}>
        {t('common.cancel')}
      </button>
      {#if conflict?.replaceable && onReplace}
        <button
          type="button"
          class="conflict-btn primary"
          disabled={replacing}
          onclick={() => void resolveReplace()}
        >
          {t('hotkey.replace')}
        </button>
      {/if}
    {/snippet}
  </Modal>
{/if}

<style>
  .recorder {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .key-button {
    min-width: 128px;
    height: 34px;
    padding: 0 12px;
    border: 1px solid var(--field-border);
    border-radius: 10px;
    background: var(--field-bg);
    color: var(--fg);
    font: inherit;
    font-family: var(--font-mono);
    font-size: 12px;
    cursor: pointer;
    transition: background 0.12s ease, border-color 0.12s ease, box-shadow 0.12s ease;
  }

  .key-button:hover:not(:disabled) {
    background: var(--hover-bg);
    border-color: var(--kbd-border);
  }

  .key-button.recording {
    border-color: var(--accent);
    background: var(--accent-soft);
    color: var(--accent);
    box-shadow: 0 0 0 3px var(--accent-ring);
    font-family: var(--font-ui);
  }

  .key-button:disabled {
    opacity: 0.5;
  }

  .key-clear {
    width: 30px;
    height: 34px;
    border: 1px solid transparent;
    border-radius: 10px;
    background: transparent;
    color: var(--fg-muted);
    font-size: 14px;
    cursor: pointer;
    transition: background 0.12s ease, color 0.12s ease;
  }

  .key-clear:hover:not(:disabled) {
    background: var(--hover-bg);
    color: var(--accent-danger);
  }

  .key-clear:disabled {
    opacity: 0.45;
  }

  .recorder-warn-wrap {
    position: relative;
    display: inline-flex;
    align-items: center;
    flex: none;
  }

  .recorder-warn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 18px;
    height: 18px;
    padding: 0;
    border: none;
    border-radius: 50%;
    background: var(--warning-bg, rgba(245, 158, 11, 0.14));
    color: var(--warning-fg, #9a5b00);
    font: inherit;
    font-size: 11px;
    font-weight: 700;
    cursor: pointer;
  }

  .recorder-tip {
    position: absolute;
    top: calc(100% + 7px);
    right: -4px;
    z-index: 90;
    width: max-content;
    max-width: 300px;
    padding: 7px 9px;
    border: 1px solid var(--line-soft);
    border-radius: 10px;
    background: var(--bg-card);
    color: var(--fg);
    font-size: 11px;
    font-weight: 400;
    line-height: 1.5;
    white-space: normal;
    box-shadow: 0 8px 22px -8px var(--shadow-color);
    opacity: 0;
    visibility: hidden;
    pointer-events: none;
  }

  .recorder-warn-wrap:hover .recorder-tip,
  .recorder-warn:focus-visible + .recorder-tip {
    opacity: 1;
    visibility: visible;
  }

  .conflict-text {
    margin: 0;
    font-size: 12.5px;
    line-height: 1.55;
    color: var(--fg);
  }

  .conflict-hint {
    margin: 0;
    font-size: 11.5px;
    line-height: 1.5;
    color: var(--fg-muted);
  }

  .conflict-btn {
    height: 26px;
    padding: 0 10px;
    border: 1px solid var(--field-border);
    border-radius: 8px;
    background: var(--bg-card);
    color: var(--fg);
    font: inherit;
    font-size: 11.5px;
    cursor: pointer;
  }

  .conflict-btn:hover:not(:disabled) {
    background: var(--hover-bg);
  }

  .conflict-btn.primary {
    border-color: transparent;
    background: var(--accent);
    color: var(--accent-text);
    font-weight: 600;
  }

  .conflict-btn:disabled {
    opacity: 0.5;
  }

  .conflict-error {
    margin: 0;
    font-size: 11.5px;
    color: var(--accent-danger);
  }
</style>
