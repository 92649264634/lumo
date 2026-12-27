use std::sync::atomic::{AtomicBool, Ordering};

use tauri::Manager;

const LAUNCHER_LABEL: &str = "main";
const CLIPBOARD_LABEL: &str = "clipboard";
const FORMAT_LABEL: &str = "format";

/// 唤起剪贴板面板时，格式化窗口是否为当前聚焦窗口。
/// 若是，粘贴目标就是 Lumo 自己的输入框，直接通过事件传文本，不走系统模拟按键。
static FORMAT_PASTE_TARGET: AtomicBool = AtomicBool::new(false);

const DEFAULT_HOTKEY: &str = "Alt+Space";
const DEFAULT_CLIPBOARD_HOTKEY: &str = "Control+Alt+Space";
const DEFAULT_SETTINGS_HOTKEY: &str = "Control+Alt+Comma";

pub fn default_hotkey() -> &'static str {
    DEFAULT_HOTKEY
}

pub fn default_clipboard_hotkey() -> &'static str {
    DEFAULT_CLIPBOARD_HOTKEY
}

pub fn default_settings_hotkey() -> &'static str {
    DEFAULT_SETTINGS_HOTKEY
}

fn modifier_label(token: &str) -> Option<String> {
    let upper = token.trim().to_uppercase();
    let label = if cfg!(target_os = "macos") {
        match upper.as_str() {
            "ALT" | "OPTION" => "⌥",
            "CONTROL" | "CTRL" => "⌃",
            "SHIFT" => "⇧",
            "COMMAND" | "CMD" | "SUPER" => "⌘",
            "COMMANDORCONTROL" | "COMMANDORCTRL" | "CMDORCTRL" | "CMDORCONTROL" => "⌘",
            _ => return None,
        }
    } else {
        match upper.as_str() {
            "ALT" | "OPTION" => "Alt",
            "CONTROL" | "CTRL" => "Ctrl",
            "SHIFT" => "Shift",
            "COMMAND" | "CMD" | "SUPER" => "Win",
            "COMMANDORCONTROL" | "COMMANDORCTRL" | "CMDORCTRL" | "CMDORCONTROL" => "Ctrl",
            _ => return None,
        }
    };
    Some(label.to_string())
}

/// 把 accelerator（如 `Alt+Space`）格式化为界面展示文案（如 `⌥Space`）。
pub fn format_hotkey_label(accelerator: &str) -> String {
    let mut parts: Vec<String> = Vec::new();
    for token in accelerator.split('+') {
        let trimmed = token.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some(label) = modifier_label(trimmed) {
            parts.push(label);
            continue;
        }
        let upper = trimmed.to_uppercase();
        let key = match upper.as_str() {
            "SPACE" => "Space".to_string(),
            "ENTER" => "↩".to_string(),
            "TAB" => "⇥".to_string(),
            "ESCAPE" | "ESC" => "Esc".to_string(),
            "BACKSPACE" => "⌫".to_string(),
            "COMMA" | "," => ",".to_string(),
            "ARROWUP" | "UP" => "↑".to_string(),
            "ARROWDOWN" | "DOWN" => "↓".to_string(),
            "ARROWLEFT" | "LEFT" => "←".to_string(),
            "ARROWRIGHT" | "RIGHT" => "→".to_string(),
            other => {
                if let Some(rest) = other.strip_prefix("KEY") {
                    if rest.len() == 1 {
                        rest.to_string()
                    } else {
                        other.to_string()
                    }
                } else if let Some(rest) = other.strip_prefix("DIGIT") {
                    rest.to_string()
                } else {
                    other.to_string()
                }
            }
        };
        parts.push(key);
    }
    parts.join(if cfg!(target_os = "macos") { "" } else { "+" })
}

