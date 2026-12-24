use rusqlite::{params, Connection, OptionalExtension};

use crate::clipboard::model::ClipboardKind;
use crate::error::AppError;

const COLUMNS: &str = "id, kind, text, text_hash, blob_path, width, height, byte_size, source_app, source_app_id, created_at, pinned";

#[derive(Debug, Clone)]
pub struct ClipboardRow {
    pub id: i64,
    pub kind: ClipboardKind,
    pub text: Option<String>,
    pub text_hash: Option<String>,
    pub blob_path: Option<String>,
    pub width: Option<i64>,
    pub height: Option<i64>,
    pub byte_size: Option<i64>,
    pub source_app: Option<String>,
    pub source_app_id: Option<String>,
    pub created_at: i64,
    pub pinned: bool,
}

fn row_to_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<ClipboardRow> {
    let kind: String = row.get(1)?;
    Ok(ClipboardRow {
        id: row.get(0)?,
        kind: ClipboardKind::parse(&kind).unwrap_or(ClipboardKind::Text),
        text: row.get(2)?,
        text_hash: row.get(3)?,
        blob_path: row.get(4)?,
        width: row.get(5)?,
        height: row.get(6)?,
        byte_size: row.get(7)?,
        source_app: row.get(8)?,
        source_app_id: row.get(9)?,
        created_at: row.get(10)?,
        pinned: row.get::<_, i64>(11)? != 0,
    })
}

pub fn list_recent(conn: &Connection, limit: i64) -> Result<Vec<ClipboardRow>, AppError> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {COLUMNS} FROM clipboard_items ORDER BY pinned DESC, created_at DESC"
    ))?;
    let rows = stmt.query_map([], row_to_row)?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
        if out.len() as i64 >= limit {
            break;
        }
    }
    Ok(out)
}

pub fn get(conn: &Connection, id: i64) -> Result<Option<ClipboardRow>, AppError> {
    Ok(conn
        .query_row(
            &format!("SELECT {COLUMNS} FROM clipboard_items WHERE id = ?1"),
            params![id],
            row_to_row,
        )
        .optional()?)
}

pub fn find_by_hash(
    conn: &Connection,
    kind: ClipboardKind,
    hash: &str,
) -> Result<Option<i64>, AppError> {
    Ok(conn
        .query_row(
            "SELECT id FROM clipboard_items WHERE kind = ?1 AND text_hash = ?2 LIMIT 1",
            params![kind.as_str(), hash],
            |row| row.get(0),
        )
        .optional()?)
}

/// 插入文本条目；同 hash 已存在时只更新时间戳与来源（移到最前）。
/// 返回 (id, 是否新插入)。
pub fn upsert_text(
    conn: &Connection,
    text: &str,
    hash: &str,
    source_app: Option<&str>,
    source_app_id: Option<&str>,
    now_ms: i64,
) -> Result<(i64, bool), AppError> {
    if let Some(id) = find_by_hash(conn, ClipboardKind::Text, hash)? {
        conn.execute(
            "UPDATE clipboard_items
             SET created_at = ?2,
                 source_app = COALESCE(?3, source_app),
                 source_app_id = COALESCE(?4, source_app_id)
             WHERE id = ?1",
            params![id, now_ms, source_app, source_app_id],
        )?;
        return Ok((id, false));
    }
    conn.execute(
        "INSERT INTO clipboard_items (kind, text, text_hash, source_app, source_app_id, created_at)
         VALUES ('text', ?1, ?2, ?3, ?4, ?5)",
        params![text, hash, source_app, source_app_id, now_ms],
    )?;
    Ok((conn.last_insert_rowid(), true))
}

/// 插入图片条目；同 hash 已存在时只更新时间戳。返回 (id, 是否新插入)。
#[allow(clippy::too_many_arguments)]
pub fn upsert_image(
    conn: &Connection,
    hash: &str,
    blob_path: &str,
    width: i64,
    height: i64,
    byte_size: i64,
    source_app: Option<&str>,
    source_app_id: Option<&str>,
    now_ms: i64,
) -> Result<(i64, bool), AppError> {
    if let Some(id) = find_by_hash(conn, ClipboardKind::Image, hash)? {
        conn.execute(
            "UPDATE clipboard_items SET created_at = ?2 WHERE id = ?1",
            params![id, now_ms],
        )?;
        return Ok((id, false));
    }
    conn.execute(
        "INSERT INTO clipboard_items (kind, text_hash, blob_path, width, height, byte_size, source_app, source_app_id, created_at)
         VALUES ('image', ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            hash,
            blob_path,
            width,
            height,
            byte_size,
            source_app,
            source_app_id,
            now_ms
        ],
    )?;
    Ok((conn.last_insert_rowid(), true))
}

