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
    height: 34px;
    padding: 0 3px;
    border: 1px solid var(--field-border);
    border-radius: 10px;
    background: var(--field-bg);
  }

  .step-btn {
    width: 28px;
    height: 28px;
    border: none;
    border-radius: 7px;
    background: transparent;
    color: var(--fg-muted);
    font: inherit;
    font-size: 14px;
    cursor: pointer;
    transition:
      background 0.12s ease,
      color 0.12s ease;
  }

  .step-btn:hover:not(:disabled) {
    background: var(--hover-bg);
    color: var(--fg);
  }

  .step-btn:disabled {
    opacity: 0.35;
  }

  .step-value {
    min-width: 54px;
    text-align: center;
    font-size: 12.5px;
    font-variant-numeric: tabular-nums;
    color: var(--fg);
  }
</style>
