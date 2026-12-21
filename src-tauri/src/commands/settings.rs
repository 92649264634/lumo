use tauri::AppHandle;

use crate::error::AppError;
use crate::settings::schema::AppSettings;
use crate::settings::service;

#[tauri::command]
pub fn settings_get(app: AppHandle) -> Result<AppSettings, AppError> {
    service::get_settings(&app)
}

#[tauri::command]
pub fn settings_update_section(
    section: String,
    patch: serde_json::Value,
    app: AppHandle,
) -> Result<AppSettings, AppError> {
    service::update_section(&app, &section, patch)
}
