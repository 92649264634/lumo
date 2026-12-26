use std::cmp::Ordering;
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering as AtomicOrdering};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use rusqlite::Connection;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_notification::NotificationExt;
use tauri_plugin_opener::OpenerExt;

use crate::error::AppError;
use crate::settings::schema::UpdateSettings;
use crate::storage::db::Db;
use crate::storage::settings_repo;

use super::model::{UpdateAsset, UpdateRelease, UpdateReleaseNotes, UpdateState};

pub const REPO_OWNER: &str = "92649264634";
pub const REPO_NAME: &str = "lumo";
const API_BASE: &str = "https://api.github.com/repos/92649264634/lumo";
pub const RELEASES_PAGE_URL: &str = "https://github.com/92649264634/lumo/releases";
const RELEASES_ATOM_URL: &str = "https://github.com/92649264634/lumo/releases.atom";
pub const UPDATE_EVENT: &str = "update://state";
pub const PROXY_GH_PROXY: &str = "gh-proxy.com";

const CHECK_INTERVAL_MS: i64 = 60 * 60 * 1000;
const SCHEDULER_TICK: Duration = Duration::from_secs(300);
const CHECK_TIMEOUT_SECS: u32 = 12;
const DOWNLOAD_CONNECT_TIMEOUT_SECS: u32 = 15;
const MAX_RELEASE_NOTES_CHARS: usize = 8000;
#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

const KEY_LAST_CHECKED_AT: &str = "update.lastCheckedAt";
const KEY_CACHED_RELEASE: &str = "update.cachedRelease";
const KEY_DOWNLOADED_VERSION: &str = "update.downloadedVersion";
const KEY_DOWNLOADED_PATH: &str = "update.downloadedPath";
const KEY_LAST_RUN_VERSION: &str = "update.lastRunVersion";
const KEY_PENDING_RELEASE_NOTES: &str = "update.pendingReleaseNotes";
const KEY_NOTIFIED_VERSION: &str = "update.notifiedVersion";
const KEY_LAST_ERROR: &str = "update.lastError";

pub struct UpdateRuntime {
    state: Mutex<UpdateState>,
    checking: AtomicBool,
    downloading: AtomicBool,
}

impl UpdateRuntime {
    fn with_state(&self) -> MutexGuard<'_, UpdateState> {
        self.state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

fn current_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_millis() as i64)
        .unwrap_or(0)
}

pub fn load_runtime(conn: &Connection) -> Result<UpdateRuntime, AppError> {
    let current = current_version();
    let channel = crate::settings::service::load_settings(conn)?
        .update
        .channel;
    let last_checked_at = settings_repo::get(conn, KEY_LAST_CHECKED_AT)?
        .and_then(|value| value.trim().parse::<i64>().ok());
    let latest = settings_repo::get(conn, KEY_CACHED_RELEASE)?
        .and_then(|raw| serde_json::from_str::<UpdateRelease>(&raw).ok());
    let download_path =
        settings_repo::get(conn, KEY_DOWNLOADED_PATH)?.filter(|value| !value.is_empty());
    let downloaded_version =
        settings_repo::get(conn, KEY_DOWNLOADED_VERSION)?.filter(|value| !value.is_empty());
    let pending_release_notes =
        settings_repo::get(conn, KEY_PENDING_RELEASE_NOTES)?.as_deref() == Some(current.as_str());
    let last_error = settings_repo::get(conn, KEY_LAST_ERROR)?.filter(|value| !value.is_empty());

    let mut state = UpdateState {
        current_version: current.clone(),
        status: "idle".into(),
        latest: None,
        last_checked_at,
        last_check_source: last_checked_at.map(|_| "GitHub".to_string()),
        error: last_error.clone(),
        downloaded_bytes: 0,
        total_bytes: 0,
        download_path: None,
        can_install: false,
        pending_release_notes,
    };

    if let Some(release) = latest {
        let fits_channel = channel == "beta" || !release.prerelease;
        if fits_channel {
            let newer = compare_versions(&release.version, &current) == Ordering::Greater;
            let asset_size = release.asset.as_ref().map(|asset| asset.size).unwrap_or(0);
            let downloaded_ok = download_path
                .as_ref()
                .map(|path| Path::new(path).is_file())
                .unwrap_or(false)
                && downloaded_version.as_deref() == Some(release.version.as_str());
            state.total_bytes = asset_size;
            state.latest = Some(release);
            if !newer {
                state.status = "up_to_date".into();
            } else if downloaded_ok {
                state.status = "downloaded".into();
                state.can_install = true;
                state.downloaded_bytes = asset_size;
                state.download_path = download_path;
            } else {
                state.status = "available".into();
            }
        }
    }
    if state.error.is_some() && state.status != "downloaded" {
        state.status = "error".into();
    }

    Ok(UpdateRuntime {
        state: Mutex::new(state),
        checking: AtomicBool::new(false),
        downloading: AtomicBool::new(false),
    })
}

fn publish(app: &AppHandle, state: &UpdateState) {
    let _ = app.emit(UPDATE_EVENT, state.clone());
}

fn mutate_and_publish<F: FnOnce(&mut UpdateState)>(app: &AppHandle, change: F) -> UpdateState {
    let runtime = app.state::<UpdateRuntime>();
    let snapshot = {
        let mut state = runtime.with_state();
        change(&mut state);
        state.clone()
    };
    publish(app, &snapshot);
    snapshot
}

fn reset_state_for_channel_mismatch(state: &mut UpdateState) {
    state.latest = None;
    state.status = "idle".into();
    state.error = None;
    state.downloaded_bytes = 0;
    state.total_bytes = 0;
    state.download_path = None;
    state.can_install = false;
}

pub fn get_state(app: &AppHandle) -> Result<UpdateState, AppError> {
    let channel = {
        let db = app.state::<Db>();
        let conn = db.lock()?;
        crate::settings::service::load_settings(&conn)?
            .update
            .channel
    };
    let runtime = app.state::<UpdateRuntime>();
    let mut state = runtime.with_state();
    if state
        .latest
        .as_ref()
        .map(|latest| channel != "beta" && latest.prerelease)
        .unwrap_or(false)
    {
        reset_state_for_channel_mismatch(&mut state);
    }
    Ok(state.clone())
}

#[derive(Debug, Deserialize)]
struct GitHubRelease {
    tag_name: String,
    html_url: String,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    published_at: Option<String>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<GitHubAsset>,
}

#[derive(Debug, Deserialize)]
struct GitHubAsset {
    name: String,
    browser_download_url: String,
    #[serde(default)]
    size: u64,
    #[serde(default)]
    digest: Option<String>,
}

fn trim_notes(raw: &str) -> String {
    raw.trim().chars().take(MAX_RELEASE_NOTES_CHARS).collect()
}

pub fn normalize_version(raw: &str) -> String {
    raw.trim().trim_start_matches(['v', 'V']).to_string()
}

fn parse_sha256_digest(raw: Option<&str>) -> Option<String> {
    let digest = raw?.trim();
    let hex = digest.strip_prefix("sha256:").or_else(|| {
        digest
            .get(..7)
            .filter(|prefix| prefix.eq_ignore_ascii_case("sha256:"))
            .map(|_| &digest[7..])
    })?;
    if hex.len() == 64 && hex.chars().all(|ch| ch.is_ascii_hexdigit()) {
        Some(hex.to_ascii_lowercase())
    } else {
        None
    }
}

fn select_asset_for(assets: &[UpdateAsset], platform: &str) -> Option<UpdateAsset> {
    let lower_name = |asset: &UpdateAsset| asset.name.to_ascii_lowercase();
    match platform {
        "windows" => assets
            .iter()
            .find(|asset| {
                let name = lower_name(asset);
                name.contains("x64") && name.ends_with("-setup.exe")
            })
            .or_else(|| {
                assets
                    .iter()
                    .find(|asset| lower_name(asset).ends_with("-setup.exe"))
            })
            .cloned(),
        "macos" => assets
            .iter()
            .find(|asset| {
                let name = lower_name(asset);
                name.ends_with(".dmg") && (name.contains("aarch64") || name.contains("arm64"))
            })
            .or_else(|| {
                assets
                    .iter()
                    .find(|asset| lower_name(asset).ends_with(".dmg"))
            })
            .cloned(),
        _ => None,
    }
}

