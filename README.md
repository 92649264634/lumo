# Lumo

跨平台桌面启动器（macOS + Windows）：Quicklink + 剪贴板历史。技术栈 Tauri 2 + Rust + Svelte 5（TypeScript）。

工作区骨架仓库 `git-workspace` 下的独立代码仓库；设计文档与进展见骨架仓库 `.docs/`。

## 开发

```bash
pnpm install
pnpm tauri dev      # 启动应用（全局热键：macOS ⌥Space / Windows Ctrl+Space）
pnpm check          # svelte-check 类型检查
pnpm build          # 前端构建
```

## 目录

```
src/           Svelte 5 前端（runes only）
src-tauri/     Rust 宿主（窗口、热键、托盘、剪贴板、SQLite、检索）
```

## 当前状态

- M0 脚手架：无边框透明浮窗 + macOS vibrancy、全局热键唤起/隐藏、失焦隐藏、托盘、单实例
- M1 主界面：视觉 tokens、键盘导航、动作模式、自适应高度
- M2 Quicklink：SQLite 存储与预置种子、Rust 侧检索、CRUD 设置页（托盘/动作面板进入）、search/link/app/file/command 执行（`{query}` 模板）
- M3 剪贴板历史：后台监听（文本 + 图片）、隐私过滤（concealed/transient/密码管理器黑名单）、hash 去重、图片原图 + 缩略图落盘、清理策略、粘贴自动化（隐藏窗口后模拟 Cmd+V / Ctrl+V，参考 asyar）、辅助功能权限检测与引导、设置页剪贴板管理
- M4 检索与打磨：Frecency 排序（次数 × 7 天半衰期衰减）、参数模式展示预览 URL、`{clipboard}` 占位符（URL 编码 / shell 引号）、图片大图预览与文本全文预览（Tab → 预览）、剪贴板设置页权限/状态静默轮询自动刷新
- M5 主题与外观：内置预设（墨黑/月白/午夜蓝/暖砂/石墨）、跟随系统/浅色/深色、自定义主题编辑（增删改 + 颜色校验）、强调色覆盖、设置窗口外观页实时预览、主题切换时同步窗口外观与 macOS vibrancy 材质
- M6 产品化：首次启动引导（Onboarding 窗口：热键/功能/辅助功能授权引导）、Quicklink 与自定义主题 JSON 导入导出（原生文件对话框）、开机自启（tauri-plugin-autostart）、日志（tauri-plugin-log 输出到日志目录 + 前端错误捕获上报）、设置页通用/关于页（版本、数据/日志目录打开、权限状态）
- 剪贴板专用热键：默认 `⌥⌘V`（Windows `Alt+Ctrl+V`），按下直接唤起启动器进入剪贴板模式（只搜剪贴板历史、占位符切换、再按隐藏）；通用页可录制/恢复默认，与启动器热键冲突时拒绝并回滚注册；后端 `search_items` 支持 `scope: "clipboard"` 剪贴板专用检索
- M9 剪贴板设置与粘贴行为：保留策略（文本条数 / 图片容量 MB / 保留天数 / 单条文本最大 KB，修改即触发清理）、录制图片开关、忽略应用列表（用户追加，内置密码管理器黑名单始终生效）、粘贴行为（回车自动粘贴开关、粘贴后恢复剪贴板可选默认关）、剪贴板统计（条数/文本/图片/磁盘占用）与孤儿图片缓存清理、动作面板「合并粘贴」（⌘/Ctrl+Enter 多选文本条目后合并粘贴）
- M8 通用与窗口行为：热键录制器（录制→后端校验/重注册/占用冲突回滚→恢复默认）、唤起屏幕（光标屏/主屏）、垂直位置百分比、窗口宽度、最大可见行数、执行后隐藏、界面语言（中文/English 基础 i18n，覆盖设置外壳与通用页）、托盘菜单增强（显示/暂停恢复剪贴板/设置/重启/退出）、关于页重置入口（重置外观/清空 Quicklink/清空剪贴板）
- M7 设置中心框架：侧栏「基础 / 功能 / 系统」分组 + 线性图标、顶部设置搜索（↑↓/Enter 跳转并高亮对应设置项）、统一控件库（Switch / SettingRow / SectionCard / Select / SegmentedControl / Modal / SettingsToast）、Rust 强类型 `AppSettings` + `settings_get` / `settings_update_section` + `settings://changed` 广播；新增「失焦自动隐藏」开关并接入启动器行为；设置保存乐观更新 + 失败回滚 + toast 反馈
- 文件夹同步（移植自 asyar `release/local`）：共享文件夹快照 + HLC 最后写入胜出合并，每设备只写自己的 `asyar-sync/v1/devices/<deviceId>.json`；同步类别为 Quicklink 与自定义主题（剪贴板历史不参与）；Rust 侧提供器直接读写 SQLite；设置页「文件夹同步」（启用开关、选择/校验文件夹并显示对端快照数、类别勾选、立即同步、上次结果/冲突/警告）；后台服务启动同步 + 每 60 秒轮询 + 配置变更触发

## 发布

- 版本号以 `src-tauri/Cargo.toml` 为准，发布前同步 `src-tauri/tauri.conf.json` 与 `package.json` 的 `version`。
- 发布流位于 `.github/workflows/release.yml`：推送 `v*` tag 或手动触发，构建 macOS arm64（`.dmg`/`.app`）与 Windows x64（NSIS/MSI）并创建 GitHub 草稿 Release。
- 本地打包：`pnpm tauri build`（macOS）；Windows 需在 Windows 机器上执行。
- 签名与公证 secrets、自动更新（`tauri-plugin-updater`）待公开分发与签名方案确定后接入。

```bash
git tag v0.1.0
git push origin v0.1.0
```

## 类型绑定

Rust DTO 通过 specta 导出到 `src/lib/bindings.ts`，改动 DTO 后在 `src-tauri` 下执行：

```bash
cargo test export_bindings -- --ignored
```
