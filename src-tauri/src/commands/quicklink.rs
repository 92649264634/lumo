use std::collections::HashSet;
use std::path::Path;

use tauri::{AppHandle, Emitter, State};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_global_shortcut::Shortcut;

use crate::error::AppError;
use crate::quicklink::bookmarks::{
    self, BookmarkImportInput, BookmarkImportPreview, BookmarkSource,
};
use crate::quicklink::favicon::{self, FaviconEntry, FaviconRuntime};
use crate::quicklink::model::{Quicklink, QuicklinkInput};
use crate::quicklink::service::QuicklinkImportReport;
use crate::quicklink::{execute, hotkeys, service};
use crate::storage::db::Db;
use crate::storage::quicklinks_repo;

fn mark_existing_targets(db: &Db, preview: &mut BookmarkImportPreview) -> Result<(), AppError> {
    let existing_targets: HashSet<String> = {
        let conn = db.lock()?;
        quicklinks_repo::list(&conn)?
            .into_iter()
            .map(|item| item.target.trim().to_string())
            .collect()
    };
    for item in &mut preview.bookmarks {
        item.exists = existing_targets.contains(item.url.trim());
    }
    Ok(())
}

fn ensure_hotkey_allowed(app: &AppHandle, input: &QuicklinkInput) -> Result<(), AppError> {
    if let Some(raw) = input.hotkey.as_deref() {
        let trimmed = raw.trim();
        if !trimmed.is_empty() {
            if let Ok(settings) = crate::settings::service::get_settings(app) {
                if settings.general.hotkey == trimmed
                    || settings.general.clipboard_hotkey == trimmed
                    || settings.general.settings_hotkey == trimmed
                {
                    return Err(AppError::Validation(
                        "该热键已被启动器、剪贴板或设置页全局热键占用".into(),
                    ));
                }
            }
        }
    }
    Ok(())
}

#[tauri::command]
pub fn quicklink_list(db: State<'_, Db>) -> Result<Vec<Quicklink>, AppError> {
    let conn = db.lock()?;
    service::list(&conn)
}

#[tauri::command]
pub fn quicklink_create(
    input: QuicklinkInput,
    app: AppHandle,
    db: State<'_, Db>,
) -> Result<Quicklink, AppError> {
    ensure_hotkey_allowed(&app, &input)?;
    let created = {
        let conn = db.lock()?;
        service::create(&conn, &input)?
    };
    hotkeys::sync(&app);
    let _ = app.emit("quicklinks://changed", ());
    log::info!(
        "quicklink created: id={} kind={:?} title={:?} hotkey={:?}",
        created.id,
        created.kind,
        created.title,
        created.hotkey
    );
    Ok(created)
}

#[tauri::command]
pub fn quicklink_update(
    id: String,
    input: QuicklinkInput,
    app: AppHandle,
    db: State<'_, Db>,
) -> Result<Quicklink, AppError> {
    ensure_hotkey_allowed(&app, &input)?;
    let updated = {
        let conn = db.lock()?;
        service::update(&conn, &id, &input)?
    };
    hotkeys::sync(&app);
    let _ = app.emit("quicklinks://changed", ());
    log::info!(
        "quicklink updated: id={} kind={:?} title={:?} hotkey={:?}",
        updated.id,
        updated.kind,
        updated.title,
        updated.hotkey
    );
    Ok(updated)
}

#[tauri::command]
pub fn quicklink_delete(id: String, app: AppHandle, db: State<'_, Db>) -> Result<(), AppError> {
    {
        let conn = db.lock()?;
        service::delete(&conn, &id)?;
    }
    hotkeys::sync(&app);
    let _ = app.emit("quicklinks://changed", ());
    log::info!("quicklink deleted: id={id}");
    Ok(())
}

#[tauri::command]
pub fn quicklink_move(
    id: String,
    direction: String,
    db: State<'_, Db>,
) -> Result<Vec<Quicklink>, AppError> {
    let delta = match direction.as_str() {
        "up" => -1,
        "down" => 1,
        _ => {
            log::warn!("quicklink move rejected: id={id} invalid direction={direction:?}");
            return Err(AppError::Validation("direction 只能是 up 或 down".into()));
        }
    };
    let conn = db.lock()?;
    let list = service::move_item(&conn, &id, delta)?;
    log::info!("quicklink moved: id={id} direction={direction}");
    Ok(list)
}

#[tauri::command]
pub fn quicklink_reset_usage(
    id: Option<String>,
    db: State<'_, Db>,
) -> Result<Vec<Quicklink>, AppError> {
    let conn = db.lock()?;
    let list = service::reset_usage(&conn, id.as_deref())?;
    log::info!(
        "quicklink usage reset: scope={}",
        id.as_deref().unwrap_or("all")
    );
    Ok(list)
}

