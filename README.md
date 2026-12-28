<div align="center">
  <img src="src-tauri/icons/icon.png" width="112" alt="Lumo" />
  <h1>Lumo</h1>
  <p><strong>常驻后台的跨平台桌面启动器：Quicklink 与剪贴板历史，一键唤起，键盘直达。</strong></p>
  <p>
    <img src="https://img.shields.io/badge/platform-macOS%20%7C%20Windows-6e6e73?style=flat-square" alt="Platform" />
    <img src="https://img.shields.io/badge/Tauri-2-24C8DB?style=flat-square&logo=tauri&logoColor=white" alt="Tauri 2" />
    <img src="https://img.shields.io/badge/Rust-stable-000000?style=flat-square&logo=rust&logoColor=white" alt="Rust" />
    <img src="https://img.shields.io/badge/Svelte-5-FF3E00?style=flat-square&logo=svelte&logoColor=white" alt="Svelte 5" />
    <img src="https://img.shields.io/badge/TypeScript-6-3178C6?style=flat-square&logo=typescript&logoColor=white" alt="TypeScript" />
    <img src="https://img.shields.io/badge/version-1.1.0-2ec4b6?style=flat-square" alt="Version" />
  </p>
</div>

---

Lumo 是一个「光迹 Lumen」设计语言的桌面启动器：全局热键分别唤起 **Quicklink 启动器** 与 **剪贴板历史窗口** 两个独立面板（搜索 / 链接 / 应用 / 文件 / 命令、文本片段，以及文本 + 图片剪贴板历史），启动台输入关键字还可直接打开 **JSON / YAML 格式化工作台**；所有数据落在本地 SQLite，检索、排序、格式化与主题解析都在 Rust 侧完成，前端只负责展示。

## ✨ 功能特性

### Quicklink

- **统一模型**：`search`（关键词前缀 + URL 模板，支持 `{query}` 自动 URL 编码与 `{clipboard}`）、`link` / `app` / `file`、`command`（可选在终端中运行）
- **打开方式（Open With）**：链接 / 搜索类可指定系统默认或 Microsoft Edge / Google Chrome / Firefox 打开；带浏览器品牌图标的下拉选择，记住上次选择并用于后续新增
- **站点图标**：链接 / 搜索类自动抓取并缓存站点 favicon（优先 HTML `link rel=icon`，支持内联 `data:` 图标与脚本动态声明，回退 `/favicon.ico`，内网自签名证书失败时降级重试），在设置列表与启动器结果中展示，不可达站点回退类型图标；高级选项支持填写自定义图标 URL（优先于预设图标与自动抓取）
- **兜底搜索**：任意搜索类 Quicklink 都可设为兜底（首次启动默认 Google、Bing、百度三条搜索为兜底）；按快捷链接顺序列出全部兜底搜索项（首项为默认）
- **检索**：关键词前缀、拼音首字母、子序列模糊匹配与命中高亮；任意非空查询在结果末尾追加兜底搜索项（无匹配时只显示兜底项）
- **管理**：增删改查、上下排序、JSON 导入导出（完全重复项自动跳过）、自动识别本机 Chrome / Edge / Brave / Chromium / Firefox 收藏夹并勾选导入（先选浏览器配置，再在文件夹树中搜索筛选、按文件夹或单条勾选，已存在目标禁用；也支持从浏览器导出的 HTML 收藏夹文件导入；导入时与手动新增一致沿用记住的默认打开方式，站点图标在导入阶段优先从来源浏览器本地 Favicons 缓存补齐、未命中再走自动抓取（含本机 Chromium 缓存回退））、内置常用搜索种子；别名可选、允许空格且不要求唯一，编辑表单常用字段前置，类型 / 图标 / 预览 / 热键等折叠在「高级选项」
- **进阶**：使用次数与最近使用统计、单条 Quicklink 独立全局热键

### 文本片段（Snippets）

- **触发**：在启动器按名称或可选触发词检索（复用分词与拼音首字母 / 子序列匹配），与 Quicklink、已安装应用统一混排；空查询也作为候选项参与使用频率排序
- **内容**：纯文本 + 内置变量 `{date}`（`YYYY-MM-DD`）、`{time}`（`HH:MM`）、`{clipboard}`（当前剪贴板文本），其他花括号内容原样保留
- **执行**：`Enter` 渲染变量后粘贴到之前的前台应用，`Alt/Option + Enter` 仅复制；剪贴板设置关闭自动粘贴或 macOS 无辅助功能权限时降级为仅复制并提示；写入剪贴板不会污染剪贴板历史
- **动作**：`Tab` 动作面板提供 粘贴 / 仅复制 / 编辑 / 删除；`⌘E` / `Ctrl+E` 直达编辑
- **管理**：设置中心「功能 → 文本片段」独立页面（新增 / 编辑 / 删除确认 / 上下排序），编辑弹窗带变量插入按钮；名称 ≤120、触发词 ≤32、内容 ≤100000 字符
- **同步**：支持通过文件夹同步在多设备间同步名称、触发词、内容与排序（本地使用统计不覆盖）

