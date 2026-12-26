use std::collections::HashSet;
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use tauri_plugin_global_shortcut::Shortcut;
use uuid::Uuid;

use crate::error::AppError;
use crate::storage::{quicklinks_repo, settings_repo};

use super::bookmarks::BookmarkImportInput;
use super::model::{Quicklink, QuicklinkInput, QuicklinkKind, SUPPORTED_OPEN_WITH};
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

fn normalize_icon(raw: Option<&str>) -> Result<Option<String>, AppError> {
    let Some(icon) = raw.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    if icon.chars().count() > 2048 {
        return Err(AppError::Validation("图标 URL 不能超过 2048 个字符".into()));
    }
    if icon.chars().any(|ch| ch.is_whitespace() || ch.is_control()) {
        return Err(AppError::Validation("图标不能包含空白或控制字符".into()));
    }
    let lower = icon.to_ascii_lowercase();
    let url_rest = if lower.starts_with("http://") {
        Some(&icon[7..])
    } else if lower.starts_with("https://") {
        Some(&icon[8..])
    } else {
        None
    };
    if let Some(rest) = url_rest {
        let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
        if authority.is_empty() || authority.contains('{') || authority.contains('}') {
            return Err(AppError::Validation("图标 URL 格式无效".into()));
        }
        return Ok(Some(icon.to_string()));
    }
    if icon.contains(':') || icon.starts_with("//") {
        return Err(AppError::Validation(
            "图标 URL 仅支持 http:// 或 https://".into(),
        ));
    }
    Ok(Some(icon.to_string()))
}

pub fn validate_input(input: &QuicklinkInput) -> Result<QuicklinkInput, AppError> {
    let alias = input
        .alias
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    let title = input.title.trim().to_string();
    let target = input.target.trim().to_string();
    let subtitle = input
        .subtitle
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let icon = normalize_icon(input.icon.as_deref())?;
    let hotkey = input
        .hotkey
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    if let Some(value) = &hotkey {
        if value.parse::<Shortcut>().is_err() {
            return Err(AppError::Validation(format!("无法识别的热键组合：{value}")));
        }
    }
    let raw_open_with = input
        .open_with
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty() && *value != "default")
        .map(str::to_string);
    let open_with = if matches!(input.kind, QuicklinkKind::Search | QuicklinkKind::Link) {
        raw_open_with
    } else {
        None
    };
    if let Some(value) = &open_with {
        if !SUPPORTED_OPEN_WITH.contains(&value.as_str()) {
            return Err(AppError::Validation(format!("不支持的打开方式：{value}")));
        }
    }

    if let Some(value) = &alias {
        if value.chars().count() > 32 {
            return Err(AppError::Validation("别名不能超过 32 个字符".into()));
        }
    }
    if title.is_empty() {
        return Err(AppError::Validation("名称不能为空".into()));
    }
    if target.is_empty() {
        return Err(AppError::Validation("目标不能为空".into()));
    }
    template::validate_template(&target, input.kind).map_err(AppError::Validation)?;

    Ok(QuicklinkInput {
        alias,
        title,
        subtitle,
        icon,
        hotkey,
        kind: input.kind,
        target,
        open_with,
    })
}

pub fn create(conn: &Connection, input: &QuicklinkInput) -> Result<Quicklink, AppError> {
    let cleaned = validate_input(input)?;
    if let Some(hotkey) = &cleaned.hotkey {
        if quicklinks_repo::find_by_hotkey(conn, hotkey)?.is_some() {
            return Err(AppError::Validation(format!(
                "热键已被其他 Quicklink 使用：{hotkey}"
            )));
        }
    }
    let now = now_ms();
    let quicklink = Quicklink {
        id: Uuid::new_v4().to_string(),
        alias: cleaned.alias,
        title: cleaned.title,
        subtitle: cleaned.subtitle,
        icon: cleaned.icon,
        kind: cleaned.kind,
        target: cleaned.target,
        open_with: cleaned.open_with,
        is_fallback: false,
        sort_order: quicklinks_repo::max_sort_order(conn)? + 1,
        use_count: 0,
        last_used_at: None,
        hotkey: cleaned.hotkey,
        created_at: now,
        updated_at: now,
    };
    quicklinks_repo::insert(conn, &quicklink)?;
    Ok(quicklink)
}

