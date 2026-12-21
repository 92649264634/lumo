use tauri::State;

use crate::error::AppError;
use crate::search::{self, SearchOutcome};
use crate::storage::db::Db;
use crate::storage::quicklinks_repo;

#[tauri::command]
pub fn search_items(query: String, db: State<'_, Db>) -> Result<SearchOutcome, AppError> {
    let conn = db.lock()?;
    let quicklinks = quicklinks_repo::list(&conn)?;
    Ok(search::search_quicklinks(&query, &quicklinks))
}
