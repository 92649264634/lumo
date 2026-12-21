use tauri::Manager;

const LAUNCHER_LABEL: &str = "main";
#[cfg(target_os = "macos")]
const LAUNCHER_HOTKEY: &str = "Alt+Space";
#[cfg(not(target_os = "macos"))]
const LAUNCHER_HOTKEY: &str = "Control+Space";
#[cfg(target_os = "macos")]
const LAUNCHER_HOTKEY_LABEL: &str = "⌥Space";
#[cfg(not(target_os = "macos"))]
const LAUNCHER_HOTKEY_LABEL: &str = "Ctrl+Space";

pub fn launcher_hotkey() -> &'static str {
    LAUNCHER_HOTKEY
}

pub fn launcher_hotkey_label() -> &'static str {
    LAUNCHER_HOTKEY_LABEL
}
const SETTINGS_LABEL: &str = "settings";
const LAUNCHER_WIDTH: f64 = 640.0;
const LAUNCHER_MIN_HEIGHT: f64 = 96.0;
const LAUNCHER_MAX_HEIGHT: f64 = 520.0;

fn position_launcher(window: &tauri::WebviewWindow) {
    let monitor = window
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
        .or_else(|| window.primary_monitor().ok().flatten());

    if let Some(monitor) = monitor {
        let scale = monitor.scale_factor();
        let pos = monitor.position();
        let size = monitor.size();
        let x = pos.x as f64 / scale + (size.width as f64 / scale - LAUNCHER_WIDTH) / 2.0;
        let y = pos.y as f64 / scale + (size.height as f64 / scale) * 0.18;
        let _ = window.set_position(tauri::LogicalPosition::new(x, y));
    }
}

pub fn present_launcher(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window(LAUNCHER_LABEL) {
        position_launcher(&window);
        let _ = window.show();
        let _ = window.set_focus();
        use tauri::Emitter;
        let _ = app.emit("launcher://shown", ());
    }
}

pub fn hide_launcher(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window(LAUNCHER_LABEL) {
        let _ = window.hide();
    }
}

pub fn toggle_launcher(app: &tauri::AppHandle) {
    let Some(window) = app.get_webview_window(LAUNCHER_LABEL) else {
        return;
    };
    if window.is_visible().unwrap_or(false) {
        let _ = window.hide();
    } else {
        present_launcher(app);
    }
}

pub fn set_launcher_height(
    window: &tauri::WebviewWindow,
    height: f64,
) -> Result<(), String> {
    let height = height.clamp(LAUNCHER_MIN_HEIGHT, LAUNCHER_MAX_HEIGHT);
    window
        .set_size(tauri::Size::Logical(tauri::LogicalSize::new(
            LAUNCHER_WIDTH,
            height,
        )))
        .map_err(|e| e.to_string())
}

pub fn open_settings(app: &tauri::AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window(SETTINGS_LABEL) {
        let _ = window.show();
        let _ = window.set_focus();
        return Ok(());
    }
    let window = tauri::WebviewWindowBuilder::new(
        app,
        SETTINGS_LABEL,
        tauri::WebviewUrl::App("settings.html".into()),
    )
    .title("Lumo 设置")
    .inner_size(900.0, 640.0)
    .min_inner_size(760.0, 520.0)
    .center()
    .build()
    .map_err(|e| e.to_string())?;
    // 新建窗口后必须显式 show + set_focus：macOS 上 set_focus 会激活应用并把窗口置前，
    // 否则 Accessory 应用首次打开设置窗口会落在其他应用后面，看起来像“没反应”。
    let _ = crate::theme::service::apply_to_new_window(&window, app);
    let _ = window.show();
    let _ = window.set_focus();
    Ok(())
}
