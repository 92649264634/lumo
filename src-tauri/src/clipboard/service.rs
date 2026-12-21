//! 剪贴板历史服务：捕获、过滤、去重、持久化、粘贴与清理。

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use base64::Engine as _;
use clipboard_rs::common::RustImage;
use clipboard_rs::{Clipboard, ClipboardContext, RustImageData};
use rusqlite::Connection;
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Emitter, Manager};
use uuid::Uuid;

use crate::clipboard::filter::{self, SkipReason};
use crate::clipboard::model::{
    ClipboardChangedEvent, ClipboardItem, ClipboardKind, ClipboardPasteResult,
};
use crate::error::AppError;
use crate::platform;
use crate::storage::clipboard_repo::{self, ClipboardRow};
use crate::storage::db::Db;
use crate::window;

pub const MAX_TEXT_ITEMS: i64 = 500;
pub const MAX_IMAGE_BYTES: i64 = 200 * 1024 * 1024;
pub const RETENTION_MS: i64 = 7 * 24 * 60 * 60 * 1000;
const SUPPRESS_TTL: Duration = Duration::from_secs(3);
const MAX_TEXT_BYTES: usize = 1024 * 1024;
const THUMB_MAX_W: u32 = 160;
const THUMB_MAX_H: u32 = 120;
const PASTE_FOCUS_DELAY_MS: u64 = 80;
const RESTORE_DELAY_MS: u64 = 200;

#[derive(Default)]
pub struct ClipboardRuntime {
    pub paused: AtomicBool,
    pub suppress: Mutex<Vec<(String, Instant)>>,
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn to_hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(out, "{byte:02x}");
    }
    out
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    to_hex(&hasher.finalize())
}

pub fn clipboard_images_dir(app: &AppHandle) -> Result<PathBuf, AppError> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| AppError::Internal(format!("无法解析应用数据目录：{e}")))?;
    Ok(dir.join("clipboard").join("images"))
}

fn thumb_name_for(blob_name: &str) -> String {
    match blob_name.strip_suffix(".png") {
        Some(stem) => format!("{stem}.thumb.png"),
        None => format!("{blob_name}.thumb.png"),
    }
}

fn remove_row_files(images_dir: &Path, row: &ClipboardRow) {
    if let Some(blob) = &row.blob_path {
        let _ = std::fs::remove_file(images_dir.join(blob));
        let _ = std::fs::remove_file(images_dir.join(thumb_name_for(blob)));
    }
}

fn thumb_data_url(images_dir: &Path, blob_name: &str) -> Option<String> {
    let bytes = std::fs::read(images_dir.join(thumb_name_for(blob_name))).ok()?;
    Some(format!(
        "data:image/png;base64,{}",
        base64::engine::general_purpose::STANDARD.encode(bytes)
    ))
}

pub fn row_to_item(row: &ClipboardRow, images_dir: &Path) -> ClipboardItem {
    let thumb = if row.kind == ClipboardKind::Image {
        row.blob_path
            .as_deref()
            .and_then(|blob| thumb_data_url(images_dir, blob))
    } else {
        None
    };
    ClipboardItem {
        id: row.id,
        kind: row.kind,
        text: row.text.clone(),
        width: row.width,
        height: row.height,
        byte_size: row.byte_size,
        source_app: row.source_app.clone(),
        source_app_id: row.source_app_id.clone(),
        created_at: row.created_at,
        pinned: row.pinned,
        thumb_data_url: thumb,
    }
}

pub fn list_items(app: &AppHandle, limit: i64) -> Result<Vec<ClipboardItem>, AppError> {
    let rows = {
        let db = app.state::<Db>();
        let conn = db.lock()?;
        clipboard_repo::list_recent(&conn, limit.clamp(1, 1000))?
    };
    let images_dir = clipboard_images_dir(app).unwrap_or_default();
    Ok(rows.iter().map(|row| row_to_item(row, &images_dir)).collect())
}

/// 供统一检索使用：取最近 500 条并附带缩略图数据。
pub fn search_items(app: &AppHandle) -> Result<Vec<ClipboardItem>, AppError> {
    list_items(app, 500)
}

fn suppress(runtime: &ClipboardRuntime, hash: &str) {
    if let Ok(mut guard) = runtime.suppress.lock() {
        let now = Instant::now();
        guard.retain(|(_, at)| now.duration_since(*at) < SUPPRESS_TTL);
        guard.push((hash.to_string(), now));
    }
}

fn consume_suppressed(runtime: &ClipboardRuntime, hash: &str) -> bool {
    if let Ok(mut guard) = runtime.suppress.lock() {
        let now = Instant::now();
        guard.retain(|(_, at)| now.duration_since(*at) < SUPPRESS_TTL);
        if let Some(pos) = guard.iter().position(|(expected, _)| expected == hash) {
            guard.remove(pos);
            return true;
        }
    }
    false
}