#[tauri::command]
pub fn quicklink_set_hotkey(
    id: String,
    hotkey: Option<String>,
    app: AppHandle,
    db: State<'_, Db>,
) -> Result<Vec<Quicklink>, AppError> {
    let normalized = hotkey
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());
    if let Some(value) = &normalized {
        if value.parse::<Shortcut>().is_err() {
            return Err(AppError::Validation(format!("无法识别的热键组合：{value}")));
        }
    }
    let list = {
        let conn = db.lock()?;
        if quicklinks_repo::get(&conn, &id)?.is_none() {
            return Err(AppError::NotFound("Quicklink 不存在".into()));
        }
        quicklinks_repo::set_hotkey(&conn, &id, normalized.as_deref())?;
        quicklinks_repo::list(&conn)?
    };
    hotkeys::sync(&app);
    let _ = app.emit("quicklinks://changed", ());
    log::info!("quicklink hotkey updated: id={id} hotkey={:?}", normalized);
    Ok(list)
}

#[tauri::command]
pub fn quicklink_set_fallback(
    id: String,
    fallback: bool,
    db: State<'_, Db>,
) -> Result<Vec<Quicklink>, AppError> {
    let conn = db.lock()?;
    let list = service::set_fallback(&conn, &id, fallback)?;
    log::info!("quicklink fallback updated: id={id} fallback={fallback}");
    Ok(list)
}

/// 返回已缓存的站点图标（data URL），缺失/过期站点在后台抓取并通过 `favicons://updated` 通知刷新。
#[tauri::command]
pub fn quicklink_favicons(
    targets: Vec<String>,
    app: AppHandle,
    db: State<'_, Db>,
    runtime: State<'_, FaviconRuntime>,
) -> Result<Vec<FaviconEntry>, AppError> {
    let now = favicon::now_ms();
    let mut lookup = {
        let conn = db.lock()?;
        favicon::lookup_cached(&conn, &targets, now)?
    };
    let resolved: HashSet<&str> = lookup
        .entries
        .iter()
        .map(|entry| entry.target.as_str())
        .collect();
    let unresolved: Vec<String> = targets
        .iter()
        .filter(|target| !resolved.contains(target.as_str()))
        .cloned()
        .collect();
    let fresh = runtime.take_new_targets(&unresolved);
    if !fresh.is_empty() {
        let seeded = {
            let conn = db.lock()?;
            bookmarks::seed_local_favicons(&conn, &fresh)
        };
        if seeded {
            let conn = db.lock()?;
            lookup = favicon::lookup_cached(&conn, &targets, now)?;
        }
    }
    if !lookup.to_fetch.is_empty() {
        log::info!(
            "favicon network fetch queued: {}",
            lookup.to_fetch.join(", ")
        );
    }
    for origin in lookup.to_fetch {
        favicon::schedule_fetch(&app, runtime.inner(), origin);
    }
    Ok(lookup.entries)
}

#[tauri::command]
pub async fn quicklink_execute(
    id: String,
    arg: Option<String>,
    app: AppHandle,
    db: State<'_, Db>,
) -> Result<(), AppError> {
    let quicklink = {
        let conn = db.lock()?;
        quicklinks_repo::get(&conn, &id)?
            .ok_or_else(|| AppError::NotFound("Quicklink 不存在".into()))?
    };
    if let Err(err) = execute::execute(&quicklink, arg.as_deref(), &app) {
        log::warn!(
            "quicklink execute failed: id={} title={:?} kind={:?}: {err}",
            quicklink.id,
            quicklink.title,
            quicklink.kind
        );
        return Err(err);
    }
    let conn = db.lock()?;
    service::mark_used(&conn, &id)?;
    log::info!(
        "quicklink executed: id={} title={:?} kind={:?}",
        quicklink.id,
        quicklink.title,
        quicklink.kind
    );
    Ok(())
}

#[tauri::command]
pub fn quicklink_clear(app: AppHandle, db: State<'_, Db>) -> Result<(), AppError> {
    let removed = {
        let conn = db.lock()?;
        service::clear_all(&conn)?
    };
    hotkeys::sync(&app);
    let _ = app.emit("quicklinks://changed", ());
    log::info!("quicklinks cleared: {removed}");
    Ok(())
}

#[tauri::command]
pub async fn quicklink_export_file(
    app: AppHandle,
    db: State<'_, Db>,
) -> Result<Option<String>, AppError> {
    let Some(file_path) = app
        .dialog()
        .file()
        .add_filter("JSON", &["json"])
        .set_file_name("lumo-quicklinks.json")
        .blocking_save_file()
    else {
        return Ok(None);
    };
    let path = file_path
        .into_path()
        .map_err(|e| AppError::Internal(format!("无法解析保存路径：{e}")))?;
    let json = {
        let conn = db.lock()?;
        service::export_json(&conn)?
    };
    std::fs::write(&path, json)?;
    log::info!("quicklinks exported to {}", path.display());
    Ok(Some(path.display().to_string()))
}

fn file_label(path: &Path) -> String {
    let file = path
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("?");
    let dir = path
        .parent()
        .and_then(|value| value.file_name())
        .and_then(|value| value.to_str())
        .unwrap_or("");
    if dir.is_empty() {
        file.to_string()
    } else {
        format!("{dir}/{file}")
    }
}

#[tauri::command]
pub fn quicklink_list_bookmark_sources() -> Result<Vec<BookmarkSource>, AppError> {
    Ok(bookmarks::discover_sources())
}

