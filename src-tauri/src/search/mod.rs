use pinyin::ToPinyin;
use serde::{Deserialize, Serialize};

use crate::clipboard::model::{ClipboardItem, ClipboardKind};
use crate::quicklink::model::{Quicklink, QuicklinkKind};
use crate::quicklink::template;

const EMPTY_CLIPBOARD_LIMIT: usize = 50;
const MATCH_CLIPBOARD_LIMIT: usize = 50;
const QUICKLINK_RESULT_LIMIT: usize = 100;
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
    Clipboard { id: String, clip: ClipboardItem },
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

fn fallback_item(quicklink: &Quicklink, arg: &str) -> SearchResultItem {
    SearchResultItem::Quicklink {
        id: format!("ql:fallback:{}", quicklink.id),
        quicklink: quicklink.clone(),
        arg: Some(arg.to_string()),
    }
}

fn clipboard_item(clip: &ClipboardItem) -> SearchResultItem {
    SearchResultItem::Clipboard {
        id: format!("clip:{}", clip.id),
        clip: clip.clone(),
    }
}

fn quicklinks_section(items: Vec<SearchResultItem>) -> Vec<SearchSection> {
    if items.is_empty() {
        Vec::new()
    } else {
        vec![SearchSection {
            id: "quicklinks".into(),
            title: "QUICKLINKS".into(),
            items,
        }]
    }
}

