use serde::{Deserialize, Serialize};

use crate::clipboard::model::{ClipboardItem, ClipboardKind};
use crate::quicklink::model::{Quicklink, QuicklinkKind};
use crate::quicklink::template;

const EMPTY_QUICKLINK_LIMIT: usize = 4;
const MATCH_QUICKLINK_LIMIT: usize = 5;
const EMPTY_CLIPBOARD_LIMIT: usize = 4;
const MATCH_CLIPBOARD_LIMIT: usize = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "lowercase")]
pub enum SearchMode {
    List,
    Arg,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum SearchResultItem {
    Quicklink { id: String, quicklink: Quicklink },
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

fn matched_quicklinks(q: &str, quicklinks: &[Quicklink]) -> Vec<SearchResultItem> {
    if q.is_empty() {
        let mut items: Vec<&Quicklink> = quicklinks.iter().collect();
        items.sort_by(|a, b| {
            b.use_count
                .cmp(&a.use_count)
                .then_with(|| b.last_used_at.unwrap_or(0).cmp(&a.last_used_at.unwrap_or(0)))
                .then_with(|| a.sort_order.cmp(&b.sort_order))
        });
        return items
            .into_iter()
            .take(EMPTY_QUICKLINK_LIMIT)
            .map(quicklink_item)
            .collect();
    }

    let mut scored: Vec<(u8, &Quicklink)> = quicklinks
        .iter()
        .filter_map(|ql| {
            let keyword = ql.keyword.to_lowercase();
            let title = ql.title.to_lowercase();
            if keyword.starts_with(q) {
                Some((3, ql))
            } else if title.contains(q) {
                Some((2, ql))
            } else {
                None
            }
        })
        .collect();
    scored.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then_with(|| b.1.use_count.cmp(&a.1.use_count))
            .then_with(|| a.1.title.cmp(&b.1.title))
    });
    scored
        .into_iter()
        .take(MATCH_QUICKLINK_LIMIT)
        .map(|(_, ql)| quicklink_item(ql))
        .collect()
}

