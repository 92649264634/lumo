use std::time::{SystemTime, UNIX_EPOCH};

use tauri::{AppHandle, State};

use crate::error::AppError;
use crate::search::{self, SearchOutcome};
use crate::storage::db::Db;
use crate::storage::quicklinks_repo;

#[tauri::command]
pub fn search_items(
    query: String,
    scope: Option<String>,
    app: AppHandle,
    db: State<'_, Db>,
) -> Result<SearchOutcome, AppError> {
    let clipboard = crate::clipboard::service::search_items(&app)?;
    if scope.as_deref() == Some("clipboard") {
        return Ok(search::search_clipboard(&query, &clipboard));
    }
    let quicklinks = {
        let conn = db.lock()?;
        quicklinks_repo::list(&conn)?
    };
    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    Ok(search::search_all(&query, &quicklinks, &clipboard, now_ms))
}
