use tauri::{AppHandle, State};

#[tauri::command]
pub fn hide_launcher_cmd(window: tauri::WebviewWindow, app: AppHandle) {
    if window.label() == "clipboard" {
        crate::window::hide_clipboard(&app);
    } else {
        crate::window::hide_launcher(&app);
    }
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