#[tauri::command]
pub fn quicklink_preview_bookmarks_source(
    path: String,
    db: State<'_, Db>,
) -> Result<BookmarkImportPreview, AppError> {
    let source = Path::new(&path);
    let mut preview = match bookmarks::load_source_preview(source) {
        Ok(preview) => preview,
        Err(err) => {
            log::warn!(
                "bookmarks source preview failed: {}: {err}",
                file_label(source)
            );
            return Err(err);
        }
    };
    if preview.bookmarks.is_empty() {
        log::warn!("bookmarks source preview empty: {}", file_label(source));
        return Err(AppError::Validation(
            "该浏览器配置中没有可导入的网页书签".into(),
        ));
    }
    mark_existing_targets(&db, &mut preview)?;
    log::info!(
        "bookmarks source preview: {} found={} ignored={}",
        file_label(source),
        preview.bookmarks.len(),
        preview.ignored
    );
    Ok(preview)
}

#[tauri::command]
pub async fn quicklink_pick_bookmarks_file(
    app: AppHandle,
    db: State<'_, Db>,
) -> Result<Option<BookmarkImportPreview>, AppError> {
    let Some(file_path) = app
        .dialog()
        .file()
        .add_filter("浏览器收藏夹 HTML", &["html", "htm"])
        .blocking_pick_file()
    else {
        return Ok(None);
    };
    let path = file_path
        .into_path()
        .map_err(|e| AppError::Internal(format!("无法解析文件路径：{e}")))?;
    let bytes = std::fs::read(&path)?;
    let content = String::from_utf8_lossy(&bytes);
    let mut preview = bookmarks::parse_bookmarks_html(&content);
    if preview.bookmarks.is_empty() {
        log::warn!("bookmarks html preview empty: {}", file_label(&path));
        return Err(AppError::Validation(
            "未在文件中找到网页书签，请选择浏览器导出的 HTML 收藏夹文件".into(),
        ));
    }
    mark_existing_targets(&db, &mut preview)?;
    log::info!(
        "bookmarks html preview: {} found={} ignored={}",
        file_label(&path),
        preview.bookmarks.len(),
        preview.ignored
    );
    Ok(Some(preview))
}

#[tauri::command]
pub fn quicklink_import_bookmarks(
    bookmarks: Vec<BookmarkImportInput>,
    open_with: Option<String>,
    source_path: Option<String>,
    app: AppHandle,
    db: State<'_, Db>,
) -> Result<QuicklinkImportReport, AppError> {
    let source_path = source_path
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());
    let report = {
        let conn = db.lock()?;
        let report = match service::import_bookmarks(&conn, &bookmarks, open_with.as_deref()) {
            Ok(report) => report,
            Err(err) => {
                log::warn!(
                    "bookmarks import failed: requested={} open_with={:?}: {err}",
                    bookmarks.len(),
                    open_with
                );
                return Err(err);
            }
        };
        if let Some(source_path) = source_path.as_deref() {
            let targets: Vec<String> = bookmarks
                .iter()
                .map(|item| item.url.trim().to_string())
                .filter(|url| !url.is_empty())
                .collect();
            let seeded = bookmarks::seed_source_favicons(&conn, Path::new(source_path), &targets);
            log::info!(
                "bookmarks import favicon seeding: source={} targets={} seeded={seeded}",
                file_label(Path::new(source_path)),
                targets.len()
            );
        }
        report
    };
    hotkeys::sync(&app);
    let _ = app.emit("quicklinks://changed", ());
    log::info!(
        "bookmarks imported: requested={} imported={} skipped={} errors={} open_with={:?}",
        bookmarks.len(),
        report.imported,
        report.skipped,
        report.errors.len(),
        open_with
    );
    if !report.errors.is_empty() {
        log::warn!("bookmarks import errors: {}", report.errors.join("; "));
    }
    Ok(report)
}

#[tauri::command]
pub async fn quicklink_import_file(
    app: AppHandle,
    db: State<'_, Db>,
) -> Result<Option<QuicklinkImportReport>, AppError> {
    let Some(file_path) = app
        .dialog()
        .file()
        .add_filter("JSON", &["json"])
        .blocking_pick_file()
    else {
        return Ok(None);
    };
    let path = file_path
        .into_path()
        .map_err(|e| AppError::Internal(format!("无法解析文件路径：{e}")))?;
    let json = std::fs::read_to_string(&path)?;
    let report = {
        let conn = db.lock()?;
        match service::import_json(&conn, &json) {
            Ok(report) => report,
            Err(err) => {
                log::warn!("quicklinks import failed: {}: {err}", file_label(&path));
                return Err(err);
            }
        }
    };
    hotkeys::sync(&app);
    let _ = app.emit("quicklinks://changed", ());
    log::info!(
        "quicklinks imported: file={} imported={} skipped={} errors={}",
        file_label(&path),
        report.imported,
        report.skipped,
        report.errors.len()
    );
    if !report.errors.is_empty() {
        log::warn!("quicklinks import errors: {}", report.errors.join("; "));
    }
    Ok(Some(report))
}
