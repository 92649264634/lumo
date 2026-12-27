export type {
  ApplicationEntry,
  ClipboardChangedEvent,
  ClipboardItem,
  ClipboardKind,
  ClipboardPasteResult,
  FormatConfig,
  FormatResult,
  FormatToolKind,
  PermissionStatus,
  Quicklink,
  QuicklinkInput,
  QuicklinkKind,
  Snippet,
  SnippetInput,
  SearchMode,
  SearchOutcome,
  SearchResultItem,
  SearchSection,
} from './bindings';

import type { SearchResultItem } from './bindings';

export type ResultItem = SearchResultItem;

export interface ResultSection {
  id: string;
  title: string;
  items: ResultItem[];
}

export type IconName =
  | 'search'
  | 'link'
  | 'globe'
  | 'app'
  | 'folder'
  | 'terminal'
  | 'json'
  | 'yaml'
  | 'clipboard'
  | 'snippet'
  | 'image'
  | 'bolt'
  | 'copy'
  | 'pin'
  | 'edit'
  | 'trash'
  | 'sliders'
  | 'palette'
  | 'info'
  | 'license'
  | 'sync'
  | 'update'
  | 'arrowUp'
  | 'arrowDown'
  | 'star'
  | 'starFilled'
  | 'more';

export interface RecorderConflict {
  key: string;
  label: string;
  replaceable: boolean;
}

export interface ActionItem {
  id: string;
  label: string;
  icon: IconName;
  shortcut?: string;
  danger?: boolean;
}
