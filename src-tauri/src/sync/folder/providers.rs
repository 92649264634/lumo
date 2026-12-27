//! 文件夹同步的同步类别提供器：把 Lumo 的本地数据（Quicklink、自定义主题、文本片段）
//! 导出为通用 FolderItem，并在合并后把远端胜出的记录应用回 SQLite。

use rusqlite::Connection;
use serde::{Deserialize, Serialize};

use crate::error::AppError;
use crate::quicklink::model::{Quicklink, QuicklinkInput};
use crate::quicklink::service as quicklink_service;
use crate::snippet::model::{Snippet, SnippetInput};
use crate::snippet::service as snippet_service;
use crate::storage::{quicklinks_repo, snippets_repo, themes_repo};
use crate::sync::folder::types::{FolderApplyRecord, FolderItem};
use crate::theme::model::{ThemeBase, ThemeDefinition, ThemeMaterial, ThemeTokens};
use crate::theme::resolve as theme_resolve;

pub const CATEGORY_QUICKLINKS: &str = "quicklinks";
pub const CATEGORY_THEMES: &str = "themes";
pub const CATEGORY_SNIPPETS: &str = "snippets";
pub const DEFAULT_CATEGORIES: [&str; 3] = [CATEGORY_QUICKLINKS, CATEGORY_THEMES, CATEGORY_SNIPPETS];

