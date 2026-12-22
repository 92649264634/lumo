use std::cmp::Ordering;
use std::path::Path;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, State};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

use crate::error::AppError;
use crate::storage::db::Db;
use crate::storage::settings_repo;
use crate::window;

const UPDATE_REPO_OWNER: &str = "92649264634";
const UPDATE_REPO_NAME: &str = "lumo";
const RELEASES_API_URL: &str =
    "https://api.github.com/repos/92649264634/lumo/releases/latest";
const RELEASES_PAGE_URL: &str = "https://github.com/92649264634/lumo/releases";
const FEEDBACK_PAGE_URL: &str = "https://github.com/92649264634/lumo/issues";
const MAX_LOG_FILE_BYTES: usize = 256 * 1024;
const MAX_NOTE_CHARS: usize = 1200;

const ONBOARDING_KEY: &str = "onboarding.completed";

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct OnboardingState {
    pub completed: bool,
    pub hotkey: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub version: String,
    pub data_dir: String,
    pub log_dir: String,
    pub hotkey: String,
}

#[tauri::command]
pub fn autostart_get(app: AppHandle) -> Result<bool, AppError> {
    app.autolaunch()
        .is_enabled()
        .map_err(|e| AppError::Internal(format!("读取开机自启状态失败：{e}")))
}

#[tauri::command]
pub fn autostart_set(enabled: bool, app: AppHandle) -> Result<bool, AppError> {
    let manager = app.autolaunch();
    let result = if enabled {
        manager.enable()
    } else {
        manager.disable()
    };
    result.map_err(|e| AppError::Internal(format!("设置开机自启失败：{e}")))?;
    manager
        .is_enabled()
        .map_err(|e| AppError::Internal(format!("读取开机自启状态失败：{e}")))
}

#[tauri::command]
pub fn onboarding_state(db: State<'_, Db>) -> Result<OnboardingState, AppError> {
    let conn = db.lock()?;
    let completed = settings_repo::get(&conn, ONBOARDING_KEY)?.as_deref() == Some("1");
    let settings = crate::settings::service::load_settings(&conn)?;
    Ok(OnboardingState {
        completed,
        hotkey: window::format_hotkey_label(&settings.general.hotkey),
    })
}

#[tauri::command]
pub fn onboarding_complete(db: State<'_, Db>) -> Result<(), AppError> {
    let conn = db.lock()?;
    settings_repo::set(&conn, ONBOARDING_KEY, "1")?;
    Ok(())
}

#[tauri::command]
pub fn app_info(app: AppHandle, db: State<'_, Db>) -> Result<AppInfo, AppError> {
    let data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| AppError::Internal(format!("无法解析数据目录：{e}")))?;
    let log_dir = app
        .path()
        .app_log_dir()
        .map_err(|e| AppError::Internal(format!("无法解析日志目录：{e}")))?;
    let hotkey = {
        let conn = db.lock()?;
        let settings = crate::settings::service::load_settings(&conn)?;
        window::format_hotkey_label(&settings.general.hotkey)
    };
    Ok(AppInfo {
        version: env!("CARGO_PKG_VERSION").to_string(),
        data_dir: data_dir.display().to_string(),
        log_dir: log_dir.display().to_string(),
        hotkey,
    })
}

#[tauri::command]
pub fn open_data_dir(app: AppHandle) -> Result<(), AppError> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| AppError::Internal(format!("无法解析数据目录：{e}")))?;
    app.opener()
        .open_path(dir.display().to_string(), None::<&str>)
        .map_err(|e| AppError::Internal(format!("打开数据目录失败：{e}")))
}

#[tauri::command]
pub fn open_log_dir(app: AppHandle) -> Result<(), AppError> {
    let dir = app
        .path()
        .app_log_dir()
        .map_err(|e| AppError::Internal(format!("无法解析日志目录：{e}")))?;
    std::fs::create_dir_all(&dir)?;
    app.opener()
        .open_path(dir.display().to_string(), None::<&str>)
        .map_err(|e| AppError::Internal(format!("打开日志目录失败：{e}")))
}

#[tauri::command]
pub fn open_folder_path(path: String, app: AppHandle) -> Result<(), AppError> {
    let dir = Path::new(&path);
    if !dir.exists() {
        return Err(AppError::NotFound(format!("文件夹不存在：{path}")));
    }
    if !dir.is_dir() {
        return Err(AppError::Validation(format!("路径不是文件夹：{path}")));
    }
    app.opener()
        .open_path(dir.display().to_string(), None::<&str>)
        .map_err(|e| AppError::Internal(format!("打开文件夹失败：{e}")))
}

#[tauri::command]
pub fn copy_text(text: String, app: AppHandle) -> Result<(), AppError> {
    crate::clipboard::service::copy_text_silently(&app, &text)
}

#[tauri::command]
pub fn frontend_log(level: String, message: String) {
    match level.as_str() {
        "error" => log::error!("[frontend] {message}"),
        "warn" => log::warn!("[frontend] {message}"),
        _ => log::info!("[frontend] {message}"),
    }
}