### 剪贴板历史

- **独立窗口**：`Ctrl+Alt+Space` 唤起独立的剪贴板历史面板，只搜索剪贴板（支持 `type:image|text`、`app:` 过滤与命中高亮），与 Quicklink 启动器互不混排
- **捕获**：后台监听文本与图片；图片原图与缩略图落盘，数据库只存元信息
- **隐私**：concealed / transient / 自动生成内容过滤、密码管理器黑名单、按应用忽略、自身写回抑制、一键暂停记录
- **去重**：连续去重 + hash 去重，重复内容只更新时间戳
- **保留策略**：文本条数 / 图片容量 / 保留天数 / 单条文本上限均可调，置顶项豁免，修改后立即生效
- **粘贴自动化**：隐藏窗口后模拟 `⌘V` / `Ctrl+V`；macOS 首次引导辅助功能授权，未授权时降级为仅复制
- **动作**：粘贴、仅复制、置顶、删除、清空、合并粘贴（多选文本）、图片预览与全文预览

### JSON / YAML 格式化工具

- **关键字唤起**：启动台输入 `json` / `yaml`（或 `yml`、`format`、`格式化`、`js`）的前缀即可逐步出现对应工具（如 `ya` / `yam` → YAML，`js` / `jso` → JSON），回车打开独立格式化工作台；JSON 与 YAML 同时作为启动台列表条目参与使用计数与 Frecency 排序（空查询时按使用频率与最近使用展示）；两个工具完全解耦，各自独立配置与操作，无格式切换标签
- **JSON**：修复模式默认开启（支持注释、`//` / `/* */`、单引号、无引号键、尾逗号并给出修复提示）；缩进 2 / 4 / Tab、数组逐行 / 单行 / 自动、按键名排序、末尾换行可配置；输出可在「纯文本」与「折叠树」间切换，复制始终输出纯文本；提供「转义」（转成 JSON 字符串字面量）与「去转义」（还原转义序列，若结果是 JSON 则一并格式化）；支持 `⌘↵` / `Ctrl+↵` 快速格式化与压缩
- **YAML**：先按 YAML 1.2 严格校验语法（Tab 缩进、未闭合引号 / 括号、缩进异常与同层级重复键均带行号报错），再做行级缩进规范化（2 / 4 / Tab）；「保留注释」开关默认开启，关闭时移除整行与行尾注释并保护引号内的 `#`；工具栏提供压缩（去注释）操作
- **通用**：打开即聚焦输入区，直接 `Ctrl/⌘+V` 粘贴；提供复制结果、清空、Tab 插入缩进；配置持久化到 SQLite 并即时生效

### 检索

- Rust 侧检索与排序：启动器统一检索 Quicklink、文本片段与已安装应用，按匹配度与 frecency 混排为单一列表（不按类型分组）；剪贴板窗口只返回剪贴板历史（前端不跨界过滤）
- 应用索引（参考 Raycast）：设置页「应用」可配置搜索范围文件夹、深度搜索（默认浅扫一级，最多 3 层）与单应用启用开关；禁用应用不参与启动器检索
- Frecency 排序：使用次数 × 7 天半衰期衰减
- 参数模式：`gh rust` 即时预览渲染结果
- 剪贴板窗口支持 `type:image|text`、`app:` 过滤，置顶优先、时间倒序

### 主题与外观

- **8 套内置预设**：墨黑、月白、午夜蓝、暖砂、石墨、暮紫、晨雾、Alfred（还原 Alfred 浅色外观：灰底 + 灰色圆角搜索框 + 紫色选中条白字）
- **模式**：跟随系统 / 浅色 / 深色，深浅各绑定一套主题
- **强调色覆盖**：独立于主题切换，文字颜色按 WCAG 2.1 对比度自动取白 / 深色
- **自定义主题**：基于预设复制后编辑 tokens，实时预览，支持重命名 / 复制 / 删除，主题失效自动回退内置预设
- **窗口材质**：macOS vibrancy、Windows Acrylic / Mica，失败回退纯色
- **设计语言**：光迹 Lumen —— 光束选中指示（切换时平滑滑动）、同色调玻璃图标、墨蓝黑 / 冷瓷白画布，内置 Instrument Sans / Instrument Serif / JetBrains Mono 本地字体；应用图标为墨蓝圆角瓦片上的光圈弧与四芒星
- **外观选项**：窗口透明度、列表密度（紧凑 / 均衡 / 舒适 / 自定义）、减少动效

