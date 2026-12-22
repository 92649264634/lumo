use std::time::{SystemTime, UNIX_EPOCH};

use tauri::{AppHandle, State};

use crate::clipboard::model::ClipboardKind;
use crate::error::AppError;
use crate::search::{self, SearchOutcome};
use crate::storage::db::Db;
use crate::storage::quicklinks_repo;

#[tauri::command]
pub fn search_items(
    query: String,
    scope: Option<String>,
    clipboard_kind: Option<String>,
    app: AppHandle,
    db: State<'_, Db>,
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
    let quicklinks = {
        let conn = db.lock()?;
        quicklinks_repo::list(&conn)?
    };
    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    Ok(search::search_quicklinks(&query, &quicklinks, now_ms))
}
