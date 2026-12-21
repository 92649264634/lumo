use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, State};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_opener::OpenerExt;

use crate::error::AppError;
use crate::storage::db::Db;
use crate::storage::settings_repo;
use crate::window;

const ONBOARDING_KEY: &str = "onboarding.completed";

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct OnboardingState {
    pub completed: bool,
    pub hotkey: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub version: String,
    pub data_dir: String,
    pub log_dir: String,
    pub hotkey: String,
}

#[tauri::command]
pub fn autostart_get(app: AppHandle) -> Result<bool, AppError> {
    app.autolaunch()
        .is_enabled()
        .map_err(|e| AppError::Internal(format!("读取开机自启状态失败：{e}")))
}

#[tauri::command]
pub fn autostart_set(enabled: bool, app: AppHandle) -> Result<bool, AppError> {
    let manager = app.autolaunch();
    let result = if enabled {
        manager.enable()
    } else {
        manager.disable()
    };
    result.map_err(|e| AppError::Internal(format!("设置开机自启失败：{e}")))?;
    manager
        .is_enabled()
        .map_err(|e| AppError::Internal(format!("读取开机自启状态失败：{e}")))
}

#[tauri::command]
pub fn onboarding_state(db: State<'_, Db>) -> Result<OnboardingState, AppError> {
    let conn = db.lock()?;
    let completed = settings_repo::get(&conn, ONBOARDING_KEY)?.as_deref() == Some("1");
    let settings = crate::settings::service::load_settings(&conn)?;
    Ok(OnboardingState {
        completed,
        hotkey: window::format_hotkey_label(&settings.general.hotkey),
    })
}

#[tauri::command]
pub fn onboarding_complete(db: State<'_, Db>) -> Result<(), AppError> {
    let conn = db.lock()?;
    settings_repo::set(&conn, ONBOARDING_KEY, "1")?;
    Ok(())
}

#[tauri::command]
pub fn app_info(app: AppHandle, db: State<'_, Db>) -> Result<AppInfo, AppError> {
    let data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| AppError::Internal(format!("无法解析数据目录：{e}")))?;
    let log_dir = app
        .path()
        .app_log_dir()
        .map_err(|e| AppError::Internal(format!("无法解析日志目录：{e}")))?;
    let hotkey = {
        let conn = db.lock()?;
        let settings = crate::settings::service::load_settings(&conn)?;
        window::format_hotkey_label(&settings.general.hotkey)
    };
    Ok(AppInfo {
        version: env!("CARGO_PKG_VERSION").to_string(),
        data_dir: data_dir.display().to_string(),
        log_dir: log_dir.display().to_string(),
        hotkey,
    })
}

#[tauri::command]
pub fn open_data_dir(app: AppHandle) -> Result<(), AppError> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| AppError::Internal(format!("无法解析数据目录：{e}")))?;
    app.opener()
        .open_path(dir.display().to_string(), None::<&str>)
        .map_err(|e| AppError::Internal(format!("打开数据目录失败：{e}")))
}

#[tauri::command]
pub fn open_log_dir(app: AppHandle) -> Result<(), AppError> {
    let dir = app
        .path()
        .app_log_dir()
        .map_err(|e| AppError::Internal(format!("无法解析日志目录：{e}")))?;
    std::fs::create_dir_all(&dir)?;
    app.opener()
        .open_path(dir.display().to_string(), None::<&str>)
        .map_err(|e| AppError::Internal(format!("打开日志目录失败：{e}")))
}

#[tauri::command]
pub fn frontend_log(level: String, message: String) {
    match level.as_str() {
        "error" => log::error!("[frontend] {message}"),
        "warn" => log::warn!("[frontend] {message}"),
        _ => log::info!("[frontend] {message}"),
    }
}

#[tauri::command]
pub fn hotkeys_suspend(app: AppHandle) -> Result<(), AppError> {
    crate::settings::service::suspend_hotkeys(&app)
}

#[tauri::command]
pub fn hotkeys_resume(app: AppHandle) -> Result<(), AppError> {
    crate::settings::service::resume_hotkeys(&app)
}
