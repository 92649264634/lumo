import type { IconName } from './types';

const FALLBACK_TONE = '#94a3b8';

/** 图标色调：同色调玻璃透镜（低饱和底 + 可读前景），取代高饱和渐变方块。 */
const TONES: Record<IconName, string> = {
  search: '#5b8cff',
  link: '#38bdf8',
  globe: '#38bdf8',
  app: '#a78bfa',
  folder: '#f59e0b',
  terminal: '#94a3b8',
  json: '#4ade80',
  yaml: '#e879f9',
  bolt: '#f59e0b',
  clipboard: '#2dd4bf',
  snippet: '#f472b6',
  image: '#fb7185',
  copy: '#60a5fa',
  pin: '#f472b6',
  edit: '#22d3ee',
  trash: '#f87171',
  sliders: '#60a5fa',
  palette: '#a78bfa',
  info: '#94a3b8',
  license: '#34d399',
  sync: '#38bdf8',
  update: '#84cc16',
  arrowUp: '#94a3b8',
  arrowDown: '#94a3b8',
  star: '#f59e0b',
  starFilled: '#f59e0b',
  more: '#94a3b8',
};

export function iconTone(icon: IconName): string {
  return TONES[icon] ?? FALLBACK_TONE;
}
