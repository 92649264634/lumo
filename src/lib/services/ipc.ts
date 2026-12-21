import { invoke } from '@tauri-apps/api/core';
import type { Quicklink, QuicklinkInput, SearchOutcome } from '../bindings';

export const api = {
  searchItems: (query: string) => invoke<SearchOutcome>('search_items', { query }),
  quicklinkList: () => invoke<Quicklink[]>('quicklink_list'),
  quicklinkCreate: (input: QuicklinkInput) => invoke<Quicklink>('quicklink_create', { input }),
  quicklinkUpdate: (id: string, input: QuicklinkInput) =>
    invoke<Quicklink>('quicklink_update', { id, input }),
  quicklinkDelete: (id: string) => invoke<void>('quicklink_delete', { id }),
  quicklinkExecute: (id: string, arg?: string) =>
    invoke<void>('quicklink_execute', { id, arg: arg ?? null }),
  hideLauncher: () => invoke<void>('hide_launcher_cmd'),
  setLauncherHeight: (height: number) => invoke<void>('set_launcher_height', { height }),
  openSettings: () => invoke<void>('open_settings'),
};

export function errorText(err: unknown): string {
  if (typeof err === 'string') return err;
  if (err instanceof Error) return err.message;
  try {
    return JSON.stringify(err);
  } catch {
    return String(err);
  }
}