fn release_from_github(raw: &GitHubRelease, platform: &str) -> Option<UpdateRelease> {
    let tag_name = raw.tag_name.trim();
    let version = normalize_version(tag_name);
    if tag_name.is_empty() || version.is_empty() {
        return None;
    }
    let assets: Vec<UpdateAsset> = raw
        .assets
        .iter()
        .filter_map(|asset| {
            let name = asset.name.trim();
            let url = asset.browser_download_url.trim();
            if name.is_empty() || url.is_empty() {
                return None;
            }
            Some(UpdateAsset {
                name: name.to_string(),
                url: url.to_string(),
                size: asset.size,
                sha256: parse_sha256_digest(asset.digest.as_deref()),
            })
        })
        .collect();
    Some(UpdateRelease {
        version,
        tag_name: tag_name.to_string(),
        html_url: raw.html_url.trim().to_string(),
        notes: trim_notes(raw.body.as_deref().unwrap_or("")),
        published_at: raw
            .published_at
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string),
        prerelease: raw.prerelease,
        asset: select_asset_for(&assets, platform),
    })
}

fn parse_latest_release(
    body: &str,
    channel: &str,
    platform: &str,
) -> Result<UpdateRelease, AppError> {
    let raw: Vec<GitHubRelease> = serde_json::from_str(body)
        .map_err(|e| AppError::Internal(format!("解析发布信息失败：{e}")))?;
    let mut releases: Vec<UpdateRelease> = raw
        .iter()
        .filter(|release| !release.draft)
        .filter(|release| channel == "beta" || !release.prerelease)
        .filter_map(|release| release_from_github(release, platform))
        .collect();
    releases.sort_by(|a, b| compare_versions(&b.version, &a.version));
    releases
        .into_iter()
        .next()
        .ok_or_else(|| AppError::NotFound("没有找到适用于当前平台的发布版本".into()))
}

#[derive(Debug, Clone, PartialEq)]
struct AtomReleaseEntry {
    tag_name: String,
    html_url: String,
    updated: Option<String>,
    notes_html: String,
    prerelease: bool,
}

fn decode_html_entities(input: &str) -> String {
    input
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&#39;", "'")
        .replace("&#x27;", "'")
        .replace("&nbsp;", " ")
        .replace("&amp;", "&")
}

fn html_to_text(html: &str) -> String {
    let with_breaks = html
        .replace("<br>", "\n")
        .replace("<br/>", "\n")
        .replace("<br />", "\n")
        .replace("</p>", "\n")
        .replace("</li>", "\n")
        .replace("</h1>", "\n")
        .replace("</h2>", "\n")
        .replace("</h3>", "\n")
        .replace("<li>", "- ");
    let mut stripped = String::new();
    let mut in_tag = false;
    for ch in with_breaks.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => stripped.push(ch),
            _ => {}
        }
    }
    let decoded = decode_html_entities(&stripped);
    decoded
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

fn extract_double_quoted_attr<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let needle = format!("{name}=\"");
    let start = tag.find(&needle)? + needle.len();
    let rest = &tag[start..];
    let end = rest.find('"')?;
    Some(&rest[..end])
}

fn extract_xml_element(entry: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}");
    let start = entry.find(&open)?;
    let after_open = &entry[start + open.len()..];
    let tag_end = after_open.find('>')?;
    let rest = &after_open[tag_end + 1..];
    let close = format!("</{tag}>");
    let end = rest.find(&close)?;
    Some(rest[..end].to_string())
}

fn extract_alternate_link(entry: &str) -> Option<String> {
    let mut rest = entry;
    while let Some(start) = rest.find("<link") {
        let after = &rest[start..];
        let end = after.find('>')?;
        let tag = &after[..end];
        if extract_double_quoted_attr(tag, "rel") == Some("alternate") {
            if let Some(href) = extract_double_quoted_attr(tag, "href") {
                return Some(decode_html_entities(href));
            }
        }
        rest = &after[end + 1..];
    }
    None
}

fn parse_atom_releases(xml: &str) -> Result<Vec<AtomReleaseEntry>, AppError> {
    if !xml.contains("<feed") {
        return Err(AppError::Internal(
            "解析 Atom 发布信息失败：响应不是 feed".into(),
        ));
    }
    let mut entries = Vec::new();
    for chunk in xml.split("<entry>").skip(1) {
        let Some(entry) = chunk.split("</entry>").next() else {
            continue;
        };
        let Some(link) = extract_alternate_link(entry) else {
            continue;
        };
        let Some((_, tag_name)) = link.rsplit_once("/releases/tag/") else {
            continue;
        };
        let tag_name = tag_name.trim();
        if tag_name.is_empty() {
            continue;
        }
        let prerelease = version_pre_parts(tag_name).is_some();
        let tag_name = tag_name.to_string();
        let updated = extract_xml_element(entry, "updated")
            .map(|value| decode_html_entities(value.trim()))
            .filter(|value| !value.is_empty());
        let notes_html = extract_xml_element(entry, "content")
            .map(|value| decode_html_entities(&value))
            .unwrap_or_default();
        entries.push(AtomReleaseEntry {
            tag_name,
            html_url: link,
            updated,
            notes_html,
            prerelease,
        });
    }
    if entries.is_empty() {
        return Err(AppError::Internal(
            "解析 Atom 发布信息失败：没有发布条目".into(),
        ));
    }
    Ok(entries)
}

fn find_sha256_digest(fragment: &str) -> Option<String> {
    let mut rest = fragment;
    while let Some(index) = rest.find("sha256:") {
        let candidate: String = rest[index..].chars().take(7 + 64).collect();
        if let Some(digest) = parse_sha256_digest(Some(&candidate)) {
            return Some(digest);
        }
        rest = &rest[index + "sha256:".len()..];
    }
    None
}

fn extract_download_href(fragment: &str) -> Option<String> {
    let mut rest = fragment;
    while let Some(start) = rest.find("<a ") {
        let after = &rest[start..];
        let end = after.find('>')?;
        let tag = &after[..end];
        if let Some(href) = extract_double_quoted_attr(tag, "href") {
            let decoded = decode_html_entities(href);
            if decoded.contains("/releases/download/") {
                return Some(decoded);
            }
        }
        rest = &after[end + 1..];
    }
    None
}

fn parse_expanded_assets(html: &str) -> Vec<UpdateAsset> {
    let mut assets = Vec::new();
    let mut rest = html;
    while let Some(start) = rest.find("<li") {
        let after = &rest[start..];
        let Some(end) = after.find("</li>") else {
            break;
        };
        let block = &after[..end];
        if let Some(href) = extract_download_href(block) {
            if let Some(name) = href
                .rsplit('/')
                .next()
                .filter(|name| !name.is_empty())
                .map(str::to_string)
            {
                let url = if href.starts_with("http://") || href.starts_with("https://") {
                    href
                } else {
                    format!("https://github.com{href}")
                };
                assets.push(UpdateAsset {
                    name,
                    url,
                    size: 0,
                    sha256: find_sha256_digest(block),
                });
            }
        }
        rest = &after[end + "</li>".len()..];
    }
    assets
}

fn select_atom_release<F>(
    atom_xml: &str,
    channel: &str,
    platform: &str,
    mut fetch_assets: F,
) -> Result<UpdateRelease, AppError>
where
    F: FnMut(&str) -> Result<String, AppError>,
{
    let mut entries = parse_atom_releases(atom_xml)?;
    entries.sort_by(|a, b| compare_versions(&b.tag_name, &a.tag_name));
    for entry in entries {
        // 发布流以带 "-" 的 tag 表示 prerelease；Atom feed 本身没有 prerelease 字段。
        if channel != "beta" && entry.prerelease {
            continue;
        }
        let assets_html = match fetch_assets(&entry.tag_name) {
            Ok(html) => html,
            Err(err) => {
                log::warn!("expanded_assets failed for {}: {err}", entry.tag_name);
                continue;
            }
        };
        let assets = parse_expanded_assets(&assets_html);
        if assets.is_empty() {
            continue;
        }
        return Ok(UpdateRelease {
            version: normalize_version(&entry.tag_name),
            tag_name: entry.tag_name,
            html_url: entry.html_url,
            notes: trim_notes(&html_to_text(&entry.notes_html)),
            published_at: entry.updated,
            prerelease: entry.prerelease,
            asset: select_asset_for(&assets, platform),
        });
    }
    Err(AppError::NotFound(
        "没有找到适用于当前平台的发布版本".into(),
    ))
}

fn fetch_release_via_atom(channel: &str, platform: &str) -> Result<UpdateRelease, AppError> {
    let atom = fetch_text(RELEASES_ATOM_URL, &[]).map_err(FetchError::into_app_error)?;
    select_atom_release(&atom, channel, platform, |tag| {
        let url = expanded_assets_url(tag);
        fetch_text(&url, &[]).map_err(FetchError::into_app_error)
    })
}

