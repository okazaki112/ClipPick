//! 主题与视觉令牌（0.2.0「极光青」配色换代）。
//!
//! 设计系统：UIUX skill 三方案比选后定稿——放弃 0.0.x 的靛蓝紫（同质化严重），
//! 采用「翡翠青主强调 + 琥珀金次强调」冷暖对比体系，配 Slate 中性基底。
//! 目标：开发者工具中的高辨识度配色 + WCAG AA 对比度 + 深浅主题一致。
//!
//! 纪律：强调色通过 `with_accent` 一次派生全部 accent_* 状态色；语义色
//! （danger/success/warning/ring/selection）直接用 Theme 字段，不硬编码。

use cpui::{BaseColor, Color, Theme};

/// 主强调色：翡翠青（Teal）—— 高辨识度、冷静专业、深浅主题均成立。
pub const ACCENT: u32 = 0x14B8A6;
/// 次强调色：琥珀金（Amber）—— 暖色点缀，与主青形成冷暖对比。
pub const ACCENT_ALT: u32 = 0xF59E0B;

/// 视觉令牌：由当前 Theme 派生的全部绘制用色。
/// canvas 闭包内只持有本结构体的克隆，不持有 Theme 引用（规避借用冲突）。
#[derive(Clone, Copy)]
pub struct Palette {
    pub surface: Color,
    pub fg: Color,
    pub muted: Color,
    pub border: Color,
    pub accent: Color,
    pub accent_alt: Color,
    pub danger: Color,
    pub success: Color,
    pub warning: Color,
    pub ring: Color,
    pub is_dark: bool,
}

impl Palette {
    pub fn from(theme: &Theme) -> Self {
        Self {
            surface: theme.surface,
            fg: theme.foreground,
            muted: theme.muted_foreground,
            border: theme.border,
            accent: theme.accent,
            accent_alt: Color::hex(ACCENT_ALT),
            danger: theme.danger,
            success: theme.success,
            warning: theme.warning,
            ring: theme.ring,
            is_dark: theme.is_dark(),
        }
    }

    /// 主渐变：翡翠青 → 青绿亮端（单色系渐变，用于进度/呼吸）。
    pub fn gradient(&self, t: f32) -> Color {
        let bright = self.accent.mix(Color::hex(0x5EEAD4), 0.65);
        self.accent.mix(bright, t.clamp(0.0, 1.0))
    }

    /// 冷暖渐变：翡翠青 → 琥珀金（用于统计带/品牌高光，0.2.0 新增辨识点）。
    pub fn gradient_warm(&self, t: f32) -> Color {
        self.accent.mix(self.accent_alt, t.clamp(0.0, 1.0))
    }

    /// 表面层次：按主题方向混入前景色，得到比 surface 深/浅一档的层次。
    pub fn surface_alt(&self) -> Color {
        self.surface.mix(self.fg, if self.is_dark { 0.07 } else { 0.04 })
    }
}

/// 构造深浅主题：Slate 中性基底 + 翡翠青强调 + 14px 正文 + 14px 圆角。
pub fn themes() -> (Theme, Theme) {
    let accent = Color::hex(ACCENT);
    let tune = |theme: Theme| {
        theme
            .with_base_color(BaseColor::Slate)
            .with_accent(accent)
            .with_font_size(14.0)
            .with_radius(14.0)
    };
    (tune(Theme::light()), tune(Theme::dark()))
}

/// 间距刻度（4 的倍数，视觉节奏一致）。
pub mod space {
    pub const SM: f32 = 8.0;
    pub const MD: f32 = 12.0;
    pub const LG: f32 = 18.0;
    pub const XL: f32 = 24.0;
}
