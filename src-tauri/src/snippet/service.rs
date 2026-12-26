use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::Connection;
use uuid::Uuid;

use crate::error::AppError;
use crate::storage::snippets_repo;

use super::model::{Snippet, SnippetInput};

pub const MAX_SNIPPET_TITLE_CHARS: usize = 120;
pub const MAX_SNIPPET_KEYWORD_CHARS: usize = 32;
pub const MAX_SNIPPET_CONTENT_CHARS: usize = 100_000;

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

pub fn list(conn: &Connection) -> Result<Vec<Snippet>, AppError> {
    snippets_repo::list(conn)
}

pub fn get(conn: &Connection, id: &str) -> Result<Option<Snippet>, AppError> {
    snippets_repo::get(conn, id)
}

pub fn validate_input(input: &SnippetInput) -> Result<SnippetInput, AppError> {
    let title = input.title.trim().to_string();
    if title.is_empty() {
        return Err(AppError::Validation("名称不能为空".into()));
    }
    if title.chars().count() > MAX_SNIPPET_TITLE_CHARS {
        return Err(AppError::Validation(format!(
            "名称不能超过 {MAX_SNIPPET_TITLE_CHARS} 个字符"
        )));
    }
    let keyword = input
        .keyword
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    if let Some(value) = &keyword {
        if value.chars().count() > MAX_SNIPPET_KEYWORD_CHARS {
            return Err(AppError::Validation(format!(
                "触发词不能超过 {MAX_SNIPPET_KEYWORD_CHARS} 个字符"
            )));
        }
    }
    if input.content.trim().is_empty() {
        return Err(AppError::Validation("内容不能为空".into()));
    }
    if input.content.chars().count() > MAX_SNIPPET_CONTENT_CHARS {
        return Err(AppError::Validation(format!(
            "内容不能超过 {MAX_SNIPPET_CONTENT_CHARS} 个字符"
        )));
    }
    Ok(SnippetInput {
        title,
        keyword,
        content: input.content.clone(),
    })
}

pub fn create(conn: &Connection, input: &SnippetInput) -> Result<Snippet, AppError> {
    let cleaned = validate_input(input)?;
    let now = now_ms();
    let snippet = Snippet {
        id: Uuid::new_v4().to_string(),
        title: cleaned.title,
        keyword: cleaned.keyword,
        content: cleaned.content,
        sort_order: snippets_repo::max_sort_order(conn)? + 1,
        use_count: 0,
        last_used_at: None,
        created_at: now,
        updated_at: now,
    };
    snippets_repo::insert(conn, &snippet)?;
    Ok(snippet)
}

pub fn update(conn: &Connection, id: &str, input: &SnippetInput) -> Result<Snippet, AppError> {
    let Some(existing) = snippets_repo::get(conn, id)? else {
        return Err(AppError::NotFound("文本片段不存在".into()));
    };
    let cleaned = validate_input(input)?;
    let snippet = Snippet {
        id: existing.id,
        title: cleaned.title,
        keyword: cleaned.keyword,
        content: cleaned.content,
        sort_order: existing.sort_order,
        use_count: existing.use_count,
        last_used_at: existing.last_used_at,
        created_at: existing.created_at,
        updated_at: now_ms(),
    };
    snippets_repo::update(conn, &snippet)?;
    Ok(snippet)
}

pub fn delete(conn: &Connection, id: &str) -> Result<(), AppError> {
    if snippets_repo::delete(conn, id)? {
        Ok(())
    } else {
        Err(AppError::NotFound("文本片段不存在".into()))
    }
}

/// 上移/下移调整排序（delta = -1 上移，+1 下移），返回最新列表。
pub fn move_item(conn: &Connection, id: &str, delta: i64) -> Result<Vec<Snippet>, AppError> {
    let mut items = snippets_repo::list(conn)?;
    let Some(position) = items.iter().position(|item| item.id == id) else {
        return Err(AppError::NotFound("文本片段不存在".into()));
    };
    let target = position as i64 + delta;
    if target < 0 || target >= items.len() as i64 {
        return Ok(items);
    }
    items.swap(position, target as usize);
    for (index, item) in items.iter_mut().enumerate() {
        let order = index as i64;
        if item.sort_order != order {
            item.sort_order = order;
            snippets_repo::set_sort_order(conn, &item.id, order)?;
        }
    }
    snippets_repo::list(conn)
}

