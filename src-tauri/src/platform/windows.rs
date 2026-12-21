use std::path::Path;

use enigo::{Enigo, Key, KeyboardControllable};
use windows::core::PWSTR;
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_FORMAT, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

use crate::error::AppError;

pub fn is_accessibility_trusted() -> bool {
    true
}

pub fn prompt_accessibility_permission() -> bool {
    true
}

pub fn open_accessibility_settings() -> Result<(), AppError> {
    Ok(())
}

/// 当前前台应用的 (进程名, 可执行文件路径)。
pub fn frontmost_app() -> (Option<String>, Option<String>) {
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.is_invalid() {
            return (None, None);
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        let Ok(process_handle) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return (None, None);
        };
        let mut path_buf = [0u16; 1024];
        let mut path_len = path_buf.len() as u32;
        let _ = QueryFullProcessImageNameW(
            process_handle,
            PROCESS_NAME_FORMAT(0),
            PWSTR(path_buf.as_mut_ptr()),
            &mut path_len,
        );
        let _ = CloseHandle(process_handle);
        let path = String::from_utf16_lossy(&path_buf[..path_len as usize]);
        if path.is_empty() {
            return (None, None);
        }
        let name = Path::new(&path)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Unknown")
            .to_string();
        (Some(name), Some(path))
    }
}

pub fn post_paste_chord() {
    let mut enigo = Enigo::new();
    enigo.key_down(Key::Control);
    enigo.key_click(Key::Layout('v'));
    enigo.key_up(Key::Control);
}
