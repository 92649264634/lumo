use rusqlite::{params, Connection, OptionalExtension};

use crate::error::AppError;

pub fn get(conn: &Connection, app_id: &str) -> Result<Option<String>, AppError> {
    Ok(conn
        .query_row(
            "SELECT data_url FROM app_icons_cache WHERE app_id = ?1",
            params![app_id],
            |row| row.get(0),
        )
        .optional()?)
}

pub fn set(conn: &Connection, app_id: &str, data_url: &str, now_ms: i64) -> Result<(), AppError> {
    conn.execute(
        "INSERT INTO app_icons_cache (app_id, data_url, updated_at)
         VALUES (?1, ?2, ?3)
         ON CONFLICT(app_id) DO UPDATE SET
            data_url = excluded.data_url,
            updated_at = excluded.updated_at",
        params![app_id, data_url, now_ms],
    )?;
    Ok(())
}
