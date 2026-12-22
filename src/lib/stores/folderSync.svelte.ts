import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type {
  FolderSyncConfig,
  FolderSyncConfigInput,
  FolderSyncReport,
  FolderSyncValidateReport,
} from '../bindings';
import { errorText } from '../services/ipc';

const PERIODIC_SYNC_INTERVAL_MS = 60 * 1000;

class FolderSyncStore {
  config = $state<FolderSyncConfig | null>(null);
  status = $state<'idle' | 'syncing' | 'error'>('idle');
  lastReport = $state<FolderSyncReport | null>(null);
  lastError = $state<string | null>(null);
  private timer: ReturnType<typeof setInterval> | null = null;
  private unsubs: (() => void)[] = [];
  private started = false;

  /** 启动后台同步：事件订阅 + 首次拉取配置 + 启动时同步一次 + 60 秒轮询（对应 asyar folderSyncService 的触发模型）。 */
  async init(): Promise<void> {
    if (this.started) return;
    this.started = true;
    const unlistenConfig = await listen('folder-sync://config-changed', () => {
      void this.refreshConfig().then(() => {
        if (this.isReady()) void this.syncNow();
      });
    });
    const unlistenCompleted = await listen<FolderSyncReport>('folder-sync://completed', (event) => {
      this.lastReport = event.payload;
      this.lastError = null;
    });
    this.unsubs.push(unlistenConfig, unlistenCompleted);

    try {
      await this.refreshConfig();
    } catch (err) {
      this.lastError = errorText(err);
    }
    if (this.isReady()) void this.syncNow();
    this.timer = setInterval(() => {
      if (this.isReady()) void this.syncNow();
    }, PERIODIC_SYNC_INTERVAL_MS);
  }

  dispose(): void {
    if (this.timer) {
      clearInterval(this.timer);
      this.timer = null;
    }
    for (const unsub of this.unsubs) unsub();
    this.unsubs = [];
    this.started = false;
  }

  isReady(): boolean {
    const config = this.config;
    return (
      !!config &&
      config.enabled &&
      !!config.folderPath &&
      config.folderPath.trim() !== '' &&
      config.categories.length > 0
    );
  }

  clearError(): void {
    this.lastError = null;
    if (this.status === 'error') this.status = 'idle';
  }

  async refreshConfig(): Promise<FolderSyncConfig> {
    const config = await invoke<FolderSyncConfig>('folder_sync_get_config');
    this.config = config;
    return config;
  }

  async updateConfig(patch: Partial<FolderSyncConfigInput>): Promise<FolderSyncConfig> {
    const current = this.config ?? (await this.refreshConfig());
    const input: FolderSyncConfigInput = {
      enabled: patch.enabled ?? current.enabled,
      folderPath: 'folderPath' in patch ? patch.folderPath ?? null : current.folderPath,
      categories: patch.categories ?? current.categories,
    };
    const next = await invoke<FolderSyncConfig>('folder_sync_update_config', { input });
    this.config = next;
    return next;
  }

  async pickFolder(): Promise<string | null> {
    const path = await invoke<string | null>('folder_sync_pick_folder');
    if (!path) return null;
    await this.updateConfig({ folderPath: path });
    return path;
  }

  async validate(folderPath: string): Promise<FolderSyncValidateReport> {
    return invoke<FolderSyncValidateReport>('folder_sync_validate', { folderPath });
  }

  async syncNow(): Promise<void> {
    if (this.status === 'syncing') return;
    this.status = 'syncing';
    this.lastError = null;
    try {
      const report = await invoke<FolderSyncReport>('folder_sync_run');
      this.lastReport = report;
      this.status = 'idle';
      await this.refreshConfig();
    } catch (err) {
      this.status = 'error';
      this.lastError = errorText(err);
    }
  }
}

export const folderSyncStore = new FolderSyncStore();
