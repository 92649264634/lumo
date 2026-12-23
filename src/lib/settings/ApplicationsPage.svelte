<script lang="ts">
  import { onMount } from 'svelte';
  import { api, errorText } from '../services/ipc';
  import { settingsStore } from '../stores/settingsStore.svelte';
  import { appIconStore } from '../stores/appIconStore.svelte';
  import { showSettingsToast } from './toast.svelte.js';
  import { t } from '../i18n/index.svelte.js';
  import Icon from '../components/Icon.svelte';
  import PageHeader from '../components/settings/PageHeader.svelte';
  import SectionCard from '../components/settings/SectionCard.svelte';
  import SettingRow from '../components/settings/SettingRow.svelte';
  import Switch from '../components/settings/Switch.svelte';
  import Button from '../components/settings/Button.svelte';
  import type { ApplicationEntry } from '../bindings';
  import type { Attachment } from 'svelte/attachments';

  let apps = $state<ApplicationEntry[]>([]);
  let appsLoading = $state(true);
  let busy = $state(false);
  let error = $state<string | null>(null);
  let appQuery = $state('');

  const applications = $derived(settingsStore.settings?.applications ?? null);
  const scopes = $derived(applications?.scopes ?? []);
  const disabledSet = $derived(new Set(applications?.disabled ?? []));
  const enabledCount = $derived(apps.filter((app) => !disabledSet.has(app.id)).length);

  const filteredApps = $derived.by(() => {
    const q = appQuery.trim().toLowerCase();
    if (!q) return apps;
    return apps.filter(
      (app) => app.name.toLowerCase().includes(q) || app.path.toLowerCase().includes(q),
    );
  });

  onMount(() => {
    void (async () => {
      try {
        await settingsStore.refresh();
        await loadApps();
      } catch (err) {
        error = errorText(err);
      } finally {
        appsLoading = false;
      }
    })();
  });

  async function loadApps() {
    try {
      apps = await api.applicationList();
    } catch (err) {
      error = errorText(err);
    } finally {
      appsLoading = false;
    }
  }

  async function applyApplicationsPatch(patch: Record<string, unknown>, reloadApps = false) {
    if (busy) return;
    busy = true;
    error = null;
    try {
      await settingsStore.updateSection('applications', patch);
      if (reloadApps) await loadApps();
    } catch (err) {
      error = errorText(err);
    } finally {
      busy = false;
    }
  }

  async function addScope() {
    if (busy) return;
    busy = true;
    error = null;
    try {
      const path = await api.pickFolder();
      if (!path) return;
      if (scopes.some((scope) => scope.toLowerCase() === path.toLowerCase())) {
        showSettingsToast(t('applicationsPage.scopeExists'));
        return;
      }
      await settingsStore.updateSection('applications', { scopes: [...scopes, path] });
      await loadApps();
    } catch (err) {
      error = errorText(err);
    } finally {
      busy = false;
    }
  }

  async function restoreScopes() {
    if (busy) return;
    busy = true;
    error = null;
    try {
      const defaults = await api.applicationDefaultScopes();
      await settingsStore.updateSection('applications', { scopes: defaults });
      await loadApps();
    } catch (err) {
      error = errorText(err);
    } finally {
      busy = false;
    }
  }

  function removeScope(path: string) {
    void applyApplicationsPatch(
      { scopes: scopes.filter((scope) => scope !== path) },
      true,
    );
  }

  function toggleDeepSearch(next: boolean) {
    void applyApplicationsPatch({ deepSearch: next }, true);
  }

  function toggleApp(id: string) {
    const current = applications?.disabled ?? [];
    const next = current.includes(id)
      ? current.filter((item) => item !== id)
      : [...current, id];
    void applyApplicationsPatch({ disabled: next });
  }

  function lazyLoadIcon(id: string): Attachment<HTMLElement> {
    return (node) => {
      if (appIconStore.icon(id) || typeof IntersectionObserver === 'undefined') {
        appIconStore.request(id);
        return;
      }
      const observer = new IntersectionObserver(
        (entries) => {
          if (entries.some((entry) => entry.isIntersecting)) {
            appIconStore.request(id);
            observer.disconnect();
          }
        },
        { root: node.closest<HTMLElement>('.app-list'), rootMargin: '160px 0px' },
      );
      observer.observe(node);
      return () => observer.disconnect();
    };
  }
</script>

