use tauri::{AppHandle, Emitter, State};
use tauri_plugin_dialog::DialogExt;

use crate::error::AppError;
use crate::quicklink::model::{Quicklink, QuicklinkInput};
use crate::quicklink::service::QuicklinkImportReport;
use crate::quicklink::{execute, service};
use crate::storage::db::Db;
use crate::storage::quicklinks_repo;

#[tauri::command]
pub fn quicklink_list(db: State<'_, Db>) -> Result<Vec<Quicklink>, AppError> {
    let conn = db.lock()?;
    service::list(&conn)
}

#[tauri::command]
pub fn quicklink_create(input: QuicklinkInput, db: State<'_, Db>) -> Result<Quicklink, AppError> {
    let conn = db.lock()?;
    service::create(&conn, &input)
}

#[tauri::command]
pub fn quicklink_update(
    id: String,
    input: QuicklinkInput,
    db: State<'_, Db>,
) -> Result<Quicklink, AppError> {
    let conn = db.lock()?;
    service::update(&conn, &id, &input)
}

#[tauri::command]
pub fn quicklink_delete(id: String, db: State<'_, Db>) -> Result<(), AppError> {
    let conn = db.lock()?;
    service::delete(&conn, &id)
}

#[tauri::command]
pub async fn quicklink_execute(
    id: String,
    arg: Option<String>,
    app: AppHandle,
    db: State<'_, Db>,
) -> Result<(), AppError> {
    let quicklink = {
        let conn = db.lock()?;
        quicklinks_repo::get(&conn, &id)?
            .ok_or_else(|| AppError::NotFound("Quicklink 不存在".into()))?
    };
    execute::execute(&quicklink, arg.as_deref(), &app)?;
    let conn = db.lock()?;
    service::mark_used(&conn, &id)?;
    Ok(())
}

#[tauri::command]
pub fn quicklink_clear(app: AppHandle, db: State<'_, Db>) -> Result<(), AppError> {
    let removed = {
        let conn = db.lock()?;
        service::clear_all(&conn)?
    };
    let _ = app.emit("quicklinks://changed", ());
    log::info!("quicklinks cleared: {removed}");
    Ok(())
}

#[tauri::command]
pub async fn quicklink_export_file(
    app: AppHandle,
    db: State<'_, Db>,
) -> Result<Option<String>, AppError> {
    let Some(file_path) = app
        .dialog()
        .file()
        .add_filter("JSON", &["json"])
        .set_file_name("lumo-quicklinks.json")
        .blocking_save_file()
    else {
        return Ok(None);
    };
    let path = file_path
        .into_path()
        .map_err(|e| AppError::Internal(format!("无法解析保存路径：{e}")))?;
    let json = {
        let conn = db.lock()?;
        service::export_json(&conn)?
    };
    std::fs::write(&path, json)?;
    log::info!("quicklinks exported to {}", path.display());
    Ok(Some(path.display().to_string()))
}

#[tauri::command]
pub async fn quicklink_import_file(
    app: AppHandle,
    db: State<'_, Db>,
) -> Result<Option<QuicklinkImportReport>, AppError> {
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
    let report = {
        let conn = db.lock()?;
        service::import_json(&conn, &json)?
    };
    log::info!(
        "quicklinks imported: {} imported, {} skipped",
        report.imported,
        report.skipped
    );
    Ok(Some(report))
}
