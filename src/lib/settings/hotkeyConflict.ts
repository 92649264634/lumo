import { api } from '../services/ipc';
import { formatAccelerator } from '../hotkey';
import { t } from '../i18n/index.svelte.js';
import type { RecorderConflict } from '../types';

export function sameAccelerator(a: string, b: string): boolean {
  return formatAccelerator(a) === formatAccelerator(b);
}

export interface ConflictScope {
  target: 'launcher' | 'clipboard' | 'settings' | 'quicklink';
  quicklinkId?: string | null;
}

/** 检查待设置热键是否与 Lumo 自身的其它热键冲突（主热键 / 其它 Quicklink）。 */
export async function findHotkeyConflict(
  accelerator: string,
  scope: ConflictScope,
): Promise<RecorderConflict | null> {
  const settings = await api.settingsGet();
  const general = settings.general;
  const selfCurrent =
    scope.target === 'launcher'
      ? general.hotkey
      : scope.target === 'clipboard'
        ? general.clipboardHotkey
        : scope.target === 'settings'
          ? general.settingsHotkey
          : null;
  if (selfCurrent && sameAccelerator(accelerator, selfCurrent)) return null;
  if (scope.target !== 'launcher' && sameAccelerator(accelerator, general.hotkey)) {
    return {
      key: 'launcher',
      label: t('hotkey.ownerLauncher'),
      replaceable: scope.target !== 'quicklink',
    };
  }
  if (scope.target !== 'clipboard' && sameAccelerator(accelerator, general.clipboardHotkey)) {
    return {
      key: 'clipboard',
      label: t('hotkey.ownerClipboard'),
      replaceable: scope.target !== 'quicklink',
    };
  }
  if (scope.target !== 'settings' && sameAccelerator(accelerator, general.settingsHotkey)) {
    return {
      key: 'settings',
      label: t('hotkey.ownerSettings'),
      replaceable: scope.target !== 'quicklink',
    };
  }
  const quicklinks = await api.quicklinkList();
  const hit = quicklinks.find(
    (item) =>
      item.id !== scope.quicklinkId &&
      Boolean(item.hotkey) &&
      sameAccelerator(item.hotkey!, accelerator),
  );
  if (hit) {
    return { key: `quicklink:${hit.id}`, label: hit.title, replaceable: true };
  }
  return null;
}

export function quicklinkIdFromConflict(conflict: RecorderConflict): string | null {
  return conflict.key.startsWith('quicklink:') ? conflict.key.slice('quicklink:'.length) : null;
}
