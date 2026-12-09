//! 拾零 · ClipPick — Rust + CPUI 0.1.4，纯 CPU 渲染的即时模式界面。
//!
//! 产品形态（v1 重构，对标 Raycast/Maccy）：
//! - 平时后台常驻，无窗口、无托盘干扰。
//! - 全局热键 Ctrl+Shift+X 呼出「居中浮层面板」——不抢当前应用焦点。
//! - 面板内 Ctrl+↑/↓ 选择、Enter 直接粘贴到当前应用、Esc 关闭。
//! - 主窗口退化为「设置中心」，仅通过托盘/菜单显式打开。
//!
//! 直接粘贴：写系统剪贴板 → 用 Win32 keybd_event 模拟 Ctrl+V（SendInput 同效）。
//! 焦点纪律：浮层 focused(false)，全程不夺取键盘焦点，Ctrl+V 落到原应用。

#![cfg_attr(windows, windows_subsystem = "windows")]

mod hotkey;
mod model;
mod panel;
mod settings;
mod snapshot;
mod storage;
mod theme;
mod tray;

use std::sync::mpsc::Receiver;

use cpui::{App, AppControl, Appearance, Locale, Options, Ui, Window};

use crate::hotkey::{HotkeyAction, Hotkeys};
use crate::model::History;

/// 主窗口（设置中心）与浮层面板是两个独立 cpui 窗口。
fn settings_win() -> Window { Window::named("settings") }
fn panel_win() -> Window { Window::named("panel") }

#[derive(Default, PartialEq, Eq)]
enum Mode {
    #[default]
    Idle,
    Panel,
    Settings,
}

pub struct ClipPick {
    history: History,
    mode: Mode,
    // 面板状态
    panel_query: String,
    panel_index: usize,
    // 设置
    appearance: Appearance,
    ignore_enabled: bool,
    ignore_keywords: Vec<String>,
    paused: bool,
    capacity: usize,
    // 系统级
    hotkey_rx: Option<Receiver<HotkeyAction>>,
    _hotkeys: Option<Hotkeys>,
    initialized: bool,
    settings_open: bool,
    panel_open: bool,
    // 最近状态
    last_seen: Option<String>,
    notice: String,
    /// 延迟粘贴：ui() 内写剪贴板后由后台线程模拟 Ctrl+V。
    pending_paste: Option<String>,
    // 面板尺寸（用户可调）
    panel_width: i32,
    panel_height: i32,
    panel_dense: bool,
    panel_opacity: f32,
}

impl App for ClipPick {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        // 延迟粘贴：在有 Ui 的帧里写剪贴板，再让后台线程模拟 Ctrl+V。
        if let Some(text) = self.pending_paste.take() {
            ui.copy_text(&text);
            self.last_seen = Some(text);
            self.notice = "已粘贴".to_owned();
            panel::simulate_paste();
        }
        // 采样剪贴板：面板/设置窗口每帧读取系统剪贴板，去重写入历史。
        self.poll_clipboard(ui);
        match self.mode {
            Mode::Panel => self.render_panel(ui),
            Mode::Settings => self.render_settings(ui),
            Mode::Idle => {}
        }
    }

    fn update(&mut self, app: &mut AppControl<'_>) {
        if !self.initialized {
            self.initialized = true;
            match hotkey::register(app.waker()) {
                Ok((keys, rx)) => {
                    self._hotkeys = Some(keys);
                    self.hotkey_rx = Some(rx);
                    // 启动反馈：首次运行直接呼出面板，避免"双击没反应"的错觉。
                    self.toggle_panel(app);
                }
                Err(e) => {
                    // 主热键注册失败（已有实例或其他程序占用）：本实例退出，原因写日志。
                    let _ = std::fs::write("clip-pick-error.log",
                        format!("hotkey register failed (another instance running?): {e}\n"));
                    app.quit();
                    return;
                }
            }
            // 系统托盘：右键菜单 + 左键呼出。失败原因写日志（不再静默）。
            if let Err(e) = tray::setup(app.waker()) {
                let _ = std::fs::write("clip-pick-error.log",
                    format!("tray setup failed: {e}\n"));
            }
        }
        // 托盘菜单事件（每帧 drain，避免堆积）。
        for action in tray::drain_actions() {
            match action {
                tray::TrayAction::TogglePanel => self.toggle_panel(app),
                tray::TrayAction::Settings => self.open_settings(app),
                tray::TrayAction::Quit => { app.quit(); return; }
            }
        }
        let actions: Vec<HotkeyAction> = self.hotkey_rx.as_ref()
            .into_iter().flat_map(|rx| rx.try_iter()).collect();
        for a in actions {
            match a {
                HotkeyAction::TogglePanel => self.toggle_panel(app),
                HotkeyAction::Up => if self.mode == Mode::Panel { self.panel_move(-1) },
                HotkeyAction::Down => if self.mode == Mode::Panel { self.panel_move(1) },
                HotkeyAction::Confirm => if self.mode == Mode::Panel { self.panel_confirm(app) },
                HotkeyAction::Cancel => if self.mode == Mode::Panel { self.close_panel(app) },
                HotkeyAction::QuickPaste(i) => self.quick_paste(app, i),
            }
        }
        // 后台常驻：无窗口不退出。
    }

    fn close_requested(&mut self, window: Window) -> bool {
        // 真关闭窗口（false 会被 cpui 视为"拒绝关闭"，导致 X 按钮失效）。
        // 关闭后 App 仍后台常驻（update 不 quit），可由热键/托盘重新呼出。
        if window == panel_win() {
            self.panel_open = false;
            self.mode = Mode::Idle;
        }
        if window == settings_win() {
            self.settings_open = false;
            self.mode = Mode::Idle;
        }
        true
    }
}

