use std::ffi::c_void;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

extern "C" {
    fn dlopen(filename: *const std::os::raw::c_char, flag: std::os::raw::c_int) -> *mut c_void;
    fn dlsym(handle: *mut c_void, symbol: *const std::os::raw::c_char) -> *mut c_void;
}

/// Raycast / Alfred 同款机制：通过 SkyLight 私有 CGS API 立即启停系统符号热键（如 Spotlight）
fn cgs_symbol<T>(name: &'static [u8]) -> Option<T> {
    const RTLD_LAZY: std::os::raw::c_int = 1;
    let path = b"/System/Library/PrivateFrameworks/SkyLight.framework/SkyLight\0";
    let handle = unsafe { dlopen(path.as_ptr() as *const _, RTLD_LAZY) };
    if handle.is_null() {
        return None;
    }
    let addr = unsafe { dlsym(handle, name.as_ptr() as *const _) };
    if addr.is_null() {
        return None;
    }
    Some(unsafe { std::mem::transmute_copy(&addr) })
}

fn cgs_is_symbolic_hotkey_enabled(id: u32) -> Option<bool> {
    let func: unsafe extern "C" fn(u32) -> bool = cgs_symbol(b"CGSIsSymbolicHotKeyEnabled\0")?;
    Some(unsafe { func(id) })
}

fn cgs_set_symbolic_hotkey_enabled(id: u32, enabled: bool) -> bool {
    let Some(func) =
        cgs_symbol::<unsafe extern "C" fn(u32, bool)>(b"CGSSetSymbolicHotKeyEnabled\0")
    else {
        return false;
    };
    unsafe { func(id, enabled) };
    true
}

fn cgs_symbolic_hotkey_value(id: u32) -> Option<(i64, i64)> {
    let func: unsafe extern "C" fn(u32, *mut i32, *mut i32, *mut i32) -> i32 =
        cgs_symbol(b"CGSGetSymbolicHotKeyValue\0")?;
    let mut first: i32 = 0;
    let mut keycode: i32 = 0;
    let mut mods: i32 = 0;
    let result = unsafe { func(id, &mut first, &mut keycode, &mut mods) };
    if result != 0 {
        return None;
    }
    Some((keycode as i64, mods as i64))
}

use objc2_app_kit::{NSApplicationActivationOptions, NSRunningApplication, NSWorkspace};
use std::sync::atomic::{AtomicI32, Ordering};

use crate::error::AppError;

#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    fn AXIsProcessTrusted() -> bool;
}

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGEventCreateKeyboardEvent(
        source: *const c_void,
        virtual_key: u16,
        key_down: bool,
    ) -> *mut c_void;
    fn CGEventSetFlags(event: *mut c_void, flags: u64);
    fn CGEventPost(tap: u32, event: *mut c_void);
    fn CGEventPostToPid(pid: i32, event: *mut c_void);
    fn CFRelease(cf: *const c_void);
}

const K_CG_HID_EVENT_TAP: u32 = 0;
const K_CG_EVENT_FLAG_MASK_COMMAND: u64 = 0x0010_0000;
const VIRTUAL_KEY_V: u16 = 9;

pub fn is_accessibility_trusted() -> bool {
    unsafe { AXIsProcessTrusted() }
}

/// 请求辅助功能权限：触发系统弹窗并把应用登记进「隐私与安全性 → 辅助功能」列表。
/// 未授权时系统会提示用户前往系统设置勾选；返回当前是否已授权。
pub fn prompt_accessibility_permission() -> bool {
    #[link(name = "ApplicationServices", kind = "framework")]
    extern "C" {
        static kAXTrustedCheckOptionPrompt: *const c_void;
        fn AXIsProcessTrustedWithOptions(options: *const c_void) -> bool;
    }
    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        static kCFBooleanTrue: *const c_void;
        static kCFTypeDictionaryKeyCallBacks: *const c_void;
        static kCFTypeDictionaryValueCallBacks: *const c_void;
        fn CFDictionaryCreate(
            allocator: *const c_void,
            keys: *const *const c_void,
            values: *const *const c_void,
            num_values: isize,
            key_callbacks: *const c_void,
            value_callbacks: *const c_void,
        ) -> *const c_void;
        fn CFRelease(cf: *const c_void);
    }
    unsafe {
        let keys = [kAXTrustedCheckOptionPrompt];
        let values = [kCFBooleanTrue];
        let options = CFDictionaryCreate(
            std::ptr::null(),
            keys.as_ptr(),
            values.as_ptr(),
            1,
            kCFTypeDictionaryKeyCallBacks,
            kCFTypeDictionaryValueCallBacks,
        );
        if options.is_null() {
            return AXIsProcessTrusted();
        }
        let trusted = AXIsProcessTrustedWithOptions(options);
        CFRelease(options);
        trusted
    }
}

