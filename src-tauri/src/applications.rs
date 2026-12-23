//! 已安装应用索引：启动器检索与打开应用（参考 Alfred / Raycast 的默认应用结果）。

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::RwLock;

use serde::{Deserialize, Serialize};

use crate::error::AppError;

/// 默认只扫描搜索范围及其一级子文件夹
pub const SHALLOW_SCAN_DEPTH: usize = 1;
/// 深度搜索最多向下 3 层子文件夹
pub const DEEP_SCAN_DEPTH: usize = 3;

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

pub struct ApplicationIndex {
    apps: RwLock<Vec<ApplicationEntry>>,
    icons: RwLock<HashMap<String, String>>,
    last_refresh_ms: AtomicI64,
    scopes: RwLock<Vec<String>>,
    deep_search: AtomicBool,
}

impl Default for ApplicationIndex {
    fn default() -> Self {
        Self {
            apps: RwLock::new(Vec::new()),
            icons: RwLock::new(HashMap::new()),
            last_refresh_ms: AtomicI64::new(0),
            scopes: RwLock::new(default_scopes()),
            deep_search: AtomicBool::new(false),
        }
    }
}

const REFRESH_INTERVAL_MS: i64 = 60_000;

impl ApplicationIndex {
    pub fn snapshot(&self) -> Vec<ApplicationEntry> {
        self.apps
            .read()
            .map(|guard| guard.clone())
            .unwrap_or_default()
    }

    pub fn configure(&self, scopes: Vec<String>, deep_search: bool) {
        if let Ok(mut guard) = self.scopes.write() {
            *guard = scopes;
        }
        self.deep_search.store(deep_search, Ordering::SeqCst);
    }

    pub fn refresh(&self) -> usize {
        let scopes = self
            .scopes
            .read()
            .map(|guard| guard.clone())
            .unwrap_or_default();
        let deep_search = self.deep_search.load(Ordering::SeqCst);
        let apps = scan_applications(&scopes, deep_search);
        let count = apps.len();
        if let Ok(mut guard) = self.apps.write() {
            *guard = apps;
        }
        self.last_refresh_ms.store(now_ms(), Ordering::SeqCst);
        log::info!("application index refreshed: {count} apps");
        count
    }

    pub fn set_scan_config(&self, scopes: Vec<String>, deep_search: bool) -> usize {
        self.configure(scopes, deep_search);
        self.refresh()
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

/// 平台默认搜索范围。
pub fn default_scopes() -> Vec<String> {
    default_scope_paths()
        .into_iter()
        .map(|path| path.to_string_lossy().into_owned())
        .collect()
}

#[cfg(target_os = "windows")]
fn default_scope_paths() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if let Ok(appdata) = std::env::var("APPDATA") {
        roots.push(PathBuf::from(appdata).join(r"Microsoft\Windows\Start Menu\Programs"));
    }
    if let Ok(programdata) = std::env::var("ProgramData") {
        roots.push(PathBuf::from(programdata).join(r"Microsoft\Windows\Start Menu\Programs"));
    }
    roots
}

#[cfg(target_os = "macos")]
fn default_scope_paths() -> Vec<PathBuf> {
    let mut roots = vec![
        PathBuf::from("/Applications"),
        PathBuf::from("/System/Applications"),
    ];
    if let Some(home) = std::env::var_os("HOME") {
        roots.push(PathBuf::from(home).join("Applications"));
    }
    roots
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn default_scope_paths() -> Vec<PathBuf> {
    Vec::new()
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
fn scan_macos_dir(
    dir: &Path,
    depth: usize,
    max_depth: usize,
    out: &mut Vec<ApplicationEntry>,
) {
    if depth > max_depth {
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
        if path.is_dir() && depth < max_depth {
            scan_macos_dir(&path, depth + 1, max_depth, out);
        }
    }
}

#[cfg(target_os = "macos")]
fn scan_scope(root: &Path, max_depth: usize, out: &mut Vec<ApplicationEntry>) {
    scan_macos_dir(root, 0, max_depth, out);
}

#[cfg(target_os = "windows")]
fn is_uninstall_shortcut(display: &str) -> bool {
    let lower = display.to_lowercase();
    lower.contains("uninstall") || lower.contains("卸载")
}

#[cfg(target_os = "windows")]
fn scan_windows_dir(
    dir: &Path,
    depth: usize,
    max_depth: usize,
    out: &mut Vec<ApplicationEntry>,
) {
    if depth > max_depth {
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
            if is_uninstall_shortcut(&display) {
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
        if path.is_dir() && depth < max_depth {
            scan_windows_dir(&path, depth + 1, max_depth, out);
        }
    }
}

#[cfg(target_os = "windows")]
fn scan_scope(root: &Path, max_depth: usize, out: &mut Vec<ApplicationEntry>) {
    scan_windows_dir(root, 0, max_depth, out);
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn scan_scope(_root: &Path, _max_depth: usize, _out: &mut Vec<ApplicationEntry>) {}

fn scan_applications(scopes: &[String], deep_search: bool) -> Vec<ApplicationEntry> {
    let max_depth = if deep_search {
        DEEP_SCAN_DEPTH
    } else {
        SHALLOW_SCAN_DEPTH
    };
    let mut apps = Vec::new();
    for scope in scopes {
        let trimmed = scope.trim();
        if trimmed.is_empty() {
            continue;
        }
        scan_scope(Path::new(trimmed), max_depth, &mut apps);
    }
    sort_dedup(&mut apps);
    apps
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

#[cfg(all(test, target_os = "windows"))]
mod windows_tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_root(tag: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        std::env::temp_dir().join(format!("lumo-applications-{tag}-{nanos}"))
    }

    #[test]
    fn shallow_scan_stops_at_first_level_and_deep_scan_reaches_three_levels() {
        let root = temp_root("depth");
        let level1 = root.join("Vendor");
        let level2 = level1.join("Tools");
        let level3 = level2.join("Docs");
        let level4 = level3.join("Deep");
        for dir in [&level1, &level2, &level3, &level4] {
            std::fs::create_dir_all(dir).unwrap();
        }
        for (dir, name) in [
            (&root, "Root App.lnk"),
            (&level1, "Vendor App.lnk"),
            (&level2, "Tool App.lnk"),
            (&level3, "Doc Shortcut.lnk"),
            (&level4, "Too Deep.lnk"),
        ] {
            std::fs::write(dir.join(name), b"").unwrap();
        }

        let scopes = vec![root.to_string_lossy().into_owned()];
        let shallow: Vec<String> = scan_applications(&scopes, false)
            .into_iter()
            .map(|app| app.name)
            .collect();
        assert_eq!(shallow, vec!["Root App", "Vendor App"]);

        let deep: Vec<String> = scan_applications(&scopes, true)
            .into_iter()
            .map(|app| app.name)
            .collect();
        assert_eq!(
            deep,
            vec!["Doc Shortcut", "Root App", "Tool App", "Vendor App"]
        );

        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn uninstall_shortcuts_are_ignored() {
        assert!(is_uninstall_shortcut("Uninstall Foo"));
        assert!(is_uninstall_shortcut("卸载微信"));
        assert!(!is_uninstall_shortcut("Command Prompt"));
    }
}