pub fn detect_arg_mode<'a>(
    query: &str,
    quicklinks: &'a [Quicklink],
) -> Option<(&'a Quicklink, String)> {
    let mut candidates: Vec<&Quicklink> = quicklinks
        .iter()
        .filter(|q| q.kind == QuicklinkKind::Search)
        .collect();
    candidates.sort_by_key(|q| std::cmp::Reverse(q.keyword.chars().count()));
    for quicklink in candidates {
        let prefix = format!("{} ", quicklink.keyword);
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

fn cmp_frecency(a: &Quicklink, b: &Quicklink, now_ms: i64) -> std::cmp::Ordering {
    frecency(b, now_ms)
        .partial_cmp(&frecency(a, now_ms))
        .unwrap_or(std::cmp::Ordering::Equal)
        .then_with(|| a.sort_order.cmp(&b.sort_order))
        .then_with(|| a.title.cmp(&b.title))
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

fn is_subsequence(needle: &str, haystack: &str) -> bool {
    let mut chars = haystack.chars();
    for target in needle.chars() {
        if !chars.any(|candidate| candidate == target) {
            return false;
        }
    }
    true
}

fn quicklink_score(quicklink: &Quicklink, q: &str) -> u8 {
    let keyword = quicklink.keyword.to_lowercase();
    let title = quicklink.title.to_lowercase();
    if keyword == q {
        5
    } else if keyword.starts_with(q) {
        4
    } else if title.starts_with(q) {
        3
    } else if title.contains(q) {
        2
    } else if pinyin_initials(&quicklink.title).contains(q) || is_subsequence(q, &title) {
        1
    } else {
        0
    }
}

fn matched_quicklinks(q: &str, quicklinks: &[Quicklink], now_ms: i64) -> Vec<SearchResultItem> {
    if q.is_empty() {
        let mut items: Vec<&Quicklink> = quicklinks.iter().collect();
        items.sort_by(|a, b| cmp_frecency(a, b, now_ms));
        return items
            .into_iter()
            .take(QUICKLINK_RESULT_LIMIT)
            .map(quicklink_item)
            .collect();
    }

    let mut scored: Vec<(u8, &Quicklink)> = quicklinks
        .iter()
        .filter_map(|ql| {
            let score = quicklink_score(ql, q);
            if score > 0 {
                Some((score, ql))
            } else {
                None
            }
        })
        .collect();
    scored.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then_with(|| {
                frecency(b.1, now_ms)
                    .partial_cmp(&frecency(a.1, now_ms))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .then_with(|| a.1.title.cmp(&b.1.title))
    });
    scored
        .into_iter()
        .take(QUICKLINK_RESULT_LIMIT)
        .map(|(_, ql)| quicklink_item(ql))
        .collect()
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

/// Quicklink 专用检索（启动器主窗口）：只匹配 Quicklink、参数模式与默认搜索引擎兜底。
pub fn search_quicklinks(query: &str, quicklinks: &[Quicklink], now_ms: i64) -> SearchOutcome {
    if let Some((quicklink, arg)) = detect_arg_mode(query, quicklinks) {
        let preview = template::render_url_template(&quicklink.target, &arg);
        return SearchOutcome {
            mode: SearchMode::Arg,
            sections: quicklinks_section(vec![quicklink_item(quicklink)]),
            arg_quicklink: Some(quicklink.clone()),
            arg_text: Some(arg),
            arg_preview_url: Some(preview),
        };
    }

    let q = query.trim().to_lowercase();
    let quick_items = matched_quicklinks(&q, quicklinks, now_ms);

    // 兜底搜索引擎：没有任何匹配且存在默认搜索 Quicklink 时，给出一条带查询词的搜索项
    if !q.is_empty() && quick_items.is_empty() {
        if let Some(fallback) = quicklinks
            .iter()
            .find(|ql| ql.is_fallback && ql.kind == QuicklinkKind::Search)
        {
            let trimmed = query.trim();
            let sections = vec![SearchSection {
                id: "quicklinks".into(),
                title: "QUICKLINKS".into(),
                items: vec![fallback_item(fallback, trimmed)],
            }];
            return SearchOutcome {
                mode: SearchMode::List,
                sections,
                arg_quicklink: None,
                arg_text: None,
                arg_preview_url: None,
            };
        }
    }

    SearchOutcome {
        mode: SearchMode::List,
        sections: quicklinks_section(quick_items),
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

    fn ql(id: &str, keyword: &str, title: &str, kind: QuicklinkKind, target: &str) -> Quicklink {
        Quicklink {
            id: id.into(),
            keyword: keyword.into(),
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
            ql("1", "g", "Google 搜索", QuicklinkKind::Search, "https://google.com/?q={query}"),
            ql("2", "gh", "GitHub 搜索", QuicklinkKind::Search, "https://github.com/search?q={query}"),
            ql("3", "ghu", "打开 GitHub", QuicklinkKind::Link, "https://github.com"),
            ql("4", "bd", "百度搜索", QuicklinkKind::Search, "https://baidu.com/s?wd={query}"),
        ]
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
        assert_eq!(outcome.arg_quicklink.unwrap().keyword, "gh");
        assert_eq!(outcome.arg_text.as_deref(), Some("rust"));
        assert_eq!(
            outcome.arg_preview_url.as_deref(),
            Some("https://github.com/search?q=rust")
        );
        assert_eq!(outcome.sections.len(), 1);
        assert_eq!(outcome.sections[0].items.len(), 1);

        let g_outcome = search_quicklinks("g rust", &items, NOW);
        assert_eq!(g_outcome.arg_quicklink.unwrap().keyword, "g");
    }

    #[test]
    fn lists_matching_quicklinks_by_keyword_prefix_or_title() {
        let items = sample();
        let outcome = search_quicklinks("gh", &items, NOW);
        assert_eq!(outcome.mode, SearchMode::List);
        let links = &outcome.sections[0].items;
        assert_eq!(links.len(), 2);
        match &links[0] {
            SearchResultItem::Quicklink { quicklink, .. } => assert_eq!(quicklink.keyword, "gh"),
            SearchResultItem::Clipboard { .. } => panic!("expected quicklink"),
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
        assert_eq!(outcome.sections[0].id, "quicklinks");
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
        assert_eq!(clip_ids, vec!["clip:3", "clip:2", "clip:1"], "pinned first then newest");
    }

    #[test]
    fn empty_query_prefers_recent_usage_frecency() {
        let day = 86_400_000i64;
        let now = 10 * day;
        let mut items = vec![
            ql("old", "old", "旧常用", QuicklinkKind::Link, "https://a.test"),
            ql("new", "new", "新常用", QuicklinkKind::Link, "https://b.test"),
            ql("never", "never", "未用", QuicklinkKind::Link, "https://c.test"),
        ];
        items[0].use_count = 6;
        items[0].last_used_at = Some(now - 30 * day);
        items[1].use_count = 2;
        items[1].last_used_at = Some(now - day);
        let outcome = search_quicklinks("", &items, now);
        let keywords: Vec<String> = outcome.sections[0]
            .items
            .iter()
            .map(|item| match item {
                SearchResultItem::Quicklink { quicklink, .. } => quicklink.keyword.clone(),
                _ => panic!("expected quicklink"),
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
        assert_eq!(outcome.sections[0].id, "quicklinks", "GitHub 搜索 title contains git");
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
            ql("1", "bd", "百度搜索", QuicklinkKind::Search, "https://baidu.com/s?wd={query}"),
            ql("2", "gh", "GitHub 搜索", QuicklinkKind::Search, "https://github.com/search?q={query}"),
        ];
        let by_pinyin = search_quicklinks("bdss", &items, NOW);
        assert_eq!(by_pinyin.sections.len(), 1);
        match &by_pinyin.sections[0].items[0] {
            SearchResultItem::Quicklink { quicklink, .. } => assert_eq!(quicklink.keyword, "bd"),
            _ => panic!("expected quicklink"),
        }
        // 模糊子序列：gthb 命中 GitHub
        let by_fuzzy = search_quicklinks("gthb", &items, NOW);
        assert_eq!(by_fuzzy.sections.len(), 1);
        match &by_fuzzy.sections[0].items[0] {
            SearchResultItem::Quicklink { quicklink, .. } => assert_eq!(quicklink.keyword, "gh"),
            _ => panic!("expected quicklink"),
        }
    }

    #[test]
    fn quicklink_results_beyond_visible_rows_are_returned_for_scrolling() {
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
        assert_eq!(empty.sections[0].items.len(), 12);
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
        let capped_outcome = search_quicklinks("", &capped, NOW);
        assert_eq!(
            capped_outcome.sections[0].items.len(),
            QUICKLINK_RESULT_LIMIT
        );
    }

    #[test]
    fn fallback_search_engine_used_only_when_no_matches() {
        let mut items = sample();
        items.push({
            let mut fallback = ql("fb", "bing", "Bing 搜索", QuicklinkKind::Search, "https://bing.com/search?q={query}");
            fallback.is_fallback = true;
            fallback
        });
        let outcome = search_quicklinks("rust async book", &items, NOW);
        assert_eq!(outcome.sections.len(), 1);
        assert_eq!(outcome.sections[0].id, "quicklinks");
        match &outcome.sections[0].items[0] {
            SearchResultItem::Quicklink { quicklink, arg, .. } => {
                assert_eq!(quicklink.keyword, "bing");
                assert_eq!(arg.as_deref(), Some("rust async book"));
            }
            _ => panic!("expected fallback quicklink"),
        }
        // 有普通匹配时不出现兜底项
        let matched = search_quicklinks("git", &items, NOW);
        let has_fallback = matched.sections.iter().flat_map(|s| s.items.iter()).any(|item| match item {
            SearchResultItem::Quicklink { quicklink, arg, .. } => quicklink.is_fallback && arg.is_some(),
            _ => false,
        });
        assert!(!has_fallback);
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

}
