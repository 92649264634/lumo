import { invoke } from '@tauri-apps/api/core';

class AppIconStore {
  icons = $state<Record<string, string | null>>({});
  private pending = new Set<string>();

  icon(id: string): string | null {
    return this.icons[id] ?? null;
  }

  request(id: string): void {
    if (id in this.icons || this.pending.has(id)) return;
    this.pending.add(id);
    void invoke<string | null>('application_icon', { id })
      .then((url) => {
        this.icons = { ...this.icons, [id]: url };
      })
      .catch(() => {
        this.icons = { ...this.icons, [id]: null };
      })
      .finally(() => {
        this.pending.delete(id);
      });
  }
}

export const appIconStore = new AppIconStore();
