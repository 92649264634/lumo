use std::time::{SystemTime, UNIX_EPOCH};

use tauri::{AppHandle, State};

use crate::applications::ApplicationIndex;
use crate::clipboard::model::ClipboardKind;
use crate::error::AppError;
use crate::search::{self, SearchOutcome};
use crate::storage::db::Db;
use crate::storage::{app_usage_repo, quicklinks_repo};

#[tauri::command]
pub fn search_items(
    query: String,
    scope: Option<String>,
    clipboard_kind: Option<String>,
    app: AppHandle,
    db: State<'_, Db>,
    applications: State<'_, ApplicationIndex>,
) -> Result<SearchOutcome, AppError> {
    if scope.as_deref() == Some("clipboard") {
        let forced_kind = match clipboard_kind.as_deref() {
            None | Some("") | Some("all") => None,
            Some("text") => Some(ClipboardKind::Text),
            Some("image") => Some(ClipboardKind::Image),
            Some(other) => {
                return Err(AppError::Validation(format!(
                    "不支持的剪贴板类型：{other}"
                )))
            }
        };
        let clipboard = crate::clipboard::service::search_items(&app)?;
        return Ok(search::search_clipboard_with_kind(
            &query,
            &clipboard,
            forced_kind,
        ));
    }
    let (quicklinks, app_usage) = {
        let conn = db.lock()?;
        (
            quicklinks_repo::list(&conn)?,
            app_usage_repo::list(&conn)?,
        )
    };
    let apps = applications.snapshot();
    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    Ok(search::search_launcher_with_usage(
        &query,
        &quicklinks,
        &apps,
        &app_usage,
        now_ms,
    ))
}

#[tauri::command]
pub fn application_icon(
    id: String,
    applications: State<'_, ApplicationIndex>,
) -> Result<Option<String>, AppError> {
    Ok(applications.icon(&id))
}

#[tauri::command]
pub fn open_application(
    id: String,
    app: AppHandle,
    applications: State<'_, ApplicationIndex>,
    db: State<'_, Db>,
) -> Result<(), AppError> {
    crate::applications::open_application(&applications, &id, &app)?;
    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    let conn = db.lock()?;
    app_usage_repo::record_use(&conn, &id, now_ms)?;
    Ok(())
}
