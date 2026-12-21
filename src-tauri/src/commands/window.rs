use tauri::AppHandle;

#[tauri::command]
pub fn hide_launcher_cmd(app: AppHandle) {
    crate::window::hide_launcher(&app);
}

#[tauri::command]
pub fn set_launcher_height(window: tauri::WebviewWindow, height: f64) -> Result<(), String> {
    crate::window::set_launcher_height(&window, height)
}

#[tauri::command]
pub fn open_settings(app: AppHandle) -> Result<(), String> {
    crate::window::open_settings(&app)
}
