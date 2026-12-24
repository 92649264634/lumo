use tauri::AppHandle;
use tauri_plugin_dialog::DialogExt;

use crate::error::AppError;
use crate::theme::model::{ThemeCustomInput, ThemePreferencesInput, ThemeState};
use crate::theme::service;
use crate::theme::service::ThemeImportResult;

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

#[tauri::command]
pub async fn theme_export_file(app: AppHandle) -> Result<Option<String>, AppError> {
    let Some(file_path) = app
        .dialog()
        .file()
        .add_filter("JSON", &["json"])
        .set_file_name("lumo-themes.json")
        .blocking_save_file()
    else {
        return Ok(None);
    };
    let path = file_path
        .into_path()
        .map_err(|e| AppError::Internal(format!("无法解析保存路径：{e}")))?;
    let json = service::export_json(&app)?;
    std::fs::write(&path, json)?;
    log::info!("themes exported to {}", path.display());
    Ok(Some(path.display().to_string()))
}

#[tauri::command]
pub async fn theme_import_file(app: AppHandle) -> Result<Option<ThemeImportResult>, AppError> {
    let Some(file_path) = app
        .dialog()
        .file()
        .add_filter("JSON", &["json"])
        .blocking_pick_file()
    else {
        return Ok(None);
    };
    let path = file_path
        .into_path()
        .map_err(|e| AppError::Internal(format!("无法解析文件路径：{e}")))?;
    let json = std::fs::read_to_string(&path)?;
    let result = service::import_json(&app, &json)?;
    log::info!("themes imported: {}", result.imported);
    Ok(Some(result))
}
