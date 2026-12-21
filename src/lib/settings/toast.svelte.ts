export type SettingsToastKind = 'info' | 'error';

class SettingsToastStore {
  message = $state<string | null>(null);
  kind = $state<SettingsToastKind>('info');
  private timer: ReturnType<typeof setTimeout> | null = null;

  show(message: string, kind: SettingsToastKind = 'info') {
    this.message = message;
    this.kind = kind;
    if (this.timer) clearTimeout(this.timer);
    this.timer = setTimeout(() => {
      this.message = null;
      this.timer = null;
    }, 2600);
  }
}

export const settingsToast = new SettingsToastStore();

export function showSettingsToast(message: string, kind: SettingsToastKind = 'info') {
  settingsToast.show(message, kind);
}
