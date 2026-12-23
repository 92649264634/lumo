<script lang="ts">
  import { onMount } from 'svelte';
  import { api } from '../services/ipc';
  import { t } from '../i18n/index.svelte.js';
  import PageHeader from '../components/settings/PageHeader.svelte';
  import type { AppInfo } from '../bindings';

  interface ComponentLicense {
    name: string;
    version: string;
    license: string;
  }

  const FRAMEWORK: ComponentLicense[] = [
    { name: 'Tauri', version: '2', license: 'Apache-2.0 OR MIT' },
    { name: 'tauri-plugin-autostart', version: '2', license: 'Apache-2.0 OR MIT' },
    { name: 'tauri-plugin-dialog', version: '2', license: 'Apache-2.0 OR MIT' },
    { name: 'tauri-plugin-global-shortcut', version: '2', license: 'Apache-2.0 OR MIT' },
    { name: 'tauri-plugin-log', version: '2', license: 'Apache-2.0 OR MIT' },
    { name: 'tauri-plugin-notification', version: '2', license: 'Apache-2.0 OR MIT' },
    { name: 'tauri-plugin-opener', version: '2', license: 'Apache-2.0 OR MIT' },
    { name: 'tauri-plugin-single-instance', version: '2', license: 'Apache-2.0 OR MIT' },
  ];

  const FRONTEND: ComponentLicense[] = [
    { name: '@tauri-apps/api', version: '^2', license: 'Apache-2.0 OR MIT' },
    { name: 'svelte', version: '^5', license: 'MIT' },
    { name: 'vite', version: '^6', license: 'MIT' },
    { name: 'typescript', version: '^5.6', license: 'Apache-2.0' },
    { name: '@sveltejs/vite-plugin-svelte', version: '^5', license: 'MIT' },
    { name: 'svelte-check', version: '^4', license: 'MIT' },
    { name: '@tauri-apps/cli', version: '^2', license: 'Apache-2.0 OR MIT' },
  ];

  const RUST: ComponentLicense[] = [
    { name: 'base64', version: '0.22', license: 'MIT OR Apache-2.0' },
    { name: 'clipboard-rs', version: '0.3', license: 'MIT' },
    { name: 'enigo', version: '0.1.3', license: 'MIT' },
    { name: 'image', version: '0.25', license: 'MIT OR Apache-2.0' },
    { name: 'log', version: '0.4', license: 'MIT OR Apache-2.0' },
    { name: 'monio', version: '0.3', license: 'Apache-2.0' },
    { name: 'pinyin', version: '0.10', license: 'MIT' },
    { name: 'rusqlite', version: '0.44', license: 'MIT' },
    { name: 'serde', version: '1', license: 'MIT OR Apache-2.0' },
    { name: 'serde_json', version: '1', license: 'MIT OR Apache-2.0' },
    { name: 'sha2', version: '0.10', license: 'MIT OR Apache-2.0' },
    { name: 'specta', version: '2.0.0-rc.23', license: 'MIT' },
    { name: 'thiserror', version: '2', license: 'MIT OR Apache-2.0' },
    { name: 'tokio', version: '1', license: 'MIT' },
    { name: 'uuid', version: '1', license: 'Apache-2.0 OR MIT' },
    { name: 'window-vibrancy (macOS)', version: '0.6', license: 'Apache-2.0 OR MIT' },
    { name: 'objc2-app-kit (macOS)', version: '0.3.2', license: 'Zlib OR Apache-2.0 OR MIT' },
    { name: 'objc2-foundation (macOS)', version: '0.3.2', license: 'MIT' },
    { name: 'windows (Windows)', version: '0.62', license: 'MIT OR Apache-2.0' },
  ];

  const RUST_DEV: ComponentLicense[] = [
    { name: 'tauri-build', version: '2', license: 'Apache-2.0 OR MIT' },
    { name: 'specta-typescript', version: '0.0.10', license: 'MIT' },
  ];

  const FONTS: ComponentLicense[] = [
    { name: 'Instrument Sans', version: 'variable', license: 'SIL OFL 1.1' },
    { name: 'Instrument Serif', version: '1.0', license: 'SIL OFL 1.1' },
    { name: 'JetBrains Mono', version: 'variable', license: 'SIL OFL 1.1' },
  ];

  const GROUPS = [
    { key: 'license.groupFramework', items: FRAMEWORK },
    { key: 'license.groupFrontend', items: FRONTEND },
    { key: 'license.groupFonts', items: FONTS },
    { key: 'license.groupRust', items: RUST },
    { key: 'license.groupRustDev', items: RUST_DEV },
  ];

  let info = $state<AppInfo | null>(null);

  onMount(() => {
    void api
      .appInfo()
      .then((value) => (info = value))
      .catch(() => {});
  });
</script>

<div class="page">
  <PageHeader title={t('license.title')} description={t('license.desc')} />

  <section class="card" data-setting-id="license-list">
    <div class="intro">
      <span class="app-name">Lumo{info ? ` v${info.version}` : ''}</span>
      <span class="intro-desc">{t('license.intro')}</span>
    </div>
    {#each GROUPS as group (group.key)}
      <div class="group">
        <div class="group-title">{t(group.key)}</div>
        <div class="rows">
          {#each group.items as item (item.name)}
            <div class="row">
              <span class="name">{item.name}</span>
              <span class="version">{item.version}</span>
              <span class="license">{item.license}</span>
            </div>
          {/each}
        </div>
      </div>
    {/each}
  </section>
  <p class="note">{t('license.note')}</p>
</div>

<style>
  .page {
    display: flex;
    flex-direction: column;
    gap: 20px;
  }

  .card {
    display: flex;
    flex-direction: column;
    border: 1px solid var(--line-soft);
    border-radius: 16px;
    background: var(--bg-card);
    box-shadow:
      var(--card-shadow),
      inset 0 1px 0 var(--card-highlight);
    overflow: hidden;
  }

  .intro {
    display: flex;
    flex-direction: column;
    gap: 3px;
    padding: 15px 18px;
    border-bottom: 1px solid var(--separator);
    background: var(--surface-soft);
  }

  .app-name {
    font-family: var(--font-display);
    font-style: italic;
    font-size: 22px;
    font-weight: 400;
    line-height: 1.1;
    color: var(--fg);
  }

  .intro-desc,
  .note {
    font-size: 12px;
    color: var(--fg-muted);
    line-height: 1.55;
    margin: 0;
  }

  .group {
    padding: 12px 18px 14px;
  }

  .group + .group {
    border-top: 1px solid var(--separator);
  }

  .group-title {
    position: sticky;
    top: 0;
    z-index: 1;
    margin: -8px -18px 4px;
    padding: 8px 18px 6px;
    background: var(--bg-card);
    font-size: 11.5px;
    font-weight: 600;
    color: var(--fg-subtle);
    letter-spacing: 0.04em;
  }

  .rows {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .row {
    display: grid;
    grid-template-columns: minmax(0, 1.2fr) minmax(56px, auto) minmax(0, 1fr);
    gap: 10px;
    padding: 5px 0;
    font-size: 12px;
  }

  .name {
    font-family: var(--font-mono);
    font-size: 11.5px;
    color: var(--fg);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .version,
  .license {
    font-family: var(--font-mono);
    font-size: 11.5px;
    color: var(--fg-muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  @media (max-width: 720px) {
    .row {
      grid-template-columns: minmax(0, 1fr) auto;
      row-gap: 2px;
    }

    .license {
      grid-column: 1 / -1;
      white-space: normal;
    }
  }
</style>
