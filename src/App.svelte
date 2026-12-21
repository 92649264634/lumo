<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';

  let query = $state('');
  let inputEl = $state<HTMLInputElement | null>(null);

  $effect(() => {
    inputEl?.focus();
  });

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === 'Escape' && !e.isComposing) {
      e.preventDefault();
      void invoke('hide_launcher_cmd');
    }
  }
</script>

<svelte:window onkeydown={handleKeydown} />

<main class="shell">
  <header class="search">
    <input
      bind:this={inputEl}
      class="search-input"
      type="text"
      placeholder="搜索 Quicklink 与剪贴板…"
      bind:value={query}
      spellcheck="false"
      autocomplete="off"
    />
  </header>
  <footer class="hints">
    <span>Lumo M0</span>
  </footer>
</main>

<style>
  .shell {
    display: flex;
    flex-direction: column;
    width: 100vw;
    border-radius: var(--radius);
    border: 1px solid var(--border);
    background: rgba(24, 24, 28, 0.55);
    overflow: hidden;
  }

  .search {
    display: flex;
    align-items: center;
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
    caret-color: var(--accent);
  }

  .search-input::placeholder {
    color: var(--fg-subtle);
  }

  .hints {
    display: flex;
    align-items: center;
    height: 28px;
    padding: 0 14px;
    color: var(--fg-subtle);
    font-size: 11px;
  }
</style>
