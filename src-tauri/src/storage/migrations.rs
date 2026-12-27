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
    if version < 13 {
        apply_v13(conn)?;
        conn.pragma_update(None, "user_version", 13)?;
    }
    if version < 14 {
        apply_v14(conn)?;
        conn.pragma_update(None, "user_version", 14)?;
    }
    if version < 15 {
        apply_v15(conn)?;
        conn.pragma_update(None, "user_version", 15)?;
    }
    if version < 16 {
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS snippets (
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                keyword TEXT,
                content TEXT NOT NULL,
                sort_order INTEGER NOT NULL DEFAULT 0,
                use_count INTEGER NOT NULL DEFAULT 0,
                last_used_at INTEGER,
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_snippets_keyword ON snippets(keyword);",
        )?;
        conn.pragma_update(None, "user_version", 16)?;
    }
    Ok(())
}

/// v14：既有用户若完全没有兜底搜索项，给内置默认兜底（Google 搜索）标记一次；
/// 已经配置过任意兜底项的保持不动。
fn apply_v14(conn: &Connection) -> Result<(), AppError> {
    let Some(default_seed) = crate::quicklink::model::SEED_QUICKLINKS
        .iter()
        .find(|seed| seed.is_fallback)
    else {
        return Ok(());
    };
    let existing: i64 = conn.query_row(
        "SELECT COUNT(*) FROM quicklinks WHERE kind = 'search' AND is_fallback = 1",
        [],
        |row| row.get(0),
    )?;
    if existing > 0 {
        return Ok(());
    }
    conn.execute(
        "UPDATE quicklinks SET is_fallback = 1 WHERE id = ?1 AND kind = 'search'",
        [default_seed.id],
    )?;
    Ok(())
}

/// v15：既有用户补齐 Bing 搜索种子，并把内置的 Google / Bing / 百度都启用为兜底搜索。
/// - 百度仅当原有种子仍在时设为兜底（用户删除的不再恢复）；
/// - Bing 不存在时插入一条新种子（放在百度之前），已有用户自建 Bing 搜索则不重复插入，仅设为兜底。
fn apply_v15(conn: &Connection) -> Result<(), AppError> {
    use rusqlite::OptionalExtension;
    use std::time::{SystemTime, UNIX_EPOCH};

    // 空库（新装或用户清空过）：交由 ensure_seeded 按完整种子列表初始化，不在这里插入
    let total: i64 = conn.query_row("SELECT COUNT(*) FROM quicklinks", [], |row| row.get(0))?;
    if total == 0 {
        return Ok(());
    }

    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);

    // 百度搜索：若种子仍在，设为兜底
    conn.execute(
        "UPDATE quicklinks SET is_fallback = 1 WHERE id = 'seed:bd' AND kind = 'search'",
        [],
    )?;

    let seed_bing: i64 = conn.query_row(
        "SELECT COUNT(*) FROM quicklinks WHERE id = 'seed:bing'",
        [],
        |row| row.get(0),
    )?;
    let custom_bing: i64 = conn.query_row(
        "SELECT COUNT(*) FROM quicklinks WHERE kind = 'search' AND lower(target) LIKE '%bing.com%'",
        [],
        |row| row.get(0),
    )?;

    if seed_bing > 0 || custom_bing > 0 {
        // 已有内置种子或自建 Bing 搜索：不重复插入，统一设为兜底
        conn.execute(
            "UPDATE quicklinks SET is_fallback = 1
             WHERE id = 'seed:bing' OR (kind = 'search' AND lower(target) LIKE '%bing.com%')",
            [],
        )?;
        return Ok(());
    }

    // 插到百度之前（兜底顺序 Google → Bing → 百度）；没有百度则放到末尾
    let bd_order: Option<i64> = conn
        .query_row(
            "SELECT sort_order FROM quicklinks WHERE id = 'seed:bd'",
            [],
            |row| row.get(0),
        )
        .optional()?;
    let insert_order = match bd_order {
        Some(order) => {
            conn.execute(
                "UPDATE quicklinks SET sort_order = sort_order + 1 WHERE sort_order >= ?1",
                [order],
            )?;
            order
        }
        None => conn.query_row(
            "SELECT COALESCE(MAX(sort_order) + 1, 0) FROM quicklinks",
            [],
            |row| row.get(0),
        )?,
    };
    conn.execute(
        "INSERT INTO quicklinks
         (id, alias, title, subtitle, icon, kind, target, open_with, is_fallback, sort_order,
          use_count, last_used_at, hotkey, created_at, updated_at)
         VALUES ('seed:bing', 'bing', 'Bing 搜索', NULL, NULL, 'search',
                 'https://www.bing.com/search?q={query}', NULL, 1, ?1, 0, NULL, NULL, ?2, ?2)",
        rusqlite::params![insert_order, now_ms],
    )?;
    Ok(())
}

