//! 已安装应用索引：启动器检索与打开应用（参考 Alfred / Raycast 的默认应用结果）。

use std::path::{Path, PathBuf};
use std::collections::HashMap;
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
}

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
        log::info!("application index refreshed: {count} apps");
        count
    }

    pub fn get(&self, id: &str) -> Option<ApplicationEntry> {
        self.apps
            .read()
            .map(|guard| guard.iter().find(|app| app.id == id).cloned())
            .unwrap_or(None)
    }

    pub fn icon(&self, id: &str) -> Option<String> {
        if let Ok(guard) = self.icons.read() {
            if let Some(url) = guard.get(id) {
                return Some(url.clone());
            }
        }
        let entry = self.get(id)?;
        let url = crate::platform::app_icon_data_url(&entry.path)?;
        if let Ok(mut guard) = self.icons.write() {
            guard.insert(entry.id.clone(), url.clone());
        }
        Some(url)
    }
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