pub fn is_paused(runtime: &ClipboardRuntime) -> bool {
    runtime.paused.load(Ordering::Relaxed)
}

pub fn set_paused(runtime: &ClipboardRuntime, paused: bool) {
    runtime.paused.store(paused, Ordering::Relaxed);
}

fn emit_changed(app: &AppHandle, reason: &str, id: Option<i64>) {
    let _ = app.emit(
        "clipboard://changed",
        ClipboardChangedEvent {
            reason: reason.to_string(),
            id,
        },
    );
}

fn prune_and_cleanup(app: &AppHandle, conn: &Connection) -> Result<(), AppError> {
    let removed = clipboard_repo::prune(
        conn,
        MAX_TEXT_ITEMS,
        MAX_IMAGE_BYTES,
        RETENTION_MS,
        now_ms(),
    )?;
    if !removed.is_empty() {
        if let Ok(dir) = clipboard_images_dir(app) {
            for row in &removed {
                remove_row_files(&dir, row);
            }
        }
    }
    Ok(())
}

fn hash_pixels(width: i64, height: i64, raw: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(width.to_le_bytes());
    hasher.update(height.to_le_bytes());
    hasher.update(raw);
    to_hex(&hasher.finalize())
}

fn encode_png(image: &image::DynamicImage) -> Result<Vec<u8>, AppError> {
    use image::ImageFormat;
    let mut buffer = std::io::Cursor::new(Vec::new());
    image
        .write_to(&mut buffer, ImageFormat::Png)
        .map_err(|e| AppError::Internal(format!("图片编码失败：{e}")))?;
    Ok(buffer.into_inner())
}

/// 剪贴板变化入口（由 watcher 线程调用）：读取内容 → 隐私过滤 → 自身写回抑制 → 落库 → 清理 → 广播。
pub fn handle_clipboard_change(app: &AppHandle) -> Result<(), AppError> {
    let runtime = app.state::<ClipboardRuntime>();
    if is_paused(&runtime) {
        return Ok(());
    }

    let ctx = ClipboardContext::new()
        .map_err(|e| AppError::Internal(format!("剪贴板不可用：{e}")))?;
    let formats = ctx.available_formats().unwrap_or_default();
    let (source_app, source_app_id) = platform::frontmost_app();
    if filter::classify(&formats, source_app_id.as_deref()) != SkipReason::None {
        return Ok(());
    }

    if let Ok(text) = ctx.get_text() {
        if !text.trim().is_empty() && text.len() <= MAX_TEXT_BYTES {
            let hash = sha256_hex(text.as_bytes());
            if consume_suppressed(&runtime, &hash) {
                return Ok(());
            }
            let id = {
                let db = app.state::<Db>();
                let conn = db.lock()?;
                let (id, _) = clipboard_repo::upsert_text(
                    &conn,
                    &text,
                    &hash,
                    source_app.as_deref(),
                    source_app_id.as_deref(),
                    now_ms(),
                )?;
                prune_and_cleanup(app, &conn)?;
                id
            };
            emit_changed(app, "added", Some(id));
            return Ok(());
        }
    }

    let looks_image = formats.iter().any(|format| {
        let lower = format.to_lowercase();
        lower.contains("png")
            || lower.contains("tiff")
            || lower.contains("image")
            || lower.contains("dib")
            || lower.contains("bitmap")
    });
    if looks_image || formats.is_empty() {
        if let Ok(image) = ctx.get_image() {
            if !image.is_empty() {
                if let Some(id) = capture_image(
                    app,
                    &runtime,
                    &image,
                    source_app.as_deref(),
                    source_app_id.as_deref(),
                )? {
                    emit_changed(app, "added", Some(id));
                }
            }
        }
    }
    Ok(())
}

