//! 浮层快速粘贴面板（v1 重构核心）。
//!
//! - 面板可交互（鼠标+键盘），粘贴时序保证焦点先回原应用再 SendInput。
//! - 导航/确认/关闭走全局 Ctrl 组合热键（见 hotkey.rs），由 App::update 分发。
//! - 直接粘贴：ui() 内写剪贴板 → simulate_paste() 后台线程延迟模拟 Ctrl+V，
//!   延迟期间面板已关闭、焦点自然回到原应用，Ctrl+V 落到用户正在用的程序。

use std::time::Duration;

use cpui::{IconName, Ui};

use crate::ClipPick;
use crate::theme::space;

/// 模拟 Ctrl+V（Win32 keybd_event）。延迟 90ms 让浮层关闭、焦点回原应用。
#[cfg(windows)]
pub fn simulate_paste() {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        KEYEVENTF_KEYUP, VK_CONTROL, VK_V, keybd_event,
    };
    std::thread::spawn(|| {
        std::thread::sleep(std::time::Duration::from_millis(90));
        unsafe {
            keybd_event(VK_CONTROL as u8, 0, 0, 0);       // Ctrl down
            keybd_event(VK_V as u8, 0, 0, 0);             // V down
            keybd_event(VK_V as u8, 0, KEYEVENTF_KEYUP, 0); // V up
            keybd_event(VK_CONTROL as u8, 0, KEYEVENTF_KEYUP, 0); // Ctrl up
        }
    });
}

#[cfg(not(windows))]
pub fn simulate_paste() {
    // 非 Windows 无模拟粘贴能力：剪贴板已写入，用户可手动粘贴。
}

pub fn render(app: &mut ClipPick, ui: &mut Ui<'_>) {
    // 面板打开期间每 250ms 重绘：clipboard 采样在 ui() 帧进行，实现"复制即自动刷新"。
    // 面板是短暂交互态，定时重绘可接受；面板关闭后无窗口，空闲不空转。
    ui.request_repaint_after(Duration::from_millis(250));
    // 自动刷新后条数可能变化，钳制选中索引防越界。
    let n = app.visible_count();
    if n > 0 && app.panel_index >= n { app.panel_index = n - 1; }
    // 紧凑度：dense 模式减少 padding/gap，单屏可见更多条目。
    let (pad, gap) = if app.panel_dense { (space::SM, 4.0) } else { (space::MD, space::SM) };
    ui.column().w_fill().h_fill().p(pad).gap(gap).opacity(app.panel_opacity).children(|ui| {
        // 顶部：品牌 + 提示（drag_window 让无边框窗口可拖动）。
        ui.row().w_fill().items_center().gap(4.0).drag_window().children(|ui| {
            ui.icon(IconName::Zap).size(14.0);
            ui.text("拾零 · 快速粘贴").font_semibold();
            ui.spacer();
            ui.badge(format!("{} 条", app.history.items.len())).primary();
        });
        if !app.panel_dense {
            ui.text("Ctrl+↑↓ 选择 · Ctrl+Enter 粘贴 · Ctrl+Esc 关闭 · Ctrl+1~9 直达")
                .muted().text_sm().mono();
        }

        // 条目列表：紧凑模式能显示更多（最多 16 条）。
        let count = app.visible_count().min(if app.panel_dense { 16 } else { 10 });
        if count == 0 {
            ui.empty("暂无剪贴板记录").icon(IconName::Clipboard)
                .description("先复制一段文本，再按 Ctrl+Shift+X 呼出。").children(|_| {});
            return;
        }
        ui.column().w_fill().gap(if app.panel_dense { 3.0 } else { space::SM }).children(|ui| {
            for i in 0..count {
                render_row(ui, app, i, app.panel_dense);
            }
        });
    });
}

fn render_row(ui: &mut Ui<'_>, app: &mut ClipPick, idx: usize, dense: bool) {
    let text = match app.visible_item(idx) { Some(t) => t, None => return };
    let selected = idx == app.panel_index;
    let cap = if dense { 90 } else { 60 };
    let label: String = text.lines().next().unwrap_or("").chars().take(cap).collect();
    let label = if text.lines().next().unwrap_or("").chars().count() > cap {
        format!("{label}…")
    } else { label };

    let (_, resp) = ui.card().w_fill().children_with_response(|ui| {
        ui.row().w_fill().items_center().gap(if dense { 6.0 } else { space::SM })
            .p(if dense { 5.0 } else { space::SM }).children(|ui| {
            // 序号徽标：前 9 条显示 Ctrl+N 提示。
            if idx < 9 {
                ui.badge(format!("Ctrl+{}", idx + 1)).primary();
            } else {
                ui.badge(format!("{}", idx + 1));
            }
            ui.text(&label).truncate().w_fill();
            if selected {
                ui.badge("↵ 粘贴").icon(IconName::ClipboardCheck).primary();
            }
        });
    });
    // 点击行 = 选中（再按 Ctrl+Enter 粘贴）。
    if resp.clicked() {
        app.panel_index = idx;
    }
}
