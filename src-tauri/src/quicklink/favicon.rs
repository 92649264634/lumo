use std::collections::{BTreeMap, HashSet};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use base64::Engine as _;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};

use crate::error::AppError;
use crate::storage::db::Db;
use crate::storage::favicons_repo::{self, CachedFavicon};

pub const EVENT_UPDATED: &str = "favicons://updated";

const SUCCESS_TTL_MS: i64 = 30 * 24 * 60 * 60 * 1000;
const FAILURE_TTL_MS: i64 = 30 * 60 * 1000;
const MAX_FETCH_BYTES: u64 = 512 * 1024;
const MAX_FETCH_BYTES_ARG: &str = "524288";
const USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36 Lumo/0.1";

#[derive(Clone, Default)]
pub struct FaviconRuntime {
    in_flight: Arc<Mutex<HashSet<String>>>,
    local_checked: Arc<Mutex<HashSet<String>>>,
}

impl FaviconRuntime {
    pub fn take_new_targets(&self, targets: &[String]) -> Vec<String> {
        let Ok(mut guard) = self.local_checked.lock() else {
            return Vec::new();
        };
        targets
            .iter()
            .filter(|target| guard.insert((*target).clone()))
            .cloned()
            .collect()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct FaviconEntry {
    pub target: String,
    pub data_url: String,
}

pub struct FaviconLookup {
    pub entries: Vec<FaviconEntry>,
    pub to_fetch: Vec<String>,
}

pub fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn is_fresh(row: &CachedFavicon, now: i64, ttl_ms: i64) -> bool {
    now >= row.fetched_at && now - row.fetched_at < ttl_ms
}

/// 从 Quicklink 目标中提取站点源（scheme + authority），用于图标缓存键与抓取基址。
pub fn origin_for_target(target: &str) -> Option<String> {
    let target = target.trim();
    let (scheme, rest) = target.split_once("://")?;
    let scheme = scheme.to_ascii_lowercase();
    if scheme != "http" && scheme != "https" {
        return None;
    }
    let authority = rest.split(['/', '?', '#']).next()?.trim();
    let authority = authority.rsplit('@').next()?.trim();
    if authority.is_empty()
        || authority.contains('{')
        || authority.contains('}')
        || authority.chars().any(char::is_whitespace)
    {
        return None;
    }
    Some(format!("{scheme}://{}", authority.to_ascii_lowercase()))
}

/// 查询缓存：有可用图标时立即返回（过期成功项仍返回并后台刷新）；缺失或过期失败项排队抓取。
pub fn lookup_cached(
    conn: &Connection,
    targets: &[String],
    now: i64,
) -> Result<FaviconLookup, AppError> {
    let mut grouped: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for target in targets {
        let trimmed = target.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Some(origin) = origin_for_target(trimmed) else {
            continue;
        };
        let bucket = grouped.entry(origin).or_default();
        if !bucket.iter().any(|existing| existing == trimmed) {
            bucket.push(trimmed.to_string());
        }
    }

    let mut entries = Vec::new();
    let mut to_fetch = Vec::new();
    for (origin, origin_targets) in grouped {
        let cached = favicons_repo::get(conn, &origin)?;
        let schedule = match cached {
            Some(row) if row.ok => match (row.mime.as_deref(), row.data.as_deref()) {
                (Some(mime), Some(data)) => {
                    let data_url = format!(
                        "data:{mime};base64,{}",
                        base64::engine::general_purpose::STANDARD.encode(data)
                    );
                    for target in origin_targets {
                        entries.push(FaviconEntry {
                            target,
                            data_url: data_url.clone(),
                        });
                    }
                    !is_fresh(&row, now, SUCCESS_TTL_MS)
                }
                _ => true,
            },
            Some(row) => !is_fresh(&row, now, FAILURE_TTL_MS),
            None => true,
        };
        if schedule {
            to_fetch.push(origin);
        }
    }
    Ok(FaviconLookup { entries, to_fetch })
}

/// 在后台抓取图标（每个站点源同一时间只跑一个任务），完成后写入缓存并广播刷新事件。
pub fn schedule_fetch(app: &AppHandle, runtime: &FaviconRuntime, origin: String) {
    {
        let Ok(mut guard) = runtime.in_flight.lock() else {
            log::warn!("favicon fetch skipped: runtime lock unavailable for {origin}");
            return;
        };
        if !guard.insert(origin.clone()) {
            return;
        }
    }
    let app = app.clone();
    let runtime = runtime.clone();
    log::info!("favicon fetch start: {origin}");
    std::thread::spawn(move || {
        let fetched = fetch_icon(&origin);
        let now = now_ms();
        match &fetched {
            Some((mime, data)) => {
                log::info!("favicon fetched: {origin} ({mime}, {} bytes)", data.len())
            }
            None => log::warn!("favicon fetch failed: {origin} (no usable icon)"),
        }
        let db = app.state::<Db>();
        match db.lock() {
            Ok(conn) => {
                let saved = match fetched {
                    Some((mime, data)) => {
                        favicons_repo::put(&conn, &origin, true, Some(&mime), Some(&data), now)
                    }
                    None => match favicons_repo::get(&conn, &origin) {
                        Ok(Some(row)) if row.ok && row.data.is_some() => {
                            log::info!("favicon refresh failed for {origin}; keeping cached icon");
                            favicons_repo::put(
                                &conn,
                                &origin,
                                true,
                                row.mime.as_deref(),
                                row.data.as_deref(),
                                now,
                            )
                        }
                        _ => favicons_repo::put(&conn, &origin, false, None, None, now),
                    },
                };
                if let Err(err) = saved {
                    log::warn!("favicon cache write failed for {origin}: {err}");
                }
            }
            Err(err) => log::warn!("favicon cache lock failed for {origin}: {err}"),
        }
        if let Ok(mut guard) = runtime.in_flight.lock() {
            guard.remove(&origin);
        }
        let _ = app.emit(EVENT_UPDATED, origin);
    });
}

#[derive(Debug)]
struct CurlError {
    status: Option<i32>,
    stderr: String,
    message: String,
}

fn is_tls_failure(err: &CurlError) -> bool {
    if matches!(err.status, Some(35 | 51 | 58 | 60 | 77)) {
        return true;
    }
    let stderr = err.stderr.to_ascii_lowercase();
    stderr.contains("certificate")
        || stderr.contains("schannel")
        || stderr.contains("sec_e_")
        || stderr.contains("self-signed")
        || stderr.contains("unable to get local issuer")
}

fn run_curl(url: &str, accept: Option<&str>, insecure: bool) -> Result<Vec<u8>, CurlError> {
    let mut command = Command::new("curl");
    command.args([
        "-fsSL",
        "--compressed",
        "--connect-timeout",
        "3",
        "--max-time",
        "6",
        "--max-filesize",
        MAX_FETCH_BYTES_ARG,
        "-A",
        USER_AGENT,
    ]);
    if insecure {
        command.arg("-k");
    }
    if let Some(accept) = accept {
        command.args(["-H", &format!("Accept: {accept}")]);
    }
    command.arg(url);
    command.stdin(Stdio::null());
    command.stderr(Stdio::piped());
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let output = command.output().map_err(|e| CurlError {
        status: None,
        stderr: String::new(),
        message: format!("spawn failed: {e}"),
    })?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(CurlError {
            status: output.status.code(),
            message: if stderr.is_empty() {
                format!("curl failed: {}", output.status)
            } else {
                stderr.clone()
            },
            stderr,
        });
    }
    if output.stdout.is_empty() || output.stdout.len() as u64 > MAX_FETCH_BYTES {
        return Err(CurlError {
            status: None,
            stderr: String::new(),
            message: "empty or oversized response".into(),
        });
    }
    Ok(output.stdout)
}

fn curl_bytes(url: &str, accept: Option<&str>) -> Option<Vec<u8>> {
    match run_curl(url, accept, false) {
        Ok(bytes) => Some(bytes),
        Err(err) if url.starts_with("https://") && is_tls_failure(&err) => {
            log::warn!(
                "favicon request TLS verification failed for {url}; retrying with -k: {}",
                err.message
            );
            match run_curl(url, accept, true) {
                Ok(bytes) => Some(bytes),
                Err(retry_err) => {
                    log::warn!(
                        "favicon request retry with -k failed for {url}: {}",
                        retry_err.message
                    );
                    None
                }
            }
        }
        Err(err) => {
            log::warn!("favicon request failed for {url}: {}", err.message);
            None
        }
    }
}

fn decode_data_uri_icon(raw: &str) -> Option<(String, Vec<u8>)> {
    let raw = raw.trim();
    if !raw.to_ascii_lowercase().starts_with("data:") {
        return None;
    }
    let (meta, payload) = raw[5..].split_once(',')?;
    let mut meta_parts = meta.split(';');
    let declared_mime = meta_parts.next()?.trim().to_ascii_lowercase();
    if !declared_mime.starts_with("image/") {
        return None;
    }
    if !meta_parts.any(|part| part.trim().eq_ignore_ascii_case("base64")) {
        return None;
    }
    let encoded_len = payload.trim().len();
    let max_encoded = (MAX_FETCH_BYTES as usize).div_ceil(3) * 4 + 16;
    if encoded_len == 0 || encoded_len > max_encoded {
        return None;
    }
    let compact: String = payload
        .chars()
        .filter(|ch| !ch.is_ascii_whitespace())
        .collect();
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(compact.as_bytes())
        .ok()?;
    if bytes.is_empty() || bytes.len() as u64 > MAX_FETCH_BYTES {
        return None;
    }
    let mime = sniff_icon_mime(&bytes)?;
    Some((mime.to_string(), bytes))
}

fn short_log_value(value: &str, max_chars: usize) -> String {
    if value.chars().count() <= max_chars {
        return value.to_string();
    }
    let mut out: String = value.chars().take(max_chars).collect();
    out.push('…');
    out
}

fn fetch_icon(origin: &str) -> Option<(String, Vec<u8>)> {
    let mut tried: HashSet<String> = HashSet::new();
    let mut script_href = None;
    if let Some(html_bytes) = curl_bytes(
        &format!("{origin}/"),
        Some("text/html,application/xhtml+xml"),
    ) {
        let html = String::from_utf8_lossy(&html_bytes);
        log::info!("favicon html loaded: {origin} ({} bytes)", html_bytes.len());
        if let Some(href) = discover_icon_href(&html) {
            if href.trim().to_ascii_lowercase().starts_with("data:") {
                log::info!("favicon html icon: {origin} -> inline data URI");
                if let Some(found) = decode_data_uri_icon(&href) {
                    return Some(found);
                }
                log::warn!("favicon inline data URI is invalid: {origin}");
            } else {
                log::info!(
                    "favicon html icon: {origin} -> {}",
                    short_log_value(&href, 160)
                );
                if let Some(icon_url) = resolve_icon_url(origin, &href) {
                    tried.insert(icon_url.clone());
                    if let Some(found) = download_icon(&icon_url) {
                        return Some(found);
                    }
                }
            }
        } else {
            log::info!("favicon html has no static icon link: {origin}");
        }
        script_href = discover_script_icon_href(&html);
        if let Some(href) = &script_href {
            log::info!(
                "favicon script icon: {origin} -> {}",
                short_log_value(href, 160)
            );
        }
    }
    let fallback = format!("{origin}/favicon.ico");
    if tried.insert(fallback.clone()) {
        if let Some(found) = download_icon(&fallback) {
            return Some(found);
        }
    }
    if let Some(href) = script_href {
        if let Some(icon_url) = resolve_icon_url(origin, &href) {
            if tried.insert(icon_url.clone()) {
                if let Some(found) = download_icon(&icon_url) {
                    return Some(found);
                }
            }
        }
    }
    None
}

fn download_icon(url: &str) -> Option<(String, Vec<u8>)> {
    let bytes = curl_bytes(url, Some("image/*,*/*;q=0.8"))?;
    let Some(mime) = sniff_icon_mime(&bytes) else {
        log::warn!(
            "favicon payload is not a supported image: {url} ({} bytes)",
            bytes.len()
        );
        return None;
    };
    log::info!(
        "favicon downloaded: {} ({mime}, {} bytes)",
        short_log_value(url, 160),
        bytes.len()
    );
    Some((mime.to_string(), bytes))
}

fn decode_entities(value: &str) -> String {
    value
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

fn find_attr(tag: &str, name: &str) -> Option<String> {
    let lower = tag.to_ascii_lowercase();
    let bytes = tag.as_bytes();
    let mut search = 0usize;
    while let Some(pos) = lower[search..].find(name) {
        let p = search + pos;
        let prev_ok = p == 0 || bytes[p - 1].is_ascii_whitespace();
        let mut q = p + name.len();
        while q < bytes.len() && bytes[q].is_ascii_whitespace() {
            q += 1;
        }
        if !prev_ok || q >= bytes.len() || bytes[q] != b'=' {
            search = p + name.len();
            continue;
        }
        q += 1;
        while q < bytes.len() && bytes[q].is_ascii_whitespace() {
            q += 1;
        }
        if q >= bytes.len() {
            return None;
        }
        let quote = bytes[q];
        if quote == b'"' || quote == b'\'' {
            let rest = &tag[q + 1..];
            let end = rest.find(quote as char)?;
            return Some(decode_entities(&rest[..end]));
        }
        let rest = &tag[q..];
        let end = rest
            .find(|c: char| c.is_ascii_whitespace() || c == '/')
            .unwrap_or(rest.len());
        return Some(decode_entities(&rest[..end]));
    }
    None
}

fn discover_icon_href(html: &str) -> Option<String> {
    let lower = html.to_ascii_lowercase();
    let mut best: Option<(u8, String)> = None;
    let mut cursor = 0usize;
    while let Some(rel_pos) = lower[cursor..].find("<link") {
        let start = cursor + rel_pos;
        let after = start + 5;
        if after < lower.len() {
            let next = lower.as_bytes()[after];
            if !(next.is_ascii_whitespace() || next == b'/' || next == b'>') {
                cursor = after;
                continue;
            }
        } else {
            break;
        }
        let Some(tag_rel_end) = lower[start..].find('>') else {
            break;
        };
        let end = start + tag_rel_end + 1;
        let tag = &html[start..end];
        cursor = end;

        let Some(rel) = find_attr(tag, "rel") else {
            continue;
        };
        let rel_lower = rel.to_ascii_lowercase();
        let tokens: Vec<&str> = rel_lower.split_whitespace().collect();
        let priority = if tokens
            .iter()
            .any(|token| token.starts_with("apple-touch-icon"))
        {
            2
        } else if tokens.contains(&"icon") {
            1
        } else {
            continue;
        };
        let Some(href) = find_attr(tag, "href") else {
            continue;
        };
        let href = href.trim().to_string();
        if href.is_empty() {
            continue;
        }
        if best
            .as_ref()
            .map(|(best_priority, _)| priority < *best_priority)
            .unwrap_or(true)
        {
            best = Some((priority, href));
            if priority == 1 {
                break;
            }
        }
    }
    best.map(|(_, href)| href)
}

fn is_ident_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'$'
}

fn is_icon_rel_value(value: &str) -> bool {
    value
        .to_ascii_lowercase()
        .split_whitespace()
        .any(|token| token == "icon" || token == "apple-touch-icon")
}

fn looks_like_icon_href(value: &str) -> bool {
    let value = value.trim();
    if value.is_empty()
        || value.len() > 2048
        || value
            .chars()
            .any(|ch| ch.is_whitespace() || ch.is_control())
    {
        return false;
    }
    let lower = value.to_ascii_lowercase();
    lower.starts_with('/')
        || lower.starts_with("./")
        || lower.starts_with("../")
        || lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("//")
}

fn quoted_href_after(script: &str, start: usize, max_bytes: usize) -> Option<String> {
    let bytes = script.as_bytes();
    let limit = start.saturating_add(max_bytes).min(bytes.len());
    let mut cursor = start.min(bytes.len());
    while cursor < limit {
        let byte = bytes[cursor];
        if byte == b'"' || byte == b'\'' {
            let value_start = cursor + 1;
            let end_rel = script.get(value_start..)?.find(byte as char)?;
            let value_end = value_start + end_rel;
            let value = &script[value_start..value_end];
            if looks_like_icon_href(value) {
                return Some(value.trim().to_string());
            }
            cursor = value_end + 1;
            continue;
        }
        cursor += 1;
    }
    None
}

fn quoted_href_before(script: &str, end: usize, max_bytes: usize) -> Option<String> {
    let mut start = end.saturating_sub(max_bytes);
    while start > 0 && !script.is_char_boundary(start) {
        start -= 1;
    }
    let end = end.min(script.len());
    if start >= end {
        return None;
    }
    let segment = &script[start..end];
    let bytes = segment.as_bytes();
    let mut cursor = 0usize;
    let mut last = None;
    while cursor < bytes.len() {
        let byte = bytes[cursor];
        if byte == b'"' || byte == b'\'' {
            let value_start = cursor + 1;
            let Some(end_rel) = segment
                .get(value_start..)
                .and_then(|rest| rest.find(byte as char))
            else {
                break;
            };
            let value_end = value_start + end_rel;
            let value = &segment[value_start..value_end];
            if looks_like_icon_href(value) {
                last = Some(value.trim().to_string());
            }
            cursor = value_end + 1;
            continue;
        }
        cursor += 1;
    }
    last
}

fn discover_icon_href_in_script(script: &str) -> Option<String> {
    let lower = script.to_ascii_lowercase();
    let bytes = script.as_bytes();
    let len = bytes.len();
    let mut cursor = 0usize;
    while let Some(rel_pos) = lower.get(cursor..)?.find("rel") {
        let pos = cursor + rel_pos;
        let prev_ok = pos == 0 || !is_ident_byte(bytes[pos - 1]);
        let mut q = pos + 3;
        while q < len && bytes[q].is_ascii_whitespace() {
            q += 1;
        }
        if prev_ok && q < len && (bytes[q] == b':' || bytes[q] == b'=') {
            q += 1;
            while q < len && bytes[q].is_ascii_whitespace() {
                q += 1;
            }
            if q < len && (bytes[q] == b'"' || bytes[q] == b'\'') {
                let quote = bytes[q];
                let value_start = q + 1;
                if let Some(end_rel) = script
                    .get(value_start..)
                    .and_then(|rest| rest.find(quote as char))
                {
                    let value_end = value_start + end_rel;
                    if is_icon_rel_value(&script[value_start..value_end]) {
                        if let Some(href) = quoted_href_after(script, value_end + 1, 180) {
                            return Some(href);
                        }
                        if let Some(href) = quoted_href_before(script, pos, 260) {
                            return Some(href);
                        }
                    }
                }
            }
        }
        cursor = pos + 3;
    }
    None
}

/// 识别由内联脚本动态插入的 favicon（如 SPA 的 loadResource("/api/.../favicon", "link", {rel:"icon"})）。
fn discover_script_icon_href(html: &str) -> Option<String> {
    let lower = html.to_ascii_lowercase();
    let bytes = lower.as_bytes();
    let mut cursor = 0usize;
    while let Some(rel_pos) = lower.get(cursor..)?.find("<script") {
        let start = cursor + rel_pos;
        let after = start + 7;
        if after >= bytes.len() {
            break;
        }
        let next = bytes[after];
        if !(next.is_ascii_whitespace() || next == b'>') {
            cursor = after;
            continue;
        }
        let Some(open_end_rel) = lower.get(start..)?.find('>') else {
            break;
        };
        let content_start = start + open_end_rel + 1;
        let Some(close_rel) = lower.get(content_start..)?.find("</script") else {
            break;
        };
        let content_end = content_start + close_rel;
        if let Some(href) = discover_icon_href_in_script(&html[content_start..content_end]) {
            return Some(href);
        }
        cursor = content_end + 1;
    }
    None
}

fn resolve_icon_url(origin: &str, href: &str) -> Option<String> {
    let href = href.trim();
    if href.is_empty() {
        return None;
    }
    let lower = href.to_ascii_lowercase();
    if lower.starts_with("data:") {
        return None;
    }
    let url = if lower.starts_with("http://") || lower.starts_with("https://") {
        href.to_string()
    } else if let Some(rest) = href.strip_prefix("//") {
        let scheme = origin.split("://").next()?;
        format!("{scheme}://{rest}")
    } else if href.starts_with('/') {
        format!("{origin}{href}")
    } else {
        format!("{origin}/{href}")
    };
    if url.starts_with("http://") || url.starts_with("https://") {
        Some(url)
    } else {
        None
    }
}

pub(crate) fn sniff_icon_mime(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Some("image/png");
    }
    if bytes.starts_with(&[0, 0, 1, 0]) || bytes.starts_with(&[0, 0, 2, 0]) {
        return Some("image/x-icon");
    }
    if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
        return Some("image/jpeg");
    }
    if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        return Some("image/gif");
    }
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Some("image/webp");
    }
    if bytes.starts_with(b"BM") {
        return Some("image/bmp");
    }
    let head = String::from_utf8_lossy(&bytes[..bytes.len().min(2048)]);
    let trimmed = head.trim_start_matches('\u{feff}').trim_start();
    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("<svg") || (lower.starts_with("<?xml") && lower.contains("<svg")) {
        return Some("image/svg+xml");
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn origin_for_target_extracts_http_origin() {
        assert_eq!(
            origin_for_target("https://GitHub.com/search?q={query}"),
            Some("https://github.com".into())
        );
        assert_eq!(
            origin_for_target("http://jenkins.mxbc-code.com:8080/job/build"),
            Some("http://jenkins.mxbc-code.com:8080".into())
        );
        assert_eq!(
            origin_for_target("https://user:pass@Example.com/path#frag"),
            Some("https://example.com".into())
        );
        assert_eq!(origin_for_target("https://{query}.example.com/"), None);
        assert_eq!(origin_for_target("mailto:someone@example.com"), None);
        assert_eq!(origin_for_target("file:///tmp/demo"), None);
    }

    #[test]
    fn discovers_and_resolves_icon_links() {
        let html = r#"<html><head><link rel="stylesheet" href="/app.css"><link rel="apple-touch-icon" href="/apple.png"><link rel="shortcut icon" href="/static/fav.png?v=2&amp;x=1"></head></html>"#;
        assert_eq!(
            discover_icon_href(html).as_deref(),
            Some("/static/fav.png?v=2&x=1")
        );
        assert_eq!(
            resolve_icon_url("https://example.com", "/static/fav.png").as_deref(),
            Some("https://example.com/static/fav.png")
        );
        assert_eq!(
            resolve_icon_url("https://example.com", "icons/fav.ico").as_deref(),
            Some("https://example.com/icons/fav.ico")
        );
        assert_eq!(
            resolve_icon_url("https://example.com", "//cdn.example.com/fav.ico").as_deref(),
            Some("https://cdn.example.com/fav.ico")
        );
        assert_eq!(
            resolve_icon_url("https://example.com", "data:image/png;base64,xx"),
            None
        );
    }

    #[test]
    fn prefers_plain_icon_over_apple_touch_icon() {
        let html =
            r#"<link rel="apple-touch-icon" href="/apple.png"><link rel="icon" href='/fav.svg'>"#;
        assert_eq!(discover_icon_href(html).as_deref(), Some("/fav.svg"));
        let fallback = r#"<link rel="apple-touch-icon" href="/apple.png">"#;
        assert_eq!(discover_icon_href(fallback).as_deref(), Some("/apple.png"));
        let none =
            r#"<link rel="stylesheet" href="/a.css"><link rel="mask-icon" href="/mask.svg">"#;
        assert_eq!(discover_icon_href(none), None);
    }

    #[test]
    fn sniffs_supported_icon_formats() {
        assert_eq!(sniff_icon_mime(b"\x89PNG\r\n\x1a\nrest"), Some("image/png"));
        assert_eq!(sniff_icon_mime(&[0, 0, 1, 0, 1, 0]), Some("image/x-icon"));
        assert_eq!(
            sniff_icon_mime(b"<svg xmlns='http://www.w3.org/2000/svg'></svg>"),
            Some("image/svg+xml")
        );
        assert_eq!(
            sniff_icon_mime(b"<?xml version='1.0'?><svg></svg>"),
            Some("image/svg+xml")
        );
        assert_eq!(sniff_icon_mime(b"<!doctype html><html>"), None);
        assert_eq!(sniff_icon_mime(b""), None);
    }

    #[test]
    fn detects_tls_failures_for_insecure_retry() {
        let cert = CurlError {
            status: Some(60),
            stderr: String::new(),
            message: String::new(),
        };
        assert!(is_tls_failure(&cert));
        let schannel = CurlError {
            status: None,
            stderr: "schannel: SEC_E_UNTRUSTED_ROOT".into(),
            message: String::new(),
        };
        assert!(is_tls_failure(&schannel));
        let http_error = CurlError {
            status: Some(22),
            stderr: "404".into(),
            message: String::new(),
        };
        assert!(!is_tls_failure(&http_error));
        let dns_error = CurlError {
            status: Some(6),
            stderr: "Could not resolve host".into(),
            message: String::new(),
        };
        assert!(!is_tls_failure(&dns_error));
    }

    #[test]
    fn decodes_inline_data_uri_icons() {
        let (mime, bytes) = decode_data_uri_icon("data:image/png;base64,iVBORw0KGgo=").unwrap();
        assert_eq!(mime, "image/png");
        assert_eq!(bytes, b"\x89PNG\r\n\x1a\n");
        assert!(decode_data_uri_icon("data:text/html;base64,PGh0bWw+").is_none());
        assert!(decode_data_uri_icon("data:image/png,raw").is_none());
        assert!(decode_data_uri_icon("data:image/png;base64,@@@").is_none());
        let html = r#"<link rel="shortcut icon" href="data:image/png;base64,iVBORw0KGgo=">"#;
        assert_eq!(
            discover_icon_href(html).as_deref(),
            Some("data:image/png;base64,iVBORw0KGgo=")
        );
    }

    #[test]
    fn discovers_script_injected_icon_links() {
        let hia = r#"<html><head><script>window.__HIA_CONFIG__.loadResource=function(){};</script><script>window.__HIA_CONFIG__.loadResource("/api/setting/picture/favicon","link",{rel:"icon"})</script></head></html>"#;
        assert_eq!(
            discover_script_icon_href(hia).as_deref(),
            Some("/api/setting/picture/favicon")
        );

        let after = r#"<script>const link=document.createElement("link");link.rel="icon";link.href="/assets/app.png";</script>"#;
        assert_eq!(
            discover_script_icon_href(after).as_deref(),
            Some("/assets/app.png")
        );

        let no_icon = r#"<script>fetch("/api/data");el.rel="stylesheet";</script>"#;
        assert_eq!(discover_script_icon_href(no_icon), None);

        let with_link = r#"<link rel="icon" href="/static/fav.png">"#;
        assert_eq!(discover_script_icon_href(with_link), None);
    }

    #[test]
    fn lookup_uses_fresh_cache_and_marks_stale_and_misses() {
        let conn = Connection::open_in_memory().unwrap();
        crate::storage::migrations::run(&conn).unwrap();
        let now = 1_000_000_000i64;
        let day_ms = 24 * 60 * 60 * 1000i64;
        favicons_repo::put(
            &conn,
            "https://cached.test",
            true,
            Some("image/png"),
            Some(b"\x89PNG\r\n\x1a\nx"),
            now,
        )
        .unwrap();
        favicons_repo::put(
            &conn,
            "https://stale.test",
            true,
            Some("image/png"),
            Some(b"\x89PNG\r\n\x1a\nx"),
            now - 40 * day_ms,
        )
        .unwrap();
        favicons_repo::put(&conn, "https://failed.test", false, None, None, now).unwrap();

        let targets = vec![
            "https://cached.test/search?q={query}".to_string(),
            "https://cached.test/".to_string(),
            "https://stale.test/".to_string(),
            "https://failed.test/".to_string(),
            "https://missing.test/path".to_string(),
            "mailto:someone@example.com".to_string(),
        ];
        let lookup = lookup_cached(&conn, &targets, now).unwrap();
        assert_eq!(lookup.entries.len(), 3);
        assert!(lookup
            .entries
            .iter()
            .all(|entry| entry.data_url.starts_with("data:image/png;base64,")));
        assert_eq!(
            lookup.to_fetch,
            vec![
                "https://missing.test".to_string(),
                "https://stale.test".to_string()
            ]
        );
    }
}
