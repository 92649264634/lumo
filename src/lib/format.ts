import { t } from './i18n/index.svelte.js';

const MIN = 60_000;
const HOUR = 60 * MIN;

export function relativeTime(ts: number): string {
  const diff = Math.max(0, Date.now() - ts);
  if (diff < MIN) return t('time.justNow');
  if (diff < HOUR) return `${Math.floor(diff / MIN)}m`;
  if (diff < 24 * HOUR) return `${Math.floor(diff / HOUR)}h`;
  return `${Math.floor(diff / (24 * HOUR))}d`;
}
