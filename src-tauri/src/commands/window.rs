use std::time::{SystemTime, UNIX_EPOCH};

use tauri::{AppHandle, State};

use crate::storage::db::Db;

#[tauri::command]
pub fn hide_launcher_cmd(window: tauri::WebviewWindow, app: AppHandle) {
    match window.label() {
        "clipboard" => crate::window::hide_clipboard(&app),
        "format" => crate::window::hide_format(&app),
        _ => crate::window::hide_launcher(&app),
    }
}

#[tauri::command]
pub async fn open_format_tool(
    kind: crate::format::model::FormatToolKind,
    app: AppHandle,
    db: State<'_, Db>,
) -> Result<(), String> {
    log::info!("format tool opened: {}", kind.label());
    crate::window::present_format(&app, kind);
    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    let conn = db.lock().map_err(|e| e.to_string())?;
    crate::storage::app_usage_repo::record_use(&conn, kind.usage_key(), now_ms)
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn hide_format_tool(app: AppHandle) {
    crate::window::hide_format(&app);
}

#[tauri::command]
pub fn back_to_launcher_from_format(app: AppHandle) {
    crate::window::hide_format(&app);
    crate::window::present_launcher(&app);
}

#[tauri::command]
pub fn set_launcher_height(window: tauri::WebviewWindow, height: f64) -> Result<(), String> {
    crate::window::set_launcher_height(&window, height)
}

// Windows 上在同步命令里创建 WebView2 窗口会死锁（Tauri 文档要求用 async command）
#[tauri::command]
pub async fn open_settings(tab: Option<String>, app: AppHandle) -> Result<(), String> {
    crate::window::open_settings(&app, tab.as_deref())
}

#[tauri::command]
pub fn settings_take_initial_tab(nav: State<'_, crate::window::SettingsNav>) -> Option<String> {
    nav.take()
}