#[tauri::command]
pub fn hotkey_recording_set(recording: bool) {
    crate::settings::service::set_hotkey_recording(recording);
}

#[tauri::command]
pub async fn hotkey_capture_start(app: AppHandle) -> Result<(), AppError> {
    crate::hotkey_capture::start_capture(&app)
}

#[tauri::command]
pub async fn hotkey_capture_stop() -> Result<(), AppError> {
    crate::hotkey_capture::stop_capture();
    Ok(())
}

#[tauri::command]
pub fn spotlight_hotkey() -> Option<String> {
    crate::platform::system_spotlight_hotkey()
}

#[tauri::command]
pub fn disable_spotlight_hotkey() -> Result<(), AppError> {
    crate::platform::disable_spotlight_hotkey()
}

#[tauri::command]
pub fn frontmost_app() -> Option<String> {
    crate::platform::frontmost_app().0
}

#[tauri::command]
pub async fn hotkeys_suspend(app: AppHandle) -> Result<(), AppError> {
    crate::settings::service::suspend_hotkeys(&app)
}

#[tauri::command]
pub async fn hotkeys_resume(app: AppHandle) -> Result<(), AppError> {
    crate::settings::service::resume_hotkeys(&app)
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub current_version: String,
    pub latest_version: String,
    pub has_update: bool,
    pub release_url: String,
    pub release_notes: String,
    pub published_at: Option<String>,
}

#[derive(Debug, Deserialize)]
struct GitHubRelease {
    tag_name: String,
    html_url: String,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    published_at: Option<String>,
}

fn version_parts(version: &str) -> [u64; 3] {
    let core = version
        .trim()
        .trim_start_matches(['v', 'V'])
        .split(['-', '+'])
        .next()
        .unwrap_or("");
    let mut parts = [0u64; 3];
    for (index, piece) in core.split('.').take(3).enumerate() {
        parts[index] = piece.parse::<u64>().unwrap_or(0);
    }
    parts
}

pub fn compare_versions(a: &str, b: &str) -> Ordering {
    version_parts(a).cmp(&version_parts(b))
}

fn build_update_info(current: &str, release: &GitHubRelease) -> UpdateInfo {
    let latest = release.tag_name.trim().to_string();
    let has_update = compare_versions(&latest, current) == Ordering::Greater;
    let notes: String = release
        .body
        .as_deref()
        .unwrap_or("")
        .trim()
        .chars()
        .take(MAX_NOTE_CHARS)
        .collect();
    UpdateInfo {
        current_version: current.to_string(),
        latest_version: latest,
        has_update,
        release_url: release.html_url.clone(),
        release_notes: notes,
        published_at: release.published_at.clone(),
    }
}

fn parse_release_json(current: &str, body: &str) -> Result<UpdateInfo, AppError> {
    let release: GitHubRelease = serde_json::from_str(body)
        .map_err(|e| AppError::Internal(format!("解析发布信息失败：{e}")))?;
    if release.tag_name.trim().is_empty() {
        return Err(AppError::Internal("发布信息缺少版本号".into()));
    }
    Ok(build_update_info(current, &release))
}

