//! 快捷键录制期的系统级按键捕获：通过 monio（macOS CGEventTap / Windows 低级键盘钩子）
//! 在事件到达其他应用或系统热键（Spotlight、Raycast、Alfred 等）之前截获并吞掉按键。

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{mpsc, Mutex};
use std::time::Duration;

use monio::state::{MASK_ALT, MASK_CTRL, MASK_META, MASK_SHIFT};
use monio::{Event, EventType, Hook, Key};
use serde_json::json;
use tauri::{AppHandle, Emitter};

use crate::error::AppError;

static CAPTURE_HOOK: Mutex<Option<Hook>> = Mutex::new(None);
static CAPTURE_SESSION: AtomicU64 = AtomicU64::new(0);

fn is_modifier_key(key: Key) -> bool {
    matches!(
        key,
        Key::ShiftLeft
            | Key::ShiftRight
            | Key::ControlLeft
            | Key::ControlRight
            | Key::AltLeft
            | Key::AltRight
            | Key::MetaLeft
            | Key::MetaRight
    )
}

fn key_token(key: Key) -> Option<&'static str> {
    match key {
        Key::KeyA => Some("KeyA"),
        Key::KeyB => Some("KeyB"),
        Key::KeyC => Some("KeyC"),
        Key::KeyD => Some("KeyD"),
        Key::KeyE => Some("KeyE"),
        Key::KeyF => Some("KeyF"),
        Key::KeyG => Some("KeyG"),
        Key::KeyH => Some("KeyH"),
        Key::KeyI => Some("KeyI"),
        Key::KeyJ => Some("KeyJ"),
        Key::KeyK => Some("KeyK"),
        Key::KeyL => Some("KeyL"),
        Key::KeyM => Some("KeyM"),
        Key::KeyN => Some("KeyN"),
        Key::KeyO => Some("KeyO"),
        Key::KeyP => Some("KeyP"),
        Key::KeyQ => Some("KeyQ"),
        Key::KeyR => Some("KeyR"),
        Key::KeyS => Some("KeyS"),
        Key::KeyT => Some("KeyT"),
        Key::KeyU => Some("KeyU"),
        Key::KeyV => Some("KeyV"),
        Key::KeyW => Some("KeyW"),
        Key::KeyX => Some("KeyX"),
        Key::KeyY => Some("KeyY"),
        Key::KeyZ => Some("KeyZ"),
        Key::Num0 => Some("Digit0"),
        Key::Num1 => Some("Digit1"),
        Key::Num2 => Some("Digit2"),
        Key::Num3 => Some("Digit3"),
        Key::Num4 => Some("Digit4"),
        Key::Num5 => Some("Digit5"),
        Key::Num6 => Some("Digit6"),
        Key::Num7 => Some("Digit7"),
        Key::Num8 => Some("Digit8"),
        Key::Num9 => Some("Digit9"),
        Key::F1 => Some("F1"),
        Key::F2 => Some("F2"),
        Key::F3 => Some("F3"),
        Key::F4 => Some("F4"),
        Key::F5 => Some("F5"),
        Key::F6 => Some("F6"),
        Key::F7 => Some("F7"),
        Key::F8 => Some("F8"),
        Key::F9 => Some("F9"),
        Key::F10 => Some("F10"),
        Key::F11 => Some("F11"),
        Key::F12 => Some("F12"),
        Key::Escape => Some("Escape"),
        Key::Tab => Some("Tab"),
        Key::CapsLock => Some("CapsLock"),
        Key::Space => Some("Space"),
        Key::Enter => Some("Enter"),
        Key::Backspace => Some("Backspace"),
        Key::Insert => Some("Insert"),
        Key::Delete => Some("Delete"),
        Key::Home => Some("Home"),
        Key::End => Some("End"),
        Key::PageUp => Some("PageUp"),
        Key::PageDown => Some("PageDown"),
        Key::ArrowUp => Some("ArrowUp"),
        Key::ArrowDown => Some("ArrowDown"),
        Key::ArrowLeft => Some("ArrowLeft"),
        Key::ArrowRight => Some("ArrowRight"),
        Key::Grave => Some("Backquote"),
        Key::Minus => Some("Minus"),
        Key::Equal => Some("Equal"),
        Key::BracketLeft => Some("BracketLeft"),
        Key::BracketRight => Some("BracketRight"),
        Key::Backslash => Some("Backslash"),
        Key::Semicolon => Some("Semicolon"),
        Key::Quote => Some("Quote"),
        Key::Comma => Some("Comma"),
        Key::Period => Some("Period"),
        Key::Slash => Some("Slash"),
        Key::Numpad0 => Some("Numpad0"),
        Key::Numpad1 => Some("Numpad1"),
        Key::Numpad2 => Some("Numpad2"),
        Key::Numpad3 => Some("Numpad3"),
        Key::Numpad4 => Some("Numpad4"),
        Key::Numpad5 => Some("Numpad5"),
        Key::Numpad6 => Some("Numpad6"),
        Key::Numpad7 => Some("Numpad7"),
        Key::Numpad8 => Some("Numpad8"),
        Key::Numpad9 => Some("Numpad9"),
        Key::NumpadAdd => Some("NumpadAdd"),
        Key::NumpadSubtract => Some("NumpadSubtract"),
        Key::NumpadMultiply => Some("NumpadMultiply"),
        Key::NumpadDivide => Some("NumpadDivide"),
        Key::NumpadDecimal => Some("NumpadDecimal"),
        Key::NumpadEnter => Some("NumpadEnter"),
        Key::NumpadEqual => Some("NumpadEqual"),
        _ => None,
    }
}

