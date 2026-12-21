import type {
  ActionItem,
  ClipboardItem,
  ResultItem,
} from './types';

const EMPTY_CLIPBOARD_LIMIT = 4;
const MATCH_CLIPBOARD_LIMIT = 10;

export function clipDisplayTitle(clip: ClipboardItem): string {
  if (clip.kind === 'image') {
    return clip.width && clip.height ? `图片 ${clip.width}×${clip.height}` : '图片';
  }
  const text = (clip.text ?? '').replace(/\s+/g, ' ').trim();
  return text.length > 0 ? text : '（空文本）';
}

function clipboardResultItem(clip: ClipboardItem): ResultItem {
  return { type: 'clipboard', id: `clip:${clip.id}`, clip };
}

/** 临时 mock 检索：M3 剪贴板持久化后改为 Rust 侧统一检索 */
export function clipboardMockItems(query: string, clipboard: ClipboardItem[]): ResultItem[] {
  const q = query.trim().toLowerCase();
  if (q === '') {
    return [...clipboard]
      .sort(
        (a, b) =>
          Number(b.pinned ?? false) - Number(a.pinned ?? false) || b.createdAt - a.createdAt,
      )
      .slice(0, EMPTY_CLIPBOARD_LIMIT)
      .map(clipboardResultItem);
  }
  return clipboard
    .filter((clip) => {
      if (clip.kind === 'text') return (clip.text ?? '').toLowerCase().includes(q);
      return clip.sourceApp.toLowerCase().includes(q) || '图片'.includes(q);
    })
    .slice(0, MATCH_CLIPBOARD_LIMIT)
    .map(clipboardResultItem);
}

export function itemTitle(item: ResultItem): string {
  return item.type === 'quicklink' ? item.quicklink.title : clipDisplayTitle(item.clip);
}

export function actionsForItem(item: ResultItem, isMac: boolean): ActionItem[] {
  if (item.type === 'clipboard') {
    const alt = isMac ? '⌥↵' : 'Ctrl+↵';
    const isImage = item.clip.kind === 'image';
    return [
      { id: 'paste', label: isImage ? '粘贴图片' : '粘贴', icon: 'clipboard', shortcut: '↵' },
      { id: 'copy', label: isImage ? '仅复制图片' : '仅复制', icon: 'copy', shortcut: alt },
      { id: 'pin', label: item.clip.pinned ? '取消置顶' : '置顶', icon: 'pin' },
      { id: 'delete', label: '删除', icon: 'trash', danger: true },
    ];
  }
  const quicklink = item.quicklink;
  return [
    {
      id: 'run',
      label: quicklink.kind === 'search' ? '执行搜索' : '打开',
      icon: 'bolt',
      shortcut: '↵',
    },
    { id: 'edit', label: '编辑 Quicklink', icon: 'edit' },
    { id: 'delete', label: '删除', icon: 'trash', danger: true },
  ];
}

/** 仅用于剪贴板 mock 条目的动作反馈 */
export function runClipboardMockAction(item: ResultItem, actionId: string): string {
  const title = itemTitle(item);
  const isImage = item.type === 'clipboard' && item.clip.kind === 'image';
  switch (actionId) {
    case 'paste':
      return `已粘贴（mock）：${title}`;
    case 'copy':
      return `已复制（mock）：${title}`;
    case 'pin':
      return !isImage && item.type === 'clipboard' && item.clip.pinned
        ? '已取消置顶（mock）'
        : '已置顶（mock）';
    case 'delete':
      return `已删除（mock）：${title}`;
    default:
      return `已执行（mock）：${title}`;
  }
}
