use tauri::{AppHandle, State};

use crate::error::AppError;
use crate::format::model::{FormatRequest, FormatResult, FormatToolKind};
use crate::storage::db::Db;

#[tauri::command]
pub fn format_text(
    kind: FormatToolKind,
    input: String,
    minify: bool,
    db: State<'_, Db>,
) -> Result<FormatResult, AppError> {
    let config = {
        let conn = db.lock()?;
        crate::settings::service::load_format_config(&conn)?
    };
    crate::format::format_text(FormatRequest {
        kind,
        input,
        minify,
        config,
    })
}

#[tauri::command]
pub fn format_json_escape(input: String, mode: String) -> Result<String, AppError> {
    match mode.as_str() {
        "escape" => Ok(crate::format::json::escape(&input)),
        "unescape" => Ok(crate::format::json::unescape(&input)),
        _ => Err(AppError::Validation(format!("不支持的转义模式：{mode}"))),
    }
}

#[tauri::command]
pub fn format_clipboard_write(text: String, app: AppHandle) -> Result<(), AppError> {
    crate::clipboard::service::copy_text_silently(&app, &text)
}
