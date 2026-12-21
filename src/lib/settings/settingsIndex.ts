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
  description: string;
  keywords: string;
}

/** 设置搜索索引：每条对应页面内一个带 data-setting-id 的控件/区块。 */
export const SETTINGS_INDEX: SettingsIndexEntry[] = [
  {
    id: 'general-autostart',
    tab: 'general',
    label: '开机自启',
    description: '登录系统后自动启动 Lumo',
    keywords: 'autostart startup login 启动 自启 登录',
  },
  {
    id: 'general-hide-on-blur',
    tab: 'general',
    label: '失焦自动隐藏',
    description: '点击其他应用时自动收起启动器面板',
    keywords: 'blur hide focus 失焦 隐藏',
  },
  {
    id: 'general-hotkey',
    tab: 'general',
    label: '唤起热键',
    description: '全局热键显示（自定义热键在下一阶段提供）',
    keywords: 'hotkey shortcut 热键 快捷键',
  },
  {
    id: 'general-hide-after-action',
    tab: 'general',
    label: '执行后隐藏',
    description: '执行 Quicklink 后自动收起启动器',
    keywords: 'hide after action 执行 隐藏 面板',
  },
  {
    id: 'general-language',
    tab: 'general',
    label: '界面语言',
    description: '设置界面语言（简体中文 / English）',
    keywords: 'language english 语言 英文 中文',
  },
  {
    id: 'general-launch-screen',
    tab: 'general',
    label: '唤起屏幕',
    description: '选择面板出现在光标所在屏还是主显示器',
    keywords: 'screen monitor cursor 屏幕 显示器',
  },
  {
    id: 'general-vertical-position',
    tab: 'general',
    label: '垂直位置',
    description: '面板距屏幕顶部的比例',
    keywords: 'vertical position 垂直 位置',
  },
  {
    id: 'general-window-width',
    tab: 'general',
    label: '窗口宽度',
    description: '启动器面板宽度（480–900 px）',
    keywords: 'window width 宽度',
  },
  {
    id: 'general-max-rows',
    tab: 'general',
    label: '最大可见行数',
    description: '结果列表最多显示多少行',
    keywords: 'max rows 行数 列表',
  },
  {
    id: 'quicklinks-list',
    tab: 'quicklinks',
    label: 'Quicklink 管理',
    description: '新增、编辑、删除 Quicklink',
    keywords: 'quicklink 关键词 搜索 链接 应用 文件 命令',
  },
  {
    id: 'quicklinks-import-export',
    tab: 'quicklinks',
    label: 'Quicklink 导入导出',
    description: '导出/导入 Quicklink JSON 备份',
    keywords: 'import export json 导入 导出 备份',
  },
  {
    id: 'clipboard-pause',
    tab: 'clipboard',
    label: '暂停记录剪贴板',
    description: '暂停/恢复写入剪贴板历史',
    keywords: 'clipboard pause 剪贴板 暂停 记录',
  },
  {
    id: 'clipboard-clear',
    tab: 'clipboard',
    label: '清空剪贴板历史',
    description: '删除未置顶记录，置顶项保留',
    keywords: 'clear clipboard 清空 历史',
  },
  {
    id: 'clipboard-permission',
    tab: 'clipboard',
    label: '辅助功能权限',
    description: '自动粘贴（模拟 ⌘V）所需的 macOS 权限',
    keywords: 'accessibility permission 权限 辅助功能 粘贴',
  },
  {
    id: 'folder-sync-enable',
    tab: 'folder-sync',
    label: '启用文件夹同步',
    description: '通过共享文件夹在多设备间同步数据',
    keywords: 'folder sync 文件夹 同步 icloud',
  },
  {
    id: 'folder-sync-folder',
    tab: 'folder-sync',
    label: '同步文件夹',
    description: '选择设备间共享的本地文件夹',
    keywords: 'folder path 同步 文件夹 路径',
  },
  {
    id: 'folder-sync-categories',
    tab: 'folder-sync',
    label: '同步类别',
    description: '选择要同步的数据（Quicklink、自定义主题）',
    keywords: 'categories 类别 quicklink 主题',
  },
  {
    id: 'folder-sync-now',
    tab: 'folder-sync',
    label: '立即同步',
    description: '手动触发一次文件夹同步合并',
    keywords: 'sync now 立即同步 合并',
  },
  {
    id: 'appearance-mode',
    tab: 'appearance',
    label: '明暗模式',
    description: '跟随系统、浅色或深色',
    keywords: 'theme mode dark light system 主题 模式 深色 浅色',
  },
  {
    id: 'appearance-themes',
    tab: 'appearance',
    label: '主题预设',
    description: '选择深色/浅色主题（墨黑、月白、午夜蓝等）',
    keywords: 'theme preset 主题 预设 墨黑 月白',
  },
  {
    id: 'appearance-accent',
    tab: 'appearance',
    label: '强调色',
    description: '覆盖主题强调色或跟随主题',
    keywords: 'accent color 强调色 颜色',
  },
  {
    id: 'appearance-custom',
    tab: 'appearance',
    label: '自定义主题',
    description: '新建、编辑、删除、导入导出自定义主题',
    keywords: 'custom theme 自定义主题 编辑',
  },
  {
    id: 'about-version',
    tab: 'about',
    label: '版本信息',
    description: '当前 Lumo 版本',
    keywords: 'version about 版本 关于',
  },
  {
    id: 'about-dirs',
    tab: 'about',
    label: '数据与日志目录',
    description: '打开本机数据目录和日志目录',
    keywords: 'data log dir 数据 日志 目录',
  },
  {
    id: 'about-permission',
    tab: 'about',
    label: '辅助功能权限',
    description: '查看并前往授权辅助功能权限',
    keywords: 'permission accessibility 权限 辅助功能',
  },
];

export function searchSettings(query: string): SettingsIndexEntry[] {
  const q = query.trim().toLowerCase();
  if (!q) return [];
  return SETTINGS_INDEX.filter(
    (entry) =>
      entry.label.toLowerCase().includes(q) ||
      entry.description.toLowerCase().includes(q) ||
      entry.keywords.toLowerCase().includes(q),
  );
}
