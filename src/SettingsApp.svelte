<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { listen } from '@tauri-apps/api/event';
  import { api } from './lib/services/ipc';
  import { t } from './lib/i18n/index.svelte.js';
  import { IS_MAC } from './lib/platform';
  import { splitHighlight } from './lib/search';
  import Icon from './lib/components/Icon.svelte';
  import SidebarIcon from './lib/components/SidebarIcon.svelte';
  import SettingsToastHost from './lib/components/settings/SettingsToastHost.svelte';
  import QuicklinkPage from './lib/settings/QuicklinkPage.svelte';
  import ClipboardPage from './lib/settings/ClipboardPage.svelte';
  import AppearancePage from './lib/settings/AppearancePage.svelte';
  import GeneralPage from './lib/settings/GeneralPage.svelte';
  import AboutPage from './lib/settings/AboutPage.svelte';
  import LicensePage from './lib/settings/LicensePage.svelte';
  import OnboardingView from './lib/settings/OnboardingView.svelte';
  import FolderSyncPage from './lib/settings/FolderSyncPage.svelte';
  import {
    searchSettings,
    type SettingsIndexEntry,
    type SettingsTabId,
  } from './lib/settings/settingsIndex';
  import type { IconName } from './lib/types';

  interface TabDef {
    id: SettingsTabId;
    labelKey: string;
    icon: IconName;
    tint: string;
    ink?: string;
  }

  const GROUPS: { titleKey: string; tabs: TabDef[] }[] = [
    {
      titleKey: 'nav.group.basic',
      tabs: [
        {
          id: 'general',
          labelKey: 'nav.general',
          icon: 'sliders',
          tint: 'linear-gradient(145deg, #5b9dff, #2563eb)',
        },
        {
          id: 'appearance',
          labelKey: 'nav.appearance',
          icon: 'palette',
          tint: 'linear-gradient(145deg, #c084fc, #7c3aed)',
        },
      ],
    },
    {
      titleKey: 'nav.group.function',
      tabs: [
        {
          id: 'quicklinks',
          labelKey: 'nav.quicklinks',
          icon: 'bolt',
          tint: 'linear-gradient(145deg, #fcd34d, #f59e0b)',
          ink: '#3a2300',
        },
        {
          id: 'clipboard',
          labelKey: 'nav.clipboard',
          icon: 'clipboard',
          tint: 'linear-gradient(145deg, #34d3c5, #0d9488)',
        },
        {
          id: 'folder-sync',
          labelKey: 'nav.folderSync',
          icon: 'sync',
          tint: 'linear-gradient(145deg, #60a5fa, #6366f1)',
        },
      ],
    },
    {
      titleKey: 'nav.group.system',
      tabs: [
        {
          id: 'about',
          labelKey: 'nav.about',
          icon: 'info',
          tint: 'linear-gradient(145deg, #38bdf8, #0284c7)',
        },
        {
          id: 'licenses',
          labelKey: 'nav.licenses',
          icon: 'license',
          tint: 'linear-gradient(145deg, #34d399, #059669)',
        },
      ],
    },
  ];

  const TAB_LABEL_KEYS: Record<SettingsTabId, string> = {
    general: 'nav.general',
    appearance: 'nav.appearance',
    quicklinks: 'nav.quicklinks',
    clipboard: 'nav.clipboard',
    'folder-sync': 'nav.folderSync',
    about: 'nav.about',
    licenses: 'nav.licenses',
  };

  const TAB_TONES: Record<SettingsTabId, string> = {
    general: 'blue',
    appearance: 'pink',
    quicklinks: 'amber',
    clipboard: 'teal',
    'folder-sync': 'violet',
    about: 'sky',
    licenses: 'emerald',
  };

  const VALID_TABS: SettingsTabId[] = [
    'general',
    'appearance',
    'quicklinks',
    'clipboard',
    'folder-sync',
    'about',
    'licenses',
  ];
  let active = $state<SettingsTabId>('general');
  let onboardingDone = $state<boolean | null>(null);
  let onboardingError = $state<string | null>(null);
  let searchQuery = $state('');
  let searchIndex = $state(0);
  let searchInputEl = $state<HTMLInputElement | null>(null);
  let appVersion = $state<string | null>(null);

  const results = $derived(searchSettings(searchQuery));
  const searching = $derived(searchQuery.trim() !== '');

  function applyTab(tab: string | null | undefined) {
    if (tab && (VALID_TABS as string[]).includes(tab)) {
      active = tab as SettingsTabId;
      searchQuery = '';
      searchIndex = 0;
    }
  }

  onMount(() => {
    api
      .onboardingState()
      .then((state) => {
        onboardingDone = state.completed;
      })
      .catch((err) => {
        onboardingError = String(err);
        onboardingDone = true;
      });
    api
      .settingsTakeInitialTab()
      .then((tab) => applyTab(tab))
      .catch(() => {});
    const unlistenNavigate = listen<{ tab?: string }>('settings://navigate', (event) => {
      applyTab(event.payload?.tab);
    });
    void api
      .appInfo()
      .then((info) => (appVersion = info.version))
      .catch(() => {});
    return () => {
      void unlistenNavigate.then((unlisten) => unlisten());
    };
  });

  function navigateTo(entry: SettingsIndexEntry) {
    active = entry.tab;
    searchQuery = '';
    searchIndex = 0;
    void tick().then(() => {
      const el = document.querySelector<HTMLElement>(`[data-setting-id="${entry.id}"]`);
      if (!el) return;
      el.scrollIntoView({ block: 'center' });
      el.classList.add('setting-flash');
      setTimeout(() => el.classList.remove('setting-flash'), 1700);
    });
  }

  function focusSearch() {
    searchInputEl?.focus();
    searchInputEl?.select();
  }

  function handleGlobalKeydown(event: KeyboardEvent) {
    if (onboardingDone === false || onboardingDone === null) return;
    if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === 'k') {
      event.preventDefault();
      focusSearch();
    }
  }

  function handleSearchKeydown(event: KeyboardEvent) {
    if (!searching || results.length === 0) return;
    if (event.key === 'ArrowDown') {
      event.preventDefault();
      searchIndex = (searchIndex + 1) % results.length;
    } else if (event.key === 'ArrowUp') {
      event.preventDefault();
      searchIndex = (searchIndex - 1 + results.length) % results.length;
    } else if (event.key === 'Enter') {
      event.preventDefault();
      const entry = results[Math.min(searchIndex, results.length - 1)];
      if (entry) navigateTo(entry);
    } else if (event.key === 'Escape') {
      event.preventDefault();
      searchQuery = '';
    }
  }
