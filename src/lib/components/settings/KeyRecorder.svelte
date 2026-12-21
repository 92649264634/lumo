<script lang="ts">
  import { onDestroy } from 'svelte';
  import { eventToAccelerator, formatAccelerator, isModifierKey } from '../../hotkey';
  import { t } from '../../i18n/index.svelte.js';
  import { api } from '../../services/ipc';

  let {
    value,
    onchange,
    disabled = false,
  }: {
    value: string;
    onchange: (accelerator: string) => void;
    disabled?: boolean;
  } = $props();

  let recording = $state(false);
  let invalidHint = $state(false);
  let suspended = false;

  async function startRecording() {
    if (disabled) return;
    if (recording) {
      await cancelRecording();
      return;
    }
    recording = true;
    invalidHint = false;
    suspended = true;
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
    await resumeHotkeys();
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
    recording = false;
    invalidHint = false;
    await resumeHotkeys();
    onchange(accelerator);
  }

  function handleWindowBlur() {
    if (recording) void cancelRecording();
  }

  onDestroy(() => {
    if (suspended) void resumeHotkeys();
  });
</script>

<svelte:window onkeydown={handleKeydown} onblur={handleWindowBlur} />

<div class="recorder">
  <button
    type="button"
    class={['key-button', recording && 'recording']}
    onclick={startRecording}
    {disabled}
  >
    {recording ? t('general.hotkeyRecording') : formatAccelerator(value)}
  </button>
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
    min-width: 110px;
    height: 28px;
    padding: 0 10px;
    border: 1px solid var(--kbd-border);
    border-radius: 6px;
    background: var(--chip-bg);
    color: var(--fg);
    font: inherit;
    font-family: var(--font-mono);
    font-size: 12px;
    cursor: default;
  }

  .key-button:hover:not(:disabled) {
    background: var(--hover-bg);
  }

  .key-button.recording {
    border-color: var(--accent);
    color: var(--accent);
    font-family: var(--font-ui);
  }

  .key-button:disabled {
    opacity: 0.5;
  }

  .invalid-hint {
    max-width: 260px;
    font-size: 11px;
    color: var(--accent-danger);
  }
</style>
