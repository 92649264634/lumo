use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, Theme};
use uuid::Uuid;

use crate::error::AppError;
use crate::storage::db::Db;
use crate::storage::{settings_repo, themes_repo};

use super::model::*;
use super::presets;
use super::resolve;

const KEY_MODE: &str = "appearance.mode";
const KEY_DARK: &str = "appearance.darkThemeId";
const KEY_LIGHT: &str = "appearance.lightThemeId";
const KEY_ACCENT: &str = "appearance.accent";

pub struct ThemeRuntime {
    system_base: Mutex<ThemeBase>,
}

impl ThemeRuntime {
    pub fn new(system_base: ThemeBase) -> Self {
        Self {
            system_base: Mutex::new(system_base),
        }
    }

    fn system_base(&self) -> ThemeBase {
        *self
            .system_base
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub fn set_system_base(&self, base: ThemeBase) {
        if let Ok(mut guard) = self.system_base.lock() {
            *guard = base;
        }
    }
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

struct Preferences {
    mode: ThemeMode,
    dark_theme_id: String,
    light_theme_id: String,
    accent: Option<String>,
}

fn load_preferences(conn: &rusqlite::Connection) -> Result<Preferences, AppError> {
    let mode = settings_repo::get(conn, KEY_MODE)?
        .and_then(|value| ThemeMode::parse(&value))
        .unwrap_or(ThemeMode::System);
    let dark_theme_id = settings_repo::get(conn, KEY_DARK)?
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| presets::default_id_for(ThemeBase::Dark).to_string());
    let light_theme_id = settings_repo::get(conn, KEY_LIGHT)?
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| presets::default_id_for(ThemeBase::Light).to_string());
    let accent = settings_repo::get(conn, KEY_ACCENT)?.filter(|value| !value.trim().is_empty());
    Ok(Preferences {
        mode,
        dark_theme_id,
        light_theme_id,
        accent,
    })
}

fn all_themes(conn: &rusqlite::Connection) -> Result<Vec<ThemeDefinition>, AppError> {
    let mut themes = presets::builtin_themes();
    themes.append(&mut themes_repo::list(conn)?);
    Ok(themes)
}

pub fn theme_state(app: &AppHandle) -> Result<ThemeState, AppError> {
    let runtime = app.state::<ThemeRuntime>();
    let system_base = runtime.system_base();
    let db = app.state::<Db>();
    let conn = db.lock()?;
    let prefs = load_preferences(&conn)?;
    let themes = all_themes(&conn)?;
    let active = resolve::resolve(
        prefs.mode,
        system_base,
        &prefs.dark_theme_id,
        &prefs.light_theme_id,
        prefs.accent.as_deref(),
        &themes,
    );
    Ok(ThemeState {
        mode: prefs.mode,
        system_base,
        dark_theme_id: prefs.dark_theme_id,
        light_theme_id: prefs.light_theme_id,
        accent: prefs.accent,
        active,
        themes,
    })
}

fn tauri_theme_for(base: ThemeBase) -> Theme {
    if base == ThemeBase::Light {
        Theme::Light
    } else {
        Theme::Dark
    }
}

fn apply_window_theme(app: &AppHandle, theme: &ResolvedTheme, mode: ThemeMode) {
    let theme_opt = if mode == ThemeMode::System {
        None
    } else {
        Some(tauri_theme_for(theme.base))
    };
    for label in ["main", "clipboard", "settings"] {
        if let Some(window) = app.get_webview_window(label) {
            let _ = window.set_theme(theme_opt);
        }
    }
}

fn apply_material_async(app: &AppHandle, theme: &ResolvedTheme) {
    let windows: Vec<_> = ["main", "clipboard"]
        .iter()
        .filter_map(|label| app.get_webview_window(label))
        .collect();
    if windows.is_empty() {
        return;
    }
    let material = theme.material;
    let _ = app.run_on_main_thread(move || {
        for window in windows {
            if let Err(err) = crate::platform::chrome::apply_launcher_material(&window, material) {
                log::warn!("apply launcher material failed ({}): {err}", window.label());
            }
        }
    });
}

fn broadcast(app: &AppHandle, active: &ResolvedTheme) {
    apply_material_async(app, active);
    let _ = app.emit("theme://changed", active.clone());
}

