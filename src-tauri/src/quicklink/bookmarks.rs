use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::Duration;

use rusqlite::{Connection, OpenFlags};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::AppError;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct BookmarkImportItem {
    pub id: String,
    pub title: String,
    pub url: String,
    pub folder_path: Vec<String>,
    pub exists: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct BookmarkImportPreview {
    pub bookmarks: Vec<BookmarkImportItem>,
    pub ignored: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct BookmarkImportInput {
    pub title: String,
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct BookmarkSource {
    pub browser: String,
    pub profile: String,
    pub path: String,
    pub count: usize,
}

fn decode_html(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(pos) = rest.find('&') {
        out.push_str(&rest[..pos]);
        let after = &rest[pos + 1..];
        let Some(semi) = after.find(';') else {
            out.push('&');
            rest = after;
            continue;
        };
        let entity = &after[..semi];
        let decoded = match entity {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            "nbsp" => Some(' '),
            _ if entity.starts_with("#x") || entity.starts_with("#X") => {
                u32::from_str_radix(&entity[2..], 16)
                    .ok()
                    .and_then(char::from_u32)
            }
            _ if entity.starts_with('#') => {
                entity[1..].parse::<u32>().ok().and_then(char::from_u32)
            }
            _ => None,
        };
        match decoded {
            Some(ch) => {
                out.push(ch);
                rest = &after[semi + 1..];
            }
            None => {
                out.push('&');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

fn collapse_ws(input: &str) -> String {
    input.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn strip_tags(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut in_tag = false;
    for ch in raw.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    out
}

fn find_tag_end(html: &str, start: usize) -> Option<usize> {
    let bytes = html.as_bytes();
    let mut quote: Option<u8> = None;
    let mut i = start + 1;
    while i < bytes.len() {
        let b = bytes[i];
        match quote {
            Some(q) if b == q => quote = None,
            Some(_) => {}
            None if b == b'"' || b == b'\'' => quote = Some(b),
            None if b == b'>' => return Some(i),
            None => {}
        }
        i += 1;
    }
    None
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
            return Some(decode_html(&rest[..end]));
        }
        let rest = &tag[q..];
        let end = rest
            .find(|c: char| c.is_ascii_whitespace())
            .unwrap_or(rest.len());
        return Some(decode_html(&rest[..end]));
    }
    None
}

fn is_web_url(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    lower.starts_with("http://") || lower.starts_with("https://")
}

fn push_bookmark(
    items: &mut Vec<BookmarkImportItem>,
    seen_urls: &mut HashSet<String>,
    ignored: &mut usize,
    title: &str,
    url: &str,
    folder_path: &[String],
) {
    let url = url.trim();
    if url.is_empty() || !is_web_url(url) {
        *ignored += 1;
        return;
    }
    if !seen_urls.insert(url.to_string()) {
        *ignored += 1;
        return;
    }
    let title = title.trim();
    items.push(BookmarkImportItem {
        id: format!("bookmark-{}", items.len()),
        title: if title.is_empty() {
            url.to_string()
        } else {
            title.to_string()
        },
        url: url.to_string(),
        folder_path: folder_path.to_vec(),
        exists: false,
    });
}

pub fn parse_bookmarks_content(content: &str) -> Result<BookmarkImportPreview, AppError> {
    let trimmed = content
        .strip_prefix('\u{feff}')
        .unwrap_or(content)
        .trim_start();
    if trimmed.starts_with('{') {
        parse_chromium_bookmarks_json(content)
    } else {
        Ok(parse_bookmarks_html(content))
    }
}

fn collect_chromium_node(
    node: &Value,
    folder_path: &mut Vec<String>,
    items: &mut Vec<BookmarkImportItem>,
    ignored: &mut usize,
    seen_urls: &mut HashSet<String>,
) {
    match node.get("type").and_then(Value::as_str) {
        Some("url") => {
            let url = node.get("url").and_then(Value::as_str).unwrap_or("");
            let name = node.get("name").and_then(Value::as_str).unwrap_or("");
            push_bookmark(items, seen_urls, ignored, name, url, folder_path);
        }
        Some("folder") => {
            let name = node
                .get("name")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .unwrap_or("未命名文件夹");
            folder_path.push(name.to_string());
            if let Some(children) = node.get("children").and_then(Value::as_array) {
                for child in children {
                    collect_chromium_node(child, folder_path, items, ignored, seen_urls);
                }
            }
            folder_path.pop();
        }
        _ => {}
    }
}

pub fn parse_chromium_bookmarks_json(content: &str) -> Result<BookmarkImportPreview, AppError> {
    let content = content.strip_prefix('\u{feff}').unwrap_or(content);
    let value: Value = serde_json::from_str(content)
        .map_err(|e| AppError::Validation(format!("收藏夹文件不是合法的 JSON：{e}")))?;
    let roots = value
        .get("roots")
        .and_then(Value::as_object)
        .ok_or_else(|| AppError::Validation("收藏夹 JSON 缺少 roots 字段".into()))?;
    let mut items = Vec::new();
    let mut ignored = 0usize;
    let mut seen_urls = HashSet::new();
    for root in roots.values() {
        let mut folder_path = Vec::new();
        collect_chromium_node(
            root,
            &mut folder_path,
            &mut items,
            &mut ignored,
            &mut seen_urls,
        );
    }
    Ok(BookmarkImportPreview {
        bookmarks: items,
        ignored,
    })
}

fn chromium_roots() -> Vec<(&'static str, PathBuf)> {
    let mut roots = Vec::new();
    #[cfg(target_os = "windows")]
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        let base = PathBuf::from(local);
        roots.push((
            "Google Chrome",
            base.join("Google").join("Chrome").join("User Data"),
        ));
        roots.push((
            "Microsoft Edge",
            base.join("Microsoft").join("Edge").join("User Data"),
        ));
        roots.push((
            "Brave",
            base.join("BraveSoftware")
                .join("Brave-Browser")
                .join("User Data"),
        ));
        roots.push(("Chromium", base.join("Chromium").join("User Data")));
    }
    #[cfg(target_os = "macos")]
    if let Some(home) = std::env::var_os("HOME") {
        let base = PathBuf::from(home)
            .join("Library")
            .join("Application Support");
        roots.push(("Google Chrome", base.join("Google").join("Chrome")));
        roots.push(("Microsoft Edge", base.join("Microsoft Edge")));
        roots.push(("Brave", base.join("BraveSoftware").join("Brave-Browser")));
        roots.push(("Chromium", base.join("Chromium")));
    }
    roots
}

fn profile_names(user_data: &Path) -> HashMap<String, String> {
    let mut names = HashMap::new();
    let Ok(text) = std::fs::read_to_string(user_data.join("Local State")) else {
        return names;
    };
    let Ok(value) = serde_json::from_str::<Value>(&text) else {
        return names;
    };
    let Some(cache) = value
        .pointer("/profile/info_cache")
        .and_then(Value::as_object)
    else {
        return names;
    };
    for (dir, info) in cache {
        if let Some(name) = info
            .get("name")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            names.insert(dir.clone(), name.to_string());
        }
    }
    names
}

fn collect_chromium_sources(browser: &str, user_data: &Path, sources: &mut Vec<BookmarkSource>) {
    if !user_data.is_dir() {
        return;
    }
    let names = profile_names(user_data);
    let Ok(entries) = std::fs::read_dir(user_data) else {
        return;
    };
    let mut profiles: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok().map(|item| item.path()))
        .filter(|path| path.is_dir() && path.join("Bookmarks").is_file())
        .collect();
    profiles.sort_by(|a, b| {
        let a_default = a.file_name().and_then(|name| name.to_str()) == Some("Default");
        let b_default = b.file_name().and_then(|name| name.to_str()) == Some("Default");
        b_default.cmp(&a_default).then_with(|| a.cmp(b))
    });
    for profile_dir in profiles {
        let dir_name = profile_dir
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("Default")
            .to_string();
        let path = profile_dir.join("Bookmarks");
        let Ok(content) = std::fs::read_to_string(&path) else {
            log::warn!("Chromium bookmarks unreadable: {browser} / {dir_name}");
            continue;
        };
        let Ok(preview) = parse_chromium_bookmarks_json(&content) else {
            log::warn!("Chromium bookmarks parse failed: {browser} / {dir_name}");
            continue;
        };
        if preview.bookmarks.is_empty() {
            continue;
        }
        let profile = names.get(&dir_name).cloned().unwrap_or(dir_name);
        sources.push(BookmarkSource {
            browser: browser.to_string(),
            profile,
            path: path.to_string_lossy().to_string(),
            count: preview.bookmarks.len(),
        });
    }
}

/// 扫描本机已安装的 Chromium 系浏览器（Chrome / Edge / Brave / Chromium）收藏夹配置。
pub fn discover_sources() -> Vec<BookmarkSource> {
    let mut sources = Vec::new();
    for (browser, user_data) in chromium_roots() {
        collect_chromium_sources(browser, &user_data, &mut sources);
    }
    if let Some(root) = firefox_root() {
        collect_firefox_sources(&root, &mut sources);
    }
    let summary = sources
        .iter()
        .map(|source| format!("{} / {} = {}", source.browser, source.profile, source.count))
        .collect::<Vec<_>>()
        .join("; ");
    log::info!(
        "bookmark sources discovered: {} source(s){}",
        sources.len(),
        if summary.is_empty() {
            String::new()
        } else {
            format!(" [{summary}]")
        }
    );
    sources
}

fn profile_file_label(path: &Path) -> String {
    let file = path
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("?");
    let dir = path
        .parent()
        .and_then(|value| value.file_name())
        .and_then(|value| value.to_str())
        .unwrap_or("");
    if dir.is_empty() {
        file.to_string()
    } else {
        format!("{dir}/{file}")
    }
}

struct ChromiumIconsDb {
    conn: Connection,
    temp_dir: Option<PathBuf>,
}

impl Drop for ChromiumIconsDb {
    fn drop(&mut self) {
        if let Some(dir) = &self.temp_dir {
            let _ = std::fs::remove_dir_all(dir);
        }
    }
}

fn chromium_icons_ready(conn: &Connection) -> bool {
    conn.query_row(
        "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name IN ('icon_mapping', 'favicon_bitmaps')",
        [],
        |row| row.get::<_, i64>(0),
    )
    .map(|count| count == 2)
    .unwrap_or(false)
}

fn open_chromium_icons_db(path: &Path) -> Option<ChromiumIconsDb> {
    if let Ok(conn) = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    ) {
        let _ = conn.busy_timeout(Duration::from_millis(300));
        if chromium_icons_ready(&conn) {
            return Some(ChromiumIconsDb {
                conn,
                temp_dir: None,
            });
        }
    }
    let temp_dir =
        std::env::temp_dir().join(format!("lumo-chromium-icons-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&temp_dir).ok()?;
    let copy = temp_dir.join("Favicons");
    if let Err(err) = std::fs::copy(path, &copy) {
        log::warn!(
            "Chromium favicons snapshot copy failed ({}): {err}",
            profile_file_label(path)
        );
        let _ = std::fs::remove_dir_all(&temp_dir);
        return None;
    }
    match Connection::open(&copy) {
        Ok(conn) if chromium_icons_ready(&conn) => Some(ChromiumIconsDb {
            conn,
            temp_dir: Some(temp_dir),
        }),
        _ => {
            log::warn!(
                "Chromium favicons db unreadable: {}",
                profile_file_label(path)
            );
            let _ = std::fs::remove_dir_all(&temp_dir);
            None
        }
    }
}

fn chromium_icon_for_page(conn: &Connection, url: &str) -> Option<Vec<u8>> {
    let mut stmt = conn
        .prepare(
            "SELECT b.image_data FROM icon_mapping m \
             JOIN favicon_bitmaps b ON b.icon_id = m.icon_id \
             WHERE m.page_url = ?1 AND b.image_data IS NOT NULL \
             ORDER BY CASE WHEN b.width BETWEEN 16 AND 64 THEN 0 ELSE 1 END, \
                      ABS(COALESCE(b.width, 0) - 32), -COALESCE(b.width, 0) \
             LIMIT 1",
        )
        .ok()?;
    stmt.query_row(rusqlite::params![url], |row| row.get::<_, Vec<u8>>(0))
        .ok()
}

fn chromium_icon_dbs_from_roots(roots: &[(&str, PathBuf)]) -> Vec<ChromiumIconsDb> {
    let mut dbs = Vec::new();
    let mut seen = HashSet::new();
    for (_, user_data) in roots {
        let Ok(entries) = std::fs::read_dir(user_data) else {
            continue;
        };
        let mut profiles: Vec<PathBuf> = entries
            .filter_map(|entry| entry.ok().map(|item| item.path()))
            .filter(|path| path.is_dir() && path.join("Favicons").is_file())
            .collect();
        profiles.sort();
        for profile in profiles {
            let icons_path = profile.join("Favicons");
            let key = icons_path.to_string_lossy().to_string();
            if !seen.insert(key) {
                continue;
            }
            if let Some(db) = open_chromium_icons_db(&icons_path) {
                dbs.push(db);
            }
        }
    }
    dbs
}

fn page_icon_keys(target: &str, origin: &str) -> Vec<String> {
    let mut keys = vec![target.to_string()];
    if let Some(without_fragment) = target.split('#').next().map(str::trim) {
        if !without_fragment.is_empty() && !keys.iter().any(|key| key == without_fragment) {
            keys.push(without_fragment.to_string());
        }
    }
    if !origin.ends_with('/') {
        keys.push(format!("{origin}/"));
    }
    keys
}

fn pending_favicon_origins(conn: &Connection, targets: &[String]) -> Vec<(String, Vec<String>)> {
    let mut by_origin: HashMap<String, Vec<String>> = HashMap::new();
    for target in targets {
        let trimmed = target.trim();
        let Some(origin) = crate::quicklink::favicon::origin_for_target(trimmed) else {
            continue;
        };
        let pages = by_origin.entry(origin).or_default();
        if !pages.iter().any(|page| page == trimmed) {
            pages.push(trimmed.to_string());
        }
    }
    by_origin
        .into_iter()
        .filter(|(origin, _)| {
            !matches!(
                crate::storage::favicons_repo::get(conn, origin),
                Ok(Some(existing)) if existing.ok && existing.data.is_some()
            )
        })
        .collect()
}

fn seed_favicons_with_dbs(
    conn: &Connection,
    pending: Vec<(String, Vec<String>)>,
    dbs: &[ChromiumIconsDb],
    lookup: &str,
) -> bool {
    if pending.is_empty() {
        return false;
    }
    let pending_count = pending.len();
    if dbs.is_empty() {
        log::info!(
            "{lookup} favicon lookup: no Chromium Favicons db available for {pending_count} origin(s)"
        );
        return false;
    }
    let now = crate::quicklink::favicon::now_ms();
    let mut seeded = 0usize;
    for (origin, pages) in pending {
        let pages = std::iter::once(&origin)
            .chain(pages.iter())
            .flat_map(|page| page_icon_keys(page.trim(), &origin))
            .collect::<Vec<_>>();
        let found = pages.iter().find_map(|page| {
            dbs.iter()
                .find_map(|db| chromium_icon_for_page(&db.conn, page))
        });
        let Some(bytes) = found else {
            log::info!("{lookup} favicon lookup miss: {origin}");
            continue;
        };
        if bytes.is_empty() || bytes.len() > 512 * 1024 {
            log::warn!(
                "{lookup} favicon payload skipped (size {} bytes): {origin}",
                bytes.len()
            );
            continue;
        }
        let Some(mime) = crate::quicklink::favicon::sniff_icon_mime(&bytes) else {
            log::warn!("{lookup} favicon payload unsupported format: {origin}");
            continue;
        };
        if crate::storage::favicons_repo::put(conn, &origin, true, Some(mime), Some(&bytes), now)
            .is_ok()
        {
            seeded += 1;
        }
    }
    log::info!(
        "{lookup} favicon lookup: seeded {seeded}/{pending_count} origin(s) from {} Chromium Favicons db(s)",
        dbs.len()
    );
    seeded > 0
}

fn seed_favicons_from_roots(
    conn: &Connection,
    targets: &[String],
    roots: &[(&str, PathBuf)],
) -> bool {
    let pending = pending_favicon_origins(conn, targets);
    if pending.is_empty() {
        return false;
    }
    let dbs = chromium_icon_dbs_from_roots(roots);
    seed_favicons_with_dbs(conn, pending, &dbs, "local")
}

/// 用本机 Chromium 系浏览器本地 Favicons 库为缺失/抓取失败的目标补齐缓存。
pub fn seed_local_favicons(conn: &Connection, targets: &[String]) -> bool {
    let roots = chromium_roots();
    seed_favicons_from_roots(conn, targets, &roots)
}

/// 导入阶段优先用来源浏览器 profile 目录下的 Chromium Favicons 库补齐缓存。
pub fn seed_source_favicons(conn: &Connection, source_path: &Path, targets: &[String]) -> bool {
    let Some(favicons_path) = source_path.parent().map(|dir| dir.join("Favicons")) else {
        return false;
    };
    if !favicons_path.is_file() {
        log::info!(
            "import favicon lookup skipped: no Favicons db next to {}",
            profile_file_label(source_path)
        );
        return false;
    }
    let pending = pending_favicon_origins(conn, targets);
    if pending.is_empty() {
        return false;
    }
    let Some(db) = open_chromium_icons_db(&favicons_path) else {
        return false;
    };
    seed_favicons_with_dbs(conn, pending, std::slice::from_ref(&db), "import")
}

pub fn load_source_preview(path: &Path) -> Result<BookmarkImportPreview, AppError> {
    if path.extension().and_then(|value| value.to_str()) == Some("sqlite") {
        return read_firefox_bookmarks(path);
    }
    let bytes = std::fs::read(path)?;
    let content = String::from_utf8_lossy(&bytes);
    parse_bookmarks_content(&content)
}

fn firefox_root() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    if let Some(appdata) = std::env::var_os("APPDATA") {
        return Some(PathBuf::from(appdata).join("Mozilla").join("Firefox"));
    }
    #[cfg(target_os = "macos")]
    if let Some(home) = std::env::var_os("HOME") {
        return Some(
            PathBuf::from(home)
                .join("Library")
                .join("Application Support")
                .join("Firefox"),
        );
    }
    None
}

fn parse_firefox_profiles(text: &str, root: &Path) -> Vec<(String, PathBuf)> {
    let mut profiles = Vec::new();
    let mut section = String::new();
    let mut name = String::new();
    let mut path = String::new();
    let mut is_relative = true;
    let push_profile = |section: &str,
                        name: &str,
                        path: &str,
                        is_relative: bool,
                        profiles: &mut Vec<(String, PathBuf)>| {
        if section.starts_with("Profile") && !path.is_empty() {
            let dir = if is_relative {
                root.join(path)
            } else {
                PathBuf::from(path)
            };
            let label = if name.trim().is_empty() {
                dir.file_name()
                    .and_then(|value| value.to_str())
                    .unwrap_or("default")
                    .to_string()
            } else {
                name.trim().to_string()
            };
            profiles.push((label, dir));
        }
    };
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        if let Some(inner) = line
            .strip_prefix('[')
            .and_then(|value| value.strip_suffix(']'))
        {
            push_profile(&section, &name, &path, is_relative, &mut profiles);
            section = inner.trim().to_string();
            name.clear();
            path.clear();
            is_relative = true;
        } else if let Some((key, value)) = line.split_once('=') {
            match key.trim() {
                "Name" => name = value.trim().to_string(),
                "Path" => path = value.trim().to_string(),
                "IsRelative" => is_relative = value.trim() != "0",
                _ => {}
            }
        }
    }
    push_profile(&section, &name, &path, is_relative, &mut profiles);
    profiles
}

fn firefox_profile_dirs(root: &Path) -> Vec<(String, PathBuf)> {
    if !root.is_dir() {
        return Vec::new();
    }
    let ini = std::fs::read_to_string(root.join("profiles.ini")).unwrap_or_default();
    let mut profiles = parse_firefox_profiles(&ini, root);
    if profiles.is_empty() {
        let profiles_dir = root.join("Profiles");
        if let Ok(entries) = std::fs::read_dir(&profiles_dir) {
            let mut dirs: Vec<PathBuf> = entries
                .filter_map(|entry| entry.ok().map(|item| item.path()))
                .filter(|path| path.is_dir() && path.join("places.sqlite").is_file())
                .collect();
            dirs.sort();
            for dir in dirs {
                let name = dir
                    .file_name()
                    .and_then(|value| value.to_str())
                    .unwrap_or("default")
                    .to_string();
                profiles.push((name, dir));
            }
        }
    }
    profiles
}

fn collect_firefox_sources(root: &Path, sources: &mut Vec<BookmarkSource>) {
    let mut seen = HashSet::new();
    for (profile, dir) in firefox_profile_dirs(root) {
        let db_path = dir.join("places.sqlite");
        if !db_path.is_file() {
            continue;
        }
        let path = db_path.to_string_lossy().to_string();
        if !seen.insert(path.clone()) {
            continue;
        }
        let Ok(preview) = read_firefox_bookmarks(&db_path) else {
            log::warn!("Firefox bookmarks unavailable for profile {profile}");
            continue;
        };
        if preview.bookmarks.is_empty() {
            continue;
        }
        sources.push(BookmarkSource {
            browser: "Firefox".to_string(),
            profile,
            path,
            count: preview.bookmarks.len(),
        });
    }
}

fn sidecar_path(path: &Path, suffix: &str) -> PathBuf {
    let mut value = path.as_os_str().to_os_string();
    value.push(suffix);
    PathBuf::from(value)
}

fn query_firefox_bookmarks(conn: &Connection) -> Result<BookmarkImportPreview, AppError> {
    let mut folders: HashMap<i64, (Option<i64>, String)> = HashMap::new();
    {
        let mut stmt = conn
            .prepare("SELECT id, parent, COALESCE(title, '') FROM moz_bookmarks WHERE type = 2")?;
        let rows = stmt.query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, Option<i64>>(1)?,
                row.get::<_, String>(2)?,
            ))
        })?;
        for row in rows {
            let (id, parent, title) = row?;
            folders.insert(id, (parent, title));
        }
    }

    let mut items = Vec::new();
    let mut ignored = 0usize;
    let mut seen_urls = HashSet::new();
    let mut stmt = conn.prepare(
        "SELECT COALESCE(b.title, ''), COALESCE(p.url, ''), b.parent \
         FROM moz_bookmarks b JOIN moz_places p ON p.id = b.fk \
         WHERE b.type = 1 ORDER BY b.parent, b.position",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, Option<i64>>(2)?,
        ))
    })?;
    for row in rows {
        let (title, url, parent) = row?;
        let mut path = Vec::new();
        let mut skip = false;
        let mut current = parent.unwrap_or(0);
        let mut guard = 0;
        while current > 1 {
            if current == 4 {
                skip = true;
                break;
            }
            let Some((next_parent, name)) = folders.get(&current) else {
                break;
            };
            if !name.is_empty() {
                path.push(name.clone());
            }
            current = next_parent.unwrap_or(0);
            guard += 1;
            if guard > 64 {
                break;
            }
        }
        if skip {
            ignored += 1;
            continue;
        }
        path.reverse();
        push_bookmark(
            &mut items,
            &mut seen_urls,
            &mut ignored,
            &title,
            &url,
            &path,
        );
    }
    Ok(BookmarkImportPreview {
        bookmarks: items,
        ignored,
    })
}

