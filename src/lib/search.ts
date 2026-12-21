import type { ActionItem, ClipboardItem, Quicklink, ResultItem, ResultSection } from './types';

export interface SearchOutcome {
  mode: 'list' | 'arg';
  sections: ResultSection[];
  argQuicklink?: Quicklink;
  argText?: string;
  argPreviewUrl?: string;
}

const EMPTY_CLIPBOARD_LIMIT = 4;
const EMPTY_QUICKLINK_LIMIT = 4;
const MATCH_QUICKLINK_LIMIT = 5;
const MATCH_CLIPBOARD_LIMIT = 10;

function detectArgMode(
  query: string,
  quicklinks: Quicklink[],
): { quicklink: Quicklink; arg: string } | null {
  const candidates = quicklinks
    .filter((q) => q.kind === 'search')
    .sort((a, b) => b.keyword.length - a.keyword.length);
  for (const quicklink of candidates) {
    const prefix = `${quicklink.keyword} `;
    if (query.startsWith(prefix)) {
      return { quicklink, arg: query.slice(prefix.length) };
    }
  }
  return null;
}

export function renderQuicklinkUrl(target: string, arg: string): string {
  return target.replaceAll('{query}', encodeURIComponent(arg.trim()));
}

function previewText(clip: ClipboardItem): string {
  if (clip.kind === 'image') {
    return clip.width && clip.height ? `图片 ${clip.width}×${clip.height}` : '图片';
  }
  const text = (clip.text ?? '').replace(/\s+/g, ' ').trim();
  return text.length > 0 ? text : '（空文本）';
}

export function clipDisplayTitle(clip: ClipboardItem): string {
  return previewText(clip);
}

function quicklinkItem(ql: Quicklink): ResultItem {
  return { type: 'quicklink', id: `ql:${ql.id}`, quicklink: ql };
}

function clipboardResultItem(clip: ClipboardItem): ResultItem {
  return { type: 'clipboard', id: `clip:${clip.id}`, clip };
}

export function searchMock(
  query: string,
  quicklinks: Quicklink[],
  clipboard: ClipboardItem[],
): SearchOutcome {
  const argMatch = detectArgMode(query, quicklinks);
  if (argMatch) {
    const { quicklink, arg } = argMatch;
    return {
      mode: 'arg',
      argQuicklink: quicklink,
      argText: arg,
      argPreviewUrl: renderQuicklinkUrl(quicklink.target, arg),
      sections: [
        {
          id: 'quicklinks',
          title: 'QUICKLINKS',
          items: [quicklinkItem(quicklink)],
        },
      ],
    };
  }

  const q = query.trim().toLowerCase();
  if (q === '') {
    const clipItems = [...clipboard]
      .sort((a, b) => Number(b.pinned ?? false) - Number(a.pinned ?? false) || b.createdAt - a.createdAt)
      .slice(0, EMPTY_CLIPBOARD_LIMIT)
      .map(clipboardResultItem);
    const quickItems = quicklinks.slice(0, EMPTY_QUICKLINK_LIMIT).map(quicklinkItem);
    return {
      mode: 'list',
      sections: [
        { id: 'clipboard', title: 'CLIPBOARD', items: clipItems },
        { id: 'quicklinks', title: 'QUICKLINKS', items: quickItems },
      ],
    };
  }

  const matchedQuicklinks = quicklinks
    .filter(
      (ql) => ql.title.toLowerCase().includes(q) || ql.keyword.toLowerCase().startsWith(q),
    )
    .slice(0, MATCH_QUICKLINK_LIMIT)
    .map(quicklinkItem);

  const matchedClipboard = clipboard
    .filter((clip) => {
      if (clip.kind === 'text') return (clip.text ?? '').toLowerCase().includes(q);
      return clip.sourceApp.toLowerCase().includes(q) || '图片'.includes(q);
    })
    .slice(0, MATCH_CLIPBOARD_LIMIT)
    .map(clipboardResultItem);

  const sections: ResultSection[] = [];
  if (matchedQuicklinks.length > 0) {
    sections.push({ id: 'quicklinks', title: 'QUICKLINKS', items: matchedQuicklinks });
  }
  if (matchedClipboard.length > 0) {
    sections.push({ id: 'clipboard', title: 'CLIPBOARD', items: matchedClipboard });
  }
  return { mode: 'list', sections };
}

export function itemTitle(item: ResultItem): string {
  return item.type === 'quicklink' ? item.quicklink.title : clipDisplayTitle(item.clip);
}

export function actionsForItem(item: ResultItem, isMac: boolean): ActionItem[] {
  const alt = isMac ? '⌥↵' : 'Ctrl+↵';
  if (item.type === 'clipboard') {
    const isImage = item.clip.kind === 'image';
    return [
      { id: 'paste', label: isImage ? '粘贴图片' : '粘贴', icon: 'clipboard', shortcut: '↵' },
      { id: 'copy', label: isImage ? '仅复制图片' : '仅复制', icon: 'copy', shortcut: alt },
      {
        id: 'pin',
        label: item.clip.pinned ? '取消置顶' : '置顶',
        icon: 'pin',
      },
      { id: 'delete', label: '删除', icon: 'trash', danger: true },
    ];
  }
  const ql = item.quicklink;
  if (ql.kind === 'search') {
    return [
      { id: 'run', label: '执行搜索', icon: 'bolt', shortcut: '↵' },
      { id: 'copy-target', label: '复制链接模板', icon: 'copy' },
      { id: 'edit', label: '编辑 Quicklink', icon: 'edit' },
      { id: 'delete', label: '删除', icon: 'trash', danger: true },
    ];
  }
  return [
    { id: 'run', label: '打开', icon: 'bolt', shortcut: '↵' },
    { id: 'copy-target', label: '复制目标', icon: 'copy' },
    { id: 'edit', label: '编辑 Quicklink', icon: 'edit' },
    { id: 'delete', label: '删除', icon: 'trash', danger: true },
  ];
}

export function runMockAction(item: ResultItem, actionId: string): string {
  const title = itemTitle(item);
  if (actionId === 'delete') {
    return `已删除（mock）：${title}`;
  }
  if (actionId === 'pin') {
    return item.type === 'clipboard' && item.clip.pinned
      ? '已取消置顶（mock）'
      : '已置顶（mock）';
  }
  if (actionId === 'copy' || actionId === 'copy-target') {
    return '已复制到剪贴板（mock）';
  }
  if (actionId === 'edit') {
    return '打开编辑（mock）';
  }
  return `已执行（mock）：${title}`;
}
