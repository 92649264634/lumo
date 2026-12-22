//! 已安装应用索引：启动器检索与打开应用（参考 Alfred / Raycast 的默认应用结果）。

use std::path::{Path, PathBuf};
use std::collections::HashMap;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::RwLock;

use serde::{Deserialize, Serialize};

use crate::error::AppError;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ApplicationEntry {
    pub id: String,
    pub name: String,
    pub path: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AppUsage {
    pub app_id: String,
    pub use_count: i64,
    pub last_used_at: Option<i64>,
}

#[derive(Default)]
pub struct ApplicationIndex {
    apps: RwLock<Vec<ApplicationEntry>>,
    icons: RwLock<HashMap<String, String>>,
    last_refresh_ms: AtomicI64,
}

const REFRESH_INTERVAL_MS: i64 = 60_000;

impl ApplicationIndex {
    pub fn snapshot(&self) -> Vec<ApplicationEntry> {
        self.apps
            .read()
            .map(|guard| guard.clone())
            .unwrap_or_default()
    }

    pub fn refresh(&self) -> usize {
        let apps = scan_applications();
        let count = apps.len();
        if let Ok(mut guard) = self.apps.write() {
            *guard = apps;
        }
        self.last_refresh_ms
            .store(now_ms(), Ordering::SeqCst);
        log::info!("application index refreshed: {count} apps");
        count
    }

    /// 启动器唤起时后台调用：超过 60 秒才重新扫描，避免每次唤起都读目录。
    pub fn refresh_if_stale(&self) -> usize {
        let now = now_ms();
        let last = self.last_refresh_ms.load(Ordering::SeqCst);
        if last > 0 && now - last < REFRESH_INTERVAL_MS {
            return self.snapshot().len();
        }
        self.refresh()
    }

    pub fn cached_icon(&self, id: &str) -> Option<String> {
        self.icons
            .read()
            .ok()
            .and_then(|guard| guard.get(id).cloned())
    }

    pub fn store_icon(&self, id: &str, data_url: &str) {
        if let Ok(mut guard) = self.icons.write() {
            guard.insert(id.to_string(), data_url.to_string());
        }
    }

    pub fn extract_icon(&self, id: &str) -> Option<String> {
        let entry = self.get(id)?;
        crate::platform::app_icon_data_url(&entry.path)
    }

    pub fn get(&self, id: &str) -> Option<ApplicationEntry> {
        self.apps
            .read()
            .map(|guard| guard.iter().find(|app| app.id == id).cloned())
            .unwrap_or(None)
    }

}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn sort_dedup(apps: &mut Vec<ApplicationEntry>) {
    apps.sort_by(|a, b| {
        a.name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then_with(|| a.path.cmp(&b.path))
    });
    apps.dedup_by(|a, b| a.id == b.id);
}

#[cfg(target_os = "macos")]
fn scan_macos_dir(dir: &Path, depth: usize, out: &mut Vec<ApplicationEntry>) {
    if depth > 2 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let file_name = entry.file_name().to_string_lossy().into_owned();
        if file_name.starts_with('.') {
            continue;
        }
        if file_name.to_lowercase().ends_with(".app") && path.is_dir() {
            let display = file_name[..file_name.len() - 4].to_string();
            let path_str = path.to_string_lossy().into_owned();
            out.push(ApplicationEntry {
                id: path_str.clone(),
                name: display,
                path: path_str,
            });
            continue;
        }
        if path.is_dir() {
            scan_macos_dir(&path, depth + 1, out);
        }
    }
}

#[cfg(target_os = "macos")]
fn scan_applications() -> Vec<ApplicationEntry> {
    let mut roots: Vec<PathBuf> = vec![
        PathBuf::from("/Applications"),
        PathBuf::from("/System/Applications"),
    ];
    if let Some(home) = std::env::var_os("HOME") {
        roots.push(PathBuf::from(home).join("Applications"));
    }
    let mut apps = Vec::new();
    for root in roots {
        scan_macos_dir(&root, 0, &mut apps);
    }
    sort_dedup(&mut apps);
    apps
}

#[cfg(target_os = "windows")]
fn scan_windows_dir(dir: &Path, depth: usize, out: &mut Vec<ApplicationEntry>) {
    if depth > 4 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let file_name = entry.file_name().to_string_lossy().into_owned();
        if file_name.starts_with('.') {
            continue;
        }
        if path.is_file() && file_name.to_lowercase().ends_with(".lnk") {
            let display = file_name[..file_name.len() - 4].to_string();
            let lower = display.to_lowercase();
            if lower.contains("uninstall") || lower.contains("卸载") {
                continue;
            }
            let path_str = path.to_string_lossy().into_owned();
            out.push(ApplicationEntry {
                id: path_str.clone(),
                name: display,
                path: path_str,
            });
            continue;
        }
        if path.is_dir() {
            scan_windows_dir(&path, depth + 1, out);
        }
    }
}

#[cfg(target_os = "windows")]
fn scan_applications() -> Vec<ApplicationEntry> {
    let mut roots: Vec<PathBuf> = Vec::new();
    if let Ok(appdata) = std::env::var("APPDATA") {
        roots.push(
            PathBuf::from(appdata).join(r"Microsoft\Windows\Start Menu\Programs"),
        );
    }
    if let Ok(programdata) = std::env::var("ProgramData") {
        roots.push(
            PathBuf::from(programdata).join(r"Microsoft\Windows\Start Menu\Programs"),
        );
    }
    let mut apps = Vec::new();
    for root in roots {
        scan_windows_dir(&root, 0, &mut apps);
    }
    sort_dedup(&mut apps);
    apps
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn scan_applications() -> Vec<ApplicationEntry> {
    Vec::new()
}

pub fn open_application(
    index: &ApplicationIndex,
    id: &str,
    app: &tauri::AppHandle,
) -> Result<(), AppError> {
    use tauri_plugin_opener::OpenerExt;
    let entry = index
        .get(id)
        .ok_or_else(|| AppError::NotFound("应用不存在或已被移除".into()))?;
    app.opener()
        .open_path(entry.path, None::<&str>)
        .map_err(|e| AppError::Internal(format!("打开应用失败：{e}")))?;
    log::info!("application opened: {}", entry.name);
    Ok(())
}

pub fn reveal_application(
    index: &ApplicationIndex,
    id: &str,
    app: &tauri::AppHandle,
) -> Result<(), AppError> {
    use tauri_plugin_opener::OpenerExt;
    let entry = index
        .get(id)
        .ok_or_else(|| AppError::NotFound("应用不存在或已被移除".into()))?;
    app.opener()
        .reveal_item_in_dir(entry.path)
        .map_err(|e| AppError::Internal(format!("无法在文件管理器中显示应用：{e}")))
}

pub fn application_path(index: &ApplicationIndex, id: &str) -> Result<String, AppError> {
    let entry = index
        .get(id)
        .ok_or_else(|| AppError::NotFound("应用不存在或已被移除".into()))?;
    Ok(entry.path)
}
