use tauri::AppHandle;

use crate::error::AppError;
use crate::theme::model::{ThemeCustomInput, ThemePreferencesInput, ThemeState};
use crate::theme::service;

#[tauri::command]
pub fn theme_get_state(app: AppHandle) -> Result<ThemeState, AppError> {
    service::theme_state(&app)
}

#[tauri::command]
pub fn theme_set_preferences(
    input: ThemePreferencesInput,
    app: AppHandle,
) -> Result<ThemeState, AppError> {
    service::set_preferences(&app, &input)
}

#[tauri::command]
pub fn theme_save_custom(input: ThemeCustomInput, app: AppHandle) -> Result<ThemeState, AppError> {
    service::save_custom(&app, &input)
}

#[tauri::command]
pub fn theme_delete_custom(id: String, app: AppHandle) -> Result<ThemeState, AppError> {
    service::delete_custom(&app, &id)
}