fn current_layout(window: &tauri::WebviewWindow) -> crate::settings::service::WindowLayout {
    use tauri::Manager;
    let app = window.app_handle();
    let db = app.state::<crate::storage::db::Db>();
    let result = match db.lock() {
        Ok(conn) => crate::settings::service::window_layout(&conn).unwrap_or_default(),
        Err(_) => crate::settings::service::WindowLayout::default(),
    };
    result
}
const SETTINGS_LABEL: &str = "settings";
const SETTINGS_TABS: [&str; 10] = [
    "general",
    "quicklinks",
    "snippets",
    "clipboard",
    "applications",
    "folder-sync",
    "appearance",
    "update",
    "about",
    "licenses",
];

/// 新建设置窗口时暂存的目标页签，前端挂载后通过 `settings_take_initial_tab` 取走。
#[derive(Default)]
pub struct SettingsNav {
    pending_tab: std::sync::Mutex<Option<String>>,
}

impl SettingsNav {
    pub fn take(&self) -> Option<String> {
        self.pending_tab
            .lock()
            .ok()
            .and_then(|mut guard| guard.take())
    }

    fn set(&self, tab: Option<String>) {
        if let Ok(mut guard) = self.pending_tab.lock() {
            *guard = tab;
        }
    }
}

fn sanitize_settings_tab(tab: Option<&str>) -> Option<String> {
    tab.map(str::trim)
        .filter(|value| SETTINGS_TABS.contains(value))
        .map(str::to_string)
}
const LAUNCHER_MIN_HEIGHT: f64 = 96.0;
const LAUNCHER_MAX_HEIGHT: f64 = 760.0;

fn position_launcher(window: &tauri::WebviewWindow) {
    let layout = current_layout(window);
    let monitor = if layout.launch_screen == "primary" {
        window.primary_monitor().ok().flatten()
    } else {
        window
            .cursor_position()
            .ok()
            .and_then(|cursor| {
                window.available_monitors().ok().and_then(|monitors| {
                    monitors.into_iter().find(|m| {
                        let pos = m.position();
                        let size = m.size();
                        let left = pos.x as f64;
                        let top = pos.y as f64;
                        let right = left + size.width as f64;
                        let bottom = top + size.height as f64;
                        cursor.x >= left && cursor.x < right && cursor.y >= top && cursor.y < bottom
                    })
                })
            })
            .or_else(|| window.primary_monitor().ok().flatten())
    };

    if let Some(monitor) = monitor {
        let scale = monitor.scale_factor();
        let pos = monitor.position();
        let size = monitor.size();
        let x = pos.x as f64 / scale + (size.width as f64 / scale - layout.width) / 2.0;
        let y = pos.y as f64 / scale
            + (size.height as f64 / scale) * (layout.vertical_position / 100.0);
        let _ = window.set_position(tauri::LogicalPosition::new(x, y));
    }
}

pub fn present_launcher(app: &tauri::AppHandle) {
    hide_clipboard(app);
    let handle = app.clone();
    std::thread::spawn(move || {
        if let Some(index) = handle.try_state::<crate::applications::ApplicationIndex>() {
            index.refresh_if_stale();
        }
    });
    if let Some(window) = app.get_webview_window(LAUNCHER_LABEL) {
        position_launcher(&window);
        if let Err(err) = window.show() {
            log::warn!("launcher window show failed: {err}");
        }
        if let Err(err) = window.set_focus() {
            log::warn!("launcher window focus failed: {err}");
        }
        use tauri::Emitter;
        let _ = app.emit_to(LAUNCHER_LABEL, "launcher://shown", ());
    } else {
        log::warn!("launcher window missing: {LAUNCHER_LABEL}");
    }
}

