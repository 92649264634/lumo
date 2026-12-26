use pinyin::ToPinyin;
use serde::{Deserialize, Serialize};

use std::collections::HashMap;

use crate::applications::{AppUsage, ApplicationEntry};
use crate::clipboard::model::{ClipboardItem, ClipboardKind};
use crate::format::model::FormatToolKind;
use crate::quicklink::model::{Quicklink, QuicklinkKind};
use crate::quicklink::template;
use crate::snippet::model::Snippet;

const EMPTY_CLIPBOARD_LIMIT: usize = 50;
const MATCH_CLIPBOARD_LIMIT: usize = 50;
const LAUNCHER_RESULT_LIMIT: usize = 100;
const LAUNCHER_SECTION_ID: &str = "launcher";
const FREQUENCY_HALF_LIFE_DAYS: f64 = 7.0;
const MS_PER_DAY: f64 = 86_400_000.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "lowercase")]
pub enum SearchMode {
    List,
    Arg,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum SearchResultItem {
    Quicklink {
        id: String,
        quicklink: Quicklink,
        arg: Option<String>,
    },
    Snippet {
        id: String,
        snippet: Snippet,
    },
    Clipboard {
        id: String,
        clip: ClipboardItem,
    },
    Application {
        id: String,
        application: ApplicationEntry,
    },
    FormatTool {
        id: String,
        tool: FormatToolKind,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SearchSection {
    pub id: String,
    pub title: String,
    pub items: Vec<SearchResultItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SearchOutcome {
    pub mode: SearchMode,
    pub sections: Vec<SearchSection>,
    pub arg_quicklink: Option<Quicklink>,
    pub arg_text: Option<String>,
    pub arg_preview_url: Option<String>,
}

fn quicklink_item(quicklink: &Quicklink) -> SearchResultItem {
    SearchResultItem::Quicklink {
        id: format!("ql:{}", quicklink.id),
        quicklink: quicklink.clone(),
        arg: None,
    }
}

fn snippet_item(snippet: &Snippet) -> SearchResultItem {
    SearchResultItem::Snippet {
        id: format!("snippet:{}", snippet.id),
        snippet: snippet.clone(),
    }
}

fn fallback_item(quicklink: &Quicklink, arg: &str) -> SearchResultItem {
    SearchResultItem::Quicklink {
        id: format!("ql:fallback:{}", quicklink.id),
        quicklink: quicklink.clone(),
        arg: Some(arg.to_string()),
    }
}

fn application_item(application: &ApplicationEntry) -> SearchResultItem {
    SearchResultItem::Application {
        id: format!("app:{}", application.id),
        application: application.clone(),
    }
}

fn clipboard_item(clip: &ClipboardItem) -> SearchResultItem {
    SearchResultItem::Clipboard {
        id: format!("clip:{}", clip.id),
        clip: clip.clone(),
    }
}

fn format_tool_item(tool: FormatToolKind) -> SearchResultItem {
    SearchResultItem::FormatTool {
        id: format!("tool:format:{}", tool.label().to_lowercase()),
        tool,
    }
}

fn format_tool_items(q: &str) -> Vec<SearchResultItem> {
    // 渐进式前缀匹配：输入 ya / yam / yaml 都能命中 YAML，js / jso / json 都能命中 JSON。
    // 单字符不触发，避免 y / j 等干扰常规搜索与兜底项排序。
    let tokens: Vec<&str> = q
        .split_whitespace()
        .filter(|token| token.chars().count() >= 2)
        .collect();
    if tokens.is_empty() {
        return Vec::new();
    }
    const YAML_KEYWORDS: [&str; 2] = ["yaml", "yml"];
    const JSON_KEYWORDS: [&str; 3] = ["json", "format", "格式化"];
    let matches_yaml = tokens.iter().any(|token| {
        YAML_KEYWORDS
            .iter()
            .any(|keyword| keyword.starts_with(token) || token.contains(keyword))
    });
    let matches_json = tokens.iter().any(|token| {
        JSON_KEYWORDS
            .iter()
            .any(|keyword| keyword.starts_with(token) || token.contains(keyword))
    });
    let kind = if matches_yaml {
        Some(FormatToolKind::Yaml)
    } else if matches_json {
        Some(FormatToolKind::Json)
    } else {
        None
    };
    kind.map(format_tool_item).into_iter().collect()
}

fn launcher_section(items: Vec<SearchResultItem>) -> Vec<SearchSection> {
    if items.is_empty() {
        Vec::new()
    } else {
        vec![SearchSection {
            id: LAUNCHER_SECTION_ID.into(),
            title: "RESULTS".into(),
            items,
        }]
    }
}

struct LauncherCandidate {
    score: u32,
    frecency: f64,
    title_key: String,
    item: SearchResultItem,
}

pub fn detect_arg_mode<'a>(
    query: &str,
    quicklinks: &'a [Quicklink],
) -> Option<(&'a Quicklink, String)> {
    let mut candidates: Vec<(&Quicklink, &str)> = quicklinks
        .iter()
        .filter(|q| q.kind == QuicklinkKind::Search)
        .filter_map(|q| {
            let alias = q
                .alias
                .as_deref()
                .map(str::trim)
                .filter(|v| !v.is_empty())?;
            Some((q, alias))
        })
        .collect();
    candidates.sort_by_key(|(_, alias)| std::cmp::Reverse(alias.chars().count()));
    for (quicklink, alias) in candidates {
        let prefix = format!("{alias} ");
        if let Some(arg) = query.strip_prefix(&prefix) {
            return Some((quicklink, arg.to_string()));
        }
    }
    None
}

/// Frecency：使用次数 × 时间衰减（半衰期 7 天）。
fn frecency(quicklink: &Quicklink, now_ms: i64) -> f64 {
    if quicklink.use_count <= 0 {
        return 0.0;
    }
    let age_days = match quicklink.last_used_at {
        Some(last) => ((now_ms - last).max(0) as f64) / MS_PER_DAY,
        None => 0.0,
    };
    quicklink.use_count as f64 * 0.5_f64.powf(age_days / FREQUENCY_HALF_LIFE_DAYS)
}

#[derive(Debug, Clone, Default)]
struct ClipboardFilters {
    kind: Option<ClipboardKind>,
    app: Option<String>,
}

/// 解析 `type:image|text` 与 `app:<来源应用>` 过滤语法，返回剩余查询词。
fn parse_clipboard_filters(query: &str) -> (ClipboardFilters, String) {
    let mut filters = ClipboardFilters::default();
    let mut terms: Vec<&str> = Vec::new();
    for token in query.split_whitespace() {
        let lower = token.to_lowercase();
        if let Some(value) = lower.strip_prefix("type:") {
            match value {
                "image" | "img" | "图片" => {
                    filters.kind = Some(ClipboardKind::Image);
                    continue;
                }
                "text" | "txt" | "文本" => {
                    filters.kind = Some(ClipboardKind::Text);
                    continue;
                }
                _ => {}
            }
        }
        if let Some(value) = lower.strip_prefix("app:") {
            if !value.is_empty() {
                filters.app = Some(value.to_string());
                continue;
            }
        }
        terms.push(token);
    }
    (filters, terms.join(" "))
}

fn pinyin_initials(text: &str) -> String {
    let mut out = String::new();
    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            continue;
        }
        if let Some(pinyin) = ch.to_pinyin() {
            if let Some(first) = pinyin.plain().chars().next() {
                out.push(first.to_ascii_lowercase());
            }
        }
    }
    out
}

fn pinyin_full(text: &str) -> String {
    let mut out = String::new();
    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            continue;
        }
        if let Some(pinyin) = ch.to_pinyin() {
            out.push_str(&pinyin.plain().to_lowercase());
        }
    }
    out
}

