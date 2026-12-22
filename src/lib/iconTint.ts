import type { IconName } from './types';

export interface IconTint {
  background: string;
  foreground: string;
}

const WHITE = '#ffffff';
const DARK_INK = '#2b1a00';

const TINTS: Record<IconName, IconTint> = {
  search: { background: 'linear-gradient(135deg, #4f8cff, #2563eb)', foreground: WHITE },
  link: { background: 'linear-gradient(135deg, #38bdf8, #0284c7)', foreground: WHITE },
  globe: { background: 'linear-gradient(135deg, #38bdf8, #0284c7)', foreground: WHITE },
  app: { background: 'linear-gradient(135deg, #a78bfa, #6d28d9)', foreground: WHITE },
  folder: { background: 'linear-gradient(135deg, #fbbf24, #d97706)', foreground: DARK_INK },
  terminal: { background: 'linear-gradient(135deg, #475569, #1e293b)', foreground: WHITE },
  bolt: { background: 'linear-gradient(135deg, #fbbf24, #d97706)', foreground: DARK_INK },
  clipboard: { background: 'linear-gradient(135deg, #2ec4b6, #0f766e)', foreground: WHITE },
  image: { background: 'linear-gradient(135deg, #fb7185, #be123c)', foreground: WHITE },
  copy: { background: 'linear-gradient(135deg, #60a5fa, #2563eb)', foreground: WHITE },
  pin: { background: 'linear-gradient(135deg, #f472b6, #db2777)', foreground: WHITE },
  edit: { background: 'linear-gradient(135deg, #22d3ee, #0891b2)', foreground: WHITE },
  trash: { background: 'linear-gradient(135deg, #f87171, #b91c1c)', foreground: WHITE },
  sliders: { background: 'linear-gradient(135deg, #4f8cff, #3567e0)', foreground: WHITE },
  palette: { background: 'linear-gradient(135deg, #a78bfa, #7c3aed)', foreground: WHITE },
  info: { background: 'linear-gradient(135deg, #9ca3af, #6b7280)', foreground: WHITE },
  license: { background: 'linear-gradient(135deg, #34d399, #059669)', foreground: WHITE },
  sync: { background: 'linear-gradient(135deg, #38bdf8, #0ea5e9)', foreground: WHITE },
  arrowUp: { background: 'linear-gradient(135deg, #94a3b8, #64748b)', foreground: WHITE },
  arrowDown: { background: 'linear-gradient(135deg, #94a3b8, #64748b)', foreground: WHITE },
  star: { background: 'linear-gradient(135deg, #fbbf24, #d97706)', foreground: DARK_INK },
  starFilled: { background: 'linear-gradient(135deg, #fbbf24, #d97706)', foreground: DARK_INK },
  more: { background: 'linear-gradient(135deg, #94a3b8, #64748b)', foreground: WHITE },
};

export function iconTint(icon: IconName): IconTint {
  return TINTS[icon] ?? { background: 'linear-gradient(135deg, #9ca3af, #6b7280)', foreground: WHITE };
}
