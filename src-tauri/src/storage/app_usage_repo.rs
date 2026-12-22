use std::collections::HashMap;

use rusqlite::{params, Connection};

use crate::applications::AppUsage;
use crate::error::AppError;

pub fn record_use(conn: &Connection, app_id: &str, now_ms: i64) -> Result<(), AppError> {
    conn.execute(
        "INSERT INTO app_usage (app_id, use_count, last_used_at)
         VALUES (?1, 1, ?2)
         ON CONFLICT(app_id) DO UPDATE SET
            use_count = use_count + 1,
            last_used_at = excluded.last_used_at",
        params![app_id, now_ms],
    )?;
    Ok(())
}

pub fn list(conn: &Connection) -> Result<HashMap<String, AppUsage>, AppError> {
    let mut stmt = conn.prepare("SELECT app_id, use_count, last_used_at FROM app_usage")?;
    let rows = stmt.query_map([], |row| {
        Ok(AppUsage {
            app_id: row.get(0)?,
            use_count: row.get(1)?,
            last_used_at: row.get(2)?,
        })
    })?;
    let mut out = HashMap::new();
    for row in rows {
        let usage = row?;
        out.insert(usage.app_id.clone(), usage);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::db::open_in_memory;

    #[test]
    fn records_usage_and_updates_last_used() {
        let conn = open_in_memory().unwrap();
        record_use(&conn, "/Applications/A.app", 1000).unwrap();
        record_use(&conn, "/Applications/A.app", 2000).unwrap();
        let usage = list(&conn).unwrap();
        let entry = usage.get("/Applications/A.app").unwrap();
        assert_eq!(entry.use_count, 2);
        assert_eq!(entry.last_used_at, Some(2000));
    }
}
