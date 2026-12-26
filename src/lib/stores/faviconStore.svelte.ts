import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type { FaviconEntry } from '../bindings';
import { logFrontend } from '../services/frontendLog';

const EVENT_UPDATED = 'favicons://updated';

class FaviconStore {
  icons = $state<Record<string, string>>({});
  rejected = $state<Record<string, boolean>>({});

  private tracked = new Set<string>();
  private listenerStarted = false;
  private loading = false;
  private queued = false;
  private refreshTimer: ReturnType<typeof setTimeout> | null = null;

  request(targets: (string | null | undefined)[]): void {
    let added = false;
    for (const raw of targets) {
      const target = raw?.trim();
      if (!target) continue;
      if (!this.tracked.has(target)) {
        this.tracked.add(target);
        added = true;
      }
    }
    if (!added) return;
    this.ensureListener();
    void this.fetchTracked();
  }

  icon(target: string | null | undefined): string | undefined {
    if (!target || this.rejected[target]) return undefined;
    return this.icons[target];
  }

  reject(target: string): void {
    if (this.rejected[target]) return;
    this.rejected = { ...this.rejected, [target]: true };
  }

  private ensureListener(): void {
    if (this.listenerStarted) return;
    this.listenerStarted = true;
    void listen(EVENT_UPDATED, () => {
      if (this.refreshTimer) return;
      this.refreshTimer = setTimeout(() => {
        this.refreshTimer = null;
        void this.fetchTracked();
      }, 60);
    })
      .then(() => {
        if (this.tracked.size > 0) void this.fetchTracked();
      })
      .catch((err) => {
        this.listenerStarted = false;
        console.error('favicons listener failed', err);
        logFrontend('warn', `favicons listener failed: ${String(err)}`);
      });
  }

  private async fetchTracked(): Promise<void> {
    if (this.loading) {
      this.queued = true;
      return;
    }
    this.loading = true;
    try {
      const targets = [...this.tracked];
      const entries = await invoke<FaviconEntry[]>('quicklink_favicons', { targets });
      if (entries.length > 0) {
        const next = { ...this.icons };
        let changed = false;
        for (const entry of entries) {
          if (next[entry.target] !== entry.dataUrl) {
            next[entry.target] = entry.dataUrl;
            changed = true;
          }
        }
        if (changed) this.icons = next;
      }
    } catch (err) {
      console.error('quicklink_favicons failed', err);
      logFrontend('warn', `quicklink_favicons failed: ${String(err)}`);
    } finally {
      this.loading = false;
      if (this.queued) {
        this.queued = false;
        void this.fetchTracked();
      }
    }
  }
}

export const faviconStore = new FaviconStore();