</script>

{#snippet highlighted(text: string)}
  {#each splitHighlight(text, searchQuery) as chunk, i (i)}
    {#if chunk.match}<mark class="search-mark">{chunk.text}</mark>{:else}{chunk.text}{/if}
  {/each}
{/snippet}

<svelte:window onkeydown={handleGlobalKeydown} />

{#if onboardingDone === false}
  <div class="onboarding-shell">
    <OnboardingView
      oncomplete={() => {
        onboardingDone = true;
        active = 'general';
      }}
    />
  </div>
{:else if onboardingDone === null}
  <div class="onboarding-shell"></div>
{:else}
  <div class="settings">
    <aside class="sidebar">
      <div class="brand">
        <span class="brand-mark">L</span>
        <span>{t('app.settingsTitle')}</span>
      </div>

      <div class="search-box">
        <Icon name="search" size={14} />
        <input
          bind:this={searchInputEl}
          class="search-input"
          type="text"
          placeholder={t('search.placeholder')}
          aria-label={t('search.placeholder')}
          bind:value={searchQuery}
          oninput={() => (searchIndex = 0)}
          onkeydown={handleSearchKeydown}
          spellcheck="false"
          autocomplete="off"
        />
        <kbd class="search-kbd" aria-hidden="true">{IS_MAC ? '⌘K' : 'Ctrl K'}</kbd>
      </div>

      <nav class="nav">
        {#each GROUPS as group (group.titleKey)}
          <div class="nav-group">
            <div class="nav-group-title">{t(group.titleKey)}</div>
            {#each group.tabs as tab (tab.id)}
              <button
                type="button"
                class={['nav-item', `tone-${TAB_TONES[tab.id]}`, active === tab.id && 'active']}
                aria-current={active === tab.id ? 'page' : undefined}
                onclick={() => {
                  active = tab.id;
                  searchQuery = '';
                  searchIndex = 0;
                }}
              >
                <span
                  class="nav-icon"
                  style={`background:${tab.tint};color:${tab.ink ?? '#ffffff'}`}
                >
                  <SidebarIcon name={tab.icon} size={13} />
                </span>
                <span>{t(tab.labelKey)}</span>
              </button>
            {/each}
          </div>
        {/each}
      </nav>

      <div class="sidebar-footer">Lumo{appVersion ? ` v${appVersion}` : ''}</div>
    </aside>

    <main class="content">
      <div class="content-inner">
        {#key searching ? 'search' : active}
          <div class="page-shell">
            {#if searching}
              <div class="search-results">
                <div class="search-header">
                  <h1>{t('search.title')}</h1>
                  {#if results.length > 0}
                    <span class="search-count">
                      {t('search.resultsCount', { count: results.length })}
                    </span>
                  {/if}
                </div>
                {#if results.length === 0}
                  <div class="search-empty">
                    {t('search.empty')}「{searchQuery}」{#if onboardingError}（{onboardingError}）{/if}
                  </div>
                {:else}
                  <div class="search-list">
                    {#each results as entry, i (entry.id)}
                      <button
                        type="button"
                        class={['search-row', i === searchIndex && 'selected']}
                        onclick={() => navigateTo(entry)}
                        onmouseenter={() => (searchIndex = i)}
                      >
                        <span class="search-row-text">
                          <span class="search-row-label">
                            {@render highlighted(t(entry.labelKey))}
                          </span>
                          <span class="search-row-desc">
                            {@render highlighted(t(entry.descriptionKey))}
                          </span>
                        </span>
                        <span class="search-row-tab">{t(TAB_LABEL_KEYS[entry.tab])}</span>
                      </button>
                    {/each}
                  </div>
                  <div class="search-hint">{t('search.hint')}</div>
                {/if}
              </div>
            {:else if active === 'quicklinks'}
              <QuicklinkPage />
            {:else if active === 'clipboard'}
              <ClipboardPage />
            {:else if active === 'folder-sync'}
              <FolderSyncPage />
            {:else if active === 'appearance'}
              <AppearancePage />
            {:else if active === 'general'}
              <GeneralPage />
            {:else if active === 'about'}
              <AboutPage />
            {:else if active === 'licenses'}
              <LicensePage />
            {/if}
          </div>
        {/key}
      </div>
    </main>
  </div>
{/if}

<SettingsToastHost />

<style>
  .onboarding-shell {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 100vw;
    height: 100vh;
    background: var(--bg-window);
    color: var(--fg);
    overflow-y: auto;
  }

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
    width: 212px;
    padding: 20px 12px 14px;
    border-right: 1px solid var(--line-soft);
    background: var(--surface-soft);
  }

  .brand {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 2px 8px 16px;
    font-size: 14px;
    font-weight: 600;
    letter-spacing: -0.01em;
    color: var(--fg);
  }

  .brand-mark {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 24px;
    height: 24px;
    border-radius: 7px;
    background: var(--accent);
    color: var(--accent-text);
    font-size: 13px;
    font-weight: 700;
    box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.25), 0 2px 6px -2px var(--accent-ring);
  }

  .search-box {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 34px;
    margin: 0 0 16px;
    padding: 0 10px;
    border: 1px solid var(--line-soft);
    border-radius: 10px;
    background: var(--bg-card);
    color: var(--fg-subtle);
    box-shadow: 0 1px 2px rgba(0, 0, 0, 0.03);
    transition: border-color 0.12s ease, box-shadow 0.12s ease;
  }

  .search-box:focus-within {
    border-color: var(--accent);
    box-shadow: 0 0 0 3px var(--accent-ring);
  }

  .search-input {
    flex: 1;
    min-width: 0;
    border: none;
    outline: none;
    background: transparent;
    color: var(--fg);
    font: inherit;
    font-size: 12.5px;
  }

  .search-input::placeholder {
    color: var(--fg-subtle);
  }

  .search-kbd {
    flex: none;
    padding: 1px 5px;
    border: 1px solid var(--kbd-border);
    border-radius: 5px;
    background: var(--kbd-bg);
    color: var(--fg-subtle);
    font-family: var(--font-ui);
    font-size: 9.5px;
    line-height: 14px;
  }

  .nav {
    display: flex;
    flex: 1;
    min-height: 0;
    flex-direction: column;
    gap: 16px;
    overflow-y: auto;
  }

  .nav-group {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .nav-group-title {
    padding: 0 10px 6px;
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.04em;
    color: var(--fg-subtle);
  }

  .nav-item {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 32px;
    padding: 0 8px;
    border: none;
    border-radius: 8px;
    background: transparent;
    color: var(--fg-muted);
    font: inherit;
    font-size: 12.5px;
    text-align: left;
    cursor: pointer;
    transition: background 0.12s ease, color 0.12s ease;
  }

  .nav-item:hover {
    background: var(--hover-bg);
    color: var(--fg);
  }

  .nav-item.active {
    background: var(--nav-soft, var(--accent-soft));
    color: var(--fg);
    font-weight: 600;
  }

  .nav-icon {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex: none;
    width: 22px;
    height: 22px;
    border-radius: 6px;
    box-shadow:
      inset 0 1px 0 rgba(255, 255, 255, 0.22),
      0 1px 2px rgba(0, 0, 0, 0.22);
    transition:
      transform 0.12s ease,
      box-shadow 0.12s ease;
  }

  .nav-item:hover .nav-icon {
    transform: scale(1.06);
  }

  .nav-item.active .nav-icon {
    box-shadow:
      inset 0 1px 0 rgba(255, 255, 255, 0.28),
      0 0 0 2px color-mix(in srgb, var(--fg) 28%, transparent),
      0 3px 8px -2px rgba(0, 0, 0, 0.35);
  }

  .nav-item.tone-blue {
    --nav-color: #2563eb;
    --nav-soft: rgba(37, 99, 235, 0.11);
  }

  .nav-item.tone-pink {
    --nav-color: #db2777;
    --nav-soft: rgba(219, 39, 119, 0.1);
  }

  .nav-item.tone-amber {
    --nav-color: #d97706;
    --nav-soft: rgba(217, 119, 6, 0.12);
  }

  .nav-item.tone-teal {
    --nav-color: #0d9488;
    --nav-soft: rgba(13, 148, 136, 0.12);
  }

  .nav-item.tone-violet {
    --nav-color: #7c3aed;
    --nav-soft: rgba(124, 58, 237, 0.1);
  }

  .nav-item.tone-sky {
    --nav-color: #0284c7;
    --nav-soft: rgba(2, 132, 199, 0.11);
  }

  .nav-item.tone-emerald {
    --nav-color: #059669;
    --nav-soft: rgba(5, 150, 105, 0.12);
  }

  :global(html[data-base='dark']) .nav-item.tone-blue {
    --nav-color: #60a5fa;
    --nav-soft: rgba(96, 165, 250, 0.16);
  }

  :global(html[data-base='dark']) .nav-item.tone-pink {
    --nav-color: #f472b6;
    --nav-soft: rgba(244, 114, 182, 0.15);
  }

  :global(html[data-base='dark']) .nav-item.tone-amber {
    --nav-color: #fbbf24;
    --nav-soft: rgba(251, 191, 36, 0.15);
  }

  :global(html[data-base='dark']) .nav-item.tone-teal {
    --nav-color: #2dd4bf;
    --nav-soft: rgba(45, 212, 191, 0.15);
  }

  :global(html[data-base='dark']) .nav-item.tone-violet {
    --nav-color: #a78bfa;
    --nav-soft: rgba(167, 139, 250, 0.16);
  }

  :global(html[data-base='dark']) .nav-item.tone-sky {
    --nav-color: #38bdf8;
    --nav-soft: rgba(56, 189, 248, 0.16);
  }

  :global(html[data-base='dark']) .nav-item.tone-emerald {
    --nav-color: #34d399;
    --nav-soft: rgba(52, 211, 153, 0.15);
  }

  .sidebar-footer {
    flex: none;
    margin-top: auto;
    padding: 12px 10px 2px;
    border-top: 1px solid var(--line-soft);
    color: var(--fg-subtle);
    font-size: 11px;
    font-variant-numeric: tabular-nums;
  }

  .content {
    flex: 1;
    min-width: 0;
    padding: 28px 34px 32px;
    overflow-y: auto;
  }

  .content-inner {
    width: 100%;
    max-width: 920px;
    margin: 0 auto;
  }

  .page-shell {
    animation: page-in 0.16s ease;
  }

  .search-header {
    display: flex;
    align-items: baseline;
    gap: 10px;
    margin: 0 0 18px;
  }

  .search-results h1 {
    margin: 0;
    font-size: 22px;
    font-weight: 650;
    letter-spacing: -0.02em;
  }

  .search-count {
    font-size: 12px;
    color: var(--fg-subtle);
    font-variant-numeric: tabular-nums;
  }

  .search-mark {
    padding: 0 1px;
    border-radius: 3px;
    background: var(--accent-soft);
    color: var(--fg);
    font-weight: 600;
  }

  .search-empty {
    padding: 28px 0;
    font-size: 13px;
    color: var(--fg-muted);
  }

  .search-list {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .search-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 14px;
    padding: 10px 12px;
    border: none;
    border-radius: 10px;
    background: transparent;
    color: var(--fg);
    font: inherit;
    text-align: left;
    cursor: default;
    transition: background 0.12s ease;
  }

  .search-row:hover {
    background: var(--hover-bg);
  }

  .search-row.selected {
    background: var(--accent-soft);
  }

  .search-row-text {
    display: flex;
    flex-direction: column;
    gap: 3px;
    min-width: 0;
  }

  .search-row-label {
    font-size: 13.5px;
    font-weight: 500;
  }

  .search-row-desc {
    font-size: 12px;
    color: var(--fg-muted);
  }

  .search-row-tab {
    flex: none;
    padding: 2px 8px;
    border-radius: 999px;
    background: var(--chip-bg);
    color: var(--fg-muted);
    font-size: 11px;
    font-weight: 500;
  }

  .search-hint {
    margin-top: 14px;
    font-size: 12px;
    color: var(--fg-subtle);
  }

  @keyframes page-in {
    from {
      opacity: 0;
      transform: translateY(4px);
    }
    to {
      opacity: 1;
      transform: translateY(0);
    }
  }
</style>
