use rusqlite::Connection;

use crate::error::AppError;

pub fn run(conn: &Connection) -> Result<(), AppError> {
    let version: i64 = conn.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    if version < 1 {
        apply_v1(conn)?;
        conn.pragma_update(None, "user_version", 1)?;
    }
    if version < 2 {
        apply_v2(conn)?;
        conn.pragma_update(None, "user_version", 2)?;
    }
    if version < 3 {
        apply_v3(conn)?;
        conn.pragma_update(None, "user_version", 3)?;
    }
    if version < 4 {
        crate::storage::folder_sync_state::init_table(conn)?;
        conn.pragma_update(None, "user_version", 4)?;
    }
    if version < 5 {
        conn.execute_batch("ALTER TABLE quicklinks ADD COLUMN hotkey TEXT;")?;
        conn.pragma_update(None, "user_version", 5)?;
    }
    if version < 6 {
        conn.execute_batch("ALTER TABLE quicklinks ADD COLUMN open_with TEXT;")?;
        conn.pragma_update(None, "user_version", 6)?;
    }
    if version < 7 {
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS favicon_cache (
                origin TEXT PRIMARY KEY,
                ok INTEGER NOT NULL,
                mime TEXT,
                data BLOB,
                fetched_at INTEGER NOT NULL
            );",
        )?;
        conn.pragma_update(None, "user_version", 7)?;
    }
    if version < 8 {
        apply_v8(conn)?;
        conn.pragma_update(None, "user_version", 8)?;
    }
    if version < 9 {
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS app_usage (
                app_id TEXT PRIMARY KEY,
                use_count INTEGER NOT NULL DEFAULT 0,
                last_used_at INTEGER
            );",
        )?;
        conn.pragma_update(None, "user_version", 9)?;
    }
    if version < 10 {
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS app_icons_cache (
                app_id TEXT PRIMARY KEY,
                data_url TEXT NOT NULL,
                updated_at INTEGER NOT NULL
            );",
        )?;
        conn.pragma_update(None, "user_version", 10)?;
    }
    if version < 11 {
        conn.execute_batch("DELETE FROM app_icons_cache;")?;
        conn.pragma_update(None, "user_version", 11)?;
    }
    if version < 12 {
        conn.execute_batch("DELETE FROM favicon_cache WHERE ok = 0;")?;
        conn.pragma_update(None, "user_version", 12)?;
    }
    Ok(())
}

/// v8：`keyword` 更名为 `alias`，改为可空且不再有数据库唯一约束（别名允许重复）。
fn apply_v8(conn: &Connection) -> Result<(), AppError> {
    conn.execute_batch(
        "CREATE TABLE quicklinks_new (
            id TEXT PRIMARY KEY,
            alias TEXT,
            title TEXT NOT NULL,
            subtitle TEXT,
            icon TEXT,
            kind TEXT NOT NULL,
            target TEXT NOT NULL,
            open_with TEXT,
            is_fallback INTEGER NOT NULL DEFAULT 0,
            sort_order INTEGER NOT NULL DEFAULT 0,
            use_count INTEGER NOT NULL DEFAULT 0,
            last_used_at INTEGER,
            hotkey TEXT,
            created_at INTEGER NOT NULL,
            updated_at INTEGER NOT NULL
        );
        INSERT INTO quicklinks_new (id, alias, title, subtitle, icon, kind, target, open_with, is_fallback, sort_order, use_count, last_used_at, hotkey, created_at, updated_at)
        SELECT id, NULLIF(TRIM(keyword), ''), title, subtitle, icon, kind, target, open_with, is_fallback, sort_order, use_count, last_used_at, hotkey, created_at, updated_at FROM quicklinks;
        DROP TABLE quicklinks;
        ALTER TABLE quicklinks_new RENAME TO quicklinks;
        CREATE INDEX IF NOT EXISTS idx_quicklinks_alias ON quicklinks(alias);",
    )?;
    Ok(())
}

fn apply_v3(conn: &Connection) -> Result<(), AppError> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS themes (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            base TEXT NOT NULL CHECK(base IN ('dark','light')),
            material TEXT NOT NULL,
            tokens TEXT NOT NULL,
            created_at INTEGER NOT NULL,
            updated_at INTEGER NOT NULL
        );",
    )?;
    Ok(())
}

fn apply_v2(conn: &Connection) -> Result<(), AppError> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS clipboard_items (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            kind TEXT NOT NULL,
            text TEXT,
            text_hash TEXT,
            blob_path TEXT,
            width INTEGER,
            height INTEGER,
            byte_size INTEGER,
            source_app TEXT,
            source_app_id TEXT,
            created_at INTEGER NOT NULL,
            pinned INTEGER NOT NULL DEFAULT 0
        );
        CREATE INDEX IF NOT EXISTS idx_clipboard_created ON clipboard_items(created_at DESC);
        CREATE INDEX IF NOT EXISTS idx_clipboard_hash ON clipboard_items(kind, text_hash);",
    )?;
    Ok(())
}

fn apply_v1(conn: &Connection) -> Result<(), AppError> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS quicklinks (
            id TEXT PRIMARY KEY,
            keyword TEXT NOT NULL UNIQUE,
            title TEXT NOT NULL,
            subtitle TEXT,
            icon TEXT,
            kind TEXT NOT NULL,
            target TEXT NOT NULL,
            is_fallback INTEGER NOT NULL DEFAULT 0,
            sort_order INTEGER NOT NULL DEFAULT 0,
            use_count INTEGER NOT NULL DEFAULT 0,
            last_used_at INTEGER,
            created_at INTEGER NOT NULL,
            updated_at INTEGER NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_quicklinks_keyword ON quicklinks(keyword);
        CREATE TABLE IF NOT EXISTS settings (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );",
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn v12_clears_failed_favicon_cache_entries() {
        let conn = Connection::open_in_memory().unwrap();
        run(&conn).unwrap();
        conn.pragma_update(None, "user_version", 11).unwrap();
        conn.execute_batch(
            "INSERT INTO favicon_cache (origin, ok, mime, data, fetched_at)
             VALUES ('https://ok.test', 1, 'image/png', X'89504E47', 1),
                    ('https://failed.test', 0, NULL, NULL, 1);",
        )
        .unwrap();

        run(&conn).unwrap();

        let version: i64 = conn
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .unwrap();
        assert_eq!(version, 12);
        let failed: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM favicon_cache WHERE ok = 0",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(failed, 0);
        let ok: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM favicon_cache WHERE origin = 'https://ok.test'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(ok, 1);
    }
}
