<script lang="ts">
  import { eventToAccelerator, formatAccelerator, isModifierKey } from '../../hotkey';
  import { t } from '../../i18n/index.svelte.js';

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

  function startRecording() {
    if (disabled) return;
    recording = true;
    invalidHint = false;
  }

  function handleKeydown(event: KeyboardEvent) {
    if (!recording) return;
    event.preventDefault();
    event.stopPropagation();
    if (event.key === 'Escape') {
      recording = false;
      invalidHint = false;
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
    onchange(accelerator);
  }
</script>

<svelte:window onkeydown={handleKeydown} />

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