pub fn update(conn: &Connection, id: &str, input: &QuicklinkInput) -> Result<Quicklink, AppError> {
    let Some(existing) = quicklinks_repo::get(conn, id)? else {
        return Err(AppError::NotFound("Quicklink 不存在".into()));
    };
    let cleaned = validate_input(input)?;
    if let Some(hotkey) = &cleaned.hotkey {
        if let Some(other) = quicklinks_repo::find_by_hotkey(conn, hotkey)? {
            if other.id != id {
                return Err(AppError::Validation(format!(
                    "热键已被其他 Quicklink 使用：{hotkey}"
                )));
            }
        }
    }
    let quicklink = Quicklink {
        id: existing.id,
        alias: cleaned.alias,
        title: cleaned.title,
        subtitle: cleaned.subtitle,
        icon: cleaned.icon,
        kind: cleaned.kind,
        target: cleaned.target,
        open_with: cleaned.open_with,
        is_fallback: existing.is_fallback,
        sort_order: existing.sort_order,
        use_count: existing.use_count,
        last_used_at: existing.last_used_at,
        hotkey: cleaned.hotkey,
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

/// 上移/下移调整排序（delta = -1 上移，+1 下移），返回最新列表。
pub fn move_item(conn: &Connection, id: &str, delta: i64) -> Result<Vec<Quicklink>, AppError> {
    let mut items = quicklinks_repo::list(conn)?;
    let Some(position) = items.iter().position(|item| item.id == id) else {
        return Err(AppError::NotFound("Quicklink 不存在".into()));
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
            quicklinks_repo::set_sort_order(conn, &item.id, order)?;
        }
    }
    quicklinks_repo::list(conn)
}

/// 设置/取消兜底搜索（仅搜索类型可设为兜底；可同时设置多个，按快捷链接顺序依次展示）。
pub fn set_fallback(
    conn: &Connection,
    id: &str,
    fallback: bool,
) -> Result<Vec<Quicklink>, AppError> {
    let Some(existing) = quicklinks_repo::get(conn, id)? else {
        return Err(AppError::NotFound("Quicklink 不存在".into()));
    };
    if fallback && existing.kind != QuicklinkKind::Search {
        return Err(AppError::Validation("只有搜索类型可以设为兜底搜索".into()));
    }
    quicklinks_repo::set_fallback_flag(conn, id, fallback)?;
    quicklinks_repo::list(conn)
}

/// 重置使用统计（id 为 None 时重置全部）。
pub fn reset_usage(conn: &Connection, id: Option<&str>) -> Result<Vec<Quicklink>, AppError> {
    quicklinks_repo::reset_usage(conn, id)?;
    quicklinks_repo::list(conn)
}

pub fn clear_all(conn: &Connection) -> Result<usize, AppError> {
    Ok(conn.execute("DELETE FROM quicklinks", [])?)
}

pub fn mark_used(conn: &Connection, id: &str) -> Result<(), AppError> {
    quicklinks_repo::bump_usage(conn, id, now_ms())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct QuicklinkExportPayload {
    version: u32,
    quicklinks: Vec<QuicklinkInput>,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct QuicklinkImportReport {
    pub imported: usize,
    pub skipped: usize,
    pub errors: Vec<String>,
}

pub fn export_json(conn: &Connection) -> Result<String, AppError> {
    let items = quicklinks_repo::list(conn)?;
    let payload = QuicklinkExportPayload {
        version: 1,
        quicklinks: items
            .into_iter()
            .map(|q| QuicklinkInput {
                alias: q.alias,
                title: q.title,
                subtitle: q.subtitle,
                icon: q.icon,
                hotkey: q.hotkey,
                kind: q.kind,
                target: q.target,
                open_with: q.open_with,
            })
            .collect(),
    };
    serde_json::to_string_pretty(&payload)
        .map_err(|e| AppError::Internal(format!("导出序列化失败：{e}")))
}

fn same_quicklink(existing: &Quicklink, input: &QuicklinkInput) -> bool {
    existing.alias == input.alias
        && existing.title == input.title
        && existing.subtitle == input.subtitle
        && existing.icon == input.icon
        && existing.hotkey == input.hotkey
        && existing.kind == input.kind
        && existing.target == input.target
        && existing.open_with == input.open_with
}

pub fn import_json(conn: &Connection, json: &str) -> Result<QuicklinkImportReport, AppError> {
    let payload: QuicklinkExportPayload = serde_json::from_str(json)
        .map_err(|e| AppError::Validation(format!("导入文件不是合法的 JSON：{e}")))?;
    if payload.version != 1 {
        return Err(AppError::Validation(format!(
            "不支持的导出版本：{}",
            payload.version
        )));
    }
    let mut report = QuicklinkImportReport {
        imported: 0,
        skipped: 0,
        errors: Vec::new(),
    };
    for input in payload.quicklinks {
        let alias = input
            .alias
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string);
        let label = alias
            .clone()
            .unwrap_or_else(|| input.title.trim().to_string());
        let cleaned = match validate_input(&input) {
            Ok(value) => value,
            Err(err) => {
                report.skipped += 1;
                report.errors.push(format!("{label}：{err}"));
                continue;
            }
        };
        if quicklinks_repo::list(conn)?
            .iter()
            .any(|existing| same_quicklink(existing, &cleaned))
        {
            report.skipped += 1;
            continue;
        }
        match create(conn, &cleaned) {
            Ok(_) => report.imported += 1,
            Err(err) => {
                report.skipped += 1;
                report.errors.push(format!("{label}：{err}"));
            }
        }
    }
    Ok(report)
}

pub fn import_bookmarks(
    conn: &Connection,
    bookmarks: &[BookmarkImportInput],
    open_with: Option<&str>,
) -> Result<QuicklinkImportReport, AppError> {
    let open_with = open_with
        .filter(|value| SUPPORTED_OPEN_WITH.contains(value))
        .map(str::to_string);
    let mut existing_targets: HashSet<String> = quicklinks_repo::list(conn)?
        .into_iter()
        .map(|item| item.target.trim().to_string())
        .collect();
    let mut report = QuicklinkImportReport {
        imported: 0,
        skipped: 0,
        errors: Vec::new(),
    };
    for bookmark in bookmarks {
        let url = bookmark.url.trim();
        let title = bookmark.title.trim();
        let label = if title.is_empty() { url } else { title };
        let input = QuicklinkInput {
            alias: None,
            title: if title.is_empty() {
                url.to_string()
            } else {
                title.to_string()
            },
            subtitle: None,
            icon: None,
            hotkey: None,
            kind: QuicklinkKind::Link,
            target: url.to_string(),
            open_with: open_with.clone(),
        };
        let cleaned = match validate_input(&input) {
            Ok(value) => value,
            Err(err) => {
                report.skipped += 1;
                report.errors.push(format!("{label}：{err}"));
                continue;
            }
        };
        if existing_targets.contains(&cleaned.target) {
            report.skipped += 1;
            continue;
        }
        match create(conn, &cleaned) {
            Ok(_) => {
                existing_targets.insert(cleaned.target.clone());
                report.imported += 1;
            }
            Err(err) => {
                report.skipped += 1;
                report.errors.push(format!("{label}：{err}"));
            }
        }
    }
    Ok(report)
}

pub fn ensure_seeded(conn: &Connection) -> Result<(), AppError> {
    if settings_repo::get(conn, SEED_KEY)?.is_some() {
        return Ok(());
    }
    if quicklinks_repo::count(conn)? == 0 {
        let now = now_ms();
        for (index, seed) in crate::quicklink::model::SEED_QUICKLINKS.iter().enumerate() {
            let quicklink = Quicklink {
                id: seed.id.to_string(),
                alias: Some(seed.alias.to_string()),
                title: seed.title.to_string(),
                subtitle: None,
                icon: None,
                kind: seed.kind,
                target: seed.target.to_string(),
                open_with: None,
                is_fallback: seed.is_fallback,
                sort_order: index as i64,
                use_count: 0,
                last_used_at: None,
                hotkey: None,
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

    fn input(alias: &str, title: &str, kind: QuicklinkKind, target: &str) -> QuicklinkInput {
        QuicklinkInput {
            alias: if alias.is_empty() {
                None
            } else {
                Some(alias.into())
            },
            title: title.into(),
            subtitle: None,
            icon: None,
            hotkey: None,
            kind,
            target: target.into(),
            open_with: None,
        }
    }

    #[test]
    fn seeds_only_once() {
        let conn = open_in_memory().unwrap();
        ensure_seeded(&conn).unwrap();
        let first = list(&conn).unwrap();
        assert_eq!(first.len(), 6);
        assert!(first.iter().any(|q| q.alias.as_deref() == Some("gh")));
        let fallback_ids: Vec<&str> = first
            .iter()
            .filter(|q| q.is_fallback)
            .map(|q| q.id.as_str())
            .collect();
        assert_eq!(fallback_ids, vec!["seed:g", "seed:bing", "seed:bd"]);
        ensure_seeded(&conn).unwrap();
        assert_eq!(list(&conn).unwrap().len(), 6);
    }

    #[test]
    fn create_allows_duplicate_alias_and_validates_input() {
        let conn = open_in_memory().unwrap();
        let created = create(
            &conn,
            &input(
                "gh",
                "GitHub",
                QuicklinkKind::Search,
                "https://github.com/search?q={query}",
            ),
        )
        .unwrap();
        assert_eq!(created.alias.as_deref(), Some("gh"));
        assert_eq!(created.sort_order, 0);

        let dup = create(
            &conn,
            &input(
                "gh",
                "Dup",
                QuicklinkKind::Search,
                "https://x.test/?q={query}",
            ),
        )
        .unwrap();
        assert_eq!(dup.alias.as_deref(), Some("gh"));

        // 允许空格：两端空白被裁剪，内部空格保留
        let spaced = create(
            &conn,
            &input(
                "  my docs  ",
                "文档搜索",
                QuicklinkKind::Search,
                "https://docs.test/?q={query}",
            ),
        )
        .unwrap();
        assert_eq!(spaced.alias.as_deref(), Some("my docs"));

        let too_long = create(
            &conn,
            &input(
                &"a".repeat(33),
                "Too long",
                QuicklinkKind::Link,
                "https://long.test",
            ),
        );
        assert!(matches!(too_long, Err(AppError::Validation(_))));
        assert_eq!(
            list(&conn)
                .unwrap()
                .iter()
                .filter(|q| q.alias.as_deref() == Some("gh"))
                .count(),
            2
        );

        // 别名非必填：空别名可创建多条，且不冲突
        let no_alias_a = create(
            &conn,
            &input("", "无别名 A", QuicklinkKind::Link, "https://a.test"),
        )
        .unwrap();
        assert!(no_alias_a.alias.is_none());
        let no_alias_b = create(
            &conn,
            &input("", "无别名 B", QuicklinkKind::Link, "https://b.test"),
        )
        .unwrap();
        assert!(no_alias_b.alias.is_none());

        let bad_template = create(
            &conn,
            &input(
                "x",
                "No placeholder",
                QuicklinkKind::Search,
                "https://x.test",
            ),
        );
        assert!(matches!(bad_template, Err(AppError::Validation(_))));
    }

    #[test]
    fn update_allows_duplicate_alias() {
        let conn = open_in_memory().unwrap();
        create(
            &conn,
            &input(
                "gh",
                "GitHub",
                QuicklinkKind::Search,
                "https://github.com/search?q={query}",
            ),
        )
        .unwrap();
        let other = create(
            &conn,
            &input(
                "other",
                "Other",
                QuicklinkKind::Search,
                "https://other.test/?q={query}",
            ),
        )
        .unwrap();
        let updated = update(
            &conn,
            &other.id,
            &input(
                "gh",
                "Other",
                QuicklinkKind::Search,
                "https://other.test/?q={query}",
            ),
        )
        .unwrap();
        assert_eq!(updated.alias.as_deref(), Some("gh"));
        assert_eq!(
            list(&conn)
                .unwrap()
                .iter()
                .filter(|q| q.alias.as_deref() == Some("gh"))
                .count(),
            2
        );
    }

    #[test]
    fn update_and_delete_round_trip() {
        let conn = open_in_memory().unwrap();
        let created = create(
            &conn,
            &input(
                "gh",
                "GitHub",
                QuicklinkKind::Search,
                "https://github.com/search?q={query}",
            ),
        )
        .unwrap();
        let updated = update(
            &conn,
            &created.id,
            &input("gh2", "GitHub 2", QuicklinkKind::Link, "https://github.com"),
        )
        .unwrap();
        assert_eq!(updated.alias.as_deref(), Some("gh2"));
        assert_eq!(updated.kind, QuicklinkKind::Link);
        assert_eq!(updated.created_at, created.created_at);

        delete(&conn, &created.id).unwrap();
        assert!(list(&conn).unwrap().is_empty());
        assert!(matches!(
            delete(&conn, &created.id),
            Err(AppError::NotFound(_))
        ));
    }

    #[test]
    fn export_import_round_trip_skips_duplicates_and_invalid() {
        let conn = open_in_memory().unwrap();
        create(
            &conn,
            &input(
                "gh",
                "GitHub 搜索",
                QuicklinkKind::Search,
                "https://github.com/search?q={query}",
            ),
        )
        .unwrap();
        let exported = export_json(&conn).unwrap();
        assert!(exported.contains("\"version\": 1"));
        assert!(exported.contains("\"alias\": \"gh\""));

        // 导入到空库：全部成功
        let conn2 = open_in_memory().unwrap();
        let report = import_json(&conn2, &exported).unwrap();
        assert_eq!(report.imported, 1);
        assert_eq!(report.skipped, 0);
        assert!(report.errors.is_empty());
        assert_eq!(list(&conn2).unwrap().len(), 1);

        // 再导入同内容：跳过完全重复项
        let again = import_json(&conn2, &exported).unwrap();
        assert_eq!(again.imported, 0);
        assert_eq!(again.skipped, 1);
        assert!(again.errors.is_empty());
        assert_eq!(list(&conn2).unwrap().len(), 1);

        // 非法 JSON / 版本不支持
        assert!(import_json(&conn2, "not json").is_err());
        assert!(import_json(&conn2, "{\"version\": 2, \"quicklinks\": []}").is_err());
    }

    #[test]
    fn import_allows_same_alias_with_different_content() {
        let conn = open_in_memory().unwrap();
        let json = r#"{
          "version": 1,
          "quicklinks": [
            {"alias": "guan", "title": "A", "kind": "search", "target": "https://a.test/?q={query}"},
            {"alias": "guan", "title": "B", "kind": "search", "target": "https://b.test/?q={query}"}
          ]
        }"#;
        let report = import_json(&conn, json).unwrap();
        assert_eq!(report.imported, 2);
        assert_eq!(report.skipped, 0);
        assert!(report.errors.is_empty());
        let items = list(&conn).unwrap();
        assert_eq!(items.len(), 2);
        assert!(items.iter().all(|q| q.alias.as_deref() == Some("guan")));
    }

    #[test]
    fn import_accepts_legacy_keyword_and_optional_alias() {
        let conn = open_in_memory().unwrap();
        let json = r#"{
          "version": 1,
          "quicklinks": [
            {"keyword": "ok", "title": "OK", "kind": "link", "target": "https://ok.test"},
            {"keyword": "", "title": "No alias", "kind": "link", "target": "https://x.test"},
            {"alias": "bad", "title": "Bad target", "kind": "search", "target": "https://x.test"}
          ]
        }"#;
        let report = import_json(&conn, json).unwrap();
        assert_eq!(report.imported, 2);
        assert_eq!(report.skipped, 1);
        assert_eq!(report.errors.len(), 1);
        let items = list(&conn).unwrap();
        assert!(items.iter().any(|q| q.alias.as_deref() == Some("ok")));
        assert!(items
            .iter()
            .any(|q| q.alias.is_none() && q.title == "No alias"));
    }

    #[test]
    fn import_bookmarks_creates_links_and_skips_existing_and_duplicates() {
        let conn = open_in_memory().unwrap();
        create(
            &conn,
            &input("", "Existing", QuicklinkKind::Link, "https://existing.test"),
        )
        .unwrap();
        let bookmarks = vec![
            BookmarkImportInput {
                title: "Docs".into(),
                url: "https://docs.rs/".into(),
            },
            BookmarkImportInput {
                title: "".into(),
                url: "https://notitle.test".into(),
            },
            BookmarkImportInput {
                title: "Exists".into(),
                url: "https://existing.test".into(),
            },
            BookmarkImportInput {
                title: "Dup".into(),
                url: "https://docs.rs/".into(),
            },
            BookmarkImportInput {
                title: "Bad".into(),
                url: "https://bad.test/{foo}".into(),
            },
        ];
        let report = import_bookmarks(&conn, &bookmarks, Some("edge")).unwrap();
        assert_eq!(report.imported, 2);
        assert_eq!(report.skipped, 3);
        assert_eq!(report.errors.len(), 1);
        let items = list(&conn).unwrap();
        assert_eq!(items.len(), 3);
        let docs = items.iter().find(|q| q.title == "Docs").unwrap();
        assert_eq!(docs.kind, QuicklinkKind::Link);
        assert!(docs.alias.is_none());
        assert_eq!(docs.target, "https://docs.rs/");
        assert_eq!(docs.open_with.as_deref(), Some("edge"));
        assert!(items
            .iter()
            .any(|q| q.title == "https://notitle.test" && q.target == "https://notitle.test"));
    }

    #[test]
    fn clear_all_removes_every_quicklink_without_reseeding() {
        let conn = open_in_memory().unwrap();
        ensure_seeded(&conn).unwrap();
        assert_eq!(clear_all(&conn).unwrap(), 6);
        assert!(list(&conn).unwrap().is_empty());
        ensure_seeded(&conn).unwrap();
        assert!(
            list(&conn).unwrap().is_empty(),
            "seeded flag prevents re-seeding"
        );
    }

    #[test]
    fn move_item_reorders_and_clamps_at_edges() {
        let conn = open_in_memory().unwrap();
        let a = create(
            &conn,
            &input("a", "A", QuicklinkKind::Link, "https://a.test"),
        )
        .unwrap();
        let b = create(
            &conn,
            &input("b", "B", QuicklinkKind::Link, "https://b.test"),
        )
        .unwrap();
        let c = create(
            &conn,
            &input("c", "C", QuicklinkKind::Link, "https://c.test"),
        )
        .unwrap();
        let moved = move_item(&conn, &b.id, 1).unwrap();
        assert_eq!(
            moved
                .iter()
                .map(|q| q.alias.clone().unwrap_or_default())
                .collect::<Vec<_>>(),
            vec!["a", "c", "b"]
        );
        let moved_up = move_item(&conn, &b.id, -1).unwrap();
        assert_eq!(
            moved_up
                .iter()
                .map(|q| q.alias.clone().unwrap_or_default())
                .collect::<Vec<_>>(),
            vec!["a", "b", "c"]
        );
        // 顶部继续上移不变
        let clamped = move_item(&conn, &a.id, -1).unwrap();
        assert_eq!(clamped[0].id, a.id);
        assert!(matches!(
            move_item(&conn, "missing", 1),
            Err(AppError::NotFound(_))
        ));
        assert_eq!(c.alias.as_deref(), Some("c"));
    }

    #[test]
    fn fallback_allows_multiple_and_is_search_only() {
        let conn = open_in_memory().unwrap();
        let search_a = create(
            &conn,
            &input(
                "sa",
                "搜索 A",
                QuicklinkKind::Search,
                "https://a.test/?q={query}",
            ),
        )
        .unwrap();
        let search_b = create(
            &conn,
            &input(
                "sb",
                "搜索 B",
                QuicklinkKind::Search,
                "https://b.test/?q={query}",
            ),
        )
        .unwrap();
        let link = create(
            &conn,
            &input("ln", "链接", QuicklinkKind::Link, "https://c.test"),
        )
        .unwrap();
        assert!(matches!(
            set_fallback(&conn, &link.id, true),
            Err(AppError::Validation(_))
        ));

        let list = set_fallback(&conn, &search_a.id, true).unwrap();
        assert_eq!(list.iter().filter(|q| q.is_fallback).count(), 1);
        assert!(
            list.iter()
                .find(|q| q.id == search_a.id)
                .unwrap()
                .is_fallback
        );
        // 可同时设置多个兜底搜索（顺序保持快捷链接排序）
        let list = set_fallback(&conn, &search_b.id, true).unwrap();
        assert_eq!(list.iter().filter(|q| q.is_fallback).count(), 2);
        assert!(
            list.iter()
                .find(|q| q.id == search_a.id)
                .unwrap()
                .is_fallback
        );
        assert!(
            list.iter()
                .find(|q| q.id == search_b.id)
                .unwrap()
                .is_fallback
        );
        let list = set_fallback(&conn, &search_b.id, false).unwrap();
        assert_eq!(list.iter().filter(|q| q.is_fallback).count(), 1);
        assert!(
            list.iter()
                .find(|q| q.id == search_a.id)
                .unwrap()
                .is_fallback
        );
        assert!(
            !list
                .iter()
                .find(|q| q.id == search_b.id)
                .unwrap()
                .is_fallback
        );
        let list = set_fallback(&conn, &search_a.id, false).unwrap();
        assert_eq!(list.iter().filter(|q| q.is_fallback).count(), 0);
    }

    #[test]
    fn reset_usage_clears_counts_and_timestamps() {
        let conn = open_in_memory().unwrap();
        let a = create(
            &conn,
            &input("a", "A", QuicklinkKind::Link, "https://a.test"),
        )
        .unwrap();
        let b = create(
            &conn,
            &input("b", "B", QuicklinkKind::Link, "https://b.test"),
        )
        .unwrap();
        mark_used(&conn, &a.id).unwrap();
        mark_used(&conn, &b.id).unwrap();
        let list = reset_usage(&conn, Some(&a.id)).unwrap();
        assert_eq!(list.iter().find(|q| q.id == a.id).unwrap().use_count, 0);
        assert_eq!(list.iter().find(|q| q.id == b.id).unwrap().use_count, 1);
        let list = reset_usage(&conn, None).unwrap();
        assert!(list
            .iter()
            .all(|q| q.use_count == 0 && q.last_used_at.is_none()));
    }

    #[test]
    fn hotkey_validation_and_uniqueness() {
        let conn = open_in_memory().unwrap();
        let mut first = input("a", "A", QuicklinkKind::Link, "https://a.test");
        first.hotkey = Some("Alt+Shift+Digit1".into());
        let created = create(&conn, &first).unwrap();
        assert_eq!(created.hotkey.as_deref(), Some("Alt+Shift+Digit1"));

        let mut dup_input = input("b", "B", QuicklinkKind::Link, "https://b.test");
        dup_input.hotkey = Some("Alt+Shift+Digit1".into());
        let dup = create(&conn, &dup_input);
        assert!(
            matches!(dup, Err(AppError::Validation(_))),
            "duplicate hotkey rejected"
        );

        let mut bad = input("c", "C", QuicklinkKind::Link, "https://c.test");
        bad.hotkey = Some("NotAKey".into());
        assert!(matches!(create(&conn, &bad), Err(AppError::Validation(_))));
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

    #[test]
    fn icon_accepts_preset_or_http_url_and_rejects_invalid_urls() {
        let conn = open_in_memory().unwrap();
        let mut url_input = input(
            "hua",
            "内网站点",
            QuicklinkKind::Link,
            "https://10.128.1.36/",
        );
        url_input.icon = Some("  https://cdn.example.com/icon.png  ".into());
        let created = create(&conn, &url_input).unwrap();
        assert_eq!(
            created.icon.as_deref(),
            Some("https://cdn.example.com/icon.png")
        );

        let mut preset_input = input("preset", "预设图标", QuicklinkKind::Link, "https://a.test");
        preset_input.icon = Some("bolt".into());
        assert_eq!(
            create(&conn, &preset_input).unwrap().icon.as_deref(),
            Some("bolt")
        );

        for bad_icon in [
            "javascript:alert(1)",
            "ftp://example.com/icon.png",
            "data:image/png;base64,iVBORw0KGgo=",
            "https://",
            "https://example.com/a b.png",
        ] {
            let mut invalid = input("bad", "无效图标", QuicklinkKind::Link, "https://bad.test");
            invalid.icon = Some(bad_icon.into());
            assert!(
                matches!(create(&conn, &invalid), Err(AppError::Validation(_))),
                "icon should be rejected: {bad_icon}"
            );
        }
    }

    #[test]
    fn open_with_is_validated_and_kept_only_for_url_kinds() {
        let conn = open_in_memory().unwrap();
        let mut url_input = input("gh", "GitHub", QuicklinkKind::Link, "https://github.com");
        url_input.open_with = Some("edge".into());
        let created = create(&conn, &url_input).unwrap();
        assert_eq!(created.open_with.as_deref(), Some("edge"));
        let stored = quicklinks_repo::get(&conn, &created.id).unwrap().unwrap();
        assert_eq!(stored.open_with.as_deref(), Some("edge"));

        let mut bad = input("x", "Bad", QuicklinkKind::Link, "https://x.test");
        bad.open_with = Some("netscape".into());
        assert!(matches!(create(&conn, &bad), Err(AppError::Validation(_))));

        let mut app_input = input("code", "VS Code", QuicklinkKind::App, "/usr/bin/code");
        app_input.open_with = Some("edge".into());
        let app = create(&conn, &app_input).unwrap();
        assert_eq!(app.open_with, None);
    }
}
