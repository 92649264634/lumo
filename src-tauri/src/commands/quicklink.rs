use tauri::{AppHandle, Emitter, State};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_global_shortcut::Shortcut;

use crate::error::AppError;
use crate::quicklink::favicon::{self, FaviconEntry, FaviconRuntime};
use crate::quicklink::model::{Quicklink, QuicklinkInput};
use crate::quicklink::service::QuicklinkImportReport;
use crate::quicklink::{execute, hotkeys, service};
use crate::storage::db::Db;
use crate::storage::quicklinks_repo;

fn ensure_hotkey_allowed(app: &AppHandle, input: &QuicklinkInput) -> Result<(), AppError> {
    if let Some(raw) = input.hotkey.as_deref() {
        let trimmed = raw.trim();
        if !trimmed.is_empty() {
            if let Ok(settings) = crate::settings::service::get_settings(app) {
                if settings.general.hotkey == trimmed
                    || settings.general.clipboard_hotkey == trimmed
                {
                    return Err(AppError::Validation(
                        "该热键已被启动器或剪贴板全局热键占用".into(),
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
        _ => return Err(AppError::Validation("direction 只能是 up 或 down".into())),
    };
    let conn = db.lock()?;
    service::move_item(&conn, &id, delta)
}

#[tauri::command]
pub fn quicklink_reset_usage(
    id: Option<String>,
    db: State<'_, Db>,
) -> Result<Vec<Quicklink>, AppError> {
    let conn = db.lock()?;
    service::reset_usage(&conn, id.as_deref())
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
            return Err(AppError::Validation(format!(
                "无法识别的热键组合：{value}"
            )));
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
    Ok(list)
}

#[tauri::command]
pub fn quicklink_set_fallback(
    id: String,
    fallback: bool,
    db: State<'_, Db>,
) -> Result<Vec<Quicklink>, AppError> {
    let conn = db.lock()?;
    service::set_fallback(&conn, &id, fallback)
}

/// 返回已缓存的站点图标（data URL），缺失/过期站点在后台抓取并通过 `favicons://updated` 通知刷新。
#[tauri::command]
pub fn quicklink_favicons(
    targets: Vec<String>,
    app: AppHandle,
    db: State<'_, Db>,
    runtime: State<'_, FaviconRuntime>,
) -> Result<Vec<FaviconEntry>, AppError> {
    let lookup = {
        let conn = db.lock()?;
        favicon::lookup_cached(&conn, &targets, favicon::now_ms())?
    };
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
    execute::execute(&quicklink, arg.as_deref(), &app)?;
    let conn = db.lock()?;
    service::mark_used(&conn, &id)?;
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
        service::import_json(&conn, &json)?
    };
    hotkeys::sync(&app);
    let _ = app.emit("quicklinks://changed", ());
    log::info!(
        "quicklinks imported: {} imported, {} skipped",
        report.imported,
        report.skipped
    );
    Ok(Some(report))
}
