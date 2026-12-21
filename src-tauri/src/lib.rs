use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    Manager, WindowEvent,
};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

mod clipboard;
mod commands;
mod error;
mod platform;
mod quicklink;
mod search;
mod storage;
mod theme;
mod window;

#[cfg(test)]
mod export_bindings;

#[cfg(target_os = "macos")]
const LAUNCHER_HOTKEY: &str = "Alt+Space";
#[cfg(not(target_os = "macos"))]
const LAUNCHER_HOTKEY: &str = "Control+Space";

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            window::present_launcher(app);
        }))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state() == ShortcutState::Pressed {
                        window::toggle_launcher(app);
                    }
                })
                .build(),
        )
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            commands::window::hide_launcher_cmd,
            commands::window::set_launcher_height,
            commands::window::open_settings,
            commands::quicklink::quicklink_list,
            commands::quicklink::quicklink_create,
            commands::quicklink::quicklink_update,
            commands::quicklink::quicklink_delete,
            commands::quicklink::quicklink_execute,
            commands::search::search_items,
            commands::clipboard::clipboard_list,
            commands::clipboard::clipboard_paste,
            commands::clipboard::clipboard_delete,
            commands::clipboard::clipboard_toggle_pin,
            commands::clipboard::clipboard_clear,
            commands::clipboard::clipboard_get_image,
            commands::clipboard::clipboard_set_paused,
            commands::clipboard::clipboard_paused,
            commands::clipboard::permission_status,
            commands::clipboard::open_accessibility_settings,
            commands::theme::theme_get_state,
            commands::theme::theme_set_preferences,
            commands::theme::theme_save_custom,
            commands::theme::theme_delete_custom
        ])
        .setup(|app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            let db_path = app.path().app_data_dir()?.join("lumo.db");
            let conn = storage::db::open(&db_path)?;
            quicklink::service::ensure_seeded(&conn)?;
            app.manage(storage::db::Db(std::sync::Mutex::new(conn)));
            app.manage(clipboard::service::ClipboardRuntime::default());
            clipboard::watcher::start(app.handle().clone());

            let launcher = app
                .get_webview_window("main")
                .expect("launcher window missing");

            let system_base = match launcher.theme() {
                Ok(tauri::Theme::Light) => theme::model::ThemeBase::Light,
                _ => theme::model::ThemeBase::Dark,
            };
            app.manage(theme::service::ThemeRuntime::new(system_base));
            theme::service::apply_initial(app.handle())?;

            let launcher_for_blur = launcher.clone();
            let app_handle_for_theme = app.handle().clone();
            launcher.on_window_event(move |event| {
                match event {
                    WindowEvent::Focused(false) => {
                        let _ = launcher_for_blur.hide();
                    }
                    WindowEvent::ThemeChanged(theme) => {
                        theme::service::handle_system_theme_changed(&app_handle_for_theme, *theme);
                    }
                    _ => {}
                }
            });

            let show_item = MenuItem::with_id(app, "show", "显示 Lumo", true, None::<&str>)?;
            let settings_item = MenuItem::with_id(app, "settings", "设置…", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show_item, &settings_item, &quit_item])?;

            let mut tray = TrayIconBuilder::new()
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "show" => window::present_launcher(app),
                    "settings" => {
                        let _ = window::open_settings(app);
                    }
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
