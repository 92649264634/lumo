import type { ClipboardItem, Quicklink } from './types';

const now = Date.now();
const MIN = 60_000;
const HOUR = 60 * MIN;

export const MOCK_QUICKLINKS: Quicklink[] = [
  {
    id: 'ql-gh',
    keyword: 'gh',
    title: 'GitHub 搜索',
    kind: 'search',
    target: 'https://github.com/search?q={query}',
  },
  {
    id: 'ql-g',
    keyword: 'g',
    title: 'Google 搜索',
    kind: 'search',
    target: 'https://www.google.com/search?q={query}',
  },
  {
    id: 'ql-bd',
    keyword: 'bd',
    title: '百度搜索',
    kind: 'search',
    target: 'https://www.baidu.com/s?wd={query}',
  },
  {
    id: 'ql-mdn',
    keyword: 'mdn',
    title: 'MDN 搜索',
    kind: 'search',
    target: 'https://developer.mozilla.org/zh-CN/search?q={query}',
  },
  {
    id: 'ql-gh-home',
    keyword: 'ghu',
    title: '打开 GitHub',
    kind: 'link',
    target: 'https://github.com',
  },
  {
    id: 'ql-vscode',
    keyword: 'code',
    title: 'Visual Studio Code',
    kind: 'app',
    target: '/Applications/Visual Studio Code.app',
  },
  {
    id: 'ql-notes',
    keyword: 'notes',
    title: '打开笔记目录',
    kind: 'file',
    target: '~/Documents/Notes',
  },
];

export const MOCK_CLIPBOARD: ClipboardItem[] = [
  {
    id: 'clip-1',
    kind: 'text',
    text: 'git rebase -i origin/main',
    sourceApp: 'Terminal',
    createdAt: now - 1 * MIN,
  },
  {
    id: 'clip-2',
    kind: 'text',
    text: 'https://github.com/92649264634/lumo',
    sourceApp: 'Safari',
    createdAt: now - 3 * MIN,
  },
  {
    id: 'clip-3',
    kind: 'text',
    text: 'Tauri 2 + Rust + Svelte 5：单一强调色、系统字体、32px 行高',
    sourceApp: 'Notes',
    createdAt: now - 12 * MIN,
  },
  {
    id: 'clip-4',
    kind: 'image',
    width: 1920,
    height: 1080,
    sourceApp: 'Screenshot',
    createdAt: now - 20 * MIN,
  },
  {
    id: 'clip-5',
    kind: 'text',
    text: 'pnpm tauri dev',
    sourceApp: 'VS Code',
    createdAt: now - 40 * MIN,
  },
  {
    id: 'clip-6',
    kind: 'text',
    text: '开会时间改为周四 15:00',
    sourceApp: 'WeChat',
    createdAt: now - 2 * HOUR,
  },
];

export function relativeTime(ts: number): string {
  const diff = Math.max(0, Date.now() - ts);
  if (diff < MIN) return '刚刚';
  if (diff < HOUR) return `${Math.floor(diff / MIN)}m`;
  if (diff < 24 * HOUR) return `${Math.floor(diff / HOUR)}h`;
  return `${Math.floor(diff / (24 * HOUR))}d`;
}
