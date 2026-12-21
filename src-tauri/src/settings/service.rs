use rusqlite::Connection;
use serde::Deserialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::error::AppError;
use crate::storage::db::Db;
use crate::storage::settings_repo;
use crate::window;

use super::schema::{AppSettings, GeneralSettings};

const KEY_HIDE_ON_BLUR: &str = "general.hideOnBlur";

pub fn load_settings(conn: &Connection) -> Result<AppSettings, AppError> {
    Ok(AppSettings {
        general: GeneralSettings {
            hotkey: window::launcher_hotkey_label().to_string(),
            hide_on_blur: hide_on_blur_enabled(conn),
        },
    })
}

pub fn get_settings(app: &AppHandle) -> Result<AppSettings, AppError> {
    let db = app.state::<Db>();
    let conn = db.lock()?;
    load_settings(&conn)
}

/// 失焦隐藏开关（默认开启）。供窗口失焦事件与设置读取共用。
pub fn hide_on_blur_enabled(conn: &Connection) -> bool {
    settings_repo::get(conn, KEY_HIDE_ON_BLUR)
        .map(|value| value.as_deref() != Some("0"))
        .unwrap_or(true)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct GeneralPatch {
    #[serde(default)]
    hide_on_blur: Option<bool>,
}

/// 按分区更新设置：校验 → 落库 → 广播 `settings://changed` → 返回最新完整设置。
pub fn update_section(
    app: &AppHandle,
    section: &str,
    patch: serde_json::Value,
) -> Result<AppSettings, AppError> {
    match section {
        "general" => {
            let patch: GeneralPatch = serde_json::from_value(patch)
                .map_err(|e| AppError::Validation(format!("设置参数不合法：{e}")))?;
            let settings = {
                let db = app.state::<Db>();
                let conn = db.lock()?;
                if let Some(hide_on_blur) = patch.hide_on_blur {
                    settings_repo::set(&conn, KEY_HIDE_ON_BLUR, if hide_on_blur { "1" } else { "0" })?;
                }
                load_settings(&conn)?
            };
            let _ = app.emit("settings://changed", settings.clone());
            Ok(settings)
        }
        other => Err(AppError::Validation(format!("暂不支持的设置分区：{other}"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::db::open_in_memory;

    #[test]
    fn load_settings_defaults_hide_on_blur_on() {
        let conn = open_in_memory().unwrap();
        let settings = load_settings(&conn).unwrap();
        assert!(settings.general.hide_on_blur);
        assert!(!settings.general.hotkey.is_empty());
        assert!(hide_on_blur_enabled(&conn));
    }

    #[test]
    fn hide_on_blur_setting_round_trips() {
        let conn = open_in_memory().unwrap();
        settings_repo::set(&conn, KEY_HIDE_ON_BLUR, "0").unwrap();
        assert!(!load_settings(&conn).unwrap().general.hide_on_blur);
        assert!(!hide_on_blur_enabled(&conn));
        settings_repo::set(&conn, KEY_HIDE_ON_BLUR, "1").unwrap();
        assert!(load_settings(&conn).unwrap().general.hide_on_blur);
    }
}