/// 使用后把条目更新时间戳（等效于重新复制一次），保留来源信息。
pub fn touch(conn: &Connection, id: i64, now_ms: i64) -> Result<bool, AppError> {
    Ok(conn.execute(
        "UPDATE clipboard_items SET created_at = ?2 WHERE id = ?1",
        params![id, now_ms],
    )? > 0)
}

/// 按给定顺序把多条条目提到最新：越靠前的条目时间戳越大，相对顺序与给定顺序一致。
pub fn touch_many(conn: &Connection, ids: &[i64], now_ms: i64) -> Result<bool, AppError> {
    let mut updated = false;
    for (index, &id) in ids.iter().enumerate() {
        let ts = now_ms - index as i64;
        if touch(conn, id, ts)? {
            updated = true;
        }
    }
    Ok(updated)
}

pub fn set_pinned(conn: &Connection, id: i64, pinned: bool) -> Result<bool, AppError> {
    Ok(conn.execute(
        "UPDATE clipboard_items SET pinned = ?2 WHERE id = ?1",
        params![id, pinned as i64],
    )? > 0)
}

pub fn delete(conn: &Connection, id: i64) -> Result<Option<ClipboardRow>, AppError> {
    let row = get(conn, id)?;
    if row.is_some() {
        conn.execute("DELETE FROM clipboard_items WHERE id = ?1", params![id])?;
    }
    Ok(row)
}

pub fn clear_unpinned(conn: &Connection) -> Result<Vec<ClipboardRow>, AppError> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {COLUMNS} FROM clipboard_items WHERE pinned = 0"
    ))?;
    let rows = stmt
        .query_map([], row_to_row)?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    conn.execute("DELETE FROM clipboard_items WHERE pinned = 0", [])?;
    Ok(rows)
}

