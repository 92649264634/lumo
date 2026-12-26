use serde::{Deserialize, Serialize};

pub use crate::format::model::FormatConfig;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct GeneralSettings {
    /// 全局唤起热键（global-hotkey accelerator，如 `Alt+Space`）
    pub hotkey: String,
    /// 剪贴板专用热键：唤起启动器并直接进入剪贴板历史模式
    pub clipboard_hotkey: String,
    /// 设置页专用热键：打开或聚焦设置窗口
    pub settings_hotkey: String,
    pub hide_on_blur: bool,
    /// 唤起屏幕：`cursor`（光标所在屏）或 `primary`（主屏）
    pub launch_screen: String,
    /// 垂直位置（屏幕高度百分比，5–50）
    pub vertical_position: i64,
    /// 窗口宽度（px，480–900）
    pub window_width: i64,
    /// 结果区最多显示行数（4–20）
    pub max_rows: i64,
    /// Quicklink 执行后是否隐藏启动器
    pub hide_after_action: bool,
    /// 界面语言：`zh-CN` 或 `en`
    pub language: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ClipboardSettings {
    /// 最多保留的未置顶文本条数（50–5000）
    pub max_text_items: i64,
    /// 未置顶图片总容量上限（MB，50–2000）
    pub max_image_mb: i64,
    /// 未置顶记录保留天数（1–90）
    pub retention_days: i64,
    /// 是否录制图片
    pub capture_images: bool,
    /// 单条文本最大长度（KB，1–4096）
    pub max_text_kb: i64,
    /// 用户追加的忽略应用（应用名或 bundle id / 进程名，大小写不敏感）
    pub ignore_apps: Vec<String>,
    /// 回车自动粘贴；关闭后回车等同于「仅复制」
    pub auto_paste: bool,
    /// 自动粘贴完成后把系统剪贴板恢复为粘贴前内容（默认关闭）
    pub restore_clipboard: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct AppearanceSettings {
    /// 启动器窗口整体透明度（百分比，60–100）
    pub window_opacity: i64,
    /// 列表密度：`compact` / `balanced` / `comfortable` / `custom`
    pub density: String,
    /// 自定义行高（px，24–48）
    pub custom_row_height: i64,
    /// 自定义图标尺寸（px，12–24）
    pub custom_icon_size: i64,
    /// 自定义字号（px，11–16）
    pub custom_font_size: i64,
    /// 自定义双行显示（元信息另起一行）
    pub custom_two_line: bool,
    /// 减少动效
    pub reduce_motion: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ApplicationsSettings {
    /// 应用扫描范围（文件夹路径列表）
    pub scopes: Vec<String>,
    /// 深度搜索：默认只扫一级子文件夹，开启后最多向下 3 层
    pub deep_search: bool,
    /// 在启动器中禁用的应用 ID（安装路径）
    pub disabled: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSettings {
    /// 每小时自动检查一次，新版本在后台下载，安装前需手动确认
    pub auto_check: bool,
    /// 窗口未处于前台时，有新版本发送系统通知
    pub notify_on_update: bool,
    /// 更新后显示更新内容
    pub show_release_notes: bool,
    /// 更新通道：`stable` 或 `beta`
    pub channel: String,
    /// 下载线路：`auto` / `github` / `proxy`
    pub download_route: String,
    /// 加速代理（如 `gh-proxy.com`）
    pub proxy: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub general: GeneralSettings,
    pub appearance: AppearanceSettings,
    pub clipboard: ClipboardSettings,
    pub applications: ApplicationsSettings,
    pub update: UpdateSettings,
    pub format: FormatConfig,
}
