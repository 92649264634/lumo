<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { listen } from '@tauri-apps/api/event';
  import { api } from './lib/services/ipc';
  import { t } from './lib/i18n/index.svelte.js';
  import { IS_MAC, IS_WINDOWS } from './lib/platform';
  import { splitHighlight } from './lib/search';
  import Icon from './lib/components/Icon.svelte';
  import BrandMark from './lib/components/BrandMark.svelte';
  import SidebarIcon from './lib/components/settings/SidebarIcon.svelte';
  import SettingsToastHost from './lib/components/settings/SettingsToastHost.svelte';
  import TitleBar from './lib/settings/TitleBar.svelte';
  import QuicklinkPage from './lib/settings/QuicklinkPage.svelte';
  import SnippetPage from './lib/settings/SnippetPage.svelte';
  import ClipboardPage from './lib/settings/ClipboardPage.svelte';
  import AppearancePage from './lib/settings/AppearancePage.svelte';
  import GeneralPage from './lib/settings/GeneralPage.svelte';
  import UpdatePage from './lib/settings/UpdatePage.svelte';
  import AboutPage from './lib/settings/AboutPage.svelte';
  import LicensePage from './lib/settings/LicensePage.svelte';
  import OnboardingView from './lib/settings/OnboardingView.svelte';
  import FolderSyncPage from './lib/settings/FolderSyncPage.svelte';
  import ApplicationsPage from './lib/settings/ApplicationsPage.svelte';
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
    tone: string;
  }

  const GROUPS: { titleKey: string; tabs: TabDef[] }[] = [
    {
      titleKey: 'nav.group.basic',
      tabs: [
        { id: 'general', labelKey: 'nav.general', icon: 'sliders', tone: '#60a5fa' },
        { id: 'appearance', labelKey: 'nav.appearance', icon: 'palette', tone: '#a78bfa' },
      ],
    },
    {
      titleKey: 'nav.group.function',
      tabs: [
        { id: 'quicklinks', labelKey: 'nav.quicklinks', icon: 'bolt', tone: '#f59e0b' },
        { id: 'snippets', labelKey: 'nav.snippets', icon: 'snippet', tone: '#f472b6' },
        { id: 'clipboard', labelKey: 'nav.clipboard', icon: 'clipboard', tone: '#2dd4bf' },
        { id: 'applications', labelKey: 'nav.applications', icon: 'app', tone: '#fb7185' },
        { id: 'folder-sync', labelKey: 'nav.folderSync', icon: 'sync', tone: '#38bdf8' },
      ],
    },
    {
      titleKey: 'nav.group.system',
      tabs: [
        { id: 'update', labelKey: 'nav.update', icon: 'update', tone: '#84cc16' },
        { id: 'about', labelKey: 'nav.about', icon: 'info', tone: '#94a3b8' },
        { id: 'licenses', labelKey: 'nav.licenses', icon: 'license', tone: '#34d399' },
      ],
    },
  ];

  const TAB_LABEL_KEYS: Record<SettingsTabId, string> = {
    general: 'nav.general',
    appearance: 'nav.appearance',
    quicklinks: 'nav.quicklinks',
    snippets: 'nav.snippets',
    clipboard: 'nav.clipboard',
    applications: 'nav.applications',
    'folder-sync': 'nav.folderSync',
    update: 'nav.update',
    about: 'nav.about',
    licenses: 'nav.licenses',
  };

  const VALID_TABS: SettingsTabId[] = [
    'general',
    'appearance',
    'quicklinks',
    'snippets',
    'clipboard',
    'applications',
    'folder-sync',
    'update',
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

<div class={['window', IS_WINDOWS && 'windows', onboardingDone === true && 'ready']}>
  {#if IS_WINDOWS}
    <TitleBar />
  {/if}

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
      {#if !IS_WINDOWS}
        <div class="brand">
          <span class="brand-mark" aria-hidden="true"><BrandMark size={26} /></span>
          <span class="brand-name">Lumo</span>
          <span class="brand-sub">{t('app.settingsSubtitle')}</span>
        </div>
      {/if}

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
                class={['nav-item', active === tab.id && 'active']}
                aria-current={active === tab.id ? 'page' : undefined}
                onclick={() => {
                  active = tab.id;
                  searchQuery = '';
                  searchIndex = 0;
                }}
              >
                <span class="nav-beam" aria-hidden="true"></span>
                <span class="nav-icon" style={`--tone:${tab.tone}`} aria-hidden="true">
                  <SidebarIcon name={tab.icon} />
                </span>
                <span>{t(tab.labelKey)}</span>
              </button>
            {/each}
          </div>
        {/each}
      </nav>

      <div class="sidebar-footer">
        <span class="footer-dot" aria-hidden="true"></span>
        <span>Lumo{appVersion ? ` v${appVersion}` : ''}</span>
      </div>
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
            {:else if active === 'snippets'}
              <SnippetPage />
            {:else if active === 'clipboard'}
              <ClipboardPage />
            {:else if active === 'applications'}
              <ApplicationsPage />
            {:else if active === 'folder-sync'}
              <FolderSyncPage />
            {:else if active === 'appearance'}
              <AppearancePage />
            {:else if active === 'general'}
              <GeneralPage />
            {:else if active === 'update'}
              <UpdatePage />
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
</div>

<SettingsToastHost />

<style>
  .window {
    position: relative;
    display: flex;
    flex-direction: column;
    width: 100vw;
    height: 100vh;
    background: var(--bg-window);
    color: var(--fg);
    overflow: hidden;
  }

  .window::before {
    content: '';
    position: absolute;
    inset: 0;
    pointer-events: none;
    background: radial-gradient(
      980px 380px at calc(100% - 110px) -60px,
      color-mix(in srgb, var(--accent) 9%, transparent),
      transparent 68%
    );
  }

  .window.ready::before {
    background:
      radial-gradient(
        980px 380px at calc(100% - 110px) -60px,
        color-mix(in srgb, var(--accent) 9%, transparent),
        transparent 68%
      ),
      linear-gradient(180deg, var(--surface-soft), transparent 42%) top left / 224px 100% no-repeat;
  }

  .onboarding-shell {
    position: relative;
    z-index: 1;
    display: flex;
    flex: 1;
    min-height: 0;
    align-items: center;
    justify-content: center;
    width: 100%;
    color: var(--fg);
    overflow-y: auto;
  }

  .settings {
    position: relative;
    z-index: 1;
    display: flex;
    flex: 1;
    min-height: 0;
    width: 100%;
    color: var(--fg);
  }

  .sidebar {
    display: flex;
    flex-direction: column;
    flex: none;
    width: 224px;
    padding: 22px 14px 14px;
    border-right: 1px solid var(--line-soft);
  }

  .window.windows .sidebar {
    padding-top: 16px;
  }

  .brand {
    display: flex;
    align-items: center;
    gap: 9px;
    padding: 0 8px 18px;
    color: var(--fg);
  }

  .brand-mark {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex: none;
    color: var(--accent);
    filter: drop-shadow(0 0 10px var(--accent-ring));
  }

  .brand-name {
    font-family: var(--font-display);
    font-style: italic;
    font-size: 24px;
    font-weight: 400;
    line-height: 1;
    letter-spacing: -0.01em;
    padding-bottom: 2px;
  }

  .brand-sub {
    margin-left: 2px;
    padding-left: 9px;
    border-left: 1px solid var(--line-soft);
    font-size: 11.5px;
    font-weight: 500;
    letter-spacing: 0.04em;
    color: var(--fg-subtle);
  }

  .search-box {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 36px;
    margin: 0 0 18px;
    padding: 0 10px;
    border: 1px solid var(--line-soft);
    border-radius: 11px;
    background: var(--bg-card);
    color: var(--fg-subtle);
    box-shadow: inset 0 1px 0 var(--card-highlight);
    transition:
      border-color 0.14s ease,
      box-shadow 0.14s ease;
  }

  .search-box:focus-within {
    border-color: var(--accent);
    box-shadow:
      0 0 0 3px var(--accent-ring),
      inset 0 1px 0 var(--card-highlight);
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
    font-family: var(--font-mono);
    font-size: 9px;
    line-height: 14px;
  }

  .nav {
    display: flex;
    flex: 1;
    min-height: 0;
    flex-direction: column;
    gap: 18px;
    overflow-y: auto;
  }

  .nav-group {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .nav-group-title {
    padding: 0 12px 6px;
    font-size: 10.5px;
    font-weight: 650;
    letter-spacing: 0.12em;
    text-transform: uppercase;
    color: var(--fg-subtle);
  }

  .nav-item {
    position: relative;
    display: flex;
    align-items: center;
    gap: 11px;
    height: 40px;
    padding: 0 10px 0 11px;
    border: none;
    border-radius: 11px;
    background: transparent;
    color: var(--fg-muted);
    font: inherit;
    font-size: 13px;
    font-weight: 450;
    text-align: left;
    cursor: pointer;
    transition:
      background 0.14s ease,
      color 0.14s ease;
  }

  .nav-item:hover:not(.active) {
    background: var(--hover-bg);
    color: var(--fg);
  }

  .nav-item.active {
    background: linear-gradient(90deg, var(--accent-soft), transparent 88%);
    color: var(--fg);
    font-weight: 600;
  }

  .nav-beam {
    position: absolute;
    left: -1px;
    top: 50%;
    width: 3px;
    height: 18px;
    border-radius: 3px;
    background: var(--accent);
    box-shadow: 0 0 10px var(--accent-glow);
    opacity: 0;
    transform: translateY(-50%) scaleY(0.5);
    transition:
      transform 0.2s cubic-bezier(0.22, 1, 0.36, 1),
      opacity 0.16s ease;
  }

  .nav-item.active .nav-beam {
    opacity: 1;
    transform: translateY(-50%) scaleY(1);
  }

  .nav-icon {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex: none;
    width: 28px;
    height: 28px;
    border-radius: 9px;
    background: color-mix(in srgb, var(--tone, #94a3b8) 16%, transparent);
    color: color-mix(in srgb, var(--tone, #94a3b8) 62%, var(--fg));
    box-shadow:
      inset 0 0 0 1px color-mix(in srgb, var(--tone, #94a3b8) 24%, transparent),
      inset 0 1px 0 color-mix(in srgb, var(--fg) 14%, transparent);
    transition:
      color 0.14s ease,
      background 0.14s ease,
      box-shadow 0.16s ease,
      transform 0.16s cubic-bezier(0.22, 1, 0.36, 1);
  }

  .nav-item:hover:not(.active) .nav-icon {
    transform: translateX(1px);
    background: color-mix(in srgb, var(--tone, #94a3b8) 20%, transparent);
    box-shadow:
      inset 0 0 0 1px color-mix(in srgb, var(--tone, #94a3b8) 36%, transparent),
      inset 0 1px 0 color-mix(in srgb, var(--fg) 16%, transparent);
  }

  .nav-item.active .nav-icon {
    transform: none;
    color: color-mix(in srgb, var(--tone, #94a3b8) 50%, var(--fg));
    background: color-mix(in srgb, var(--tone, #94a3b8) 24%, transparent);
    box-shadow:
      inset 0 0 0 1px color-mix(in srgb, var(--tone, #94a3b8) 46%, transparent),
      inset 0 1px 0 color-mix(in srgb, var(--fg) 18%, transparent),
      0 0 14px color-mix(in srgb, var(--tone, #94a3b8) 24%, transparent);
  }

  .sidebar-footer {
    display: flex;
    align-items: center;
    gap: 7px;
    flex: none;
    margin-top: auto;
    padding: 12px 12px 2px;
    border-top: 1px solid var(--line-soft);
    color: var(--fg-subtle);
    font-size: 11px;
    font-variant-numeric: tabular-nums;
  }

  .footer-dot {
    width: 5px;
    height: 5px;
    border-radius: 50%;
    background: var(--accent);
    box-shadow: 0 0 8px var(--accent-glow);
    opacity: 0.85;
  }

  .content {
    position: relative;
    flex: 1;
    min-width: 0;
    padding: 34px 42px 40px;
    overflow-y: auto;
  }

  .window.windows .content {
    padding-top: 26px;
  }

  .content-inner {
    width: 100%;
    max-width: 920px;
    margin: 0 auto;
  }

  .page-shell {
    animation: page-in 0.24s cubic-bezier(0.16, 1, 0.3, 1);
  }

  .search-header {
    display: flex;
    align-items: baseline;
    gap: 12px;
    margin: 0 0 20px;
  }

  .search-results h1 {
    margin: 0;
    font-size: 26px;
    font-weight: 660;
    letter-spacing: -0.025em;
    display: flex;
    align-items: center;
    gap: 12px;
  }

  .search-results h1::before {
    content: '';
    width: 3px;
    height: 22px;
    border-radius: 3px;
    background: linear-gradient(180deg, var(--accent), color-mix(in srgb, var(--accent) 25%, transparent));
    box-shadow: 0 0 14px var(--accent-glow);
  }

  .search-count {
    padding: 2px 9px;
    border-radius: 999px;
    background: var(--chip-bg);
    font-size: 11.5px;
    color: var(--fg-muted);
    font-variant-numeric: tabular-nums;
  }

  .search-mark {
    padding: 0 1px;
    border-radius: 3px;
    background: var(--accent-soft);
    color: color-mix(in srgb, var(--accent) 72%, var(--fg));
    font-weight: 650;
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
    padding: 11px 14px;
    border: none;
    border-radius: 12px;
    background: transparent;
    color: var(--fg);
    font: inherit;
    text-align: left;
    cursor: pointer;
    transition:
      background 0.12s ease,
      box-shadow 0.12s ease;
  }

  .search-row:hover {
    background: var(--hover-bg);
  }

  .search-row.selected {
    background: var(--accent-soft);
    box-shadow: inset 2px 0 0 var(--accent);
  }

  .search-row-text {
    display: flex;
    flex-direction: column;
    gap: 3px;
    min-width: 0;
  }

  .search-row-label {
    font-size: 13.5px;
    font-weight: 550;
  }

  .search-row-desc {
    font-size: 12px;
    color: var(--fg-muted);
  }

  .search-row-tab {
    flex: none;
    padding: 2px 9px;
    border-radius: 999px;
    background: var(--chip-bg);
    color: var(--fg-muted);
    font-size: 11px;
    font-weight: 500;
  }

  .search-hint {
    margin-top: 16px;
    font-size: 12px;
    color: var(--fg-subtle);
  }

  @keyframes page-in {
    from {
      opacity: 0;
      transform: translateY(8px);
    }
    to {
      opacity: 1;
      transform: none;
    }
  }
</style>
