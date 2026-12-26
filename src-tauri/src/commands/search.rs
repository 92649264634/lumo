use std::time::{SystemTime, UNIX_EPOCH};

use tauri::{AppHandle, Emitter, State};

use crate::applications::{ApplicationEntry, ApplicationIndex};
use crate::clipboard::model::ClipboardKind;
use crate::error::AppError;
use crate::quicklink::model::{Quicklink, QuicklinkInput, QuicklinkKind};
use crate::search::{self, SearchOutcome};
use crate::storage::db::Db;
use crate::storage::{app_icons_repo, app_usage_repo, quicklinks_repo};

#[tauri::command]
pub fn search_items(
    query: String,
    scope: Option<String>,
    clipboard_kind: Option<String>,
    app: AppHandle,
    db: State<'_, Db>,
    applications: State<'_, ApplicationIndex>,
) -> Result<SearchOutcome, AppError> {
    if scope.as_deref() == Some("clipboard") {
        let forced_kind = match clipboard_kind.as_deref() {
            None | Some("") | Some("all") => None,
            Some("text") => Some(ClipboardKind::Text),
            Some("image") => Some(ClipboardKind::Image),
            Some(other) => {
                return Err(AppError::Validation(format!("不支持的剪贴板类型：{other}")))
            }
        };
        let clipboard = crate::clipboard::service::search_items(&app)?;
        return Ok(search::search_clipboard_with_kind(
            &query,
            &clipboard,
            forced_kind,
        ));
    }
    let (quicklinks, snippets, app_usage, disabled_apps, max_rows) = {
        let conn = db.lock()?;
        (
            quicklinks_repo::list(&conn)?,
            crate::storage::snippets_repo::list(&conn)?,
            app_usage_repo::list(&conn)?,
            crate::settings::service::disabled_applications(&conn)?,
            crate::settings::service::launcher_max_rows(&conn)?,
        )
    };
    let apps: Vec<ApplicationEntry> = applications
        .snapshot()
        .into_iter()
        .filter(|entry| {
            !disabled_apps
                .iter()
                .any(|id| id.eq_ignore_ascii_case(&entry.id))
        })
        .collect();
    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    Ok(search::search_launcher_with_usage(
        &query,
        &quicklinks,
        &snippets,
        &apps,
        &app_usage,
        now_ms,
        max_rows.max(0) as usize,
    ))
}

#[tauri::command]
pub fn application_list(applications: State<'_, ApplicationIndex>) -> Vec<ApplicationEntry> {
    applications.refresh_if_stale();
    applications.snapshot()
}

#[tauri::command]
pub fn application_default_scopes() -> Vec<String> {
    crate::applications::default_scopes()
}

#[tauri::command]
pub fn application_icon(
    id: String,
    applications: State<'_, ApplicationIndex>,
    db: State<'_, Db>,
) -> Result<Option<String>, AppError> {
    if let Some(url) = applications.cached_icon(&id) {
        return Ok(Some(url));
    }
    let cached = {
        let conn = db.lock()?;
        app_icons_repo::get(&conn, &id)?
    };
    if let Some(url) = cached {
        applications.store_icon(&id, &url);
        return Ok(Some(url));
    }
    let Some(url) = applications.extract_icon(&id) else {
        return Ok(None);
    };
    {
        let conn = db.lock()?;
        let now_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0);
        app_icons_repo::set(&conn, &id, &url, now_ms)?;
    }
    applications.store_icon(&id, &url);
    Ok(Some(url))
}

#[tauri::command]
pub fn reveal_application(
    id: String,
    app: AppHandle,
    applications: State<'_, ApplicationIndex>,
) -> Result<(), AppError> {
    crate::applications::reveal_application(&applications, &id, &app)
}

#[tauri::command]
pub fn copy_application_path(
    id: String,
    app: AppHandle,
    applications: State<'_, ApplicationIndex>,
) -> Result<(), AppError> {
    let path = crate::applications::application_path(&applications, &id)?;
    crate::clipboard::service::copy_text_silently(&app, &path)
}

#[tauri::command]
pub fn create_quicklink_from_application(
    id: String,
    app: AppHandle,
    applications: State<'_, ApplicationIndex>,
    db: State<'_, Db>,
) -> Result<Quicklink, AppError> {
    let entry = applications
        .get(&id)
        .ok_or_else(|| AppError::NotFound("应用不存在或已被移除".into()))?;
    let created = {
        let conn = db.lock()?;
        if quicklinks_repo::list(&conn)?
            .iter()
            .any(|item| item.kind == QuicklinkKind::App && item.target == entry.path)
        {
            return Err(AppError::Validation("已存在指向该应用的 Quicklink".into()));
        }
        let input = QuicklinkInput {
            alias: None,
            title: entry.name,
            subtitle: None,
            icon: Some("app".into()),
            hotkey: None,
            kind: QuicklinkKind::App,
            target: entry.path,
            open_with: None,
        };
        crate::quicklink::service::create(&conn, &input)?
    };
    let _ = app.emit("quicklinks://changed", ());
    Ok(created)
}

#[tauri::command]
pub fn open_application(
    id: String,
    app: AppHandle,
    applications: State<'_, ApplicationIndex>,
    db: State<'_, Db>,
) -> Result<(), AppError> {
    if let Err(err) = crate::applications::open_application(&applications, &id, &app) {
        log::warn!("application open failed: id={id}: {err}");
        return Err(err);
    }
    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    let conn = db.lock()?;
    app_usage_repo::record_use(&conn, &id, now_ms)?;
    Ok(())
}