### 设置与系统

- **设置中心**：侧栏「基础 / 功能 / 系统」分组、设置搜索（`↑↓` / `Enter` 跳转并高亮）、统一控件库、乐观更新 + 失败回滚 + toast
- **窗口行为**：手动启动（含双击图标）自动弹出启动台，开机自启携带 `--autostart` 保持后台静默；唤起屏幕（光标屏 / 主屏）、垂直位置、窗口宽度、最大行数、执行后隐藏、失焦自动隐藏、自定义启动器 / 剪贴板 / 设置页全局热键（冲突校验、互换与失败回滚）
- **应用内更新**：独立「更新」设置页；每小时自动检查并在后台下载，安装前手动确认（Windows 启动 NSIS 安装包，macOS 打开 DMG）；支持 `stable` / `beta` 通道、GitHub 与 `gh-proxy.com` 加速代理线路（自动 / 仅 GitHub / 仅代理）、版本号与 SHA-256 校验、新版本系统通知（点击通知直达更新页）以及更新后展示版本更新内容
- **产品化**：首次启动引导、开机自启、托盘菜单、中英文界面、日志与诊断导出、检查更新、开源许可页

### 文件夹同步

- 通过共享文件夹（局域网 / 网盘）在设备间同步 **Quicklink、自定义主题与文本片段**
- 每台设备只写自己的 HLC 快照（存放于所选目录下的 `lumo-sync/v1/devices/`），最后写入胜出合并；后台 60 秒轮询，可手动触发
- 同步冲突与校验告警在设置页展示

## ⌨️ 键盘操作

| 快捷键（macOS / Windows） | 作用 |
|---|---|
| `⌥Space` / `Alt+Space` | 唤起或隐藏 Quicklink 启动器（可自定义） |
| `⌃⌥Space` / `Ctrl+Alt+Space` | 唤起或隐藏独立的剪贴板历史窗口（可自定义） |
| `⌃⌥,` / `Ctrl+Alt+,` | 打开或聚焦 Lumo 设置窗口（可自定义） |
| `⌘,` / `Ctrl+,` | 在启动器或剪贴板窗口内直接打开设置 |
| `keyword` + `空格` | Quicklink 参数模式，如 `gh rust` |
| `json` / `yaml` + `Enter` | 打开独立的 JSON / YAML 格式化工作台 |
| `Enter` | 启动器执行 Quicklink / 打开应用 / 粘贴文本片段；剪贴板窗口粘贴剪贴板项 |
| `⌘Enter` / `Ctrl+Enter` | 格式化工作台内立即格式化 |
| `⌥Enter` / `Alt+Enter` | 剪贴板项与文本片段仅复制，不粘贴 |
| `Tab` | 就地切换动作面板（`Esc` 返回） |
| `⌘1…⌘9` / `Ctrl+1…Ctrl+9` | 直接执行结果列表第 1–9 条（Alfred 主题下右侧显示对应编号提示） |
| `⌘Enter` / `Ctrl+Enter` | 剪贴板窗口动作面板内多选文本，合并粘贴 |
| `Esc` | 逐级退出：动作面板 → 清空输入 → 隐藏当前窗口 |

## 🧱 架构

```mermaid
flowchart TB
  subgraph FE["Svelte 5 前端（runes + TypeScript）"]
    L[Quicklink 启动器浮窗]
    C[剪贴板历史窗口]
    F[JSON / YAML 格式化工作台]
    S[设置窗口]
  end

  subgraph BE["Rust 宿主"]
    CMD["commands / events（IPC 边界）"]
    SVC["应用服务：Search · Quicklink · Snippet · Clipboard · Format · Theme · Settings · FolderSync"]
    DOM["纯逻辑：模板渲染 · 片段变量 · 检索排序 · JSON 修复 / YAML 缩进 · 主题解析 · 过滤 / 清理策略"]
    INF["基础设施：SQLite · 图片存储 · 平台能力（热键 / 粘贴 / 前台应用 / 窗口材质）"]
    CMD --> SVC --> DOM
    SVC --> INF
  end

  L <-->|invoke / listen| CMD
  C <-->|invoke / listen| CMD
  F <-->|invoke / listen| CMD
  S <-->|invoke / listen| CMD
```