fn fetch_release_notes_from_atom(target: &str) -> Result<UpdateReleaseNotes, AppError> {
    let atom = fetch_text(RELEASES_ATOM_URL, &[]).map_err(FetchError::into_app_error)?;
    let entries = parse_atom_releases(&atom)?;
    let entry = entries
        .into_iter()
        .find(|entry| normalize_version(&entry.tag_name) == target)
        .ok_or_else(|| AppError::NotFound(format!("未找到 v{target} 的发布说明")))?;
    Ok(UpdateReleaseNotes {
        version: target.to_string(),
        tag_name: entry.tag_name,
        html_url: entry.html_url,
        notes: trim_notes(&html_to_text(&entry.notes_html)),
        published_at: entry.updated,
    })
}

fn version_pre_parts(version: &str) -> Option<Vec<PrePart>> {
    let without_build = version.trim().trim_start_matches(['v', 'V']);
    let without_build = without_build.split('+').next().unwrap_or("");
    let (_, pre) = without_build.split_once('-')?;
    let pre = pre.trim();
    if pre.is_empty() {
        return None;
    }
    Some(
        pre.split('.')
            .map(|part| {
                part.parse::<u64>()
                    .map(PrePart::Num)
                    .unwrap_or_else(|_| PrePart::Text(part.to_ascii_lowercase()))
            })
            .collect(),
    )
}

#[derive(Debug, PartialEq, Eq)]
enum PrePart {
    Num(u64),
    Text(String),
}

fn version_core(version: &str) -> [u64; 3] {
    let trimmed = version.trim().trim_start_matches(['v', 'V']);
    let core = trimmed.split(['-', '+']).next().unwrap_or("");
    let mut parts = [0u64; 3];
    for (index, piece) in core.split('.').take(3).enumerate() {
        parts[index] = piece.parse::<u64>().unwrap_or(0);
    }
    parts
}

fn compare_pre(a: &[PrePart], b: &[PrePart]) -> Ordering {
    for (left, right) in a.iter().zip(b.iter()) {
        let ordering = match (left, right) {
            (PrePart::Num(a), PrePart::Num(b)) => a.cmp(b),
            (PrePart::Num(_), PrePart::Text(_)) => Ordering::Less,
            (PrePart::Text(_), PrePart::Num(_)) => Ordering::Greater,
            (PrePart::Text(a), PrePart::Text(b)) => a.cmp(b),
        };
        if ordering != Ordering::Equal {
            return ordering;
        }
    }
    a.len().cmp(&b.len())
}

pub fn compare_versions(a: &str, b: &str) -> Ordering {
    let core_order = version_core(a).cmp(&version_core(b));
    if core_order != Ordering::Equal {
        return core_order;
    }
    match (version_pre_parts(a), version_pre_parts(b)) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Greater,
        (Some(_), None) => Ordering::Less,
        (Some(left), Some(right)) => compare_pre(&left, &right),
    }
}

#[cfg(target_os = "windows")]
fn curl_command() -> Command {
    use std::os::windows::process::CommandExt;
    let mut command = Command::new("curl");
    command.creation_flags(CREATE_NO_WINDOW);
    command
}

#[cfg(not(target_os = "windows"))]
fn curl_command() -> Command {
    Command::new("curl")
}

#[derive(Debug)]
struct FetchError {
    status: Option<u16>,
    message: String,
}

impl FetchError {
    fn is_rate_limited(&self) -> bool {
        is_rate_limit_status(self.status)
    }

    fn into_app_error(self) -> AppError {
        AppError::Internal(self.message)
    }
}

fn is_rate_limit_status(status: Option<u16>) -> bool {
    matches!(status, Some(403 | 429))
}

fn http_failure_message(status: u16, body: &str) -> String {
    if status == 404 {
        return "未找到公开的 Release（仓库可能尚未公开）".into();
    }
    let api_message = serde_json::from_str::<serde_json::Value>(body)
        .ok()
        .and_then(|value| {
            value
                .get("message")
                .and_then(|message| message.as_str())
                .map(str::trim)
                .filter(|message| !message.is_empty())
                .map(str::to_string)
        });
    match api_message {
        Some(message) => format!("网络请求失败：{message}"),
        None => format!("网络请求失败（HTTP {status}）"),
    }
}

fn fetch_text(url: &str, headers: &[&str]) -> Result<String, FetchError> {
    let timeout = CHECK_TIMEOUT_SECS.to_string();
    let mut command = curl_command();
    command.args([
        "-sS",
        "--max-time",
        &timeout,
        "-w",
        "\\n%{http_code}",
        "-H",
        "User-Agent: Lumo-Updater",
    ]);
    for header in headers {
        command.args(["-H", header]);
    }
    let output = command.arg(url).output().map_err(|e| FetchError {
        status: None,
        message: format!("无法发起更新检查请求：{e}"),
    })?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let detail = stderr.trim();
        return Err(FetchError {
            status: None,
            message: if detail.is_empty() {
                format!("网络请求失败（{}）", output.status)
            } else {
                format!("网络请求失败：{detail}")
            },
        });
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    let (body, status_raw) = stdout.rsplit_once('\n').ok_or_else(|| FetchError {
        status: None,
        message: "网络请求失败：响应格式异常".into(),
    })?;
    let status: u16 = status_raw.trim().parse().map_err(|_| FetchError {
        status: None,
        message: "网络请求失败：无法解析响应状态".into(),
    })?;
    if !(200..300).contains(&status) {
        return Err(FetchError {
            status: Some(status),
            message: http_failure_message(status, body),
        });
    }
    Ok(body.to_string())
}

fn fetch_json(url: &str) -> Result<String, FetchError> {
    fetch_text(url, &["Accept: application/vnd.github+json"])
}

fn expanded_assets_url(tag: &str) -> String {
    format!("{RELEASES_PAGE_URL}/expanded_assets/{tag}")
}

fn load_update_context(app: &AppHandle) -> Result<(UpdateSettings, String), AppError> {
    let db = app.state::<Db>();
    let conn = db.lock()?;
    let settings = crate::settings::service::load_settings(&conn)?;
    Ok((settings.update, settings.general.language))
}

fn persist_last_checked(conn: &Connection, now: i64) -> Result<(), AppError> {
    settings_repo::set(conn, KEY_LAST_CHECKED_AT, &now.to_string())
}

fn mark_notified(app: &AppHandle, version: &str) {
    let db = app.state::<Db>();
    if let Ok(conn) = db.lock() {
        if let Err(err) = settings_repo::set(&conn, KEY_NOTIFIED_VERSION, version) {
            log::warn!("persist notified update version failed: {err}");
        }
    };
}

fn app_in_foreground(app: &AppHandle) -> bool {
    for label in ["main", "clipboard", "settings"] {
        if let Some(window) = app.get_webview_window(label) {
            if window.is_visible().unwrap_or(false) && window.is_focused().unwrap_or(false) {
                return true;
            }
        }
    }
    false
}

fn send_update_notification(
    app: &AppHandle,
    release: &UpdateRelease,
    language: &str,
) -> Result<(), AppError> {
    let (title, body) = if language == "en" {
        (
            format!("Lumo {} is available", release.version),
            "Downloading in the background. Click to view update details.".to_string(),
        )
    } else {
        (
            format!("发现 Lumo 新版本 v{}", release.version),
            "新版本正在后台下载，点击查看更新内容。".to_string(),
        )
    };
    app.notification()
        .builder()
        .title(title)
        .body(body)
        .show()
        .map_err(|e| AppError::Internal(format!("发送系统通知失败：{e}")))
}

fn send_updated_notification(
    app: &AppHandle,
    version: &str,
    language: &str,
) -> Result<(), AppError> {
    let (title, body) = if language == "en" {
        (
            "Lumo updated".to_string(),
            format!("Updated to v{version}."),
        )
    } else {
        ("Lumo 已更新".to_string(), format!("已更新至 v{version}"))
    };
    app.notification()
        .builder()
        .title(title)
        .body(body)
        .show()
        .map_err(|e| AppError::Internal(format!("发送系统通知失败：{e}")))
}

pub fn register_notification_actions(app: &AppHandle) {
    let handle = app.clone();
    let result = app.notification().on_action(move |action| {
        if action.action_id() != "tap" {
            return;
        }
        let handle = handle.clone();
        let main_handle = handle.clone();
        let _ = handle.run_on_main_thread(move || {
            if let Err(err) = crate::window::open_settings(&main_handle, Some("update")) {
                log::warn!("open update settings from notification failed: {err}");
            }
        });
    });
    if let Err(err) = result {
        log::warn!("register notification action handler failed: {err}");
    }
}

