//! 设置中心（v1）：唯一的"主窗口"，仅做配置，不承担日常粘贴操作。
//! 布局：4 张配置卡排成两列网格 + 快捷键 + 底部操作行，控制整体高度。

use cpui::{Appearance, IconName, TextScale, Ui};

use crate::ClipPick;
use crate::theme::space;

pub fn render(app: &mut ClipPick, ui: &mut Ui<'_>) {
    ui.column().w_fill().h_fill().p(space::MD).gap(space::SM).children(|ui| {
        // 标题行
        ui.row().w_fill().items_center().gap(space::SM).children(|ui| {
            ui.icon(IconName::Settings).size(18.0);
            ui.title("设置").font_bold();
            ui.spacer();
            ui.text("日常使用请按 Ctrl+Shift+X 呼出快速面板")
                .muted().text_sm();
        });

        // 两列网格：4 张配置卡
        ui.grid(300).gap(space::SM).children(|ui| {
            // 捕获
            ui.card().w_fill().children(|ui| {
                ui.column().w_fill().gap(space::SM).children(|ui| {
                    ui.text("捕获").font_semibold();
                    let pause_label = if app.paused { "▶ 已暂停 · 点击恢复" } else { "⏸ 正在记录 · 点击暂停" };
                    if ui.button(pause_label).icon(IconName::Ban).small().clicked() { app.paused = !app.paused; }
                    let priv_label = if app.ignore_enabled { "隐私忽略已开启" } else { "隐私忽略已关闭" };
                    if ui.button(priv_label).icon(IconName::EyeOff).small().clicked() { app.ignore_enabled = !app.ignore_enabled; }
                    ui.text(format_args!("忽略词：{}", app.ignore_keywords.join(" / ")))
                        .muted().text_sm();
                });
            });

            // 外观
            ui.card().w_fill().children(|ui| {
                ui.column().w_fill().gap(space::SM).children(|ui| {
                    ui.text("外观").font_semibold();
                    if ui.button(if app.appearance == Appearance::Dark { "深色 · 点击切换浅色" } else { "浅色 · 点击切换深色" })
                        .icon(IconName::Contrast).small().clicked()
                    {
                        app.appearance = if app.appearance == Appearance::Dark { Appearance::Light } else { Appearance::Dark };
                        ui.set_appearance(app.appearance);
                    }
                    ui.row().gap(4.0).children(|ui| {
                        for (label, scale) in [("小", 0.9_f32), ("中", 1.0), ("大", 1.15)] {
                            if ui.button(format!("{label}字号")).small().clicked() {
                                ui.set_text_scale(TextScale::Fixed(scale));
                            }
                        }
                    });
                });
            });

            // 历史容量
            ui.card().w_fill().children(|ui| {
                ui.column().w_fill().gap(space::SM).children(|ui| {
                    ui.text("历史容量").font_semibold();
                    ui.text(format_args!("上限 {} 条 · 现有 {} 条", app.capacity, app.history.items.len()))
                        .muted().text_sm();
                    ui.row().gap(4.0).children(|ui| {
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

            // 快速面板尺寸（更窄/更高的档位）
            ui.card().w_fill().children(|ui| {
                ui.column().w_fill().gap(space::SM).children(|ui| {
                    ui.text("快速面板").font_semibold();
                    ui.text(format_args!("当前 {} × {} · {}模式", app.panel_width, app.panel_height,
                        if app.panel_dense { "紧凑" } else { "标准" })).muted().text_sm();
                    ui.text("宽度").text_sm();
                    ui.row().gap(4.0).children(|ui| {
                        for w in [380i32, 440, 520, 600, 700] {
                            let label = if app.panel_width == w { format!("✓{w}") } else { w.to_string() };
                            if ui.button(label).small().clicked() { app.panel_width = w; }
                        }
                    });
                    ui.text("高度").text_sm();
                    ui.row().gap(4.0).children(|ui| {
                        for h in [360i32, 480, 620, 760, 900] {
                            let label = if app.panel_height == h { format!("✓{h}") } else { h.to_string() };
                            if ui.button(label).small().clicked() { app.panel_height = h; }
                        }
                    });
                    if ui.button(if app.panel_dense { "紧凑模式：开" } else { "紧凑模式：关" }).small().clicked() {
                        app.panel_dense = !app.panel_dense;
                    }
                    ui.text(format_args!("透明度 {}%", (app.panel_opacity * 100.0) as i32)).text_sm();
                    ui.row().gap(4.0).children(|ui| {
                        for (label, op) in [("100%", 1.0_f32), ("85%", 0.85), ("70%", 0.70), ("55%", 0.55)] {
                            let mark = if (app.panel_opacity - op).abs() < 0.01 { "✓" } else { "" };
                            if ui.button(format!("{mark}{label}")).small().clicked() { app.panel_opacity = op; }
                        }
                    });
                });
            });
        });

        // 快捷键（紧凑两列展示）
        ui.card().w_fill().children(|ui| {
            ui.column().w_fill().gap(4.0).children(|ui| {
                ui.text("快捷键").font_semibold();
                ui.grid(320).gap(2.0).children(|ui| {
                    ui.text("Ctrl+Shift+X  呼出/关闭面板").mono().text_sm();
                    ui.text("Ctrl+↑ / ↓     选择条目").mono().text_sm();
                    ui.text("Ctrl+Enter     粘贴到当前应用").mono().text_sm();
                    ui.text("Ctrl+Esc       关闭面板").mono().text_sm();
                    ui.text("Ctrl+1~9       直接粘贴第 1~9 条").mono().text_sm();
                });
            });
        });

        // 底部操作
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
            ui.spacer();
            if ui.button("退出").icon(IconName::Power).small().clicked() {
                ui.quit();
            }
        });
        ui.text(&app.notice).muted().text_sm();
    });
}
