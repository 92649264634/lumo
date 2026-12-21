use rusqlite::types::Type;
use rusqlite::{params, Connection, OptionalExtension};

use crate::error::AppError;
use crate::theme::model::{ThemeBase, ThemeDefinition, ThemeMaterial, ThemeTokens};

const COLUMNS: &str = "id, name, base, material, tokens, created_at, updated_at";

fn row_to_theme(row: &rusqlite::Row<'_>) -> rusqlite::Result<ThemeDefinition> {
    let base: String = row.get(2)?;
    let material: String = row.get(3)?;
    let tokens_json: String = row.get(4)?;
    let tokens: ThemeTokens = serde_json::from_str(&tokens_json)
        .map_err(|e| rusqlite::Error::FromSqlConversionFailure(4, Type::Text, Box::new(e)))?;
    Ok(ThemeDefinition {
        id: row.get(0)?,
        name: row.get(1)?,
        base: ThemeBase::parse(&base).unwrap_or(ThemeBase::Dark),
        material: ThemeMaterial::parse(&material).unwrap_or(ThemeMaterial::Hud),
        tokens,
        builtin: false,
    })
}

pub fn list(conn: &Connection) -> Result<Vec<ThemeDefinition>, AppError> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {COLUMNS} FROM themes ORDER BY name COLLATE NOCASE ASC"
    ))?;
    let rows = stmt.query_map([], row_to_theme)?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

pub fn get(conn: &Connection, id: &str) -> Result<Option<ThemeDefinition>, AppError> {
    Ok(conn
        .query_row(
            &format!("SELECT {COLUMNS} FROM themes WHERE id = ?1"),
            params![id],
            row_to_theme,
        )
        .optional()?)
}

pub fn upsert(conn: &Connection, theme: &ThemeDefinition, now_ms: i64) -> Result<(), AppError> {
    let tokens_json = serde_json::to_string(&theme.tokens)
        .map_err(|e| AppError::Internal(format!("主题序列化失败：{e}")))?;
    conn.execute(
        "INSERT INTO themes (id, name, base, material, tokens, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)
         ON CONFLICT(id) DO UPDATE SET
            name = excluded.name,
            base = excluded.base,
            material = excluded.material,
            tokens = excluded.tokens,
            updated_at = excluded.updated_at",
        params![
            theme.id,
            theme.name,
            theme.base.as_str(),
            theme.material.as_str(),
            tokens_json,
            now_ms
        ],
    )?;
    Ok(())
}

pub fn delete(conn: &Connection, id: &str) -> Result<bool, AppError> {
    Ok(conn.execute("DELETE FROM themes WHERE id = ?1", params![id])? > 0)
}
