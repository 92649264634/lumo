<script lang="ts">
  import { onDestroy } from 'svelte';
  import { eventToAccelerator, formatAccelerator, isModifierKey } from '../../hotkey';
  import { t } from '../../i18n/index.svelte.js';
  import { api } from '../../services/ipc';

  let {
    value,
    onchange,
    onclear,
    placeholder = '',
    disabled = false,
  }: {
    value: string;
    onchange: (accelerator: string) => void;
    onclear?: () => void;
    placeholder?: string;
    disabled?: boolean;
  } = $props();

  let recording = $state(false);
  let invalidHint = $state(false);
  let suspended = false;

  // 对齐 asyar useShortcutCapture：录制期间在 window 捕获阶段挂监听，先于页面其他
  // handler 拿到按键并 preventDefault + stopPropagation，Alt 等系统键也不外泄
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
    if (disabled) return;
    if (recording) {
      await cancelRecording();
      return;
    }
    recording = true;
    invalidHint = false;
    suspended = true;
    attachListeners();
    try {
      // 录制期间临时注销全局热键，避免按下现有热键时触发唤起启动器
      await api.hotkeysSuspend();
    } catch (err) {
      console.error('hotkeys_suspend failed', err);
    }
  }

  async function resumeHotkeys() {
    if (!suspended) return;
    suspended = false;
    try {
      await api.hotkeysResume();
    } catch (err) {
      console.error('hotkeys_resume failed', err);
    }
  }

  async function cancelRecording() {
    recording = false;
    invalidHint = false;
    detachListeners();
    await resumeHotkeys();
  }

  async function completeRecording(accelerator: string) {
    recording = false;
    invalidHint = false;
    detachListeners();
    await resumeHotkeys();
    onchange(accelerator);
  }

  async function handleKeydown(event: KeyboardEvent) {
    if (!recording) return;
    event.preventDefault();
    event.stopPropagation();
    if (event.key === 'Escape') {
      await cancelRecording();
      return;
    }
    if (isModifierKey(event)) return;
    const accelerator = eventToAccelerator(event);
    if (!accelerator) {
      invalidHint = true;
      return;
    }
    await completeRecording(accelerator);
  }

  function handleKeyup(event: KeyboardEvent) {
    if (!recording) return;
    event.preventDefault();
    event.stopPropagation();
    // Windows 会在到达 WebView2 前吞掉 Space 的 keydown（Ctrl/Alt+Space），keyup 仍会送达
    if (event.key === 'Escape' || isModifierKey(event)) return;
    const accelerator = eventToAccelerator(event);
    if (accelerator) void completeRecording(accelerator);
  }

  function handleWindowBlur() {
    if (recording) void cancelRecording();
  }

  onDestroy(() => {
    detachListeners();
    if (suspended) void resumeHotkeys();
  });
</script>

<div class="recorder">
  <button
    type="button"
    class={['key-button', recording && 'recording']}
    onclick={startRecording}
    {disabled}
  >
    {recording
      ? t('general.hotkeyRecording')
      : value
        ? formatAccelerator(value)
        : placeholder}
  </button>
  {#if value && onclear}
    <button type="button" class="key-clear" onclick={onclear} disabled={disabled} aria-label={t('common.clear')}>
      ×
    </button>
  {/if}
  {#if invalidHint}
    <span class="invalid-hint">{t('general.hotkeyInvalid')}</span>
  {/if}
</div>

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
    border-radius: 9px;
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
    border-radius: 9px;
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

  .invalid-hint {
    max-width: 260px;
    font-size: 12px;
    color: var(--accent-danger);
  }
</style>