<div class="page">
  <PageHeader title={t('applicationsPage.title')} description={t('applicationsPage.desc')} />

  {#if !applications}
    <div class="state">{t('common.loading')}</div>
  {:else}
    <SectionCard>
      <SettingRow
        title={t('applicationsPage.deepSearch')}
        description={t('applicationsPage.deepSearchDesc')}
        settingId="applications-deep-search"
      >
        <Switch
          checked={applications.deepSearch}
          onchange={toggleDeepSearch}
          disabled={busy}
          label={t('applicationsPage.deepSearch')}
        />
      </SettingRow>

      <div class="block" data-setting-id="applications-scopes">
        <div class="block-head">
          <div class="block-text">
            <span class="block-title">{t('applicationsPage.scopes')}</span>
            <span class="block-desc">{t('applicationsPage.scopesDesc')}</span>
          </div>
          <div class="block-actions">
            <Button size="sm" onclick={() => void restoreScopes()} disabled={busy}>
              {t('applicationsPage.restoreDefaults')}
            </Button>
            <Button size="sm" onclick={() => void addScope()} disabled={busy}>
              {t('applicationsPage.addScope')}
            </Button>
          </div>
        </div>

        {#if scopes.length === 0}
          <div class="empty">{t('applicationsPage.scopesEmpty')}</div>
        {:else}
          <div class="scope-list">
            {#each scopes as scope (scope)}
              <div class="scope-row">
                <span class="scope-icon" aria-hidden="true"><Icon name="folder" size={15} /></span>
                <span class="scope-path" title={scope}>{scope}</span>
                <button
                  type="button"
                  class="remove-btn"
                  onclick={() => removeScope(scope)}
                  disabled={busy}
                  aria-label={t('applicationsPage.removeScope')}
                  title={t('applicationsPage.removeScope')}
                >
                  ×
                </button>
              </div>
            {/each}
          </div>
        {/if}
      </div>
    </SectionCard>

    <SectionCard>
      <div class="block apps-block" data-setting-id="applications-list">
        <div class="block-head">
          <div class="block-text">
            <span class="block-title">{t('applicationsPage.apps')}</span>
            <span class="block-desc">{t('applicationsPage.appsDesc')}</span>
          </div>
          <div class="apps-toolbar">
            <span class="apps-count">
              {t('applicationsPage.appsCount', { enabled: enabledCount, total: apps.length })}
            </span>
            <input
              class="apps-search"
              type="text"
              placeholder={t('applicationsPage.appsSearchPlaceholder')}
              aria-label={t('applicationsPage.appsSearchPlaceholder')}
              bind:value={appQuery}
              spellcheck="false"
              autocomplete="off"
            />
          </div>
        </div>

        {#if appsLoading}
          <div class="state">{t('common.loading')}</div>
        {:else if apps.length === 0}
          <div class="empty">{t('applicationsPage.appsEmpty')}</div>
        {:else if filteredApps.length === 0}
          <div class="empty">{t('applicationsPage.appsNoMatch', { query: appQuery.trim() })}</div>
        {:else}
          <div class="app-list">
            {#each filteredApps as app (app.id)}
              <div class={['app-row', disabledSet.has(app.id) && 'off']}>
                <span class="app-icon" {@attach lazyLoadIcon(app.id)} aria-hidden="true">
                  {#if appIconStore.icon(app.id)}
                    <img src={appIconStore.icon(app.id)} alt="" draggable="false" />
                  {:else}
                    <span class="app-badge">{app.name.trim().charAt(0).toUpperCase() || '?'}</span>
                  {/if}
                </span>
                <span class="app-text">
                  <span class="app-name">{app.name}</span>
                  <span class="app-path" title={app.path}>{app.path}</span>
                </span>
                <Switch
                  checked={!disabledSet.has(app.id)}
                  onchange={() => toggleApp(app.id)}
                  disabled={busy}
                  label={disabledSet.has(app.id)
                    ? t('applicationsPage.enableApp', { name: app.name })
                    : t('applicationsPage.disableApp', { name: app.name })}
                />
              </div>
            {/each}
          </div>
        {/if}
      </div>
    </SectionCard>

    {#if error}
      <div class="error-banner" role="alert">
        <span>{error}</span>
        <div class="error-actions">
          <Button size="sm" onclick={() => (error = null)}>{t('common.close')}</Button>
        </div>
      </div>
    {/if}
  {/if}
</div>

<style>
  .page {
    display: flex;
    flex-direction: column;
    gap: 20px;
  }

  .state {
    padding: 24px 0;
    font-size: 13px;
    color: var(--fg-muted);
  }

  .block {
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 15px 18px;
    border-top: 1px solid var(--separator);
  }

  .apps-block {
    border-top: none;
  }

  .block-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 16px;
  }

  .block-text {
    display: flex;
    flex-direction: column;
    gap: 3px;
    min-width: 0;
  }

  .block-title {
    font-size: 13.5px;
    font-weight: 550;
    line-height: 1.35;
    color: var(--fg);
  }

  .block-desc {
    font-size: 12px;
    line-height: 1.55;
    color: var(--fg-muted);
  }

  .block-actions {
    display: flex;
    flex: none;
    flex-wrap: wrap;
    gap: 6px;
  }

  .empty {
    padding: 8px 10px;
    border: 1px dashed var(--line-soft);
    border-radius: 10px;
    font-size: 12.5px;
    color: var(--fg-muted);
  }

  .scope-list {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .scope-row {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
    height: 34px;
    padding: 0 6px 0 10px;
    border: 1px solid var(--field-border);
    border-radius: 10px;
    background: var(--field-bg);
  }

  .scope-icon {
    display: inline-flex;
    flex: none;
    color: var(--fg-muted);
  }

  .scope-path {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-family: var(--font-mono);
    font-size: 12px;
    color: var(--fg);
  }

  .remove-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex: none;
    width: 24px;
    height: 24px;
    padding: 0;
    border: none;
    border-radius: 7px;
    background: transparent;
    color: var(--fg-muted);
    font-size: 15px;
    line-height: 1;
    cursor: pointer;
    transition:
      background 0.12s ease,
      color 0.12s ease;
  }

  .remove-btn:hover:not(:disabled) {
    background: var(--hover-bg);
    color: var(--accent-danger);
  }

  .remove-btn:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }

  .apps-toolbar {
    display: flex;
    align-items: center;
    flex: none;
    gap: 10px;
  }

  .apps-count {
    flex: none;
    font-size: 11.5px;
    color: var(--fg-muted);
    white-space: nowrap;
  }

  .apps-search {
    width: 190px;
    height: 30px;
    padding: 0 10px;
    border: 1px solid var(--field-border);
    border-radius: 9px;
    background: var(--field-bg);
    color: var(--fg);
    font: inherit;
    font-size: 12px;
    outline: none;
    transition:
      border-color 0.12s ease,
      box-shadow 0.12s ease;
  }

  .apps-search:focus {
    border-color: var(--accent);
    box-shadow: 0 0 0 3px var(--accent-ring);
  }

  .apps-search::placeholder {
    color: var(--fg-subtle, var(--fg-muted));
  }

  .app-list {
    display: flex;
    flex-direction: column;
    max-height: 380px;
    margin: 0 -4px;
    padding: 0 4px;
    overflow-y: auto;
  }

  .app-row {
    display: flex;
    align-items: center;
    gap: 10px;
    min-height: 48px;
    padding: 7px 4px;
    border-top: 1px solid var(--separator);
  }

  .app-row:first-child {
    border-top: none;
  }

  .app-row.off .app-icon,
  .app-row.off .app-text {
    opacity: 0.55;
  }

  .app-icon {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex: none;
    width: 30px;
    height: 30px;
    transition: opacity 0.14s ease;
  }

  .app-icon img {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: contain;
  }

  .app-badge {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex: none;
    width: 30px;
    height: 30px;
    border-radius: 9px;
    background: var(--accent-soft);
    color: var(--accent);
    font-size: 13px;
    font-weight: 650;
    line-height: 1;
  }

  .app-text {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: 1px;
    min-width: 0;
    transition: opacity 0.14s ease;
  }

  .app-name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 13px;
    font-weight: 500;
    line-height: 1.35;
    color: var(--fg);
  }

  .app-path {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-family: var(--font-mono);
    font-size: 11px;
    line-height: 1.4;
    color: var(--fg-muted);
  }

  .error-banner {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 10px 12px;
    border: 1px solid rgba(217, 48, 37, 0.28);
    border-radius: 10px;
    background: rgba(217, 48, 37, 0.08);
    font-size: 12px;
    line-height: 1.5;
    color: var(--accent-danger);
    overflow-wrap: anywhere;
  }

  .error-actions {
    display: flex;
    flex: none;
    gap: 6px;
  }

  @media (max-width: 720px) {
    .block-head {
      flex-direction: column;
    }

    .apps-toolbar {
      width: 100%;
    }

    .apps-search {
      flex: 1;
      width: auto;
      min-width: 0;
    }
  }
</style>
