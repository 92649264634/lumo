<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { listen } from '@tauri-apps/api/event';
  import { api } from './lib/services/ipc';
  import { i18n, t } from './lib/i18n/index.svelte.js';
  import Icon from './lib/components/Icon.svelte';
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
  }

  const GROUPS: { titleKey: string; tabs: TabDef[] }[] = [
    {
      titleKey: 'nav.group.basic',
      tabs: [
        { id: 'general', labelKey: 'nav.general', icon: 'sliders' },
        { id: 'appearance', labelKey: 'nav.appearance', icon: 'palette' },
      ],
    },
    {
      titleKey: 'nav.group.function',
      tabs: [
        { id: 'quicklinks', labelKey: 'nav.quicklinks', icon: 'bolt' },
        { id: 'clipboard', labelKey: 'nav.clipboard', icon: 'clipboard' },
        { id: 'folder-sync', labelKey: 'nav.folderSync', icon: 'sync' },
      ],
    },
    {
      titleKey: 'nav.group.system',
      tabs: [
        { id: 'about', labelKey: 'nav.about', icon: 'info' },
        { id: 'licenses', labelKey: 'nav.licenses', icon: 'license' },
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
          class="search-input"
          type="text"
          placeholder={t('search.placeholder')}
          bind:value={searchQuery}
          oninput={() => (searchIndex = 0)}
          onkeydown={handleSearchKeydown}
          spellcheck="false"
          autocomplete="off"
        />
      </div>

      <nav class="nav">
        {#each GROUPS as group (group.titleKey)}
          <div class="nav-group">
            <div class="nav-group-title">{t(group.titleKey)}</div>
            {#each group.tabs as tab (tab.id)}
              <button
                type="button"
                class={['nav-item', active === tab.id && 'active']}
                onclick={() => {
                  active = tab.id;
                  searchQuery = '';
                }}
              >
                <span class="nav-icon"><Icon name={tab.icon} size={15} /></span>
                <span>{t(tab.labelKey)}</span>
              </button>
            {/each}
          </div>
        {/each}
      </nav>
    </aside>

    <main class="content">
      {#if searching}
        <div class="search-results">
          <h1>{t('search.title')}</h1>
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
                      {i18n.locale === 'en' ? entry.labelEn : entry.label}
                    </span>
                    <span class="search-row-desc">
                      {i18n.locale === 'en' ? entry.descriptionEn : entry.description}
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
    width: 210px;
    padding: 18px 10px 12px;
    border-right: 1px solid var(--separator);
    background: var(--surface-soft);
  }

  .brand {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0 8px 14px;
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

  .search-box {
    display: flex;
    align-items: center;
    gap: 6px;
    height: 28px;
    margin: 0 2px 10px;
    padding: 0 8px;
    border: 1px solid var(--kbd-border);
    border-radius: 6px;
    background: var(--field-bg);
    color: var(--fg-subtle);
  }

  .search-input {
    flex: 1;
    min-width: 0;
    border: none;
    outline: none;
    background: transparent;
    color: var(--fg);
    font: inherit;
    font-size: 12px;
  }

  .search-input::placeholder {
    color: var(--fg-subtle);
  }

  .nav {
    display: flex;
    flex-direction: column;
    gap: 12px;
    overflow-y: auto;
  }

  .nav-group {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .nav-group-title {
    padding: 0 10px 4px;
    font-size: 10px;
    font-weight: 600;
    letter-spacing: 0.06em;
    color: var(--fg-subtle);
  }

  .nav-item {
    display: flex;
    align-items: center;
    gap: 8px;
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

  .nav-icon {
    display: flex;
    flex: none;
    color: var(--fg-subtle);
  }

  .nav-item.active .nav-icon {
    color: var(--accent);
  }

  .content {
    flex: 1;
    min-width: 0;
    padding: 24px 28px;
    overflow-y: auto;
  }

  .search-results h1 {
    margin: 0 0 14px;
    font-size: 17px;
    font-weight: 600;
  }

  .search-empty {
    font-size: 13px;
    color: var(--fg-muted);
  }

  .search-list {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .search-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 8px 10px;
    border: none;
    border-radius: 7px;
    background: transparent;
    color: var(--fg);
    font: inherit;
    text-align: left;
    cursor: default;
  }

  .search-row.selected {
    background: var(--sel-bg);
  }

  .search-row-text {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }

  .search-row-label {
    font-size: 13px;
  }

  .search-row-desc {
    font-size: 11px;
    color: var(--fg-muted);
  }

  .search-row-tab {
    flex: none;
    padding: 1px 7px;
    border-radius: 999px;
    background: var(--chip-bg);
    color: var(--fg-muted);
    font-size: 10px;
  }

  .search-hint {
    margin-top: 10px;
    font-size: 11px;
    color: var(--fg-subtle);
  }
</style>