fn capture_image(
    app: &AppHandle,
    runtime: &ClipboardRuntime,
    image: &RustImageData,
    source_app: Option<&str>,
    source_app_id: Option<&str>,
) -> Result<Option<i64>, AppError> {
    let rgba = image
        .to_rgba8()
        .map_err(|e| AppError::Internal(format!("图片转换失败：{e}")))?;
    let width = rgba.width() as i64;
    let height = rgba.height() as i64;
    let hash = hash_pixels(width, height, rgba.as_raw());
    if consume_suppressed(runtime, &hash) {
        return Ok(None);
    }

    let images_dir = clipboard_images_dir(app)?;
    std::fs::create_dir_all(&images_dir)?;
    let dynamic = image::DynamicImage::ImageRgba8(rgba);
    let png_bytes = encode_png(&dynamic)?;
    let thumb_bytes = encode_png(&dynamic.thumbnail(THUMB_MAX_W, THUMB_MAX_H))?;
    let file_id = Uuid::new_v4();
    let blob_name = format!("{file_id}.png");
    let thumb_name = format!("{file_id}.thumb.png");
    std::fs::write(images_dir.join(&blob_name), &png_bytes)?;
    std::fs::write(images_dir.join(&thumb_name), &thumb_bytes)?;

    let result = {
        let db = app.state::<Db>();
        let conn = db.lock()?;
        let result = clipboard_repo::upsert_image(
            &conn,
            &hash,
            &blob_name,
            width,
            height,
            png_bytes.len() as i64,
            source_app,
            source_app_id,
            now_ms(),
        )?;
        prune_and_cleanup(app, &conn)?;
        result
    };
    if !result.1 {
        // 同 hash 已存在：丢弃本次生成的副本
        let _ = std::fs::remove_file(images_dir.join(&blob_name));
        let _ = std::fs::remove_file(images_dir.join(&thumb_name));
    }
    Ok(Some(result.0))
}

fn write_row_to_clipboard(
    app: &AppHandle,
    ctx: &ClipboardContext,
    row: &ClipboardRow,
) -> Result<(), AppError> {
    match row.kind {
        ClipboardKind::Text => {
            ctx.set_text(row.text.clone().unwrap_or_default())
                .map_err(|e| AppError::Internal(format!("写入剪贴板失败：{e}")))?;
        }
        ClipboardKind::Image => {
            let dir = clipboard_images_dir(app)?;
            let blob = row
                .blob_path
                .clone()
                .ok_or_else(|| AppError::Internal("图片记录缺少文件".into()))?;
            let bytes = std::fs::read(dir.join(blob))?;
            let image = RustImageData::from_bytes(&bytes)
                .map_err(|e| AppError::Internal(format!("读取图片失败：{e}")))?;
            ctx.set_image(image)
                .map_err(|e| AppError::Internal(format!("写入剪贴板失败：{e}")))?;
        }
    }
    Ok(())
}

enum PreviousClipboard {
    Text(String, String),
    Image(RustImageData, String),
}

fn snapshot_clipboard(ctx: &ClipboardContext) -> Option<PreviousClipboard> {
    if let Ok(text) = ctx.get_text() {
        if !text.trim().is_empty() && text.len() <= MAX_TEXT_BYTES {
            let hash = sha256_hex(text.as_bytes());
            return Some(PreviousClipboard::Text(text, hash));
        }
    }
    if let Ok(image) = ctx.get_image() {
        if !image.is_empty() {
            if let Ok(rgba) = image.to_rgba8() {
                let hash = hash_pixels(rgba.width() as i64, rgba.height() as i64, rgba.as_raw());
                return Some(PreviousClipboard::Image(image, hash));
            }
        }
    }
    None
}

/// 粘贴完成后把剪贴板恢复成粘贴前的内容（Paste / Alfred 的做法），并抑制 watcher 回环。
fn restore_clipboard(
    ctx: &ClipboardContext,
    previous: Option<PreviousClipboard>,
    runtime: &ClipboardRuntime,
) {
    match previous {
        Some(PreviousClipboard::Text(text, hash)) => {
            suppress(runtime, &hash);
            let _ = ctx.set_text(text);
        }
        Some(PreviousClipboard::Image(image, hash)) => {
            suppress(runtime, &hash);
            let _ = ctx.set_image(image);
        }
        None => {
            let _ = ctx.clear();
        }
    }
}

