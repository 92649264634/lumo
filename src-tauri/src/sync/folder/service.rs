//! 文件夹同步的配置、校验与执行编排（Rust 侧本地提供器，无前端参与）。

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};

use crate::error::AppError;
use crate::storage::db::Db;
use crate::storage::folder_sync_state::{self, FolderJournalRow};
use crate::storage::settings_repo;
use crate::sync::folder::hlc::Hlc;
use crate::sync::folder::providers;
use crate::sync::folder::types::FolderJournalEntry;
use crate::sync::folder::{self, FolderSyncOutcome};

const KEY_ENABLED: &str = "folderSync.enabled";
const KEY_FOLDER: &str = "folderSync.folderPath";
const KEY_CATEGORIES: &str = "folderSync.categories";
const KEY_CATEGORIES_SNIPPETS_MIGRATED: &str = "folderSync.categoriesSnippetsMigrated";

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct FolderSyncConfig {
    pub enabled: bool,
    pub folder_path: Option<String>,
    pub categories: Vec<String>,
    pub last_synced_at_ms: Option<i64>,
    pub device_id: String,
}

#[derive(Debug, Clone, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct FolderSyncConfigInput {
    pub enabled: bool,
    pub folder_path: Option<String>,
    pub categories: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct FolderSyncValidateReport {
    pub peers: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct FolderSyncAppliedRecord {
    pub category_id: String,
    pub item_id: String,
    pub deleted: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct FolderSyncReport {
    pub applied_records: Vec<FolderSyncAppliedRecord>,
    pub conflicts: u32,
    pub peer_count: usize,
    pub warnings: Vec<String>,
    pub saved_at_ms: i64,
    pub device_id: String,
    pub local_item_count: usize,
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn default_categories() -> Vec<String> {
    providers::DEFAULT_CATEGORIES
        .iter()
        .map(|value| value.to_string())
        .collect()
}

pub fn load_config(conn: &rusqlite::Connection) -> Result<FolderSyncConfig, AppError> {
    let enabled = settings_repo::get(conn, KEY_ENABLED)?.as_deref() == Some("1");
    let folder_path =
        settings_repo::get(conn, KEY_FOLDER)?.filter(|value| !value.trim().is_empty());
    let categories = match settings_repo::get(conn, KEY_CATEGORIES)? {
        Some(json) => {
            let mut categories =
                serde_json::from_str::<Vec<String>>(&json).unwrap_or_else(|_| default_categories());
            let snippets_migrated =
                settings_repo::get(conn, KEY_CATEGORIES_SNIPPETS_MIGRATED)?.as_deref() == Some("1");
            if !snippets_migrated {
                if !categories
                    .iter()
                    .any(|category| category == providers::CATEGORY_SNIPPETS)
                {
                    categories.push(providers::CATEGORY_SNIPPETS.to_string());
                    let json = serde_json::to_string(&categories)
                        .map_err(|e| AppError::Internal(format!("类别序列化失败：{e}")))?;
                    settings_repo::set(conn, KEY_CATEGORIES, &json)?;
                }
                settings_repo::set(conn, KEY_CATEGORIES_SNIPPETS_MIGRATED, "1")?;
            }
            categories
        }
        None => default_categories(),
    };
    let categories: Vec<String> = categories
        .into_iter()
        .filter(|category| providers::is_valid_category(category))
        .collect();
    let device_id = folder_sync_state::device_id(conn)?;
    let last_synced_at_ms = folder_sync_state::get_last_sync_at_ms(conn)?;
    Ok(FolderSyncConfig {
        enabled,
        folder_path,
        categories,
        last_synced_at_ms,
        device_id,
    })
}

pub fn get_config(app: &AppHandle) -> Result<FolderSyncConfig, AppError> {
    let db = app.state::<Db>();
    let conn = db.lock()?;
    load_config(&conn)
}

pub fn update_config(
    app: &AppHandle,
    input: &FolderSyncConfigInput,
) -> Result<FolderSyncConfig, AppError> {
    let mut categories: Vec<String> = Vec::new();
    for category in &input.categories {
        if providers::is_valid_category(category) && !categories.contains(category) {
            categories.push(category.clone());
        }
    }
    let folder_path = input
        .folder_path
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    let config = {
        let db = app.state::<Db>();
        let conn = db.lock()?;
        settings_repo::set(&conn, KEY_ENABLED, if input.enabled { "1" } else { "0" })?;
        match &folder_path {
            Some(path) => settings_repo::set(&conn, KEY_FOLDER, path)?,
            None => settings_repo::delete(&conn, KEY_FOLDER)?,
        }
        let json = serde_json::to_string(&categories)
            .map_err(|e| AppError::Internal(format!("类别序列化失败：{e}")))?;
        settings_repo::set(&conn, KEY_CATEGORIES, &json)?;
        settings_repo::set(&conn, KEY_CATEGORIES_SNIPPETS_MIGRATED, "1")?;
        load_config(&conn)?
    };
    let _ = app.emit("folder-sync://config-changed", ());
    Ok(config)
}

pub async fn validate_folder(folder_path: &str) -> Result<FolderSyncValidateReport, AppError> {
    let folder = Path::new(folder_path);
    folder::store::probe_writable(folder).await?;
    let (peers, _warnings) = folder::store::read_peer_snapshots(folder, "").await?;
    Ok(FolderSyncValidateReport {
        peers: peers.into_iter().map(|peer| peer.device_id).collect(),
    })
}

pub async fn run_sync(app: &AppHandle) -> Result<FolderSyncReport, AppError> {
    // 1. 取配置/设备/日志（锁内读取，await 前释放连接）
    let (config, device_id, journal) = {
        let db = app.state::<Db>();
        let conn = db.lock()?;
        let config = load_config(&conn)?;
        let device_id = config.device_id.clone();
        let journal = folder_sync_state::get_journal(&conn)?
            .into_iter()
            .map(journal_entry_from_row)
            .collect::<Result<Vec<_>, _>>()?;
        (config, device_id, journal)
    };

    let Some(folder_path) = config.folder_path.as_deref() else {
        return Err(AppError::Validation("请先选择同步文件夹".into()));
    };
    if config.categories.is_empty() {
        return Err(AppError::Validation("请至少选择一个同步类别".into()));
    }

    // 2. 导出本地条目
    let local_items = {
        let db = app.state::<Db>();
        let conn = db.lock()?;
        let mut items = Vec::new();
        for category in &config.categories {
            items.extend(providers::export_items(&conn, category)?);
        }
        items
    };
    let local_item_count = local_items.len();

    // 3. 执行合并（文件读写 + 纯决策），此过程不持有 DB 锁
    let now = now_ms();
    let outcome: FolderSyncOutcome = folder::sync_folder(
        Path::new(folder_path),
        &device_id,
        now,
        &config.categories,
        &local_items,
        &journal,
    )
    .await?;

    // 4. 应用远端胜出记录并重建已启用类别的 journal
    let mut warnings = outcome.warnings;
    if outcome.merge.ignored_peer_items > 0 {
        warnings.push(format!(
            "已忽略 {} 条缺少内容的远端记录",
            outcome.merge.ignored_peer_items
        ));
    }
    let applied_count = outcome.merge.apply.len();
    {
        let db = app.state::<Db>();
        let conn = db.lock()?;
        let apply_warnings = providers::apply_records(&conn, &outcome.merge.apply, now)?;
        warnings.extend(apply_warnings);
        let final_rows: Vec<FolderJournalRow> = outcome
            .merge
            .final_journal
            .iter()
            .map(journal_row_from_entry)
            .collect();
        folder_sync_state::replace_journal(&conn, &config.categories, &final_rows)?;
        folder_sync_state::set_last_sync_at_ms(&conn, now)?;
    }

    if applied_count > 0 {
        crate::quicklink::hotkeys::sync(app);
        if let Err(err) = crate::theme::service::refresh_after_external_change(app) {
            log::warn!("theme refresh after folder sync failed: {err}");
        }
        let _ = app.emit("quicklinks://changed", ());
        let _ = app.emit("snippets://changed", ());
    }

    let report = FolderSyncReport {
        applied_records: outcome
            .merge
            .apply
            .iter()
            .map(|record| FolderSyncAppliedRecord {
                category_id: record.category_id.clone(),
                item_id: record.item_id.clone(),
                deleted: record.deleted,
            })
            .collect(),
        conflicts: outcome.merge.conflicts,
        peer_count: outcome.peer_count,
        warnings,
        saved_at_ms: now,
        device_id,
        local_item_count,
    };
    let _ = app.emit("folder-sync://completed", report.clone());
    Ok(report)
}

fn journal_entry_from_row(row: FolderJournalRow) -> Result<FolderJournalEntry, AppError> {
    let counter = u32::try_from(row.hlc_counter).map_err(|_| {
        AppError::Validation(format!(
            "invalid hlc_counter in folder sync journal row: {}",
            row.hlc_counter
        ))
    })?;
    Ok(FolderJournalEntry {
        category_id: row.category_id,
        item_id: row.item_id,
        content_hash: row.content_hash,
        hlc: Hlc {
            wall_ms: row.hlc_wall_ms,
            counter,
            device_id: row.hlc_device_id,
        },
        deleted: row.is_tombstone,
    })
}

fn journal_row_from_entry(entry: &FolderJournalEntry) -> FolderJournalRow {
    FolderJournalRow {
        category_id: entry.category_id.clone(),
        item_id: entry.item_id.clone(),
        content_hash: entry.content_hash.clone(),
        hlc_wall_ms: entry.hlc.wall_ms,
        hlc_counter: entry.hlc.counter as i64,
        hlc_device_id: entry.hlc.device_id.clone(),
        is_tombstone: entry.deleted,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::db::open_in_memory;

    #[test]
    fn default_categories_include_snippets() {
        let conn = open_in_memory().unwrap();
        let config = load_config(&conn).unwrap();
        assert_eq!(config.categories, vec!["quicklinks", "themes", "snippets"]);
    }

    #[test]
    fn legacy_categories_are_migrated_to_include_snippets_once() {
        let conn = open_in_memory().unwrap();
        settings_repo::set(&conn, KEY_CATEGORIES, r#"["quicklinks","themes"]"#).unwrap();

        let config = load_config(&conn).unwrap();
        assert_eq!(config.categories, vec!["quicklinks", "themes", "snippets"]);
        let stored = settings_repo::get(&conn, KEY_CATEGORIES).unwrap().unwrap();
        assert!(stored.contains("snippets"), "迁移结果需写回设置");

        settings_repo::set(&conn, KEY_CATEGORIES, r#"["quicklinks","themes"]"#).unwrap();
        let config = load_config(&conn).unwrap();
        assert_eq!(
            config.categories,
            vec!["quicklinks", "themes"],
            "用户手动取消后不应再次自动补回"
        );
    }
}
