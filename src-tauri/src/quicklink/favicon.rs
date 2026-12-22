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
                    let data_url =
                        format!("data:{mime};base64,{}", base64::engine::general_purpose::STANDARD.encode(data));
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
            return;
        };
        if !guard.insert(origin.clone()) {
            return;
        }
    }
    let app = app.clone();
    let runtime = runtime.clone();
    std::thread::spawn(move || {
        let fetched = fetch_icon(&origin);
        let now = now_ms();
        let db = app.state::<Db>();
        if let Ok(conn) = db.lock() {
            let saved = match fetched {
                Some((mime, data)) => {
                    favicons_repo::put(&conn, &origin, true, Some(&mime), Some(&data), now)
                }
                None => match favicons_repo::get(&conn, &origin) {
                    Ok(Some(row)) if row.ok && row.data.is_some() => favicons_repo::put(
                        &conn,
                        &origin,
                        true,
                        row.mime.as_deref(),
                        row.data.as_deref(),
                        now,
                    ),
                    _ => favicons_repo::put(&conn, &origin, false, None, None, now),
                },
            };
            if let Err(err) = saved {
                log::warn!("favicon cache write failed for {origin}: {err}");
            }
        }
        if let Ok(mut guard) = runtime.in_flight.lock() {
            guard.remove(&origin);
        }
        let _ = app.emit(EVENT_UPDATED, origin);
    });
}

fn curl_bytes(url: &str, accept: Option<&str>) -> Option<Vec<u8>> {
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
    if let Some(accept) = accept {
        command.args(["-H", &format!("Accept: {accept}")]);
    }
    command.arg(url);
    command.stdin(Stdio::null());
    command.stderr(Stdio::null());
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let output = command.output().ok()?;
    if !output.status.success() {
        return None;
    }
    if output.stdout.is_empty() || output.stdout.len() as u64 > MAX_FETCH_BYTES {
        return None;
    }
    Some(output.stdout)
}

fn fetch_icon(origin: &str) -> Option<(String, Vec<u8>)> {
    let mut tried: HashSet<String> = HashSet::new();
    if let Some(html_bytes) = curl_bytes(
        &format!("{origin}/"),
        Some("text/html,application/xhtml+xml"),
    ) {
        let html = String::from_utf8_lossy(&html_bytes);
        if let Some(href) = discover_icon_href(&html) {
            if let Some(icon_url) = resolve_icon_url(origin, &href) {
                tried.insert(icon_url.clone());
                if let Some(found) = download_icon(&icon_url) {
                    return Some(found);
                }
            }
        }
    }
    let fallback = format!("{origin}/favicon.ico");
    if tried.insert(fallback.clone()) {
        if let Some(found) = download_icon(&fallback) {
            return Some(found);
        }
    }
    None
}

fn download_icon(url: &str) -> Option<(String, Vec<u8>)> {
    let bytes = curl_bytes(url, Some("image/*,*/*;q=0.8"))?;
    let mime = sniff_icon_mime(&bytes)?;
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
        if href.is_empty() || href.to_ascii_lowercase().starts_with("data:") {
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

fn sniff_icon_mime(bytes: &[u8]) -> Option<&'static str> {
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
        let html = r#"<link rel="apple-touch-icon" href="/apple.png"><link rel="icon" href='/fav.svg'>"#;
        assert_eq!(discover_icon_href(html).as_deref(), Some("/fav.svg"));
        let fallback = r#"<link rel="apple-touch-icon" href="/apple.png">"#;
        assert_eq!(discover_icon_href(fallback).as_deref(), Some("/apple.png"));
        let none = r#"<link rel="stylesheet" href="/a.css"><link rel="mask-icon" href="/mask.svg">"#;
        assert_eq!(discover_icon_href(none), None);
    }

    #[test]
    fn sniffs_supported_icon_formats() {
        assert_eq!(
            sniff_icon_mime(b"\x89PNG\r\n\x1a\nrest"),
            Some("image/png")
        );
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
