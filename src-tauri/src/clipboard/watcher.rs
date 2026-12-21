//! 剪贴板监听线程：克隆 asyar/tauri-plugin-clipboard-x 的思路——平台变化检测回调里只做分发，
//! 具体捕获逻辑在 service。macOS 轮询 NSPasteboard.changeCount，Windows 走剪贴板事件（crate 内部实现）。

use std::time::Duration;

use clipboard_rs::{ClipboardHandler, ClipboardWatcher, ClipboardWatcherContext};
use tauri::AppHandle;

use crate::clipboard::service;

const WATCH_INTERVAL: Duration = Duration::from_millis(350);

struct Handler {
    app: AppHandle,
}

impl ClipboardHandler for Handler {
    fn on_clipboard_change(&mut self) {
        if let Err(err) = service::handle_clipboard_change(&self.app) {
            eprintln!("[lumo] clipboard capture failed: {err}");
        }
    }
}

pub fn start(app: AppHandle) {
    let spawned = std::thread::Builder::new()
        .name("lumo-clipboard-watcher".into())
        .spawn(move || {
            match ClipboardWatcherContext::new_with_interval(WATCH_INTERVAL) {
                Ok(mut watcher) => {
                    watcher.add_handler(Handler { app });
                    watcher.start_watch();
                }
                Err(err) => eprintln!("[lumo] failed to start clipboard watcher: {err}"),
            }
        });
    if let Err(err) = spawned {
        eprintln!("[lumo] failed to spawn clipboard watcher thread: {err}");
    }
}
