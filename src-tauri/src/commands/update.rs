use tauri::AppHandle;

use crate::error::AppError;
use crate::update::model::{UpdateReleaseNotes, UpdateState};
use crate::update::service;

#[tauri::command]
pub fn update_get_state(app: AppHandle) -> Result<UpdateState, AppError> {
    service::get_state(&app)
}

#[tauri::command]
pub async fn update_check(app: AppHandle) -> Result<UpdateState, AppError> {
    tokio::task::spawn_blocking(move || service::check_blocking(&app))
        .await
        .map_err(|e| AppError::Internal(format!("更新检查任务异常：{e}")))?
}

#[tauri::command]
pub fn update_download(app: AppHandle) -> Result<UpdateState, AppError> {
    service::start_download(&app)
}

#[tauri::command]
pub fn update_install(app: AppHandle) -> Result<(), AppError> {
    service::install_downloaded(&app)
}

#[tauri::command]
pub async fn update_get_version_notes(
    app: AppHandle,
    version: Option<String>,
) -> Result<UpdateReleaseNotes, AppError> {
    tokio::task::spawn_blocking(move || service::fetch_release_notes(&app, version))
        .await
        .map_err(|e| AppError::Internal(format!("获取版本说明任务异常：{e}")))?
}

#[tauri::command]
pub fn update_ack_release_notes(app: AppHandle) -> Result<UpdateState, AppError> {
    service::ack_release_notes(&app)
}

#[tauri::command]
pub fn open_releases_page(app: AppHandle) -> Result<(), AppError> {
    service::open_releases_page(&app)
}
