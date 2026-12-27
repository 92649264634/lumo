use clipboard_rs::{Clipboard, ClipboardContext};
use tauri::{AppHandle, Emitter, State};

use crate::clipboard::model::ClipboardPasteResult;
use crate::error::AppError;
use crate::snippet::model::{Snippet, SnippetInput};
use crate::snippet::service;
use crate::snippet::template;
use crate::storage::db::Db;

fn current_clipboard_text() -> Option<String> {
    let ctx = ClipboardContext::new().ok()?;
    ctx.get_text().ok()
}

#[tauri::command]
pub fn snippet_list(db: State<'_, Db>) -> Result<Vec<Snippet>, AppError> {
    let conn = db.lock()?;
    service::list(&conn)
}

#[tauri::command]
pub fn snippet_create(
    input: SnippetInput,
    app: AppHandle,
    db: State<'_, Db>,
) -> Result<Snippet, AppError> {
    let created = {
        let conn = db.lock()?;
        service::create(&conn, &input)?
    };
    let _ = app.emit("snippets://changed", ());
    log::info!(
        "snippet created: id={} title={:?} keyword={:?}",
        created.id,
        created.title,
        created.keyword
    );
    Ok(created)
}

#[tauri::command]
pub fn snippet_update(
    id: String,
    input: SnippetInput,
    app: AppHandle,
    db: State<'_, Db>,
) -> Result<Snippet, AppError> {
    let updated = {
        let conn = db.lock()?;
        service::update(&conn, &id, &input)?
    };
    let _ = app.emit("snippets://changed", ());
    log::info!(
        "snippet updated: id={} title={:?} keyword={:?}",
        updated.id,
        updated.title,
        updated.keyword
    );
    Ok(updated)
}

#[tauri::command]
pub fn snippet_delete(id: String, app: AppHandle, db: State<'_, Db>) -> Result<(), AppError> {
    {
        let conn = db.lock()?;
        service::delete(&conn, &id)?;
    }
    let _ = app.emit("snippets://changed", ());
    log::info!("snippet deleted: id={id}");
    Ok(())
}

#[tauri::command]
pub fn snippet_move(
    id: String,
    direction: String,
    db: State<'_, Db>,
) -> Result<Vec<Snippet>, AppError> {
    let delta = match direction.as_str() {
        "up" => -1,
        "down" => 1,
        _ => {
            log::warn!("snippet move rejected: id={id} invalid direction={direction:?}");
            return Err(AppError::Validation("direction 只能是 up 或 down".into()));
        }
    };
    let conn = db.lock()?;
    let list = service::move_item(&conn, &id, delta)?;
    log::info!("snippet moved: id={id} direction={direction}");
    Ok(list)
}

#[tauri::command]
pub fn snippet_paste(
    id: String,
    mode: Option<String>,
    app: AppHandle,
    db: State<'_, Db>,
) -> Result<ClipboardPasteResult, AppError> {
    let snippet = {
        let conn = db.lock()?;
        service::get(&conn, &id)?.ok_or_else(|| AppError::NotFound("文本片段不存在".into()))?
    };
    let clipboard_text = if snippet.content.contains(template::CLIPBOARD_PLACEHOLDER) {
        current_clipboard_text()
    } else {
        None
    };
    let rendered = template::render_content_now(&snippet.content, clipboard_text.as_deref());
    let mode = mode.as_deref().unwrap_or("paste");
    let result = crate::clipboard::service::paste_plain_text(&app, &rendered, mode)?;
    {
        let conn = db.lock()?;
        service::mark_used(&conn, &id)?;
    }
    let _ = app.emit("snippets://changed", ());
    log::info!(
        "snippet used: id={} title={:?} mode={mode} pasted={}",
        snippet.id,
        snippet.title,
        result.pasted
    );
    Ok(result)
}