- **数据亲和**：系统数据全部归 Rust 侧 SQLite；检索、排序、格式化、主题解析在 Rust 完成，前端只展示
- **单一事实源**：DTO 由 [specta](https://github.com/specta-rs/specta) 从 Rust 导出到 `src/lib/bindings.ts`，不手写双份契约
- **平台差异收敛**：OS 特殊逻辑集中在 `platform/`，业务层不写 `cfg(target_os)`
- **事件驱动刷新**：跨窗口状态通过 Tauri event 推送（`theme://changed`、`settings://changed`、`clipboard://changed`、`quicklinks://changed`、`snippets://changed`、`launcher://shown`、`clipboard://shown`、`format://open`、`update://state`）

## 🚀 快速开始

### 环境要求

- [Node.js](https://nodejs.org) ≥ 18 与 [pnpm](https://pnpm.io)
- [Rust](https://rustup.rs) stable
- Tauri 2 平台依赖（macOS：Xcode Command Line Tools；Windows：VS Build Tools C++ 工作负载 + WebView2），详见 [Tauri prerequisites](https://tauri.app/start/prerequisites/)

### 开发

```bash
pnpm install
pnpm tauri dev
```

### 检查与测试

```bash
pnpm check                                         # svelte-check 类型检查
pnpm test                                          # 前端单测（node --test）
cargo test --manifest-path src-tauri/Cargo.toml    # Rust 单测
```

### 类型绑定

改动 Rust DTO 后重新导出 TypeScript 绑定：

```bash
cd src-tauri && cargo test export_bindings -- --ignored
```

### 打包

```bash
pnpm tauri build
```

## 📁 项目结构

```
.
├─ src/                          Svelte 5 前端（runes only）
│  ├─ main.ts / clipboard-main.ts 启动器 / 剪贴板窗口入口（同一 App.svelte，mode 区分）
│  ├─ App.svelte                 浮窗外壳（Quicklink / 剪贴板）
│  ├─ SettingsApp.svelte         设置窗口入口
│  ├─ lib/components/            浮窗组件（搜索框 / 结果列表 / 动作面板 / 键帽提示）
│  ├─ lib/components/settings/   设置控件库（Switch / Select / Modal / KeyRecorder …）
│  ├─ lib/settings/              设置页（通用 / Quicklink / 文本片段 / 剪贴板 / 外观 / 文件夹同步 / 关于 / 许可）
│  ├─ lib/stores/                settings / theme / folderSync 状态
│  ├─ lib/services/              typed IPC 封装、前端日志上报
│  ├─ lib/bindings.ts            specta 导出的 IPC 类型与命令
│  └─ lib/color.ts / format.ts / hotkey.ts / search.ts
├─ src-tauri/
│  ├─ src/
│  │  ├─ lib.rs / main.rs        引导、插件装配、状态注册
│  │  ├─ clipboard/              监听 / 隐私过滤 / 去重 / 清理 / 图片存储
│  │  ├─ quicklink/              模型 / 模板 / 执行 / 服务 / 单条热键
│  │  ├─ snippet/                文本片段模型 / 变量模板 / CRUD 与排序
│  │  ├─ search/                 查询解析、匹配排序、分组截断
│  │  ├─ theme/                  tokens / 预设 / 解析校验 / 服务
│  │  ├─ update/                 更新检查、通道筛选、后台下载、SHA-256 校验、安装与系统通知
│  │  ├─ settings/               AppSettings 结构与服务
│  │  ├─ sync/folder/            文件夹同步（HLC 快照合并）
│  │  ├─ storage/                SQLite、migrations、各 repo
│  │  ├─ platform/               热键 / 模拟粘贴 / 前台应用 / 窗口材质
│  │  ├─ window/                 main/clipboard 浮窗显隐定位、设置窗口
│  │  └─ commands/ events.rs     薄 IPC 封装与事件
│  └─ tauri.conf.json            窗口与打包配置
├─ tests/                        前端单测
└─ .github/workflows/release.yml 发布流
```

## 📦 发布

- 版本号以 `src-tauri/Cargo.toml` 为准，发布前同步 `src-tauri/tauri.conf.json` 与 `package.json` 的 `version`
- 分支约定：日常开发从 `dev` 切出 `feat/**` 分支，代码先提交到 `feat/**` 并提交 PR 合入 `dev`；`main` 保持为已发布状态，发版时将 `dev` 通过 PR / 合并合入 `main`，在 `main` 更新版本号并推送 `v*` tag；CI 门禁在 push 到 `main`、PR 到 `main` 或 `dev`、以及手动触发时运行
- 发布流 [`.github/workflows/release.yml`](.github/workflows/release.yml)：推送 `v*` tag 或手动触发（`workflow_dispatch`），经 `pnpm check` / `pnpm test` / `cargo test` 门禁后构建 **macOS arm64**（`.dmg` / `.app`）与 **Windows x64**（NSIS / MSI），并创建 GitHub 草稿 Release
- 应用内更新通过公开的 GitHub Releases API 读取已发布（非草稿）Release：稳定版通道取最新非 prerelease，测试版通道取最新 Release（含 prerelease）；API 遇到 403 / 429 限流时自动回退到 `releases.atom` + `expanded_assets` 获取版本、发布说明与附件（摘要仍强制 SHA-256 校验）；安装包按平台选择 Windows 的 `*_x64-setup.exe` 与 macOS 的 `*_aarch64.dmg`
- **发布前需将仓库设为公开**，并在创建草稿后点击 **Publish release**，否则应用内更新会收到 404 或看不到该版本
- 发布测试版可使用带 `-` 的 tag（如 `v1.1.0-beta.1`，工作流会自动标记 prerelease），或手动触发时勾选 `prerelease`
- 全部平台构建完成后，`checksums` 作业汇总 Release 资产生成 `SHA256SUMS.txt` 并上传到同一 Release，下载后可据此核对 SHA-256

```bash
git tag v1.1.0
git push origin v1.1.0
```

> 更新器当前采用 `tauri-plugin-notification` + 自建 GitHub Releases 流程（不使用 `tauri-plugin-updater`）；macOS Developer ID 公证与 Windows 代码签名仍待公开分发方案确定后接入，未签名安装包在首次运行时可能触发系统安全提示。

### macOS 首次打开

当前 macOS 构建只做本机 ad-hoc 签名（未公证），从浏览器下载后首次打开可能被 Gatekeeper 拦截：

- 提示「无法验证开发者 / Apple 无法验证 App 是否包含恶意软件」：前往「系统设置 → 隐私与安全性 → 仍要打开」。
- 提示「已损坏，无法打开」：把 Lumo 拖入「应用程序」后，在终端执行 `xattr -dr com.apple.quarantine /Applications/Lumo.app` 再打开。

通过应用内更新下载的新版本同样需要放行一次。

## 🗺 状态

v1.1.0：新增文本片段（Snippets）——启动器按名称与触发词检索并支持 `Enter` 粘贴 / `Alt+Option+Enter` 仅复制、`{date}` / `{time}` / `{clipboard}` 变量、设置中心独立管理页与 `Tab` 动作面板；文本片段纳入文件夹同步，支持名称、触发词、内容与排序跨设备同步（使用统计保留本地）。

v1.0.7：新增浏览器收藏夹直读与勾选导入（Chrome / Edge / Brave / Chromium / Firefox 配置及 HTML 导出文件），导入时沿用记住的默认打开方式，并优先从来源浏览器本地图标缓存补齐站点图标、未命中再走本机缓存回退与网络自动抓取；JSON / YAML 格式化工具加入启动台空查询列表、使用次数排序与专属图标；自动检查更新改为每小时一次；格式化窗口默认调大为 1280×800；修复快捷链接底部菜单被裁剪与删除后列表回顶，并补充运行时排查日志。Windows 本机编译与运行已验证，安装包由发布流构建生成。待完成项：

- 正式打包签名（macOS Developer ID 公证 / Windows 代码签名）

## 🙏 致谢

- 剪贴板隐私分类、粘贴自动化方案与文件夹同步引擎参考并移植自 asyar（同栈启动器）

## 开发环境辅助功能授权（macOS）

`pnpm tauri dev` 直接运行 `src-tauri/target/debug/lumo`，该裸二进制不会出现在 macOS「辅助功能」列表中，且每次重编后 ad-hoc 签名变化会导致授权丢失。需要联调**系统级快捷键捕获**时：

```bash
pnpm dev:app   # 构建 debug Lumo.app 并打开，授权后可在系统设置中勾选 Lumo
```

授权一次后可测试录制被其他应用占用的热键；如重新编译了 Rust 产物导致权限失效，在「系统设置 → 隐私与安全性 → 辅助功能」里移除 Lumo 后重新添加即可。日常 UI/HMR 开发仍用 `pnpm tauri dev`；此时若未授权，录制器会提供「使用窗口内捕获」降级，但无法拦截 Raycast/Alfred/Spotlight 等外部热键。

## 📄 许可证

本项目基于 [MIT License](LICENSE) 开源。
