import type { QuicklinkKind } from '../bindings';
import type { IconName } from '../types';
import { t } from '../i18n/index.svelte.js';

export type QuicklinkMenuAction = 'up' | 'down' | 'fallback' | 'edit' | 'delete';

export const KIND_ORDER: QuicklinkKind[] = ['search', 'link', 'app', 'file', 'command'];

export const ICON_CHOICES: IconName[] = [
  'search',
  'link',
  'globe',
  'app',
  'folder',
  'terminal',
  'bolt',
  'clipboard',
  'pin',
  'copy',
];

export const KIND_ICON: Record<QuicklinkKind, IconName> = {
  search: 'search',
  link: 'globe',
  app: 'app',
  file: 'folder',
  command: 'terminal',
};

const KIND_LABEL_KEY: Record<QuicklinkKind, string> = {
  search: 'quicklink.kind.search',
  link: 'quicklink.kind.link',
  app: 'quicklink.kind.app',
  file: 'quicklink.kind.file',
  command: 'quicklink.kind.command',
};

export const KIND_HINT_KEY: Record<QuicklinkKind, string> = {
  search: 'quicklink.hint.search',
  link: 'quicklink.hint.link',
  app: 'quicklink.hint.app',
  file: 'quicklink.hint.file',
  command: 'quicklink.hint.command',
};

export const KIND_PLACEHOLDER: Record<QuicklinkKind, string> = {
  search: 'https://github.com/search?q={query}',
  link: 'https://github.com',
  app: '/Applications/Visual Studio Code.app',
  file: '~/Documents/Notes',
  command: 'echo {query}',
};

export const OPEN_WITH_VALUES = ['', 'edge', 'chrome', 'firefox'];
const OPEN_WITH_CACHE_KEY = 'lumo.quicklink.lastOpenWith';

export function kindLabel(kind: QuicklinkKind): string {
  return t(KIND_LABEL_KEY[kind]);
}

export function openWithOptions() {
  return [
    { value: '', label: t('quicklink.openWith.default'), icon: 'default' },
    { value: 'edge', label: 'Microsoft Edge', icon: 'edge' },
    { value: 'chrome', label: 'Google Chrome', icon: 'chrome' },
    { value: 'firefox', label: 'Mozilla Firefox', icon: 'firefox' },
  ];
}

export function openWithLabel(value: string | null | undefined): string {
  return (
    openWithOptions().find((option) => option.value === (value ?? ''))?.label ??
    t('quicklink.openWith.default')
  );
}

export function readCachedOpenWith(): string {
  try {
    const cached = localStorage.getItem(OPEN_WITH_CACHE_KEY);
    return cached !== null && OPEN_WITH_VALUES.includes(cached) ? cached : '';
  } catch {
    return '';
  }
}

export function rememberOpenWith(value: string): void {
  if (!OPEN_WITH_VALUES.includes(value)) return;
  try {
    localStorage.setItem(OPEN_WITH_CACHE_KEY, value);
  } catch {
    // 存储不可用时仅跳过记忆，不影响本次选择
  }
}

export function isIconUrl(value: string | null | undefined): boolean {
  const trimmed = value?.trim();
  if (!trimmed || !/^https?:\/\//i.test(trimmed) || /\s/.test(trimmed)) return false;
  try {
    const parsed = new URL(trimmed);
    return (parsed.protocol === 'http:' || parsed.protocol === 'https:') && Boolean(parsed.hostname);
  } catch {
    return false;
  }
}

export function quicklinkIconUrl(quicklink: { icon: string | null }): string | undefined {
  const value = quicklink.icon?.trim();
  return value && isIconUrl(value) ? value : undefined;
}

export function displayIcon(quicklink: {
  icon: string | null;
  kind: QuicklinkKind;
}): IconName {
  if (quicklink.icon && (ICON_CHOICES as string[]).includes(quicklink.icon)) {
    return quicklink.icon as IconName;
  }
  return KIND_ICON[quicklink.kind];
}