/// 启动时应用当前主题（setup 在主线程调用，可直接同步应用材质）。
pub fn apply_initial(app: &AppHandle) -> Result<(), AppError> {
    let state = theme_state(app)?;
    apply_window_theme(app, &state.active, state.mode);
    for label in ["main", "clipboard"] {
        if let Some(window) = app.get_webview_window(label) {
            if let Err(err) =
                crate::platform::chrome::apply_launcher_material(&window, state.active.material)
            {
                log::warn!("apply initial material failed ({label}): {err}");
            }
        }
    }
    let _ = app.emit("theme://changed", state.active);
    Ok(())
}

/// 新建的设置窗口沿用当前主题的明暗外观（CSS 变量由前端 themeStore 初始化时应用）。
pub fn apply_to_new_window(window: &tauri::WebviewWindow, app: &AppHandle) -> Result<(), AppError> {
    let state = theme_state(app)?;
    let theme_opt = if state.mode == ThemeMode::System {
        None
    } else {
        Some(tauri_theme_for(state.active.base))
    };
    let _ = window.set_theme(theme_opt);
    Ok(())
}

pub fn set_preferences(
    app: &AppHandle,
    input: &ThemePreferencesInput,
) -> Result<ThemeState, AppError> {
    let dark_id = input.dark_theme_id.trim().to_string();
    let light_id = input.light_theme_id.trim().to_string();
    if dark_id.is_empty() || light_id.is_empty() {
        return Err(AppError::Validation("主题 ID 不能为空".into()));
    }
    let accent = input
        .accent
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    if let Some(value) = &accent {
        if !resolve::is_valid_color(value) {
            return Err(AppError::Validation(format!(
                "强调色不是合法的颜色值：{value}"
            )));
        }
    }
    {
        let db = app.state::<Db>();
        let conn = db.lock()?;
        settings_repo::set(&conn, KEY_MODE, input.mode.as_str())?;
        settings_repo::set(&conn, KEY_DARK, &dark_id)?;
        settings_repo::set(&conn, KEY_LIGHT, &light_id)?;
        match &accent {
            Some(value) => settings_repo::set(&conn, KEY_ACCENT, value)?,
            None => settings_repo::delete(&conn, KEY_ACCENT)?,
        }
    }
    if input.mode == ThemeMode::System {
        // 切回跟随系统：清掉之前强制的窗口外观，让系统事件接管
        for label in ["main", "clipboard", "settings"] {
            if let Some(window) = app.get_webview_window(label) {
                let _ = window.set_theme(None);
            }
        }
    }
    let state = theme_state(app)?;
    apply_window_theme(app, &state.active, state.mode);
    broadcast(app, &state.active);
    Ok(state)
}

pub fn save_custom(app: &AppHandle, input: &ThemeCustomInput) -> Result<ThemeState, AppError> {
    let name = input.name.trim().to_string();
    if name.is_empty() {
        return Err(AppError::Validation("主题名称不能为空".into()));
    }
    resolve::validate_tokens(&input.tokens).map_err(AppError::Validation)?;

    {
        let db = app.state::<Db>();
        let conn = db.lock()?;
        let id = match &input.id {
            Some(existing) if !existing.trim().is_empty() => {
                if presets::builtin_themes()
                    .iter()
                    .any(|theme| &theme.id == existing)
                {
                    return Err(AppError::Validation("内置主题不可修改".into()));
                }
                if themes_repo::get(&conn, existing)?.is_none() {
                    return Err(AppError::NotFound("自定义主题不存在".into()));
                }
                existing.clone()
            }
            _ => Uuid::new_v4().to_string(),
        };
        let theme = ThemeDefinition {
            id,
            name,
            base: input.base,
            material: input.material,
            tokens: input.tokens.clone(),
            builtin: false,
        };
        themes_repo::upsert(&conn, &theme, now_ms())?;
    }
    let state = theme_state(app)?;
    apply_window_theme(app, &state.active, state.mode);
    broadcast(app, &state.active);
    Ok(state)
}