fn matched_clipboard(q: &str, clipboard: &[ClipboardItem]) -> Vec<SearchResultItem> {
    let mut items: Vec<&ClipboardItem> = clipboard.iter().collect();
    items.sort_by(|a, b| {
        b.pinned
            .cmp(&a.pinned)
            .then_with(|| b.created_at.cmp(&a.created_at))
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

pub fn search_all(
    query: &str,
    quicklinks: &[Quicklink],
    clipboard: &[ClipboardItem],
) -> SearchOutcome {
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
    let quick_items = matched_quicklinks(&q, quicklinks);
    let clip_items = matched_clipboard(&q, clipboard);

    let quick_section = if quick_items.is_empty() {
        None
    } else {
        Some(SearchSection {
            id: "quicklinks".into(),
            title: "QUICKLINKS".into(),
            items: quick_items,
        })
    };
    let clip_section = if clip_items.is_empty() {
        None
    } else {
        Some(SearchSection {
            id: "clipboard".into(),
            title: "CLIPBOARD".into(),
            items: clip_items,
        })
    };

    // 空查询：最近剪贴板在前、Quicklink 在后；有查询词：Quicklink 优先
    let mut sections = Vec::new();
    if q.is_empty() {
        if let Some(section) = clip_section {
            sections.push(section);
        }
        if let Some(section) = quick_section {
            sections.push(section);
        }
    } else {
        if let Some(section) = quick_section {
            sections.push(section);
        }
        if let Some(section) = clip_section {
            sections.push(section);
        }
    }

    SearchOutcome {
        mode: SearchMode::List,
        sections,
        arg_quicklink: None,
        arg_text: None,
        arg_preview_url: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clipboard::model::ClipboardKind;

    fn ql(id: &str, keyword: &str, title: &str, kind: QuicklinkKind, target: &str) -> Quicklink {
        Quicklink {
            id: id.into(),
            keyword: keyword.into(),
            title: title.into(),
            subtitle: None,
            icon: None,
            kind,
            target: target.into(),
            is_fallback: false,
            sort_order: 0,
            use_count: 0,
            last_used_at: None,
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
    fn longest_keyword_wins_in_arg_mode_and_excludes_clipboard() {
        let items = sample();
        let clips = vec![clip_text(1, "gh rust", 100, false)];
        let outcome = search_all("gh rust", &items, &clips);
        assert_eq!(outcome.mode, SearchMode::Arg);
        assert_eq!(outcome.arg_quicklink.unwrap().keyword, "gh");
        assert_eq!(outcome.arg_text.as_deref(), Some("rust"));
        assert_eq!(
            outcome.arg_preview_url.as_deref(),
            Some("https://github.com/search?q=rust")
        );
        assert_eq!(outcome.sections.len(), 1);
        assert_eq!(outcome.sections[0].items.len(), 1);

        let g_outcome = search_all("g rust", &items, &clips);
        assert_eq!(g_outcome.arg_quicklink.unwrap().keyword, "g");
    }

    #[test]
    fn lists_matching_quicklinks_by_keyword_prefix_or_title() {
        let items = sample();
        let outcome = search_all("gh", &items, &[]);
        assert_eq!(outcome.mode, SearchMode::List);
        let links = &outcome.sections[0].items;
        assert_eq!(links.len(), 2);
        match &links[0] {
            SearchResultItem::Quicklink { quicklink, .. } => assert_eq!(quicklink.keyword, "gh"),
            SearchResultItem::Clipboard { .. } => panic!("expected quicklink"),
        }

        let by_title = search_all("google", &items, &[]);
        assert_eq!(by_title.sections[0].items.len(), 1);

        let none = search_all("zzz", &items, &[]);
        assert!(none.sections.is_empty());
    }

    #[test]
    fn empty_query_orders_clipboard_first_then_quicklinks() {
        let mut items = sample();
        items[2].use_count = 9;
        let clips = vec![
            clip_text(1, "older", 100, false),
            clip_text(2, "newer", 200, false),
            clip_text(3, "pinned", 50, true),
        ];
        let outcome = search_all("", &items, &clips);
        assert_eq!(outcome.mode, SearchMode::List);
        assert_eq!(outcome.sections.len(), 2);
        assert_eq!(outcome.sections[0].id, "clipboard");
        assert_eq!(outcome.sections[1].id, "quicklinks");

        let clip_ids: Vec<String> = outcome.sections[0]
            .items
            .iter()
            .map(|item| match item {
                SearchResultItem::Clipboard { id, .. } => id.clone(),
                _ => panic!("expected clipboard"),
            })
            .collect();
        assert_eq!(clip_ids, vec!["clip:3", "clip:2", "clip:1"], "pinned first then newest");

        match &outcome.sections[1].items[0] {
            SearchResultItem::Quicklink { quicklink, .. } => assert_eq!(quicklink.keyword, "ghu"),
            _ => panic!("expected quicklink"),
        }
    }

    #[test]
    fn query_orders_quicklinks_first_and_matches_clipboard_text_and_image() {
        let items = sample();
        let clips = vec![
            clip_text(1, "git rebase -i origin/main", 100, false),
            clip_text(2, "pnpm tauri dev", 200, false),
            clip_image(3, 300),
        ];
        let outcome = search_all("git", &items, &clips);
        assert_eq!(outcome.sections[0].id, "quicklinks", "GitHub 搜索 title contains git");
        assert_eq!(outcome.sections[1].id, "clipboard");
        assert_eq!(outcome.sections[1].items.len(), 1);

        let by_text = search_all("rebase", &items, &clips);
        assert_eq!(by_text.sections.len(), 1);
        assert_eq!(by_text.sections[0].id, "clipboard");

        let by_image = search_all("图片", &items, &clips);
        assert_eq!(by_image.sections.len(), 1);
        assert_eq!(by_image.sections[0].items.len(), 1);

        let by_source = search_all("screenshot", &items, &clips);
        assert_eq!(by_source.sections[0].items.len(), 1);
    }
}
