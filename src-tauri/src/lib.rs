use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    Emitter, Manager, WindowEvent,
};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

mod applications;
mod clipboard;
mod commands;
mod error;
mod format;
mod hotkey_capture;
mod platform;
mod quicklink;
mod search;
mod settings;
mod snippet;
mod storage;
mod sync;
mod theme;
mod update;
mod window;

#[cfg(test)]
mod export_bindings;

const AUTOSTART_ARG: &str = "--autostart";

fn launched_from_autostart() -> bool {
    std::env::args().skip(1).any(|arg| arg == AUTOSTART_ARG)
}

fn should_hide_on_blur(app: &tauri::AppHandle) -> bool {
    let db = app.state::<storage::db::Db>();
    let result = match db.lock() {
        Ok(conn) => settings::service::hide_on_blur_enabled(&conn),
        Err(_) => true,
    };
    result
}

fn shortcut_matches(shortcut: &tauri_plugin_global_shortcut::Shortcut, accelerator: &str) -> bool {
    accelerator
        .parse::<tauri_plugin_global_shortcut::Shortcut>()
        .map(|parsed| &parsed == shortcut)
        .unwrap_or(false)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            window::present_launcher(app);
        }))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, event| {
                    if event.state() != ShortcutState::Pressed {
                        return;
                    }
                    // 快捷键录制期间全局热键已注销；再加一道防线，忽略迟到的按键事件
                    if settings::service::hotkeys_suspended() || settings::service::hotkey_recording() {
                        log::info!("ignored global shortcut while recording hotkey");
                        return;
                    }
                    let (launcher_accel, clipboard_accel, settings_accel) =
                        match settings::service::get_settings(app) {
                            Ok(value) => (
                                value.general.hotkey,
                                value.general.clipboard_hotkey,
                                value.general.settings_hotkey,
                            ),
                            Err(_) => (
                                window::default_hotkey().to_string(),
                                window::default_clipboard_hotkey().to_string(),
                                window::default_settings_hotkey().to_string(),
                            ),
                        };
                    if shortcut_matches(shortcut, &launcher_accel) {
                        log::info!("global shortcut: launcher");
                        window::toggle_launcher(app);
                    } else if shortcut_matches(shortcut, &clipboard_accel) {
                        log::info!("global shortcut: clipboard");
                        window::toggle_clipboard(app);
                    } else if shortcut_matches(shortcut, &settings_accel) {
                        log::info!("global shortcut: settings");
                        let handle = app.clone();
                        if let Err(err) = app.run_on_main_thread(move || {
                            if let Err(err) = window::open_settings(&handle, None) {
                                log::warn!(
                                    "failed to open settings window from global shortcut: {err}"
                                );
                            }
                        }) {
                            log::warn!(
                                "failed to schedule settings window open from global shortcut: {err}"
                            );
                        }
                    } else {
                        let list = {
                            let db = app.state::<storage::db::Db>();
                            let result = match db.lock() {
                                Ok(conn) => crate::storage::quicklinks_repo::list(&conn)
                                    .unwrap_or_default(),
                                Err(_) => Vec::new(),
                            };
                            result
                        };
                        if let Some(quicklink) = list.into_iter().find(|quicklink| {
                            quicklink
                                .hotkey
                                .as_deref()
                                .map(|accel| quicklink::hotkeys::accelerator_matches(accel, shortcut))
                                .unwrap_or(false)
                        }) {
                            match quicklink::execute::execute(&quicklink, None, app) {
                                Ok(()) => {
                                    {
                                        let db = app.state::<storage::db::Db>();
                                        let result = db.lock().map(|conn| {
                                            let _ = quicklink::service::mark_used(&conn, &quicklink.id);
                                        });
                                        let _ = result;
                                    }
                                    let _ = app.emit("quicklinks://changed", ());
                                    log::info!(
                                        "quicklink hotkey executed: title={:?}",
                                        quicklink.title
                                    );
                                }
                                Err(err) => {
                                    log::warn!(
                                        "quicklink hotkey '{}' failed: {err}",
                                        quicklink.title
                                    );
                                }
                            }
                        }
                    }
                })
                .build(),
        )
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec![AUTOSTART_ARG]),
        ))
        .plugin(
            tauri_plugin_log::Builder::new()
                .targets([
                    tauri_plugin_log::Target::new(tauri_plugin_log::TargetKind::Stdout),
                    tauri_plugin_log::Target::new(tauri_plugin_log::TargetKind::LogDir {
                        file_name: Some("lumo".into()),
                    }),
                ])
                .level(log::LevelFilter::Info)
                .build(),
        )
        .invoke_handler(tauri::generate_handler![
            commands::window::hide_launcher_cmd,
            commands::window::set_launcher_height,
            commands::window::open_settings,
            commands::window::settings_take_initial_tab,
            commands::quicklink::quicklink_list,
            commands::quicklink::quicklink_create,
            commands::quicklink::quicklink_update,
            commands::quicklink::quicklink_delete,
            commands::quicklink::quicklink_execute,
            commands::quicklink::quicklink_clear,
            commands::quicklink::quicklink_move,
            commands::quicklink::quicklink_reset_usage,
            commands::quicklink::quicklink_set_fallback,
            commands::quicklink::quicklink_set_hotkey,
            commands::quicklink::quicklink_favicons,
            commands::snippet::snippet_list,
            commands::snippet::snippet_create,
            commands::snippet::snippet_update,
            commands::snippet::snippet_delete,
            commands::snippet::snippet_move,
            commands::snippet::snippet_paste,
            commands::search::search_items,
            commands::search::application_list,
            commands::search::application_default_scopes,
            commands::search::open_application,
            commands::search::application_icon,
            commands::search::reveal_application,
            commands::search::copy_application_path,
            commands::search::create_quicklink_from_application,
            commands::clipboard::clipboard_list,
            commands::clipboard::clipboard_paste,
            commands::clipboard::clipboard_stats,
            commands::clipboard::clipboard_cleanup_cache,
            commands::clipboard::clipboard_paste_merged,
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
            commands::theme::theme_delete_custom,
            commands::quicklink::quicklink_export_file,
            commands::quicklink::quicklink_list_bookmark_sources,
            commands::quicklink::quicklink_preview_bookmarks_source,
            commands::quicklink::quicklink_pick_bookmarks_file,
            commands::quicklink::quicklink_import_bookmarks,
            commands::quicklink::quicklink_import_file,
            commands::theme::theme_export_file,
            commands::theme::theme_import_file,
            commands::system::autostart_get,
            commands::system::autostart_set,
            commands::system::onboarding_state,
            commands::system::onboarding_complete,
            commands::system::app_info,
            commands::system::open_data_dir,
            commands::system::open_log_dir,
            commands::system::open_folder_path,
            commands::system::copy_text,
            commands::system::frontend_log,
            commands::system::hotkeys_suspend,
            commands::system::hotkeys_resume,
            commands::system::frontmost_app,
            commands::system::spotlight_hotkey,
            commands::system::disable_spotlight_hotkey,
            commands::system::hotkey_capture_start,
            commands::system::hotkey_capture_stop,
            commands::system::hotkey_recording_set,
            commands::system::open_feedback_page,
            commands::system::open_external_url,
            commands::system::export_diagnostics,
            commands::update::update_get_state,
            commands::update::update_check,
            commands::update::update_download,
            commands::update::update_install,
            commands::update::update_get_version_notes,
            commands::update::update_ack_release_notes,
            commands::update::open_releases_page,
            commands::folder_sync::folder_sync_get_config,
            commands::folder_sync::folder_sync_update_config,
            commands::folder_sync::folder_sync_validate,
            commands::folder_sync::folder_sync_pick_folder,
            commands::folder_sync::folder_sync_run,
            commands::settings::settings_get,
            commands::settings::settings_update_section,
            commands::format::format_text,
            commands::format::format_json_escape,
            commands::format::format_clipboard_write,
            commands::window::open_format_tool,
            commands::window::hide_format_tool,
            commands::window::back_to_launcher_from_format
        ])
        .setup(|app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            let db_path = app.path().app_data_dir()?.join("lumo.db");
            let conn = storage::db::open(&db_path)?;
            quicklink::service::ensure_seeded(&conn)?;
            app.manage(storage::db::Db(std::sync::Mutex::new(conn)));
            app.manage(quicklink::favicon::FaviconRuntime::default());
            let (app_scopes, app_deep_search) = {
                let db_state = app.state::<storage::db::Db>();
                let conn = db_state.lock()?;
                let settings = settings::service::load_settings(&conn)?;
                (
                    settings.applications.scopes,
                    settings.applications.deep_search,
                )
            };
            let app_index = applications::ApplicationIndex::default();
            app_index.configure(app_scopes, app_deep_search);
            app.manage(app_index);
            app.state::<applications::ApplicationIndex>().refresh();
            app.manage(clipboard::service::ClipboardRuntime::default());
            let update_runtime = {
                let db_state = app.state::<storage::db::Db>();
                let conn = db_state.lock()?;
                update::service::load_runtime(&conn)?
            };
            app.manage(update_runtime);
            app.manage(window::SettingsNav::default());
            // 先以占位系统明暗注册主题状态，窗口创建后再用窗口的系统主题校准；
            // 这样前端在窗口刚加载时就调用 theme_get_state 也不会落在状态未注册的窗口期。
            app.manage(theme::service::ThemeRuntime::new(
                theme::model::ThemeBase::Dark,
            ));

            // 配置中的窗口（create: false）改为在全部状态注册完成后再创建，避免 WebView
            // 立即发起的 theme_get_state / settings_get 等调用先于 manage 触发 panic。
            for window_config in &app.config().app.windows {
                tauri::WebviewWindowBuilder::from_config(app.handle(), window_config)?.build()?;
            }

            let launcher = app
                .get_webview_window("main")
                .expect("launcher window missing");
            let system_base = match launcher.theme() {
                Ok(tauri::Theme::Light) => theme::model::ThemeBase::Light,
                _ => theme::model::ThemeBase::Dark,
            };
            app.state::<theme::service::ThemeRuntime>()
                .set_system_base(system_base);
            theme::service::apply_initial(app.handle())?;
            clipboard::watcher::start(app.handle().clone());

            let needs_onboarding = {
                let db_state = app.state::<storage::db::Db>();
                let conn = db_state.lock()?;
                storage::settings_repo::get(&conn, "onboarding.completed")?.as_deref() != Some("1")
            };
            if needs_onboarding {
                let handle = app.handle().clone();
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_millis(800));
                    let handle_inner = handle.clone();
                    let _ = handle.run_on_main_thread(move || {
                        let _ = window::open_settings(&handle_inner, None);
                    });
                });
            } else if !launched_from_autostart() {
                // 手动启动（含双击图标）时自动展示启动台，避免看起来没有启动；
                // 开机自启携带 --autostart，保持后台静默。
                let handle = app.handle().clone();
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_millis(500));
                    let inner = handle.clone();
                    let _ = handle.run_on_main_thread(move || {
                        window::present_launcher(&inner);
                    });
                });
            }

            let launcher_for_blur = launcher.clone();
            let app_handle_for_theme = app.handle().clone();
            launcher.on_window_event(move |event| {
                match event {
                    WindowEvent::Focused(false) => {
                        if should_hide_on_blur(&app_handle_for_theme) {
                            window::hide_launcher(&app_handle_for_theme);
                            let _ = &launcher_for_blur;
                        }
                    }
                    WindowEvent::ThemeChanged(theme) => {
                        theme::service::handle_system_theme_changed(&app_handle_for_theme, *theme);
                    }
                    _ => {}
                }
            });

            let clipboard_panel = app
                .get_webview_window("clipboard")
                .expect("clipboard window missing");
            let clipboard_for_blur = clipboard_panel.clone();
            let app_handle_for_clipboard_blur = app.handle().clone();
            clipboard_panel.on_window_event(move |event| {
                if let WindowEvent::Focused(false) = event {
                    if should_hide_on_blur(&app_handle_for_clipboard_blur) {
                        window::hide_clipboard(&app_handle_for_clipboard_blur);
                        let _ = &clipboard_for_blur;
                    }
                }
            });

            let show_item = MenuItem::with_id(app, "show", "显示 Lumo", true, None::<&str>)?;
            let pause_item = MenuItem::with_id(
                app,
                "clipboard-pause",
                "暂停 / 恢复剪贴板记录",
                true,
                None::<&str>,
            )?;
            let settings_item = MenuItem::with_id(app, "settings", "设置…", true, None::<&str>)?;
            let restart_item = MenuItem::with_id(app, "restart", "重启", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;
            let menu = Menu::with_items(
                app,
                &[
                    &show_item,
                    &pause_item,
                    &settings_item,
                    &restart_item,
                    &quit_item,
                ],
            )?;

            let mut tray = TrayIconBuilder::new()
                .menu(&menu)
                .tooltip("Lumo")
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "show" => window::present_launcher(app),
                    "clipboard-pause" => {
                        let runtime = app.state::<clipboard::service::ClipboardRuntime>();
                        let next = !clipboard::service::is_paused(&runtime);
                        clipboard::service::set_paused(&runtime, next);
                        log::info!("clipboard paused = {next}");
                    }
                    "settings" => {
                        let _ = window::open_settings(app, None);
                    }
                    "restart" => app.restart(),
                    "quit" => app.exit(0),
                    _ => {}
                });
            if let Some(icon) = app.default_window_icon() {
                tray = tray.icon(icon.clone());
            }
            tray.build(app)?;

            let (initial_hotkey, initial_clipboard_hotkey, initial_settings_hotkey) = {
                let db_state = app.state::<storage::db::Db>();
                let conn = db_state.lock()?;
                let loaded = settings::service::load_settings(&conn)?;
                (
                    loaded.general.hotkey,
                    loaded.general.clipboard_hotkey,
                    loaded.general.settings_hotkey,
                )
            };
            match app.global_shortcut().register(initial_hotkey.as_str()) {
                Ok(()) => log::info!("global shortcut registered: {initial_hotkey}"),
                Err(err) => {
                    let fallback = window::default_hotkey();
                    if fallback != initial_hotkey {
                        log::warn!(
                            "failed to register configured hotkey {initial_hotkey}: {err}; falling back to default {fallback}"
                        );
                        match app.global_shortcut().register(fallback) {
                            Ok(()) => log::info!("fallback shortcut registered: {fallback}"),
                            Err(fallback_err) => log::warn!(
                                "failed to register fallback hotkey {fallback}: {fallback_err}; launcher hotkey unavailable"
                            ),
                        }
                    } else {
                        log::warn!(
                            "failed to register hotkey {initial_hotkey}: {err}; launcher hotkey unavailable (another app may occupy it); open Lumo from the tray or change the hotkey in settings"
                        );
                    }
                }
            }
            if initial_clipboard_hotkey != initial_hotkey {
                match app.global_shortcut().register(initial_clipboard_hotkey.as_str()) {
                    Ok(()) => log::info!(
                        "clipboard shortcut registered: {initial_clipboard_hotkey}"
                    ),
                    Err(err) => log::warn!(
                        "failed to register clipboard hotkey {initial_clipboard_hotkey}: {err}"
                    ),
                }
            }
            if initial_settings_hotkey != initial_hotkey
                && initial_settings_hotkey != initial_clipboard_hotkey
            {
                match app.global_shortcut().register(initial_settings_hotkey.as_str()) {
                    Ok(()) => log::info!("settings shortcut registered: {initial_settings_hotkey}"),
                    Err(err) => log::warn!(
                        "failed to register settings hotkey {initial_settings_hotkey}: {err}"
                    ),
                }
            } else {
                log::warn!(
                    "settings hotkey {initial_settings_hotkey} conflicts with launcher/clipboard hotkey; skipped"
                );
            }
            quicklink::hotkeys::sync(app.handle());
            log::info!("Lumo {} started", env!("CARGO_PKG_VERSION"));
            update::service::register_notification_actions(app.handle());
            update::service::on_startup(app.handle().clone());

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Lumo");
}
