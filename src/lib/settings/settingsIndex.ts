import { tLocale } from '../i18n/index.svelte.js';

export type SettingsTabId =
  | 'general'
  | 'appearance'
  | 'quicklinks'
  | 'snippets'
  | 'clipboard'
  | 'applications'
  | 'folder-sync'
  | 'update'
  | 'about'
  | 'licenses';

export interface SettingsIndexEntry {
  id: string;
  tab: SettingsTabId;
  labelKey: string;
  descriptionKey: string;
  keywords: string;
}

/** 设置搜索索引：每条对应页面内一个带 data-setting-id 的控件/区块。 */
export const SETTINGS_INDEX: SettingsIndexEntry[] = [
  {
    id: 'general-autostart',
    tab: 'general',
    labelKey: 'general.autostart',
    descriptionKey: 'general.autostartDesc',
    keywords: 'autostart startup login 启动 自启 登录',
  },
  {
    id: 'general-hide-on-blur',
    tab: 'general',
    labelKey: 'general.hideOnBlur',
    descriptionKey: 'general.hideOnBlurDesc',
    keywords: 'blur hide focus 失焦 隐藏',
  },
  {
    id: 'general-hotkey',
    tab: 'general',
    labelKey: 'general.hotkey',
    descriptionKey: 'general.hotkeyDesc',
    keywords: 'hotkey shortcut 热键 快捷键',
  },
  {
    id: 'general-settings-hotkey',
    tab: 'general',
    labelKey: 'general.settingsHotkey',
    descriptionKey: 'general.settingsHotkeyDesc',
    keywords: 'settings hotkey shortcut 设置 热键 快捷键',
  },
  {
    id: 'general-hide-after-action',
    tab: 'general',
    labelKey: 'general.hideAfterAction',
    descriptionKey: 'general.hideAfterActionDesc',
    keywords: 'hide after action 执行 隐藏 面板',
  },
  {
    id: 'general-search-syntax',
    tab: 'general',
    labelKey: 'general.searchSyntax',
    descriptionKey: 'general.searchSyntaxDesc',
    keywords: 'search filter type image app pinyin fuzzy syntax 搜索 过滤 语法 拼音 模糊',
  },
  {
    id: 'general-language',
    tab: 'general',
    labelKey: 'general.language',
    descriptionKey: 'general.languageDesc',
    keywords: 'language english 语言 英文 中文',
  },
  {
    id: 'general-launch-screen',
    tab: 'general',
    labelKey: 'general.launchScreen',
    descriptionKey: 'general.launchScreenDesc',
    keywords: 'screen monitor cursor 屏幕 显示器',
  },
  {
    id: 'general-vertical-position',
    tab: 'general',
    labelKey: 'general.verticalPosition',
    descriptionKey: 'general.verticalPositionDesc',
    keywords: 'vertical position 垂直 位置',
  },
  {
    id: 'general-window-width',
    tab: 'general',
    labelKey: 'general.windowWidth',
    descriptionKey: 'general.windowWidthDesc',
    keywords: 'window width 宽度',
  },
  {
    id: 'general-max-rows',
    tab: 'general',
    labelKey: 'general.maxRows',
    descriptionKey: 'general.maxRowsDesc',
    keywords: 'max rows 行数 列表',
  },
  {
    id: 'quicklinks-list',
    tab: 'quicklinks',
    labelKey: 'quicklink.title',
    descriptionKey: 'quicklink.desc',
    keywords: 'quicklink 别名 alias 关键词 搜索 拼音 链接 应用 文件 命令',
  },
  {
    id: 'snippets-list',
    tab: 'snippets',
    labelKey: 'snippet.title',
    descriptionKey: 'snippet.desc',
    keywords: 'snippet snippets template text expand 文本 片段 模板 短语 触发词 变量 插入',
  },
  {
    id: 'quicklinks-import-export',
    tab: 'quicklinks',
    labelKey: 'quicklink.importExportTitle',
    descriptionKey: 'quicklink.importExportDesc',
    keywords: 'import export json 导入 导出 备份 收藏夹 bookmarks html 浏览器',
  },
  {
    id: 'clipboard-max-text',
    tab: 'clipboard',
    labelKey: 'clipboardPage.maxText',
    descriptionKey: 'clipboardPage.maxTextDesc',
    keywords: 'clipboard limit max text 条数 上限 保留',
  },
  {
    id: 'clipboard-max-image',
    tab: 'clipboard',
    labelKey: 'clipboardPage.maxImage',
    descriptionKey: 'clipboardPage.maxImageDesc',
    keywords: 'image quota storage 容量 图片',
  },
  {
    id: 'clipboard-retention-days',
    tab: 'clipboard',
    labelKey: 'clipboardPage.retentionDays',
    descriptionKey: 'clipboardPage.retentionDaysDesc',
    keywords: 'retention days 保留 天数 过期',
  },
  {
    id: 'clipboard-max-text-kb',
    tab: 'clipboard',
    labelKey: 'clipboardPage.maxTextKb',
    descriptionKey: 'clipboardPage.maxTextKbDesc',
    keywords: 'text length kb 长度 文本',
  },
  {
    id: 'clipboard-capture-images',
    tab: 'clipboard',
    labelKey: 'clipboardPage.captureImages',
    descriptionKey: 'clipboardPage.captureImagesDesc',
    keywords: 'capture images 图片 录制',
  },
  {
    id: 'clipboard-ignore-apps',
    tab: 'clipboard',
    labelKey: 'clipboardPage.ignoreApps',
    descriptionKey: 'clipboardPage.ignoreAppsDesc',
    keywords: 'ignore apps denylist 忽略 应用 黑名单',
  },
  {
    id: 'clipboard-auto-paste',
    tab: 'clipboard',
    labelKey: 'clipboardPage.autoPaste',
    descriptionKey: 'clipboardPage.autoPasteDesc',
    keywords: 'paste auto 粘贴 自动',
  },
  {
    id: 'clipboard-restore-clipboard',
    tab: 'clipboard',
    labelKey: 'clipboardPage.restoreClipboard',
    descriptionKey: 'clipboardPage.restoreClipboardDesc',
    keywords: 'restore clipboard 恢复 剪贴板',
  },
  {
    id: 'clipboard-stats',
    tab: 'clipboard',
    labelKey: 'clipboardPage.statsLabel',
    descriptionKey: 'clipboardPage.statsDesc',
    keywords: 'stats storage 统计 占用 存储',
  },
  {
    id: 'clipboard-cleanup-cache',
    tab: 'clipboard',
    labelKey: 'clipboardPage.cleanupCache',
    descriptionKey: 'clipboardPage.cleanupCacheDesc',
    keywords: 'clean cache cleanup 清理 缓存 图片',
  },
  {
    id: 'clipboard-hotkey',
    tab: 'clipboard',
    labelKey: 'clipboardPage.clipboardHotkey',
    descriptionKey: 'clipboardPage.clipboardHotkeyDesc',
    keywords: 'clipboard hotkey shortcut 剪贴板 热键 快捷键',
  },
  {
    id: 'clipboard-pause',
    tab: 'clipboard',
    labelKey: 'clipboardPage.pause',
    descriptionKey: 'clipboardPage.pauseDesc',
    keywords: 'clipboard pause 剪贴板 暂停 记录',
  },
  {
    id: 'clipboard-clear',
    tab: 'clipboard',
    labelKey: 'clipboardPage.clear',
    descriptionKey: 'clipboardPage.clearDesc',
    keywords: 'clear clipboard 清空 历史',
  },
  {
    id: 'clipboard-permission',
    tab: 'clipboard',
    labelKey: 'clipboardPage.permission',
    descriptionKey: 'clipboardPage.permissionDesc',
    keywords: 'accessibility permission 权限 辅助功能 粘贴',
  },
  {
    id: 'applications-deep-search',
    tab: 'applications',
    labelKey: 'applicationsPage.deepSearch',
    descriptionKey: 'applicationsPage.deepSearchDesc',
    keywords: 'deep search recursive subfolder depth 深度 搜索 子目录 递归 应用',
  },
  {
    id: 'applications-scopes',
    tab: 'applications',
    labelKey: 'applicationsPage.scopes',
    descriptionKey: 'applicationsPage.scopesDesc',
    keywords: 'scope folder directory path scan 搜索范围 文件夹 目录 扫描 应用',
  },
  {
    id: 'applications-list',
    tab: 'applications',
    labelKey: 'applicationsPage.apps',
    descriptionKey: 'applicationsPage.appsDesc',
    keywords: 'installed apps disable hide enable launcher 应用 禁用 隐藏 启用 启动器',
  },
  {
    id: 'folder-sync-enable',
    tab: 'folder-sync',
    labelKey: 'folderSyncPage.enable',
    descriptionKey: 'folderSyncPage.enableDesc',
    keywords: 'folder sync 文件夹 同步 icloud',
  },
  {
    id: 'folder-sync-folder',
    tab: 'folder-sync',
    labelKey: 'folderSyncPage.folder',
    descriptionKey: 'folderSyncPage.folderDesc',
    keywords: 'folder path 同步 文件夹 路径',
  },
  {
    id: 'folder-sync-categories',
    tab: 'folder-sync',
    labelKey: 'folderSyncPage.categories',
    descriptionKey: 'folderSyncPage.categoriesDesc',
    keywords: 'categories 类别 quicklink 主题',
  },
  {
    id: 'folder-sync-now',
    tab: 'folder-sync',
    labelKey: 'folderSyncPage.syncNow',
    descriptionKey: 'folderSyncPage.syncNowDesc',
    keywords: 'sync now 立即同步 合并',
  },
  {
    id: 'appearance-mode',
    tab: 'appearance',
    labelKey: 'appearance.mode',
    descriptionKey: 'appearance.modeDesc',
    keywords: 'theme mode dark light system 主题 模式 深色 浅色',
  },
  {
    id: 'appearance-themes',
    tab: 'appearance',
    labelKey: 'appearance.themesLabel',
    descriptionKey: 'appearance.themesDesc',
    keywords: 'theme preset 主题 预设 墨黑 月白',
  },
  {
    id: 'appearance-accent',
    tab: 'appearance',
    labelKey: 'appearance.accent',
    descriptionKey: 'appearance.accentDesc',
    keywords: 'accent color 强调色 颜色',
  },
  {
    id: 'appearance-custom',
    tab: 'appearance',
    labelKey: 'appearance.customThemes',
    descriptionKey: 'appearance.customThemesDesc',
    keywords: 'custom theme 自定义主题 编辑',
  },
  {
    id: 'appearance-window-opacity',
    tab: 'appearance',
    labelKey: 'appearance.windowOpacity',
    descriptionKey: 'appearance.windowOpacityDesc',
    keywords: 'opacity transparent alpha 透明 透明度 窗口',
  },
  {
    id: 'appearance-density',
    tab: 'appearance',
    labelKey: 'appearance.density',
    descriptionKey: 'appearance.densityDesc',
    keywords: 'density compact row height icon font two line 密度 行高 字号 双行 紧凑 舒适',
  },
  {
    id: 'appearance-motion',
    tab: 'appearance',
    labelKey: 'appearance.reduceMotion',
    descriptionKey: 'appearance.reduceMotionDesc',
    keywords: 'motion animation transition 动效 动画',
  },
  {
    id: 'update-status',
    tab: 'update',
    labelKey: 'update.title',
    descriptionKey: 'update.desc',
    keywords: 'update upgrade version release check 更新 升级 版本 检查 安装',
  },
  {
    id: 'update-auto-check',
    tab: 'update',
    labelKey: 'update.autoCheck',
    descriptionKey: 'update.autoCheckDesc',
    keywords: 'auto update check daily background download 自动 检查 每天 后台 下载',
  },
  {
    id: 'update-notify',
    tab: 'update',
    labelKey: 'update.notify',
    descriptionKey: 'update.notifyDesc',
    keywords: 'notification notify system toast 通知 新版本 系统',
  },
  {
    id: 'update-release-notes',
    tab: 'update',
    labelKey: 'update.showReleaseNotes',
    descriptionKey: 'update.showReleaseNotesDesc',
    keywords: "release notes changelog what's new updated 更新内容 版本说明 更新后",
  },
  {
    id: 'update-channel',
    tab: 'update',
    labelKey: 'update.channel',
    descriptionKey: 'update.channelDesc',
    keywords: 'channel beta stable prerelease 通道 稳定版 测试版',
  },
  {
    id: 'update-download-route',
    tab: 'update',
    labelKey: 'update.downloadRoute',
    descriptionKey: 'update.downloadRouteDesc',
    keywords: 'download route github proxy mirror 下载 线路 加速 代理',
  },
  {
    id: 'update-proxy',
    tab: 'update',
    labelKey: 'update.proxy',
    descriptionKey: 'update.proxyDesc',
    keywords: 'proxy accelerator gh-proxy 加速 代理 镜像',
  },
  {
    id: 'about-version',
    tab: 'about',
    labelKey: 'about.versionLabel',
    descriptionKey: 'about.versionDesc',
    keywords: 'version about 版本 关于',
  },
  {
    id: 'about-dirs',
    tab: 'about',
    labelKey: 'about.dirsLabel',
    descriptionKey: 'about.dirsDesc',
    keywords: 'data log dir 数据 日志 目录',
  },
  {
    id: 'about-permission',
    tab: 'about',
    labelKey: 'about.permission',
    descriptionKey: 'about.permissionDesc',
    keywords: 'permission accessibility 权限 辅助功能',
  },
  {
    id: 'about-diagnostics',
    tab: 'about',
    labelKey: 'about.diagnostics',
    descriptionKey: 'about.diagnosticsDesc',
    keywords: 'log diagnostics feedback issue 日志 诊断 反馈 打包',
  },
  {
    id: 'license-list',
    tab: 'licenses',
    labelKey: 'license.title',
    descriptionKey: 'license.desc',
    keywords: 'license open source third party 许可 开源 协议',
  },
];

export function searchSettings(query: string): SettingsIndexEntry[] {
  const q = query.trim().toLowerCase();
  if (!q) return [];
  return SETTINGS_INDEX.filter((entry) => {
    const labelZh = tLocale('zh-CN', entry.labelKey);
    const labelEn = tLocale('en', entry.labelKey);
    const descZh = tLocale('zh-CN', entry.descriptionKey);
    const descEn = tLocale('en', entry.descriptionKey);
    return (
      labelZh.toLowerCase().includes(q) ||
      labelEn.toLowerCase().includes(q) ||
      descZh.toLowerCase().includes(q) ||
      descEn.toLowerCase().includes(q) ||
      entry.keywords.toLowerCase().includes(q)
    );
  });
}
