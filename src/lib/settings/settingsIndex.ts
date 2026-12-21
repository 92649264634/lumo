export type SettingsTabId =
  | 'general'
  | 'appearance'
  | 'quicklinks'
  | 'clipboard'
  | 'folder-sync'
  | 'about';

export interface SettingsIndexEntry {
  id: string;
  tab: SettingsTabId;
  label: string;
  labelEn: string;
  description: string;
  descriptionEn: string;
  keywords: string;
}

/** 设置搜索索引：每条对应页面内一个带 data-setting-id 的控件/区块。 */
export const SETTINGS_INDEX: SettingsIndexEntry[] = [
  {
    id: 'general-autostart',
    tab: 'general',
    label: '开机自启',
    labelEn: 'Launch at login',
    description: '登录系统后自动启动 Lumo',
    descriptionEn: 'Start Lumo automatically after login',
    keywords: 'autostart startup login 启动 自启 登录',
  },
  {
    id: 'general-hide-on-blur',
    tab: 'general',
    label: '失焦自动隐藏',
    labelEn: 'Hide on blur',
    description: '点击其他应用时自动收起启动器面板',
    descriptionEn: 'Hide the launcher when clicking another app',
    keywords: 'blur hide focus 失焦 隐藏',
  },
  {
    id: 'general-hotkey',
    tab: 'general',
    label: '唤起热键',
    labelEn: 'Global hotkey',
    description: '全局热键显示（自定义热键在下一阶段提供）',
    descriptionEn: 'Show or record the global hotkey',
    keywords: 'hotkey shortcut 热键 快捷键',
  },
  {
    id: 'general-hide-after-action',
    tab: 'general',
    label: '执行后隐藏',
    labelEn: 'Hide after action',
    description: '执行 Quicklink 后自动收起启动器',
    descriptionEn: 'Hide the launcher after running a quicklink',
    keywords: 'hide after action 执行 隐藏 面板',
  },
  {
    id: 'general-language',
    tab: 'general',
    label: '界面语言',
    labelEn: 'Language',
    description: '设置界面语言（简体中文 / English）',
    descriptionEn: 'Settings UI language (Chinese / English)',
    keywords: 'language english 语言 英文 中文',
  },
  {
    id: 'general-launch-screen',
    tab: 'general',
    label: '唤起屏幕',
    labelEn: 'Launch on screen',
    description: '选择面板出现在光标所在屏还是主显示器',
    descriptionEn: 'Show the launcher on the cursor screen or primary display',
    keywords: 'screen monitor cursor 屏幕 显示器',
  },
  {
    id: 'general-vertical-position',
    tab: 'general',
    label: '垂直位置',
    labelEn: 'Vertical position',
    description: '面板距屏幕顶部的比例',
    descriptionEn: 'Distance from the top of the screen',
    keywords: 'vertical position 垂直 位置',
  },
  {
    id: 'general-window-width',
    tab: 'general',
    label: '窗口宽度',
    labelEn: 'Window width',
    description: '启动器面板宽度（480–900 px）',
    descriptionEn: 'Launcher width (480–900 px)',
    keywords: 'window width 宽度',
  },
  {
    id: 'general-max-rows',
    tab: 'general',
    label: '最大可见行数',
    labelEn: 'Max visible rows',
    description: '结果列表最多显示多少行',
    descriptionEn: 'Rows shown before the results list scrolls',
    keywords: 'max rows 行数 列表',
  },
  {
    id: 'quicklinks-list',
    tab: 'quicklinks',
    label: '快捷链接管理',
    labelEn: 'Quicklinks',
    description: '新增、编辑、删除快捷链接（Quicklink）',
    descriptionEn: 'Add, edit and delete quicklinks',
    keywords: 'quicklink 关键词 搜索 链接 应用 文件 命令',
  },
  {
    id: 'quicklinks-import-export',
    tab: 'quicklinks',
    label: '快捷链接导入导出',
    labelEn: 'Quicklink import & export',
    description: '导出/导入快捷链接 JSON 备份',
    descriptionEn: 'Export or import quicklinks as JSON backup',
    keywords: 'import export json 导入 导出 备份',
  },
  {
    id: 'clipboard-pause',
    tab: 'clipboard',
    label: '暂停记录剪贴板',
    labelEn: 'Pause clipboard recording',
    description: '暂停/恢复写入剪贴板历史',
    descriptionEn: 'Pause or resume writing clipboard history',
    keywords: 'clipboard pause 剪贴板 暂停 记录',
  },
  {
    id: 'clipboard-clear',
    tab: 'clipboard',
    label: '清空剪贴板历史',
    labelEn: 'Clear clipboard history',
    description: '删除未置顶记录，置顶项保留',
    descriptionEn: 'Delete unpinned clipboard items',
    keywords: 'clear clipboard 清空 历史',
  },
  {
    id: 'clipboard-permission',
    tab: 'clipboard',
    label: '辅助功能权限',
    labelEn: 'Accessibility permission',
    description: '自动粘贴（模拟 ⌘V）所需的 macOS 权限',
    descriptionEn: 'macOS permission needed for auto-paste (⌘V)',
    keywords: 'accessibility permission 权限 辅助功能 粘贴',
  },
  {
    id: 'folder-sync-enable',
    tab: 'folder-sync',
    label: '启用文件夹同步',
    labelEn: 'Enable folder sync',
    description: '通过共享文件夹在多设备间同步数据',
    descriptionEn: 'Sync data across devices through a shared folder',
    keywords: 'folder sync 文件夹 同步 icloud',
  },
  {
    id: 'folder-sync-folder',
    tab: 'folder-sync',
    label: '同步文件夹',
    labelEn: 'Sync folder',
    description: '选择设备间共享的本地文件夹',
    descriptionEn: 'Choose the shared local folder between devices',
    keywords: 'folder path 同步 文件夹 路径',
  },
  {
    id: 'folder-sync-categories',
    tab: 'folder-sync',
    label: '同步类别',
    labelEn: 'Sync categories',
    description: '选择要同步的数据（Quicklink、自定义主题）',
    descriptionEn: 'Data to sync (quicklinks, custom themes)',
    keywords: 'categories 类别 quicklink 主题',
  },
  {
    id: 'folder-sync-now',
    tab: 'folder-sync',
    label: '立即同步',
    labelEn: 'Sync now',
    description: '手动触发一次文件夹同步合并',
    descriptionEn: 'Run one folder sync merge manually',
    keywords: 'sync now 立即同步 合并',
  },
  {
    id: 'appearance-mode',
    tab: 'appearance',
    label: '明暗模式',
    labelEn: 'Color mode',
    description: '跟随系统、浅色或深色',
    descriptionEn: 'Follow system, light or dark',
    keywords: 'theme mode dark light system 主题 模式 深色 浅色',
  },
  {
    id: 'appearance-themes',
    tab: 'appearance',
    label: '主题预设',
    labelEn: 'Theme presets',
    description: '选择深色/浅色主题（墨黑、月白、午夜蓝等）',
    descriptionEn: 'Pick dark/light themes (Noir, Frost, Midnight…)',
    keywords: 'theme preset 主题 预设 墨黑 月白',
  },
  {
    id: 'appearance-accent',
    tab: 'appearance',
    label: '强调色',
    labelEn: 'Accent color',
    description: '覆盖主题强调色或跟随主题',
    descriptionEn: 'Override the theme accent or follow the theme',
    keywords: 'accent color 强调色 颜色',
  },
  {
    id: 'appearance-custom',
    tab: 'appearance',
    label: '自定义主题',
    labelEn: 'Custom themes',
    description: '新建、编辑、删除、导入导出自定义主题',
    descriptionEn: 'Create, edit, delete, import or export custom themes',
    keywords: 'custom theme 自定义主题 编辑',
  },
  {
    id: 'about-version',
    tab: 'about',
    label: '版本信息',
    labelEn: 'Version',
    description: '当前 Lumo 版本',
    descriptionEn: 'Current Lumo version',
    keywords: 'version about 版本 关于',
  },
  {
    id: 'about-dirs',
    tab: 'about',
    label: '数据与日志目录',
    labelEn: 'Data & log folders',
    description: '打开本机数据目录和日志目录',
    descriptionEn: 'Open the local data and log folders',
    keywords: 'data log dir 数据 日志 目录',
  },
  {
    id: 'about-permission',
    tab: 'about',
    label: '辅助功能权限',
    labelEn: 'Accessibility permission',
    description: '查看并前往授权辅助功能权限',
    descriptionEn: 'Check and grant the Accessibility permission',
    keywords: 'permission accessibility 权限 辅助功能',
  },
];

export function searchSettings(query: string): SettingsIndexEntry[] {
  const q = query.trim().toLowerCase();
  if (!q) return [];
  return SETTINGS_INDEX.filter(
    (entry) =>
      entry.label.toLowerCase().includes(q) ||
      entry.labelEn.toLowerCase().includes(q) ||
      entry.description.toLowerCase().includes(q) ||
      entry.descriptionEn.toLowerCase().includes(q) ||
      entry.keywords.toLowerCase().includes(q),
  );
}
