import type { ActionItem, ClipboardItem, ResultItem } from './types';
import { t } from './i18n/index.svelte.js';

export function clipDisplayTitle(clip: ClipboardItem): string {
  if (clip.kind === 'image') {
    return clip.width && clip.height
      ? t('clipboard.imageSize', { w: clip.width, h: clip.height })
      : t('clipboard.image');
  }
  const text = (clip.text ?? '').replace(/\s+/g, ' ').trim();
  const shortened = text.length > 200 ? `${text.slice(0, 200)}…` : text;
  return shortened.length > 0 ? shortened : t('clipboard.emptyText');
}

export function itemTitle(item: ResultItem): string {
  if (item.type === 'quicklink') return item.quicklink.title;
  if (item.type === 'application') return item.application.name;
  if (item.type === 'snippet') return item.snippet.title;
  if (item.type === 'formatTool') {
    return `${item.tool.toUpperCase()} 格式化工具`;
  }
  return clipDisplayTitle(item.clip);
}

export function actionsForItem(item: ResultItem, isMac: boolean, mergeCount = 0): ActionItem[] {
  if (item.type === 'formatTool') {
    return [
      {
        id: 'run',
        label: t('action.open'),
        icon: item.tool === 'json' ? 'json' : 'yaml',
        shortcut: '↵',
      },
    ];
  }
  if (item.type === 'application') {
    return [
      { id: 'run', label: t('action.open'), icon: 'app', shortcut: '↵' },
      {
        id: 'reveal',
        label: isMac ? t('action.revealInFinder') : t('action.revealInExplorer'),
        icon: 'folder',
      },
      { id: 'copy-path', label: t('action.copyPath'), icon: 'copy' },
      { id: 'create-quicklink', label: t('action.createQuicklink'), icon: 'bolt' },
    ];
  }
  const mod = isMac ? '⌘' : 'Ctrl+';
  const shift = isMac ? '⇧' : 'Shift+';
  const altEnter = isMac ? '⌥↵' : 'Alt+↵';
  const deleteKey = isMac ? `${mod}⌫` : 'Ctrl+Backspace';
  if (item.type === 'clipboard') {
    const isImage = item.clip.kind === 'image';
    const actions: ActionItem[] = [];
    if (!isImage && mergeCount >= 2) {
      actions.push({
        id: 'merge',
        label: t('action.mergePaste', { count: mergeCount }),
        icon: 'copy',
      });
    }
    return [
      ...actions,
      {
        id: 'paste',
        label: isImage ? t('action.pasteImage') : t('action.paste'),
        icon: 'clipboard',
        shortcut: '↵',
      },
      {
        id: 'copy',
        label: isImage ? t('action.copyImage') : t('action.copy'),
        icon: 'copy',
        shortcut: altEnter,
      },
      {
        id: 'preview',
        label: isImage ? t('action.previewImage') : t('action.preview'),
        icon: 'image',
        shortcut: `${mod}Y`,
      },
      {
        id: 'pin',
        label: item.clip.pinned ? t('action.unpin') : t('action.pin'),
        icon: 'pin',
        shortcut: `${mod}${shift}P`,
      },
      { id: 'delete', label: t('action.delete'), icon: 'trash', shortcut: deleteKey, danger: true },
    ];
  }
  if (item.type === 'snippet') {
    return [
      {
        id: 'paste',
        label: t('action.paste'),
        icon: 'clipboard',
        shortcut: '↵',
      },
      {
        id: 'copy',
        label: t('action.copy'),
        icon: 'copy',
        shortcut: altEnter,
      },
      {
        id: 'edit',
        label: t('action.editSnippet'),
        icon: 'edit',
        shortcut: `${mod}E`,
      },
      { id: 'delete', label: t('action.delete'), icon: 'trash', shortcut: deleteKey, danger: true },
    ];
  }
  const quicklink = item.quicklink;
  return [
    {
      id: 'run',
      label: quicklink.kind === 'search' ? t('action.runSearch') : t('action.open'),
      icon: 'bolt',
      shortcut: '↵',
    },
    { id: 'edit', label: t('action.editQuicklink'), icon: 'edit', shortcut: `${mod}E` },
    { id: 'delete', label: t('action.delete'), icon: 'trash', shortcut: deleteKey, danger: true },
  ];
}

export interface TitleChunk {
  text: string;
  match?: boolean;
}

/** 把命中查询词的片段标出来（大小写不敏感，全部命中）。 */
export function splitHighlight(text: string, query: string): TitleChunk[] {
  const q = query.trim();
  if (!q) return [{ text }];
  const lower = text.toLowerCase();
  const needle = q.toLowerCase();
  const out: TitleChunk[] = [];
  let cursor = 0;
  while (cursor < text.length) {
    const index = lower.indexOf(needle, cursor);
    if (index === -1) {
      out.push({ text: text.slice(cursor) });
      break;
    }
    if (index > cursor) out.push({ text: text.slice(cursor, index) });
    out.push({ text: text.slice(index, index + q.length), match: true });
    cursor = index + q.length;
  }
  return out.filter((chunk) => chunk.text.length > 0);
}
