/**
 * 启动台前 9 行的数字快捷键：macOS 用 ⌘1…⌘9，Windows 用 Ctrl+1…Ctrl+9。
 * 返回 undefined 表示该行没有对应数字快捷键（索引越界）。
 */
export function rowIndexShortcut(index: number, isMac: boolean): string | undefined {
  if (!Number.isInteger(index) || index < 0 || index > 8) return undefined;
  return isMac ? `⌘${index + 1}` : `Ctrl+${index + 1}`;
}

/** 从键盘事件的 key 解析行索引（1-9 → 0-8）；不是数字键时返回 null。 */
export function rowIndexFromKey(key: string): number | null {
  if (!/^[1-9]$/.test(key)) return null;
  return Number(key) - 1;
}
