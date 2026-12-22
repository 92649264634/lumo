use rusqlite::{params, Connection, OptionalExtension};

use crate::error::AppError;

#[derive(Debug, Clone)]
pub struct CachedFavicon {
    pub ok: bool,
    pub mime: Option<String>,
    pub data: Option<Vec<u8>>,
    pub fetched_at: i64,
}

pub fn get(conn: &Connection, origin: &str) -> Result<Option<CachedFavicon>, AppError> {
    Ok(conn
        .query_row(
            "SELECT ok, mime, data, fetched_at FROM favicon_cache WHERE origin = ?1",
            params![origin],
            |row| {
                Ok(CachedFavicon {
                    ok: row.get::<_, i64>(0)? != 0,
                    mime: row.get(1)?,
                    data: row.get(2)?,
                    fetched_at: row.get(3)?,
                })
            },
        )
        .optional()?)
}

pub fn put(
    conn: &Connection,
    origin: &str,
    ok: bool,
    mime: Option<&str>,
    data: Option<&[u8]>,
    fetched_at: i64,
) -> Result<(), AppError> {
    conn.execute(
        "INSERT INTO favicon_cache (origin, ok, mime, data, fetched_at)
         VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(origin) DO UPDATE SET
            ok = excluded.ok,
            mime = excluded.mime,
            data = excluded.data,
            fetched_at = excluded.fetched_at",
        params![origin, ok as i64, mime, data, fetched_at],
    )?;
    Ok(())
}