pub fn open_accessibility_settings() -> Result<(), AppError> {
    let _ = prompt_accessibility_permission();
    std::process::Command::new("open")
        .arg("x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility")
        .spawn()
        .map_err(|e| AppError::Internal(format!("打开系统设置失败：{e}")))?;
    Ok(())
}

/// 当前前台应用的 (名称, bundle id)。
pub fn frontmost_app() -> (Option<String>, Option<String>) {
    let workspace = NSWorkspace::sharedWorkspace();
    match workspace.frontmostApplication() {
        Some(app) => (
            app.localizedName().map(|s| s.to_string()),
            app.bundleIdentifier().map(|s| s.to_string()),
        ),
        None => (None, None),
    }
}

pub fn get_frontmost_app_pid() -> Option<i32> {
    let workspace = NSWorkspace::sharedWorkspace();
    workspace
        .frontmostApplication()
        .map(|app| app.processIdentifier())
}

/// 记住唤起剪贴板窗口前的前台应用 PID，粘贴时用于把焦点还回该应用。
static PREVIOUS_APP_PID: AtomicI32 = AtomicI32::new(0);

pub fn remember_frontmost_app() {
    if let Some(pid) = get_frontmost_app_pid() {
        let self_pid = std::process::id() as i32;
        if pid > 0 && pid != self_pid {
            PREVIOUS_APP_PID.store(pid, Ordering::SeqCst);
        } else {
            // 前台已是 Lumo 自己（如格式化窗口），必须清空旧值，避免把 ⌘V 误投给更早的外部应用
            PREVIOUS_APP_PID.store(0, Ordering::SeqCst);
        }
    } else {
        PREVIOUS_APP_PID.store(0, Ordering::SeqCst);
    }
}

pub fn previous_app_pid() -> Option<i32> {
    let pid = PREVIOUS_APP_PID.load(Ordering::SeqCst);
    (pid > 0).then_some(pid)
}

/// 激活指定应用，确保模拟粘贴时原应用重新成为前台、拿到输入焦点。
pub fn activate_application(pid: i32) -> bool {
    let Some(app) = NSRunningApplication::runningApplicationWithProcessIdentifier(pid) else {
        return false;
    };
    app.activateWithOptions(NSApplicationActivationOptions::ActivateAllWindows)
}

/// 全局发布 Cmd+V。必须显式给 CGEvent 设置 Command flag：
/// enigo 在 macOS 下 `key_down(Key::Meta)` + `Key::Layout('v')` 的修饰键可能丢失，
/// 退化为向前台输入裸字符 `v`。
pub fn post_paste_chord() {
    unsafe {
        for key_down in [true, false] {
            let event = CGEventCreateKeyboardEvent(std::ptr::null(), VIRTUAL_KEY_V, key_down);
            if event.is_null() {
                return;
            }
            CGEventSetFlags(event, K_CG_EVENT_FLAG_MASK_COMMAND);
            CGEventPost(K_CG_HID_EVENT_TAP, event);
            CFRelease(event);
        }
    }
}

/// 直接把 Cmd+<key> 投递到指定 PID（asyar 同款实现，不依赖前台焦点）。
pub fn post_key_chord_to_pid(pid: i32, virtual_key: u16, cg_event_flags: u64) {
    unsafe {
        for key_down in [true, false] {
            let event = CGEventCreateKeyboardEvent(std::ptr::null(), virtual_key, key_down);
            if event.is_null() {
                return;
            }
            CGEventSetFlags(event, cg_event_flags);
            CGEventPostToPid(pid, event);
            CFRelease(event);
        }
    }
}

