<script lang="ts">
  let {
    value = $bindable(''),
    options,
    onchange,
    disabled = false,
  }: {
    value?: string;
    options: { value: string; label: string }[];
    onchange?: (value: string) => void;
    disabled?: boolean;
  } = $props();
</script>

<div class="segmented" role="tablist">
  {#each options as option (option.value)}
    <button
      type="button"
      class={['segment', value === option.value && 'active']}
      onclick={() => {
        value = option.value;
        onchange?.(option.value);
      }}
      {disabled}
    >
      {option.label}
    </button>
  {/each}
</div>

<style>
  .segmented {
    display: inline-flex;
    align-self: flex-start;
    gap: 2px;
    padding: 3px;
    border: 1px solid var(--field-border);
    border-radius: 10px;
    background: var(--field-bg);
  }

  .segment {
    height: 26px;
    padding: 0 14px;
    border: none;
    border-radius: 7px;
    background: transparent;
    color: var(--fg-muted);
    font: inherit;
    font-size: 12.5px;
    font-weight: 500;
    cursor: default;
    transition: background 0.12s ease, color 0.12s ease, box-shadow 0.12s ease;
  }

  .segment:hover:not(.active):not(:disabled) {
    color: var(--fg);
  }

  .segment.active {
    background: var(--active-pill);
    color: var(--fg);
    box-shadow: var(--active-pill-shadow);
  }

  .segment:disabled {
    opacity: 0.5;
  }
</style>
