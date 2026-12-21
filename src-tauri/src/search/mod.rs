use serde::{Deserialize, Serialize};

use crate::quicklink::model::{Quicklink, QuicklinkKind};
use crate::quicklink::template;

const EMPTY_QUICKLINK_LIMIT: usize = 4;
const MATCH_QUICKLINK_LIMIT: usize = 5;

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

pub fn search_quicklinks(query: &str, quicklinks: &[Quicklink]) -> SearchOutcome {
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
    let matched: Vec<SearchResultItem> = if q.is_empty() {
        let mut items: Vec<&Quicklink> = quicklinks.iter().collect();
        items.sort_by(|a, b| {
            b.use_count
                .cmp(&a.use_count)
                .then_with(|| b.last_used_at.unwrap_or(0).cmp(&a.last_used_at.unwrap_or(0)))
                .then_with(|| a.sort_order.cmp(&b.sort_order))
        });
        items
            .into_iter()
            .take(EMPTY_QUICKLINK_LIMIT)
            .map(quicklink_item)
            .collect()
    } else {
        let mut scored: Vec<(u8, &Quicklink)> = quicklinks
            .iter()
            .filter_map(|ql| {
                let keyword = ql.keyword.to_lowercase();
                let title = ql.title.to_lowercase();
                if keyword.starts_with(&q) {
                    Some((3, ql))
                } else if title.contains(&q) {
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
    };

    SearchOutcome {
        mode: SearchMode::List,
        sections: quicklinks_section(matched),
        arg_quicklink: None,
        arg_text: None,
        arg_preview_url: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::quicklink::model::QuicklinkKind;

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

    #[test]
    fn longest_keyword_wins_in_arg_mode() {
        let items = sample();
        let outcome = search_quicklinks("gh rust", &items);
        assert_eq!(outcome.mode, SearchMode::Arg);
        assert_eq!(outcome.arg_quicklink.unwrap().keyword, "gh");
        assert_eq!(outcome.arg_text.as_deref(), Some("rust"));
        assert_eq!(
            outcome.arg_preview_url.as_deref(),
            Some("https://github.com/search?q=rust")
        );
        assert_eq!(outcome.sections.len(), 1);
        assert_eq!(outcome.sections[0].items.len(), 1);

        let g_outcome = search_quicklinks("g rust", &items);
        assert_eq!(g_outcome.arg_quicklink.unwrap().keyword, "g");
    }

    #[test]
    fn lists_matching_quicklinks_by_keyword_prefix_or_title() {
        let items = sample();
        let outcome = search_quicklinks("gh", &items);
        assert_eq!(outcome.mode, SearchMode::List);
        let links = &outcome.sections[0].items;
        assert_eq!(links.len(), 2);
        match &links[0] {
            SearchResultItem::Quicklink { quicklink, .. } => assert_eq!(quicklink.keyword, "gh"),
        }

        let by_title = search_quicklinks("google", &items);
        assert_eq!(by_title.sections[0].items.len(), 1);

        let none = search_quicklinks("zzz", &items);
        assert!(none.sections.is_empty());
    }

    #[test]
    fn empty_query_orders_by_usage_and_limits() {
        let mut items = sample();
        items[2].use_count = 9;
        let outcome = search_quicklinks("", &items);
        assert_eq!(outcome.mode, SearchMode::List);
        let listed = &outcome.sections[0].items;
        assert_eq!(listed.len(), 4);
        match &listed[0] {
            SearchResultItem::Quicklink { quicklink, .. } => assert_eq!(quicklink.keyword, "ghu"),
        }
    }
}