/// v13：清理多设备同步合并产生的重复 Quicklink，并把内置种子条目归一为固定 id，
/// 避免两台设备各自随机生成种子 id 导致同步时重复插入。
/// 被删除的条目会写入同步日志墓碑（比现有 HLC 新），下一次同步会把删除传播到其他设备。
fn apply_v13(conn: &Connection) -> Result<(), AppError> {
    use crate::quicklink::model::{QuicklinkKind, SEED_QUICKLINKS};
    use std::collections::{BTreeMap, BTreeSet};
    use std::time::{SystemTime, UNIX_EPOCH};

    #[derive(Debug, Clone)]
    struct Row {
        id: String,
        alias: Option<String>,
        title: String,
        subtitle: Option<String>,
        icon: Option<String>,
        kind: String,
        target: String,
        open_with: Option<String>,
        hotkey: Option<String>,
        is_fallback: bool,
    }

    fn seed_id_for(row: &Row) -> Option<&'static str> {
        let kind = QuicklinkKind::parse(&row.kind)?;
        if row.subtitle.is_some()
            || row.icon.is_some()
            || row.open_with.is_some()
            || row.hotkey.is_some()
        {
            return None;
        }
        SEED_QUICKLINKS
            .iter()
            .find(|seed| {
                Some(seed.alias) == row.alias.as_deref()
                    && seed.title == row.title
                    && seed.kind == kind
                    && seed.target == row.target
            })
            .map(|seed| seed.id)
    }

    fn tombstone(
        tx: &rusqlite::Transaction<'_>,
        id: &str,
        device_id: &str,
        now_ms: i64,
    ) -> Result<(), AppError> {
        let existing: Option<(String, i64, i64)> = {
            use rusqlite::OptionalExtension;
            tx.query_row(
                "SELECT content_hash, hlc_wall_ms, hlc_counter FROM folder_sync_journal
                 WHERE category_id = 'quicklinks' AND item_id = ?1",
                [id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .optional()?
        };
        let (hash, wall, counter) = match existing {
            Some((hash, wall, _counter)) if now_ms > wall => (hash, now_ms, 0),
            Some((hash, wall, counter)) => (hash, wall, counter + 1),
            None => (String::new(), now_ms, 0),
        };
        tx.execute(
            "INSERT OR REPLACE INTO folder_sync_journal
             (category_id, item_id, content_hash, hlc_wall_ms, hlc_counter, hlc_device_id, is_tombstone)
             VALUES ('quicklinks', ?1, ?2, ?3, ?4, ?5, 1)",
            rusqlite::params![id, hash, wall, counter, device_id],
        )?;
        Ok(())
    }

    let tx = conn.unchecked_transaction()?;
    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    let device_id = crate::storage::folder_sync_state::device_id(&tx)?;

    let rows: Vec<Row> = {
        let mut stmt = tx.prepare(
            "SELECT id, alias, title, subtitle, icon, kind, target, open_with, hotkey, is_fallback
             FROM quicklinks ORDER BY created_at ASC, id ASC",
        )?;
        let mapped = stmt.query_map([], |row| {
            Ok(Row {
                id: row.get(0)?,
                alias: row.get(1)?,
                title: row.get(2)?,
                subtitle: row.get(3)?,
                icon: row.get(4)?,
                kind: row.get(5)?,
                target: row.get(6)?,
                open_with: row.get(7)?,
                hotkey: row.get(8)?,
                is_fallback: row.get::<_, i64>(9)? != 0,
            })
        })?;
        mapped.collect::<Result<Vec<_>, _>>()?
    };

    let mut groups: BTreeMap<String, Vec<Row>> = BTreeMap::new();
    let mut existing_ids = BTreeSet::new();
    for row in rows {
        existing_ids.insert(row.id.clone());
        let key = format!(
            "{:?}",
            (
                row.alias.as_deref(),
                row.title.as_str(),
                row.subtitle.as_deref(),
                row.icon.as_deref(),
                row.kind.as_str(),
                row.target.as_str(),
                row.open_with.as_deref(),
                row.hotkey.as_deref(),
                row.is_fallback,
            )
        );
        groups.entry(key).or_default().push(row);
    }

    for rows in groups.values() {
        let canonical = seed_id_for(&rows[0]);
        let keep_index = canonical
            .and_then(|id| rows.iter().position(|row| row.id == id))
            .unwrap_or(0);
        let keep = rows[keep_index].clone();

        let mut rename_to: Option<String> = None;
        if let Some(canonical_id) = canonical {
            if keep.id != canonical_id && !existing_ids.contains(canonical_id) {
                existing_ids.insert(canonical_id.to_string());
                rename_to = Some(canonical_id.to_string());
            }
        }

        let removed: Vec<&Row> = rows
            .iter()
            .enumerate()
            .filter(|(index, _)| *index != keep_index)
            .map(|(_, row)| row)
            .collect();
        if removed.is_empty() && rename_to.is_none() {
            continue;
        }
        for row in removed {
            tx.execute("DELETE FROM quicklinks WHERE id = ?1", [&row.id])?;
            tombstone(&tx, &row.id, &device_id, now_ms)?;
        }
        if let Some(new_id) = rename_to {
            tx.execute(
                "UPDATE quicklinks SET id = ?1 WHERE id = ?2",
                rusqlite::params![new_id, keep.id],
            )?;
            tombstone(&tx, &keep.id, &device_id, now_ms)?;
        }
    }

    tx.commit()?;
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
    fn v16_creates_snippets_table() {
        let conn = Connection::open_in_memory().unwrap();
        run(&conn).unwrap();
        let version: i64 = conn
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .unwrap();
        assert_eq!(version, 16);
        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM snippets", [], |row| row.get(0))
            .unwrap();
        assert_eq!(count, 0);
    }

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
        assert_eq!(version, 16);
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

    #[test]
    fn v13_dedupes_quicklinks_and_canonicalizes_seed_ids() {
        let conn = Connection::open_in_memory().unwrap();
        run(&conn).unwrap();
        conn.pragma_update(None, "user_version", 12).unwrap();
        conn.execute_batch(
            "INSERT INTO quicklinks (id, alias, title, kind, target, created_at, updated_at) VALUES
               ('old-a', 'gh', 'GitHub 搜索', 'search', 'https://github.com/search?q={query}', 100, 100),
               ('old-b', 'gh', 'GitHub 搜索', 'search', 'https://github.com/search?q={query}', 200, 200),
               ('x', 'dup', '重复链接', 'link', 'https://dup.test', 100, 100),
               ('y', 'dup', '重复链接', 'link', 'https://dup.test', 200, 200),
               ('z', 'uniq', '唯一链接', 'link', 'https://uniq.test', 100, 100);
             INSERT INTO folder_sync_journal
               (category_id, item_id, content_hash, hlc_wall_ms, hlc_counter, hlc_device_id, is_tombstone)
               VALUES ('quicklinks', 'old-a', 'h', 10, 0, 'dev', 0);",
        )
        .unwrap();

        apply_v13(&conn).unwrap();
        conn.pragma_update(None, "user_version", 13).unwrap();

        let ids: Vec<String> = {
            let mut stmt = conn
                .prepare("SELECT id FROM quicklinks ORDER BY id")
                .unwrap();
            let rows = stmt
                .query_map([], |row| row.get::<_, String>(0))
                .unwrap()
                .collect::<Result<Vec<_>, _>>()
                .unwrap();
            rows
        };
        assert_eq!(ids, vec!["seed:gh", "x", "z"]);
        let tombstones: Vec<(String, i64)> = {
            let mut stmt = conn
                .prepare(
                    "SELECT item_id, is_tombstone FROM folder_sync_journal
                     WHERE category_id = 'quicklinks' AND is_tombstone = 1 ORDER BY item_id",
                )
                .unwrap();
            let rows = stmt
                .query_map([], |row| {
                    Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
                })
                .unwrap()
                .collect::<Result<Vec<_>, _>>()
                .unwrap();
            rows
        };
        let ids_only: Vec<String> = tombstones.into_iter().map(|(id, _)| id).collect();
        assert!(ids_only.contains(&"old-a".to_string()));
        assert!(ids_only.contains(&"old-b".to_string()));
        assert!(ids_only.contains(&"y".to_string()));
        assert!(!ids_only.contains(&"x".to_string()));
    }

    #[test]
    fn v14_adds_default_fallback_only_when_none_configured() {
        // 没有任何兜底项：把内置 Google 搜索设为兜底
        let conn = Connection::open_in_memory().unwrap();
        run(&conn).unwrap();
        conn.pragma_update(None, "user_version", 13).unwrap();
        conn.execute_batch(
            "INSERT INTO quicklinks (id, alias, title, kind, target, is_fallback, sort_order, created_at, updated_at)
             VALUES ('seed:g', 'g', 'Google 搜索', 'search', 'https://www.google.com/search?q={query}', 0, 1, 1, 1),
                    ('seed:bd', 'bd', '百度搜索', 'search', 'https://www.baidu.com/s?wd={query}', 0, 2, 1, 1);",
        )
        .unwrap();
        apply_v14(&conn).unwrap();
        let g_fallback: i64 = conn
            .query_row(
                "SELECT is_fallback FROM quicklinks WHERE id = 'seed:g'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        let bd_fallback: i64 = conn
            .query_row(
                "SELECT is_fallback FROM quicklinks WHERE id = 'seed:bd'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(g_fallback, 1);
        assert_eq!(bd_fallback, 0);

        // 已有兜底项：迁移不覆盖用户配置
        let conn = Connection::open_in_memory().unwrap();
        run(&conn).unwrap();
        conn.pragma_update(None, "user_version", 13).unwrap();
        conn.execute_batch(
            "INSERT INTO quicklinks (id, alias, title, kind, target, is_fallback, sort_order, created_at, updated_at)
             VALUES ('seed:g', 'g', 'Google 搜索', 'search', 'https://www.google.com/search?q={query}', 0, 1, 1, 1),
                    ('seed:bd', 'bd', '百度搜索', 'search', 'https://www.baidu.com/s?wd={query}', 1, 2, 1, 1);",
        )
        .unwrap();
        apply_v14(&conn).unwrap();
        let g_fallback: i64 = conn
            .query_row(
                "SELECT is_fallback FROM quicklinks WHERE id = 'seed:g'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        let bd_fallback: i64 = conn
            .query_row(
                "SELECT is_fallback FROM quicklinks WHERE id = 'seed:bd'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(g_fallback, 0);
        assert_eq!(bd_fallback, 1);
    }

    #[test]
    fn v15_adds_bing_seed_and_enables_builtin_fallbacks() {
        let conn = Connection::open_in_memory().unwrap();
        run(&conn).unwrap();
        conn.pragma_update(None, "user_version", 14).unwrap();
        conn.execute_batch(
            "INSERT INTO quicklinks (id, alias, title, kind, target, is_fallback, sort_order, created_at, updated_at) VALUES
               ('seed:gh', 'gh', 'GitHub 搜索', 'search', 'https://github.com/search?q={query}', 0, 0, 1, 1),
               ('seed:g', 'g', 'Google 搜索', 'search', 'https://www.google.com/search?q={query}', 1, 1, 1, 1),
               ('seed:bd', 'bd', '百度搜索', 'search', 'https://www.baidu.com/s?wd={query}', 0, 2, 1, 1),
               ('seed:mdn', 'mdn', 'MDN 搜索', 'search', 'https://developer.mozilla.org/zh-CN/search?q={query}', 0, 3, 1, 1),
               ('custom', 'x', '自定义链接', 'link', 'https://example.test', 0, 4, 1, 1);",
        )
        .unwrap();

        run(&conn).unwrap();

        let version: i64 = conn
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .unwrap();
        assert_eq!(version, 16);
        let rows: Vec<(String, i64, i64)> = {
            let mut stmt = conn
                .prepare("SELECT id, sort_order, is_fallback FROM quicklinks ORDER BY sort_order")
                .unwrap();
            let mapped = stmt
                .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
                .unwrap();
            mapped.collect::<Result<Vec<_>, _>>().unwrap()
        };
        assert_eq!(
            rows,
            vec![
                ("seed:gh".to_string(), 0, 0),
                ("seed:g".to_string(), 1, 1),
                ("seed:bing".to_string(), 2, 1),
                ("seed:bd".to_string(), 3, 1),
                ("seed:mdn".to_string(), 4, 0),
                ("custom".to_string(), 5, 0),
            ]
        );
        // 重复运行不会再次插入 Bing
        apply_v15(&conn).unwrap();
        let bing_count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM quicklinks WHERE lower(target) LIKE '%bing.com%'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(bing_count, 1);

        // 已有自建 Bing 搜索：不重复插入，仅设为兜底
        let conn = Connection::open_in_memory().unwrap();
        run(&conn).unwrap();
        conn.execute_batch(
            "INSERT INTO quicklinks (id, alias, title, kind, target, is_fallback, sort_order, created_at, updated_at) VALUES
               ('custom-bing', 'mybing', '我的 Bing', 'search', 'https://www.bing.com/search?q={query}', 0, 0, 1, 1);",
        )
        .unwrap();
        apply_v15(&conn).unwrap();
        let seed_count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM quicklinks WHERE id = 'seed:bing'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        let custom_fallback: i64 = conn
            .query_row(
                "SELECT is_fallback FROM quicklinks WHERE id = 'custom-bing'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(seed_count, 0);
        assert_eq!(custom_fallback, 1);
    }
}
