use std::sync::atomic::{AtomicBool, Ordering};

use rusqlite::Connection;
use serde::Deserialize;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut};

use crate::error::AppError;
use crate::storage::db::Db;
use crate::storage::settings_repo;
use crate::window;

use super::schema::{
    AppSettings, AppearanceSettings, ApplicationsSettings, ClipboardSettings, FormatConfig,
    GeneralSettings, UpdateSettings,
};

pub const KEY_HOTKEY: &str = "general.hotkey";
pub const KEY_CLIPBOARD_HOTKEY: &str = "general.clipboardHotkey";
pub const KEY_SETTINGS_HOTKEY: &str = "general.settingsHotkey";
pub const KEY_HIDE_ON_BLUR: &str = "general.hideOnBlur";
pub const KEY_LAUNCH_SCREEN: &str = "general.launchScreen";
pub const KEY_VERTICAL_POSITION: &str = "general.verticalPosition";
pub const KEY_WINDOW_WIDTH: &str = "general.windowWidth";
pub const KEY_MAX_ROWS: &str = "general.maxRows";
pub const KEY_HIDE_AFTER_ACTION: &str = "general.hideAfterAction";
pub const KEY_LANGUAGE: &str = "general.language";

pub const KEY_APP_OPACITY: &str = "appearance.windowOpacity";
pub const KEY_APP_DENSITY: &str = "appearance.listDensity";
pub const KEY_APP_ROW_HEIGHT: &str = "appearance.customRowHeight";
pub const KEY_APP_ICON_SIZE: &str = "appearance.customIconSize";
pub const KEY_APP_FONT_SIZE: &str = "appearance.customFontSize";
pub const KEY_APP_TWO_LINE: &str = "appearance.customTwoLine";
pub const KEY_APP_REDUCE_MOTION: &str = "appearance.reduceMotion";

pub const KEY_CLIP_MAX_TEXT_ITEMS: &str = "clipboard.maxTextItems";
pub const KEY_CLIP_MAX_IMAGE_MB: &str = "clipboard.maxImageMb";
pub const KEY_CLIP_RETENTION_DAYS: &str = "clipboard.retentionDays";
pub const KEY_CLIP_CAPTURE_IMAGES: &str = "clipboard.captureImages";
pub const KEY_CLIP_MAX_TEXT_KB: &str = "clipboard.maxTextKb";
pub const KEY_CLIP_IGNORE_APPS: &str = "clipboard.ignoreApps";
pub const KEY_CLIP_AUTO_PASTE: &str = "clipboard.autoPaste";
pub const KEY_CLIP_RESTORE_CLIPBOARD: &str = "clipboard.restoreClipboard";

pub const KEY_APPLICATIONS_SCOPES: &str = "applications.scopes";
pub const KEY_APPLICATIONS_DEEP_SEARCH: &str = "applications.deepSearch";
pub const KEY_APPLICATIONS_DISABLED: &str = "applications.disabled";

pub const KEY_UPDATE_AUTO_CHECK: &str = "update.autoCheck";
pub const KEY_UPDATE_NOTIFY_ON_UPDATE: &str = "update.notifyOnUpdate";
pub const KEY_UPDATE_SHOW_RELEASE_NOTES: &str = "update.showReleaseNotes";
pub const KEY_UPDATE_CHANNEL: &str = "update.channel";
pub const KEY_UPDATE_DOWNLOAD_ROUTE: &str = "update.downloadRoute";
pub const KEY_UPDATE_PROXY: &str = "update.proxy";

pub const KEY_FORMAT_INDENT: &str = "format.indent";
pub const KEY_FORMAT_YAML_INDENT: &str = "format.yamlIndent";
pub const KEY_FORMAT_ARRAY_LAYOUT: &str = "format.arrayLayout";
pub const KEY_FORMAT_SORT_KEYS: &str = "format.sortKeys";
pub const KEY_FORMAT_REPAIR: &str = "format.repair";
pub const KEY_FORMAT_TRAILING_NEWLINE: &str = "format.trailingNewline";
pub const KEY_FORMAT_YAML_KEEP_COMMENTS: &str = "format.yamlKeepComments";
pub const KEY_FORMAT_JSON_VIEW: &str = "format.jsonView";

pub const DEFAULT_UPDATE_CHANNEL: &str = "stable";
pub const DEFAULT_UPDATE_DOWNLOAD_ROUTE: &str = "auto";
pub const DEFAULT_UPDATE_PROXY: &str = "gh-proxy.com";
pub const UPDATE_CHANNELS: [&str; 2] = ["stable", "beta"];
pub const UPDATE_DOWNLOAD_ROUTES: [&str; 3] = ["auto", "github", "proxy"];
pub const UPDATE_PROXIES: [&str; 1] = ["gh-proxy.com"];

pub const DEFAULT_MAX_TEXT_ITEMS: i64 = 500;
pub const DEFAULT_MAX_IMAGE_MB: i64 = 200;
pub const DEFAULT_RETENTION_DAYS: i64 = 7;
pub const DEFAULT_MAX_TEXT_KB: i64 = 1024;
pub const MIN_MAX_TEXT_ITEMS: i64 = 50;
pub const MAX_MAX_TEXT_ITEMS: i64 = 5000;
pub const MIN_MAX_IMAGE_MB: i64 = 50;
pub const MAX_MAX_IMAGE_MB: i64 = 2000;
pub const MIN_RETENTION_DAYS: i64 = 1;
pub const MAX_RETENTION_DAYS: i64 = 90;
pub const MIN_MAX_TEXT_KB: i64 = 1;
pub const MAX_MAX_TEXT_KB: i64 = 4096;

pub const DEFAULT_LAUNCH_SCREEN: &str = "cursor";
pub const DEFAULT_VERTICAL_POSITION: i64 = 18;
pub const DEFAULT_WINDOW_WIDTH: i64 = 720;
pub const DEFAULT_MAX_ROWS: i64 = 10;
pub const DEFAULT_LANGUAGE: &str = "zh-CN";
pub const MIN_VERTICAL_POSITION: i64 = 5;
pub const MAX_VERTICAL_POSITION: i64 = 50;
pub const MIN_WINDOW_WIDTH: i64 = 480;
pub const MAX_WINDOW_WIDTH: i64 = 900;
pub const MIN_MAX_ROWS: i64 = 4;
pub const MAX_MAX_ROWS: i64 = 20;

pub const DEFAULT_WINDOW_OPACITY: i64 = 100;
pub const MIN_WINDOW_OPACITY: i64 = 60;
pub const MAX_WINDOW_OPACITY: i64 = 100;
pub const DEFAULT_DENSITY: &str = "balanced";
pub const DEFAULT_CUSTOM_ROW_HEIGHT: i64 = 42;
pub const MIN_CUSTOM_ROW_HEIGHT: i64 = 28;
pub const MAX_CUSTOM_ROW_HEIGHT: i64 = 60;
pub const DEFAULT_CUSTOM_ICON_SIZE: i64 = 26;
pub const MIN_CUSTOM_ICON_SIZE: i64 = 16;
pub const MAX_CUSTOM_ICON_SIZE: i64 = 36;
pub const DEFAULT_CUSTOM_FONT_SIZE: i64 = 13;
pub const MIN_CUSTOM_FONT_SIZE: i64 = 11;
pub const MAX_CUSTOM_FONT_SIZE: i64 = 16;

