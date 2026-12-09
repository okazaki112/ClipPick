//! 系统托盘（系统级常驻入口）：右键菜单 + Waker 事件桥接。
//!
//! cpui 后台常驻范式：托盘事件通过 MenuEvent channel 发到 App::update 处理。
//! 图标在编译期由 include_bytes! 嵌入单 exe，运行时写到临时目录供 tray-icon 加载，
//! 保证"单文件 exe"也能显示托盘图标。

use std::cell::RefCell;
use std::io::Write;

use muda::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

/// 托盘动作（菜单项 id 映射）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayAction {
    TogglePanel,
    Settings,
    Quit,
}

// TrayIcon 内部是 Rc<RefCell<...>>，非 Send/Sync，不能用 static OnceLock。
// 用 thread_local 在主线程持有，保证生命周期内不被 Drop。
thread_local! {
    static TRAY: RefCell<Option<TrayIcon>> = const { RefCell::new(None) };
}
const ICON_PNG: &[u8] = include_bytes!("../assets/icon.png");

/// 创建托盘图标与右键菜单。返回是否初始化成功。
pub fn setup() -> Result<(), String> {
    // 已创建则跳过（thread_local 访问）。
    if TRAY.with(|t| t.borrow().is_some()) { return Ok(()); }

    // 嵌入图标 → 临时文件（tray-icon 的 from_path 从文件读取）。
    let tmp = std::env::temp_dir().join("clip-pick-tray-icon.png");
    {
        let mut f = std::fs::File::create(&tmp).map_err(|e| format!("icon write: {e}"))?;
        f.write_all(ICON_PNG).map_err(|e| format!("icon write all: {e}"))?;
    }
    let icon = Icon::from_path(&tmp, None).map_err(|e| format!("icon load: {e}"))?;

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
    Ok(())
}

/// 读取并清空托盘菜单事件（在 App::update 中调用）。
pub fn drain_actions() -> Vec<TrayAction> {
    let mut out = Vec::new();
    let rx = MenuEvent::receiver();
    while let Ok(ev) = rx.try_recv() {
        if let Some(a) = map_id(ev.id.0.as_str()) { out.push(a); }
    }
    out
}

fn map_id(id: &str) -> Option<TrayAction> {
    match id {
        "toggle" => Some(TrayAction::TogglePanel),
        "settings" => Some(TrayAction::Settings),
        "quit" => Some(TrayAction::Quit),
        _ => None,
    }
}
