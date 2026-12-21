use crate::error::AppError;
use crate::theme::model::ThemeMaterial;

/// 按主题的材质提示配置启动器窗口（macOS NSVisualEffectView；其他平台回退为 CSS 底色）。
#[cfg(target_os = "macos")]
pub fn apply_launcher_material(
    window: &tauri::WebviewWindow,
    material: ThemeMaterial,
) -> Result<(), AppError> {
    use window_vibrancy::{
        apply_vibrancy, clear_vibrancy, NSVisualEffectMaterial, NSVisualEffectState,
    };
    let ns_material = match material {
        ThemeMaterial::Hud => NSVisualEffectMaterial::HudWindow,
        ThemeMaterial::Popover => NSVisualEffectMaterial::Popover,
        ThemeMaterial::Sidebar => NSVisualEffectMaterial::Sidebar,
        ThemeMaterial::Window => NSVisualEffectMaterial::WindowBackground,
    };
    // window-vibrancy 每次 apply 都会新增一个带 tag 的 NSVisualEffectView；
    // 先清掉旧的再应用，切换材质才不会叠多层。
    let _ = clear_vibrancy(window);
    apply_vibrancy(
        window,
        ns_material,
        Some(NSVisualEffectState::Active),
        Some(10.0),
    )
    .map_err(|e| AppError::Internal(format!("应用窗口材质失败：{e}")))
}

#[cfg(not(target_os = "macos"))]
pub fn apply_launcher_material(
    _window: &tauri::WebviewWindow,
    _material: ThemeMaterial,
) -> Result<(), AppError> {
    Ok(())
}