fn clamp_setting(
    conn: &Connection,
    key: &str,
    default: i64,
    min: i64,
    max: i64,
) -> Result<i64, AppError> {
    Ok(settings_repo::get(conn, key)?
        .and_then(|value| value.trim().parse::<i64>().ok())
        .map(|value| value.clamp(min, max))
        .unwrap_or(default))
}

fn clean_string_list(list: Vec<String>) -> Vec<String> {
    let mut seen: Vec<String> = Vec::new();
    for raw in list {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        if !seen.iter().any(|item| item.eq_ignore_ascii_case(trimmed)) {
            seen.push(trimmed.to_string());
        }
    }
    seen
}

fn parse_string_list(raw: &str) -> Option<Vec<String>> {
    serde_json::from_str::<Vec<String>>(raw)
        .ok()
        .map(clean_string_list)
}

/// 启动器检索需要排除的禁用应用 ID 列表。
pub fn disabled_applications(conn: &Connection) -> Result<Vec<String>, AppError> {
    Ok(settings_repo::get(conn, KEY_APPLICATIONS_DISABLED)?
        .and_then(|raw| parse_string_list(&raw))
        .unwrap_or_default())
}

/// 启动器「最大可见行数」设置（已按 MIN/MAX_MAX_ROWS 收敛）。
pub fn launcher_max_rows(conn: &Connection) -> Result<i64, AppError> {
    clamp_setting(
        conn,
        KEY_MAX_ROWS,
        DEFAULT_MAX_ROWS,
        MIN_MAX_ROWS,
        MAX_MAX_ROWS,
    )
}

pub fn load_format_config(conn: &Connection) -> Result<FormatConfig, AppError> {
    let indent = match settings_repo::get(conn, KEY_FORMAT_INDENT)?.as_deref() {
        Some("4") => "4",
        Some("tab") => "tab",
        _ => "2",
    };
    let yaml_indent = match settings_repo::get(conn, KEY_FORMAT_YAML_INDENT)?.as_deref() {
        Some("4") => "4",
        Some("tab") => "tab",
        _ => "2",
    };
    let array_layout = match settings_repo::get(conn, KEY_FORMAT_ARRAY_LAYOUT)?.as_deref() {
        Some("single") => "single",
        Some("auto") => "auto",
        _ => "multiline",
    };
    let json_view = match settings_repo::get(conn, KEY_FORMAT_JSON_VIEW)?.as_deref() {
        Some("tree") => "tree",
        _ => "text",
    };
    Ok(FormatConfig {
        indent: indent.to_string(),
        yaml_indent: yaml_indent.to_string(),
        array_layout: array_layout.to_string(),
        sort_keys: settings_repo::get(conn, KEY_FORMAT_SORT_KEYS)?.as_deref() == Some("1"),
        repair: settings_repo::get(conn, KEY_FORMAT_REPAIR)?.as_deref() != Some("0"),
        trailing_newline: settings_repo::get(conn, KEY_FORMAT_TRAILING_NEWLINE)?.as_deref()
            == Some("1"),
        yaml_keep_comments: settings_repo::get(conn, KEY_FORMAT_YAML_KEEP_COMMENTS)?.as_deref()
            != Some("0"),
        json_view: json_view.to_string(),
    })
}

