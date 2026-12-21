import type { ActionItem, ClipboardItem, ResultItem } from './types';

export function clipDisplayTitle(clip: ClipboardItem): string {
  if (clip.kind === 'image') {
    return clip.width && clip.height ? `图片 ${clip.width}×${clip.height}` : '图片';
  }
  const text = (clip.text ?? '').replace(/\s+/g, ' ').trim();
  const shortened = text.length > 200 ? `${text.slice(0, 200)}…` : text;
  return shortened.length > 0 ? shortened : '（空文本）';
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
      { id: 'preview', label: isImage ? '预览图片' : '预览全文', icon: 'image' },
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
