use crate::error::AppError;
use crate::theme::model::ThemeMaterial;

/// 按主题的材质提示配置启动器窗口：macOS 用 NSVisualEffectView vibrancy。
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
        Some(14.0),
    )
    .map_err(|e| AppError::Internal(format!("应用窗口材质失败：{e}")))
}

/// Windows 移植自 asyar：先做 DWM polish（去 WS_EX_LAYERED、原生圆角、重应用框架），
/// 再涂 Acrylic（Win10/Win11），失败回退 Mica（Win11）。
#[cfg(target_os = "windows")]
pub fn apply_launcher_material(
    window: &tauri::WebviewWindow,
    _material: ThemeMaterial,
) -> Result<(), AppError> {
    use window_vibrancy::{apply_acrylic, apply_mica};
    if let Ok(hwnd) = window.hwnd() {
        crate::platform::apply_dwm_polish(hwnd);
        crate::platform::apply_taskbar_exclusion(hwnd);
    }
    if apply_acrylic(window, Some((0, 0, 0, 0))).is_err() {
        apply_mica(window, None)
            .map_err(|e| AppError::Internal(format!("应用窗口材质失败：{e}")))?;
    }
    Ok(())
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub fn apply_launcher_material(
    _window: &tauri::WebviewWindow,
    _material: ThemeMaterial,
) -> Result<(), AppError> {
    Ok(())
}
