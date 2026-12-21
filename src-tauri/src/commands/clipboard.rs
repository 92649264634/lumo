use tauri::{AppHandle, State};

use crate::clipboard::model::{
    CacheCleanupReport, ClipboardItem, ClipboardPasteResult, ClipboardStats, PermissionStatus,
};
use crate::clipboard::service::{self, ClipboardRuntime};
use crate::error::AppError;
use crate::platform;

#[tauri::command]
pub fn clipboard_list(limit: Option<i64>, app: AppHandle) -> Result<Vec<ClipboardItem>, AppError> {
    service::list_items(&app, limit.unwrap_or(200))
}

#[tauri::command]
pub fn clipboard_paste(
    id: i64,
    mode: Option<String>,
    app: AppHandle,
) -> Result<ClipboardPasteResult, AppError> {
    service::paste_item(&app, id, mode.as_deref().unwrap_or("paste"))
}

#[tauri::command]
pub fn clipboard_delete(id: i64, app: AppHandle) -> Result<(), AppError> {
    service::delete_item(&app, id)
}

#[tauri::command]
pub fn clipboard_toggle_pin(id: i64, app: AppHandle) -> Result<ClipboardItem, AppError> {
    service::toggle_pin(&app, id)
}

#[tauri::command]
pub fn clipboard_clear(app: AppHandle) -> Result<(), AppError> {
    service::clear_history(&app)
}

#[tauri::command]
pub fn clipboard_get_image(id: i64, app: AppHandle) -> Result<String, AppError> {
    service::image_data_url(&app, id)
}

#[tauri::command]
pub fn clipboard_set_paused(
    paused: bool,
    runtime: State<'_, ClipboardRuntime>,
) -> Result<(), AppError> {
    service::set_paused(&runtime, paused);
    Ok(())
}

#[tauri::command]
pub fn clipboard_paused(runtime: State<'_, ClipboardRuntime>) -> bool {
    service::is_paused(&runtime)
}

#[tauri::command]
pub fn permission_status() -> PermissionStatus {
    PermissionStatus {
        accessibility: platform::is_accessibility_trusted(),
    }
}

#[tauri::command]
pub fn open_accessibility_settings() -> Result<(), AppError> {
    platform::open_accessibility_settings()
}

#[tauri::command]
pub fn clipboard_stats(app: AppHandle) -> Result<ClipboardStats, AppError> {
    service::stats(&app)
}

#[tauri::command]
pub fn clipboard_cleanup_cache(app: AppHandle) -> Result<CacheCleanupReport, AppError> {
    service::cleanup_cache(&app)
}

#[tauri::command]
pub fn clipboard_paste_merged(
    ids: Vec<i64>,
    app: AppHandle,
) -> Result<ClipboardPasteResult, AppError> {
    service::paste_merged(&app, &ids)
}