/// 剪贴板专用热键：唤起独立的剪贴板历史窗口。
pub fn present_clipboard(app: &tauri::AppHandle) {
    #[cfg(target_os = "macos")]
    crate::platform::remember_frontmost_app();
    let format_focused = app
        .get_webview_window(FORMAT_LABEL)
        .is_some_and(|w| w.is_focused().unwrap_or(false));
    FORMAT_PASTE_TARGET.store(format_focused, Ordering::SeqCst);
    hide_launcher(app);
    if let Some(window) = app.get_webview_window(CLIPBOARD_LABEL) {
        position_launcher(&window);
        if let Err(err) = window.show() {
            log::warn!("clipboard window show failed: {err}");
        }
        if let Err(err) = window.set_focus() {
            log::warn!("clipboard window focus failed: {err}");
        }
        use tauri::Emitter;
        let _ = app.emit_to(CLIPBOARD_LABEL, "clipboard://shown", ());
    } else {
        log::warn!("clipboard window missing: {CLIPBOARD_LABEL}");
    }
}

pub fn toggle_clipboard(app: &tauri::AppHandle) {
    let Some(window) = app.get_webview_window(CLIPBOARD_LABEL) else {
        return;
    };
    if window.is_visible().unwrap_or(false) {
        hide_clipboard(app);
    } else {
        present_clipboard(app);
    }
}

/// 打开 JSON / YAML 格式化工作台（独立窗口，不沿用启动台失焦隐藏策略）。
pub fn present_format(app: &tauri::AppHandle, kind: crate::format::model::FormatToolKind) {
    hide_launcher(app);
    let window = match app.get_webview_window(FORMAT_LABEL) {
        Some(window) => window,
        None => {
            let Some(config) = app
                .config()
                .app
                .windows
                .iter()
                .find(|item| item.label == FORMAT_LABEL)
                .cloned()
            else {
                log::warn!("format window config missing: {FORMAT_LABEL}");
                return;
            };
            let Ok(builder) = tauri::WebviewWindowBuilder::from_config(app, &config) else {
                log::warn!("format window builder creation failed: {FORMAT_LABEL}");
                return;
            };
            let window = match builder.build() {
                Ok(window) => window,
                Err(err) => {
                    log::warn!("format window create failed: {err}");
                    return;
                }
            };
            #[cfg(target_os = "windows")]
            if let Ok(hwnd) = window.hwnd() {
                crate::platform::apply_rounded_corners(hwnd);
            }
            let _ = crate::theme::service::apply_to_new_window(&window, app);
            window
        }
    };
    if let Err(err) = window.show() {
        log::warn!("format window show failed: {err}");
    }
    if let Err(err) = window.set_focus() {
        log::warn!("format window focus failed: {err}");
    }
    use tauri::Emitter;
    let _ = app.emit_to(
        FORMAT_LABEL,
        "format://open",
        serde_json::json!({ "kind": kind }),
    );
}

pub fn hide_format(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window(FORMAT_LABEL) {
        let _ = window.hide();
    }
}

/// 若剪贴板面板是从格式化窗口唤起的，直接把文本投递到其输入区并返回 true；
/// 绕过系统模拟按键与辅助功能权限，避免修饰键丢失退化成裸字符。
pub fn try_paste_into_format(app: &tauri::AppHandle, text: Option<&str>) -> bool {
    let was_target = FORMAT_PASTE_TARGET.swap(false, Ordering::SeqCst);
    let Some(text) = text.filter(|text| !text.is_empty()) else {
        return false;
    };
    if !was_target {
        return false;
    }
    use tauri::Emitter;
    hide_clipboard(app);
    if let Some(window) = app.get_webview_window(FORMAT_LABEL) {
        let _ = window.show();
        let _ = window.set_focus();
    }
    let _ = app.emit_to(
        FORMAT_LABEL,
        "format://paste-text",
        serde_json::json!({ "text": text }),
    );
    true
}

pub fn hide_launcher(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window(LAUNCHER_LABEL) {
        let _ = window.hide();
    }
}

pub fn hide_clipboard(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window(CLIPBOARD_LABEL) {
        let _ = window.hide();
    }
}