impl ClipPick {
    /// 每个有窗口的帧采样系统剪贴板，命中去重写入历史。
    fn poll_clipboard(&mut self, ui: &mut Ui<'_>) {
        let clip = ui.clipboard_text();
        if clip.as_deref() == self.last_seen.as_deref() {
            return;
        }
        if let Some(text) = clip.as_deref() {
            let ignored = self.paused
                || (self.ignore_enabled && crate::model::should_ignore(text, &self.ignore_keywords));
            if !ignored && !text.trim().is_empty() {
                self.history.observe(clip.as_deref());
            }
        }
        self.last_seen = clip;
    }

    fn toggle_panel(&mut self, app: &mut AppControl<'_>) {
        if self.panel_open {
            self.close_panel(app);
            return;
        }
        // 单窗口纪律：呼出面板前先关设置，避免两个窗口都按 self.mode 渲染同一内容。
        if self.settings_open {
            app.close_window(settings_win());
            self.settings_open = false;
        }
        self.mode = Mode::Panel;
        self.panel_query.clear();
        self.panel_index = 0;
        // 浮层：无边框、置顶、跳过任务栏。面板需接收键盘/鼠标交互，
        // 但粘贴时序保证"先关面板释放焦点→再 SendInput"，Ctrl+V 落到原应用。
        let (pw, ph) = (self.panel_width, self.panel_height);
        let opts = Options::new("拾零 · 快速粘贴")
            .size(pw, ph).resizable(false)
            .decorations(false)
            .always_on_top(true).skip_taskbar(true)
            .locale(Locale::zh_cn())
            .appearance(self.appearance);
        app.open_window(panel_win(), opts);
        self.panel_open = true;
    }

    fn close_panel(&mut self, app: &mut AppControl<'_>) {
        if self.panel_open {
            app.close_window(panel_win());
            self.panel_open = false;
        }
        self.mode = Mode::Idle;
    }

    fn panel_move(&mut self, dir: i32) {
        let n = self.visible_count().max(1);
        self.panel_index = if dir < 0 {
            self.panel_index.saturating_sub(1)
        } else {
            (self.panel_index + 1).min(n - 1)
        };
    }

    fn visible_count(&self) -> usize {
        let q = if self.panel_query.trim() == "@fav" { "" } else { &self.panel_query };
        self.history.visible(q).len()
    }

    fn visible_item(&self, idx: usize) -> Option<String> {
        let q = if self.panel_query.trim() == "@fav" { "" } else { &self.panel_query };
        // 与 quick_paste 使用同一排序源（visible: 收藏优先→最新在前），保证显示编号=实际粘贴对象。
        self.history.visible(q).get(idx).map(|it| it.text.clone())
    }

    fn panel_confirm(&mut self, app: &mut AppControl<'_>) {
        if let Some(text) = self.visible_item(self.panel_index) {
            // 延迟粘贴：ui() 内写剪贴板后由后台线程模拟 Ctrl+V（此时焦点已回原应用）。
            self.pending_paste = Some(text);
            self.close_panel(app);
        }
    }

    fn quick_paste(&mut self, _app: &mut AppControl<'_>, i: usize) {
        if let Some(text) = self.history.visible("").get(i).map(|it| it.text.clone()) {
            self.pending_paste = Some(text);
        }
    }

    fn render_panel(&mut self, ui: &mut Ui<'_>) { panel::render(self, ui); }
    fn render_settings(&mut self, ui: &mut Ui<'_>) { settings::render(self, ui); }

    fn open_settings(&mut self, app: &mut AppControl<'_>) {
        if self.settings_open { return; }
        // 单窗口纪律：打开设置前先关面板，避免两个窗口都按 self.mode 渲染同一内容。
        if self.panel_open {
            app.close_window(panel_win());
            self.panel_open = false;
        }
        let (light, dark) = theme::themes();
        let opts = Options::new("拾零 · 设置")
            .size(860, 500).min_size(700, 420)
            .locale(Locale::zh_cn()).appearance(self.appearance)
            .themes(light, dark);
        app.open_window(settings_win(), opts);
        self.settings_open = true;
        self.mode = Mode::Settings;
    }

}

impl Default for ClipPick {
    fn default() -> Self {
        Self {
            history: History::new(200),
            mode: Mode::Idle,
            panel_query: String::new(),
            panel_index: 0,
            appearance: Appearance::Dark,
            ignore_enabled: true,
            ignore_keywords: vec!["password".into(), "密码".into(), "token".into(), "密钥".into()],
            paused: false,
            capacity: 200,
            hotkey_rx: None, _hotkeys: None, initialized: false,
            settings_open: false, panel_open: false,
            last_seen: None, notice: String::new(), pending_paste: None,
            panel_width: 560, panel_height: 420, panel_dense: false, panel_opacity: 1.0,
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("--snapshot") {
        let path = args.get(1).cloned().unwrap_or_else(|| "preview.png".into());
        let dark = args.iter().any(|a| a == "--dark");
        return snapshot::write_png(&path, dark, 980.0, 720.0);
    }
    Ok(cpui::run_in_background(Options::new("拾零 · ClipPick"), ClipPick::default())?)
}