pub fn is_valid_category(id: &str) -> bool {
    matches!(
        id,
        CATEGORY_QUICKLINKS | CATEGORY_THEMES | CATEGORY_SNIPPETS
    )
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct QuicklinkContent {
    /// 兼容旧快照与旧版本：序列化仍写 keyword 字段，空字符串表示未设置别名
    #[serde(default, alias = "alias")]
    keyword: String,
    title: String,
    #[serde(default)]
    subtitle: Option<String>,
    #[serde(default)]
    icon: Option<String>,
    kind: crate::quicklink::model::QuicklinkKind,
    target: String,
    #[serde(default)]
    open_with: Option<String>,
    #[serde(default)]
    is_fallback: bool,
    #[serde(default)]
    sort_order: i64,
    #[serde(default)]
    hotkey: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ThemeContent {
    name: String,
    base: ThemeBase,
    material: ThemeMaterial,
    tokens: ThemeTokens,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SnippetContent {
    title: String,
    #[serde(default)]
    keyword: Option<String>,
    content: String,
    #[serde(default)]
    sort_order: i64,
}

pub fn export_items(conn: &Connection, category: &str) -> Result<Vec<FolderItem>, AppError> {
    match category {
        CATEGORY_QUICKLINKS => {
            let items = quicklinks_repo::list(conn)?;
            let mut out = Vec::with_capacity(items.len());
            for quicklink in items {
                let content = QuicklinkContent {
                    keyword: quicklink.alias.unwrap_or_default(),
                    title: quicklink.title,
                    subtitle: quicklink.subtitle,
                    icon: quicklink.icon,
                    kind: quicklink.kind,
                    target: quicklink.target,
                    open_with: quicklink.open_with,
                    is_fallback: quicklink.is_fallback,
                    sort_order: quicklink.sort_order,
                    hotkey: quicklink.hotkey,
                };
                let json = serde_json::to_string(&content)
                    .map_err(|e| AppError::Internal(format!("导出序列化失败：{e}")))?;
                out.push(FolderItem {
                    category_id: category.to_string(),
                    item_id: quicklink.id,
                    content: json,
                });
            }
            Ok(out)
        }
        CATEGORY_THEMES => {
            let themes = themes_repo::list(conn)?;
            let mut out = Vec::with_capacity(themes.len());
            for theme in themes {
                let content = ThemeContent {
                    name: theme.name,
                    base: theme.base,
                    material: theme.material,
                    tokens: theme.tokens,
                };
                let json = serde_json::to_string(&content)
                    .map_err(|e| AppError::Internal(format!("导出序列化失败：{e}")))?;
                out.push(FolderItem {
                    category_id: category.to_string(),
                    item_id: theme.id,
                    content: json,
                });
            }
            Ok(out)
        }
        CATEGORY_SNIPPETS => {
            let snippets = snippets_repo::list(conn)?;
            let mut out = Vec::with_capacity(snippets.len());
            for snippet in snippets {
                let content = SnippetContent {
                    title: snippet.title,
                    keyword: snippet.keyword,
                    content: snippet.content,
                    sort_order: snippet.sort_order,
                };
                let json = serde_json::to_string(&content)
                    .map_err(|e| AppError::Internal(format!("导出序列化失败：{e}")))?;
                out.push(FolderItem {
                    category_id: category.to_string(),
                    item_id: snippet.id,
                    content: json,
                });
            }
            Ok(out)
        }
        other => Err(AppError::Validation(format!("未知的同步类别：{other}"))),
    }
}

pub fn apply_records(
    conn: &Connection,
    records: &[FolderApplyRecord],
    now_ms: i64,
) -> Result<Vec<String>, AppError> {
    let mut warnings = Vec::new();
    for record in records {
        match record.category_id.as_str() {
            CATEGORY_QUICKLINKS => apply_quicklink(conn, record, now_ms, &mut warnings)?,
            CATEGORY_THEMES => apply_theme(conn, record, now_ms, &mut warnings)?,
            CATEGORY_SNIPPETS => apply_snippet(conn, record, now_ms, &mut warnings)?,
            other => warnings.push(format!("跳过未知同步类别的记录：{other}")),
        }
    }
    Ok(warnings)
}

fn apply_quicklink(
    conn: &Connection,
    record: &FolderApplyRecord,
    now_ms: i64,
    warnings: &mut Vec<String>,
) -> Result<(), AppError> {
    if record.deleted {
        let _ = quicklinks_repo::delete(conn, &record.item_id)?;
        return Ok(());
    }
    let Some(content) = record.content.as_deref() else {
        warnings.push(format!("Quicklink {} 缺少内容，已跳过", record.item_id));
        return Ok(());
    };
    let parsed: QuicklinkContent = match serde_json::from_str(content) {
        Ok(value) => value,
        Err(err) => {
            warnings.push(format!("Quicklink {} 内容无法解析：{err}", record.item_id));
            return Ok(());
        }
    };
    let input = QuicklinkInput {
        alias: if parsed.keyword.trim().is_empty() {
            None
        } else {
            Some(parsed.keyword)
        },
        title: parsed.title,
        subtitle: parsed.subtitle,
        icon: parsed.icon,
        hotkey: parsed.hotkey,
        kind: parsed.kind,
        target: parsed.target,
        open_with: parsed.open_with,
    };
    let cleaned = match quicklink_service::validate_input(&input) {
        Ok(value) => value,
        Err(err) => {
            warnings.push(format!("Quicklink {} 校验失败：{err}", record.item_id));
            return Ok(());
        }
    };
    match quicklinks_repo::get(conn, &record.item_id)? {
        Some(existing) => {
            let updated = Quicklink {
                id: existing.id,
                alias: cleaned.alias,
                title: cleaned.title,
                subtitle: cleaned.subtitle,
                icon: cleaned.icon,
                kind: cleaned.kind,
                target: cleaned.target,
                open_with: cleaned.open_with,
                is_fallback: parsed.is_fallback,
                sort_order: parsed.sort_order,
                use_count: existing.use_count,
                last_used_at: existing.last_used_at,
                hotkey: cleaned.hotkey,
                created_at: existing.created_at,
                updated_at: now_ms,
            };
            quicklinks_repo::update(conn, &updated)?;
        }
        None => {
            let created = Quicklink {
                id: record.item_id.clone(),
                alias: cleaned.alias,
                title: cleaned.title,
                subtitle: cleaned.subtitle,
                icon: cleaned.icon,
                kind: cleaned.kind,
                target: cleaned.target,
                open_with: cleaned.open_with,
                is_fallback: parsed.is_fallback,
                sort_order: parsed.sort_order,
                use_count: 0,
                last_used_at: None,
                hotkey: cleaned.hotkey,
                created_at: now_ms,
                updated_at: now_ms,
            };
            quicklinks_repo::insert(conn, &created)?;
        }
    }
    Ok(())
}

fn apply_theme(
    conn: &Connection,
    record: &FolderApplyRecord,
    now_ms: i64,
    warnings: &mut Vec<String>,
) -> Result<(), AppError> {
    if record.deleted {
        let _ = themes_repo::delete(conn, &record.item_id)?;
        return Ok(());
    }
    let Some(content) = record.content.as_deref() else {
        warnings.push(format!("主题 {} 缺少内容，已跳过", record.item_id));
        return Ok(());
    };
    let parsed: ThemeContent = match serde_json::from_str(content) {
        Ok(value) => value,
        Err(err) => {
            warnings.push(format!("主题 {} 内容无法解析：{err}", record.item_id));
            return Ok(());
        }
    };
    let name = parsed.name.trim().to_string();
    if name.is_empty() {
        warnings.push(format!("主题 {} 缺少名称，已跳过", record.item_id));
        return Ok(());
    }
    if let Err(err) = theme_resolve::validate_tokens(&parsed.tokens) {
        warnings.push(format!("主题 {} 校验失败：{err}", record.item_id));
        return Ok(());
    }
    let theme = ThemeDefinition {
        id: record.item_id.clone(),
        name,
        base: parsed.base,
        material: parsed.material,
        tokens: parsed.tokens,
        builtin: false,
    };
    themes_repo::upsert(conn, &theme, now_ms)?;
    Ok(())
}

fn apply_snippet(
    conn: &Connection,
    record: &FolderApplyRecord,
    now_ms: i64,
    warnings: &mut Vec<String>,
) -> Result<(), AppError> {
    if record.deleted {
        let _ = snippets_repo::delete(conn, &record.item_id)?;
        return Ok(());
    }
    let Some(content) = record.content.as_deref() else {
        warnings.push(format!("文本片段 {} 缺少内容，已跳过", record.item_id));
        return Ok(());
    };
    let parsed: SnippetContent = match serde_json::from_str(content) {
        Ok(value) => value,
        Err(err) => {
            warnings.push(format!("文本片段 {} 内容无法解析：{err}", record.item_id));
            return Ok(());
        }
    };
    let input = SnippetInput {
        title: parsed.title,
        keyword: parsed.keyword,
        content: parsed.content,
    };
    let cleaned = match snippet_service::validate_input(&input) {
        Ok(value) => value,
        Err(err) => {
            warnings.push(format!("文本片段 {} 校验失败：{err}", record.item_id));
            return Ok(());
        }
    };
    match snippets_repo::get(conn, &record.item_id)? {
        Some(existing) => {
            let updated = Snippet {
                id: existing.id,
                title: cleaned.title,
                keyword: cleaned.keyword,
                content: cleaned.content,
                sort_order: parsed.sort_order,
                use_count: existing.use_count,
                last_used_at: existing.last_used_at,
                created_at: existing.created_at,
                updated_at: now_ms,
            };
            snippets_repo::update(conn, &updated)?;
        }
        None => {
            let created = Snippet {
                id: record.item_id.clone(),
                title: cleaned.title,
                keyword: cleaned.keyword,
                content: cleaned.content,
                sort_order: parsed.sort_order,
                use_count: 0,
                last_used_at: None,
                created_at: now_ms,
                updated_at: now_ms,
            };
            snippets_repo::insert(conn, &created)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::quicklink::model::{QuicklinkInput, QuicklinkKind};
    use crate::quicklink::service as ql_service;
    use crate::storage::db::open_in_memory;
    use crate::storage::folder_sync_state;
    use crate::sync::folder::merge::compute_hash_hex;
    use crate::sync::folder::types::FolderApplyRecord;
    use crate::theme::model::{ThemeBase, ThemeDefinition, ThemeMaterial};
    use crate::theme::presets;
    use std::collections::BTreeMap;

    fn seed_quicklink(conn: &rusqlite::Connection, alias: &str, title: &str) {
        let input = QuicklinkInput {
            alias: Some(alias.into()),
            title: title.into(),
            subtitle: None,
            icon: None,
            hotkey: None,
            kind: QuicklinkKind::Link,
            target: format!("https://{alias}.test"),
            open_with: None,
        };
        ql_service::create(conn, &input).unwrap();
    }

    fn seed_theme(conn: &rusqlite::Connection, name: &str) {
        let tokens = presets::builtin_themes().remove(0).tokens;
        let theme = ThemeDefinition {
            id: "theme-test-1".into(),
            name: name.into(),
            base: ThemeBase::Dark,
            material: ThemeMaterial::Hud,
            tokens,
            builtin: false,
        };
        themes_repo::upsert(conn, &theme, 1000).unwrap();
    }

    fn seed_snippet(
        conn: &rusqlite::Connection,
        title: &str,
        keyword: Option<&str>,
        content: &str,
    ) -> Snippet {
        snippet_service::create(
            conn,
            &SnippetInput {
                title: title.into(),
                keyword: keyword.map(str::to_string),
                content: content.into(),
            },
        )
        .unwrap()
    }

    #[test]
    fn export_then_apply_round_trips_quicklinks_and_themes() {
        let src = open_in_memory().unwrap();
        seed_quicklink(&src, "gh", "GitHub");
        seed_theme(&src, "我的主题");

        let quick_items = export_items(&src, CATEGORY_QUICKLINKS).unwrap();
        let theme_items = export_items(&src, CATEGORY_THEMES).unwrap();
        assert_eq!(quick_items.len(), 1);
        assert_eq!(theme_items.len(), 1);

        let dst = open_in_memory().unwrap();
        let records: Vec<FolderApplyRecord> = quick_items
            .iter()
            .chain(theme_items.iter())
            .map(|item| FolderApplyRecord {
                category_id: item.category_id.clone(),
                item_id: item.item_id.clone(),
                deleted: false,
                content: Some(item.content.clone()),
            })
            .collect();
        let warnings = apply_records(&dst, &records, 2000).unwrap();
        assert!(warnings.is_empty(), "unexpected warnings: {warnings:?}");

        let quicklinks = quicklinks_repo::list(&dst).unwrap();
        assert_eq!(quicklinks.len(), 1);
        assert_eq!(quicklinks[0].alias.as_deref(), Some("gh"));
        assert_eq!(quicklinks[0].id, quick_items[0].item_id);
        assert_eq!(quicklinks[0].use_count, 0);

        let themes = themes_repo::list(&dst).unwrap();
        assert_eq!(themes.len(), 1);
        assert_eq!(themes[0].name, "我的主题");
        assert_eq!(themes[0].id, theme_items[0].item_id);
    }

    #[test]
    fn apply_allows_duplicate_alias_without_warning() {
        let src = open_in_memory().unwrap();
        seed_quicklink(&src, "gh", "GitHub");
        let items = export_items(&src, CATEGORY_QUICKLINKS).unwrap();

        let dst = open_in_memory().unwrap();
        seed_quicklink(&dst, "gh", "本地已有同别名");
        let record = FolderApplyRecord {
            category_id: CATEGORY_QUICKLINKS.into(),
            item_id: "remote-id-not-in-local".into(),
            deleted: false,
            content: Some(items[0].content.clone()),
        };
        let warnings = apply_records(&dst, &[record], 2000).unwrap();
        assert!(warnings.is_empty(), "unexpected warnings: {warnings:?}");
        let local = quicklinks_repo::list(&dst).unwrap();
        assert_eq!(local.len(), 2);
        assert!(local.iter().any(|q| q.title == "本地已有同别名"));
        assert!(local
            .iter()
            .any(|q| q.id == "remote-id-not-in-local" && q.title == "GitHub"));
    }

    #[test]
    fn apply_delete_removes_items() {
        let src = open_in_memory().unwrap();
        seed_quicklink(&src, "gh", "GitHub");
        seed_theme(&src, "主题");
        let quick_id = export_items(&src, CATEGORY_QUICKLINKS).unwrap()[0]
            .item_id
            .clone();
        let theme_id = export_items(&src, CATEGORY_THEMES).unwrap()[0]
            .item_id
            .clone();

        let records = vec![
            FolderApplyRecord {
                category_id: CATEGORY_QUICKLINKS.into(),
                item_id: quick_id,
                deleted: true,
                content: None,
            },
            FolderApplyRecord {
                category_id: CATEGORY_THEMES.into(),
                item_id: theme_id,
                deleted: true,
                content: None,
            },
        ];
        apply_records(&src, &records, 3000).unwrap();
        assert!(quicklinks_repo::list(&src).unwrap().is_empty());
        assert!(themes_repo::list(&src).unwrap().is_empty());
    }

    #[test]
    fn export_then_apply_round_trips_snippets() {
        let src = open_in_memory().unwrap();
        let created = seed_snippet(&src, "邮件签名", Some("sig"), "Lumo\n{date}");
        snippet_service::mark_used(&src, &created.id).unwrap();

        let items = export_items(&src, CATEGORY_SNIPPETS).unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].item_id, created.id);

        let dst = open_in_memory().unwrap();
        let records = vec![FolderApplyRecord {
            category_id: CATEGORY_SNIPPETS.into(),
            item_id: created.id.clone(),
            deleted: false,
            content: Some(items[0].content.clone()),
        }];
        let warnings = apply_records(&dst, &records, 2000).unwrap();
        assert!(warnings.is_empty(), "unexpected warnings: {warnings:?}");

        let list = snippets_repo::list(&dst).unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].id, created.id);
        assert_eq!(list[0].title, "邮件签名");
        assert_eq!(list[0].keyword.as_deref(), Some("sig"));
        assert_eq!(list[0].content, "Lumo\n{date}");
        assert_eq!(list[0].sort_order, created.sort_order);
        assert_eq!(list[0].use_count, 0, "使用统计不参与同步");
    }

    #[test]
    fn apply_snippet_update_preserves_usage_and_handles_delete_and_invalid() {
        let src = open_in_memory().unwrap();
        let created = seed_snippet(&src, "旧标题", None, "旧内容");
        let dst = open_in_memory().unwrap();
        let record = |content: String| FolderApplyRecord {
            category_id: CATEGORY_SNIPPETS.into(),
            item_id: created.id.clone(),
            deleted: false,
            content: Some(content),
        };

        let first = export_items(&src, CATEGORY_SNIPPETS).unwrap();
        let warnings = apply_records(&dst, &[record(first[0].content.clone())], 1000).unwrap();
        assert!(warnings.is_empty());
        snippet_service::mark_used(&dst, &created.id).unwrap();

        snippet_service::update(
            &src,
            &created.id,
            &SnippetInput {
                title: "新标题".into(),
                keyword: Some("kw".into()),
                content: "新内容".into(),
            },
        )
        .unwrap();
        let second = export_items(&src, CATEGORY_SNIPPETS).unwrap();
        let warnings = apply_records(&dst, &[record(second[0].content.clone())], 2000).unwrap();
        assert!(warnings.is_empty());
        let got = snippets_repo::get(&dst, &created.id).unwrap().unwrap();
        assert_eq!(got.title, "新标题");
        assert_eq!(got.keyword.as_deref(), Some("kw"));
        assert_eq!(got.content, "新内容");
        assert_eq!(got.use_count, 1, "本地使用统计不被远端覆盖");

        let invalid = record(r#"{"title":" ","keyword":null,"content":"x","sortOrder":0}"#.into());
        let warnings = apply_records(&dst, &[invalid], 3000).unwrap();
        assert_eq!(warnings.len(), 1);

        let deleted = FolderApplyRecord {
            category_id: CATEGORY_SNIPPETS.into(),
            item_id: created.id.clone(),
            deleted: true,
            content: None,
        };
        let warnings = apply_records(&dst, &[deleted], 4000).unwrap();
        assert!(warnings.is_empty());
        assert!(snippets_repo::get(&dst, &created.id).unwrap().is_none());
    }

    fn run<F: std::future::Future>(f: F) -> F::Output {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(f)
    }

    struct TempFolder(std::path::PathBuf);
    impl TempFolder {
        fn new(tag: &str) -> Self {
            let path = std::env::temp_dir().join(format!(
                "lumo-folder-sync-{tag}-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
            ));
            std::fs::create_dir_all(&path).unwrap();
            Self(path)
        }
    }
    impl Drop for TempFolder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn journal_entries(
        outcome: &crate::sync::folder::MergeOutcome,
    ) -> Vec<crate::sync::folder::FolderJournalEntry> {
        outcome
            .final_journal
            .iter()
            .map(|entry| crate::sync::folder::FolderJournalEntry {
                category_id: entry.category_id.clone(),
                item_id: entry.item_id.clone(),
                content_hash: entry.content_hash.clone(),
                hlc: entry.hlc.clone(),
                deleted: entry.deleted,
            })
            .collect()
    }

    #[test]
    fn two_devices_merge_quicklinks_through_shared_folder() {
        run(async {
            let folder = TempFolder::new("two-devices");
            let categories = vec![CATEGORY_QUICKLINKS.to_string(), CATEGORY_THEMES.to_string()];
            let db_a = open_in_memory().unwrap();
            let db_b = open_in_memory().unwrap();
            let dev_a = folder_sync_state::device_id(&db_a).unwrap();
            let dev_b = folder_sync_state::device_id(&db_b).unwrap();

            // A 创建 quicklink 并同步写快照
            seed_quicklink(&db_a, "gh", "GitHub 搜索");
            let items_a = export_items(&db_a, CATEGORY_QUICKLINKS).unwrap();
            let outcome_a = crate::sync::folder::sync_folder(
                &folder.0,
                &dev_a,
                1_000,
                &categories,
                &items_a,
                &[],
            )
            .await
            .unwrap();
            assert!(outcome_a.merge.apply.is_empty());
            let journal_a = journal_entries(&outcome_a.merge);

            // B 空库同步：拉到 A 的 quicklink 并应用
            let outcome_b =
                crate::sync::folder::sync_folder(&folder.0, &dev_b, 2_000, &categories, &[], &[])
                    .await
                    .unwrap();
            assert_eq!(outcome_b.merge.apply.len(), 1);
            let warnings = apply_records(&db_b, &outcome_b.merge.apply, 2_000).unwrap();
            assert!(warnings.is_empty(), "unexpected warnings: {warnings:?}");
            let list_b = quicklinks_repo::list(&db_b).unwrap();
            assert_eq!(list_b.len(), 1);
            assert_eq!(list_b[0].alias.as_deref(), Some("gh"));
            assert_eq!(list_b[0].id, items_a[0].item_id);
            let journal_b = journal_entries(&outcome_b.merge);

            // A 修改标题并再次同步（HLC bump），B 拉到新标题
            let ql_a = quicklinks_repo::list(&db_a).unwrap().remove(0);
            let updated = crate::quicklink::service::update(
                &db_a,
                &ql_a.id,
                &QuicklinkInput {
                    alias: ql_a.alias.clone(),
                    title: "GitHub 新标题".into(),
                    subtitle: None,
                    icon: None,
                    hotkey: None,
                    kind: ql_a.kind,
                    target: ql_a.target.clone(),
                    open_with: ql_a.open_with.clone(),
                },
            )
            .unwrap();
            assert_eq!(updated.title, "GitHub 新标题");
            let items_a2 = export_items(&db_a, CATEGORY_QUICKLINKS).unwrap();
            crate::sync::folder::sync_folder(
                &folder.0,
                &dev_a,
                3_000,
                &categories,
                &items_a2,
                &journal_a,
            )
            .await
            .unwrap();

            let items_b = export_items(&db_b, CATEGORY_QUICKLINKS).unwrap();
            let outcome_b2 = crate::sync::folder::sync_folder(
                &folder.0,
                &dev_b,
                4_000,
                &categories,
                &items_b,
                &journal_b,
            )
            .await
            .unwrap();
            assert_eq!(outcome_b2.merge.apply.len(), 1, "B 应收到 A 的标题更新");
            let warnings = apply_records(&db_b, &outcome_b2.merge.apply, 4_000).unwrap();
            assert!(warnings.is_empty(), "unexpected warnings: {warnings:?}");
            let list_b2 = quicklinks_repo::list(&db_b).unwrap();
            assert_eq!(list_b2[0].title, "GitHub 新标题");
        });
    }

    #[test]
    fn export_content_hash_is_stable() {
        // 同一条目重复导出，内容哈希一致（HLC 不变靠它判定未修改）
        let conn = open_in_memory().unwrap();
        seed_quicklink(&conn, "gh", "GitHub");
        let first = export_items(&conn, CATEGORY_QUICKLINKS).unwrap();
        let second = export_items(&conn, CATEGORY_QUICKLINKS).unwrap();
        let mut map = BTreeMap::new();
        map.insert(
            first[0].item_id.clone(),
            compute_hash_hex(&first[0].content),
        );
        assert_eq!(
            map.get(&second[0].item_id),
            Some(&compute_hash_hex(&second[0].content))
        );
    }
}