fn symbolic_key_token(keycode: i64) -> Option<&'static str> {
    match keycode {
        49 => Some("Space"),
        36 => Some("Enter"),
        48 => Some("Tab"),
        53 => Some("Escape"),
        51 => Some("Backspace"),
        0 => Some("KeyA"),
        1 => Some("KeyS"),
        2 => Some("KeyD"),
        3 => Some("KeyF"),
        4 => Some("KeyH"),
        5 => Some("KeyG"),
        6 => Some("KeyZ"),
        7 => Some("KeyX"),
        8 => Some("KeyC"),
        9 => Some("KeyV"),
        11 => Some("KeyB"),
        12 => Some("KeyQ"),
        13 => Some("KeyW"),
        14 => Some("KeyE"),
        15 => Some("KeyR"),
        16 => Some("KeyY"),
        17 => Some("KeyT"),
        18 => Some("Digit1"),
        19 => Some("Digit2"),
        20 => Some("Digit3"),
        21 => Some("Digit4"),
        22 => Some("Digit6"),
        23 => Some("Digit5"),
        25 => Some("Digit9"),
        26 => Some("Digit7"),
        28 => Some("Digit8"),
        29 => Some("Digit0"),
        123 => Some("ArrowLeft"),
        124 => Some("ArrowRight"),
        125 => Some("ArrowDown"),
        126 => Some("ArrowUp"),
        122 => Some("F1"),
        120 => Some("F2"),
        99 => Some("F3"),
        118 => Some("F4"),
        96 => Some("F5"),
        97 => Some("F6"),
        98 => Some("F7"),
        100 => Some("F8"),
        101 => Some("F9"),
        109 => Some("F10"),
        103 => Some("F11"),
        111 => Some("F12"),
        _ => None,
    }
}

fn temp_hotkey_plist_path() -> std::path::PathBuf {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    std::env::temp_dir().join(format!("lumo-hotkeys-{}-{stamp}.plist", std::process::id()))
}

fn export_symbolic_hotkeys_json() -> Result<serde_json::Value, AppError> {
    let path = temp_hotkey_plist_path();
    let export = Command::new("/usr/bin/defaults")
        .args(["export", "com.apple.symbolichotkeys", "-"])
        .output()
        .map_err(|e| AppError::Internal(format!("读取 macOS 快捷键配置失败：{e}")))?;
    if !export.status.success() {
        return Err(AppError::Internal("读取 macOS 快捷键配置失败".into()));
    }
    std::fs::write(&path, &export.stdout)?;
    let convert = Command::new("/usr/bin/plutil")
        .args(["-convert", "json", "-o", "-", &path.to_string_lossy()])
        .output()
        .map_err(|e| AppError::Internal(format!("解析 macOS 快捷键配置失败：{e}")))?;
    let _ = std::fs::remove_file(&path);
    if !convert.status.success() {
        return Err(AppError::Internal("解析 macOS 快捷键配置失败".into()));
    }
    serde_json::from_slice(&convert.stdout)
        .map_err(|e| AppError::Internal(format!("解析 macOS 快捷键配置失败：{e}")))
}

/// 读取 macOS Spotlight（聚焦搜索）当前生效的系统快捷键（全球通用 accelerator）。
pub fn system_spotlight_hotkey() -> Option<String> {
    let json = export_symbolic_hotkeys_json().ok();
    let entry = json
        .as_ref()
        .and_then(|value| value.get("AppleSymbolicHotKeys"))
        .and_then(|hotkeys| hotkeys.get("64"));
    let plist_enabled = entry
        .and_then(|item| item.get("enabled"))
        .and_then(|value| value.as_bool());
    // CGS 状态才是当前会话真正生效的开关；plist 可能滞后
    let enabled = cgs_is_symbolic_hotkey_enabled(64).or(plist_enabled)?;
    if !enabled {
        return None;
    }
    let (keycode, mods) = cgs_symbolic_hotkey_value(64).or_else(|| {
        let parameters = entry?.get("value")?.get("parameters")?.as_array()?;
        Some((parameters.get(1)?.as_i64()?, parameters.get(2)?.as_i64()?))
    })?;
    let key = symbolic_key_token(keycode)?;
    let mut parts: Vec<&str> = Vec::new();
    if mods & 262_144 != 0 {
        parts.push("Control");
    }
    if mods & 524_288 != 0 {
        parts.push("Alt");
    }
    if mods & 131_072 != 0 {
        parts.push("Shift");
    }
    if mods & 1_048_576 != 0 {
        parts.push("Command");
    }
    parts.push(key);
    Some(parts.join("+"))
}