fn modifier_tokens(mask: u32) -> Vec<&'static str> {
    let mut tokens = Vec::new();
    if mask & MASK_CTRL != 0 {
        tokens.push("Control");
    }
    if mask & MASK_ALT != 0 {
        tokens.push("Alt");
    }
    if mask & MASK_SHIFT != 0 {
        tokens.push("Shift");
    }
    if mask & MASK_META != 0 {
        tokens.push("Meta");
    }
    tokens
}

fn accelerator_from(key: Key, mask: u32) -> Option<String> {
    let token = key_token(key)?;
    let modifiers = modifier_tokens(mask);
    if modifiers.is_empty() {
        return None;
    }
    let mut parts: Vec<String> = modifiers
        .into_iter()
        .map(|item| {
            if item == "Meta" {
                if cfg!(target_os = "macos") {
                    "Command".to_string()
                } else {
                    "Super".to_string()
                }
            } else {
                item.to_string()
            }
        })
        .collect();
    parts.push(token.to_string());
    Some(parts.join("+"))
}

fn emit(app: &AppHandle, payload: serde_json::Value) {
    let _ = app.emit_to("settings", "hotkey://capture", payload);
}

fn handle_event(app: &AppHandle, event: &Event) -> Option<Event> {
    let is_keyboard = event.keyboard.is_some()
        || matches!(
            event.event_type,
            EventType::KeyPressed | EventType::KeyReleased | EventType::KeyTyped
        );
    if !is_keyboard {
        return Some(event.clone());
    }
    let Some(keyboard) = &event.keyboard else {
        return None;
    };
    match event.event_type {
        EventType::KeyPressed => {
            let key = keyboard.key;
            if matches!(key, Key::Escape) {
                emit(app, json!({ "kind": "cancel" }));
                return None;
            }
            if is_modifier_key(key) {
                emit(
                    app,
                    json!({ "kind": "modifiers", "modifiers": modifier_tokens(event.mask) }),
                );
                return None;
            }
            match accelerator_from(key, event.mask) {
                Some(accelerator) => {
                    emit(app, json!({ "kind": "captured", "accelerator": accelerator }))
                }
                None => emit(app, json!({ "kind": "invalid" })),
            }
            None
        }
        EventType::KeyReleased => {
            if is_modifier_key(keyboard.key) {
                emit(
                    app,
                    json!({ "kind": "modifiers", "modifiers": modifier_tokens(event.mask) }),
                );
            }
            None
        }
        _ => None,
    }
}

/// 停止当前全局按键捕获（无会话时安全返回）。
pub fn stop_capture() {
    CAPTURE_SESSION.fetch_add(1, Ordering::SeqCst);
    if let Ok(mut guard) = CAPTURE_HOOK.lock() {
        if let Some(hook) = guard.take() {
            let _ = hook.stop();
        }
    }
    crate::settings::service::set_hotkey_recording(false);
}

/// 开始录制期的系统级按键捕获；失败时返回可展示的错误（常见为缺少辅助功能权限）。
pub fn start_capture(app: &AppHandle) -> Result<(), AppError> {
    #[cfg(target_os = "macos")]
    if !crate::platform::is_accessibility_trusted() {
        return Err(AppError::Internal(
            "系统级按键捕获需要辅助功能权限".into(),
        ));
    }
    stop_capture();
    let session = CAPTURE_SESSION.fetch_add(1, Ordering::SeqCst) + 1;
    let (ready_tx, ready_rx) = mpsc::sync_channel::<()>(1);
    let app_handle = app.clone();
    let hook = Hook::new();
    hook.grab_async(move |event: &Event| {
        if event.event_type == EventType::HookEnabled {
            let _ = ready_tx.try_send(());
            return Some(event.clone());
        }
        handle_event(&app_handle, event)
    })
    .map_err(|err| AppError::Internal(format!("启动全局按键捕获失败：{err}")))?;

    match ready_rx.recv_timeout(Duration::from_millis(1200)) {
        Ok(()) => {
            if CAPTURE_SESSION.load(Ordering::SeqCst) != session {
                let _ = hook.stop();
                return Ok(());
            }
            let mut guard = CAPTURE_HOOK
                .lock()
                .map_err(|_| AppError::Internal("按键捕获状态不可用".into()))?;
            *guard = Some(hook);
            crate::settings::service::set_hotkey_recording(true);
            log::info!("native hotkey capture started");
            Ok(())
        }
        Err(_) => {
            let running = hook.is_running();
            let _ = hook.stop();
            Err(AppError::Internal(if running {
                "启动全局按键捕获超时".into()
            } else {
                "无法启动全局按键捕获：请在系统设置中授予 Lumo 辅助功能权限".into()
            }))
        }
    }
}
