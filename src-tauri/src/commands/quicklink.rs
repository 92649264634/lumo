use tauri::{AppHandle, State};

use crate::error::AppError;
use crate::quicklink::model::{Quicklink, QuicklinkInput};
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
