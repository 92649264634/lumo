export const IS_MAC = /Mac/i.test(navigator.userAgent);
export const IS_WINDOWS = !IS_MAC;

/** 与 asyar 一致：根元素标记平台，Windows 专用 CSS 走 DWM Acrylic 材质分支。 */
export function applyPlatformAttr(): void {
  document.documentElement.dataset.platform = IS_MAC ? 'macos' : 'windows';
}
