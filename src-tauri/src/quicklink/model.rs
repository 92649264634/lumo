use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "lowercase")]
pub enum QuicklinkKind {
    Search,
    Link,
    App,
    File,
    Command,
}

impl QuicklinkKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Search => "search",
            Self::Link => "link",
            Self::App => "app",
            Self::File => "file",
            Self::Command => "command",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "search" => Some(Self::Search),
            "link" => Some(Self::Link),
            "app" => Some(Self::App),
            "file" => Some(Self::File),
            "command" => Some(Self::Command),
            _ => None,
        }
    }
}

pub const SUPPORTED_OPEN_WITH: [&str; 3] = ["edge", "chrome", "firefox"];

/// 首次启动内置的 Quicklink 种子；固定 id 保证多设备同步时同一条目互相识别而不是重复插入。
pub struct SeedQuicklink {
    pub id: &'static str,
    pub alias: &'static str,
    pub title: &'static str,
    pub kind: QuicklinkKind,
    pub target: &'static str,
    /// 作为无匹配时的兜底搜索项（首次启动默认给 Google 搜索，可在设置里改）。
    pub is_fallback: bool,
}

pub const SEED_QUICKLINKS: [SeedQuicklink; 6] = [
    SeedQuicklink {
        id: "seed:gh",
        alias: "gh",
        title: "GitHub 搜索",
        kind: QuicklinkKind::Search,
        target: "https://github.com/search?q={query}",
        is_fallback: false,
    },
    SeedQuicklink {
        id: "seed:g",
        alias: "g",
        title: "Google 搜索",
        kind: QuicklinkKind::Search,
        target: "https://www.google.com/search?q={query}",
        is_fallback: true,
    },
    SeedQuicklink {
        id: "seed:bing",
        alias: "bing",
        title: "Bing 搜索",
        kind: QuicklinkKind::Search,
        target: "https://www.bing.com/search?q={query}",
        is_fallback: true,
    },
    SeedQuicklink {
        id: "seed:bd",
        alias: "bd",
        title: "百度搜索",
        kind: QuicklinkKind::Search,
        target: "https://www.baidu.com/s?wd={query}",
        is_fallback: true,
    },
    SeedQuicklink {
        id: "seed:mdn",
        alias: "mdn",
        title: "MDN 搜索",
        kind: QuicklinkKind::Search,
        target: "https://developer.mozilla.org/zh-CN/search?q={query}",
        is_fallback: false,
    },
    SeedQuicklink {
        id: "seed:ghu",
        alias: "ghu",
        title: "打开 GitHub",
        kind: QuicklinkKind::Link,
        target: "https://github.com",
        is_fallback: false,
    },
];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct Quicklink {
    pub id: String,
    /// 可选别名（旧称关键词）：用于参数模式触发与检索匹配
    pub alias: Option<String>,
    pub title: String,
    pub subtitle: Option<String>,
    pub icon: Option<String>,
    pub kind: QuicklinkKind,
    pub target: String,
    #[serde(default)]
    pub open_with: Option<String>,
    pub is_fallback: bool,
    pub sort_order: i64,
    pub use_count: i64,
    pub last_used_at: Option<i64>,
    pub hotkey: Option<String>,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct QuicklinkInput {
    #[serde(default, alias = "keyword")]
    pub alias: Option<String>,
    pub title: String,
    #[serde(default)]
    pub subtitle: Option<String>,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub hotkey: Option<String>,
    pub kind: QuicklinkKind,
    pub target: String,
    #[serde(default)]
    pub open_with: Option<String>,
}
