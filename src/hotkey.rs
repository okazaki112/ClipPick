//! 全局热键：呼出浮层、面板导航、快捷粘贴。
//! 全部使用 Ctrl 组合键，避免干扰用户在其他应用的普通输入。

use std::sync::mpsc::{Receiver, Sender, channel};

use cpui::Waker;
use global_hotkey::GlobalHotKeyEvent;
use global_hotkey::hotkey::{Code, HotKey, Modifiers};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HotkeyAction {
    TogglePanel,
    Up,
    Down,
    Confirm,
    Cancel,
    QuickPaste(usize), // 0-based
}

pub struct Hotkeys {
    _manager: global_hotkey::GlobalHotKeyManager,
    _registered: Vec<HotKey>,
}

pub fn register(waker: Waker) -> Result<(Hotkeys, Receiver<HotkeyAction>), String> {
    let manager = global_hotkey::GlobalHotKeyManager::new()
        .map_err(|e| format!("manager: {e}"))?;
    let mut registered = Vec::new();
    let ctrl_shift = Modifiers::CONTROL | Modifiers::SHIFT;

    // Ctrl+Shift+X 呼出/隐藏面板。
    let toggle = HotKey::new(Some(ctrl_shift), Code::KeyX);
    manager.register(toggle).map_err(|e| format!("toggle: {e}"))?;
    registered.push(toggle);

    // 面板会话期导航：Ctrl+Up / Ctrl+Down / Ctrl+Enter / Ctrl+Escape。
    let nav = [
        (Code::ArrowUp, HotkeyAction::Up),
        (Code::ArrowDown, HotkeyAction::Down),
        (Code::Enter, HotkeyAction::Confirm),
        (Code::Escape, HotkeyAction::Cancel),
    ];
    let mut nav_ids: Vec<(u32, HotkeyAction)> = Vec::new();
    for (code, action) in nav {
        let hk = HotKey::new(Some(Modifiers::CONTROL), code);
        if manager.register(hk).is_ok() {
            nav_ids.push((hk.id(), action));
            registered.push(hk);
        }
    }

    // Ctrl+1~9 快捷粘贴。
    let digit_codes = [Code::Digit1, Code::Digit2, Code::Digit3, Code::Digit4,
        Code::Digit5, Code::Digit6, Code::Digit7, Code::Digit8, Code::Digit9];
    let mut quick_ids: Vec<(u32, usize)> = Vec::new();
    for (i, code) in digit_codes.iter().enumerate() {
        let hk = HotKey::new(Some(Modifiers::CONTROL), *code);
        if manager.register(hk).is_ok() {
            quick_ids.push((hk.id(), i));
            registered.push(hk);
        }
    }

    let (tx, rx): (Sender<HotkeyAction>, Receiver<HotkeyAction>) = channel();
    let events = GlobalHotKeyEvent::receiver();
    let toggle_id = toggle.id();

    std::thread::spawn(move || {
        for event in events.iter() {
            if event.state != global_hotkey::HotKeyState::Pressed { continue; }
            let action = if event.id == toggle_id {
                Some(HotkeyAction::TogglePanel)
            } else if let Some((_, a)) = nav_ids.iter().find(|(id, _)| *id == event.id) {
                Some(*a)
            } else {
                quick_ids.iter().find(|(id, _)| *id == event.id).map(|(_, i)| HotkeyAction::QuickPaste(*i))
            };
            if let Some(a) = action { let _ = tx.send(a); waker.wake(); }
        }
    });

    Ok((Hotkeys { _manager: manager, _registered: registered }, rx))
}