/// 清理策略：过期（保留期内不删）、未置顶文本超上限、未置顶图片超容量；置顶项全部豁免。
pub fn prune(
    conn: &Connection,
    max_text_items: i64,
    max_image_bytes: i64,
    retention_ms: i64,
    now_ms: i64,
) -> Result<Vec<ClipboardRow>, AppError> {
    let mut removed: Vec<ClipboardRow> = Vec::new();

    let cutoff = now_ms - retention_ms;
    {
        let mut stmt = conn.prepare(&format!(
            "SELECT {COLUMNS} FROM clipboard_items WHERE pinned = 0 AND created_at < ?1"
        ))?;
        let rows = stmt
            .query_map(params![cutoff], row_to_row)?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        for row in rows {
            conn.execute("DELETE FROM clipboard_items WHERE id = ?1", params![row.id])?;
            removed.push(row);
        }
    }

    {
        let mut stmt = conn.prepare(&format!(
            "SELECT {COLUMNS} FROM clipboard_items WHERE kind = 'text' AND pinned = 0 ORDER BY created_at DESC"
        ))?;
        let mut rows = stmt
            .query_map([], row_to_row)?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        while rows.len() as i64 > max_text_items {
            if let Some(row) = rows.pop() {
                conn.execute("DELETE FROM clipboard_items WHERE id = ?1", params![row.id])?;
                removed.push(row);
            }
        }
    }

    {
        let mut stmt = conn.prepare(&format!(
            "SELECT {COLUMNS} FROM clipboard_items WHERE kind = 'image' AND pinned = 0 ORDER BY created_at DESC"
        ))?;
        let mut rows = stmt
            .query_map([], row_to_row)?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        let mut total: i64 = rows.iter().map(|r| r.byte_size.unwrap_or(0)).sum();
        while total > max_image_bytes && !rows.is_empty() {
            if let Some(row) = rows.pop() {
                total -= row.byte_size.unwrap_or(0);
                conn.execute("DELETE FROM clipboard_items WHERE id = ?1", params![row.id])?;
                removed.push(row);
            }
        }
    }

    Ok(removed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::db::open_in_memory;

    fn insert_text(conn: &Connection, text: &str, hash: &str, ts: i64) -> i64 {
        upsert_text(conn, text, hash, Some("App"), None, ts)
            .unwrap()
            .0
    }

    #[test]
    fn text_upsert_dedupes_by_hash_and_moves_to_top() {
        let conn = open_in_memory().unwrap();
        let first = upsert_text(&conn, "hello", "h1", Some("A"), None, 100).unwrap();
        assert!(first.1);
        let second = upsert_text(&conn, "world", "h2", Some("B"), None, 200).unwrap();
        assert!(second.1);
        let again = upsert_text(&conn, "hello", "h1", Some("C"), None, 300).unwrap();
        assert_eq!(again.0, first.0);
        assert!(!again.1);
        let rows = list_recent(&conn, 10).unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].id, first.0, "duplicate copy moves back to top");
        assert_eq!(rows[0].created_at, 300);
        assert_eq!(rows[0].source_app.as_deref(), Some("C"));
    }

    #[test]
    fn touch_moves_used_item_to_top() {
        let conn = open_in_memory().unwrap();
        let a = insert_text(&conn, "a", "ha", 100);
        let b = insert_text(&conn, "b", "hb", 200);
        let c = insert_text(&conn, "c", "hc", 300);
        assert_eq!(list_recent(&conn, 10).unwrap()[0].id, c);

        assert!(touch(&conn, a, 400).unwrap());
        let rows = list_recent(&conn, 10).unwrap();
        assert_eq!(rows[0].id, a, "used item becomes newest");
        assert_eq!(rows[0].created_at, 400);
        assert_eq!(
            rows[0].source_app.as_deref(),
            Some("App"),
            "source preserved"
        );
        assert_eq!(rows[1].id, c);
        assert_eq!(rows[2].id, b);
        assert!(!touch(&conn, 999, 500).unwrap());
    }

    #[test]
    fn touch_many_preserves_given_order_at_top() {
        let conn = open_in_memory().unwrap();
        let a = insert_text(&conn, "a", "ha", 100);
        let b = insert_text(&conn, "b", "hb", 200);
        let c = insert_text(&conn, "c", "hc", 300);
        let d = insert_text(&conn, "d", "hd", 400);

        assert!(touch_many(&conn, &[a, c], 1000).unwrap());
        let rows = list_recent(&conn, 10).unwrap();
        assert_eq!(rows[0].id, a);
        assert_eq!(rows[1].id, c);
        assert_eq!(rows[2].id, d);
        assert_eq!(rows[3].id, b);
        assert_eq!(rows[0].created_at, 1000);
        assert_eq!(rows[1].created_at, 999);
        assert!(!touch_many(&conn, &[999, 998], 2000).unwrap());
    }

    #[test]
    fn image_upsert_dedupes_by_hash() {
        let conn = open_in_memory().unwrap();
        let (id1, inserted1) =
            upsert_image(&conn, "img1", "a.png", 10, 20, 1234, None, None, 100).unwrap();
        assert!(inserted1);
        let (id2, inserted2) =
            upsert_image(&conn, "img1", "b.png", 10, 20, 1234, None, None, 200).unwrap();
        assert_eq!(id1, id2);
        assert!(!inserted2);
        assert_eq!(list_recent(&conn, 10).unwrap().len(), 1);
    }

    #[test]
    fn prune_respects_pins_retention_and_limits() {
        let conn = open_in_memory().unwrap();
        let old_ts = 1_000;
        let now = 100_000_000;
        let retention = 50_000_000;

        let expired = insert_text(&conn, "expired", "h-exp", old_ts);
        let pinned_expired = insert_text(&conn, "pinned", "h-pin", old_ts);
        set_pinned(&conn, pinned_expired, true).unwrap();
        for i in 0..3 {
            insert_text(&conn, &format!("t{i}"), &format!("h{i}"), now - 100 + i);
        }
        upsert_image(&conn, "img-a", "a.png", 1, 1, 600, None, None, now - 50).unwrap();
        upsert_image(&conn, "img-b", "b.png", 1, 1, 600, None, None, now - 10).unwrap();

        let removed = prune(&conn, 2, 600, retention, now).unwrap();

        let removed_ids: Vec<i64> = removed.iter().map(|r| r.id).collect();
        assert!(removed_ids.contains(&expired));
        assert!(
            !removed_ids.contains(&pinned_expired),
            "pinned exempt from retention"
        );
        // text limit 2: oldest remaining t0 removed
        let rows = list_recent(&conn, 20).unwrap();
        assert!(rows.iter().any(|r| r.id == pinned_expired));
        assert_eq!(
            rows.iter()
                .filter(|r| r.kind == ClipboardKind::Text)
                .count(),
            3,
            "2 kept + 1 pinned"
        );
        // image bytes limit 600: older img-a removed, newer img-b kept
        assert!(removed
            .iter()
            .any(|r| r.blob_path.as_deref() == Some("a.png")));
        assert!(rows.iter().any(|r| r.blob_path.as_deref() == Some("b.png")));
    }

    #[test]
    fn clear_unpinned_keeps_pinned_and_delete_removes_one() {
        let conn = open_in_memory().unwrap();
        let a = insert_text(&conn, "a", "ha", 1);
        let b = insert_text(&conn, "b", "hb", 2);
        set_pinned(&conn, a, true).unwrap();
        let cleared = clear_unpinned(&conn).unwrap();
        assert_eq!(cleared.len(), 1);
        assert_eq!(cleared[0].id, b);
        assert_eq!(list_recent(&conn, 10).unwrap().len(), 1);

        let deleted = delete(&conn, a).unwrap();
        assert!(deleted.is_some());
        assert!(list_recent(&conn, 10).unwrap().is_empty());
        assert!(delete(&conn, 999).unwrap().is_none());
    }
}