pub fn load_settings(conn: &Connection) -> Result<AppSettings, AppError> {
    let hotkey = settings_repo::get(conn, KEY_HOTKEY)?
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| window::default_hotkey().to_string());
    let clipboard_hotkey = settings_repo::get(conn, KEY_CLIPBOARD_HOTKEY)?
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| window::default_clipboard_hotkey().to_string());
    let settings_hotkey = settings_repo::get(conn, KEY_SETTINGS_HOTKEY)?
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| window::default_settings_hotkey().to_string());
    let launch_screen = match settings_repo::get(conn, KEY_LAUNCH_SCREEN)?.as_deref() {
        Some("primary") => "primary".to_string(),
        _ => "cursor".to_string(),
    };
    let language = match settings_repo::get(conn, KEY_LANGUAGE)?.as_deref() {
        Some("en") => "en".to_string(),
        _ => DEFAULT_LANGUAGE.to_string(),
    };
    let capture_images = settings_repo::get(conn, KEY_CLIP_CAPTURE_IMAGES)?.as_deref() != Some("0");
    let auto_paste = settings_repo::get(conn, KEY_CLIP_AUTO_PASTE)?.as_deref() != Some("0");
    let restore_clipboard =
        settings_repo::get(conn, KEY_CLIP_RESTORE_CLIPBOARD)?.as_deref() == Some("1");
    let ignore_apps: Vec<String> = match settings_repo::get(conn, KEY_CLIP_IGNORE_APPS)? {
        Some(json) => serde_json::from_str::<Vec<String>>(&json).unwrap_or_default(),
        None => Vec::new(),
    };
    let ignore_apps: Vec<String> = ignore_apps
        .into_iter()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .collect();
    let clipboard = ClipboardSettings {
        max_text_items: clamp_setting(
            conn,
            KEY_CLIP_MAX_TEXT_ITEMS,
            DEFAULT_MAX_TEXT_ITEMS,
            MIN_MAX_TEXT_ITEMS,
            MAX_MAX_TEXT_ITEMS,
        )?,
        max_image_mb: clamp_setting(
            conn,
            KEY_CLIP_MAX_IMAGE_MB,
            DEFAULT_MAX_IMAGE_MB,
            MIN_MAX_IMAGE_MB,
            MAX_MAX_IMAGE_MB,
        )?,
        retention_days: clamp_setting(
            conn,
            KEY_CLIP_RETENTION_DAYS,
            DEFAULT_RETENTION_DAYS,
            MIN_RETENTION_DAYS,
            MAX_RETENTION_DAYS,
        )?,
        capture_images,
        max_text_kb: clamp_setting(
            conn,
            KEY_CLIP_MAX_TEXT_KB,
            DEFAULT_MAX_TEXT_KB,
            MIN_MAX_TEXT_KB,
            MAX_MAX_TEXT_KB,
        )?,
        ignore_apps,
        auto_paste,
        restore_clipboard,
    };
    let density = match settings_repo::get(conn, KEY_APP_DENSITY)?.as_deref() {
        Some("compact") => "compact",
        Some("comfortable") => "comfortable",
        Some("custom") => "custom",
        _ => DEFAULT_DENSITY,
    };
    let appearance = AppearanceSettings {
        window_opacity: clamp_setting(
            conn,
            KEY_APP_OPACITY,
            DEFAULT_WINDOW_OPACITY,
            MIN_WINDOW_OPACITY,
            MAX_WINDOW_OPACITY,
        )?,
        density: density.to_string(),
        custom_row_height: clamp_setting(
            conn,
            KEY_APP_ROW_HEIGHT,
            DEFAULT_CUSTOM_ROW_HEIGHT,
            MIN_CUSTOM_ROW_HEIGHT,
            MAX_CUSTOM_ROW_HEIGHT,
        )?,
        custom_icon_size: clamp_setting(
            conn,
            KEY_APP_ICON_SIZE,
            DEFAULT_CUSTOM_ICON_SIZE,
            MIN_CUSTOM_ICON_SIZE,
            MAX_CUSTOM_ICON_SIZE,
        )?,
        custom_font_size: clamp_setting(
            conn,
            KEY_APP_FONT_SIZE,
            DEFAULT_CUSTOM_FONT_SIZE,
            MIN_CUSTOM_FONT_SIZE,
            MAX_CUSTOM_FONT_SIZE,
        )?,
        custom_two_line: settings_repo::get(conn, KEY_APP_TWO_LINE)?.as_deref() == Some("1"),
        reduce_motion: settings_repo::get(conn, KEY_APP_REDUCE_MOTION)?.as_deref() == Some("1"),
    };
    let applications = ApplicationsSettings {
        scopes: match settings_repo::get(conn, KEY_APPLICATIONS_SCOPES)? {
            Some(json) => {
                parse_string_list(&json).unwrap_or_else(crate::applications::default_scopes)
            }
            None => crate::applications::default_scopes(),
        },
        deep_search: settings_repo::get(conn, KEY_APPLICATIONS_DEEP_SEARCH)?.as_deref()
            == Some("1"),
        disabled: disabled_applications(conn)?,
    };
    let update = UpdateSettings {
        auto_check: settings_repo::get(conn, KEY_UPDATE_AUTO_CHECK)?.as_deref() != Some("0"),
        notify_on_update: settings_repo::get(conn, KEY_UPDATE_NOTIFY_ON_UPDATE)?.as_deref()
            != Some("0"),
        show_release_notes: settings_repo::get(conn, KEY_UPDATE_SHOW_RELEASE_NOTES)?.as_deref()
            != Some("0"),
        channel: match settings_repo::get(conn, KEY_UPDATE_CHANNEL)?.as_deref() {
            Some(value) if UPDATE_CHANNELS.contains(&value) => value.to_string(),
            _ => DEFAULT_UPDATE_CHANNEL.to_string(),
        },
        download_route: match settings_repo::get(conn, KEY_UPDATE_DOWNLOAD_ROUTE)?.as_deref() {
            Some(value) if UPDATE_DOWNLOAD_ROUTES.contains(&value) => value.to_string(),
            _ => DEFAULT_UPDATE_DOWNLOAD_ROUTE.to_string(),
        },
        proxy: match settings_repo::get(conn, KEY_UPDATE_PROXY)?.as_deref() {
            Some(value) if UPDATE_PROXIES.contains(&value) => value.to_string(),
            _ => DEFAULT_UPDATE_PROXY.to_string(),
        },
    };
    Ok(AppSettings {
        clipboard,
        appearance,
        applications,
        update,
        format: load_format_config(conn)?,
        general: GeneralSettings {
            hotkey,
            clipboard_hotkey,
            settings_hotkey,
            hide_on_blur: hide_on_blur_enabled(conn),
            launch_screen,
            vertical_position: clamp_setting(
                conn,
                KEY_VERTICAL_POSITION,
                DEFAULT_VERTICAL_POSITION,
                MIN_VERTICAL_POSITION,
                MAX_VERTICAL_POSITION,
            )?,
            window_width: clamp_setting(
                conn,
                KEY_WINDOW_WIDTH,
                DEFAULT_WINDOW_WIDTH,
                MIN_WINDOW_WIDTH,
                MAX_WINDOW_WIDTH,
            )?,
            max_rows: launcher_max_rows(conn)?,
            hide_after_action: settings_repo::get(conn, KEY_HIDE_AFTER_ACTION)?.as_deref()
                != Some("0"),
            language,
        },
    })
}

static HOTKEYS_SUSPENDED: AtomicBool = AtomicBool::new(false);
static HOTKEY_RECORDING: AtomicBool = AtomicBool::new(false);

/// 当前是否处于快捷键录制态（全局热键已临时注销）。
pub fn hotkeys_suspended() -> bool {
    HOTKEYS_SUSPENDED.load(Ordering::SeqCst)
}

/// 前端录制器是否正在捕获按键（Windows 系统菜单抑制等平台行为依赖该状态）。
pub fn hotkey_recording() -> bool {
    HOTKEY_RECORDING.load(Ordering::SeqCst)
}

pub fn set_hotkey_recording(recording: bool) {
    HOTKEY_RECORDING.store(recording, Ordering::SeqCst);
}

/// 录制快捷键期间临时注销全局热键，避免按下现有热键时触发唤起启动器。
pub fn suspend_hotkeys(app: &AppHandle) -> Result<(), AppError> {
    if HOTKEYS_SUSPENDED.load(Ordering::SeqCst) {
        return Ok(());
    }
    let (launcher, clipboard, settings_hotkey) = {
        let db = app.state::<Db>();
        let conn = db.lock()?;
        let loaded = load_settings(&conn)?;
        (
            loaded.general.hotkey,
            loaded.general.clipboard_hotkey,
            loaded.general.settings_hotkey,
        )
    };
    // 先置挂起标志再注销：热键处理函数开头会检查该标志，注销过程中到达的按键事件也会被忽略
    HOTKEYS_SUSPENDED.store(true, Ordering::SeqCst);
    let manager = app.global_shortcut();
    let mut suspended: Vec<String> = Vec::new();
    for (label, accel) in [
        ("launcher", launcher),
        ("clipboard", clipboard),
        ("settings", settings_hotkey),
    ] {
        if suspended.iter().any(|item| item == &accel) {
            continue;
        }
        if let Err(err) = manager.unregister(accel.as_str()) {
            log::warn!("failed to suspend {label} hotkey {accel}: {err}");
        }
        suspended.push(accel);
    }
    crate::quicklink::hotkeys::suspend(app);
    log::info!("global hotkeys suspended for key recording");
    Ok(())
}

