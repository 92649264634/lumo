//! Quicklink 单条全局热键注册：每次数据变更后按数据库重新同步注册表。

use std::sync::Mutex;

use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut};

use crate::storage::db::Db;
use crate::storage::quicklinks_repo;

static REGISTERED: Mutex<Vec<String>> = Mutex::new(Vec::new());
static SUSPENDED: Mutex<Vec<String>> = Mutex::new(Vec::new());

pub fn accelerator_matches(accelerator: &str, shortcut: &Shortcut) -> bool {
    accelerator
        .parse::<Shortcut>()
        .map(|parsed| &parsed == shortcut)
        .unwrap_or(false)
}

fn reserved_accelerators(conn: &rusqlite::Connection) -> Vec<String> {
    crate::settings::service::load_settings(conn)
        .map(|settings| {
            vec![
                settings.general.hotkey,
                settings.general.clipboard_hotkey,
                settings.general.settings_hotkey,
            ]
        })
        .unwrap_or_default()
}

/// 按当前 Quicklink 表重新注册所有单条热键（先注销旧的）。
pub fn sync(app: &AppHandle) {
    let manager = app.global_shortcut();
    if let Ok(mut guard) = REGISTERED.lock() {
        for accel in guard.iter() {
            let _ = manager.unregister(accel.as_str());
        }
        guard.clear();
    }

    let (links, reserved) = {
        let db = app.state::<Db>();
        let Ok(conn) = db.lock() else { return };
        let links = quicklinks_repo::list(&conn).unwrap_or_default();
        let reserved = reserved_accelerators(&conn);
        (links, reserved)
    };

    let mut registered: Vec<String> = Vec::new();
    for quicklink in links {
        let Some(accel) = quicklink
            .hotkey
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        else {
            continue;
        };
        if reserved.iter().any(|item| item == accel) {
            log::warn!(
                "quicklink '{}' hotkey {accel} conflicts with launcher/clipboard/settings hotkey; skipped",
                quicklink.title
            );
            continue;
        }
        if registered.iter().any(|item| item == accel) {
            continue;
        }
        match manager.register(accel) {
            Ok(()) => registered.push(accel.to_string()),
            Err(err) => log::warn!(
                "failed to register quicklink hotkey {accel} for '{}': {err}",
                quicklink.title
            ),
        }
    }
    if let Ok(mut guard) = REGISTERED.lock() {
        *guard = registered;
    }
}

/// 录制快捷键期间临时注销所有 Quicklink 热键。
pub fn suspend(app: &AppHandle) {
    let manager = app.global_shortcut();
    if let Ok(mut guard) = REGISTERED.lock() {
        if let Ok(mut suspended) = SUSPENDED.lock() {
            *suspended = guard.clone();
        }
        for accel in guard.iter() {
            let _ = manager.unregister(accel.as_str());
        }
        guard.clear();
    }
}

/// 录制结束后恢复 Quicklink 热键注册。
pub fn resume(app: &AppHandle) {
    let manager = app.global_shortcut();
    let list = {
        let mut guard = match SUSPENDED.lock() {
            Ok(guard) => guard,
            Err(_) => return,
        };
        std::mem::take(&mut *guard)
    };
    let mut registered: Vec<String> = Vec::new();
    for accel in list {
        match manager.register(accel.as_str()) {
            Ok(()) => registered.push(accel),
            Err(err) => log::warn!("failed to resume quicklink hotkey {accel}: {err}"),
        }
    }
    if let Ok(mut guard) = REGISTERED.lock() {
        *guard = registered;
    }
}
