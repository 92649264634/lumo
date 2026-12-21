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

<select
  class="select"
  value={value}
  onchange={(event) => {
    const next = event.currentTarget.value;
    value = next;
    onchange?.(next);
  }}
  {disabled}
>
  {#each options as option (option.value)}
    <option value={option.value}>{option.label}</option>
  {/each}
</select>

<style>
  .select {
    height: 28px;
    padding: 0 8px;
    border: 1px solid var(--kbd-border);
    border-radius: 6px;
    background: var(--field-bg);
    color: var(--fg);
    font: inherit;
    font-size: 12px;
    outline: none;
  }

  .select:focus {
    border-color: var(--accent);
  }

  .select:disabled {
    opacity: 0.5;
  }
</style>
