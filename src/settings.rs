//! 设置中心（v1）：唯一的"主窗口"，仅做配置，不承担日常粘贴操作。

use cpui::{Appearance, IconName, TextScale, Ui};

use crate::ClipPick;
use crate::theme::space;

pub fn render(app: &mut ClipPick, ui: &mut Ui<'_>) {
    ui.column().w_fill().h_fill().p(space::XL).gap(space::LG).children(|ui| {
        ui.row().w_fill().items_center().gap(space::MD).children(|ui| {
            ui.icon(IconName::Settings).size(20.0);
            ui.title("设置").font_bold();
            ui.spacer();
            ui.text("日常使用请按 Ctrl+Shift+X 呼出快速面板")
                .muted().text_sm();
        });

        ui.card().w_fill().children(|ui| {
            ui.column().w_fill().gap(space::MD).children(|ui| {
                ui.text("捕获").font_semibold();
                let pause_label = if app.paused { "▶ 已暂停 · 点击恢复记录" } else { "⏸ 正在记录 · 点击暂停" };
                if ui.button(pause_label).icon(IconName::Ban).clicked() { app.paused = !app.paused; }
                let priv_label = if app.ignore_enabled { "隐私忽略已开启 · 点击关闭" } else { "隐私忽略已关闭 · 点击开启" };
                if ui.button(priv_label).icon(IconName::EyeOff).clicked() { app.ignore_enabled = !app.ignore_enabled; }
                ui.text(format_args!("忽略关键词：{}", app.ignore_keywords.join(" / ")))
                    .muted().text_sm();
            });
        });

        ui.card().w_fill().children(|ui| {
            ui.column().w_fill().gap(space::MD).children(|ui| {
                ui.text("外观").font_semibold();
                if ui.button(if app.appearance == Appearance::Dark { "深色 · 点击切换浅色" } else { "浅色 · 点击切换深色" })
                    .icon(IconName::Contrast).clicked()
                {
                    app.appearance = if app.appearance == Appearance::Dark { Appearance::Light } else { Appearance::Dark };
                    ui.set_appearance(app.appearance);
                }
                ui.row().gap(space::SM).children(|ui| {
                    for (label, scale) in [("小", 0.9_f32), ("中", 1.0), ("大", 1.15)] {
                        if ui.button(format!("{label}字号")).small().clicked() {
                            ui.set_text_scale(TextScale::Fixed(scale));
                        }
                    }
                });
            });
        });

        ui.card().w_fill().children(|ui| {
            ui.column().w_fill().gap(space::MD).children(|ui| {
                ui.text("历史容量").font_semibold();
                ui.text(format_args!("上限 {} 条 · 现有 {} 条", app.capacity, app.history.items.len()))
                    .muted().text_sm();
                ui.row().gap(space::SM).children(|ui| {
                    for cap in [50usize, 200, 500, 1000] {
                        let label = if app.capacity == cap { format!("✓{cap}") } else { cap.to_string() };
                        if ui.button(label).small().clicked() {
                            app.capacity = cap;
                            app.history.set_limit(cap);
                        }
                    }
                });
            });
        });

        // 面板尺寸与紧凑模式
        ui.card().w_fill().children(|ui| {
            ui.column().w_fill().gap(space::MD).children(|ui| {
                ui.text("快速面板").font_semibold();
                ui.text(format_args!("当前 {} × {} · {}模式", app.panel_width, app.panel_height,
                    if app.panel_dense { "紧凑" } else { "标准" })).muted().text_sm();

                ui.text("宽度").text_sm();
                ui.row().gap(space::SM).children(|ui| {
                    for w in [480i32, 560, 680] {
                        let label = if app.panel_width == w { format!("✓{w}") } else { w.to_string() };
                        if ui.button(label).small().clicked() { app.panel_width = w; }
                    }
                });
                ui.text("高度").text_sm();
                ui.row().gap(space::SM).children(|ui| {
                    for h in [320i32, 420, 560] {
                        let label = if app.panel_height == h { format!("✓{h}") } else { h.to_string() };
                        if ui.button(label).small().clicked() { app.panel_height = h; }
                    }
                });
                ui.text("紧凑模式（单屏显示更多条目，下次呼出生效）").text_sm();
                if ui.button(if app.panel_dense { "已开启 · 点击关闭" } else { "已关闭 · 点击开启" }).small().clicked() {
                    app.panel_dense = !app.panel_dense;
                }
            });
        });

        ui.card().w_fill().children(|ui| {
            ui.column().w_fill().gap(space::SM).children(|ui| {
                ui.text("快捷键").font_semibold();
                ui.text("Ctrl+Shift+X   呼出 / 关闭快速面板").mono().text_sm();
                ui.text("Ctrl+↑ / ↓      在面板中选择条目").mono().text_sm();
                ui.text("Ctrl+Enter      粘贴选中条目到当前应用").mono().text_sm();
                ui.text("Ctrl+Esc        关闭面板").mono().text_sm();
                ui.text("Ctrl+1~9        直接粘贴第 1~9 条").mono().text_sm();
            });
        });

        ui.row().gap(space::SM).children(|ui| {
            if ui.button("保存历史").icon(IconName::Download).small().clicked() {
                let data = crate::storage::serialize(&app.history);
                let _ = std::fs::write("clip-pick-history.txt", data);
                app.notice = "历史已保存".to_owned();
            }
            if ui.button("加载历史").icon(IconName::Upload).small().clicked() {
                if let Ok(data) = std::fs::read_to_string("clip-pick-history.txt") {
                    if let Some(h) = crate::storage::deserialize(&data) { app.history = h; }
                }
            }
            if ui.button("退出").icon(IconName::Power).small().clicked() {
                ui.quit();
            }
        });
        ui.text(&app.notice).muted().text_sm();
    });
}