fn is_subsequence(needle: &str, haystack: &str) -> bool {
    let mut chars = haystack.chars();
    for target in needle.chars() {
        if !chars.any(|candidate| candidate == target) {
            return false;
        }
    }
    true
}

fn field_token_score(field: &str, token: &str) -> u8 {
    if field.is_empty() || token.is_empty() {
        return 0;
    }
    if field == token {
        5
    } else if field.starts_with(token) {
        4
    } else if field.contains(token) {
        3
    } else if pinyin_initials(field).contains(token) || pinyin_full(field).contains(token) {
        2
    } else if token.chars().count() >= 2 && is_subsequence(token, field) {
        1
    } else {
        0
    }
}

/// 单词得分：别名精确匹配权重最高，其次匹配名称/别名的文本、拼音首字母/全拼与子序列。
fn quicklink_token_score(quicklink: &Quicklink, token: &str) -> u8 {
    let title = quicklink.title.to_lowercase();
    let alias = quicklink
        .alias
        .as_deref()
        .unwrap_or("")
        .trim()
        .to_lowercase();
    let title_score = field_token_score(&title, token);
    if alias.is_empty() {
        return title_score;
    }
    let alias_score = if alias == token {
        6
    } else {
        field_token_score(&alias, token)
    };
    alias_score.max(title_score)
}

/// 查询按空白分词，所有词都需命中名称或别名（文本 / 拼音 / 模糊子序列），返回总分。
fn quicklink_score(quicklink: &Quicklink, q: &str) -> u32 {
    let tokens: Vec<&str> = q
        .split_whitespace()
        .filter(|token| !token.is_empty())
        .collect();
    if tokens.is_empty() {
        return 0;
    }
    let mut total: u32 = 0;
    for token in tokens {
        let score = quicklink_token_score(quicklink, token);
        if score == 0 {
            return 0;
        }
        total += score as u32;
    }
    total
}

fn snippet_frecency(snippet: &Snippet, now_ms: i64) -> f64 {
    if snippet.use_count <= 0 {
        return 0.0;
    }
    let age_days = match snippet.last_used_at {
        Some(last) => ((now_ms - last).max(0) as f64) / MS_PER_DAY,
        None => 0.0,
    };
    snippet.use_count as f64 * 0.5_f64.powf(age_days / FREQUENCY_HALF_LIFE_DAYS)
}

fn snippet_token_score(snippet: &Snippet, token: &str) -> u8 {
    let title = snippet.title.to_lowercase();
    let keyword = snippet
        .keyword
        .as_deref()
        .unwrap_or("")
        .trim()
        .to_lowercase();
    let title_score = field_token_score(&title, token);
    if keyword.is_empty() {
        return title_score;
    }
    let keyword_score = if keyword == token {
        6
    } else {
        field_token_score(&keyword, token)
    };
    keyword_score.max(title_score)
}

fn snippet_score(snippet: &Snippet, q: &str) -> u32 {
    let tokens: Vec<&str> = q
        .split_whitespace()
        .filter(|token| !token.is_empty())
        .collect();
    if tokens.is_empty() {
        return 0;
    }
    let mut total: u32 = 0;
    for token in tokens {
        let score = snippet_token_score(snippet, token);
        if score == 0 {
            return 0;
        }
        total += score as u32;
    }
    total
}

fn matched_clipboard(
    q: &str,
    clipboard: &[ClipboardItem],
    filters: &ClipboardFilters,
) -> Vec<SearchResultItem> {
    let mut items: Vec<&ClipboardItem> = clipboard.iter().collect();
    items.sort_by(|a, b| {
        b.pinned
            .cmp(&a.pinned)
            .then_with(|| b.created_at.cmp(&a.created_at))
    });
    items.retain(|clip| {
        if let Some(kind) = filters.kind {
            if clip.kind != kind {
                return false;
            }
        }
        if let Some(app) = &filters.app {
            let matches_app = clip
                .source_app
                .as_deref()
                .map(|value| value.to_lowercase().contains(app))
                .unwrap_or(false);
            if !matches_app {
                return false;
            }
        }
        true
    });
    if q.is_empty() {
        return items
            .into_iter()
            .take(EMPTY_CLIPBOARD_LIMIT)
            .map(clipboard_item)
            .collect();
    }
    items
        .into_iter()
        .filter(|clip| match clip.kind {
            ClipboardKind::Text => clip
                .text
                .as_deref()
                .map(|text| text.to_lowercase().contains(q))
                .unwrap_or(false),
            ClipboardKind::Image => {
                clip.source_app
                    .as_deref()
                    .map(|app| app.to_lowercase().contains(q))
                    .unwrap_or(false)
                    || "图片".contains(q)
            }
        })
        .take(MATCH_CLIPBOARD_LIMIT)
        .map(clipboard_item)
        .collect()
}

fn application_score(application: &ApplicationEntry, tokens: &[&str]) -> Option<u32> {
    if tokens.is_empty() {
        return None;
    }
    let name = application.name.to_lowercase();
    let mut total = 0u32;
    for token in tokens {
        let score = field_token_score(&name, token);
        if score == 0 {
            return None;
        }
        total += score as u32;
    }
    Some(total)
}

fn usage_frecency(usage: Option<&AppUsage>, now_ms: i64) -> f64 {
    let Some(usage) = usage else {
        return 0.0;
    };
    if usage.use_count <= 0 {
        return 0.0;
    }
    let age_days = match usage.last_used_at {
        Some(last) => ((now_ms - last).max(0) as f64) / MS_PER_DAY,
        None => 0.0,
    };
    usage.use_count as f64 * 0.5_f64.powf(age_days / FREQUENCY_HALF_LIFE_DAYS)
}

/// Quicklink 专用检索（启动器主窗口）：只匹配 Quicklink、参数模式与默认搜索引擎兜底。
#[cfg(test)]
pub fn search_quicklinks(query: &str, quicklinks: &[Quicklink], now_ms: i64) -> SearchOutcome {
    search_launcher(query, quicklinks, &[], now_ms)
}

/// 启动器检索：Quicklink（含参数模式/兜底搜索）+ 已安装应用。
#[cfg(test)]
pub fn search_launcher(
    query: &str,
    quicklinks: &[Quicklink],
    applications: &[ApplicationEntry],
    now_ms: i64,
) -> SearchOutcome {
    let empty_usage = HashMap::new();
    search_launcher_with_usage(
        query,
        quicklinks,
        &[],
        applications,
        &empty_usage,
        now_ms,
        crate::settings::service::DEFAULT_MAX_ROWS as usize,
    )
}

