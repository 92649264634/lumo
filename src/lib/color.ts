export interface Rgb {
  r: number;
  g: number;
  b: number;
  a: number;
}

const ACCENT_TEXT_LIGHT = '#ffffff';
const ACCENT_TEXT_DARK = '#08201d';

function clampChannel(value: number): number {
  return Math.min(255, Math.max(0, Math.round(value)));
}

/** 解析 #rgb / #rgba / #rrggbb / #rrggbbaa / rgb() / rgba()。 */
export function parseColor(value: string): Rgb | null {
  const trimmed = value.trim();
  if (trimmed.startsWith('#')) {
    const hex = trimmed.slice(1);
    if (!/^[0-9a-fA-F]+$/.test(hex)) return null;
    if (hex.length === 3 || hex.length === 4) {
      const r = parseInt(hex[0] + hex[0], 16);
      const g = parseInt(hex[1] + hex[1], 16);
      const b = parseInt(hex[2] + hex[2], 16);
      const a = hex.length === 4 ? parseInt(hex[3] + hex[3], 16) / 255 : 1;
      return { r, g, b, a };
    }
    if (hex.length === 6 || hex.length === 8) {
      const r = parseInt(hex.slice(0, 2), 16);
      const g = parseInt(hex.slice(2, 4), 16);
      const b = parseInt(hex.slice(4, 6), 16);
      const a = hex.length === 8 ? parseInt(hex.slice(6, 8), 16) / 255 : 1;
      return { r, g, b, a };
    }
    return null;
  }
  const match = trimmed.match(
    /^rgba?\(\s*([0-9.]+)\s*,\s*([0-9.]+)\s*,\s*([0-9.]+)(?:\s*,\s*([0-9.]+))?\s*\)$/i,
  );
  if (!match) return null;
  const r = Number(match[1]);
  const g = Number(match[2]);
  const b = Number(match[3]);
  const a = match[4] === undefined ? 1 : Number(match[4]);
  if (![r, g, b].every((channel) => Number.isFinite(channel) && channel >= 0 && channel <= 255)) {
    return null;
  }
  if (!Number.isFinite(a) || a < 0 || a > 1) return null;
  return { r: clampChannel(r), g: clampChannel(g), b: clampChannel(b), a };
}

function linearize(channel: number): number {
  const normalized = channel / 255;
  return normalized <= 0.03928
    ? normalized / 12.92
    : Math.pow((normalized + 0.055) / 1.055, 2.4);
}

/** WCAG 2.1 相对亮度。 */
export function relativeLuminance(color: Rgb): number {
  return (
    0.2126 * linearize(color.r) + 0.7152 * linearize(color.g) + 0.0722 * linearize(color.b)
  );
}

/** WCAG 2.1 对比度（1–21）。 */
export function contrastRatio(a: Rgb, b: Rgb): number {
  const la = relativeLuminance(a);
  const lb = relativeLuminance(b);
  return (Math.max(la, lb) + 0.05) / (Math.min(la, lb) + 0.05);
}

/** 在强调色底上选择对比度更高的文字色（白字或深色字）。 */
export function accentTextColor(accent: string): string {
  const bg = parseColor(accent);
  if (!bg) return ACCENT_TEXT_LIGHT;
  const light = parseColor(ACCENT_TEXT_LIGHT)!;
  const dark = parseColor(ACCENT_TEXT_DARK)!;
  return contrastRatio(bg, light) >= contrastRatio(bg, dark)
    ? ACCENT_TEXT_LIGHT
    : ACCENT_TEXT_DARK;
}
