export type QuicklinkKind = 'search' | 'link' | 'app' | 'file' | 'command';

export interface Quicklink {
  id: string;
  keyword: string;
  title: string;
  kind: QuicklinkKind;
  target: string;
}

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

export type ResultItem =
  | { type: 'quicklink'; id: string; quicklink: Quicklink }
  | { type: 'clipboard'; id: string; clip: ClipboardItem };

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
