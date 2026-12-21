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
    padding: 2px;
    border: 1px solid var(--kbd-border);
    border-radius: 7px;
    background: var(--field-bg);
  }

  .segment {
    height: 24px;
    padding: 0 12px;
    border: none;
    border-radius: 5px;
    background: transparent;
    color: var(--fg-muted);
    font: inherit;
    font-size: 12px;
    cursor: default;
  }

  .segment.active {
    background: var(--sel-bg);
    color: var(--fg);
  }

  .segment:disabled {
    opacity: 0.5;
  }
</style>
