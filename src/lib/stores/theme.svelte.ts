import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type {
  ResolvedTheme,
  ThemeCustomInput,
  ThemePreferencesInput,
  ThemeState,
} from '../bindings';
import { accentTextColor, parseColor } from '../color';

/** asyar 的 Windows Acrylic 覆盖层：85% 不透明度，主题可读又不挡死底层模糊。 */
function winAcrylicTint(bgTint: string): string {
  const color = parseColor(bgTint);
  if (!color) return bgTint;
  return `rgba(${color.r}, ${color.g}, ${color.b}, 0.85)`;
}

function accentAlpha(accent: string, alpha: number): string | null {
  const color = parseColor(accent);
  if (!color) return null;
  return `rgba(${color.r}, ${color.g}, ${color.b}, ${alpha})`;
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
  root.style.setProperty('--win-acrylic-tint', winAcrylicTint(tokens.bgTint));
  root.style.setProperty('--fg', tokens.fg);
  root.style.setProperty('--fg-muted', tokens.fgMuted);
  root.style.setProperty('--fg-subtle', tokens.fgSubtle);
  root.style.setProperty('--sel-bg', tokens.selBg);
  root.style.setProperty('--border', tokens.border);
  root.style.setProperty('--accent', tokens.accent);
  root.style.setProperty('--accent-danger', tokens.danger);
  root.style.setProperty('--accent-text', accentTextColor(tokens.accent));
  root.style.setProperty('--accent-soft', accentAlpha(tokens.accent, light ? 0.12 : 0.16) ?? tokens.selBg);
  root.style.setProperty('--accent-ring', accentAlpha(tokens.accent, light ? 0.22 : 0.3) ?? tokens.selBg);
  root.style.setProperty('--accent-glow', accentAlpha(tokens.accent, light ? 0.24 : 0.38) ?? tokens.selBg);
  root.style.setProperty('--bg-window', light ? '#f1f3f7' : '#0f1117');
  root.style.setProperty('--bg-card', light ? '#ffffff' : '#171a22');
  root.style.setProperty(
    '--bg-overlay',
    light ? 'rgba(241, 243, 247, 0.94)' : 'rgba(8, 10, 15, 0.86)',
  );
  root.style.setProperty('--hover-bg', light ? 'rgba(24, 32, 52, 0.05)' : 'rgba(160, 180, 230, 0.065)');
  root.style.setProperty(
    '--separator',
    light ? 'rgba(24, 32, 52, 0.07)' : 'rgba(160, 180, 230, 0.085)',
  );
  root.style.setProperty(
    '--line-soft',
    light ? 'rgba(24, 32, 52, 0.09)' : 'rgba(160, 180, 230, 0.105)',
  );
  root.style.setProperty(
    '--surface-soft',
    light ? 'rgba(24, 32, 52, 0.035)' : 'rgba(160, 180, 230, 0.038)',
  );
  root.style.setProperty('--field-bg', light ? '#f3f5f9' : 'rgba(160, 180, 230, 0.06)');
  root.style.setProperty(
    '--field-border',
    light ? 'rgba(24, 32, 52, 0.11)' : 'rgba(160, 180, 230, 0.11)',
  );
  root.style.setProperty('--kbd-bg', light ? 'rgba(24, 32, 52, 0.05)' : 'rgba(255, 255, 255, 0.055)');
  root.style.setProperty(
    '--kbd-border',
    light ? 'rgba(24, 32, 52, 0.14)' : 'rgba(255, 255, 255, 0.14)',
  );
  root.style.setProperty('--chip-bg', light ? 'rgba(24, 32, 52, 0.05)' : 'rgba(255, 255, 255, 0.055)');
  root.style.setProperty('--shadow-color', light ? 'rgba(20, 26, 44, 0.16)' : 'rgba(0, 0, 0, 0.5)');
  root.style.setProperty(
    '--card-shadow',
    light
      ? '0 1px 2px rgba(20, 26, 44, 0.03), 0 14px 34px -26px rgba(20, 26, 44, 0.26)'
      : '0 1px 2px rgba(0, 0, 0, 0.2), 0 18px 40px -28px rgba(0, 0, 0, 0.65)',
  );
  root.style.setProperty('--card-highlight', light ? 'rgba(255, 255, 255, 0.8)' : 'rgba(255, 255, 255, 0.055)');
  root.style.setProperty('--switch-off', light ? 'rgba(24, 32, 52, 0.16)' : 'rgba(255, 255, 255, 0.16)');
  root.style.setProperty('--active-pill', light ? '#ffffff' : 'rgba(255, 255, 255, 0.1)');
  root.style.setProperty(
    '--active-pill-shadow',
    light
      ? '0 1px 2px rgba(20, 26, 44, 0.12), 0 0 0 0.5px rgba(20, 26, 44, 0.05)'
      : '0 1px 2px rgba(0, 0, 0, 0.3)',
  );
  root.style.setProperty('--success-fg', light ? '#18794e' : '#5ee07a');
  root.style.setProperty('--success-bg', light ? 'rgba(24, 121, 78, 0.12)' : 'rgba(40, 205, 65, 0.16)');
  root.style.setProperty('--warning-fg', light ? '#9a5b00' : '#ffb44d');
  root.style.setProperty('--warning-bg', light ? 'rgba(245, 158, 11, 0.14)' : 'rgba(255, 149, 0, 0.16)');
  root.dataset.base = theme.base;
  root.dataset.themeId = theme.themeId;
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