pub fn mark_used(conn: &Connection, id: &str) -> Result<(), AppError> {
    snippets_repo::bump_usage(conn, id, now_ms())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::db::open_in_memory;

    fn input(title: &str, keyword: Option<&str>, content: &str) -> SnippetInput {
        SnippetInput {
            title: title.to_string(),
            keyword: keyword.map(str::to_string),
            content: content.to_string(),
        }
    }

    #[test]
    fn create_update_and_delete_round_trip() {
        let conn = open_in_memory().unwrap();
        let created = create(&conn, &input(" 邮件签名 ", Some(" sig "), "Lumo")).unwrap();
        assert_eq!(created.title, "邮件签名");
        assert_eq!(created.keyword.as_deref(), Some("sig"));
        assert_eq!(created.content, "Lumo");
        assert_eq!(created.sort_order, 0);

        let updated = update(
            &conn,
            &created.id,
            &input("新签名", None, "第一行\n第二行\n"),
        )
        .unwrap();
        assert_eq!(updated.title, "新签名");
        assert_eq!(updated.keyword, None);
        assert_eq!(updated.content, "第一行\n第二行\n");
        assert_eq!(updated.created_at, created.created_at);

        let listed = list(&conn).unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].title, "新签名");

        delete(&conn, &created.id).unwrap();
        assert!(list(&conn).unwrap().is_empty());
        assert!(matches!(
            delete(&conn, &created.id),
            Err(AppError::NotFound(_))
        ));
    }

    #[test]
    fn validates_required_fields_and_lengths() {
        let conn = open_in_memory().unwrap();
        assert!(matches!(
            create(&conn, &input("", None, "text")),
            Err(AppError::Validation(_))
        ));
        assert!(matches!(
            create(&conn, &input("name", None, "   \n")),
            Err(AppError::Validation(_))
        ));
        assert!(matches!(
            create(
                &conn,
                &input(&"a".repeat(MAX_SNIPPET_TITLE_CHARS + 1), None, "text")
            ),
            Err(AppError::Validation(_))
        ));
        assert!(matches!(
            create(
                &conn,
                &input(
                    "name",
                    Some(&"k".repeat(MAX_SNIPPET_KEYWORD_CHARS + 1)),
                    "text"
                )
            ),
            Err(AppError::Validation(_))
        ));
        assert!(matches!(
            create(
                &conn,
                &input("name", None, &"x".repeat(MAX_SNIPPET_CONTENT_CHARS + 1))
            ),
            Err(AppError::Validation(_))
        ));
    }

    #[test]
    fn moves_snippets_and_persists_order() {
        let conn = open_in_memory().unwrap();
        let a = create(&conn, &input("A", None, "a")).unwrap();
        let b = create(&conn, &input("B", None, "b")).unwrap();
        let c = create(&conn, &input("C", None, "c")).unwrap();

        let moved = move_item(&conn, &c.id, -1).unwrap();
        assert_eq!(
            moved
                .iter()
                .map(|item| item.title.as_str())
                .collect::<Vec<_>>(),
            vec!["A", "C", "B"]
        );
        let moved = move_item(&conn, &c.id, -1).unwrap();
        assert_eq!(
            moved
                .iter()
                .map(|item| item.title.as_str())
                .collect::<Vec<_>>(),
            vec!["C", "A", "B"]
        );
        let unchanged = move_item(&conn, &c.id, -1).unwrap();
        assert_eq!(unchanged[0].id, c.id);
        assert_eq!(unchanged[1].id, a.id);
        assert_eq!(unchanged[2].id, b.id);
    }

    #[test]
    fn mark_used_bumps_usage() {
        let conn = open_in_memory().unwrap();
        let created = create(&conn, &input("签名", None, "text")).unwrap();
        mark_used(&conn, &created.id).unwrap();
        mark_used(&conn, &created.id).unwrap();
        let loaded = get(&conn, &created.id).unwrap().unwrap();
        assert_eq!(loaded.use_count, 2);
        assert!(loaded.last_used_at.is_some());
    }
}