pub fn check_blocking(app: &AppHandle) -> Result<UpdateState, AppError> {
    let runtime = app.state::<UpdateRuntime>();
    if runtime
        .checking
        .compare_exchange(false, true, AtomicOrdering::SeqCst, AtomicOrdering::SeqCst)
        .is_err()
    {
        return Ok(runtime.with_state().clone());
    }
    let result = run_check_inner(app);
    runtime.checking.store(false, AtomicOrdering::SeqCst);
    if let Err(err) = &result {
        let now = now_ms();
        let message = err.to_string();
        {
            let db = app.state::<Db>();
            if let Ok(conn) = db.lock() {
                let _ = persist_last_checked(&conn, now);
                let _ = settings_repo::set(&conn, KEY_LAST_ERROR, &message);
            };
        }
        mutate_and_publish(app, |state| {
            state.last_checked_at = Some(now);
            state.error = Some(err.to_string());
            let installable = state.can_install
                && state
                    .download_path
                    .as_deref()
                    .map(|path| Path::new(path).is_file())
                    .unwrap_or(false);
            state.status = if installable {
                "downloaded".into()
            } else {
                "error".into()
            };
        });
    }
    result
}

fn run_check_inner(app: &AppHandle) -> Result<UpdateState, AppError> {
    let runtime = app.state::<UpdateRuntime>();
    if runtime.downloading.load(AtomicOrdering::SeqCst) {
        return Ok(runtime.with_state().clone());
    }
    let (update_settings, language) = load_update_context(app)?;
    let current = current_version();
    let previous_version = {
        let mut state = runtime.with_state();
        if state
            .latest
            .as_ref()
            .map(|latest| update_settings.channel != "beta" && latest.prerelease)
            .unwrap_or(false)
        {
            reset_state_for_channel_mismatch(&mut state);
        }
        state.latest.as_ref().map(|release| release.version.clone())
    };

    mutate_and_publish(app, |state| {
        state.status = "checking".into();
        state.error = None;
    });

    let api_url = format!("{API_BASE}/releases?per_page=30");
    let (latest, check_source) = match fetch_json(&api_url) {
        Ok(body) => (
            parse_latest_release(&body, &update_settings.channel, std::env::consts::OS)?,
            "GitHub",
        ),
        Err(err) if err.is_rate_limited() => {
            log::warn!(
                "GitHub API rate limited (status {:?}); falling back to releases.atom",
                err.status
            );
            let release = fetch_release_via_atom(&update_settings.channel, std::env::consts::OS)
                .map_err(|fallback_err| {
                    AppError::Internal(format!("GitHub API 限流，Atom 回退失败：{fallback_err}"))
                })?;
            (release, "GitHub Atom")
        }
        Err(err) => return Err(err.into_app_error()),
    };
    let has_update = compare_versions(&latest.version, &current) == Ordering::Greater;
    let now = now_ms();
    let asset = latest.asset.clone();

    let previous_download_path = {
        let state = runtime.with_state();
        state.download_path.clone()
    };
    let downloaded_path =
        if has_update && previous_version.as_deref() == Some(latest.version.as_str()) {
            previous_download_path.filter(|path| Path::new(path).is_file())
        } else {
            None
        };

    let notified_version = {
        let db = app.state::<Db>();
        let conn = db.lock()?;
        persist_last_checked(&conn, now)?;
        settings_repo::delete(&conn, KEY_LAST_ERROR)?;
        let raw = serde_json::to_string(&latest)
            .map_err(|e| AppError::Internal(format!("缓存发布信息失败：{e}")))?;
        settings_repo::set(&conn, KEY_CACHED_RELEASE, &raw)?;
        if !has_update {
            settings_repo::delete(&conn, KEY_DOWNLOADED_VERSION)?;
            settings_repo::delete(&conn, KEY_DOWNLOADED_PATH)?;
        }
        settings_repo::get(&conn, KEY_NOTIFIED_VERSION)?
    };

    let should_notify = update_settings.notify_on_update
        && has_update
        && !app_in_foreground(app)
        && notified_version.as_deref() != Some(latest.version.as_str());

    let snapshot = {
        let mut state = runtime.with_state();
        state.latest = Some(latest.clone());
        state.last_checked_at = Some(now);
        state.last_check_source = Some(check_source.to_string());
        state.error = None;
        state.total_bytes = asset.as_ref().map(|item| item.size).unwrap_or(0);
        state.downloaded_bytes = 0;
        if !has_update {
            state.status = "up_to_date".into();
            state.can_install = false;
            state.download_path = None;
        } else if let Some(ref path) = downloaded_path {
            state.status = "downloaded".into();
            state.can_install = true;
            state.download_path = Some(path.clone());
            state.downloaded_bytes = state.total_bytes;
        } else {
            state.status = "available".into();
            state.can_install = false;
            state.download_path = None;
            if asset.is_none() {
                state.error = Some("新版本未提供适用于当前平台的安装包".into());
            }
        }
        state.clone()
    };
    publish(app, &snapshot);

    if should_notify {
        match send_update_notification(app, &latest, &language) {
            Ok(()) => mark_notified(app, &latest.version),
            Err(err) => log::warn!("{err}"),
        }
    }

    if has_update && downloaded_path.is_none() {
        if let Some(asset) = asset {
            let downloading = runtime.downloading.load(AtomicOrdering::SeqCst);
            if !downloading {
                return begin_download(app, latest, asset);
            }
        }
    }
    Ok(snapshot)
}

pub fn start_download(app: &AppHandle) -> Result<UpdateState, AppError> {
    let runtime = app.state::<UpdateRuntime>();
    if runtime.downloading.load(AtomicOrdering::SeqCst) {
        return Ok(runtime.with_state().clone());
    }
    let (latest, asset) = {
        let state = runtime.with_state();
        let latest = state
            .latest
            .clone()
            .ok_or_else(|| AppError::NotFound("尚未发现可用更新".into()))?;
        let asset = latest
            .asset
            .clone()
            .ok_or_else(|| AppError::Validation("新版本未提供适用于当前平台的安装包".into()))?;
        (latest, asset)
    };
    if compare_versions(&latest.version, &current_version()) != Ordering::Greater {
        return Err(AppError::Validation("当前已是最新版本".into()));
    }
    begin_download(app, latest, asset)
}

fn begin_download(
    app: &AppHandle,
    latest: UpdateRelease,
    asset: UpdateAsset,
) -> Result<UpdateState, AppError> {
    let runtime = app.state::<UpdateRuntime>();
    if runtime
        .downloading
        .compare_exchange(false, true, AtomicOrdering::SeqCst, AtomicOrdering::SeqCst)
        .is_err()
    {
        return Ok(runtime.with_state().clone());
    }
    let snapshot = mutate_and_publish(app, |state| {
        state.status = "downloading".into();
        state.error = None;
        state.downloaded_bytes = 0;
        if asset.size > 0 {
            state.total_bytes = asset.size;
        }
        state.can_install = false;
        state.download_path = None;
    });
    let app_handle = app.clone();
    std::thread::spawn(move || run_download_thread(app_handle, latest, asset));
    Ok(snapshot)
}

fn run_download_thread(app: AppHandle, latest: UpdateRelease, asset: UpdateAsset) {
    let result = perform_download(&app, &latest.version, &asset);
    let runtime = app.state::<UpdateRuntime>();
    runtime.downloading.store(false, AtomicOrdering::SeqCst);
    match result {
        Ok((path, route)) => {
            let path_string = path.display().to_string();
            if let Err(err) = persist_downloaded(&app, &latest.version, &path_string) {
                log::warn!("persist downloaded update failed: {err}");
            }
            log::info!(
                "update {} downloaded via {} to {}",
                latest.version,
                route,
                path.display()
            );
            mutate_and_publish(&app, |state| {
                let total = asset.size.max(state.total_bytes).max(asset.size);
                state.status = "downloaded".into();
                state.error = None;
                state.can_install = true;
                state.download_path = Some(path_string);
                state.downloaded_bytes = total;
                state.total_bytes = total;
            });
        }
        Err(err) => {
            log::warn!("update {} download failed: {err}", latest.version);
            mutate_and_publish(&app, |state| {
                state.status = "error".into();
                state.error = Some(err.to_string());
                state.can_install = false;
                state.download_path = None;
                state.downloaded_bytes = 0;
            });
        }
    }
}

