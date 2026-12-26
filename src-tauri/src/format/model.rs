use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "lowercase")]
pub enum FormatToolKind {
    Json,
    Yaml,
}

impl FormatToolKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Json => "JSON",
            Self::Yaml => "YAML",
        }
    }

    pub fn usage_key(self) -> &'static str {
        match self {
            Self::Json => "format:json",
            Self::Yaml => "format:yaml",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct FormatConfig {
    pub indent: String,
    pub yaml_indent: String,
    pub array_layout: String,
    pub sort_keys: bool,
    pub repair: bool,
    pub trailing_newline: bool,
    pub yaml_keep_comments: bool,
    pub json_view: String,
}

impl Default for FormatConfig {
    fn default() -> Self {
        Self {
            indent: "2".into(),
            yaml_indent: "2".into(),
            array_layout: "multiline".into(),
            sort_keys: false,
            repair: true,
            trailing_newline: false,
            yaml_keep_comments: true,
            json_view: "text".into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct FormatRequest {
    pub kind: FormatToolKind,
    pub input: String,
    pub minify: bool,
    pub config: FormatConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct FormatResult {
    pub output: String,
    /// 修复模式实际处理的项目，如「尾逗号 ×1」。
    pub fix_notes: Vec<String>,
    pub message: String,
}

pub fn indent_unit(raw: &str) -> String {
    match raw {
        "4" => "    ".into(),
        "tab" => "\t".into(),
        _ => "  ".into(),
    }
}
