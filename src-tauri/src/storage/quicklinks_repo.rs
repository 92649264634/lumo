use rusqlite::{params, Connection, OptionalExtension};

use crate::error::AppError;
use crate::quicklink::model::{Quicklink, QuicklinkKind};

const COLUMNS: &str = "id, alias, title, subtitle, icon, kind, target, open_with, is_fallback, sort_order, use_count, last_used_at, hotkey, created_at, updated_at";

fn row_to_quicklink(row: &rusqlite::Row<'_>) -> rusqlite::Result<Quicklink> {
    let kind: String = row.get(5)?;
    Ok(Quicklink {
        id: row.get(0)?,
        alias: row.get(1)?,
        title: row.get(2)?,
        subtitle: row.get(3)?,
        icon: row.get(4)?,
        kind: QuicklinkKind::parse(&kind).unwrap_or(QuicklinkKind::Link),
        target: row.get(6)?,
        open_with: row.get(7)?,
        is_fallback: row.get::<_, i64>(8)? != 0,
        sort_order: row.get(9)?,
        use_count: row.get(10)?,
        last_used_at: row.get(11)?,
        hotkey: row.get(12)?,
        created_at: row.get(13)?,
        updated_at: row.get(14)?,
    })
}

pub fn list(conn: &Connection) -> Result<Vec<Quicklink>, AppError> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {COLUMNS} FROM quicklinks ORDER BY sort_order ASC, title COLLATE NOCASE ASC"
    ))?;
    let rows = stmt.query_map([], row_to_quicklink)?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

pub fn get(conn: &Connection, id: &str) -> Result<Option<Quicklink>, AppError> {
    Ok(conn
        .query_row(
            &format!("SELECT {COLUMNS} FROM quicklinks WHERE id = ?1"),
            params![id],
            row_to_quicklink,
        )
        .optional()?)
}

pub fn find_by_alias(conn: &Connection, alias: &str) -> Result<Option<Quicklink>, AppError> {
    Ok(conn
        .query_row(
            &format!("SELECT {COLUMNS} FROM quicklinks WHERE alias = ?1"),
            params![alias],
            row_to_quicklink,
        )
        .optional()?)
}

pub fn insert(conn: &Connection, q: &Quicklink) -> Result<(), AppError> {
    conn.execute(
        "INSERT INTO quicklinks (id, alias, title, subtitle, icon, kind, target, open_with, is_fallback, sort_order, use_count, last_used_at, hotkey, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)",
        params![
            q.id,
            q.alias,
            q.title,
            q.subtitle,
            q.icon,
            q.kind.as_str(),
            q.target,
            q.open_with,
            q.is_fallback as i64,
            q.sort_order,
            q.use_count,
            q.last_used_at,
            q.hotkey,
            q.created_at,
            q.updated_at
        ],
    )?;
    Ok(())
}

pub fn update(conn: &Connection, q: &Quicklink) -> Result<(), AppError> {
    conn.execute(
        "UPDATE quicklinks SET
            alias = ?2, title = ?3, subtitle = ?4, icon = ?5, kind = ?6, target = ?7,
            open_with = ?8, is_fallback = ?9, sort_order = ?10, use_count = ?11,
            last_used_at = ?12, hotkey = ?13, created_at = ?14, updated_at = ?15
         WHERE id = ?1",
        params![
            q.id,
            q.alias,
            q.title,
            q.subtitle,
            q.icon,
            q.kind.as_str(),
            q.target,
            q.open_with,
            q.is_fallback as i64,
            q.sort_order,
            q.use_count,
            q.last_used_at,
            q.hotkey,
            q.created_at,
            q.updated_at
        ],
    )?;
    Ok(())
}

pub fn delete(conn: &Connection, id: &str) -> Result<bool, AppError> {
    Ok(conn.execute("DELETE FROM quicklinks WHERE id = ?1", params![id])? > 0)
}

pub fn bump_usage(conn: &Connection, id: &str, now_ms: i64) -> Result<(), AppError> {
    conn.execute(
        "UPDATE quicklinks SET use_count = use_count + 1, last_used_at = ?2 WHERE id = ?1",
        params![id, now_ms],
    )?;
    Ok(())
}

pub fn count(conn: &Connection) -> Result<i64, AppError> {
    Ok(conn.query_row("SELECT COUNT(*) FROM quicklinks", [], |row| row.get(0))?)
}

pub fn max_sort_order(conn: &Connection) -> Result<i64, AppError> {
    Ok(conn.query_row(
        "SELECT COALESCE(MAX(sort_order), -1) FROM quicklinks",
        [],
        |row| row.get(0),
    )?)
}

pub fn find_by_hotkey(conn: &Connection, hotkey: &str) -> Result<Option<Quicklink>, AppError> {
    Ok(conn
        .query_row(
            &format!("SELECT {COLUMNS} FROM quicklinks WHERE hotkey = ?1"),
            params![hotkey],
            row_to_quicklink,
        )
        .optional()?)
}

pub fn set_hotkey(conn: &Connection, id: &str, hotkey: Option<&str>) -> Result<(), AppError> {
    conn.execute(
        "UPDATE quicklinks SET hotkey = ?2 WHERE id = ?1",
        params![id, hotkey],
    )?;
    Ok(())
}

pub fn set_sort_order(conn: &Connection, id: &str, sort_order: i64) -> Result<(), AppError> {
    conn.execute(
        "UPDATE quicklinks SET sort_order = ?2 WHERE id = ?1",
        params![id, sort_order],
    )?;
    Ok(())
}

pub fn reset_usage(conn: &Connection, id: Option<&str>) -> Result<(), AppError> {
    match id {
        Some(id) => {
            conn.execute(
                "UPDATE quicklinks SET use_count = 0, last_used_at = NULL WHERE id = ?1",
                params![id],
            )?;
        }
        None => {
            conn.execute("UPDATE quicklinks SET use_count = 0, last_used_at = NULL", [])?;
        }
    }
    Ok(())
}

pub fn clear_fallback(conn: &Connection) -> Result<(), AppError> {
    conn.execute("UPDATE quicklinks SET is_fallback = 0", [])?;
    Ok(())
}

pub fn set_fallback_flag(conn: &Connection, id: &str, fallback: bool) -> Result<(), AppError> {
    conn.execute(
        "UPDATE quicklinks SET is_fallback = ?2 WHERE id = ?1",
        params![id, fallback as i64],
    )?;
    Ok(())
}
