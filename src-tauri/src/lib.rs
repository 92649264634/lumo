use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    AppHandle, Emitter, Manager, WindowEvent,
};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

const LAUNCHER_LABEL: &str = "main";
const LAUNCHER_WIDTH: f64 = 640.0;
const LAUNCHER_MIN_HEIGHT: f64 = 96.0;
const LAUNCHER_MAX_HEIGHT: f64 = 520.0;
#[cfg(target_os = "macos")]
const LAUNCHER_HOTKEY: &str = "Alt+Space";
#[cfg(not(target_os = "macos"))]
const LAUNCHER_HOTKEY: &str = "Control+Space";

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

fn present_launcher(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(LAUNCHER_LABEL) {
        position_launcher(&window);
        let _ = window.show();
        let _ = window.set_focus();
        let _ = app.emit("launcher://shown", ());
    }
}

fn hide_launcher(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(LAUNCHER_LABEL) {
        let _ = window.hide();
    }
}

fn toggle_launcher(app: &AppHandle) {
    let Some(window) = app.get_webview_window(LAUNCHER_LABEL) else {
        return;
    };
    if window.is_visible().unwrap_or(false) {
        let _ = window.hide();
    } else {
        present_launcher(app);
    }
}

#[tauri::command]
fn hide_launcher_cmd(app: AppHandle) {
    hide_launcher(&app);
}

#[tauri::command]
fn set_launcher_height(window: tauri::WebviewWindow, height: f64) -> Result<(), String> {
    let height = height.clamp(LAUNCHER_MIN_HEIGHT, LAUNCHER_MAX_HEIGHT);
    window
        .set_size(tauri::Size::Logical(tauri::LogicalSize::new(
            LAUNCHER_WIDTH,
            height,
        )))
        .map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            present_launcher(app);
        }))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state() == ShortcutState::Pressed {
                        toggle_launcher(app);
                    }
                })
                .build(),
        )
        .invoke_handler(tauri::generate_handler![
            hide_launcher_cmd,
            set_launcher_height
        ])
        .setup(|app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            let launcher = app
                .get_webview_window(LAUNCHER_LABEL)
                .expect("launcher window missing");

            #[cfg(target_os = "macos")]
            {
                use window_vibrancy::{apply_vibrancy, NSVisualEffectMaterial, NSVisualEffectState};
                apply_vibrancy(
                    &launcher,
                    NSVisualEffectMaterial::HudWindow,
                    Some(NSVisualEffectState::Active),
                    Some(10.0),
                )
                .expect("failed to apply vibrancy");
            }

            let launcher_for_blur = launcher.clone();
            launcher.on_window_event(move |event| {
                if let WindowEvent::Focused(false) = event {
                    let _ = launcher_for_blur.hide();
                }
            });

            let show_item = MenuItem::with_id(app, "show", "显示 Lumo", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show_item, &quit_item])?;

            let mut tray = TrayIconBuilder::new()
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "show" => present_launcher(app),
                    "quit" => app.exit(0),
                    _ => {}
                });
            if let Some(icon) = app.default_window_icon() {
                tray = tray.icon(icon.clone());
            }
            tray.build(app)?;

            app.global_shortcut().register(LAUNCHER_HOTKEY)?;

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Lumo");
}
