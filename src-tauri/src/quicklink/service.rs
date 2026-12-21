use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::Connection;
use uuid::Uuid;

use crate::error::AppError;
use crate::storage::{quicklinks_repo, settings_repo};

use super::model::{Quicklink, QuicklinkInput, QuicklinkKind};
use super::template;

const SEED_KEY: &str = "quicklinks.seeded";

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

pub fn list(conn: &Connection) -> Result<Vec<Quicklink>, AppError> {
    quicklinks_repo::list(conn)
}

pub fn validate_input(input: &QuicklinkInput) -> Result<QuicklinkInput, AppError> {
    let keyword = input.keyword.trim().to_string();
    let title = input.title.trim().to_string();
    let target = input.target.trim().to_string();
    let subtitle = input
        .subtitle
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    if keyword.is_empty() {
        return Err(AppError::Validation("关键词不能为空".into()));
    }
    if keyword.chars().any(char::is_whitespace) {
        return Err(AppError::Validation("关键词不能包含空格".into()));
    }
    if keyword.chars().count() > 32 {
        return Err(AppError::Validation("关键词不能超过 32 个字符".into()));
    }
    if title.is_empty() {
        return Err(AppError::Validation("名称不能为空".into()));
    }
    if target.is_empty() {
        return Err(AppError::Validation("目标不能为空".into()));
    }
    template::validate_template(&target, input.kind).map_err(AppError::Validation)?;

    Ok(QuicklinkInput {
        keyword,
        title,
        subtitle,
        icon: input.icon.clone(),
        kind: input.kind,
        target,
    })
}

pub fn create(conn: &Connection, input: &QuicklinkInput) -> Result<Quicklink, AppError> {
    let cleaned = validate_input(input)?;
    if quicklinks_repo::find_by_keyword(conn, &cleaned.keyword)?.is_some() {
        return Err(AppError::Validation(format!(
            "关键词已被占用：{}",
            cleaned.keyword
        )));
    }
    let now = now_ms();
    let quicklink = Quicklink {
        id: Uuid::new_v4().to_string(),
        keyword: cleaned.keyword,
        title: cleaned.title,
        subtitle: cleaned.subtitle,
        icon: cleaned.icon,
        kind: cleaned.kind,
        target: cleaned.target,
        is_fallback: false,
        sort_order: quicklinks_repo::max_sort_order(conn)? + 1,
        use_count: 0,
        last_used_at: None,
        created_at: now,
        updated_at: now,
    };
    quicklinks_repo::insert(conn, &quicklink)?;
    Ok(quicklink)
}

pub fn update(
    conn: &Connection,
    id: &str,
    input: &QuicklinkInput,
) -> Result<Quicklink, AppError> {
    let Some(existing) = quicklinks_repo::get(conn, id)? else {
        return Err(AppError::NotFound("Quicklink 不存在".into()));
    };
    let cleaned = validate_input(input)?;
    if let Some(other) = quicklinks_repo::find_by_keyword(conn, &cleaned.keyword)? {
        if other.id != id {
            return Err(AppError::Validation(format!(
                "关键词已被占用：{}",
                cleaned.keyword
            )));
        }
    }
    let quicklink = Quicklink {
        id: existing.id,
        keyword: cleaned.keyword,
        title: cleaned.title,
        subtitle: cleaned.subtitle,
        icon: cleaned.icon,
        kind: cleaned.kind,
        target: cleaned.target,
        is_fallback: existing.is_fallback,
        sort_order: existing.sort_order,
        use_count: existing.use_count,
        last_used_at: existing.last_used_at,
        created_at: existing.created_at,
        updated_at: now_ms(),
    };
    quicklinks_repo::update(conn, &quicklink)?;
    Ok(quicklink)
}

pub fn delete(conn: &Connection, id: &str) -> Result<(), AppError> {
    if quicklinks_repo::delete(conn, id)? {
        Ok(())
    } else {
        Err(AppError::NotFound("Quicklink 不存在".into()))
    }
}

pub fn mark_used(conn: &Connection, id: &str) -> Result<(), AppError> {
    quicklinks_repo::bump_usage(conn, id, now_ms())
}