fn persist_downloaded(app: &AppHandle, version: &str, path: &str) -> Result<(), AppError> {
    let db = app.state::<Db>();
    let conn = db.lock()?;
    settings_repo::set(&conn, KEY_DOWNLOADED_VERSION, version)?;
    settings_repo::set(&conn, KEY_DOWNLOADED_PATH, path)
}

fn proxy_prefix(proxy: &str) -> Option<&'static str> {
    match proxy {
        PROXY_GH_PROXY => Some("https://gh-proxy.com/"),
        _ => None,
    }
}

fn candidate_urls(asset_url: &str, route: &str, proxy: &str) -> Vec<(String, String)> {
    let direct = ("GitHub".to_string(), asset_url.to_string());
    let proxy_candidate =
        proxy_prefix(proxy).map(|prefix| (proxy.to_string(), format!("{prefix}{asset_url}")));
    match route {
        "github" => vec![direct],
        "proxy" => proxy_candidate.into_iter().collect(),
        _ => {
            let mut list = vec![direct];
            if let Some(candidate) = proxy_candidate {
                list.push(candidate);
            }
            list
        }
    }
}

fn safe_asset_filename(raw: &str) -> Option<String> {
    let base = raw.rsplit(['/', '\\']).next()?.trim();
    if base.is_empty() || base == "." || base == ".." {
        return None;
    }
    if base
        .chars()
        .any(|ch| ch.is_control() || matches!(ch, '<' | '>' | ':' | '"' | '|' | '?' | '*'))
    {
        return None;
    }
    Some(base.to_string())
}

fn update_download_progress(app: &AppHandle, downloaded: u64, total: u64) {
    let runtime = app.state::<UpdateRuntime>();
    let snapshot = {
        let mut state = runtime.with_state();
        if state.status != "downloading" {
            return;
        }
        state.downloaded_bytes = downloaded;
        if total > 0 {
            state.total_bytes = total;
        } else if state.total_bytes < downloaded {
            state.total_bytes = downloaded;
        }
        state.clone()
    };
    publish(app, &snapshot);
}

fn download_from_url(
    app: &AppHandle,
    url: &str,
    part_path: &Path,
    asset: &UpdateAsset,
) -> Result<(), AppError> {
    let connect_timeout = DOWNLOAD_CONNECT_TIMEOUT_SECS.to_string();
    let part_arg = part_path.to_string_lossy().into_owned();
    let mut command = curl_command();
    command
        .args([
            "-fsSL",
            "--connect-timeout",
            &connect_timeout,
            "--speed-limit",
            "1024",
            "--speed-time",
            "30",
            "-o",
            &part_arg,
            url,
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    let mut child = command
        .spawn()
        .map_err(|e| AppError::Internal(format!("无法启动更新下载：{e}")))?;
    let stderr_handle = child.stderr.take().map(|mut stderr| {
        std::thread::spawn(move || {
            let mut buffer = Vec::new();
            let _ = stderr.read_to_end(&mut buffer);
            buffer
        })
    });
    let mut last_emit = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {
                if last_emit.elapsed() >= Duration::from_millis(250) {
                    let downloaded = fs::metadata(part_path).map(|meta| meta.len()).unwrap_or(0);
                    update_download_progress(app, downloaded, asset.size);
                    last_emit = Instant::now();
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            Err(err) => {
                let _ = child.kill();
                return Err(AppError::Io(err));
            }
        }
    };
    let stderr_bytes = stderr_handle
        .and_then(|handle| handle.join().ok())
        .unwrap_or_default();
    if !status.success() {
        let detail = String::from_utf8_lossy(&stderr_bytes);
        let detail = detail.trim();
        return Err(AppError::Internal(if detail.is_empty() {
            format!("下载进程异常退出（{status}）")
        } else {
            detail.to_string()
        }));
    }
    let downloaded = fs::metadata(part_path).map(|meta| meta.len()).unwrap_or(0);
    update_download_progress(app, downloaded, asset.size);
    Ok(())
}

fn sha256_file(path: &Path) -> Result<String, AppError> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

fn verify_downloaded_file(path: &Path, asset: &UpdateAsset) -> Result<(), AppError> {
    let size = fs::metadata(path)?.len();
    if asset.size > 0 && size != asset.size {
        return Err(AppError::Validation(format!(
            "安装包大小不符（期望 {} 字节，实际 {} 字节）",
            asset.size, size
        )));
    }
    if let Some(expected) = &asset.sha256 {
        let actual = sha256_file(path)?;
        if !actual.eq_ignore_ascii_case(expected) {
            return Err(AppError::Validation(
                "安装包 SHA-256 校验失败，已丢弃下载文件".into(),
            ));
        }
    } else {
        log::warn!(
            "update asset {} has no sha256 digest; skipping digest verification",
            asset.name
        );
    }
    Ok(())
}

fn perform_download(
    app: &AppHandle,
    version: &str,
    asset: &UpdateAsset,
) -> Result<(PathBuf, String), AppError> {
    let (update_settings, _language) = load_update_context(app)?;
    let candidates = candidate_urls(
        &asset.url,
        &update_settings.download_route,
        &update_settings.proxy,
    );
    if candidates.is_empty() {
        return Err(AppError::Validation("未配置可用的加速代理".into()));
    }
    let filename = safe_asset_filename(&asset.name)
        .ok_or_else(|| AppError::Validation("安装包文件名不合法".into()))?;
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| AppError::Internal(format!("无法解析数据目录：{e}")))?
        .join("updates");
    fs::create_dir_all(&dir)?;
    let final_path = dir.join(&filename);
    let part_path = dir.join(format!(".{filename}.part"));
    let mut last_error: Option<String> = None;
    for (route, url) in candidates {
        let _ = fs::remove_file(&part_path);
        log::info!("downloading update {} from {} ({})", version, route, url);
        let failure = match download_from_url(app, &url, &part_path, asset) {
            Ok(()) => match verify_downloaded_file(&part_path, asset) {
                Ok(()) => {
                    if final_path.exists() {
                        let _ = fs::remove_file(&final_path);
                    }
                    fs::rename(&part_path, &final_path)
                        .map_err(|e| AppError::Internal(format!("保存更新安装包失败：{e}")))?;
                    return Ok((final_path, route));
                }
                Err(err) => err.to_string(),
            },
            Err(err) => err.to_string(),
        };
        let _ = fs::remove_file(&part_path);
        last_error = Some(format!("{route}：{failure}"));
    }
    Err(AppError::Internal(
        last_error.unwrap_or_else(|| "更新安装包下载失败".into()),
    ))
}

pub fn install_downloaded(app: &AppHandle) -> Result<(), AppError> {
    let runtime = app.state::<UpdateRuntime>();
    let state = runtime.with_state().clone();
    if !state.can_install {
        return Err(AppError::Validation("没有已下载的更新安装包".into()));
    }
    let latest = state
        .latest
        .clone()
        .ok_or_else(|| AppError::NotFound("尚未发现可用更新".into()))?;
    if compare_versions(&latest.version, &current_version()) != Ordering::Greater {
        return Err(AppError::Validation("当前已是最新版本".into()));
    }
    let path = state
        .download_path
        .as_deref()
        .map(PathBuf::from)
        .ok_or_else(|| AppError::NotFound("更新安装包不存在，请重新下载".into()))?;
    if !path.is_file() {
        return Err(AppError::NotFound(
            "更新安装包不存在，请重新检查更新".into(),
        ));
    }
    if let Some(asset) = latest.asset.as_ref() {
        verify_downloaded_file(&path, asset)?;
    }

    #[cfg(target_os = "windows")]
    {
        let mut command = Command::new(&path);
        if let Some(parent) = path.parent() {
            command.current_dir(parent);
        }
        command
            .spawn()
            .map_err(|e| AppError::Internal(format!("启动安装程序失败：{e}")))?;
        log::info!("launched update installer {}", path.display());
    }
    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg(&path)
            .spawn()
            .map_err(|e| AppError::Internal(format!("打开更新安装包失败：{e}")))?;
        log::info!("opened update disk image {}", path.display());
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        let _ = &path;
        return Err(AppError::Validation("当前平台不支持应用内安装更新".into()));
    }

    app.exit(0);
    Ok(())
}

