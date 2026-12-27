use rusqlite::{params, Connection, OptionalExtension};

use crate::error::AppError;
use crate::snippet::model::Snippet;

const COLUMNS: &str =
    "id, title, keyword, content, sort_order, use_count, last_used_at, created_at, updated_at";

fn row_to_snippet(row: &rusqlite::Row<'_>) -> rusqlite::Result<Snippet> {
    Ok(Snippet {
        id: row.get(0)?,
        title: row.get(1)?,
        keyword: row.get(2)?,
        content: row.get(3)?,
        sort_order: row.get(4)?,
        use_count: row.get(5)?,
        last_used_at: row.get(6)?,
        created_at: row.get(7)?,
        updated_at: row.get(8)?,
    })
}

pub fn list(conn: &Connection) -> Result<Vec<Snippet>, AppError> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {COLUMNS} FROM snippets ORDER BY sort_order ASC, title COLLATE NOCASE ASC"
    ))?;
    let rows = stmt.query_map([], row_to_snippet)?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

pub fn get(conn: &Connection, id: &str) -> Result<Option<Snippet>, AppError> {
    Ok(conn
        .query_row(
            &format!("SELECT {COLUMNS} FROM snippets WHERE id = ?1"),
            params![id],
            row_to_snippet,
        )
        .optional()?)
}

pub fn insert(conn: &Connection, snippet: &Snippet) -> Result<(), AppError> {
    conn.execute(
        "INSERT INTO snippets (id, title, keyword, content, sort_order, use_count, last_used_at, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            snippet.id,
            snippet.title,
            snippet.keyword,
            snippet.content,
            snippet.sort_order,
            snippet.use_count,
            snippet.last_used_at,
            snippet.created_at,
            snippet.updated_at
        ],
    )?;
    Ok(())
}

pub fn update(conn: &Connection, snippet: &Snippet) -> Result<(), AppError> {
    conn.execute(
        "UPDATE snippets SET
            title = ?2, keyword = ?3, content = ?4, sort_order = ?5,
            use_count = ?6, last_used_at = ?7, created_at = ?8, updated_at = ?9
         WHERE id = ?1",
        params![
            snippet.id,
            snippet.title,
            snippet.keyword,
            snippet.content,
            snippet.sort_order,
            snippet.use_count,
            snippet.last_used_at,
            snippet.created_at,
            snippet.updated_at
        ],
    )?;
    Ok(())
}

pub fn delete(conn: &Connection, id: &str) -> Result<bool, AppError> {
    Ok(conn.execute("DELETE FROM snippets WHERE id = ?1", params![id])? > 0)
}

pub fn bump_usage(conn: &Connection, id: &str, now_ms: i64) -> Result<(), AppError> {
    conn.execute(
        "UPDATE snippets SET use_count = use_count + 1, last_used_at = ?2 WHERE id = ?1",
        params![id, now_ms],
    )?;
    Ok(())
}

pub fn max_sort_order(conn: &Connection) -> Result<i64, AppError> {
    Ok(conn.query_row(
        "SELECT COALESCE(MAX(sort_order), -1) FROM snippets",
        [],
        |row| row.get(0),
    )?)
}

pub fn set_sort_order(conn: &Connection, id: &str, sort_order: i64) -> Result<(), AppError> {
    conn.execute(
        "UPDATE snippets SET sort_order = ?2 WHERE id = ?1",
        params![id, sort_order],
    )?;
    Ok(())
}
