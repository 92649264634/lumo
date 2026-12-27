import { invoke } from '@tauri-apps/api/core';
import type {
  AppInfo,
  ApplicationEntry,
  AppSettings,
  BookmarkImportInput,
  BookmarkImportPreview,
  BookmarkSource,
  CacheCleanupReport,
  ClipboardStats,
  ClipboardItem,
  ClipboardKind,
  ClipboardPasteResult,
  FaviconEntry,
  FormatResult,
  FormatToolKind,
  OnboardingState,
  PermissionStatus,
  Quicklink,
  QuicklinkImportReport,
  QuicklinkInput,
  SearchOutcome,
  Snippet,
  SnippetInput,
  ThemeImportResult,
  UpdateReleaseNotes,
  UpdateState,
} from '../bindings';

export const api = {
  searchItems: (query: string, scope?: 'quicklinks' | 'clipboard', clipboardKind?: ClipboardKind) =>
    invoke<SearchOutcome>('search_items', {
      query,
      scope: scope ?? null,
      clipboardKind: clipboardKind ?? null,
    }),
  quicklinkList: () => invoke<Quicklink[]>('quicklink_list'),
  quicklinkCreate: (input: QuicklinkInput) => invoke<Quicklink>('quicklink_create', { input }),
  quicklinkUpdate: (id: string, input: QuicklinkInput) =>
    invoke<Quicklink>('quicklink_update', { id, input }),
  quicklinkDelete: (id: string) => invoke<void>('quicklink_delete', { id }),
  quicklinkClear: () => invoke<void>('quicklink_clear'),
  quicklinkMove: (id: string, direction: 'up' | 'down') =>
    invoke<Quicklink[]>('quicklink_move', { id, direction }),
  quicklinkResetUsage: (id?: string) =>
    invoke<Quicklink[]>('quicklink_reset_usage', { id: id ?? null }),
  quicklinkSetFallback: (id: string, fallback: boolean) =>
    invoke<Quicklink[]>('quicklink_set_fallback', { id, fallback }),
  quicklinkSetHotkey: (id: string, hotkey: string | null) =>
    invoke<Quicklink[]>('quicklink_set_hotkey', { id, hotkey }),
  quicklinkExecute: (id: string, arg?: string) =>
    invoke<void>('quicklink_execute', { id, arg: arg ?? null }),
  openApplication: (id: string) => invoke<void>('open_application', { id }),
  applicationList: () => invoke<ApplicationEntry[]>('application_list'),
  applicationDefaultScopes: () => invoke<string[]>('application_default_scopes'),
  pickFolder: () => invoke<string | null>('folder_sync_pick_folder'),
  applicationIcon: (id: string) => invoke<string | null>('application_icon', { id }),
  revealApplication: (id: string) => invoke<void>('reveal_application', { id }),
  copyApplicationPath: (id: string) => invoke<void>('copy_application_path', { id }),
  createQuicklinkFromApplication: (id: string) =>
    invoke<Quicklink>('create_quicklink_from_application', { id }),
  quicklinkFavicons: (targets: string[]) =>
    invoke<FaviconEntry[]>('quicklink_favicons', { targets }),
  clipboardPaste: (id: number, mode: 'paste' | 'copy' = 'paste') =>
    invoke<ClipboardPasteResult>('clipboard_paste', { id, mode }),
  snippetList: () => invoke<Snippet[]>('snippet_list'),
  snippetCreate: (input: SnippetInput) => invoke<Snippet>('snippet_create', { input }),
  snippetUpdate: (id: string, input: SnippetInput) => invoke<Snippet>('snippet_update', { id, input }),
  snippetDelete: (id: string) => invoke<void>('snippet_delete', { id }),
  snippetMove: (id: string, direction: 'up' | 'down') =>
    invoke<Snippet[]>('snippet_move', { id, direction }),
  snippetPaste: (id: string, mode: 'paste' | 'copy' = 'paste') =>
    invoke<ClipboardPasteResult>('snippet_paste', { id, mode }),
  clipboardDelete: (id: number) => invoke<void>('clipboard_delete', { id }),
  clipboardTogglePin: (id: number) => invoke<ClipboardItem>('clipboard_toggle_pin', { id }),
  clipboardClear: () => invoke<void>('clipboard_clear'),
  clipboardSetPaused: (paused: boolean) => invoke<void>('clipboard_set_paused', { paused }),
  clipboardPaused: () => invoke<boolean>('clipboard_paused'),
  clipboardGetImage: (id: number) => invoke<string>('clipboard_get_image', { id }),
  clipboardStats: () => invoke<ClipboardStats>('clipboard_stats'),
  clipboardCleanupCache: () => invoke<CacheCleanupReport>('clipboard_cleanup_cache'),
  clipboardPasteMerged: (ids: number[]) =>
    invoke<ClipboardPasteResult>('clipboard_paste_merged', { ids }),
  permissionStatus: () => invoke<PermissionStatus>('permission_status'),
  openAccessibilitySettings: () => invoke<void>('open_accessibility_settings'),
  hideLauncher: () => invoke<void>('hide_launcher_cmd'),
  setLauncherHeight: (height: number) => invoke<void>('set_launcher_height', { height }),
  openSettings: (tab?: string) => invoke<void>('open_settings', { tab: tab ?? null }),
  settingsTakeInitialTab: () => invoke<string | null>('settings_take_initial_tab'),
  quicklinkExportFile: () => invoke<string | null>('quicklink_export_file'),
  quicklinkListBookmarkSources: () =>
    invoke<BookmarkSource[]>('quicklink_list_bookmark_sources'),
  quicklinkPreviewBookmarksSource: (path: string) =>
    invoke<BookmarkImportPreview>('quicklink_preview_bookmarks_source', { path }),
  quicklinkPickBookmarksFile: () =>
    invoke<BookmarkImportPreview | null>('quicklink_pick_bookmarks_file'),
  quicklinkImportBookmarks: (
    bookmarks: BookmarkImportInput[],
    openWith?: string | null,
    sourcePath?: string | null,
  ) =>
    invoke<QuicklinkImportReport>('quicklink_import_bookmarks', {
      bookmarks,
      openWith: openWith ?? null,
      sourcePath: sourcePath ?? null,
    }),
  quicklinkImportFile: () => invoke<QuicklinkImportReport | null>('quicklink_import_file'),
  themeExportFile: () => invoke<string | null>('theme_export_file'),
  themeImportFile: () => invoke<ThemeImportResult | null>('theme_import_file'),
  autostartGet: () => invoke<boolean>('autostart_get'),
  autostartSet: (enabled: boolean) => invoke<boolean>('autostart_set', { enabled }),
  onboardingState: () => invoke<OnboardingState>('onboarding_state'),
  onboardingComplete: () => invoke<void>('onboarding_complete'),
  appInfo: () => invoke<AppInfo>('app_info'),
  openDataDir: () => invoke<void>('open_data_dir'),
  openLogDir: () => invoke<void>('open_log_dir'),
  openFolderPath: (path: string) => invoke<void>('open_folder_path', { path }),
  copyText: (text: string) => invoke<void>('copy_text', { text }),
  updateGetState: () => invoke<UpdateState>('update_get_state'),
  updateCheck: () => invoke<UpdateState>('update_check'),
  updateDownload: () => invoke<UpdateState>('update_download'),
  updateInstall: () => invoke<void>('update_install'),
  updateGetVersionNotes: (version?: string | null) =>
    invoke<UpdateReleaseNotes>('update_get_version_notes', { version: version ?? null }),
  updateAckReleaseNotes: () => invoke<UpdateState>('update_ack_release_notes'),
  openReleasesPage: () => invoke<void>('open_releases_page'),
  openExternalUrl: (url: string) => invoke<void>('open_external_url', { url }),
  openFeedbackPage: () => invoke<void>('open_feedback_page'),
  exportDiagnostics: () => invoke<string | null>('export_diagnostics'),
  frontmostApp: () => invoke<string | null>('frontmost_app'),
  spotlightHotkey: () => invoke<string | null>('spotlight_hotkey'),
  disableSpotlightHotkey: () => invoke<void>('disable_spotlight_hotkey'),
  setHotkeyRecording: (recording: boolean) =>
    invoke<void>('hotkey_recording_set', { recording }),
  hotkeyCaptureStart: () => invoke<void>('hotkey_capture_start'),
  hotkeyCaptureStop: () => invoke<void>('hotkey_capture_stop'),
  hotkeysSuspend: () => invoke<void>('hotkeys_suspend'),
  hotkeysResume: () => invoke<void>('hotkeys_resume'),
  frontendLog: (level: 'info' | 'warn' | 'error', message: string) =>
    invoke<void>('frontend_log', { level, message }),
  settingsGet: () => invoke<AppSettings>('settings_get'),
  settingsUpdateSection: (section: string, patch: Record<string, unknown>) =>
    invoke<AppSettings>('settings_update_section', { section, patch }),
  formatText: (kind: FormatToolKind, input: string, minify: boolean) =>
    invoke<FormatResult>('format_text', { kind, input, minify }),
  formatJsonEscape: (input: string, mode: 'escape' | 'unescape') =>
    invoke<string>('format_json_escape', { input, mode }),
  formatClipboardWrite: (text: string) =>
    invoke<void>('format_clipboard_write', { text }),
  openFormatTool: (kind: FormatToolKind) => invoke<void>('open_format_tool', { kind }),
  hideFormatTool: () => invoke<void>('hide_format_tool'),
  backToLauncherFromFormat: () => invoke<void>('back_to_launcher_from_format'),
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