/// 结束录制后恢复全局热键注册。
pub fn resume_hotkeys(app: &AppHandle) -> Result<(), AppError> {
    if !HOTKEYS_SUSPENDED.load(Ordering::SeqCst) {
        return Ok(());
    }
    let (launcher, clipboard, settings_hotkey) = {
        let db = app.state::<Db>();
        let conn = db.lock()?;
        let loaded = load_settings(&conn)?;
        (
            loaded.general.hotkey,
            loaded.general.clipboard_hotkey,
            loaded.general.settings_hotkey,
        )
    };
    let manager = app.global_shortcut();
    let mut registered: Vec<String> = Vec::new();
    for (label, accel) in [
        ("launcher", launcher),
        ("clipboard", clipboard),
        ("settings", settings_hotkey),
    ] {
        if registered.iter().any(|item| item == &accel) {
            continue;
        }
        if let Err(err) = manager.register(accel.as_str()) {
            log::warn!("failed to resume {label} hotkey {accel}: {err}");
        }
        registered.push(accel);
    }
    crate::quicklink::hotkeys::resume(app);
    HOTKEYS_SUSPENDED.store(false, Ordering::SeqCst);
    log::info!("global hotkeys resumed");
    Ok(())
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

#[derive(Debug, Clone)]
pub struct WindowLayout {
    pub width: f64,
    pub launch_screen: String,
    pub vertical_position: f64,
}

impl Default for WindowLayout {
    fn default() -> Self {
        Self {
            width: DEFAULT_WINDOW_WIDTH as f64,
            launch_screen: DEFAULT_LAUNCH_SCREEN.to_string(),
            vertical_position: DEFAULT_VERTICAL_POSITION as f64,
        }
    }
}

/// 启动器窗口布局（宽度/唤起屏幕/垂直位置）。
pub fn window_layout(conn: &Connection) -> Result<WindowLayout, AppError> {
    let settings = load_settings(conn)?;
    Ok(WindowLayout {
        width: settings.general.window_width as f64,
        launch_screen: settings.general.launch_screen,
        vertical_position: settings.general.vertical_position as f64,
    })
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct GeneralPatch {
    #[serde(default)]
    hotkey: Option<String>,
    #[serde(default)]
    clipboard_hotkey: Option<String>,
    #[serde(default)]
    settings_hotkey: Option<String>,
    #[serde(default)]
    hide_on_blur: Option<bool>,
    #[serde(default)]
    launch_screen: Option<String>,
    #[serde(default)]
    vertical_position: Option<i64>,
    #[serde(default)]
    window_width: Option<i64>,
    #[serde(default)]
    max_rows: Option<i64>,
    #[serde(default)]
    hide_after_action: Option<bool>,
    #[serde(default)]
    language: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct AppearancePatch {
    #[serde(default)]
    window_opacity: Option<i64>,
    #[serde(default)]
    density: Option<String>,
    #[serde(default)]
    custom_row_height: Option<i64>,
    #[serde(default)]
    custom_icon_size: Option<i64>,
    #[serde(default)]
    custom_font_size: Option<i64>,
    #[serde(default)]
    custom_two_line: Option<bool>,
    #[serde(default)]
    reduce_motion: Option<bool>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ClipboardPatch {
    #[serde(default)]
    max_text_items: Option<i64>,
    #[serde(default)]
    max_image_mb: Option<i64>,
    #[serde(default)]
    retention_days: Option<i64>,
    #[serde(default)]
    capture_images: Option<bool>,
    #[serde(default)]
    max_text_kb: Option<i64>,
    #[serde(default)]
    ignore_apps: Option<Vec<String>>,
    #[serde(default)]
    auto_paste: Option<bool>,
    #[serde(default)]
    restore_clipboard: Option<bool>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ApplicationsPatch {
    #[serde(default)]
    scopes: Option<Vec<String>>,
    #[serde(default)]
    deep_search: Option<bool>,
    #[serde(default)]
    disabled: Option<Vec<String>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct UpdatePatch {
    #[serde(default)]
    auto_check: Option<bool>,
    #[serde(default)]
    notify_on_update: Option<bool>,
    #[serde(default)]
    show_release_notes: Option<bool>,
    #[serde(default)]
    channel: Option<String>,
    #[serde(default)]
    download_route: Option<String>,
    #[serde(default)]
    proxy: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct FormatPatch {
    #[serde(default)]
    indent: Option<String>,
    #[serde(default)]
    yaml_indent: Option<String>,
    #[serde(default)]
    array_layout: Option<String>,
    #[serde(default)]
    sort_keys: Option<bool>,
    #[serde(default)]
    repair: Option<bool>,
    #[serde(default)]
    trailing_newline: Option<bool>,
    #[serde(default)]
    yaml_keep_comments: Option<bool>,
    #[serde(default)]
    json_view: Option<String>,
}

/// 按分区更新设置：校验 → 热键重注册（失败回滚）→ 落库 → 广播 `settings://changed`。
pub fn update_section(
    app: &AppHandle,
    section: &str,
    patch: serde_json::Value,
) -> Result<AppSettings, AppError> {
    match section {
        "general" => update_general(app, patch),
        "appearance" => update_appearance(app, patch),
        "clipboard" => update_clipboard(app, patch),
        "applications" => update_applications(app, patch),
        "update" => update_update(app, patch),
        "format" => update_format(app, patch),
        other => Err(AppError::Validation(format!("暂不支持的设置分区：{other}"))),
    }
}

fn update_format(app: &AppHandle, patch: serde_json::Value) -> Result<AppSettings, AppError> {
    let patch: FormatPatch = serde_json::from_value(patch)
        .map_err(|e| AppError::Validation(format!("设置参数不合法：{e}")))?;
    if let Some(value) = &patch.indent {
        if !matches!(value.as_str(), "2" | "4" | "tab") {
            return Err(AppError::Validation(format!("不支持的缩进选项：{value}")));
        }
    }
    if let Some(value) = &patch.yaml_indent {
        if !matches!(value.as_str(), "2" | "4" | "tab") {
            return Err(AppError::Validation(format!(
                "不支持的 YAML 缩进选项：{value}"
            )));
        }
    }
    if let Some(value) = &patch.array_layout {
        if !matches!(value.as_str(), "multiline" | "single" | "auto") {
            return Err(AppError::Validation(format!("不支持的数组排版：{value}")));
        }
    }
    if let Some(value) = &patch.json_view {
        if !matches!(value.as_str(), "text" | "tree") {
            return Err(AppError::Validation(format!("不支持的输出视图：{value}")));
        }
    }
    let settings = {
        let db = app.state::<Db>();
        let conn = db.lock()?;
        let set = |key: &str, value: &str| settings_repo::set(&conn, key, value);
        let set_bool = |key: &str, value: bool| set(key, if value { "1" } else { "0" });
        if let Some(value) = &patch.indent {
            set(KEY_FORMAT_INDENT, value)?;
        }
        if let Some(value) = &patch.yaml_indent {
            set(KEY_FORMAT_YAML_INDENT, value)?;
        }
        if let Some(value) = &patch.array_layout {
            set(KEY_FORMAT_ARRAY_LAYOUT, value)?;
        }
        if let Some(value) = patch.sort_keys {
            set_bool(KEY_FORMAT_SORT_KEYS, value)?;
        }
        if let Some(value) = patch.repair {
            set_bool(KEY_FORMAT_REPAIR, value)?;
        }
        if let Some(value) = patch.trailing_newline {
            set_bool(KEY_FORMAT_TRAILING_NEWLINE, value)?;
        }
        if let Some(value) = patch.yaml_keep_comments {
            set_bool(KEY_FORMAT_YAML_KEEP_COMMENTS, value)?;
        }
        if let Some(value) = &patch.json_view {
            set(KEY_FORMAT_JSON_VIEW, value)?;
        }
        load_settings(&conn)?
    };
    let _ = app.emit("settings://changed", settings.clone());
    Ok(settings)
}

fn update_update(app: &AppHandle, patch: serde_json::Value) -> Result<AppSettings, AppError> {
    let patch: UpdatePatch = serde_json::from_value(patch)
        .map_err(|e| AppError::Validation(format!("设置参数不合法：{e}")))?;
    if let Some(channel) = &patch.channel {
        if !UPDATE_CHANNELS.contains(&channel.as_str()) {
            return Err(AppError::Validation(format!("不支持的更新通道：{channel}")));
        }
    }
    if let Some(route) = &patch.download_route {
        if !UPDATE_DOWNLOAD_ROUTES.contains(&route.as_str()) {
            return Err(AppError::Validation(format!("不支持的下载线路：{route}")));
        }
    }
    if let Some(proxy) = &patch.proxy {
        if !UPDATE_PROXIES.contains(&proxy.as_str()) {
            return Err(AppError::Validation(format!("不支持的加速代理：{proxy}")));
        }
    }
    let settings = {
        let db = app.state::<Db>();
        let conn = db.lock()?;
        if let Some(value) = patch.auto_check {
            settings_repo::set(&conn, KEY_UPDATE_AUTO_CHECK, if value { "1" } else { "0" })?;
        }
        if let Some(value) = patch.notify_on_update {
            settings_repo::set(
                &conn,
                KEY_UPDATE_NOTIFY_ON_UPDATE,
                if value { "1" } else { "0" },
            )?;
        }
        if let Some(value) = patch.show_release_notes {
            settings_repo::set(
                &conn,
                KEY_UPDATE_SHOW_RELEASE_NOTES,
                if value { "1" } else { "0" },
            )?;
        }
        if let Some(channel) = &patch.channel {
            settings_repo::set(&conn, KEY_UPDATE_CHANNEL, channel)?;
        }
        if let Some(route) = &patch.download_route {
            settings_repo::set(&conn, KEY_UPDATE_DOWNLOAD_ROUTE, route)?;
        }
        if let Some(proxy) = &patch.proxy {
            settings_repo::set(&conn, KEY_UPDATE_PROXY, proxy)?;
        }
        load_settings(&conn)?
    };
    let _ = app.emit("settings://changed", settings.clone());
    Ok(settings)
}

fn update_applications(app: &AppHandle, patch: serde_json::Value) -> Result<AppSettings, AppError> {
    let patch: ApplicationsPatch = serde_json::from_value(patch)
        .map_err(|e| AppError::Validation(format!("设置参数不合法：{e}")))?;
    let cleaned_scopes = patch.scopes.map(clean_string_list);
    let cleaned_disabled = patch.disabled.map(clean_string_list);
    let rescan_needed = cleaned_scopes.is_some() || patch.deep_search.is_some();
    let settings = {
        let db = app.state::<Db>();
        let conn = db.lock()?;
        if let Some(list) = &cleaned_scopes {
            let json = serde_json::to_string(list)
                .map_err(|e| AppError::Internal(format!("搜索范围序列化失败：{e}")))?;
            settings_repo::set(&conn, KEY_APPLICATIONS_SCOPES, &json)?;
        }
        if let Some(deep_search) = patch.deep_search {
            settings_repo::set(
                &conn,
                KEY_APPLICATIONS_DEEP_SEARCH,
                if deep_search { "1" } else { "0" },
            )?;
        }
        if let Some(list) = &cleaned_disabled {
            let json = serde_json::to_string(list)
                .map_err(|e| AppError::Internal(format!("禁用应用列表序列化失败：{e}")))?;
            settings_repo::set(&conn, KEY_APPLICATIONS_DISABLED, &json)?;
        }
        load_settings(&conn)?
    };
    if rescan_needed {
        if let Some(index) = app.try_state::<crate::applications::ApplicationIndex>() {
            index.set_scan_config(
                settings.applications.scopes.clone(),
                settings.applications.deep_search,
            );
        }
    }
    let _ = app.emit("settings://changed", settings.clone());
    Ok(settings)
}

fn update_appearance(app: &AppHandle, patch: serde_json::Value) -> Result<AppSettings, AppError> {
    let patch: AppearancePatch = serde_json::from_value(patch)
        .map_err(|e| AppError::Validation(format!("设置参数不合法：{e}")))?;
    if let Some(value) = patch.window_opacity {
        if !(MIN_WINDOW_OPACITY..=MAX_WINDOW_OPACITY).contains(&value) {
            return Err(AppError::Validation(format!(
                "窗口透明度需在 {MIN_WINDOW_OPACITY}–{MAX_WINDOW_OPACITY} 之间"
            )));
        }
    }
    if let Some(density) = &patch.density {
        if !matches!(
            density.as_str(),
            "compact" | "balanced" | "comfortable" | "custom"
        ) {
            return Err(AppError::Validation(format!("不支持的列表密度：{density}")));
        }
    }
    if let Some(value) = patch.custom_row_height {
        if !(MIN_CUSTOM_ROW_HEIGHT..=MAX_CUSTOM_ROW_HEIGHT).contains(&value) {
            return Err(AppError::Validation(format!(
                "行高需在 {MIN_CUSTOM_ROW_HEIGHT}–{MAX_CUSTOM_ROW_HEIGHT} 之间"
            )));
        }
    }
    if let Some(value) = patch.custom_icon_size {
        if !(MIN_CUSTOM_ICON_SIZE..=MAX_CUSTOM_ICON_SIZE).contains(&value) {
            return Err(AppError::Validation(format!(
                "图标尺寸需在 {MIN_CUSTOM_ICON_SIZE}–{MAX_CUSTOM_ICON_SIZE} 之间"
            )));
        }
    }
    if let Some(value) = patch.custom_font_size {
        if !(MIN_CUSTOM_FONT_SIZE..=MAX_CUSTOM_FONT_SIZE).contains(&value) {
            return Err(AppError::Validation(format!(
                "字号需在 {MIN_CUSTOM_FONT_SIZE}–{MAX_CUSTOM_FONT_SIZE} 之间"
            )));
        }
    }
    let settings = {
        let db = app.state::<Db>();
        let conn = db.lock()?;
        if let Some(value) = patch.window_opacity {
            settings_repo::set(&conn, KEY_APP_OPACITY, &value.to_string())?;
        }
        if let Some(density) = &patch.density {
            settings_repo::set(&conn, KEY_APP_DENSITY, density)?;
        }
        if let Some(value) = patch.custom_row_height {
            settings_repo::set(&conn, KEY_APP_ROW_HEIGHT, &value.to_string())?;
        }
        if let Some(value) = patch.custom_icon_size {
            settings_repo::set(&conn, KEY_APP_ICON_SIZE, &value.to_string())?;
        }
        if let Some(value) = patch.custom_font_size {
            settings_repo::set(&conn, KEY_APP_FONT_SIZE, &value.to_string())?;
        }
        if let Some(value) = patch.custom_two_line {
            settings_repo::set(&conn, KEY_APP_TWO_LINE, if value { "1" } else { "0" })?;
        }
        if let Some(value) = patch.reduce_motion {
            settings_repo::set(&conn, KEY_APP_REDUCE_MOTION, if value { "1" } else { "0" })?;
        }
        load_settings(&conn)?
    };
    let _ = app.emit("settings://changed", settings.clone());
    Ok(settings)
}

fn update_clipboard(app: &AppHandle, patch: serde_json::Value) -> Result<AppSettings, AppError> {
    let patch: ClipboardPatch = serde_json::from_value(patch)
        .map_err(|e| AppError::Validation(format!("设置参数不合法：{e}")))?;
    if let Some(value) = patch.max_text_items {
        if !(MIN_MAX_TEXT_ITEMS..=MAX_MAX_TEXT_ITEMS).contains(&value) {
            return Err(AppError::Validation(format!(
                "最大文本条数需在 {MIN_MAX_TEXT_ITEMS}–{MAX_MAX_TEXT_ITEMS} 之间"
            )));
        }
    }
    if let Some(value) = patch.max_image_mb {
        if !(MIN_MAX_IMAGE_MB..=MAX_MAX_IMAGE_MB).contains(&value) {
            return Err(AppError::Validation(format!(
                "图片总容量需在 {MIN_MAX_IMAGE_MB}–{MAX_MAX_IMAGE_MB} MB 之间"
            )));
        }
    }
    if let Some(value) = patch.retention_days {
        if !(MIN_RETENTION_DAYS..=MAX_RETENTION_DAYS).contains(&value) {
            return Err(AppError::Validation(format!(
                "保留天数需在 {MIN_RETENTION_DAYS}–{MAX_RETENTION_DAYS} 之间"
            )));
        }
    }
    if let Some(value) = patch.max_text_kb {
        if !(MIN_MAX_TEXT_KB..=MAX_MAX_TEXT_KB).contains(&value) {
            return Err(AppError::Validation(format!(
                "单条文本最大长度需在 {MIN_MAX_TEXT_KB}–{MAX_MAX_TEXT_KB} KB 之间"
            )));
        }
    }
    let cleaned_ignore = match &patch.ignore_apps {
        Some(list) => {
            let mut seen: Vec<String> = Vec::new();
            for raw in list {
                let trimmed = raw.trim();
                if trimmed.is_empty() {
                    continue;
                }
                if !seen.iter().any(|item| item.eq_ignore_ascii_case(trimmed)) {
                    seen.push(trimmed.to_string());
                }
            }
            Some(seen)
        }
        None => None,
    };

    let settings = {
        let db = app.state::<Db>();
        let conn = db.lock()?;
        if let Some(value) = patch.max_text_items {
            settings_repo::set(&conn, KEY_CLIP_MAX_TEXT_ITEMS, &value.to_string())?;
        }
        if let Some(value) = patch.max_image_mb {
            settings_repo::set(&conn, KEY_CLIP_MAX_IMAGE_MB, &value.to_string())?;
        }
        if let Some(value) = patch.retention_days {
            settings_repo::set(&conn, KEY_CLIP_RETENTION_DAYS, &value.to_string())?;
        }
        if let Some(value) = patch.capture_images {
            settings_repo::set(
                &conn,
                KEY_CLIP_CAPTURE_IMAGES,
                if value { "1" } else { "0" },
            )?;
        }
        if let Some(value) = patch.max_text_kb {
            settings_repo::set(&conn, KEY_CLIP_MAX_TEXT_KB, &value.to_string())?;
        }
        if let Some(list) = &cleaned_ignore {
            let json = serde_json::to_string(list)
                .map_err(|e| AppError::Internal(format!("忽略应用序列化失败：{e}")))?;
            settings_repo::set(&conn, KEY_CLIP_IGNORE_APPS, &json)?;
        }
        if let Some(value) = patch.auto_paste {
            settings_repo::set(&conn, KEY_CLIP_AUTO_PASTE, if value { "1" } else { "0" })?;
        }
        if let Some(value) = patch.restore_clipboard {
            settings_repo::set(
                &conn,
                KEY_CLIP_RESTORE_CLIPBOARD,
                if value { "1" } else { "0" },
            )?;
        }
        load_settings(&conn)?
    };
    // 保留策略可能收紧：立即执行一次清理
    if let Err(err) = crate::clipboard::service::prune_now(app) {
        log::warn!("clipboard prune after settings update failed: {err}");
    }
    let _ = app.emit("settings://changed", settings.clone());
    Ok(settings)
}

fn update_general(app: &AppHandle, patch: serde_json::Value) -> Result<AppSettings, AppError> {
    let patch: GeneralPatch = serde_json::from_value(patch)
        .map_err(|e| AppError::Validation(format!("设置参数不合法：{e}")))?;

    if let Some(screen) = &patch.launch_screen {
        if screen != "cursor" && screen != "primary" {
            return Err(AppError::Validation(
                "唤起屏幕只能是 cursor 或 primary".into(),
            ));
        }
    }
    if let Some(value) = patch.vertical_position {
        if !(MIN_VERTICAL_POSITION..=MAX_VERTICAL_POSITION).contains(&value) {
            return Err(AppError::Validation(format!(
                "垂直位置需在 {MIN_VERTICAL_POSITION}–{MAX_VERTICAL_POSITION} 之间"
            )));
        }
    }
    if let Some(value) = patch.window_width {
        if !(MIN_WINDOW_WIDTH..=MAX_WINDOW_WIDTH).contains(&value) {
            return Err(AppError::Validation(format!(
                "窗口宽度需在 {MIN_WINDOW_WIDTH}–{MAX_WINDOW_WIDTH} 之间"
            )));
        }
    }
    if let Some(value) = patch.max_rows {
        if !(MIN_MAX_ROWS..=MAX_MAX_ROWS).contains(&value) {
            return Err(AppError::Validation(format!(
                "最大可见行数需在 {MIN_MAX_ROWS}–{MAX_MAX_ROWS} 之间"
            )));
        }
    }
    if let Some(language) = &patch.language {
        if language != "zh-CN" && language != "en" {
            return Err(AppError::Validation(format!(
                "不支持的界面语言：{language}"
            )));
        }
    }

    let parse_hotkey = |raw: &Option<String>, label: &str| -> Result<Option<String>, AppError> {
        match raw {
            Some(value) => {
                let trimmed = value.trim().to_string();
                if trimmed.is_empty() {
                    return Err(AppError::Validation(format!("{label}不能为空")));
                }
                if trimmed.parse::<Shortcut>().is_err() {
                    return Err(AppError::Validation(format!(
                        "无法识别的热键组合：{trimmed}"
                    )));
                }
                Ok(Some(trimmed))
            }
            None => Ok(None),
        }
    };
    let new_hotkey = parse_hotkey(&patch.hotkey, "热键")?;
    let new_clipboard_hotkey = parse_hotkey(&patch.clipboard_hotkey, "剪贴板热键")?;
    let new_settings_hotkey = parse_hotkey(&patch.settings_hotkey, "设置页热键")?;

    let current = {
        let db = app.state::<Db>();
        let conn = db.lock()?;
        load_settings(&conn)?
    };
    let cur_launcher = current.general.hotkey;
    let cur_clipboard = current.general.clipboard_hotkey;
    let cur_settings = current.general.settings_hotkey;
    let target_launcher = new_hotkey.unwrap_or_else(|| cur_launcher.clone());
    let target_clipboard = new_clipboard_hotkey.unwrap_or_else(|| cur_clipboard.clone());
    let target_settings = new_settings_hotkey.unwrap_or_else(|| cur_settings.clone());

    if target_launcher == target_clipboard {
        return Err(AppError::Validation(
            "启动器热键与剪贴板热键不能相同".into(),
        ));
    }
    if target_launcher == target_settings {
        return Err(AppError::Validation(
            "启动器热键与设置页热键不能相同".into(),
        ));
    }
    if target_clipboard == target_settings {
        return Err(AppError::Validation(
            "剪贴板热键与设置页热键不能相同".into(),
        ));
    }

    // 热键重注册：先注销全部待变更的旧热键（支持互换），注册失败则整体回滚并报错（不落库）
    let mut plan: Vec<(&'static str, String, String, &'static str)> = Vec::new();
    if target_launcher != cur_launcher {
        plan.push((KEY_HOTKEY, cur_launcher, target_launcher, "热键"));
    }
    if target_clipboard != cur_clipboard {
        plan.push((
            KEY_CLIPBOARD_HOTKEY,
            cur_clipboard,
            target_clipboard,
            "剪贴板热键",
        ));
    }
    if target_settings != cur_settings {
        plan.push((
            KEY_SETTINGS_HOTKEY,
            cur_settings,
            target_settings,
            "设置页热键",
        ));
    }

    let mut applied: Vec<(&'static str, String, String)> = Vec::new();
    if !plan.is_empty() {
        let manager = app.global_shortcut();
        let mut unregistered: Vec<String> = Vec::new();
        for (_, old, _, label) in &plan {
            match manager.unregister(old.as_str()) {
                Ok(()) => unregistered.push(old.clone()),
                Err(err) => log::warn!("failed to unregister {label} {old}: {err}"),
            }
        }
        for (key, old, new, label) in &plan {
            match manager.register(new.as_str()) {
                Ok(()) => applied.push((*key, old.clone(), new.clone())),
                Err(err) => {
                    for (_, _, registered_new) in &applied {
                        let _ = manager.unregister(registered_new.as_str());
                    }
                    for old_accel in &unregistered {
                        if let Err(restore_err) = manager.register(old_accel.as_str()) {
                            log::warn!("failed to restore hotkey {old_accel}: {restore_err}");
                        }
                    }
                    return Err(AppError::Validation(format!(
                        "{label}注册失败（可能被其他应用占用）：{err}"
                    )));
                }
            }
        }
    }

    let settings = {
        let db = app.state::<Db>();
        let conn = db.lock()?;
        for (key, _, new) in &applied {
            settings_repo::set(&conn, key, new)?;
        }
        if let Some(hide_on_blur) = patch.hide_on_blur {
            settings_repo::set(
                &conn,
                KEY_HIDE_ON_BLUR,
                if hide_on_blur { "1" } else { "0" },
            )?;
        }
        if let Some(screen) = &patch.launch_screen {
            settings_repo::set(&conn, KEY_LAUNCH_SCREEN, screen)?;
        }
        if let Some(value) = patch.vertical_position {
            settings_repo::set(&conn, KEY_VERTICAL_POSITION, &value.to_string())?;
        }
        if let Some(value) = patch.window_width {
            settings_repo::set(&conn, KEY_WINDOW_WIDTH, &value.to_string())?;
        }
        if let Some(value) = patch.max_rows {
            settings_repo::set(&conn, KEY_MAX_ROWS, &value.to_string())?;
        }
        if let Some(hide_after_action) = patch.hide_after_action {
            settings_repo::set(
                &conn,
                KEY_HIDE_AFTER_ACTION,
                if hide_after_action { "1" } else { "0" },
            )?;
        }
        if let Some(language) = &patch.language {
            settings_repo::set(&conn, KEY_LANGUAGE, language)?;
        }
        load_settings(&conn)?
    };
    let _ = app.emit("settings://changed", settings.clone());
    Ok(settings)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::db::open_in_memory;

    #[test]
    fn load_settings_defaults() {
        let conn = open_in_memory().unwrap();
        let settings = load_settings(&conn).unwrap();
        assert!(settings.general.hide_on_blur);
        assert!(!settings.general.hotkey.is_empty());
        assert_eq!(
            settings.general.settings_hotkey,
            window::default_settings_hotkey()
        );
        assert_eq!(settings.general.launch_screen, "cursor");
        assert_eq!(
            settings.general.vertical_position,
            DEFAULT_VERTICAL_POSITION
        );
        assert_eq!(settings.general.window_width, DEFAULT_WINDOW_WIDTH);
        assert_eq!(settings.general.max_rows, DEFAULT_MAX_ROWS);
        assert!(settings.general.hide_after_action);
        assert_eq!(settings.general.language, "zh-CN");
        assert!(hide_on_blur_enabled(&conn));
    }

    #[test]
    fn settings_hotkey_setting_round_trips() {
        let conn = open_in_memory().unwrap();
        assert_eq!(
            load_settings(&conn).unwrap().general.settings_hotkey,
            window::default_settings_hotkey()
        );
        assert!(window::default_settings_hotkey()
            .parse::<Shortcut>()
            .is_ok());
        settings_repo::set(&conn, KEY_SETTINGS_HOTKEY, "Control+Shift+Comma").unwrap();
        assert_eq!(
            load_settings(&conn).unwrap().general.settings_hotkey,
            "Control+Shift+Comma"
        );
        settings_repo::set(&conn, KEY_SETTINGS_HOTKEY, "  ").unwrap();
        assert_eq!(
            load_settings(&conn).unwrap().general.settings_hotkey,
            window::default_settings_hotkey()
        );
    }

    #[test]
    fn layout_settings_are_clamped() {
        let conn = open_in_memory().unwrap();
        settings_repo::set(&conn, KEY_WINDOW_WIDTH, "5").unwrap();
        settings_repo::set(&conn, KEY_VERTICAL_POSITION, "99").unwrap();
        settings_repo::set(&conn, KEY_MAX_ROWS, "999").unwrap();
        let settings = load_settings(&conn).unwrap();
        assert_eq!(settings.general.window_width, MIN_WINDOW_WIDTH);
        assert_eq!(settings.general.vertical_position, MAX_VERTICAL_POSITION);
        assert_eq!(settings.general.max_rows, MAX_MAX_ROWS);
        assert_eq!(launcher_max_rows(&conn).unwrap(), MAX_MAX_ROWS);
        let layout = window_layout(&conn).unwrap();
        assert_eq!(layout.width, MIN_WINDOW_WIDTH as f64);
    }

    #[test]
    fn appearance_defaults_and_clamping() {
        let conn = open_in_memory().unwrap();
        let appearance = load_settings(&conn).unwrap().appearance;
        assert_eq!(appearance.window_opacity, DEFAULT_WINDOW_OPACITY);
        assert_eq!(appearance.density, DEFAULT_DENSITY);
        assert_eq!(appearance.custom_row_height, DEFAULT_CUSTOM_ROW_HEIGHT);
        assert_eq!(appearance.custom_icon_size, DEFAULT_CUSTOM_ICON_SIZE);
        assert_eq!(appearance.custom_font_size, DEFAULT_CUSTOM_FONT_SIZE);
        assert!(!appearance.custom_two_line);
        assert!(!appearance.reduce_motion);

        settings_repo::set(&conn, KEY_APP_OPACITY, "10").unwrap();
        settings_repo::set(&conn, KEY_APP_DENSITY, "weird").unwrap();
        settings_repo::set(&conn, KEY_APP_ROW_HEIGHT, "999").unwrap();
        settings_repo::set(&conn, KEY_APP_ICON_SIZE, "1").unwrap();
        settings_repo::set(&conn, KEY_APP_FONT_SIZE, "99").unwrap();
        let clamped = load_settings(&conn).unwrap().appearance;
        assert_eq!(clamped.window_opacity, MIN_WINDOW_OPACITY);
        assert_eq!(clamped.density, DEFAULT_DENSITY);
        assert_eq!(clamped.custom_row_height, MAX_CUSTOM_ROW_HEIGHT);
        assert_eq!(clamped.custom_icon_size, MIN_CUSTOM_ICON_SIZE);
        assert_eq!(clamped.custom_font_size, MAX_CUSTOM_FONT_SIZE);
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

    #[test]
    fn applications_settings_defaults_and_round_trip() {
        let conn = open_in_memory().unwrap();
        let defaults = load_settings(&conn).unwrap().applications;
        assert_eq!(defaults.scopes, crate::applications::default_scopes());
        assert!(!defaults.deep_search);
        assert!(defaults.disabled.is_empty());

        let scopes = vec![
            "D:\\Apps".to_string(),
            "D:\\Apps".to_string(),
            " ".to_string(),
        ];
        settings_repo::set(
            &conn,
            KEY_APPLICATIONS_SCOPES,
            &serde_json::to_string(&scopes).unwrap(),
        )
        .unwrap();
        settings_repo::set(&conn, KEY_APPLICATIONS_DEEP_SEARCH, "1").unwrap();
        settings_repo::set(&conn, KEY_APPLICATIONS_DISABLED, r#"["a","a","","b"]"#).unwrap();

        let loaded = load_settings(&conn).unwrap().applications;
        assert_eq!(loaded.scopes, vec!["D:\\Apps"]);
        assert!(loaded.deep_search);
        assert_eq!(loaded.disabled, vec!["a", "b"]);
    }

    #[test]
    fn explicit_empty_scopes_are_kept() {
        let conn = open_in_memory().unwrap();
        settings_repo::set(&conn, KEY_APPLICATIONS_SCOPES, "[]").unwrap();
        let loaded = load_settings(&conn).unwrap().applications;
        assert!(loaded.scopes.is_empty());
    }

    #[test]
    fn update_settings_defaults_and_round_trip() {
        let conn = open_in_memory().unwrap();
        let defaults = load_settings(&conn).unwrap().update;
        assert!(defaults.auto_check);
        assert!(defaults.notify_on_update);
        assert!(defaults.show_release_notes);
        assert_eq!(defaults.channel, DEFAULT_UPDATE_CHANNEL);
        assert_eq!(defaults.download_route, DEFAULT_UPDATE_DOWNLOAD_ROUTE);
        assert_eq!(defaults.proxy, DEFAULT_UPDATE_PROXY);

        settings_repo::set(&conn, KEY_UPDATE_AUTO_CHECK, "0").unwrap();
        settings_repo::set(&conn, KEY_UPDATE_NOTIFY_ON_UPDATE, "0").unwrap();
        settings_repo::set(&conn, KEY_UPDATE_SHOW_RELEASE_NOTES, "0").unwrap();
        settings_repo::set(&conn, KEY_UPDATE_CHANNEL, "beta").unwrap();
        settings_repo::set(&conn, KEY_UPDATE_DOWNLOAD_ROUTE, "proxy").unwrap();
        settings_repo::set(&conn, KEY_UPDATE_PROXY, "gh-proxy.com").unwrap();
        let loaded = load_settings(&conn).unwrap().update;
        assert!(!loaded.auto_check);
        assert!(!loaded.notify_on_update);
        assert!(!loaded.show_release_notes);
        assert_eq!(loaded.channel, "beta");
        assert_eq!(loaded.download_route, "proxy");
        assert_eq!(loaded.proxy, "gh-proxy.com");

        settings_repo::set(&conn, KEY_UPDATE_CHANNEL, "nightly").unwrap();
        settings_repo::set(&conn, KEY_UPDATE_DOWNLOAD_ROUTE, "ftp").unwrap();
        settings_repo::set(&conn, KEY_UPDATE_PROXY, "evil.example").unwrap();
        let fallback = load_settings(&conn).unwrap().update;
        assert_eq!(fallback.channel, DEFAULT_UPDATE_CHANNEL);
        assert_eq!(fallback.download_route, DEFAULT_UPDATE_DOWNLOAD_ROUTE);
        assert_eq!(fallback.proxy, DEFAULT_UPDATE_PROXY);
    }

    #[test]
    fn format_settings_defaults_and_round_trip() {
        let conn = open_in_memory().unwrap();
        let defaults = load_format_config(&conn).unwrap();
        assert_eq!(defaults.indent, "2");
        assert_eq!(defaults.yaml_indent, "2");
        assert_eq!(defaults.array_layout, "multiline");
        assert!(!defaults.sort_keys);
        assert!(defaults.repair);
        assert!(!defaults.trailing_newline);
        assert!(defaults.yaml_keep_comments);
        assert_eq!(defaults.json_view, "text");

        settings_repo::set(&conn, KEY_FORMAT_INDENT, "4").unwrap();
        settings_repo::set(&conn, KEY_FORMAT_ARRAY_LAYOUT, "single").unwrap();
        settings_repo::set(&conn, KEY_FORMAT_REPAIR, "0").unwrap();
        settings_repo::set(&conn, KEY_FORMAT_YAML_KEEP_COMMENTS, "0").unwrap();
        settings_repo::set(&conn, KEY_FORMAT_JSON_VIEW, "tree").unwrap();
        let loaded = load_settings(&conn).unwrap().format;
        assert_eq!(loaded.indent, "4");
        assert_eq!(loaded.array_layout, "single");
        assert!(!loaded.repair);
        assert!(!loaded.yaml_keep_comments);
        assert_eq!(loaded.json_view, "tree");

        settings_repo::set(&conn, KEY_FORMAT_INDENT, "tab").unwrap();
        settings_repo::set(&conn, KEY_FORMAT_ARRAY_LAYOUT, "weird").unwrap();
        settings_repo::set(&conn, KEY_FORMAT_JSON_VIEW, "weird").unwrap();
        let fallback = load_format_config(&conn).unwrap();
        assert_eq!(fallback.indent, "tab");
        assert_eq!(fallback.array_layout, "multiline");
        assert_eq!(fallback.json_view, "text");
    }
}
