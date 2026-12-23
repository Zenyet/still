use std::fs::{self, File};
use std::io::BufWriter;
use std::path::Path;

use cpui::{Context, Offscreen, Theme};
use still::theme::{dark_theme, light_theme};
use still::ui::{POPOVER_H, POPOVER_W, PreviewTarget, SETTINGS_H, SETTINGS_W, StillApp};

fn render_one(
    out_path: &Path,
    width: f32,
    height: f32,
    theme: Theme,
    target: PreviewTarget,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut app = StillApp::for_qa(target);
    let mut offscreen = Offscreen::new_transparent(width, height, 2.0)?;
    let mut ctx = Context::new(theme);
    ctx.frame(&mut offscreen, &mut app);
    let snap = offscreen.snapshot();

    let mut rgba = Vec::with_capacity((snap.width * snap.height * 4) as usize);
    for &px in &snap.pixels {
        let a = ((px >> 24) & 0xff) as u8;
        let r = ((px >> 16) & 0xff) as u8;
        let g = ((px >> 8) & 0xff) as u8;
        let b = (px & 0xff) as u8;
        let (r, g, b) = if a > 0 && a < 255 {
            let af = a as f32 / 255.0;
            (
                ((r as f32 / af).min(255.0)) as u8,
                ((g as f32 / af).min(255.0)) as u8,
                ((b as f32 / af).min(255.0)) as u8,
            )
        } else {
            (r, g, b)
        };
        rgba.extend_from_slice(&[r, g, b, a]);
    }

    let file = File::create(out_path)?;
    let w = BufWriter::new(file);
    let mut encoder = png::Encoder::new(w, snap.width, snap.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header()?;
    writer.write_image_data(&rgba)?;
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = Path::new("/Users/zy/Projects/reminder/qa_renders");
    fs::create_dir_all(dir)?;

    render_one(
        &dir.join("s3_rhythm_light.png"),
        SETTINGS_W,
        SETTINGS_H,
        light_theme(),
        PreviewTarget::SettingsRhythmLight,
    )?;
    render_one(
        &dir.join("s3_rhythm_dark.png"),
        SETTINGS_W,
        SETTINGS_H,
        dark_theme(),
        PreviewTarget::SettingsRhythmDark,
    )?;
    render_one(
        &dir.join("s3_appearance_light.png"),
        SETTINGS_W,
        SETTINGS_H,
        light_theme(),
        PreviewTarget::SettingsAppearanceLight,
    )?;
    render_one(
        &dir.join("s3_appearance_dark.png"),
        SETTINGS_W,
        SETTINGS_H,
        dark_theme(),
        PreviewTarget::SettingsAppearanceDark,
    )?;
    render_one(
        &dir.join("s3_alerts_light.png"),
        SETTINGS_W,
        SETTINGS_H,
        light_theme(),
        PreviewTarget::SettingsAlertsLight,
    )?;
    render_one(
        &dir.join("s3_popover_light.png"),
        POPOVER_W,
        POPOVER_H,
        light_theme(),
        PreviewTarget::PopoverLight,
    )?;

    println!("Rendered 6 Visual QA screenshots to {}", dir.display());
    Ok(())
}
