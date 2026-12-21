import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type {
  ResolvedTheme,
  ThemeCustomInput,
  ThemePreferencesInput,
  ThemeState,
} from '../bindings';

function parseHexAccent(accent: string): string | null {
  const trimmed = accent.trim();
  if (!trimmed.startsWith('#')) return null;
  const hex = trimmed.slice(1);
  const full =
    hex.length === 3 || hex.length === 4
      ? hex
          .slice(0, 3)
          .split('')
          .map((c) => c + c)
          .join('')
      : hex.slice(0, 6);
  return full.length === 6 ? full : null;
}

function accentTextColor(accent: string): string {
  const full = parseHexAccent(accent);
  if (!full) return '#ffffff';
  const r = parseInt(full.slice(0, 2), 16);
  const g = parseInt(full.slice(2, 4), 16);
  const b = parseInt(full.slice(4, 6), 16);
  const luminance = (0.299 * r + 0.587 * g + 0.114 * b) / 255;
  return luminance > 0.62 ? '#08201d' : '#ffffff';
}

export const ACCENT_SWATCHES = [
  { labelKey: 'color.teal', value: '#2ec4b6' },
  { labelKey: 'color.blue', value: '#4c8dff' },
  { labelKey: 'color.purple', value: '#a78bfa' },
  { labelKey: 'color.amber', value: '#e8a64d' },
  { labelKey: 'color.red', value: '#ff5f56' },
  { labelKey: 'color.gray', value: '#9ca3af' },
];

export function applyTheme(theme: ResolvedTheme) {
  const root = document.documentElement;
  const { tokens } = theme;
  const light = theme.base === 'light';
  root.style.setProperty('--bg-tint', tokens.bgTint);
  root.style.setProperty('--fg', tokens.fg);
  root.style.setProperty('--fg-muted', tokens.fgMuted);
  root.style.setProperty('--fg-subtle', tokens.fgSubtle);
  root.style.setProperty('--sel-bg', tokens.selBg);
  root.style.setProperty('--border', tokens.border);
  root.style.setProperty('--accent', tokens.accent);
  root.style.setProperty('--accent-danger', tokens.danger);
  root.style.setProperty('--accent-text', accentTextColor(tokens.accent));
  root.style.setProperty('--bg-window', light ? '#f4f4f6' : '#1c1c21');
  root.style.setProperty('--bg-card', light ? '#ffffff' : '#24242a');
  root.style.setProperty(
    '--bg-overlay',
    light ? 'rgba(244, 244, 246, 0.94)' : 'rgba(18, 18, 22, 0.88)',
  );
  root.style.setProperty('--hover-bg', light ? 'rgba(0, 0, 0, 0.045)' : 'rgba(255, 255, 255, 0.04)');
  root.style.setProperty('--separator', light ? 'rgba(0, 0, 0, 0.08)' : 'rgba(255, 255, 255, 0.08)');
  root.style.setProperty('--line-soft', light ? 'rgba(0, 0, 0, 0.08)' : 'rgba(255, 255, 255, 0.08)');
  root.style.setProperty('--surface-soft', light ? 'rgba(0, 0, 0, 0.035)' : 'rgba(255, 255, 255, 0.04)');
  root.style.setProperty('--field-bg', light ? 'rgba(0, 0, 0, 0.04)' : 'rgba(0, 0, 0, 0.25)');
  root.style.setProperty('--kbd-bg', light ? 'rgba(0, 0, 0, 0.05)' : 'rgba(255, 255, 255, 0.06)');
  root.style.setProperty('--kbd-border', light ? 'rgba(0, 0, 0, 0.14)' : 'rgba(255, 255, 255, 0.14)');
  root.style.setProperty('--chip-bg', light ? 'rgba(0, 0, 0, 0.06)' : 'rgba(255, 255, 255, 0.06)');
  root.style.setProperty('--shadow-color', light ? 'rgba(0, 0, 0, 0.18)' : 'rgba(0, 0, 0, 0.5)');
  root.dataset.base = theme.base;
  root.style.colorScheme = light ? 'light' : 'dark';
}

class ThemeStore {
  state = $state<ThemeState | null>(null);

  async init(): Promise<() => void> {
    const unlistenPromise = listen<ResolvedTheme>('theme://changed', (event) => {
      applyTheme(event.payload);
      if (this.state) this.state = { ...this.state, active: event.payload };
    });
    try {
      const state = await invoke<ThemeState>('theme_get_state');
      this.state = state;
      applyTheme(state.active);
    } catch (err) {
      console.error('theme_get_state failed', err);
    }
    return () => {
      void unlistenPromise.then((unlisten) => unlisten());
    };
  }

  async refresh(): Promise<ThemeState> {
    const state = await invoke<ThemeState>('theme_get_state');
    this.state = state;
    applyTheme(state.active);
    return state;
  }

  async setPreferences(input: ThemePreferencesInput): Promise<ThemeState> {
    const state = await invoke<ThemeState>('theme_set_preferences', { input });
    this.state = state;
    applyTheme(state.active);
    return state;
  }

  async saveCustom(input: ThemeCustomInput): Promise<ThemeState> {
    const state = await invoke<ThemeState>('theme_save_custom', { input });
    this.state = state;
    applyTheme(state.active);
    return state;
  }

  async deleteCustom(id: string): Promise<ThemeState> {
    const state = await invoke<ThemeState>('theme_delete_custom', { id });
    this.state = state;
    applyTheme(state.active);
    return state;
  }
}

export const themeStore = new ThemeStore();
