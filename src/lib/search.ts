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
  return item.type === 'quicklink' ? item.quicklink.title : clipDisplayTitle(item.clip);
}

export function actionsForItem(item: ResultItem, isMac: boolean, mergeCount = 0): ActionItem[] {
  if (item.type === 'clipboard') {
    const alt = isMac ? '⌥↵' : 'Ctrl+↵';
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
        shortcut: alt,
      },
      {
        id: 'preview',
        label: isImage ? t('action.previewImage') : t('action.preview'),
        icon: 'image',
      },
      {
        id: 'pin',
        label: item.clip.pinned ? t('action.unpin') : t('action.pin'),
        icon: 'pin',
      },
      { id: 'delete', label: t('action.delete'), icon: 'trash', danger: true },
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
    { id: 'edit', label: t('action.editQuicklink'), icon: 'edit' },
    { id: 'delete', label: t('action.delete'), icon: 'trash', danger: true },
  ];
}
