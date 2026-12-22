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
    height: 32px;
    padding: 0 28px 0 10px;
    border: 1px solid var(--field-border);
    border-radius: 9px;
    background-color: var(--field-bg);
    background-image: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='10' height='6' viewBox='0 0 10 6'%3E%3Cpath d='M1 1l4 4 4-4' fill='none' stroke='%238a8a93' stroke-width='1.6' stroke-linecap='round' stroke-linejoin='round'/%3E%3C/svg%3E");
    background-repeat: no-repeat;
    background-position: right 10px center;
    color: var(--fg);
    font: inherit;
    font-size: 12.5px;
    outline: none;
    appearance: none;
    transition: border-color 0.12s ease, box-shadow 0.12s ease;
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
