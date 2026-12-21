<script lang="ts">
  let {
    value = $bindable(''),
    ref = $bindable<HTMLInputElement | null>(null),
    placeholder = '',
    oninput,
  }: {
    value?: string;
    ref?: HTMLInputElement | null;
    placeholder?: string;
    oninput?: () => void;
  } = $props();
</script>

<header class="search">
  <input
    bind:this={ref}
    class="search-input"
    type="text"
    {placeholder}
    bind:value
    {oninput}
    spellcheck="false"
    autocomplete="off"
    autocapitalize="off"
  />
</header>

<style>
  .search {
    display: flex;
    align-items: center;
    flex: none;
    height: 48px;
    padding: 0 14px;
    border-bottom: 1px solid rgba(255, 255, 255, 0.08);
  }

  .search-input {
    width: 100%;
    border: none;
    outline: none;
    background: transparent;
    color: var(--fg);
    font: inherit;
    font-size: 15px;
    line-height: 20px;
    caret-color: var(--accent);
  }

  .search-input::placeholder {
    color: var(--fg-subtle);
  }
</style>