/// 把历史条目写回剪贴板；mode = "paste" 时隐藏启动器并模拟 Cmd+V / Ctrl+V，
/// 粘贴完成后恢复剪贴板原内容。
/// 未授予辅助功能权限（macOS）时不隐藏窗口，返回 pasted=false 由前端提示降级为“已复制”。
pub fn paste_item(app: &AppHandle, id: i64, mode: &str) -> Result<ClipboardPasteResult, AppError> {
    let row = {
        let db = app.state::<Db>();
        let conn = db.lock()?;
        clipboard_repo::get(&conn, id)?
            .ok_or_else(|| AppError::NotFound("剪贴板记录不存在".into()))?
    };
    let ctx = ClipboardContext::new()
        .map_err(|e| AppError::Internal(format!("剪贴板不可用：{e}")))?;
    let runtime = app.state::<ClipboardRuntime>();

    let mut permission_granted = platform::is_accessibility_trusted();
    if mode != "paste" {
        write_row_to_clipboard(app, &ctx, &row)?;
        if let Some(hash) = &row.text_hash {
            suppress(&runtime, hash);
        }
        return Ok(ClipboardPasteResult {
            pasted: false,
            permission_granted,
        });
    }

    if !permission_granted {
        // 触发系统授权弹窗（把 Lumo 登记进辅助功能列表）；仍未授权则降级为仅复制
        permission_granted = platform::prompt_accessibility_permission();
    }
    if !permission_granted {
        write_row_to_clipboard(app, &ctx, &row)?;
        if let Some(hash) = &row.text_hash {
            suppress(&runtime, hash);
        }
        return Ok(ClipboardPasteResult {
            pasted: false,
            permission_granted: false,
        });
    }

    let previous = snapshot_clipboard(&ctx);
    write_row_to_clipboard(app, &ctx, &row)?;
    if let Some(hash) = &row.text_hash {
        suppress(&runtime, hash);
    }

    // 先隐藏启动器，让焦点回到之前的应用；再模拟粘贴（参考 asyar simulate_paste 流程）
    window::hide_launcher(app);
    std::thread::sleep(Duration::from_millis(PASTE_FOCUS_DELAY_MS));
    platform::simulate_paste()?;
    // 等目标应用完成粘贴后再恢复剪贴板原内容
    std::thread::sleep(Duration::from_millis(RESTORE_DELAY_MS));
    restore_clipboard(&ctx, previous, &runtime);

    Ok(ClipboardPasteResult {
        pasted: true,
        permission_granted: true,
    })
}

pub fn toggle_pin(app: &AppHandle, id: i64) -> Result<ClipboardItem, AppError> {
    let updated = {
        let db = app.state::<Db>();
        let conn = db.lock()?;
        let Some(mut row) = clipboard_repo::get(&conn, id)? else {
            return Err(AppError::NotFound("剪贴板记录不存在".into()));
        };
        let next = !row.pinned;
        clipboard_repo::set_pinned(&conn, id, next)?;
        row.pinned = next;
        row
    };
    emit_changed(app, "pinned", Some(id));
    let images_dir = clipboard_images_dir(app).unwrap_or_default();
    Ok(row_to_item(&updated, &images_dir))
}

pub fn delete_item(app: &AppHandle, id: i64) -> Result<(), AppError> {
    let removed = {
        let db = app.state::<Db>();
        let conn = db.lock()?;
        clipboard_repo::delete(&conn, id)?
    };
    let Some(row) = removed else {
        return Err(AppError::NotFound("剪贴板记录不存在".into()));
    };
    if let Ok(dir) = clipboard_images_dir(app) {
        remove_row_files(&dir, &row);
    }
    emit_changed(app, "deleted", Some(id));
    Ok(())
}

pub fn clear_history(app: &AppHandle) -> Result<(), AppError> {
    let removed = {
        let db = app.state::<Db>();
        let conn = db.lock()?;
        clipboard_repo::clear_unpinned(&conn)?
    };
    if let Ok(dir) = clipboard_images_dir(app) {
        for row in &removed {
            remove_row_files(&dir, row);
        }
    }
    emit_changed(app, "cleared", None);
    Ok(())
}

pub fn image_data_url(app: &AppHandle, id: i64) -> Result<String, AppError> {
    let row = {
        let db = app.state::<Db>();
        let conn = db.lock()?;
        clipboard_repo::get(&conn, id)?
            .ok_or_else(|| AppError::NotFound("剪贴板记录不存在".into()))?
    };
    if row.kind != ClipboardKind::Image {
        return Err(AppError::Validation("该记录不是图片".into()));
    }
    let blob = row
        .blob_path
        .ok_or_else(|| AppError::Internal("图片记录缺少文件".into()))?;
    let bytes = std::fs::read(clipboard_images_dir(app)?.join(blob))?;
    Ok(format!(
        "data:image/png;base64,{}",
        base64::engine::general_purpose::STANDARD.encode(bytes)
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_matches_known_vector() {
        // sha256("abc")
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn suppress_is_one_shot_and_matches_hash() {
        let runtime = ClipboardRuntime::default();
        suppress(&runtime, "hash-a");
        assert!(!consume_suppressed(&runtime, "hash-b"));
        assert!(consume_suppressed(&runtime, "hash-a"));
        assert!(!consume_suppressed(&runtime, "hash-a"), "one-shot");
    }

    #[test]
    fn suppress_handles_multiple_hashes() {
        let runtime = ClipboardRuntime::default();
        suppress(&runtime, "item-hash");
        suppress(&runtime, "restore-hash");
        assert!(consume_suppressed(&runtime, "restore-hash"));
        assert!(consume_suppressed(&runtime, "item-hash"));
        assert!(!consume_suppressed(&runtime, "restore-hash"));
    }

    #[test]
    fn thumb_name_derivation() {
        assert_eq!(thumb_name_for("abc.png"), "abc.thumb.png");
        assert_eq!(thumb_name_for("abc"), "abc.thumb.png");
    }
}