pub fn delete_custom(app: &AppHandle, id: &str) -> Result<ThemeState, AppError> {
    if presets::builtin_themes().iter().any(|theme| theme.id == id) {
        return Err(AppError::Validation("内置主题不可删除".into()));
    }
    {
        let db = app.state::<Db>();
        let conn = db.lock()?;
        if !themes_repo::delete(&conn, id)? {
            return Err(AppError::NotFound("自定义主题不存在".into()));
        }
        let prefs = load_preferences(&conn)?;
        if prefs.dark_theme_id == id {
            settings_repo::set(&conn, KEY_DARK, presets::default_id_for(ThemeBase::Dark))?;
        }
        if prefs.light_theme_id == id {
            settings_repo::set(&conn, KEY_LIGHT, presets::default_id_for(ThemeBase::Light))?;
        }
    }
    let state = theme_state(app)?;
    apply_window_theme(app, &state.active, state.mode);
    broadcast(app, &state.active);
    Ok(state)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ThemeExportPayload {
    version: u32,
    themes: Vec<ThemeExportItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ThemeExportItem {
    name: String,
    base: ThemeBase,
    material: ThemeMaterial,
    tokens: ThemeTokens,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ThemeImportResult {
    pub state: ThemeState,
    pub imported: usize,
}

pub fn export_json(app: &AppHandle) -> Result<String, AppError> {
    let db = app.state::<Db>();
    let conn = db.lock()?;
    let customs = themes_repo::list(&conn)?;
    let payload = ThemeExportPayload {
        version: 1,
        themes: customs
            .into_iter()
            .map(|theme| ThemeExportItem {
                name: theme.name,
                base: theme.base,
                material: theme.material,
                tokens: theme.tokens,
            })
            .collect(),
    };
    serde_json::to_string_pretty(&payload)
        .map_err(|e| AppError::Internal(format!("导出序列化失败：{e}")))
}

pub fn import_json(app: &AppHandle, json: &str) -> Result<ThemeImportResult, AppError> {
    let payload: ThemeExportPayload = serde_json::from_str(json)
        .map_err(|e| AppError::Validation(format!("导入文件不是合法的 JSON：{e}")))?;
    if payload.version != 1 {
        return Err(AppError::Validation(format!(
            "不支持的导出版本：{}",
            payload.version
        )));
    }
    let mut imported = 0;
    {
        let db = app.state::<Db>();
        let conn = db.lock()?;
        let now = now_ms();
        for item in payload.themes {
            let name = item.name.trim().to_string();
            if name.is_empty() {
                continue;
            }
            resolve::validate_tokens(&item.tokens).map_err(AppError::Validation)?;
            let theme = ThemeDefinition {
                id: Uuid::new_v4().to_string(),
                name,
                base: item.base,
                material: item.material,
                tokens: item.tokens,
                builtin: false,
            };
            themes_repo::upsert(&conn, &theme, now)?;
            imported += 1;
        }
    }
    let state = theme_state(app)?;
    broadcast(app, &state.active);
    Ok(ThemeImportResult { state, imported })
}

/// 外部数据变更（如文件夹同步拉取了新主题）后重新解析并广播。
pub fn refresh_after_external_change(app: &AppHandle) -> Result<(), AppError> {
    let state = theme_state(app)?;
    apply_window_theme(app, &state.active, state.mode);
    broadcast(app, &state.active);
    Ok(())
}

/// 系统明暗切换事件：只在「跟随系统」模式下生效并广播。
pub fn handle_system_theme_changed(app: &AppHandle, theme: Theme) {
    let base = if theme == Theme::Light {
        ThemeBase::Light
    } else {
        ThemeBase::Dark
    };
    let mode = {
        let db = app.state::<Db>();
        let Ok(conn) = db.lock() else { return };
        match load_preferences(&conn) {
            Ok(prefs) => prefs.mode,
            Err(_) => return,
        }
    };
    if mode != ThemeMode::System {
        // 强制明暗模式下 window.set_theme 也会触发该事件，忽略之
        return;
    }
    let runtime = app.state::<ThemeRuntime>();
    runtime.set_system_base(base);
    if let Ok(state) = theme_state(app) {
        broadcast(app, &state.active);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // 便于测试直接校验持久化读写往返（不依赖 Tauri）
    #[test]
    fn preferences_round_trip_in_sqlite() {
        let conn = crate::storage::db::open_in_memory().unwrap();
        settings_repo::set(&conn, KEY_MODE, "light").unwrap();
        settings_repo::set(&conn, KEY_DARK, "builtin:midnight").unwrap();
        settings_repo::set(&conn, KEY_ACCENT, "#ff8800").unwrap();
        let prefs = load_preferences(&conn).unwrap();
        assert_eq!(prefs.mode, ThemeMode::Light);
        assert_eq!(prefs.dark_theme_id, "builtin:midnight");
        assert_eq!(prefs.light_theme_id, "builtin:frost");
        assert_eq!(prefs.accent.as_deref(), Some("#ff8800"));

        settings_repo::delete(&conn, KEY_ACCENT).unwrap();
        let prefs = load_preferences(&conn).unwrap();
        assert!(prefs.accent.is_none());
    }
}
