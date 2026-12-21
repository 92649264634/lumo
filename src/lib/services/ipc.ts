import { invoke } from '@tauri-apps/api/core';
import type {
  ClipboardItem,
  ClipboardPasteResult,
  PermissionStatus,
  Quicklink,
  QuicklinkInput,
  SearchOutcome,
} from '../bindings';

export const api = {
  searchItems: (query: string) => invoke<SearchOutcome>('search_items', { query }),
  quicklinkList: () => invoke<Quicklink[]>('quicklink_list'),
  quicklinkCreate: (input: QuicklinkInput) => invoke<Quicklink>('quicklink_create', { input }),
  quicklinkUpdate: (id: string, input: QuicklinkInput) =>
    invoke<Quicklink>('quicklink_update', { id, input }),
  quicklinkDelete: (id: string) => invoke<void>('quicklink_delete', { id }),
  quicklinkExecute: (id: string, arg?: string) =>
    invoke<void>('quicklink_execute', { id, arg: arg ?? null }),
  clipboardPaste: (id: number, mode: 'paste' | 'copy' = 'paste') =>
    invoke<ClipboardPasteResult>('clipboard_paste', { id, mode }),
  clipboardDelete: (id: number) => invoke<void>('clipboard_delete', { id }),
  clipboardTogglePin: (id: number) => invoke<ClipboardItem>('clipboard_toggle_pin', { id }),
  clipboardClear: () => invoke<void>('clipboard_clear'),
  clipboardSetPaused: (paused: boolean) => invoke<void>('clipboard_set_paused', { paused }),
  clipboardPaused: () => invoke<boolean>('clipboard_paused'),
  clipboardGetImage: (id: number) => invoke<string>('clipboard_get_image', { id }),
  permissionStatus: () => invoke<PermissionStatus>('permission_status'),
  openAccessibilitySettings: () => invoke<void>('open_accessibility_settings'),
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
