use tauri::AppHandle;
use tauri_plugin_dialog::DialogExt;

use crate::error::AppError;
use crate::sync::folder::service::{
    self, FolderSyncConfig, FolderSyncConfigInput, FolderSyncReport, FolderSyncValidateReport,
};

#[tauri::command]
pub fn folder_sync_get_config(app: AppHandle) -> Result<FolderSyncConfig, AppError> {
    service::get_config(&app)
}

#[tauri::command]
pub fn folder_sync_update_config(
    input: FolderSyncConfigInput,
    app: AppHandle,
) -> Result<FolderSyncConfig, AppError> {
    service::update_config(&app, &input)
}

#[tauri::command]
pub async fn folder_sync_validate(
    folder_path: String,
) -> Result<FolderSyncValidateReport, AppError> {
    service::validate_folder(&folder_path).await
}

#[tauri::command]
pub async fn folder_sync_pick_folder(app: AppHandle) -> Result<Option<String>, AppError> {
    let Some(file_path) = app.dialog().file().blocking_pick_folder() else {
        return Ok(None);
    };
    let path = file_path
        .into_path()
        .map_err(|e| AppError::Internal(format!("无法解析文件夹路径：{e}")))?;
    Ok(Some(path.display().to_string()))
}

#[tauri::command]
pub async fn folder_sync_run(app: AppHandle) -> Result<FolderSyncReport, AppError> {
    service::run_sync(&app).await
}