pub fn fetch_release_notes(
    app: &AppHandle,
    version: Option<String>,
) -> Result<UpdateReleaseNotes, AppError> {
    let target = version
        .map(|value| normalize_version(&value))
        .filter(|value| !value.is_empty())
        .unwrap_or_else(current_version);
    let cached = {
        let runtime = app.state::<UpdateRuntime>();
        let state = runtime.with_state();
        state
            .latest
            .clone()
            .filter(|release| release.version == target)
            .map(|release| UpdateReleaseNotes {
                version: release.version,
                tag_name: release.tag_name,
                html_url: release.html_url,
                notes: release.notes,
                published_at: release.published_at,
            })
    };
    if let Some(notes) = cached {
        return Ok(notes);
    }
    let url = format!("{API_BASE}/releases/tags/v{target}");
    let body = match fetch_json(&url) {
        Ok(body) => body,
        Err(err) if err.is_rate_limited() => {
            log::warn!(
                "GitHub API rate limited (status {:?}); falling back to releases.atom for notes v{target}",
                err.status
            );
            return fetch_release_notes_from_atom(&target);
        }
        Err(err) => return Err(err.into_app_error()),
    };
    let raw: GitHubRelease = serde_json::from_str(&body)
        .map_err(|e| AppError::Internal(format!("解析发布信息失败：{e}")))?;
    let normalized = normalize_version(&raw.tag_name);
    if normalized.is_empty() {
        return Err(AppError::Internal("发布信息缺少版本号".into()));
    }
    Ok(UpdateReleaseNotes {
        version: normalized,
        tag_name: raw.tag_name.trim().to_string(),
        html_url: raw.html_url.trim().to_string(),
        notes: trim_notes(raw.body.as_deref().unwrap_or("")),
        published_at: raw
            .published_at
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string),
    })
}

pub fn ack_release_notes(app: &AppHandle) -> Result<UpdateState, AppError> {
    {
        let db = app.state::<Db>();
        let conn = db.lock()?;
        settings_repo::delete(&conn, KEY_PENDING_RELEASE_NOTES)?;
    }
    Ok(mutate_and_publish(app, |state| {
        state.pending_release_notes = false;
    }))
}

fn handle_version_change(app: &AppHandle) -> Result<(), AppError> {
    let current = current_version();
    let (language, show_release_notes) = {
        let db = app.state::<Db>();
        let conn = db.lock()?;
        let settings = crate::settings::service::load_settings(&conn)?;
        (
            settings.general.language,
            settings.update.show_release_notes,
        )
    };
    let mut pending = false;
    let mut open_update = false;
    let mut notify_updated = false;
    {
        let db = app.state::<Db>();
        let conn = db.lock()?;
        let last_run = settings_repo::get(&conn, KEY_LAST_RUN_VERSION)?
            .unwrap_or_default()
            .trim()
            .to_string();
        let pending_saved = settings_repo::get(&conn, KEY_PENDING_RELEASE_NOTES)?
            .unwrap_or_default()
            .trim()
            .to_string();
        if last_run.is_empty() {
            settings_repo::set(&conn, KEY_LAST_RUN_VERSION, &current)?;
            if pending_saved == current {
                if show_release_notes {
                    pending = true;
                    open_update = true;
                } else {
                    settings_repo::delete(&conn, KEY_PENDING_RELEASE_NOTES)?;
                }
            }
        } else if last_run != current {
            settings_repo::set(&conn, KEY_LAST_RUN_VERSION, &current)?;
            if show_release_notes {
                settings_repo::set(&conn, KEY_PENDING_RELEASE_NOTES, &current)?;
                pending = true;
                open_update = true;
            } else {
                settings_repo::delete(&conn, KEY_PENDING_RELEASE_NOTES)?;
                notify_updated = true;
            }
        } else if pending_saved == current {
            if show_release_notes {
                pending = true;
                open_update = true;
            } else {
                settings_repo::delete(&conn, KEY_PENDING_RELEASE_NOTES)?;
            }
        }
    }
    if pending {
        mutate_and_publish(app, |state| {
            state.pending_release_notes = true;
        });
    } else {
        let runtime = app.state::<UpdateRuntime>();
        runtime.with_state().pending_release_notes = false;
    }
    if open_update {
        let handle = app.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(1200));
            let inner = handle.clone();
            let _ = handle.run_on_main_thread(move || {
                if let Err(err) = crate::window::open_settings(&inner, Some("update")) {
                    log::warn!("open update settings after upgrade failed: {err}");
                }
            });
        });
    }
    if notify_updated {
        if let Err(err) = send_updated_notification(app, &current, &language) {
            log::warn!("{err}");
        }
    }
    Ok(())
}

fn check_due(last_checked_at: Option<i64>, now: i64) -> bool {
    match last_checked_at {
        Some(timestamp) => now.saturating_sub(timestamp) >= CHECK_INTERVAL_MS,
        None => true,
    }
}

fn start_scheduler(app: AppHandle) {
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(3));
        loop {
            let should_run = match load_update_context(&app) {
                Ok((update, _)) => {
                    let last_checked = app.state::<UpdateRuntime>().with_state().last_checked_at;
                    update.auto_check && check_due(last_checked, now_ms())
                }
                Err(err) => {
                    log::warn!("update scheduler failed to load settings: {err}");
                    false
                }
            };
            if should_run {
                match check_blocking(&app) {
                    Ok(state) => log::info!("auto update check finished: {}", state.status),
                    Err(err) => log::warn!("auto update check failed: {err}"),
                }
            }
            std::thread::sleep(SCHEDULER_TICK);
        }
    });
}

pub fn on_startup(app: AppHandle) {
    if let Err(err) = handle_version_change(&app) {
        log::warn!("update startup check failed: {err}");
    }
    start_scheduler(app);
}