pub fn search_launcher_with_usage(
    query: &str,
    quicklinks: &[Quicklink],
    snippets: &[Snippet],
    applications: &[ApplicationEntry],
    app_usage: &HashMap<String, AppUsage>,
    now_ms: i64,
    empty_result_limit: usize,
) -> SearchOutcome {
    if let Some((quicklink, arg)) = detect_arg_mode(query, quicklinks) {
        let preview = template::render_url_template(&quicklink.target, &arg);
        return SearchOutcome {
            mode: SearchMode::Arg,
            sections: launcher_section(vec![quicklink_item(quicklink)]),
            arg_quicklink: Some(quicklink.clone()),
            arg_text: Some(arg),
            arg_preview_url: Some(preview),
        };
    }

    let q = query.trim().to_lowercase();
    let tool_items = format_tool_items(&q);
    let tokens: Vec<&str> = q
        .split_whitespace()
        .filter(|token| !token.is_empty())
        .collect();
    let mut candidates: Vec<LauncherCandidate> = Vec::new();
    if q.is_empty() {
        for quicklink in quicklinks {
            candidates.push(LauncherCandidate {
                score: 0,
                frecency: frecency(quicklink, now_ms),
                title_key: quicklink.title.to_lowercase(),
                item: quicklink_item(quicklink),
            });
        }
        for snippet in snippets {
            candidates.push(LauncherCandidate {
                score: 0,
                frecency: snippet_frecency(snippet, now_ms),
                title_key: snippet.title.to_lowercase(),
                item: snippet_item(snippet),
            });
        }
        for application in applications {
            candidates.push(LauncherCandidate {
                score: 0,
                frecency: usage_frecency(app_usage.get(&application.id), now_ms),
                title_key: application.name.to_lowercase(),
                item: application_item(application),
            });
        }
        for tool in [FormatToolKind::Json, FormatToolKind::Yaml] {
            candidates.push(LauncherCandidate {
                score: 0,
                frecency: usage_frecency(app_usage.get(tool.usage_key()), now_ms),
                title_key: format!("{} 格式化工具", tool.label().to_lowercase()),
                item: format_tool_item(tool),
            });
        }
    } else {
        for quicklink in quicklinks {
            let score = quicklink_score(quicklink, &q);
            if score > 0 {
                candidates.push(LauncherCandidate {
                    score,
                    frecency: frecency(quicklink, now_ms),
                    title_key: quicklink.title.to_lowercase(),
                    item: quicklink_item(quicklink),
                });
            }
        }
        for snippet in snippets {
            let score = snippet_score(snippet, &q);
            if score > 0 {
                candidates.push(LauncherCandidate {
                    score,
                    frecency: snippet_frecency(snippet, now_ms),
                    title_key: snippet.title.to_lowercase(),
                    item: snippet_item(snippet),
                });
            }
        }
        for application in applications {
            if let Some(score) = application_score(application, &tokens) {
                candidates.push(LauncherCandidate {
                    score,
                    frecency: usage_frecency(app_usage.get(&application.id), now_ms),
                    title_key: application.name.to_lowercase(),
                    item: application_item(application),
                });
            }
        }
    }
    candidates.sort_by(|a, b| {
        b.score
            .cmp(&a.score)
            .then_with(|| {
                b.frecency
                    .partial_cmp(&a.frecency)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .then_with(|| a.title_key.cmp(&b.title_key))
    });
    let limit = if q.is_empty() {
        empty_result_limit
    } else {
        LAUNCHER_RESULT_LIMIT
    };
    // Alfred 式兜底：非空查询时总有兜底搜索项，追加在匹配结果之后；为让它们在结果窗口内可见，
    // 匹配结果最多占用「最大可见行数 - 兜底项数」行。
    let fallback_items: Vec<SearchResultItem> = if q.is_empty() {
        Vec::new()
    } else {
        quicklinks
            .iter()
            .filter(|ql| ql.is_fallback && ql.kind == QuicklinkKind::Search)
            .map(|ql| fallback_item(ql, query.trim()))
            .collect()
    };
    let matched_limit = if fallback_items.is_empty() {
        limit
    } else {
        empty_result_limit.saturating_sub(fallback_items.len())
    }
    .saturating_sub(tool_items.len());
    let mut items: Vec<SearchResultItem> = tool_items;
    items.extend(
        candidates
            .into_iter()
            .take(matched_limit)
            .map(|candidate| candidate.item),
    );
    items.extend(fallback_items);

    SearchOutcome {
        mode: SearchMode::List,
        sections: launcher_section(items),
        arg_quicklink: None,
        arg_text: None,
        arg_preview_url: None,
    }
}

fn clipboard_only_sections(
    rest_query: &str,
    clipboard: &[ClipboardItem],
    filters: &ClipboardFilters,
) -> Vec<SearchSection> {
    let q = rest_query.trim().to_lowercase();
    let clip_items = matched_clipboard(&q, clipboard, filters);
    if clip_items.is_empty() {
        Vec::new()
    } else {
        vec![SearchSection {
            id: "clipboard".into(),
            title: "CLIPBOARD".into(),
            items: clip_items,
        }]
    }
}

/// 剪贴板专用检索（剪贴板独立窗口使用）：只匹配剪贴板历史，不走 Quicklink / 参数模式。
#[cfg(test)]
pub fn search_clipboard(query: &str, clipboard: &[ClipboardItem]) -> SearchOutcome {
    search_clipboard_with_kind(query, clipboard, None)
}

/// 带类型分段过滤的剪贴板检索：分段筛选与查询里的 `type:` 语法取交集，冲突时为空。
pub fn search_clipboard_with_kind(
    query: &str,
    clipboard: &[ClipboardItem],
    forced_kind: Option<ClipboardKind>,
) -> SearchOutcome {
    let (mut filters, rest) = parse_clipboard_filters(query);
    if let Some(forced) = forced_kind {
        match filters.kind {
            Some(parsed) if parsed != forced => {
                return SearchOutcome {
                    mode: SearchMode::List,
                    sections: Vec::new(),
                    arg_quicklink: None,
                    arg_text: None,
                    arg_preview_url: None,
                };
            }
            _ => filters.kind = Some(forced),
        }
    }
    SearchOutcome {
        mode: SearchMode::List,
        sections: clipboard_only_sections(&rest, clipboard, &filters),
        arg_quicklink: None,
        arg_text: None,
        arg_preview_url: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clipboard::model::ClipboardKind;

    const NOW: i64 = 1_000_000_000;

    fn ql(id: &str, alias: &str, title: &str, kind: QuicklinkKind, target: &str) -> Quicklink {
        Quicklink {
            id: id.into(),
            alias: if alias.is_empty() {
                None
            } else {
                Some(alias.into())
            },
            title: title.into(),
            subtitle: None,
            icon: None,
            kind,
            target: target.into(),
            open_with: None,
            is_fallback: false,
            sort_order: 0,
            use_count: 0,
            last_used_at: None,
            hotkey: None,
            created_at: 0,
            updated_at: 0,
        }
    }

    fn sample() -> Vec<Quicklink> {
        vec![
            ql(
                "1",
                "g",
                "Google 搜索",
                QuicklinkKind::Search,
                "https://google.com/?q={query}",
            ),
            ql(
                "2",
                "gh",
                "GitHub 搜索",
                QuicklinkKind::Search,
                "https://github.com/search?q={query}",
            ),
            ql(
                "3",
                "ghu",
                "打开 GitHub",
                QuicklinkKind::Link,
                "https://github.com",
            ),
            ql(
                "4",
                "bd",
                "百度搜索",
                QuicklinkKind::Search,
                "https://baidu.com/s?wd={query}",
            ),
        ]
    }

    fn sn(id: &str, keyword: &str, title: &str, content: &str) -> Snippet {
        Snippet {
            id: id.into(),
            title: title.into(),
            keyword: if keyword.is_empty() {
                None
            } else {
                Some(keyword.into())
            },
            content: content.into(),
            sort_order: 0,
            use_count: 0,
            last_used_at: None,
            created_at: 0,
            updated_at: 0,
        }
    }

    #[test]
    fn searches_snippets_by_keyword_title_and_pinyin() {
        let snippets = vec![
            sn("sig", "sig", "邮件签名", "Lumo\nhello@example.com"),
            sn("pr", "", "PR 描述模板", "## 背景\n## 改动"),
        ];
        let by_keyword =
            search_launcher_with_usage("sig", &[], &snippets, &[], &HashMap::new(), NOW, 10);
        match &by_keyword.sections[0].items[0] {
            SearchResultItem::Snippet { id, snippet } => {
                assert_eq!(id, "snippet:sig");
                assert_eq!(snippet.title, "邮件签名");
            }
            other => panic!("expected snippet, got {other:?}"),
        }
        let by_title =
            search_launcher_with_usage("邮件", &[], &snippets, &[], &HashMap::new(), NOW, 10);
        assert!(matches!(
            by_title.sections[0].items.first(),
            Some(SearchResultItem::Snippet { snippet, .. }) if snippet.id == "sig"
        ));
        let by_pinyin =
            search_launcher_with_usage("yjqm", &[], &snippets, &[], &HashMap::new(), NOW, 10);
        assert!(matches!(
            by_pinyin.sections[0].items.first(),
            Some(SearchResultItem::Snippet { snippet, .. }) if snippet.id == "sig"
        ));
        let empty = search_launcher_with_usage("", &[], &snippets, &[], &HashMap::new(), NOW, 10);
        let snippet_ids: Vec<&str> = empty.sections[0]
            .items
            .iter()
            .filter_map(|item| match item {
                SearchResultItem::Snippet { snippet, .. } => Some(snippet.id.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(snippet_ids.len(), 2);
        assert!(snippet_ids.contains(&"sig") && snippet_ids.contains(&"pr"));
    }

    fn clip_text(id: i64, text: &str, created_at: i64, pinned: bool) -> ClipboardItem {
        ClipboardItem {
            id,
            kind: ClipboardKind::Text,
            text: Some(text.into()),
            width: None,
            height: None,
            byte_size: None,
            source_app: Some("Safari".into()),
            source_app_id: None,
            created_at,
            pinned,
            thumb_data_url: None,
        }
    }

    fn clip_image(id: i64, created_at: i64) -> ClipboardItem {
        ClipboardItem {
            id,
            kind: ClipboardKind::Image,
            text: None,
            width: Some(640),
            height: Some(480),
            byte_size: Some(1000),
            source_app: Some("Screenshot".into()),
            source_app_id: None,
            created_at,
            pinned: false,
            thumb_data_url: None,
        }
    }

    #[test]
    fn longest_keyword_wins_in_arg_mode() {
        let items = sample();
        let outcome = search_quicklinks("gh rust", &items, NOW);
        assert_eq!(outcome.mode, SearchMode::Arg);
        assert_eq!(outcome.arg_quicklink.unwrap().alias.as_deref(), Some("gh"));
        assert_eq!(outcome.arg_text.as_deref(), Some("rust"));
        assert_eq!(
            outcome.arg_preview_url.as_deref(),
            Some("https://github.com/search?q=rust")
        );
        assert_eq!(outcome.sections.len(), 1);
        assert_eq!(outcome.sections[0].items.len(), 1);

        let g_outcome = search_quicklinks("g rust", &items, NOW);
        assert_eq!(g_outcome.arg_quicklink.unwrap().alias.as_deref(), Some("g"));
    }

    #[test]
    fn lists_matching_quicklinks_by_keyword_prefix_or_title() {
        let items = sample();
        let outcome = search_quicklinks("gh", &items, NOW);
        assert_eq!(outcome.mode, SearchMode::List);
        let links = &outcome.sections[0].items;
        assert_eq!(links.len(), 2);
        match &links[0] {
            SearchResultItem::Quicklink { quicklink, .. } => {
                assert_eq!(quicklink.alias.as_deref(), Some("gh"))
            }
            _ => panic!("expected quicklink"),
        }

        let by_title = search_quicklinks("google", &items, NOW);
        assert_eq!(by_title.sections[0].items.len(), 1);

        let none = search_quicklinks("zzz", &items, NOW);
        assert!(none.sections.is_empty());
    }

    #[test]
    fn empty_query_returns_frequent_quicklinks_only() {
        let items = sample();
        let outcome = search_quicklinks("", &items, NOW);
        assert_eq!(outcome.mode, SearchMode::List);
        assert_eq!(outcome.sections.len(), 1);
        assert_eq!(outcome.sections[0].id, LAUNCHER_SECTION_ID);
        assert!(!outcome.sections[0].items.is_empty());

        let clips = vec![
            clip_text(1, "older", 100, false),
            clip_text(2, "newer", 200, false),
            clip_text(3, "pinned", 50, true),
        ];
        let clip_outcome = search_clipboard("", &clips);
        assert_eq!(clip_outcome.mode, SearchMode::List);
        assert_eq!(clip_outcome.sections.len(), 1);
        assert_eq!(clip_outcome.sections[0].id, "clipboard");
        let clip_ids: Vec<String> = clip_outcome.sections[0]
            .items
            .iter()
            .map(|item| match item {
                SearchResultItem::Clipboard { id, .. } => id.clone(),
                _ => panic!("expected clipboard"),
            })
            .collect();
        assert_eq!(
            clip_ids,
            vec!["clip:3", "clip:2", "clip:1"],
            "pinned first then newest"
        );
    }

    #[test]
    fn empty_query_prefers_recent_usage_frecency() {
        let day = 86_400_000i64;
        let now = 10 * day;
        let mut items = vec![
            ql(
                "old",
                "old",
                "旧常用",
                QuicklinkKind::Link,
                "https://a.test",
            ),
            ql(
                "new",
                "new",
                "新常用",
                QuicklinkKind::Link,
                "https://b.test",
            ),
            ql(
                "never",
                "never",
                "未用",
                QuicklinkKind::Link,
                "https://c.test",
            ),
        ];
        items[0].use_count = 6;
        items[0].last_used_at = Some(now - 30 * day);
        items[1].use_count = 2;
        items[1].last_used_at = Some(now - day);
        let outcome = search_quicklinks("", &items, now);
        let keywords: Vec<String> = outcome.sections[0]
            .items
            .iter()
            .filter_map(|item| match item {
                SearchResultItem::Quicklink { quicklink, .. } => {
                    Some(quicklink.alias.clone().unwrap_or_default())
                }
                _ => None,
            })
            .collect();
        assert_eq!(keywords.first().map(String::as_str), Some("new"));
        assert_eq!(keywords.last().map(String::as_str), Some("never"));
    }

    #[test]
    fn search_clipboard_only_returns_clipboard_matches() {
        let clips = vec![
            clip_text(1, "git rebase -i origin/main", 100, false),
            clip_text(2, "gh rust docs", 200, false),
            clip_image(3, 300),
        ];
        let outcome = search_clipboard("gh", &clips);
        assert_eq!(outcome.mode, SearchMode::List);
        assert_eq!(outcome.sections.len(), 1);
        assert_eq!(outcome.sections[0].id, "clipboard");
        assert_eq!(outcome.sections[0].items.len(), 1);
        assert!(outcome.arg_quicklink.is_none());

        let empty = search_clipboard("", &clips);
        assert_eq!(empty.sections[0].items.len(), 3);
        assert_eq!(empty.sections.len(), 1);

        let none = search_clipboard("zzz-no-match", &clips);
        assert!(none.sections.is_empty());
    }

    #[test]
    fn quicklink_and_clipboard_searches_do_not_mix() {
        let items = sample();
        let clips = vec![
            clip_text(1, "git rebase -i origin/main", 100, false),
            clip_text(2, "pnpm tauri dev", 200, false),
            clip_image(3, 300),
        ];
        let outcome = search_quicklinks("git", &items, NOW);
        assert_eq!(outcome.sections.len(), 1);
        assert_eq!(
            outcome.sections[0].id, LAUNCHER_SECTION_ID,
            "GitHub 搜索 title contains git"
        );
        assert!(outcome.sections[0]
            .items
            .iter()
            .all(|item| matches!(item, SearchResultItem::Quicklink { .. })));

        // 剪贴板文本不会出现在 Quicklink 窗口的检索结果里
        let none = search_quicklinks("rebase", &items, NOW);
        assert!(none.sections.is_empty());

        let by_text = search_clipboard("rebase", &clips);
        assert_eq!(by_text.sections.len(), 1);
        assert_eq!(by_text.sections[0].id, "clipboard");
        assert_eq!(by_text.sections[0].items.len(), 1);
        assert!(by_text.sections[0]
            .items
            .iter()
            .all(|item| matches!(item, SearchResultItem::Clipboard { .. })));

        let by_image = search_clipboard("图片", &clips);
        assert_eq!(by_image.sections.len(), 1);
        assert_eq!(by_image.sections[0].items.len(), 1);

        let by_source = search_clipboard("screenshot", &clips);
        assert_eq!(by_source.sections[0].items.len(), 1);
    }

    #[test]
    fn filters_limit_clipboard_by_type_and_source_app() {
        let items = sample();
        let clips = vec![
            clip_text(1, "git rebase -i origin/main", 100, false),
            clip_text(2, "pnpm tauri dev", 200, false),
            clip_image(3, 300),
        ];
        // type:image 仅保留图片
        let images = search_clipboard("type:image", &clips);
        assert_eq!(images.sections.len(), 1);
        assert_eq!(images.sections[0].id, "clipboard");
        assert_eq!(images.sections[0].items.len(), 1);
        match &images.sections[0].items[0] {
            SearchResultItem::Clipboard { clip, .. } => assert_eq!(clip.kind, ClipboardKind::Image),
            _ => panic!("expected clipboard image"),
        }
        // type:text + 关键词
        let texts = search_clipboard("type:text git", &clips);
        assert_eq!(texts.sections[0].items.len(), 1);
        // app: 按来源应用过滤（Screenshot 仅图片）
        let by_app = search_clipboard("app:screenshot", &clips);
        assert_eq!(by_app.sections.len(), 1);
        assert_eq!(by_app.sections[0].items.len(), 1);
        let scoped = search_clipboard("app:safari git", &clips);
        assert_eq!(scoped.sections[0].items.len(), 1);
        // 过滤语法不会影响 Quicklink 检索
        let quicklinks = search_quicklinks("type:image", &items, NOW);
        assert!(quicklinks.sections.is_empty());
    }

    #[test]
    fn pinyin_initials_and_fuzzy_match_quicklink_titles() {
        let items = vec![
            ql(
                "1",
                "bd",
                "百度搜索",
                QuicklinkKind::Search,
                "https://baidu.com/s?wd={query}",
            ),
            ql(
                "2",
                "gh",
                "GitHub 搜索",
                QuicklinkKind::Search,
                "https://github.com/search?q={query}",
            ),
        ];
        let by_pinyin = search_quicklinks("bdss", &items, NOW);
        assert_eq!(by_pinyin.sections.len(), 1);
        match &by_pinyin.sections[0].items[0] {
            SearchResultItem::Quicklink { quicklink, .. } => {
                assert_eq!(quicklink.alias.as_deref(), Some("bd"))
            }
            _ => panic!("expected quicklink"),
        }
        // 模糊子序列：gthb 命中 GitHub
        let by_fuzzy = search_quicklinks("gthb", &items, NOW);
        assert_eq!(by_fuzzy.sections.len(), 1);
        match &by_fuzzy.sections[0].items[0] {
            SearchResultItem::Quicklink { quicklink, .. } => {
                assert_eq!(quicklink.alias.as_deref(), Some("gh"))
            }
            _ => panic!("expected quicklink"),
        }
    }

    #[test]
    fn empty_results_follow_configured_limit_and_matched_results_scroll() {
        let items: Vec<Quicklink> = (0..12)
            .map(|i| {
                ql(
                    &format!("k{i}"),
                    &format!("k{i}"),
                    &format!("测试 {i}"),
                    QuicklinkKind::Link,
                    "https://example.test",
                )
            })
            .collect();
        let empty = search_quicklinks("", &items, NOW);
        assert_eq!(
            empty.sections[0].items.len(),
            crate::settings::service::DEFAULT_MAX_ROWS as usize
        );
        let empty_custom =
            search_launcher_with_usage("", &items, &[], &[], &HashMap::new(), NOW, 4);
        assert_eq!(empty_custom.sections[0].items.len(), 4);
        let matched = search_quicklinks("测试", &items, NOW);
        assert_eq!(matched.sections[0].items.len(), 12);
        let capped: Vec<Quicklink> = (0..120)
            .map(|i| {
                ql(
                    &format!("k{i}"),
                    &format!("k{i}"),
                    &format!("测试 {i}"),
                    QuicklinkKind::Link,
                    "https://example.test",
                )
            })
            .collect();
        let capped_outcome = search_quicklinks("测试", &capped, NOW);
        assert_eq!(
            capped_outcome.sections[0].items.len(),
            LAUNCHER_RESULT_LIMIT
        );
    }

    #[test]
    fn fallback_searches_appended_after_matches_for_nonempty_query() {
        let mut items = sample();
        let mut google = ql(
            "g",
            "g",
            "Google 搜索",
            QuicklinkKind::Search,
            "https://www.google.com/search?q={query}",
        );
        google.is_fallback = true;
        items.push(google);
        let mut bing = ql(
            "fb",
            "bing",
            "Bing 搜索",
            QuicklinkKind::Search,
            "https://bing.com/search?q={query}",
        );
        bing.is_fallback = true;
        items.push(bing);
        let outcome = search_quicklinks("rust async book", &items, NOW);
        assert_eq!(outcome.sections.len(), 1);
        assert_eq!(outcome.sections[0].id, LAUNCHER_SECTION_ID);
        // 无匹配时按快捷链接顺序列出全部兜底搜索（首项为默认）
        assert_eq!(outcome.sections[0].items.len(), 2);
        match &outcome.sections[0].items[0] {
            SearchResultItem::Quicklink { quicklink, arg, .. } => {
                assert_eq!(quicklink.alias.as_deref(), Some("g"));
                assert_eq!(arg.as_deref(), Some("rust async book"));
            }
            _ => panic!("expected first fallback quicklink"),
        }
        match &outcome.sections[0].items[1] {
            SearchResultItem::Quicklink { quicklink, arg, .. } => {
                assert_eq!(quicklink.alias.as_deref(), Some("bing"));
                assert_eq!(arg.as_deref(), Some("rust async book"));
            }
            _ => panic!("expected second fallback quicklink"),
        }
        // 有普通匹配时也把兜底项追加在末尾（Alfred 行为）
        let matched = search_quicklinks("git", &items, NOW);
        let last_two = &matched.sections[0].items[matched.sections[0].items.len() - 2..];
        assert_eq!(last_two.len(), 2);
        assert!(matches!(
            &last_two[0],
            SearchResultItem::Quicklink { quicklink, arg, .. }
                if quicklink.is_fallback && arg.as_deref() == Some("git")
        ));
        assert!(matches!(
            &last_two[1],
            SearchResultItem::Quicklink { quicklink, arg, .. }
                if quicklink.is_fallback && arg.as_deref() == Some("git")
        ));
        // 空查询不额外追加带参数的兜底项（兜底条目按普通 Quicklink 参与空态列表）
        let empty = search_quicklinks("", &items, NOW);
        assert!(!empty.sections[0].items.iter().any(|item| matches!(
            item,
            SearchResultItem::Quicklink { quicklink, arg: Some(_), .. } if quicklink.is_fallback
        )));
    }
    #[test]
    fn forced_clipboard_kind_filters_and_conflicts_with_query_syntax() {
        let clips = vec![
            clip_text(1, "alpha", NOW, true),
            clip_text(2, "beta", NOW - 1, false),
            clip_image(3, NOW - 2),
        ];

        let texts = search_clipboard_with_kind("", &clips, Some(ClipboardKind::Text));
        assert_eq!(texts.sections[0].items.len(), 2);
        assert!(texts.sections[0].items.iter().all(|item| matches!(
            item,
            SearchResultItem::Clipboard { clip, .. } if clip.kind == ClipboardKind::Text
        )));

        let images = search_clipboard_with_kind("", &clips, Some(ClipboardKind::Image));
        assert_eq!(images.sections[0].items.len(), 1);
        assert!(matches!(
            &images.sections[0].items[0],
            SearchResultItem::Clipboard { clip, .. } if clip.kind == ClipboardKind::Image
        ));

        let same = search_clipboard_with_kind("type:text", &clips, Some(ClipboardKind::Text));
        assert_eq!(same.sections[0].items.len(), 2);

        let conflict = search_clipboard_with_kind("type:image", &clips, Some(ClipboardKind::Text));
        assert!(conflict.sections.is_empty());
    }

    #[test]
    fn tokenized_title_and_alias_search_with_pinyin() {
        let mut items = vec![
            ql(
                "1",
                "fs",
                "飞书接口文档",
                QuicklinkKind::Link,
                "https://feishu.test",
            ),
            ql(
                "2",
                "gh",
                "GitHub 搜索",
                QuicklinkKind::Search,
                "https://github.com/search?q={query}",
            ),
            ql(
                "3",
                "",
                "华为云堡垒机",
                QuicklinkKind::Link,
                "https://huawei.test",
            ),
        ];
        items[0].alias = Some("文档".into());
        items[2].alias = Some("hua".into());

        // 多词分别命中名称与别名
        let multi = search_quicklinks("飞书 文档", &items, NOW);
        assert_eq!(multi.sections.len(), 1);
        assert_eq!(multi.sections[0].items.len(), 1);
        match &multi.sections[0].items[0] {
            SearchResultItem::Quicklink { quicklink, .. } => {
                assert_eq!(quicklink.title, "飞书接口文档")
            }
            _ => panic!("expected quicklink"),
        }

        // 别名 + 名称混合分词（hua 命中别名，堡垒命中名称）
        let mixed = search_quicklinks("hua 堡垒", &items, NOW);
        assert_eq!(mixed.sections[0].items.len(), 1);
        match &mixed.sections[0].items[0] {
            SearchResultItem::Quicklink { quicklink, .. } => {
                assert_eq!(quicklink.title, "华为云堡垒机")
            }
            _ => panic!("expected quicklink"),
        }

        // 标题拼音首字母与全拼
        let initials = search_quicklinks("hwyblj", &items, NOW);
        assert_eq!(initials.sections[0].items.len(), 1);
        let full = search_quicklinks("huaweiyun", &items, NOW);
        assert_eq!(full.sections[0].items.len(), 1);

        // 别名拼音（fs / feishu）
        let alias_initials = search_quicklinks("feishu", &items, NOW);
        assert_eq!(alias_initials.sections[0].items.len(), 1);
        match &alias_initials.sections[0].items[0] {
            SearchResultItem::Quicklink { quicklink, .. } => {
                assert_eq!(quicklink.title, "飞书接口文档")
            }
            _ => panic!("expected quicklink"),
        }
    }

    #[test]
    fn alias_with_spaces_matches_tokens_and_arg_mode() {
        let items = vec![ql(
            "1",
            "my docs",
            "文档搜索",
            QuicklinkKind::Search,
            "https://docs.test/?q={query}",
        )];

        let searched = search_quicklinks("my docs", &items, NOW);
        assert_eq!(searched.mode, SearchMode::List);
        assert_eq!(searched.sections.len(), 1);
        assert_eq!(searched.sections[0].items.len(), 1);

        let arg = search_quicklinks("my docs rust", &items, NOW);
        assert_eq!(arg.mode, SearchMode::Arg);
        assert_eq!(arg.arg_quicklink.unwrap().alias.as_deref(), Some("my docs"));
        assert_eq!(arg.arg_text.as_deref(), Some("rust"));
    }

    #[test]
    fn optional_alias_is_not_required_for_listing_or_arg_mode() {
        let items = vec![
            ql(
                "1",
                "",
                "纯名称链接",
                QuicklinkKind::Link,
                "https://name-only.test",
            ),
            ql(
                "2",
                "",
                "无别名搜索",
                QuicklinkKind::Search,
                "https://search.test/?q={query}",
            ),
        ];
        let by_title = search_quicklinks("纯名称", &items, NOW);
        assert_eq!(by_title.sections[0].items.len(), 1);
        // 无别名不进入参数模式
        assert_eq!(
            search_quicklinks("  rust", &items, NOW).mode,
            SearchMode::List
        );
    }

    #[test]
    fn applications_search_by_name_pinyin_and_fallback_respects_apps() {
        let app = |name: &str, path: &str| ApplicationEntry {
            id: path.into(),
            name: name.into(),
            path: path.into(),
        };
        let apps = vec![
            app("Google Chrome", "/Applications/Google Chrome.app"),
            app("微信", "/Applications/WeChat.app"),
            app("Safari", "/System/Applications/Safari.app"),
        ];
        let outcome = search_launcher("chrome", &[], &apps, NOW);
        assert_eq!(outcome.sections.len(), 1);
        assert_eq!(outcome.sections[0].id, LAUNCHER_SECTION_ID);
        assert_eq!(outcome.sections[0].items.len(), 1);
        match &outcome.sections[0].items[0] {
            SearchResultItem::Application { application, .. } => {
                assert_eq!(application.name, "Google Chrome")
            }
            _ => panic!("expected application"),
        }

        let pinyin = search_launcher("wx", &[], &apps, NOW);
        assert!(matches!(
            &pinyin.sections[0].items[0],
            SearchResultItem::Application { application, .. } if application.name == "微信"
        ));

        // 空查询展示应用列表（另含两个内置格式化工具）
        let empty = search_launcher("", &[], &apps, NOW);
        assert_eq!(empty.sections[0].items.len(), 5);

        // 应用命中时不再触发默认搜索引擎兜底
        let mut qlinks = sample();
        let mut fallback = ql(
            "fb",
            "bing",
            "Bing 搜索",
            QuicklinkKind::Search,
            "https://bing.com/search?q={query}",
        );
        fallback.is_fallback = true;
        qlinks.push(fallback);
        let matched = search_launcher("chrome", &qlinks, &apps, NOW);
        assert_eq!(matched.sections.len(), 1);
        assert_eq!(matched.sections[0].id, LAUNCHER_SECTION_ID);
        assert!(matched.sections[0].items.iter().any(|item| matches!(
            item,
            SearchResultItem::Application { application, .. } if application.name == "Google Chrome"
        )));
        // 有应用命中时兜底搜索仍追加在末尾
        assert!(matches!(
            matched.sections[0].items.last(),
            Some(SearchResultItem::Quicklink { quicklink, arg, .. })
                if quicklink.is_fallback && arg.as_deref() == Some("chrome")
        ));
        let none = search_launcher("zzz-no-app", &qlinks, &apps, NOW);
        assert_eq!(none.sections.len(), 1);
        assert_eq!(none.sections[0].id, LAUNCHER_SECTION_ID);
        assert!(matches!(
            &none.sections[0].items[0],
            SearchResultItem::Quicklink { quicklink, arg, .. }
                if quicklink.is_fallback && arg.as_deref() == Some("zzz-no-app")
        ));
    }

    #[test]
    fn launcher_mixes_quicklinks_and_applications_in_one_list() {
        let day = 86_400_000i64;
        let now = 20 * day;
        let app = |name: &str, path: &str| ApplicationEntry {
            id: path.into(),
            name: name.into(),
            path: path.into(),
        };
        let apps = vec![
            app("Recent App", "/Applications/Recent App.app"),
            app("Alpha App", "/Applications/Alpha App.app"),
            app("Old App", "/Applications/Old App.app"),
        ];
        let mut qlinks = vec![
            ql(
                "q1",
                "rq",
                "Recent Quicklink",
                QuicklinkKind::Link,
                "https://q1.test",
            ),
            ql(
                "q2",
                "beta",
                "Beta Quicklink",
                QuicklinkKind::Link,
                "https://q2.test",
            ),
        ];
        qlinks[0].use_count = 2;
        qlinks[0].last_used_at = Some(now - 2 * day);
        let mut usage = HashMap::new();
        usage.insert(
            "/Applications/Recent App.app".into(),
            AppUsage {
                app_id: "/Applications/Recent App.app".into(),
                use_count: 5,
                last_used_at: Some(now),
            },
        );
        usage.insert(
            "/Applications/Old App.app".into(),
            AppUsage {
                app_id: "/Applications/Old App.app".into(),
                use_count: 1,
                last_used_at: Some(now - 30 * day),
            },
        );
        let outcome = search_launcher_with_usage(
            "",
            &qlinks,
            &[],
            &apps,
            &usage,
            now,
            crate::settings::service::DEFAULT_MAX_ROWS as usize,
        );
        assert_eq!(outcome.sections.len(), 1);
        assert_eq!(outcome.sections[0].id, LAUNCHER_SECTION_ID);
        let labels: Vec<&str> = outcome.sections[0]
            .items
            .iter()
            .map(|item| match item {
                SearchResultItem::Quicklink { quicklink, .. } => quicklink.title.as_str(),
                SearchResultItem::Application { application, .. } => application.name.as_str(),
                SearchResultItem::FormatTool { tool, .. } => tool.label(),
                _ => panic!("unexpected item"),
            })
            .collect();
        assert_eq!(
            labels,
            vec![
                "Recent App",
                "Recent Quicklink",
                "Old App",
                "Alpha App",
                "Beta Quicklink",
                "JSON",
                "YAML",
            ]
        );

        let apps_for_query = vec![
            app("Git", "/Applications/Git.app"),
            app("Logseq", "/Applications/Logseq.app"),
        ];
        let qlinks_for_query = vec![
            ql(
                "gh",
                "gh",
                "GitHub 搜索",
                QuicklinkKind::Search,
                "https://github.com/search?q={query}",
            ),
            ql(
                "note",
                "note",
                "日志记录",
                QuicklinkKind::Link,
                "https://note.test",
            ),
        ];
        let matched = search_launcher("git", &qlinks_for_query, &apps_for_query, NOW);
        assert_eq!(matched.sections.len(), 1);
        assert_eq!(matched.sections[0].id, LAUNCHER_SECTION_ID);
        assert!(matches!(
            &matched.sections[0].items[0],
            SearchResultItem::Application { application, .. } if application.name == "Git"
        ));
        assert!(matches!(
            &matched.sections[0].items[1],
            SearchResultItem::Quicklink { quicklink, .. } if quicklink.title == "GitHub 搜索"
        ));
    }

    #[test]
    fn applications_sorted_by_usage_frequency_and_recency() {
        let app = |name: &str, path: &str| ApplicationEntry {
            id: path.into(),
            name: name.into(),
            path: path.into(),
        };
        let apps = vec![
            app("Alpha", "/Applications/Alpha.app"),
            app("Beta", "/Applications/Beta.app"),
            app("Gamma", "/Applications/Gamma.app"),
        ];
        let day = 86_400_000i64;
        let now = 20 * day;
        let mut usage = HashMap::new();
        usage.insert(
            "/Applications/Alpha.app".into(),
            AppUsage {
                app_id: "/Applications/Alpha.app".into(),
                use_count: 1,
                last_used_at: Some(now - 60 * day),
            },
        );
        usage.insert(
            "/Applications/Beta.app".into(),
            AppUsage {
                app_id: "/Applications/Beta.app".into(),
                use_count: 5,
                last_used_at: Some(now - day),
            },
        );
        usage.insert(
            "/Applications/Gamma.app".into(),
            AppUsage {
                app_id: "/Applications/Gamma.app".into(),
                use_count: 2,
                last_used_at: Some(now - 2 * day),
            },
        );
        let outcome = search_launcher_with_usage(
            "",
            &[],
            &[],
            &apps,
            &usage,
            now,
            crate::settings::service::DEFAULT_MAX_ROWS as usize,
        );
        let names: Vec<&str> = outcome.sections[0]
            .items
            .iter()
            .filter_map(|item| match item {
                SearchResultItem::Application { application, .. } => {
                    Some(application.name.as_str())
                }
                _ => None,
            })
            .collect();
        assert_eq!(names, vec!["Beta", "Gamma", "Alpha"]);

        // 同等匹配度下，使用频率/最近使用更高的排在前面
        let apps2 = vec![
            app("App One", "/Applications/App One.app"),
            app("App Two", "/Applications/App Two.app"),
        ];
        let mut usage2 = HashMap::new();
        usage2.insert(
            "/Applications/App Two.app".into(),
            AppUsage {
                app_id: "/Applications/App Two.app".into(),
                use_count: 3,
                last_used_at: Some(now - day),
            },
        );
        let ranked = search_launcher_with_usage(
            "app",
            &[],
            &[],
            &apps2,
            &usage2,
            now,
            crate::settings::service::DEFAULT_MAX_ROWS as usize,
        );
        match &ranked.sections[0].items[0] {
            SearchResultItem::Application { application, .. } => {
                assert_eq!(application.name, "App Two")
            }
            _ => panic!("expected app"),
        }
    }

    #[test]
    fn format_tools_appear_for_keywords_and_keep_fallbacks_last() {
        let items = sample();
        let json = search_quicklinks("json", &items, NOW);
        assert!(matches!(
            json.sections[0].items.first(),
            Some(SearchResultItem::FormatTool {
                tool: FormatToolKind::Json,
                ..
            })
        ));
        let yaml = search_quicklinks("yaml", &items, NOW);
        assert!(matches!(
            yaml.sections[0].items.first(),
            Some(SearchResultItem::FormatTool {
                tool: FormatToolKind::Yaml,
                ..
            })
        ));
        let zh = search_quicklinks("格式化", &items, NOW);
        assert!(matches!(
            zh.sections[0].items.first(),
            Some(SearchResultItem::FormatTool {
                tool: FormatToolKind::Json,
                ..
            })
        ));
        // 渐进式前缀匹配：不必拼完完整关键字
        for prefix in ["ya", "yam", "yml"] {
            let outcome = search_quicklinks(prefix, &items, NOW);
            assert!(
                matches!(
                    outcome.sections[0].items.first(),
                    Some(SearchResultItem::FormatTool {
                        tool: FormatToolKind::Yaml,
                        ..
                    })
                ),
                "前缀 {prefix} 应命中 YAML 工具"
            );
        }
        for prefix in ["js", "jso", "fo", "for", "格式"] {
            let outcome = search_quicklinks(prefix, &items, NOW);
            assert!(
                matches!(
                    outcome.sections[0].items.first(),
                    Some(SearchResultItem::FormatTool {
                        tool: FormatToolKind::Json,
                        ..
                    })
                ),
                "前缀 {prefix} 应命中 JSON 工具"
            );
        }
        // 单字符不触发工具项，避免干扰常规搜索
        let single = search_quicklinks("y", &items, NOW);
        assert!(single
            .sections
            .iter()
            .flat_map(|section| &section.items)
            .all(|item| !matches!(item, SearchResultItem::FormatTool { .. })));
        // 空查询也包含 JSON / YAML 两个内置工具项
        let empty = search_quicklinks("", &items, NOW);
        let tools: Vec<FormatToolKind> = empty
            .sections
            .iter()
            .flat_map(|section| &section.items)
            .filter_map(|item| match item {
                SearchResultItem::FormatTool { tool, .. } => Some(*tool),
                _ => None,
            })
            .collect();
        assert_eq!(tools, vec![FormatToolKind::Json, FormatToolKind::Yaml]);
        // 兜底搜索仍排在末尾
        let mut with_fallback = items;
        let mut google = ql(
            "g",
            "g",
            "Google 搜索",
            QuicklinkKind::Search,
            "https://google.com/?q={query}",
        );
        google.is_fallback = true;
        with_fallback.push(google);
        let outcome = search_quicklinks("yaml", &with_fallback, NOW);
        assert!(matches!(
            outcome.sections[0].items.last(),
            Some(SearchResultItem::Quicklink { quicklink, arg: Some(_), .. }) if quicklink.is_fallback
        ));
    }

    #[test]
    fn format_tools_rank_by_usage_in_empty_launcher_list() {
        let day = 86_400_000i64;
        let now = 20 * day;
        let mut usage = HashMap::new();
        usage.insert(
            FormatToolKind::Yaml.usage_key().to_string(),
            AppUsage {
                app_id: FormatToolKind::Yaml.usage_key().into(),
                use_count: 4,
                last_used_at: Some(now - day),
            },
        );
        usage.insert(
            FormatToolKind::Json.usage_key().to_string(),
            AppUsage {
                app_id: FormatToolKind::Json.usage_key().into(),
                use_count: 1,
                last_used_at: Some(now - 10 * day),
            },
        );
        let items = vec![ql(
            "q",
            "q",
            "Quicklink",
            QuicklinkKind::Link,
            "https://q.test",
        )];
        let outcome = search_launcher_with_usage(
            "",
            &items,
            &[],
            &[],
            &usage,
            now,
            crate::settings::service::DEFAULT_MAX_ROWS as usize,
        );
        let order: Vec<String> = outcome.sections[0]
            .items
            .iter()
            .map(|item| match item {
                SearchResultItem::FormatTool { tool, .. } => tool.label().to_string(),
                SearchResultItem::Quicklink { quicklink, .. } => quicklink.title.clone(),
                _ => panic!("unexpected item"),
            })
            .collect();
        assert_eq!(order, vec!["YAML", "JSON", "Quicklink"]);
    }
}
