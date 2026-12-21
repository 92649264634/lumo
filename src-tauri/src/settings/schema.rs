use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct GeneralSettings {
    /// 全局唤起热键（global-hotkey accelerator，如 `Alt+Space`）
    pub hotkey: String,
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
pub struct AppSettings {
    pub general: GeneralSettings,
}
