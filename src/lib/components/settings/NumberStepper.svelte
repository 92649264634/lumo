<script lang="ts">
  import { t } from '../../i18n/index.svelte.js';

  let {
    value = $bindable(0),
    min,
    max,
    step = 1,
    suffix = '',
    onchange,
    disabled = false,
  }: {
    value?: number;
    min: number;
    max: number;
    step?: number;
    suffix?: string;
    onchange?: (value: number) => void;
    disabled?: boolean;
  } = $props();

  function apply(next: number) {
    const clamped = Math.min(max, Math.max(min, next));
    if (clamped === value) return;
    value = clamped;
    onchange?.(clamped);
  }
</script>

<div class="stepper">
  <button type="button" class="step-btn" onclick={() => apply(value - step)} disabled={disabled || value <= min} aria-label={t('stepper.decrease')}>
    −
  </button>
  <span class="step-value">{value}{suffix}</span>
  <button type="button" class="step-btn" onclick={() => apply(value + step)} disabled={disabled || value >= max} aria-label={t('stepper.increase')}>
    +
  </button>
</div>

<style>
  .stepper {
    display: inline-flex;
    align-items: center;
    height: 28px;
    padding: 0 2px;
    border: 1px solid var(--kbd-border);
    border-radius: 6px;
    background: var(--field-bg);
  }

  .step-btn {
    width: 24px;
    height: 24px;
    border: none;
    border-radius: 4px;
    background: transparent;
    color: var(--fg-muted);
    font: inherit;
    font-size: 14px;
    cursor: default;
  }

  .step-btn:hover:not(:disabled) {
    background: var(--hover-bg);
    color: var(--fg);
  }

  .step-btn:disabled {
    opacity: 0.35;
  }

  .step-value {
    min-width: 48px;
    text-align: center;
    font-size: 12px;
    color: var(--fg);
    font-variant-numeric: tabular-nums;
  }
</style>
