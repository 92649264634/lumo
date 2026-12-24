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
        let self_pid = std::process::id() as i32;
        // 优先还给唤起剪贴板前的前台应用：macOS 隐藏窗口后不会自动把焦点交还给原应用，
        // 若直接按键/按当前前台判断，⌘V 往往落在 Lumo 自己身上。
        if let Some(pid) = previous_app_pid().filter(|pid| *pid != self_pid) {
            let activated = activate_application(pid);
            if activated {
                // 等原应用重新成为前台并拿到输入焦点，再用全局 ⌘V 粘贴（对浏览器/Electron 更稳）
                let mut frontmost = get_frontmost_app_pid();
                for _ in 0..6 {
                    if frontmost == Some(pid) {
                        break;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(60));
                    frontmost = get_frontmost_app_pid();
                }
                log::info!(
                    "clipboard paste target: previous_app_pid={pid}, activated=true, frontmost={frontmost:?}"
                );
                if frontmost == Some(pid) {
                    post_paste_chord();
                } else {
                    // 激活未生效时直接把事件投递给目标进程
                    post_key_chord_to_pid(pid, 9, 0x00100000);
                }
                return Ok(());
            }
            log::warn!("clipboard paste target: previous_app_pid={pid} could not activate");
        }
        if let Some(pid) = get_frontmost_app_pid().filter(|pid| *pid != self_pid) {
            log::info!("clipboard paste target: frontmost_app_pid={pid}");
            post_key_chord_to_pid(pid, 9, 0x00100000);
            return Ok(());
        }
        log::warn!("clipboard paste target: no other app frontmost, fallback to enigo");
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
