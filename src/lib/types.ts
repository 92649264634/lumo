export type {
  Quicklink,
  QuicklinkInput,
  QuicklinkKind,
  SearchMode,
  SearchOutcome,
  SearchResultItem,
  SearchSection,
} from './bindings';

import type { SearchResultItem } from './bindings';

export interface ClipboardItem {
  id: string;
  kind: 'text' | 'image';
  text?: string;
  width?: number;
  height?: number;
  sourceApp: string;
  createdAt: number;
  pinned?: boolean;
}

export interface ClipboardResultItem {
  type: 'clipboard';
  id: string;
  clip: ClipboardItem;
}

export type ResultItem = SearchResultItem | ClipboardResultItem;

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
  | 'clipboard'
  | 'image'
  | 'bolt'
  | 'copy'
  | 'pin'
  | 'edit'
  | 'trash';

export interface ActionItem {
  id: string;
  label: string;
  icon: IconName;
  shortcut?: string;
  danger?: boolean;
}
