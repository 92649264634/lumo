import { IS_MAC } from './platform';

const MOD_LABELS_MAC: Record<string, string> = {
  ALT: '⌥',
  OPTION: '⌥',
  CONTROL: '⌃',
  CTRL: '⌃',
  SHIFT: '⇧',
  COMMAND: '⌘',
  CMD: '⌘',
  SUPER: '⌘',
  COMMANDORCONTROL: '⌘',
  CMDORCTRL: '⌘',
  COMMANDORCTRL: '⌘',
  CMDORCONTROL: '⌘',
};

const MOD_LABELS_OTHER: Record<string, string> = {
  ALT: 'Alt',
  OPTION: 'Alt',
  CONTROL: 'Ctrl',
  CTRL: 'Ctrl',
  SHIFT: 'Shift',
  COMMAND: 'Win',
  CMD: 'Win',
  SUPER: 'Win',
  COMMANDORCONTROL: 'Ctrl',
  CMDORCTRL: 'Ctrl',
  COMMANDORCTRL: 'Ctrl',
  CMDORCONTROL: 'Ctrl',
};

export const DEFAULT_ACCELERATOR = 'Alt+Space';
export const DEFAULT_CLIPBOARD_ACCELERATOR = 'Control+Alt+Space';
export const DEFAULT_SETTINGS_ACCELERATOR = 'Control+Alt+Comma';

/** 把 accelerator（如 `Alt+Space`）转成界面展示文案（如 `⌥Space`）。 */
export function formatAccelerator(accelerator: string): string {
  const labels = IS_MAC ? MOD_LABELS_MAC : MOD_LABELS_OTHER;
  const parts: string[] = [];
  for (const raw of accelerator.split('+')) {
    const token = raw.trim();
    if (!token) continue;
    const upper = token.toUpperCase();
    if (labels[upper]) {
      parts.push(labels[upper]);
      continue;
    }
    if (upper === 'SPACE') parts.push('Space');
    else if (upper === 'ENTER') parts.push('↩');
    else if (upper === 'TAB') parts.push('⇥');
    else if (upper === 'ESCAPE' || upper === 'ESC') parts.push('Esc');
    else if (upper === 'BACKSPACE') parts.push('⌫');
    else if (upper === 'COMMA') parts.push(',');
    else if (upper === 'ARROWUP' || upper === 'UP') parts.push('↑');
    else if (upper === 'ARROWDOWN' || upper === 'DOWN') parts.push('↓');
    else if (upper === 'ARROWLEFT' || upper === 'LEFT') parts.push('←');
    else if (upper === 'ARROWRIGHT' || upper === 'RIGHT') parts.push('→');
    else if (upper.startsWith('KEY') && upper.length === 4) parts.push(upper.slice(3));
    else if (upper.startsWith('DIGIT') && upper.length === 6) parts.push(upper.slice(5));
    else parts.push(upper);
  }
  return parts.join(IS_MAC ? '' : '+');
}

export function isModifierKey(event: KeyboardEvent): boolean {
  return ['Meta', 'Control', 'Alt', 'Shift'].includes(event.key);
}

const ALLOWED_CODE =
  /^(Key[A-Z]|Digit[0-9]|F([1-9]|1[0-2])|Space|Enter|Tab|Arrow(Up|Down|Left|Right)|Backquote|Backslash|BracketLeft|BracketRight|Comma|Equal|Minus|Period|Quote|Semicolon|Slash)$/;

/** 从键盘事件构造 accelerator；要求至少一个修饰键且 key 在白名单内，否则返回 null。 */
export function eventToAccelerator(event: KeyboardEvent): string | null {
  const mods: string[] = [];
  if (event.ctrlKey) mods.push('Control');
  if (event.altKey) mods.push('Alt');
  if (event.shiftKey) mods.push('Shift');
  if (event.metaKey) mods.push(IS_MAC ? 'Command' : 'Super');
  if (mods.length === 0) return null;
  if (!ALLOWED_CODE.test(event.code)) return null;
  return [...mods, event.code].join('+');
}