pub fn ensure_seeded(conn: &Connection) -> Result<(), AppError> {
    if settings_repo::get(conn, SEED_KEY)?.is_some() {
        return Ok(());
    }
    if quicklinks_repo::count(conn)? == 0 {
        let now = now_ms();
        let seeds: [(&str, &str, QuicklinkKind, &str); 5] = [
            (
                "gh",
                "GitHub 搜索",
                QuicklinkKind::Search,
                "https://github.com/search?q={query}",
            ),
            (
                "g",
                "Google 搜索",
                QuicklinkKind::Search,
                "https://www.google.com/search?q={query}",
            ),
            (
                "bd",
                "百度搜索",
                QuicklinkKind::Search,
                "https://www.baidu.com/s?wd={query}",
            ),
            (
                "mdn",
                "MDN 搜索",
                QuicklinkKind::Search,
                "https://developer.mozilla.org/zh-CN/search?q={query}",
            ),
            (
                "ghu",
                "打开 GitHub",
                QuicklinkKind::Link,
                "https://github.com",
            ),
        ];
        for (index, (keyword, title, kind, target)) in seeds.into_iter().enumerate() {
            let quicklink = Quicklink {
                id: Uuid::new_v4().to_string(),
                keyword: keyword.to_string(),
                title: title.to_string(),
                subtitle: None,
                icon: None,
                kind,
                target: target.to_string(),
                is_fallback: false,
                sort_order: index as i64,
                use_count: 0,
                last_used_at: None,
                created_at: now,
                updated_at: now,
            };
            quicklinks_repo::insert(conn, &quicklink)?;
        }
    }
    settings_repo::set(conn, SEED_KEY, "1")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::db::open_in_memory;

    fn input(keyword: &str, title: &str, kind: QuicklinkKind, target: &str) -> QuicklinkInput {
        QuicklinkInput {
            keyword: keyword.into(),
            title: title.into(),
            subtitle: None,
            icon: None,
            kind,
            target: target.into(),
        }
    }

    #[test]
    fn seeds_only_once() {
        let conn = open_in_memory().unwrap();
        ensure_seeded(&conn).unwrap();
        let first = list(&conn).unwrap();
        assert_eq!(first.len(), 5);
        assert!(first.iter().any(|q| q.keyword == "gh"));
        ensure_seeded(&conn).unwrap();
        assert_eq!(list(&conn).unwrap().len(), 5);
    }

    #[test]
    fn create_validates_and_enforces_unique_keyword() {
        let conn = open_in_memory().unwrap();
        let created = create(
            &conn,
            &input("gh", "GitHub", QuicklinkKind::Search, "https://github.com/search?q={query}"),
        )
        .unwrap();
        assert_eq!(created.keyword, "gh");
        assert_eq!(created.sort_order, 0);

        let dup = create(
            &conn,
            &input("gh", "Dup", QuicklinkKind::Search, "https://x.test/?q={query}"),
        );
        assert!(matches!(dup, Err(AppError::Validation(_))));

        let missing = create(&conn, &input("", "No keyword", QuicklinkKind::Link, "https://x.test"));
        assert!(matches!(missing, Err(AppError::Validation(_))));

        let bad_template = create(
            &conn,
            &input("x", "No placeholder", QuicklinkKind::Search, "https://x.test"),
        );
        assert!(matches!(bad_template, Err(AppError::Validation(_))));
    }

    #[test]
    fn update_and_delete_round_trip() {
        let conn = open_in_memory().unwrap();
        let created = create(
            &conn,
            &input("gh", "GitHub", QuicklinkKind::Search, "https://github.com/search?q={query}"),
        )
        .unwrap();
        let updated = update(
            &conn,
            &created.id,
            &input("gh2", "GitHub 2", QuicklinkKind::Link, "https://github.com"),
        )
        .unwrap();
        assert_eq!(updated.keyword, "gh2");
        assert_eq!(updated.kind, QuicklinkKind::Link);
        assert_eq!(updated.created_at, created.created_at);

        delete(&conn, &created.id).unwrap();
        assert!(list(&conn).unwrap().is_empty());
        assert!(matches!(delete(&conn, &created.id), Err(AppError::NotFound(_))));
    }

    #[test]
    fn mark_used_increments_count() {
        let conn = open_in_memory().unwrap();
        let created = create(
            &conn,
            &input("gh", "GitHub", QuicklinkKind::Link, "https://github.com"),
        )
        .unwrap();
        mark_used(&conn, &created.id).unwrap();
        mark_used(&conn, &created.id).unwrap();
        let queried = quicklinks_repo::get(&conn, &created.id).unwrap().unwrap();
        assert_eq!(queried.use_count, 2);
        assert!(queried.last_used_at.is_some());
    }
}