fn copy_sqlite_snapshot(db_path: &Path, prefix: &str) -> Result<(Connection, PathBuf), AppError> {
    let temp_dir = std::env::temp_dir().join(format!("{prefix}-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&temp_dir)?;
    let copy = temp_dir.join("snapshot.sqlite");
    let opened = (|| -> Result<Connection, AppError> {
        std::fs::copy(db_path, &copy)?;
        for suffix in ["-wal", "-shm"] {
            let source = sidecar_path(db_path, suffix);
            if source.is_file() {
                let _ = std::fs::copy(&source, sidecar_path(&copy, suffix));
            }
        }
        Ok(Connection::open(&copy)?)
    })();
    match opened {
        Ok(conn) => Ok((conn, temp_dir)),
        Err(err) => {
            let _ = std::fs::remove_dir_all(&temp_dir);
            Err(err)
        }
    }
}

fn read_firefox_bookmarks_copy(db_path: &Path) -> Result<BookmarkImportPreview, AppError> {
    let (conn, temp_dir) = copy_sqlite_snapshot(db_path, "lumo-firefox-bookmarks")?;
    let result = query_firefox_bookmarks(&conn);
    if let Err(err) = &result {
        log::warn!(
            "Firefox places snapshot read failed ({}): {err}",
            profile_file_label(db_path)
        );
    }
    drop(conn);
    let _ = std::fs::remove_dir_all(&temp_dir);
    result
}

pub fn read_firefox_bookmarks(db_path: &Path) -> Result<BookmarkImportPreview, AppError> {
    if let Ok(conn) = Connection::open_with_flags(
        db_path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    ) {
        let _ = conn.busy_timeout(Duration::from_millis(300));
        match query_firefox_bookmarks(&conn) {
            Ok(preview) => return Ok(preview),
            Err(err) => log::warn!(
                "Firefox places live read failed ({}): {err}; retrying with snapshot copy",
                profile_file_label(db_path)
            ),
        }
    } else {
        log::warn!(
            "Firefox places live open failed ({}); retrying with snapshot copy",
            profile_file_label(db_path)
        );
    }
    read_firefox_bookmarks_copy(db_path)
}

/// 解析浏览器导出的 Netscape Bookmark HTML（Chrome / Edge / Firefox / Safari 通用）。
pub fn parse_bookmarks_html(html: &str) -> BookmarkImportPreview {
    let html = html.strip_prefix('\u{feff}').unwrap_or(html);
    let lower = html.to_ascii_lowercase();
    let mut items: Vec<BookmarkImportItem> = Vec::new();
    let mut ignored = 0usize;
    let mut seen_urls: HashSet<String> = HashSet::new();
    let mut folder_stack: Vec<String> = Vec::new();
    let mut dl_stack: Vec<bool> = Vec::new();
    let mut pending_folder: Option<String> = None;
    let mut i = 0usize;

    while let Some(rel) = html[i..].find('<') {
        let lt = i + rel;
        if html[lt..].starts_with("<!--") {
            let end = html[lt + 4..]
                .find("-->")
                .map(|p| lt + 4 + p + 3)
                .unwrap_or(html.len());
            i = end;
            continue;
        }
        let Some(gt) = find_tag_end(html, lt) else {
            break;
        };
        let tag = html[lt + 1..gt].trim();
        let closing = tag.starts_with('/');
        let name_part = if closing { tag[1..].trim_start() } else { tag };
        let name: String = name_part
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric())
            .collect::<String>()
            .to_ascii_lowercase();
        let after = gt + 1;

        match (name.as_str(), closing) {
            ("a", false) => {
                let close = lower[after..].find("</a>").map(|p| after + p);
                let (inner_end, next) = match close {
                    Some(pos) => (pos, pos + 4),
                    None => (html.len(), html.len()),
                };
                let Some(href) = find_attr(tag, "href") else {
                    ignored += 1;
                    i = next;
                    continue;
                };
                let url = href.trim().to_string();
                if url.is_empty() || !is_web_url(&url) {
                    ignored += 1;
                } else if seen_urls.insert(url.clone()) {
                    let raw_title = html[after..inner_end].trim();
                    let title = collapse_ws(&decode_html(&strip_tags(raw_title)));
                    items.push(BookmarkImportItem {
                        id: format!("bookmark-{}", items.len()),
                        title: if title.is_empty() { url.clone() } else { title },
                        url,
                        folder_path: folder_stack.clone(),
                        exists: false,
                    });
                } else {
                    ignored += 1;
                }
                i = next;
            }
            ("h3", false) => {
                let close = lower[after..].find("</h3>").map(|p| after + p);
                let (inner_end, next) = match close {
                    Some(pos) => (pos, pos + 5),
                    None => (html.len(), html.len()),
                };
                let raw = html[after..inner_end].trim();
                let folder = collapse_ws(&decode_html(&strip_tags(raw)));
                pending_folder = Some(if folder.is_empty() {
                    "未命名文件夹".to_string()
                } else {
                    folder
                });
                i = next;
            }
            ("dl", false) => {
                if let Some(folder) = pending_folder.take() {
                    folder_stack.push(folder);
                    dl_stack.push(true);
                } else {
                    dl_stack.push(false);
                }
                i = after;
            }
            ("dl", true) => {
                if dl_stack.pop() == Some(true) {
                    folder_stack.pop();
                }
                i = after;
            }
            _ => {
                i = after;
            }
        }
    }

    BookmarkImportPreview {
        bookmarks: items,
        ignored,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"<!DOCTYPE NETSCAPE-Bookmark-file-1>
<META HTTP-EQUIV="Content-Type" CONTENT="text/html; charset=UTF-8">
<TITLE>Bookmarks</TITLE>
<H1>Bookmarks</H1>
<DL><p>
    <DT><H3 ADD_DATE="1700000000">书签栏 &amp; 常用</H3>
    <DL><p>
        <DT><A HREF="https://example.com/?a=1&amp;b=2" ADD_DATE="1700000001">Example &quot;A&quot;</A>
        <DT><A HREF="https://github.com/" ADD_DATE="1700000002">GitHub</A>
        <DT><H3>开发 / 工具</H3>
        <DL><p>
            <DT><A HREF="https://docs.rs/">docs.rs</A>
            <DT><A HREF="javascript:void(0)">Bookmarklet</A>
            <DT><A HREF="https://example.com/?a=1&amp;b=2">Duplicate</A>
        </DL><p>
    </DL><p>
    <DT><A HREF="https://root.example/">Root</A>
</DL><p>"#;

    #[test]
    fn parses_nested_folders_and_filters_unsupported() {
        let preview = parse_bookmarks_html(SAMPLE);
        assert_eq!(preview.bookmarks.len(), 4);
        assert_eq!(preview.ignored, 2);
        let first = &preview.bookmarks[0];
        assert_eq!(first.title, "Example \"A\"");
        assert_eq!(first.url, "https://example.com/?a=1&b=2");
        assert_eq!(first.folder_path, vec!["书签栏 & 常用"]);
        let docs = &preview.bookmarks[2];
        assert_eq!(docs.title, "docs.rs");
        assert_eq!(docs.folder_path, vec!["书签栏 & 常用", "开发 / 工具"]);
        let root = &preview.bookmarks[3];
        assert_eq!(root.title, "Root");
        assert!(root.folder_path.is_empty());
    }

    #[test]
    fn parses_unquoted_href_and_falls_back_to_url_title() {
        let html = r#"<DL><p>
            <DT><A HREF=https://one.example/path>One</A>
            <DT><A HREF='https://two.example/'>  </A>
        </DL><p>"#;
        let preview = parse_bookmarks_html(html);
        assert_eq!(preview.bookmarks.len(), 2);
        assert_eq!(preview.bookmarks[0].url, "https://one.example/path");
        assert_eq!(preview.bookmarks[1].title, "https://two.example/");
    }

    const CHROME_JSON: &str = r#"{
      "roots": {
        "bookmark_bar": {
          "children": [
            {"type": "url", "name": "Chrome", "url": "https://chrome.example/"},
            {"type": "folder", "name": "Docs", "children": [
              {"type": "url", "name": "Rust", "url": "https://doc.rust-lang.org/"},
              {"type": "url", "name": "JS", "url": "javascript:void(0)"},
              {"type": "url", "name": "Dup", "url": "https://chrome.example/"}
            ]}
          ],
          "type": "folder",
          "name": "Bookmarks bar"
        },
        "other": {"children": [], "type": "folder", "name": "Other bookmarks"}
      },
      "version": 1
    }"#;

    #[test]
    fn parses_chromium_json_folders_and_filters_unsupported() {
        let preview = parse_bookmarks_content(CHROME_JSON).unwrap();
        assert_eq!(preview.bookmarks.len(), 2);
        assert_eq!(preview.ignored, 2);
        assert_eq!(preview.bookmarks[0].title, "Chrome");
        assert_eq!(preview.bookmarks[0].folder_path, vec!["Bookmarks bar"]);
        assert_eq!(preview.bookmarks[1].title, "Rust");
        assert_eq!(
            preview.bookmarks[1].folder_path,
            vec!["Bookmarks bar", "Docs"]
        );
    }

    fn write_file(path: &Path, content: &str) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, content).unwrap();
    }

    fn firefox_fixture(conn: &Connection) {
        conn.execute_batch(
            "CREATE TABLE moz_places (id INTEGER PRIMARY KEY, url TEXT);
             CREATE TABLE moz_bookmarks (id INTEGER PRIMARY KEY, type INTEGER, fk INTEGER, parent INTEGER, position INTEGER, title TEXT);
             INSERT INTO moz_bookmarks VALUES (1, 2, NULL, 0, 0, 'root');
             INSERT INTO moz_bookmarks VALUES (2, 2, NULL, 1, 0, 'Bookmarks Menu');
             INSERT INTO moz_bookmarks VALUES (3, 2, NULL, 1, 1, 'Bookmarks Toolbar');
             INSERT INTO moz_bookmarks VALUES (4, 2, NULL, 1, 2, 'Tags');
             INSERT INTO moz_bookmarks VALUES (5, 2, NULL, 1, 3, 'Other Bookmarks');
             INSERT INTO moz_bookmarks VALUES (6, 2, NULL, 3, 0, 'Docs');
             INSERT INTO moz_places VALUES (10, 'https://firefox.example/');
             INSERT INTO moz_places VALUES (11, 'https://rust-lang.org/');
             INSERT INTO moz_places VALUES (12, 'javascript:void(0)');
             INSERT INTO moz_places VALUES (13, 'https://tagged.example/');
             INSERT INTO moz_bookmarks VALUES (20, 1, 10, 2, 0, 'Firefox Home');
             INSERT INTO moz_bookmarks VALUES (21, 1, 11, 6, 0, 'Rust');
             INSERT INTO moz_bookmarks VALUES (22, 1, 12, 5, 0, 'Bookmarklet');
             INSERT INTO moz_bookmarks VALUES (23, 1, 10, 6, 1, 'Dup');
             INSERT INTO moz_bookmarks VALUES (24, 1, 13, 4, 0, 'Tagged');",
        )
        .unwrap();
    }

    #[test]
    fn reads_firefox_places_bookmarks_and_skips_tags() {
        let conn = Connection::open_in_memory().unwrap();
        firefox_fixture(&conn);
        let preview = query_firefox_bookmarks(&conn).unwrap();
        assert_eq!(preview.bookmarks.len(), 2);
        assert_eq!(preview.ignored, 3);
        assert_eq!(preview.bookmarks[0].title, "Firefox Home");
        assert_eq!(preview.bookmarks[0].folder_path, vec!["Bookmarks Menu"]);
        assert_eq!(
            preview.bookmarks[1].folder_path,
            vec!["Bookmarks Toolbar", "Docs"]
        );
    }

    #[test]
    fn parses_firefox_profiles_ini() {
        let ini = "[Profile1]\nName=default-release\nIsRelative=1\nPath=Profiles/abc.default-release\n\n[Profile0]\nName=default\nIsRelative=0\nPath=/abs/default\n\n[Install123]\nDefault=Profiles/abc.default-release\n";
        let root = Path::new("firefox-root");
        let profiles = parse_firefox_profiles(ini, root);
        assert_eq!(profiles.len(), 2);
        assert_eq!(profiles[0].0, "default-release");
        assert_eq!(profiles[0].1, root.join("Profiles/abc.default-release"));
        assert_eq!(profiles[1].0, "default");
        assert_eq!(profiles[1].1, PathBuf::from("/abs/default"));
    }

    #[test]
    fn discovers_firefox_profile_from_profiles_ini() {
        let root = std::env::temp_dir().join(format!("lumo-firefox-{}", uuid::Uuid::new_v4()));
        let profile_dir = root.join("Profiles").join("test.default-release");
        std::fs::create_dir_all(&profile_dir).unwrap();
        let db_path = profile_dir.join("places.sqlite");
        {
            let conn = Connection::open(&db_path).unwrap();
            firefox_fixture(&conn);
        }
        write_file(
            &root.join("profiles.ini"),
            "[Profile0]\nName=default-release\nIsRelative=1\nPath=Profiles/test.default-release\n",
        );
        let mut sources = Vec::new();
        collect_firefox_sources(&root, &mut sources);
        let _ = std::fs::remove_dir_all(&root);
        assert_eq!(sources.len(), 1);
        assert_eq!(sources[0].browser, "Firefox");
        assert_eq!(sources[0].profile, "default-release");
        assert_eq!(sources[0].count, 2);
    }

    #[test]
    fn discovers_chromium_profiles_with_names_and_counts() {
        let root = std::env::temp_dir().join(format!("lumo-bookmarks-{}", uuid::Uuid::new_v4()));
        write_file(&root.join("Default").join("Bookmarks"), CHROME_JSON);
        write_file(
            &root.join("Profile 1").join("Bookmarks"),
            r#"{"roots":{"bookmark_bar":{"type":"folder","name":"Bookmarks bar","children":[
                {"type":"url","name":"A","url":"https://a.example/"},
                {"type":"url","name":"B","url":"https://b.example/"}
            ]}},"version":1}"#,
        );
        write_file(
            &root.join("Local State"),
            r#"{"profile":{"info_cache":{"Default":{"name":"个人资料 1"}}}}"#,
        );
        let mut sources = Vec::new();
        collect_chromium_sources("Google Chrome", &root, &mut sources);
        let _ = std::fs::remove_dir_all(&root);
        assert_eq!(sources.len(), 2);
        assert_eq!(sources[0].browser, "Google Chrome");
        assert_eq!(sources[0].profile, "个人资料 1");
        assert_eq!(sources[0].count, 2);
        assert_eq!(sources[1].profile, "Profile 1");
        assert_eq!(sources[1].count, 2);
    }

    fn create_chromium_favicons_fixture(profile: &Path) {
        let icons = Connection::open(profile.join("Favicons")).unwrap();
        icons
            .execute_batch(
                "CREATE TABLE icon_mapping (id INTEGER PRIMARY KEY, page_url TEXT NOT NULL, icon_id INTEGER, page_url_type INTEGER DEFAULT 0);
                 CREATE TABLE favicons (id INTEGER PRIMARY KEY, url TEXT NOT NULL, icon_type INTEGER DEFAULT 1);
                 CREATE TABLE favicon_bitmaps (id INTEGER PRIMARY KEY, icon_id INTEGER NOT NULL, last_updated INTEGER DEFAULT 0, image_data BLOB, width INTEGER DEFAULT 0, height INTEGER DEFAULT 0, last_requested INTEGER DEFAULT 0);
                 INSERT INTO favicons VALUES (1, 'data:image/png;base64,xx', 1);
                 INSERT INTO favicon_bitmaps VALUES (1, 1, 0, X'89504E470D0A1A0A', 32, 32, 0);
                 INSERT INTO favicon_bitmaps VALUES (2, 1, 0, X'89504E470D0A1A0A00', 64, 64, 0);
                 INSERT INTO icon_mapping VALUES (1, 'https://icon.example/page', 1, 0);",
            )
            .unwrap();
    }

    fn favicon_cache_test_conn() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE favicon_cache (origin TEXT PRIMARY KEY, ok INTEGER NOT NULL, mime TEXT, data BLOB, fetched_at INTEGER NOT NULL);",
        )
        .unwrap();
        conn
    }

    #[test]
    fn seeds_favicons_from_local_browser_cache() {
        let root = std::env::temp_dir().join(format!("lumo-icons-{}", uuid::Uuid::new_v4()));
        let profile = root.join("Default");
        std::fs::create_dir_all(&profile).unwrap();
        create_chromium_favicons_fixture(&profile);
        let conn = favicon_cache_test_conn();
        let targets = vec![
            "https://icon.example/page".to_string(),
            "https://missing.example/x".to_string(),
        ];
        assert!(seed_favicons_from_roots(
            &conn,
            &targets,
            &[("Google Chrome", root.clone())],
        ));
        let seeded = crate::storage::favicons_repo::get(&conn, "https://icon.example")
            .unwrap()
            .unwrap();
        assert!(seeded.ok);
        assert_eq!(seeded.mime.as_deref(), Some("image/png"));
        assert_eq!(seeded.data.as_deref(), Some(&b"\x89PNG\r\n\x1a\n"[..]));
        assert!(
            crate::storage::favicons_repo::get(&conn, "https://missing.example")
                .unwrap()
                .is_none()
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn seeds_favicons_from_import_source() {
        let root = std::env::temp_dir().join(format!("lumo-import-icons-{}", uuid::Uuid::new_v4()));
        let profile = root.join("Default");
        std::fs::create_dir_all(&profile).unwrap();
        let bookmarks_path = profile.join("Bookmarks");
        write_file(&bookmarks_path, CHROME_JSON);
        create_chromium_favicons_fixture(&profile);
        let conn = favicon_cache_test_conn();
        let targets = vec![
            "https://icon.example/page".to_string(),
            "https://missing.example/x".to_string(),
        ];
        assert!(seed_source_favicons(&conn, &bookmarks_path, &targets));
        let seeded = crate::storage::favicons_repo::get(&conn, "https://icon.example")
            .unwrap()
            .unwrap();
        assert!(seeded.ok);
        assert_eq!(seeded.mime.as_deref(), Some("image/png"));
        assert_eq!(seeded.data.as_deref(), Some(&b"\x89PNG\r\n\x1a\n"[..]));
        assert!(
            crate::storage::favicons_repo::get(&conn, "https://missing.example")
                .unwrap()
                .is_none()
        );
        let html_path = root.join("bookmarks.html");
        write_file(&html_path, SAMPLE);
        assert!(!seed_source_favicons(&conn, &html_path, &targets));
        let _ = std::fs::remove_dir_all(&root);
    }
}
