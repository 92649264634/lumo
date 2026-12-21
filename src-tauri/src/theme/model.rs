use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "lowercase")]
pub enum ThemeBase {
    Dark,
    Light,
}

impl ThemeBase {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "dark" => Some(Self::Dark),
            "light" => Some(Self::Light),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMaterial {
    Hud,
    Popover,
    Sidebar,
    Window,
}

impl ThemeMaterial {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Hud => "hud",
            Self::Popover => "popover",
            Self::Sidebar => "sidebar",
            Self::Window => "window",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "hud" => Some(Self::Hud),
            "popover" => Some(Self::Popover),
            "sidebar" => Some(Self::Sidebar),
            "window" => Some(Self::Window),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    System,
    Light,
    Dark,
}

impl ThemeMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "system" => Some(Self::System),
            "light" => Some(Self::Light),
            "dark" => Some(Self::Dark),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ThemeTokens {
    pub bg_tint: String,
    pub fg: String,
    pub fg_muted: String,
    pub fg_subtle: String,
    pub sel_bg: String,
    pub border: String,
    pub accent: String,
    pub danger: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ThemeDefinition {
    pub id: String,
    pub name: String,
    pub base: ThemeBase,
    pub material: ThemeMaterial,
    pub tokens: ThemeTokens,
    pub builtin: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ResolvedTheme {
    pub theme_id: String,
    pub name: String,
    pub base: ThemeBase,
    pub material: ThemeMaterial,
    pub tokens: ThemeTokens,
    pub accent_overridden: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ThemeState {
    pub mode: ThemeMode,
    pub system_base: ThemeBase,
    pub dark_theme_id: String,
    pub light_theme_id: String,
    pub accent: Option<String>,
    pub active: ResolvedTheme,
    pub themes: Vec<ThemeDefinition>,
}

#[derive(Debug, Clone, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ThemePreferencesInput {
    pub mode: ThemeMode,
    pub dark_theme_id: String,
    pub light_theme_id: String,
    pub accent: Option<String>,
}

#[derive(Debug, Clone, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ThemeCustomInput {
    pub id: Option<String>,
    pub name: String,
    pub base: ThemeBase,
    pub material: ThemeMaterial,
    pub tokens: ThemeTokens,
}