fn fetch_latest_release_json() -> Result<String, AppError> {
    let mut command = std::process::Command::new("curl");
    command.args([
        "-fsSL",
        "--max-time",
        "8",
        "-H",
        "User-Agent: Lumo-Update-Check",
        "-H",
        "Accept: application/vnd.github+json",
        RELEASES_API_URL,
    ]);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let output = command
        .output()
        .map_err(|e| AppError::Internal(format!("无法发起更新检查请求：{e}")))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let detail = stderr.trim();
        return Err(AppError::Internal(if detail.is_empty() {
            format!("检查更新失败（{}），当前仓库可能尚未公开 Release", output.status)
        } else {
            format!("检查更新失败：{detail}")
        }));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// 检查 GitHub Releases 最新版本（只提示，不自动下载）。
#[tauri::command]
pub async fn check_update() -> Result<UpdateInfo, AppError> {
    let current = env!("CARGO_PKG_VERSION").to_string();
    let body = tokio::task::spawn_blocking(fetch_latest_release_json)
        .await
        .map_err(|e| AppError::Internal(format!("更新检查任务异常：{e}")))??;
    parse_release_json(&current, &body)
}

#[tauri::command]
pub fn open_releases_page(app: AppHandle) -> Result<(), AppError> {
    app.opener()
        .open_url(RELEASES_PAGE_URL, None::<&str>)
        .map_err(|e| AppError::Internal(format!("打开发布页失败：{e}")))
}

#[tauri::command]
pub fn open_feedback_page(app: AppHandle) -> Result<(), AppError> {
    app.opener()
        .open_url(FEEDBACK_PAGE_URL, None::<&str>)
        .map_err(|e| AppError::Internal(format!("打开反馈页失败：{e}")))
}

fn read_tail_lossy(path: &Path, max_bytes: usize) -> String {
    let bytes = std::fs::read(path).unwrap_or_default();
    if bytes.len() <= max_bytes {
        return String::from_utf8_lossy(&bytes).into_owned();
    }
    let slice = &bytes[bytes.len() - max_bytes..];
    format!("...(截断前部 {max_bytes} 字节外内容)...\n{}", String::from_utf8_lossy(slice))
}

fn collect_diagnostics(app: &AppHandle, db: &Db) -> Result<String, AppError> {
    let data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| AppError::Internal(format!("无法解析数据目录：{e}")))?;
    let log_dir = app
        .path()
        .app_log_dir()
        .map_err(|e| AppError::Internal(format!("无法解析日志目录：{e}")))?;
    let hotkey = {
        let conn = db.lock()?;
        let settings = crate::settings::service::load_settings(&conn)?;
        window::format_hotkey_label(&settings.general.hotkey)
    };
    let mut out = String::new();
    out.push_str("Lumo diagnostics bundle\n");
    out.push_str(&format!("Version: {}\n", env!("CARGO_PKG_VERSION")));
    out.push_str(&format!(
        "OS: {} ({})\n",
        std::env::consts::OS,
        std::env::consts::ARCH
    ));
    out.push_str(&format!("Hotkey: {hotkey}\n"));
    out.push_str(&format!("Data dir: {}\n", data_dir.display()));
    out.push_str(&format!("Log dir: {}\n", log_dir.display()));
    out.push_str(&format!(
        "Generated at: {} ms since epoch\n",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0)
    ));
    let mut log_files: Vec<std::path::PathBuf> = std::fs::read_dir(&log_dir)
        .map(|entries| {
            entries
                .filter_map(|entry| entry.ok().map(|item| item.path()))
                .filter(|path| path.is_file())
                .collect()
        })
        .unwrap_or_default();
    log_files.sort();
    if log_files.is_empty() {
        out.push_str("\n(no log files found)\n");
        return Ok(out);
    }
    for path in log_files {
        let name = path
            .file_name()
            .map(|value| value.to_string_lossy().into_owned())
            .unwrap_or_else(|| "log".into());
        out.push_str(&format!("\n===== {name} =====\n"));
        out.push_str(&read_tail_lossy(&path, MAX_LOG_FILE_BYTES));
        if !out.ends_with('\n') {
            out.push('\n');
        }
    }
    Ok(out)
}

/// 将版本/环境信息与日志打包为单个文本文件（用户选择保存位置）。
#[tauri::command]
pub async fn export_diagnostics(
    app: AppHandle,
    db: State<'_, Db>,
) -> Result<Option<String>, AppError> {
    let bundle = collect_diagnostics(&app, &db)?;
    let default_name = format!("lumo-diagnostics-{}.txt", env!("CARGO_PKG_VERSION"));
    let Some(file_path) = app
        .dialog()
        .file()
        .add_filter("Text", &["txt"])
        .set_file_name(&default_name)
        .blocking_save_file()
    else {
        return Ok(None);
    };
    let path = file_path
        .into_path()
        .map_err(|e| AppError::Internal(format!("无法解析保存路径：{e}")))?;
    std::fs::write(&path, bundle)?;
    log::info!(
        "diagnostics bundle exported (repo {UPDATE_REPO_OWNER}/{UPDATE_REPO_NAME}) to {}",
        path.display()
    );
    Ok(Some(path.display().to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_RELEASE: &str = r###"{
        "tag_name": "v0.2.0",
        "html_url": "https://github.com/92649264634/lumo/releases/tag/v0.2.0",
        "body": "## Changes\n- Added update check",
        "published_at": "2026-12-22T10:00:00Z"
    }"###;

    #[test]
    fn compares_semver_like_versions() {
        assert_eq!(compare_versions("v0.2.0", "0.1.0"), Ordering::Greater);
        assert_eq!(compare_versions("0.1.0", "0.1.0"), Ordering::Equal);
        assert_eq!(compare_versions("0.1.0", "0.10.0"), Ordering::Less);
        assert_eq!(compare_versions("v1.0.0-beta.1", "0.9.9"), Ordering::Greater);
        assert_eq!(compare_versions("0.1", "0.1.0"), Ordering::Equal);
    }

    #[test]
    fn parses_release_and_flags_newer_version() {
        let current = env!("CARGO_PKG_VERSION");
        let info = parse_release_json(current, SAMPLE_RELEASE).unwrap();
        assert_eq!(info.latest_version, "v0.2.0");
        assert_eq!(info.has_update, compare_versions("v0.2.0", current) == Ordering::Greater);
        assert_eq!(
            info.release_url,
            "https://github.com/92649264634/lumo/releases/tag/v0.2.0"
        );
        assert!(info.release_notes.contains("Added update check"));
        assert_eq!(info.published_at.as_deref(), Some("2026-12-22T10:00:00Z"));

        let same = parse_release_json(current, &SAMPLE_RELEASE.replace("v0.2.0", current)).unwrap();
        assert!(!same.has_update);
    }

    #[test]
    fn rejects_broken_release_payload() {
        assert!(parse_release_json("0.1.0", "not json").is_err());
        assert!(parse_release_json("0.1.0", r#"{"html_url":"x"}"#).is_err());
    }
}
