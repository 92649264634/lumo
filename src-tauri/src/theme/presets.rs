use super::model::{ThemeBase, ThemeDefinition, ThemeMaterial, ThemeTokens};

#[allow(clippy::too_many_arguments)]
fn tokens(
    bg_tint: &str,
    fg: &str,
    fg_muted: &str,
    fg_subtle: &str,
    sel_bg: &str,
    border: &str,
    accent: &str,
    danger: &str,
) -> ThemeTokens {
    ThemeTokens {
        bg_tint: bg_tint.into(),
        fg: fg.into(),
        fg_muted: fg_muted.into(),
        fg_subtle: fg_subtle.into(),
        sel_bg: sel_bg.into(),
        border: border.into(),
        accent: accent.into(),
        danger: danger.into(),
    }
}

pub fn default_id_for(base: ThemeBase) -> &'static str {
    match base {
        ThemeBase::Dark => "builtin:noir",
        ThemeBase::Light => "builtin:frost",
    }
}

pub fn builtin_themes() -> Vec<ThemeDefinition> {
    vec![
        ThemeDefinition {
            id: "builtin:noir".into(),
            name: "墨黑".into(),
            base: ThemeBase::Dark,
            material: ThemeMaterial::Hud,
            tokens: tokens(
                "rgba(16, 18, 25, 0.58)",
                "rgba(255, 255, 255, 0.95)",
                "rgba(226, 232, 245, 0.66)",
                "rgba(226, 232, 245, 0.40)",
                "rgba(150, 178, 255, 0.11)",
                "rgba(186, 202, 255, 0.13)",
                "#2ec4b6",
                "#ff5f56",
            ),
            builtin: true,
        },
        ThemeDefinition {
            id: "builtin:frost".into(),
            name: "月白".into(),
            base: ThemeBase::Light,
            material: ThemeMaterial::Popover,
            tokens: tokens(
                "rgba(247, 249, 252, 0.72)",
                "rgba(16, 20, 30, 0.90)",
                "rgba(16, 20, 30, 0.58)",
                "rgba(16, 20, 30, 0.40)",
                "rgba(24, 34, 56, 0.07)",
                "rgba(24, 34, 56, 0.10)",
                "#149e91",
                "#d93025",
            ),
            builtin: true,
        },
        ThemeDefinition {
            id: "builtin:midnight".into(),
            name: "午夜蓝".into(),
            base: ThemeBase::Dark,
            material: ThemeMaterial::Hud,
            tokens: tokens(
                "rgba(20, 26, 40, 0.62)",
                "rgba(232, 238, 247, 0.95)",
                "rgba(200, 214, 232, 0.65)",
                "rgba(190, 205, 225, 0.40)",
                "rgba(160, 200, 230, 0.14)",
                "rgba(160, 200, 230, 0.14)",
                "#88c0d0",
                "#ff5c5c",
            ),
            builtin: true,
        },
        ThemeDefinition {
            id: "builtin:sand".into(),
            name: "暖砂".into(),
            base: ThemeBase::Dark,
            material: ThemeMaterial::Hud,
            tokens: tokens(
                "rgba(42, 34, 27, 0.62)",
                "rgba(245, 238, 228, 0.95)",
                "rgba(230, 216, 198, 0.65)",
                "rgba(225, 210, 190, 0.40)",
                "rgba(255, 225, 180, 0.10)",
                "rgba(255, 225, 180, 0.14)",
                "#e8a64d",
                "#ff5f52",
            ),
            builtin: true,
        },
        ThemeDefinition {
            id: "builtin:graphite".into(),
            name: "石墨".into(),
            base: ThemeBase::Dark,
            material: ThemeMaterial::Hud,
            tokens: tokens(
                "rgba(16, 16, 18, 0.68)",
                "rgba(255, 255, 255, 0.92)",
                "rgba(235, 235, 240, 0.60)",
                "rgba(235, 235, 240, 0.36)",
                "rgba(255, 255, 255, 0.08)",
                "rgba(255, 255, 255, 0.10)",
                "#c9c9ce",
                "#ff453a",
            ),
            builtin: true,
        },
        ThemeDefinition {
            id: "builtin:dusk".into(),
            name: "暮紫".into(),
            base: ThemeBase::Dark,
            material: ThemeMaterial::Hud,
            tokens: tokens(
                "rgba(30, 26, 46, 0.62)",
                "rgba(242, 238, 252, 0.95)",
                "rgba(220, 212, 242, 0.65)",
                "rgba(210, 202, 235, 0.40)",
                "rgba(196, 181, 253, 0.14)",
                "rgba(196, 181, 253, 0.14)",
                "#c4b5fd",
                "#ff5f6d",
            ),
            builtin: true,
        },
        ThemeDefinition {
            id: "builtin:mist".into(),
            name: "晨雾".into(),
            base: ThemeBase::Light,
            material: ThemeMaterial::Popover,
            tokens: tokens(
                "rgba(240, 244, 248, 0.74)",
                "rgba(24, 32, 42, 0.9)",
                "rgba(24, 32, 42, 0.6)",
                "rgba(24, 32, 42, 0.4)",
                "rgba(30, 64, 100, 0.08)",
                "rgba(30, 64, 100, 0.12)",
                "#3b82f6",
                "#dc2626",
            ),
            builtin: true,
        },
        // Alfred 经典浅色主题（参照 Alfred 默认浅色外观取色）：浅灰窗口、灰色圆角搜索框、
        // 黑色文字、紫色选中条配白字与紫色强调
        ThemeDefinition {
            id: "builtin:alfred".into(),
            name: "Alfred".into(),
            base: ThemeBase::Light,
            material: ThemeMaterial::Popover,
            tokens: tokens(
                "rgba(237, 237, 237, 0.94)",
                "#191919",
                "rgba(25, 25, 25, 0.58)",
                "rgba(25, 25, 25, 0.40)",
                "#5a1a77",
                "rgba(0, 0, 0, 0.10)",
                "#5a1a77",
                "#d70015",
            ),
            builtin: true,
        },
    ]
}

pub fn fallback_theme(base: ThemeBase) -> ThemeDefinition {
    let id = default_id_for(base);
    builtin_themes()
        .into_iter()
        .find(|theme| theme.id == id)
        .expect("default builtin theme must exist")
}
