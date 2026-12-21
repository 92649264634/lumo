use clipboard_rs::{Clipboard, ClipboardContext};
use tauri::AppHandle;
use tauri_plugin_opener::OpenerExt;

use crate::error::AppError;
use crate::quicklink::model::{Quicklink, QuicklinkKind};
use crate::quicklink::template;

fn home_dir() -> Option<String> {
    #[cfg(windows)]
    {
        std::env::var("USERPROFILE").ok()
    }
    #[cfg(not(windows))]
    {
        std::env::var("HOME").ok()
    }
}

pub fn expand_tilde(path: &str) -> String {
    if let Some(home) = home_dir() {
        if path == "~" {
            return home;
        }
        if let Some(rest) = path.strip_prefix("~/").or_else(|| path.strip_prefix("~\\")) {
            return format!("{home}/{rest}");
        }
    }
    path.to_string()
}

fn current_clipboard_text() -> Option<String> {
    let ctx = ClipboardContext::new().ok()?;
    let text = ctx.get_text().ok()?;
    let trimmed = text.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(text)
    }
}

fn open_target(app: &AppHandle, target: &str) -> Result<(), AppError> {
    let lower = target.to_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") || lower.starts_with("mailto:") {
        app.opener()
            .open_url(target.to_string(), None::<&str>)
            .map_err(|e| AppError::Internal(format!("打开链接失败：{e}")))
    } else {
        let path = expand_tilde(target);
        app.opener()
            .open_path(path, None::<&str>)
            .map_err(|e| AppError::Internal(format!("打开目标失败：{e}")))
    }
}

pub fn execute(quicklink: &Quicklink, arg: Option<&str>, app: &AppHandle) -> Result<(), AppError> {
    let arg = arg.unwrap_or("").trim();
    match quicklink.kind {
        QuicklinkKind::Search => {
            if arg.is_empty() && !quicklink.target.contains(template::CLIPBOARD_PLACEHOLDER) {
                return Err(AppError::Validation("请输入搜索内容".into()));
            }
            let clipboard = current_clipboard_text();
            let url = template::render_url_template_with(&quicklink.target, arg, clipboard.as_deref());
            open_target(app, &url)
        }
        QuicklinkKind::Link => {
            let clipboard = current_clipboard_text();
            let url = template::render_url_template_with(&quicklink.target, arg, clipboard.as_deref());
            open_target(app, &url)
        }
        QuicklinkKind::App | QuicklinkKind::File => {
            let path = expand_tilde(&quicklink.target);
            app.opener()
                .open_path(path, None::<&str>)
                .map_err(|e| AppError::Internal(format!("打开目标失败：{e}")))
        }
        QuicklinkKind::Command => {
            let windows = cfg!(target_os = "windows");
            let clipboard = current_clipboard_text();
            let command = template::render_command_template_with(
                &quicklink.target,
                arg,
                clipboard.as_deref(),
                windows,
            );
            let mut process = if windows {
                let mut cmd = std::process::Command::new("cmd");
                cmd.args(["/C", &command]);
                cmd
            } else {
                let mut cmd = std::process::Command::new("sh");
                cmd.args(["-c", &command]);
                cmd
            };
            process
                .spawn()
                .map_err(|e| AppError::Internal(format!("执行命令失败：{e}")))?;
            Ok(())
        }
    }
}
