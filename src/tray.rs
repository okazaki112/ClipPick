//! 系统托盘（系统级常驻入口）：右键菜单 + Waker 事件桥接。
//!
//! cpui 后台常驻范式：`App::update()` 只在 Waker 唤醒时运行。muda 的菜单事件
//! 默认进 channel 但不会唤醒事件循环——必须用 `MenuEvent::set_event_handler`
//! 捕获事件、投递到自定义 channel 并 `waker.wake()`，update 才能 drain 处理。
//! 图标编译期嵌入为 64×64 RGBA，从内存加载（避开 from_path 的 Windows 兼容问题）。

use std::cell::RefCell;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Mutex, OnceLock};

use cpui::Waker;
use muda::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

/// 托盘动作（菜单项 id 映射）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayAction {
    TogglePanel,
    Settings,
    Quit,
}

// TrayIcon 内部非 Send/Sync，用 thread_local 在主线程持有，保证生命周期内不被 Drop。
thread_local! {
    static TRAY: RefCell<Option<TrayIcon>> = const { RefCell::new(None) };
}
// Sender 需跨线程（handler 在事件线程投递），用 static Mutex 持有；Receiver 主线程持有。
static ACTION_TX: OnceLock<Mutex<Sender<TrayAction>>> = OnceLock::new();
thread_local! {
    static ACTION_RX: RefCell<Option<Receiver<TrayAction>>> = const { RefCell::new(None) };
}
const TRAY_ICON_PNG: &[u8] = include_bytes!("../assets/tray-icon.png");

/// 创建托盘图标与右键菜单。waker 用于在菜单事件到来时唤醒 cpui 的 update。
pub fn setup(waker: Waker) -> Result<(), String> {
    if TRAY.with(|t| t.borrow().is_some()) { return Ok(()); }

    // 解码嵌入的 RGBA PNG → Icon::from_rgba。
    let decoder = png::Decoder::new(TRAY_ICON_PNG);
    let mut reader = decoder.read_info().map_err(|e| format!("png info: {e}"))?;
    let mut buf = vec![0u8; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).map_err(|e| format!("png frame: {e}"))?;
    if info.color_type != png::ColorType::Rgba {
        return Err(format!("icon not RGBA: {:?}", info.color_type));
    }
    let rgba = buf[..info.buffer_size()].to_vec();
    let icon = Icon::from_rgba(rgba, info.width, info.height)
        .map_err(|e| format!("icon from_rgba: {e}"))?;

    // 右键菜单：显示/隐藏、设置、分隔、退出。
    let menu = Menu::new();
    let toggle = MenuItem::with_id("toggle", "显示 / 隐藏面板", true, None);
    let settings = MenuItem::with_id("settings", "设置…", true, None);
    let sep = PredefinedMenuItem::separator();
    let quit = MenuItem::with_id("quit", "退出", true, None);
    menu.append_items(&[&toggle, &settings, &sep, &quit])
        .map_err(|e| format!("menu append: {e}"))?;

    let tray = TrayIconBuilder::new()
        .with_icon(icon)
        .with_tooltip("拾零 ClipPick · 剪贴板快速粘贴")
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(true)
        .build()
        .map_err(|e| format!("tray build: {e}"))?;

    TRAY.with(|t| *t.borrow_mut() = Some(tray));

    // 事件桥接：handler 把菜单 id 映射为动作投入 channel + 唤醒 cpui。
    // 注意 set_event_handler 后事件不再进 MenuEvent::receiver()，故用自定义 channel。
    let (tx, rx) = channel::<TrayAction>();
    let _ = ACTION_TX.set(Mutex::new(tx));
    ACTION_RX.with(|r| *r.borrow_mut() = Some(rx));
    let wake = waker.clone();
    MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
        if let Some(action) = map_id(event.id.0.as_str()) {
            if let Some(tx) = ACTION_TX.get() {
                if let Ok(tx) = tx.lock() { let _ = tx.send(action); }
            }
            wake.wake(); // 关键：唤醒 cpui 的 App::update 去 drain
        }
    }));
    Ok(())
}

/// 读取并清空托盘菜单事件（在 App::update 中调用）。
pub fn drain_actions() -> Vec<TrayAction> {
    ACTION_RX.with(|r| {
        let mut out = Vec::new();
        if let Some(rx) = r.borrow().as_ref() {
            while let Ok(a) = rx.try_recv() { out.push(a); }
        }
        out
    })
}

fn map_id(id: &str) -> Option<TrayAction> {
    match id {
        "toggle" => Some(TrayAction::TogglePanel),
        "settings" => Some(TrayAction::Settings),
        "quit" => Some(TrayAction::Quit),
        _ => None,
    }
}
