use crate::error::AppError;

pub mod chrome;

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "macos")]
pub use macos::*;
#[cfg(target_os = "windows")]
pub use windows::*;

/// 模拟一次系统粘贴（macOS Cmd+V / Windows Ctrl+V）。
/// 参考 asyar `simulate_paste`：macOS 优先把 Cmd+V 直接投递到前台应用 PID，
/// 失败或前台是自己时回退到 enigo 全局按键。
pub fn simulate_paste() -> Result<(), AppError> {
    #[cfg(target_os = "macos")]
    {
        std::thread::sleep(std::time::Duration::from_millis(50));
        let self_pid = std::process::id() as i32;
        if let Some(pid) = get_frontmost_app_pid() {
            if pid != self_pid {
                // kVK_ANSI_V = 9, kCGEventFlagMaskCommand = 0x00100000
                post_key_chord_to_pid(pid, 9, 0x00100000);
                return Ok(());
            }
        }
        post_paste_chord();
        return Ok(());
    }
    #[cfg(target_os = "windows")]
    {
        post_paste_chord();
        return Ok(());
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        Err(AppError::Internal("当前平台不支持模拟粘贴".into()))
    }
}