pub fn toggle_launcher(app: &tauri::AppHandle) {
    let Some(window) = app.get_webview_window(LAUNCHER_LABEL) else {
        log::warn!("launcher window missing on toggle: {LAUNCHER_LABEL}");
        return;
    };
    if window.is_visible().unwrap_or(false) {
        let _ = window.hide();
    } else {
        present_launcher(app);
    }
}

pub fn set_launcher_height(window: &tauri::WebviewWindow, height: f64) -> Result<(), String> {
    let layout = current_layout(window);
    let height = height.clamp(LAUNCHER_MIN_HEIGHT, LAUNCHER_MAX_HEIGHT);
    window
        .set_size(tauri::Size::Logical(tauri::LogicalSize::new(
            layout.width,
            height,
        )))
        .map_err(|e| e.to_string())
}

pub fn open_settings(app: &tauri::AppHandle, tab: Option<&str>) -> Result<(), String> {
    let tab = sanitize_settings_tab(tab);
    if let Some(window) = app.get_webview_window(SETTINGS_LABEL) {
        if let Err(err) = window.show() {
            log::warn!("settings window show failed: {err}");
        }
        if let Err(err) = window.set_focus() {
            log::warn!("settings window focus failed: {err}");
        }
        if let Some(tab) = tab {
            use tauri::Emitter;
            let _ = app.emit_to(
                SETTINGS_LABEL,
                "settings://navigate",
                serde_json::json!({ "tab": tab }),
            );
        }
        return Ok(());
    }
    if let Some(tab) = tab {
        if let Some(nav) = app.try_state::<SettingsNav>() {
            nav.set(Some(tab));
        }
    }
    // Windows 分支需要重新赋值 builder，macOS 下该 mut 未使用
    #[allow(unused_mut)]
    let mut builder = tauri::WebviewWindowBuilder::new(
        app,
        SETTINGS_LABEL,
        tauri::WebviewUrl::App("settings.html".into()),
    )
    .title("Lumo 设置")
    .inner_size(1152.0, 720.0)
    .min_inner_size(820.0, 560.0)
    .center();
    // Windows 去掉原生标题栏，由前端 TitleBar 承接品牌与窗口控制，避免与界面割裂
    #[cfg(target_os = "windows")]
    {
        builder = builder.decorations(false).shadow(true);
    }
    let window = builder.build().map_err(|e| {
        log::warn!("settings window create failed: {e}");
        e.to_string()
    })?;
    #[cfg(target_os = "windows")]
    if let Ok(hwnd) = window.hwnd() {
        // SetWindowSubclass 只能在窗口所属线程（主线程）调用
        let raw = hwnd.0 as isize;
        let _ = window.run_on_main_thread(move || {
            let hwnd = windows::Win32::Foundation::HWND(raw as *mut core::ffi::c_void);
            crate::platform::suppress_system_menu_on_record(hwnd);
            crate::platform::apply_rounded_corners(hwnd);
        });
    }
    // 新建窗口后必须显式 show + set_focus：macOS 上 set_focus 会激活应用并把窗口置前，
    // 否则 Accessory 应用首次打开设置窗口会落在其他应用后面，看起来像“没反应”。
    let _ = crate::theme::service::apply_to_new_window(&window, app);
    let app_for_events = app.clone();
    window.on_window_event(move |event| match event {
        tauri::WindowEvent::CloseRequested { .. } | tauri::WindowEvent::Destroyed => {
            let handle = app_for_events.clone();
            std::thread::spawn(move || {
                crate::hotkey_capture::stop_capture();
                let _ = crate::settings::service::resume_hotkeys(&handle);
            });
        }
        _ => {}
    });
    if let Err(err) = window.show() {
        log::warn!("settings window show failed: {err}");
    }
    if let Err(err) = window.set_focus() {
        log::warn!("settings window focus failed: {err}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_hotkey_label_handles_comma() {
        assert!(format_hotkey_label("Control+Alt+Comma").ends_with(','));
        assert!(default_settings_hotkey()
            .parse::<tauri_plugin_global_shortcut::Shortcut>()
            .is_ok());
    }
}
