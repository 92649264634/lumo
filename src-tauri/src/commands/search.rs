use tauri::{AppHandle, State};

use crate::error::AppError;
use crate::search::{self, SearchOutcome};
use crate::storage::db::Db;
use crate::storage::quicklinks_repo;

#[tauri::command]
pub fn search_items(
    query: String,
    app: AppHandle,
    db: State<'_, Db>,
) -> Result<SearchOutcome, AppError> {
    let quicklinks = {
        let conn = db.lock()?;
        quicklinks_repo::list(&conn)?
    };
    let clipboard = crate::clipboard::service::search_items(&app)?;
    Ok(search::search_all(&query, &quicklinks, &clipboard))
}
