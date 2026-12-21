<script lang="ts">
  import QuicklinkPage from './lib/settings/QuicklinkPage.svelte';
  import ClipboardPage from './lib/settings/ClipboardPage.svelte';
  import AppearancePage from './lib/settings/AppearancePage.svelte';

  type TabId = 'general' | 'quicklinks' | 'clipboard' | 'appearance' | 'about';

  const tabs: { id: TabId; label: string }[] = [
    { id: 'general', label: '通用' },
    { id: 'quicklinks', label: 'Quicklink' },
    { id: 'clipboard', label: '剪贴板' },
    { id: 'appearance', label: '外观' },
    { id: 'about', label: '关于' },
  ];

  let active = $state<TabId>('quicklinks');

  const activeLabel = $derived(tabs.find((tab) => tab.id === active)?.label ?? '');
</script>

<div class="settings">
  <aside class="sidebar">
    <div class="brand">
      <span class="brand-mark">L</span>
      <span>Lumo 设置</span>
    </div>
    <nav class="nav">
      {#each tabs as tab (tab.id)}
        <button
          type="button"
          class={['nav-item', active === tab.id && 'active']}
          onclick={() => (active = tab.id)}
        >
          {tab.label}
        </button>
      {/each}
    </nav>
  </aside>
  <main class="content">
    {#if active === 'quicklinks'}
      <QuicklinkPage />
    {:else if active === 'clipboard'}
      <ClipboardPage />
    {:else if active === 'appearance'}
      <AppearancePage />
    {:else}
      <div class="placeholder">
        <h2>{activeLabel}</h2>
        <p>该设置页将在后续里程碑提供。</p>
      </div>
    {/if}
  </main>
</div>

<style>
  .settings {
    display: flex;
    width: 100vw;
    height: 100vh;
    background: var(--bg-window);
    color: var(--fg);
  }

  .sidebar {
    display: flex;
    flex-direction: column;
    flex: none;
    width: 200px;
    padding: 18px 10px;
    border-right: 1px solid var(--separator);
    background: var(--surface-soft);
  }

  .brand {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0 8px 16px;
    font-size: 13px;
    font-weight: 600;
    color: var(--fg);
  }

  .brand-mark {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 20px;
    height: 20px;
    border-radius: 6px;
    background: var(--accent);
    color: var(--accent-text);
    font-size: 12px;
    font-weight: 700;
  }

  .nav {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .nav-item {
    height: 30px;
    padding: 0 10px;
    border: none;
    border-radius: 6px;
    background: transparent;
    color: var(--fg-muted);
    font: inherit;
    font-size: 13px;
    text-align: left;
    cursor: default;
  }

  .nav-item:hover {
    background: var(--hover-bg);
  }

  .nav-item.active {
    background: var(--sel-bg);
    color: var(--fg);
  }

  .content {
    flex: 1;
    min-width: 0;
    padding: 24px 28px;
    overflow-y: auto;
  }

  .placeholder h2 {
    margin: 0 0 8px;
    font-size: 17px;
  }

  .placeholder p {
    margin: 0;
    font-size: 13px;
    color: var(--fg-muted);
  }
</style>
