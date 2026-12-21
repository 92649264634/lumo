use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct GeneralSettings {
    /// 全局唤起热键（global-hotkey accelerator，如 `Alt+Space`）
    pub hotkey: String,
    /// 剪贴板专用热键：唤起启动器并直接进入剪贴板历史模式
    pub clipboard_hotkey: String,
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
pub struct AppSettings {
    pub general: GeneralSettings,
    pub clipboard: ClipboardSettings,
}
