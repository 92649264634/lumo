use super::model::{ResolvedTheme, ThemeBase, ThemeDefinition, ThemeMode, ThemeTokens};
use super::presets;

/// 合法性校验：`#rgb` / `#rgba` / `#rrggbb` / `#rrggbbaa` / `rgb(r, g, b)` / `rgba(r, g, b, a)`。
pub fn is_valid_color(value: &str) -> bool {
    let trimmed = value.trim();
    if let Some(hex) = trimmed.strip_prefix('#') {
        return matches!(hex.len(), 3 | 4 | 6 | 8) && hex.chars().all(|c| c.is_ascii_hexdigit());
    }
    if let Some(inner) = trimmed
        .strip_prefix("rgba(")
        .and_then(|rest| rest.strip_suffix(')'))
    {
        let parts: Vec<&str> = inner.split(',').map(str::trim).collect();
        return parts.len() == 4
            && parts[..3].iter().all(|part| part.parse::<u8>().is_ok())
            && parts[3]
                .parse::<f32>()
                .map(|alpha| (0.0..=1.0).contains(&alpha))
                .unwrap_or(false);
    }
    if let Some(inner) = trimmed
        .strip_prefix("rgb(")
        .and_then(|rest| rest.strip_suffix(')'))
    {
        let parts: Vec<&str> = inner.split(',').map(str::trim).collect();
        return parts.len() == 3 && parts.iter().all(|part| part.parse::<u8>().is_ok());
    }
    false
}

pub fn validate_tokens(tokens: &ThemeTokens) -> Result<(), String> {
    let fields: [(&str, &str); 8] = [
        ("背景底色", &tokens.bg_tint),
        ("主文字", &tokens.fg),
        ("次级文字", &tokens.fg_muted),
        ("弱文字", &tokens.fg_subtle),
        ("选中底色", &tokens.sel_bg),
        ("边框", &tokens.border),
        ("强调色", &tokens.accent),
        ("危险色", &tokens.danger),
    ];
    for (label, value) in fields {
        if !is_valid_color(value) {
            return Err(format!(
                "{label} 不是合法的颜色值（支持 #hex、rgb()、rgba()）：{value}"
            ));
        }
    }
    Ok(())
}

/// 解析当前生效主题：
/// - mode 决定深/浅基准（system 用系统当前明暗）
/// - 对应基准下找不到指定主题（被删/损坏/基准不符）时回退该基准的内置默认预设
/// - accent 覆盖在最终 token 上生效
pub fn resolve(
    mode: ThemeMode,
    system_base: ThemeBase,
    dark_theme_id: &str,
    light_theme_id: &str,
    accent: Option<&str>,
    themes: &[ThemeDefinition],
) -> ResolvedTheme {
    let base = match mode {
        ThemeMode::System => system_base,
        ThemeMode::Light => ThemeBase::Light,
        ThemeMode::Dark => ThemeBase::Dark,
    };
    let wanted_id = if base == ThemeBase::Light {
        light_theme_id
    } else {
        dark_theme_id
    };
    let theme = themes
        .iter()
        .find(|theme| theme.id == wanted_id && theme.base == base)
        .cloned()
        .unwrap_or_else(|| presets::fallback_theme(base));

    let mut tokens = theme.tokens.clone();
    let mut accent_overridden = false;
    if let Some(value) = accent {
        let trimmed = value.trim();
        if !trimmed.is_empty() && is_valid_color(trimmed) {
            tokens.accent = trimmed.to_string();
            accent_overridden = true;
        }
    }

    ResolvedTheme {
        theme_id: theme.id,
        name: theme.name,
        base,
        material: theme.material,
        tokens,
        accent_overridden,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::presets::builtin_themes;

    #[test]
    fn validates_color_formats() {
        assert!(is_valid_color("#2ec4b6"));
        assert!(is_valid_color("#fff"));
        assert!(is_valid_color("#2ec4b680"));
        assert!(is_valid_color("rgba(24, 24, 28, 0.55)"));
        assert!(is_valid_color("rgb(24, 24, 28)"));
        assert!(!is_valid_color("red"));
        assert!(!is_valid_color("#12"));
        assert!(!is_valid_color("rgba(24, 24, 28, 2)"));
        assert!(!is_valid_color("rgba(300, 24, 28, 0.5)"));
        assert!(!is_valid_color(""));
    }

    #[test]
    fn validate_tokens_reports_bad_field() {
        let mut theme = builtin_themes().remove(0);
        assert!(validate_tokens(&theme.tokens).is_ok());
        theme.tokens.accent = "not-a-color".into();
        let err = validate_tokens(&theme.tokens).unwrap_err();
        assert!(err.contains("强调色"), "unexpected error: {err}");
    }

    #[test]
    fn system_mode_follows_system_base() {
        let themes = builtin_themes();
        let dark = resolve(
            ThemeMode::System,
            ThemeBase::Dark,
            "builtin:noir",
            "builtin:frost",
            None,
            &themes,
        );
        assert_eq!(dark.theme_id, "builtin:noir");
        assert_eq!(dark.base, ThemeBase::Dark);

        let light = resolve(
            ThemeMode::System,
            ThemeBase::Light,
            "builtin:noir",
            "builtin:frost",
            None,
            &themes,
        );
        assert_eq!(light.theme_id, "builtin:frost");
        assert_eq!(light.base, ThemeBase::Light);
    }

    #[test]
    fn falls_back_when_theme_missing_or_base_mismatch() {
        let themes = builtin_themes();
        let missing = resolve(
            ThemeMode::Dark,
            ThemeBase::Dark,
            "custom:deleted",
            "builtin:frost",
            None,
            &themes,
        );
        assert_eq!(missing.theme_id, "builtin:noir");

        // light theme id pointed at a dark theme → fallback to light default
        let mismatch = resolve(
            ThemeMode::Light,
            ThemeBase::Dark,
            "builtin:noir",
            "builtin:noir",
            None,
            &themes,
        );
        assert_eq!(mismatch.theme_id, "builtin:frost");
    }

    #[test]
    fn builtin_presets_have_unique_ids_and_valid_tokens() {
        let themes = builtin_themes();
        let mut ids = std::collections::HashSet::new();
        for theme in &themes {
            assert!(theme.builtin, "{} 应为内置主题", theme.id);
            assert!(ids.insert(theme.id.clone()), "重复的主题 id：{}", theme.id);
            validate_tokens(&theme.tokens)
                .unwrap_or_else(|err| panic!("{} 颜色无效：{err}", theme.id));
        }
        let alfred = themes
            .iter()
            .find(|theme| theme.id == "builtin:alfred")
            .expect("缺少 builtin:alfred");
        assert_eq!(alfred.base, ThemeBase::Light);
        assert_eq!(alfred.tokens.sel_bg, "#5a1a77");
    }

    #[test]
    fn accent_override_applies_only_when_valid() {
        let themes = builtin_themes();
        let overridden = resolve(
            ThemeMode::Dark,
            ThemeBase::Dark,
            "builtin:midnight",
            "builtin:frost",
            Some("#ff8800"),
            &themes,
        );
        assert_eq!(overridden.tokens.accent, "#ff8800");
        assert!(overridden.accent_overridden);
        assert_eq!(overridden.theme_id, "builtin:midnight");

        let ignored = resolve(
            ThemeMode::Dark,
            ThemeBase::Dark,
            "builtin:midnight",
            "builtin:frost",
            Some("bogus"),
            &themes,
        );
        assert_eq!(ignored.tokens.accent, "#88c0d0");
        assert!(!ignored.accent_overridden);
    }
}
