//! 离屏渲染：与窗口使用同一绘制路径，输出带自动裁切的 PNG。

use std::fs::File;
use std::io::BufWriter;

use cpui::{Appearance, Context, Locale, Offscreen, Theme};

use crate::theme;
use crate::{ClipPick, Mode};

pub fn write_png(
    path: &str,
    dark: bool,
    width: f32,
    height: f32,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut app = ClipPick::default();
    // 快照渲染面板（日常界面），填充示例数据让预览可见。
    app.mode = Mode::Panel;
    app.panel_open = true;
    for (i, t) in ["https://github.com/okazaki112/ClipPick",
        "fn main() { println!(\"hello\"); }",
        "复制任意文本，Ctrl+Shift+X 呼出快速面板",
        "user@example.com", "+86 138 0013 8000"].iter().enumerate()
    {
        let mut item = crate::model::ClipItem::new(i as u64 + 1, (*t).to_owned(), i as u64 + 1);
        if i == 0 { item.favorite = true; }
        app.history.items.push(item);
    }
    let (light, dark_theme) = theme::themes();

    let mut ctx = Context::new(Theme::light());
    ctx.set_themes(light, dark_theme);
    ctx.set_locale(Locale::zh_cn());
    if dark {
        ctx.set_system_dark(true);
        ctx.set_appearance(Appearance::Dark);
    } else {
        ctx.set_appearance(Appearance::Light);
    }

    let mut target = Offscreen::new(width, height, 1.0)?;
    ctx.frame(&mut target, &mut app);
    target.invalidate();
    ctx.frame(&mut target, &mut app);

    let frame = target.snapshot();
    let w = frame.width as usize;
    let h = frame.height as usize;
    let background = frame.pixels.first().copied().unwrap_or(0);
    let bottom = (0..h)
        .rev()
        .find(|&y| {
            let start = y * w;
            frame.pixels[start..start + w]
                .iter()
                .any(|&pixel| pixel != background)
        })
        .map_or(h, |y| (y + 25).min(h));

    let mut rgba = Vec::with_capacity(bottom * w * 4);
    for &pixel in frame.pixels[..bottom * w].iter() {
        // CPUI pixels are 0xAARRGGBB.
        rgba.extend_from_slice(&[
            (pixel >> 16) as u8,
            (pixel >> 8) as u8,
            pixel as u8,
            (pixel >> 24) as u8,
        ]);
    }

    let file = File::create(path)?;
    let mut encoder = png::Encoder::new(BufWriter::new(file), frame.width, bottom as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header()?.write_image_data(&rgba)?;
    Ok(())
}