/// 关闭 macOS Spotlight 的系统快捷键（与 Raycast 的 Replace Spotlight 同机制）。
pub fn disable_spotlight_hotkey() -> Result<(), AppError> {
    // 1) 立即通过 SkyLight CGS API 关闭当前会话的 Spotlight 符号热键（Raycast 同款）
    if !cgs_set_symbolic_hotkey_enabled(64, false) {
        log::warn!("CGSSetSymbolicHotKeyEnabled unavailable; falling back to plist only");
    }
    // 2) 同步持久化到 com.apple.symbolichotkeys，重启后保持关闭
    let path = temp_hotkey_plist_path();
    let export = Command::new("/usr/bin/defaults")
        .args(["export", "com.apple.symbolichotkeys", "-"])
        .output()
        .map_err(|e| AppError::Internal(format!("读取 macOS 快捷键配置失败：{e}")))?;
    if !export.status.success() {
        return Err(AppError::Internal("读取 macOS 快捷键配置失败".into()));
    }
    std::fs::write(&path, &export.stdout)?;
    let replace = Command::new("/usr/bin/plutil")
        .args([
            "-replace",
            "AppleSymbolicHotKeys.64.enabled",
            "-bool",
            "NO",
            &path.to_string_lossy(),
        ])
        .output()
        .map_err(|e| AppError::Internal(format!("修改 Spotlight 快捷键失败：{e}")))?;
    if !replace.status.success() {
        let _ = std::fs::remove_file(&path);
        return Err(AppError::Internal("修改 Spotlight 快捷键失败".into()));
    }
    let import = Command::new("/usr/bin/defaults")
        .args([
            "import",
            "com.apple.symbolichotkeys",
            &path.to_string_lossy(),
        ])
        .output()
        .map_err(|e| AppError::Internal(format!("写入 Spotlight 快捷键失败：{e}")))?;
    let _ = std::fs::remove_file(&path);
    if !import.status.success() {
        return Err(AppError::Internal("写入 Spotlight 快捷键失败".into()));
    }
    log::info!("macOS Spotlight symbolic hotkey disabled (CGS + plist)");
    Ok(())
}

/// 读取应用真实图标并转换为 64×64 PNG 的 data URL（NSWorkspace + NSBitmapImageRep）。
pub fn app_icon_data_url(path: &str) -> Option<String> {
    use base64::Engine;
    let png = extract_app_icon_png(path)?;
    Some(format!(
        "data:image/png;base64,{}",
        base64::engine::general_purpose::STANDARD.encode(png)
    ))
}

fn extract_app_icon_png(path: &str) -> Option<Vec<u8>> {
    use objc2::AnyThread;
    use objc2_app_kit::{
        NSBitmapImageFileType, NSBitmapImageRep, NSCompositingOperation, NSDeviceRGBColorSpace,
        NSGraphicsContext, NSWorkspace,
    };
    use objc2_foundation::{NSDictionary, NSPoint, NSRect, NSSize, NSString};

    let workspace = NSWorkspace::sharedWorkspace();
    let image = workspace.iconForFile(&NSString::from_str(path));
    let size = 64isize;
    let rep = unsafe {
        NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bytesPerRow_bitsPerPixel(
            NSBitmapImageRep::alloc(),
            std::ptr::null_mut(),
            size,
            size,
            8,
            4,
            true,
            false,
            NSDeviceRGBColorSpace,
            0,
            0,
        )?
    };
    let context = NSGraphicsContext::graphicsContextWithBitmapImageRep(&rep)?;
    NSGraphicsContext::saveGraphicsState_class();
    NSGraphicsContext::setCurrentContext(Some(&context));
    let rect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(64.0, 64.0));
    image.drawInRect_fromRect_operation_fraction(
        rect,
        NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(0.0, 0.0)),
        NSCompositingOperation::Copy,
        1.0,
    );
    NSGraphicsContext::restoreGraphicsState_class();
    let empty = NSDictionary::new();
    let data =
        unsafe { rep.representationUsingType_properties(NSBitmapImageFileType::PNG, &empty) }?;
    Some(data.to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore]
    fn extracts_app_icon_png() {
        let url = app_icon_data_url("/System/Applications/Calculator.app")
            .expect("icon should be extracted");
        assert!(url.starts_with("data:image/png;base64,"));
        println!("icon data url length: {}", url.len());
    }
}