pub fn open_releases_page(app: &AppHandle) -> Result<(), AppError> {
    app.opener()
        .open_url(RELEASES_PAGE_URL, None::<&str>)
        .map_err(|e| AppError::Internal(format!("打开发布页失败：{e}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    const RELEASES_SAMPLE: &str = r###"[
        {
            "tag_name": "v1.1.0-beta.1",
            "html_url": "https://github.com/92649264634/lumo/releases/tag/v1.1.0-beta.1",
            "body": "## Beta\n- New updater",
            "published_at": "2026-12-20T10:00:00Z",
            "draft": false,
            "prerelease": true,
            "assets": [
                {"name": "Lumo_1.1.0-beta.1_x64-setup.exe", "browser_download_url": "https://github.com/92649264634/lumo/releases/download/v1.1.0-beta.1/Lumo_1.1.0-beta.1_x64-setup.exe", "size": 4200000, "digest": "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"},
                {"name": "Lumo_1.1.0-beta.1_aarch64.dmg", "browser_download_url": "https://github.com/92649264634/lumo/releases/download/v1.1.0-beta.1/Lumo_1.1.0-beta.1_aarch64.dmg", "size": 7500000}
            ]
        },
        {
            "tag_name": "v1.0.0",
            "html_url": "https://github.com/92649264634/lumo/releases/tag/v1.0.0",
            "body": "## Stable\n- First release",
            "published_at": "2026-12-18T10:00:00Z",
            "draft": false,
            "prerelease": false,
            "assets": [
                {"name": "Lumo_1.0.0_x64-setup.exe", "browser_download_url": "https://github.com/92649264634/lumo/releases/download/v1.0.0/Lumo_1.0.0_x64-setup.exe", "size": 4245573, "digest": "sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"},
                {"name": "Lumo_1.0.0_aarch64.dmg", "browser_download_url": "https://github.com/92649264634/lumo/releases/download/v1.0.0/Lumo_1.0.0_aarch64.dmg", "size": 7506882}
            ]
        },
        {
            "tag_name": "v1.2.0",
            "html_url": "https://github.com/92649264634/lumo/releases/tag/v1.2.0",
            "body": "draft",
            "draft": true,
            "prerelease": false,
            "assets": []
        }
    ]"###;

    #[test]
    fn compares_semver_including_prerelease() {
        assert_eq!(compare_versions("v0.2.0", "0.1.0"), Ordering::Greater);
        assert_eq!(compare_versions("0.1.0", "0.1.0"), Ordering::Equal);
        assert_eq!(compare_versions("0.1.0", "0.10.0"), Ordering::Less);
        assert_eq!(
            compare_versions("v1.0.0-beta.1", "0.9.9"),
            Ordering::Greater
        );
        assert_eq!(compare_versions("0.1", "0.1.0"), Ordering::Equal);
        assert_eq!(compare_versions("1.0.0-beta.1", "1.0.0"), Ordering::Less);
        assert_eq!(
            compare_versions("1.0.0-beta.2", "1.0.0-beta.10"),
            Ordering::Less
        );
        assert_eq!(
            compare_versions("1.0.0-beta.1", "1.0.0-beta.1+build.5"),
            Ordering::Equal
        );
        assert_eq!(compare_versions("1.0.0-1", "1.0.0-alpha"), Ordering::Less);
        assert_eq!(compare_versions("1.1.0-beta.1", "1.0.0"), Ordering::Greater);
    }

    #[test]
    fn selects_latest_release_by_channel() {
        let stable = parse_latest_release(RELEASES_SAMPLE, "stable", "windows").unwrap();
        assert_eq!(stable.version, "1.0.0");
        assert!(!stable.prerelease);
        assert_eq!(
            stable.asset.as_ref().unwrap().name,
            "Lumo_1.0.0_x64-setup.exe"
        );
        assert_eq!(
            stable.asset.as_ref().unwrap().sha256.as_deref(),
            Some("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb")
        );

        let beta = parse_latest_release(RELEASES_SAMPLE, "beta", "macos").unwrap();
        assert_eq!(beta.version, "1.1.0-beta.1");
        assert!(beta.prerelease);
        assert_eq!(
            beta.asset.as_ref().unwrap().name,
            "Lumo_1.1.0-beta.1_aarch64.dmg"
        );
        assert!(beta.asset.as_ref().unwrap().sha256.is_none());
        assert!(beta.notes.contains("New updater"));

        let current = parse_latest_release(RELEASES_SAMPLE, "stable", "macos").unwrap();
        assert_eq!(
            compare_versions(&stable.version, &current.version),
            Ordering::Equal
        );
    }

    #[test]
    fn rejects_broken_release_payload() {
        assert!(parse_latest_release("not json", "stable", "windows").is_err());
        assert!(parse_latest_release("[]", "stable", "windows").is_err());
        assert!(parse_latest_release(r#"[{"tag_name":"v1.0.0"}]"#, "stable", "windows").is_err());
    }

    const ATOM_SAMPLE: &str = r###"<?xml version="1.0" encoding="UTF-8"?>
    <feed xmlns="http://www.w3.org/2005/Atom">
      <entry>
        <id>tag:github.com,2008:Repository/1505834076/v1.1.0-beta.1</id>
        <updated>2026-12-22T10:00:00Z</updated>
        <link rel="alternate" type="text/html" href="https://github.com/92649264634/lumo/releases/tag/v1.1.0-beta.1"/>
        <title>Lumo v1.1.0-beta.1</title>
        <content type="html">&lt;h2&gt;Beta&lt;/h2&gt;&lt;p&gt;新增 &lt;code&gt;updater&lt;/code&gt;&lt;/p&gt;</content>
      </entry>
      <entry>
        <id>tag:github.com,2008:Repository/1505834076/v1.0.1</id>
        <updated>2026-12-23T08:19:42Z</updated>
        <link rel="alternate" type="text/html" href="https://github.com/92649264634/lumo/releases/tag/v1.0.1"/>
        <title>Lumo v1.0.1</title>
        <content type="html">&lt;h2&gt;稳定版&lt;/h2&gt;&lt;ul&gt;&lt;li&gt;修复问题&lt;/li&gt;&lt;/ul&gt;</content>
      </entry>
      <entry>
        <id>tag:github.com,2008:Repository/1505834076/v1.0.0</id>
        <updated>2026-12-23T07:27:05Z</updated>
        <link rel="alternate" type="text/html" href="https://github.com/92649264634/lumo/releases/tag/v1.0.0"/>
        <title>Lumo v1.0.0</title>
        <content type="html">&lt;p&gt;First release&lt;/p&gt;</content>
      </entry>
    </feed>"###;

    fn expanded_assets_html(tag: &str, files: &[(&str, &str)]) -> String {
        let mut html = String::from("<div><ul>");
        for (name, digest) in files {
            html.push_str(&format!(
                r#"<li data-view-component="true" class="Box-row"><a href="/92649264634/lumo/releases/download/{tag}/{name}" rel="nofollow"><span>{name}</span></a><span class="Truncate-text">sha256:{digest}</span><span>4.24 MB</span></li>"#
            ));
        }
        html.push_str("</ul></div>");
        html
    }

    #[test]
    fn identifies_rate_limit_statuses() {
        assert!(is_rate_limit_status(Some(403)));
        assert!(is_rate_limit_status(Some(429)));
        assert!(!is_rate_limit_status(Some(404)));
        assert!(!is_rate_limit_status(Some(500)));
        assert!(!is_rate_limit_status(None));
        let err = FetchError {
            status: Some(403),
            message: "denied".into(),
        };
        assert!(err.is_rate_limited());
        assert_eq!(
            http_failure_message(404, "not found"),
            "未找到公开的 Release（仓库可能尚未公开）"
        );
    }

    #[test]
    fn parses_atom_releases_and_selects_by_channel() {
        let entries = parse_atom_releases(ATOM_SAMPLE).unwrap();
        assert_eq!(entries.len(), 3);
        assert_eq!(entries[0].tag_name, "v1.1.0-beta.1");
        assert!(entries[0].prerelease);
        assert_eq!(entries[1].tag_name, "v1.0.1");
        assert!(!entries[1].prerelease);
        assert_eq!(entries[1].updated.as_deref(), Some("2026-12-23T08:19:42Z"));
        assert!(parse_atom_releases("<html>rate limited</html>").is_err());
        assert!(parse_atom_releases("<feed></feed>").is_err());
    }

    #[test]
    fn atom_fallback_uses_expanded_assets_and_skips_invalid_entries() {
        let exe_digest = "1".repeat(64);
        let dmg_digest = "2".repeat(64);
        let beta_digest = "3".repeat(64);

        let stable = select_atom_release(ATOM_SAMPLE, "stable", "windows", |tag| {
            Ok(match tag {
                "v1.0.1" => expanded_assets_html(
                    tag,
                    &[
                        ("Lumo_1.0.1_x64-setup.exe", exe_digest.as_str()),
                        ("Lumo_1.0.1_aarch64.dmg", dmg_digest.as_str()),
                    ],
                ),
                "v1.0.0" => expanded_assets_html(tag, &[]),
                _ => String::new(),
            })
        })
        .unwrap();
        assert_eq!(stable.version, "1.0.1");
        assert_eq!(stable.tag_name, "v1.0.1");
        assert!(!stable.prerelease);
        assert_eq!(stable.published_at.as_deref(), Some("2026-12-23T08:19:42Z"));
        assert_eq!(
            stable.html_url,
            "https://github.com/92649264634/lumo/releases/tag/v1.0.1"
        );
        assert!(stable.notes.contains("稳定版"));
        assert!(stable.notes.contains("修复问题"));
        assert!(!stable.notes.contains("<h2>"));
        let asset = stable.asset.unwrap();
        assert_eq!(asset.name, "Lumo_1.0.1_x64-setup.exe");
        assert_eq!(
            asset.url,
            "https://github.com/92649264634/lumo/releases/download/v1.0.1/Lumo_1.0.1_x64-setup.exe"
        );
        assert_eq!(asset.size, 0);
        assert_eq!(asset.sha256.as_deref(), Some(exe_digest.as_str()));

        let beta = select_atom_release(ATOM_SAMPLE, "beta", "macos", |tag| {
            assert_eq!(tag, "v1.1.0-beta.1");
            Ok(expanded_assets_html(
                tag,
                &[("Lumo_1.1.0-beta.1_aarch64.dmg", beta_digest.as_str())],
            ))
        })
        .unwrap();
        assert_eq!(beta.version, "1.1.0-beta.1");
        assert!(beta.prerelease);
        assert_eq!(beta.asset.unwrap().name, "Lumo_1.1.0-beta.1_aarch64.dmg");

        let skip_draft = ATOM_SAMPLE.replace(
            "<feed xmlns=\"http://www.w3.org/2005/Atom\">",
            r#"<feed xmlns="http://www.w3.org/2005/Atom"><entry><id>tag:github.com,2008:Repository/1505834076/v9.9.9</id><updated>2026-12-24T00:00:00Z</updated><link rel="alternate" href="https://github.com/92649264634/lumo/releases/tag/v9.9.9"/><content type="html">&lt;p&gt;draft&lt;/p&gt;</content></entry>"#,
        );
        let selected = select_atom_release(&skip_draft, "stable", "windows", |tag| {
            if tag == "v9.9.9" {
                Ok("<div>no assets</div>".into())
            } else {
                Ok(expanded_assets_html(
                    tag,
                    &[("Lumo_1.0.1_x64-setup.exe", exe_digest.as_str())],
                ))
            }
        })
        .unwrap();
        assert_eq!(selected.version, "1.0.1");

        let missing = select_atom_release(ATOM_SAMPLE, "stable", "windows", |_| Ok(String::new()));
        assert!(missing.is_err());
    }

    #[test]
    fn parses_expanded_assets_with_digest_and_platform_selection() {
        let assets = parse_expanded_assets(
            r##"<div><ul>
              <li class="Box-row"><a href="/92649264634/lumo/releases/download/v1.0.1/Lumo_1.0.1_x64-setup.exe" rel="nofollow">exe</a><span>sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef</span><span>4.24 MB</span></li>
              <li class="Box-row"><a href="/92649264634/lumo/releases/download/v1.0.1/Lumo_1.0.1_aarch64.dmg" rel="nofollow">dmg</a><span>sha256:short</span></li>
            </ul></div>
            <a href="/92649264634/lumo/archive/refs/tags/v1.0.1.zip">Source code</a>"##,
        );
        assert_eq!(assets.len(), 2);
        assert_eq!(assets[0].name, "Lumo_1.0.1_x64-setup.exe");
        assert_eq!(
            assets[0].sha256.as_deref(),
            Some("0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef")
        );
        assert_eq!(assets[0].size, 0);
        assert_eq!(
            assets[0].url,
            "https://github.com/92649264634/lumo/releases/download/v1.0.1/Lumo_1.0.1_x64-setup.exe"
        );
        assert!(assets[1].sha256.is_none());
        assert_eq!(
            select_asset_for(&assets, "macos").unwrap().name,
            "Lumo_1.0.1_aarch64.dmg"
        );
        assert!(parse_expanded_assets("<div>no assets</div>").is_empty());
    }

    #[test]
    fn builds_download_candidates_for_routes() {
        let url = "https://github.com/92649264634/lumo/releases/download/v1.1.0/Lumo.exe";
        let auto = candidate_urls(url, "auto", PROXY_GH_PROXY);
        assert_eq!(auto.len(), 2);
        assert_eq!(auto[0].0, "GitHub");
        assert_eq!(auto[1].0, PROXY_GH_PROXY);
        assert_eq!(auto[1].1, format!("https://gh-proxy.com/{url}"));

        let github = candidate_urls(url, "github", PROXY_GH_PROXY);
        assert_eq!(github.len(), 1);
        assert_eq!(github[0].1, url);

        let proxy = candidate_urls(url, "proxy", PROXY_GH_PROXY);
        assert_eq!(proxy.len(), 1);
        assert_eq!(proxy[0].1, format!("https://gh-proxy.com/{url}"));

        assert!(candidate_urls(url, "proxy", "unknown").is_empty());
    }

    #[test]
    fn selects_platform_asset() {
        let assets = vec![
            UpdateAsset {
                name: "Lumo_1.1.0_x64_en-US.msi".into(),
                url: "https://example.com/msi".into(),
                size: 1,
                sha256: None,
            },
            UpdateAsset {
                name: "Lumo_1.1.0_x64-setup.exe".into(),
                url: "https://example.com/exe".into(),
                size: 2,
                sha256: None,
            },
            UpdateAsset {
                name: "Lumo_aarch64.app.tar.gz".into(),
                url: "https://example.com/tar".into(),
                size: 3,
                sha256: None,
            },
            UpdateAsset {
                name: "Lumo_1.1.0_aarch64.dmg".into(),
                url: "https://example.com/dmg".into(),
                size: 4,
                sha256: None,
            },
        ];
        assert_eq!(
            select_asset_for(&assets, "windows").unwrap().name,
            "Lumo_1.1.0_x64-setup.exe"
        );
        assert_eq!(
            select_asset_for(&assets, "macos").unwrap().name,
            "Lumo_1.1.0_aarch64.dmg"
        );
        assert!(select_asset_for(&assets, "linux").is_none());
    }

    #[test]
    fn validates_asset_filenames_and_digests() {
        assert_eq!(
            safe_asset_filename("dir/Lumo.exe").as_deref(),
            Some("Lumo.exe")
        );
        assert_eq!(
            safe_asset_filename("..\\evil.exe").as_deref(),
            Some("evil.exe")
        );
        assert!(safe_asset_filename("..").is_none());
        assert!(safe_asset_filename("bad:name.exe").is_none());
        let uppercase_digest = format!("sha256:{}", "AB".repeat(32));
        let lowercase_digest = "ab".repeat(32);
        assert_eq!(
            parse_sha256_digest(Some(&uppercase_digest)).as_deref(),
            Some(lowercase_digest.as_str())
        );
        assert!(parse_sha256_digest(Some("sha256:short")).is_none());
        assert!(parse_sha256_digest(None).is_none());
    }

    #[test]
    fn checks_hourly_schedule() {
        let now = 1_000_000_000_000;
        assert!(check_due(None, now));
        assert!(!check_due(Some(now - 1_000), now));
        assert!(!check_due(Some(now - CHECK_INTERVAL_MS + 1), now));
        assert!(check_due(Some(now - CHECK_INTERVAL_MS), now));
    }

    #[test]
    fn hashes_files_for_digest_verification() {
        let dir = std::env::temp_dir().join(format!("lumo-update-test-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        let file = dir.join("payload.bin");
        fs::write(&file, b"hello").unwrap();
        let hash = sha256_file(&file).unwrap();
        assert_eq!(
            hash,
            "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"
        );
        let asset = UpdateAsset {
            name: "payload.bin".into(),
            url: "https://example.com/payload.bin".into(),
            size: 5,
            sha256: Some(hash),
        };
        assert!(verify_downloaded_file(&file, &asset).is_ok());
        let bad = UpdateAsset {
            sha256: Some("0".repeat(64)),
            ..asset
        };
        assert!(verify_downloaded_file(&file, &bad).is_err());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn runtime_restores_downloaded_update_and_pending_notes() {
        let conn = crate::storage::db::open_in_memory().unwrap();
        let current = env!("CARGO_PKG_VERSION");
        let dir =
            std::env::temp_dir().join(format!("lumo-update-restore-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        let file = dir.join("Lumo_9.9.9_x64-setup.exe");
        fs::write(&file, b"payload").unwrap();
        let release = UpdateRelease {
            version: "9.9.9".into(),
            tag_name: "v9.9.9".into(),
            html_url: "https://example.com/releases/v9.9.9".into(),
            notes: "notes".into(),
            published_at: None,
            prerelease: false,
            asset: Some(UpdateAsset {
                name: "Lumo_9.9.9_x64-setup.exe".into(),
                url: "https://example.com/Lumo_9.9.9_x64-setup.exe".into(),
                size: 7,
                sha256: None,
            }),
        };
        settings_repo::set(
            &conn,
            KEY_CACHED_RELEASE,
            &serde_json::to_string(&release).unwrap(),
        )
        .unwrap();
        settings_repo::set(&conn, KEY_DOWNLOADED_VERSION, "9.9.9").unwrap();
        settings_repo::set(&conn, KEY_DOWNLOADED_PATH, &file.display().to_string()).unwrap();
        settings_repo::set(&conn, KEY_PENDING_RELEASE_NOTES, current).unwrap();
        settings_repo::set(&conn, KEY_LAST_CHECKED_AT, "1766469600000").unwrap();

        let runtime = load_runtime(&conn).unwrap();
        let state = runtime.with_state();
        assert_eq!(state.status, "downloaded");
        assert!(state.can_install);
        assert_eq!(state.downloaded_bytes, 7);
        assert_eq!(state.latest.as_ref().unwrap().version, "9.9.9");
        assert!(state.pending_release_notes);
        assert_eq!(state.last_check_source.as_deref(), Some("GitHub"));
        drop(state);

        settings_repo::set(
            &conn,
            crate::settings::service::KEY_UPDATE_CHANNEL,
            "stable",
        )
        .unwrap();
        settings_repo::set(
            &conn,
            KEY_CACHED_RELEASE,
            &serde_json::to_string(&UpdateRelease {
                prerelease: true,
                version: "9.9.10-beta.1".into(),
                ..release
            })
            .unwrap(),
        )
        .unwrap();
        let runtime = load_runtime(&conn).unwrap();
        let state = runtime.with_state();
        assert_eq!(state.status, "idle");
        assert!(state.latest.is_none());
        drop(state);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn runtime_restores_channel_and_download_state() {
        let conn = crate::storage::db::open_in_memory().unwrap();
        let runtime = load_runtime(&conn).unwrap();
        let state = runtime.with_state();
        assert_eq!(state.status, "idle");
        assert_eq!(state.current_version, env!("CARGO_PKG_VERSION"));
        assert!(!state.pending_release_notes);
    }
}
