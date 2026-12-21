use std::ffi::c_void;

use enigo::{Enigo, Key, KeyboardControllable};
use objc2_app_kit::NSWorkspace;

use crate::error::AppError;

#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    fn AXIsProcessTrusted() -> bool;
}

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


pub fn post_paste_chord() {
    post_key_chord_via_enigo(Key::Meta, 'v');
}

pub fn post_key_chord_via_enigo(modifier: Key, key_char: char) {
    let mut enigo = Enigo::new();
    enigo.key_down(modifier);
    enigo.key_click(Key::Layout(key_char));
    enigo.key_up(modifier);
}

/// 直接把 Cmd+<key> 投递到指定 PID（asyar 同款实现，不依赖前台焦点）。
pub fn post_key_chord_to_pid(pid: i32, virtual_key: u16, cg_event_flags: u64) {
    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGEventCreateKeyboardEvent(
            source: *const c_void,
            virtual_key: u16,
            key_down: bool,
        ) -> *mut c_void;
        fn CGEventSetFlags(event: *mut c_void, flags: u64);
        fn CGEventPostToPid(pid: i32, event: *mut c_void);
        fn CFRelease(cf: *const c_void);
    }

    unsafe {
        let down = CGEventCreateKeyboardEvent(std::ptr::null(), virtual_key, true);
        if down.is_null() {
            return;
        }
        CGEventSetFlags(down, cg_event_flags);
        CGEventPostToPid(pid, down);
        CFRelease(down);

        let up = CGEventCreateKeyboardEvent(std::ptr::null(), virtual_key, false);
        if up.is_null() {
            return;
        }
        CGEventSetFlags(up, cg_event_flags);
        CGEventPostToPid(pid, up);
        CFRelease(up);
    }
}
