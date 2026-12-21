import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type { AppSettings } from '../bindings';
import { i18n } from '../i18n/index.svelte.js';

class SettingsStore {
  settings = $state<AppSettings | null>(null);
  private started = false;

  async init(): Promise<void> {
    if (this.started) return;
    this.started = true;
    await listen<AppSettings>('settings://changed', (event) => {
      this.apply(event.payload);
    });
    try {
      await this.refresh();
    } catch (err) {
      console.error('settings_get failed', err);
    }
  }

  private apply(settings: AppSettings) {
    this.settings = settings;
    i18n.setLocale(settings.general.language === 'en' ? 'en' : 'zh-CN');
    document.documentElement.classList.toggle('reduce-motion', settings.appearance.reduceMotion);
  }

  async refresh(): Promise<AppSettings> {
    const settings = await invoke<AppSettings>('settings_get');
    this.apply(settings);
    return settings;
  }

  async updateSection(section: string, patch: Record<string, unknown>): Promise<AppSettings> {
    const settings = await invoke<AppSettings>('settings_update_section', { section, patch });
    this.apply(settings);
    return settings;
  }
}

export const settingsStore = new SettingsStore();
