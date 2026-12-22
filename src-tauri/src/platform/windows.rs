use std::path::Path;

use enigo::{Enigo, Key, KeyboardControllable};
use windows::core::PWSTR;
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Dwm::{
    DwmSetWindowAttribute, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
};
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_FORMAT, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, GetWindowLongPtrW, GetWindowLongW, GetWindowThreadProcessId,
    SetWindowLongPtrW, SetWindowLongW, SetWindowPos, GWL_EXSTYLE, GWL_STYLE, SC_KEYMENU,
    SWP_FRAMECHANGED, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, WM_NCDESTROY, WM_SYSCHAR,
    WM_SYSCOMMAND, WS_EX_LAYERED, WS_EX_TOOLWINDOW, WS_POPUP,
};

use crate::error::AppError;

/// 移植自 asyar-platform `apply_dwm_polish`：去掉 WS_EX_LAYERED 让 DWM 接管背景，
/// 设 WS_POPUP 并用 DWM 原生圆角（Win11），再重新应用窗口框架。
pub fn apply_dwm_polish(hwnd: HWND) {
    unsafe {
        let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex_style & !(WS_EX_LAYERED.0 as isize));

        let style = GetWindowLongW(hwnd, GWL_STYLE);
        SetWindowLongW(hwnd, GWL_STYLE, style | WS_POPUP.0 as i32);

        let corner_pref = DWMWCP_ROUND;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &corner_pref as *const _ as *const _,
            std::mem::size_of_val(&corner_pref) as u32,
        );

        let _ = SetWindowPos(
            hwnd,
            None,
            0,
            0,
            0,
            0,
            SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER,
        );
    }
}

/// 移植自 asyar-platform `apply_taskbar_exclusion`：WS_EX_TOOLWINDOW 让窗口不进任务栏与 Alt+Tab。
pub fn apply_taskbar_exclusion(hwnd: HWND) {
    unsafe {
        let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex_style | WS_EX_TOOLWINDOW.0 as isize);
    }
}

const RECORD_MENU_SUBCLASS_ID: usize = 0x4C55_4D4F;

/// 录制快捷键时吞掉系统菜单（Alt+Space / F10）：这些系统键在到达 WebView2 之前就被
/// Windows 拦截，JS 捕获阶段监听拦不到，只能在窗口过程这里兜底。
pub fn suppress_system_menu_on_record(hwnd: HWND) {
    unsafe {
        let _ = SetWindowSubclass(hwnd, Some(record_menu_subclass_proc), RECORD_MENU_SUBCLASS_ID, 0);
    }
}

unsafe extern "system" fn record_menu_subclass_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    _ref_data: usize,
) -> LRESULT {
    // 仅录制态吞掉系统菜单；空闲时保留 Windows 默认 Alt 行为
    if crate::settings::service::hotkey_recording() {
        if msg == WM_SYSCOMMAND && (wparam.0 & 0xFFF0) as u32 == SC_KEYMENU {
            return LRESULT(0);
        }
        if msg == WM_SYSCHAR && wparam.0 == b' ' as usize {
            return LRESULT(0);
        }
    }
    if msg == WM_NCDESTROY {
        let _ = RemoveWindowSubclass(hwnd, Some(record_menu_subclass_proc), RECORD_MENU_SUBCLASS_ID);
    }
    DefSubclassProc(hwnd, msg, wparam, lparam)
}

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

pub fn system_spotlight_hotkey() -> Option<String> {
    None
}

pub fn disable_spotlight_hotkey() -> Result<(), AppError> {
    Ok(())
}

/// 读取应用图标（通过 System.Drawing 提取关联图标并转为 PNG data URL）。
pub fn app_icon_data_url(path: &str) -> Option<String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let script = "$p=$env:LUMO_ICON_PATH; Add-Type -AssemblyName System.Drawing; $icon=[System.Drawing.Icon]::ExtractAssociatedIcon($p); if ($icon) { $bmp=$icon.ToBitmap(); $ms=New-Object System.IO.MemoryStream; $bmp.Save($ms,[System.Drawing.Imaging.ImageFormat]::Png); [Convert]::ToBase64String($ms.ToArray()) }";
    let output = std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .env("LUMO_ICON_PATH", path)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let b64 = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if b64.is_empty() {
        return None;
    }
    Some(format!("data:image/png;base64,{b64}"))
}

