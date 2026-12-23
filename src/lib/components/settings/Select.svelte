<script lang="ts">
  let {
    value = $bindable(''),
    options,
    onchange,
    disabled = false,
    id,
    ariaLabel,
  }: {
    value?: string;
    options: { value: string; label: string }[];
    onchange?: (value: string) => void;
    disabled?: boolean;
    id?: string;
    ariaLabel?: string;
  } = $props();
</script>

<select
  class="select"
  {id}
  aria-label={ariaLabel}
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
    height: 34px;
    padding: 0 30px 0 11px;
    border: 1px solid var(--field-border);
    border-radius: 10px;
    background-color: var(--field-bg);
    background-image: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='10' height='6' viewBox='0 0 10 6'%3E%3Cpath d='M1 1l4 4 4-4' fill='none' stroke='%238891a6' stroke-width='1.6' stroke-linecap='round' stroke-linejoin='round'/%3E%3C/svg%3E");
    background-repeat: no-repeat;
    background-position: right 11px center;
    color: var(--fg);
    font: inherit;
    font-size: 12.5px;
    outline: none;
    appearance: none;
    transition:
      border-color 0.14s ease,
      box-shadow 0.14s ease;
  }

  .select:hover:not(:disabled) {
    border-color: var(--kbd-border);
  }

  .select:focus {
    outline: none;
    border-color: var(--accent);
    box-shadow: 0 0 0 3px var(--accent-ring);
  }

  .select:disabled {
    opacity: 0.5;
  }
</style>
