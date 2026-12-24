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

        apply_rounded_corners(hwnd);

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

/// Win11 DWM 原生圆角；无边框的设置窗口靠它裁出与界面一致的圆角。
pub fn apply_rounded_corners(hwnd: HWND) {
    unsafe {
        let corner_pref = DWMWCP_ROUND;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &corner_pref as *const _ as *const _,
            std::mem::size_of_val(&corner_pref) as u32,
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
        let _ = SetWindowSubclass(
            hwnd,
            Some(record_menu_subclass_proc),
            RECORD_MENU_SUBCLASS_ID,
            0,
        );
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
        let _ = RemoveWindowSubclass(
            hwnd,
            Some(record_menu_subclass_proc),
            RECORD_MENU_SUBCLASS_ID,
        );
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

const ICON_EXTRACT_SCRIPT: &str = r#"
$ErrorActionPreference = "SilentlyContinue"
Add-Type -AssemblyName System.Drawing
Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class LumoIconExtract {
  [DllImport("user32.dll", CharSet = CharSet.Unicode)]
  public static extern uint PrivateExtractIcons(string lpszFile, int nIconIndex, int cxIcon, int cyIcon, IntPtr[] phicon, uint[] piconid, uint nIcons, uint flags);
  [DllImport("user32.dll")]
  public static extern bool DestroyIcon(IntPtr hIcon);
}
"@
function Get-IconBitmap([string]$path, [int]$index) {
  if (-not $path -or -not (Test-Path -LiteralPath $path)) { return }
  $handles = New-Object IntPtr[] 1
  $ids = New-Object uint32[] 1
  $count = 0
  try { $count = [LumoIconExtract]::PrivateExtractIcons($path, $index, 64, 64, $handles, $ids, 1, 0) } catch { return }
  if ($count -le 0 -or $handles[0] -eq [IntPtr]::Zero) { return }
  try {
    $icon = [System.Drawing.Icon]::FromHandle($handles[0])
    $icon.ToBitmap()
  } finally {
    if ($icon) { $icon.Dispose() }
    [void][LumoIconExtract]::DestroyIcon($handles[0])
  }
}
$lnk = $env:LUMO_ICON_PATH
$bmp = $null
if ($lnk -and (Test-Path -LiteralPath $lnk)) {
  if ($lnk.ToLowerInvariant().EndsWith(".lnk")) {
    try {
      $shell = New-Object -ComObject WScript.Shell
      $shortcut = $shell.CreateShortcut($lnk)
      $location = $shortcut.IconLocation
      if ($location) {
        $parts = $location.Split(",")
        $locationPath = [Environment]::ExpandEnvironmentVariables($parts[0])
        $locationIndex = 0
        if ($parts.Length -gt 1) { [void][int]::TryParse($parts[1], [ref]$locationIndex) }
        $bmp = Get-IconBitmap $locationPath $locationIndex
      }
      if (-not $bmp -and $shortcut.TargetPath) {
        $bmp = Get-IconBitmap $shortcut.TargetPath 0
      }
    } catch {}
  } else {
    $bmp = Get-IconBitmap $lnk 0
  }
  if (-not $bmp) {
    try {
      $associated = [System.Drawing.Icon]::ExtractAssociatedIcon($lnk)
      if ($associated) {
        $bmp = $associated.ToBitmap()
        $associated.Dispose()
      }
    } catch {}
  }
}
if (-not $bmp) { return }
$stream = New-Object System.IO.MemoryStream
try {
  $bmp.Save($stream, [System.Drawing.Imaging.ImageFormat]::Png)
  [Convert]::ToBase64String($stream.ToArray())
} finally {
  $bmp.Dispose()
  $stream.Dispose()
}
"#;

/// 裁掉透明留白并把图标等比缩放居中到 64×64，避免不同来源图标在行内大小不一。
fn normalize_icon_png(png: &[u8], size: u32) -> Option<Vec<u8>> {
    use image::{DynamicImage, GenericImageView, ImageFormat, RgbaImage};

    let rgba = image::load_from_memory(png).ok()?.to_rgba8();
    let (width, height) = rgba.dimensions();
    let mut min_x = width;
    let mut min_y = height;
    let mut max_x = 0u32;
    let mut max_y = 0u32;
    let mut found = false;
    for (x, y, pixel) in rgba.enumerate_pixels() {
        if pixel[3] > 8 {
            found = true;
            min_x = min_x.min(x);
            min_y = min_y.min(y);
            max_x = max_x.max(x);
            max_y = max_y.max(y);
        }
    }
    if !found {
        return None;
    }
    let cropped =
        DynamicImage::ImageRgba8(rgba).crop_imm(min_x, min_y, max_x - min_x + 1, max_y - min_y + 1);
    let inner = size.saturating_sub(4).max(1);
    let (crop_w, crop_h) = cropped.dimensions();
    let scale = (inner as f32 / crop_w as f32).min(inner as f32 / crop_h as f32);
    let dst_w = ((crop_w as f32 * scale).round() as u32).clamp(1, inner);
    let dst_h = ((crop_h as f32 * scale).round() as u32).clamp(1, inner);
    let resized = cropped.resize_exact(dst_w, dst_h, image::imageops::FilterType::Lanczos3);
    let mut canvas = RgbaImage::new(size, size);
    let offset_x = ((size - dst_w) / 2) as i64;
    let offset_y = ((size - dst_h) / 2) as i64;
    image::imageops::overlay(&mut canvas, &resized.to_rgba8(), offset_x, offset_y);
    let mut cursor = std::io::Cursor::new(Vec::new());
    DynamicImage::ImageRgba8(canvas)
        .write_to(&mut cursor, ImageFormat::Png)
        .ok()?;
    Some(cursor.into_inner())
}

/// 读取应用图标：优先从快捷方式目标/Iconfocation 提取 64×64 图标，回退关联图标，裁边归一化后返回 PNG data URL。
pub fn app_icon_data_url(path: &str) -> Option<String> {
    use base64::Engine;
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let output = std::process::Command::new("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            ICON_EXTRACT_SCRIPT,
        ])
        .env("LUMO_ICON_PATH", path)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let raw = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if raw.is_empty() {
        return None;
    }
    let png = base64::engine::general_purpose::STANDARD
        .decode(raw.as_bytes())
        .ok()?;
    let normalized = normalize_icon_png(&png, 64)?;
    Some(format!(
        "data:image/png;base64,{}",
        base64::engine::general_purpose::STANDARD.encode(normalized)
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{DynamicImage, ImageFormat, Rgba, RgbaImage};

    #[test]
    fn normalizes_icon_by_trimming_transparent_border() {
        let mut source = RgbaImage::new(64, 64);
        for y in 16..48 {
            for x in 16..48 {
                source.put_pixel(x, y, Rgba([255, 0, 0, 255]));
            }
        }
        let mut png = std::io::Cursor::new(Vec::new());
        DynamicImage::ImageRgba8(source)
            .write_to(&mut png, ImageFormat::Png)
            .unwrap();
        let out = normalize_icon_png(png.get_ref(), 64).unwrap();
        let img = image::load_from_memory(&out).unwrap().to_rgba8();
        assert_eq!(img.dimensions(), (64, 64));
        assert_eq!(img.get_pixel(0, 0)[3], 0);
        assert!(img.get_pixel(32, 32)[3] > 200);
        let opaque_pixels = img.pixels().filter(|pixel| pixel[3] > 128).count();
        assert!(opaque_pixels > 3000);
    }
}
