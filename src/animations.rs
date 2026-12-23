use cpui::{
    Color, ColorStop, FillRule, GradientShape, LineCap, LineJoin, Painter, Path, Rect, Response,
    StrokeStyle, Ui,
};

use crate::state::CupStyle;
use crate::theme::Palette;

/// Live 60fps procedural water vessel animation supporting 4 distinct styles:
/// `Glass`, `Mug`, `Bottle`, and `Teacup`, with a luminous circular progress/ripple ring at the base.
pub fn water_vessel_canvas(
    ui: &mut Ui<'_>,
    style: CupStyle,
    fill: f32,
    phase: f32,
    splash: f32,
    p: Palette,
) -> Response {
    let fill = fill.clamp(0.0, 1.0);
    let splash = splash.clamp(0.0, 1.0);

    ui.canvas(168, 162).paint(move |painter| {
        match style {
            CupStyle::Glass => draw_glass_tumbler(painter, fill, phase, splash, p),
            CupStyle::Mug => draw_glass_mug(painter, fill, phase, splash, p),
            CupStyle::Bottle => draw_water_bottle(painter, fill, phase, splash, p),
            CupStyle::Teacup => draw_teacup(painter, fill, phase, splash, p),
        }
    })
}

/// Live 60fps luminous sky-aqua water shaped precisely to the interior cavity of each of the 4
/// Nano Banana 3D crystal vessels (`Glass`, `Mug`, `Bottle`, `Teacup`), meant to sit directly
/// behind the corresponding `cup_*_shell.png` overlay.
pub fn nano_vessel_water_canvas(
    ui: &mut Ui<'_>,
    style: CupStyle,
    fill: f32,
    phase: f32,
    splash: f32,
    p: Palette,
) -> Response {
    let fill = fill.clamp(0.0, 1.0);
    let splash = splash.clamp(0.0, 1.0);

    ui.canvas(168, 162).paint(move |painter| {
        if fill <= 0.01 {
            return;
        }

        // Exact cavity metrics matching each `cup_*_shell.png` (320x320 -> 144x144 centered in 168x162)
        let (cx, gy, gh, bw, y_top_max, y_bot, bot_arc_dy, hw_top_coeff, taper_coeff, u_ref, meniscus_ratio) =
            match style {
                CupStyle::Glass => {
                    let gy = 27.0_f32;
                    let gh = 110.7_f32;
                    let bw = 91.8_f32;
                    (84.0_f32, gy, gh, bw, gy + gh * 0.315, gy + gh * 0.785, gh * 0.052, 0.402, 0.142, 0.25, 0.072)
                }
                CupStyle::Mug => {
                    // Glass mug body occupies the left 74% of the 246x229 bbox (right 26% is C-handle)
                    let gx = 28.65_f32;
                    let gy = 34.65_f32;
                    let gw = 110.7_f32;
                    let gh = 103.05_f32;
                    let bw = gw * 0.72;
                    (gx + gw * 0.37, gy, gh, bw, gy + gh * 0.28, gy + gh * 0.80, gh * 0.048, 0.415, 0.145, 0.22, 0.068)
                }
                CupStyle::Bottle => {
                    // Straight cylindrical crystal body below the shoulder curve
                    let gy = 15.3_f32;
                    let gh = 122.4_f32;
                    let bw = 50.85_f32;
                    (84.0_f32, gy, gh, bw, gy + gh * 0.34, gy + gh * 0.865, gh * 0.036, 0.415, 0.0, 0.34, 0.065)
                }
                CupStyle::Teacup => {
                    // Wide curved bowl occupies the left 79% of the 220x162 bbox (right 21% is handle)
                    let gx = 34.5_f32;
                    let gy = 64.8_f32;
                    let gw = 99.0_f32;
                    let gh = 72.9_f32;
                    let bw = gw * 0.77;
                    (gx + gw * 0.395, gy, gh, bw, gy + gh * 0.34, gy + gh * 0.79, gh * 0.058, 0.430, 0.260, 0.30, 0.075)
                }
            };

        let y_surf = y_bot - (y_bot - y_top_max) * fill;

        let half_w = |y: f32| -> f32 {
            let u = (y - gy) / gh;
            (bw * (hw_top_coeff - (u - u_ref) * taper_coeff)).max(8.0)
        };

        let wave_amp = 1.5 + splash * 3.2;
        let hw_surf = half_w(y_surf);
        let hw_bot = half_w(y_bot);
        let meniscus_ry = bw * meniscus_ratio;

        // 1. Animated water body path with gentle dual-sine top wave + rounded inner glass base
        let mut body = Path::new();
        let segs = 28;
        for i in 0..=segs {
            let t = i as f32 / segs as f32;
            let x = (cx - hw_surf) + (hw_surf * 2.0) * t;
            let w1 = (t * std::f32::consts::TAU + phase * 2.3).sin() * wave_amp;
            let w2 = (t * std::f32::consts::TAU * 2.0 - phase * 1.7).sin() * (wave_amp * 0.35);
            let ellipse_front = (t * std::f32::consts::PI).sin() * meniscus_ry;
            let y = y_surf + ellipse_front + w1 + w2;
            if i == 0 {
                body.move_to(x, y);
            } else {
                body.line_to(x, y);
            }
        }
        // Right wall down to inner glass base (curved for teacup, smooth taper for others)
        if style == CupStyle::Teacup {
            let wall_steps = 8;
            for i in 1..=wall_steps {
                let f = i as f32 / wall_steps as f32;
                let y = y_surf + (y_bot - y_surf) * f;
                body.line_to(cx + half_w(y), y);
            }
        } else {
            body.line_to(cx + hw_bot, y_bot);
        }
        // Smooth elliptical inner floor curve
        for i in 0..=16 {
            let a = (i as f32 / 16.0) * std::f32::consts::PI;
            let x = cx + hw_bot * a.cos();
            let y = y_bot + bot_arc_dy * a.sin();
            body.line_to(x, y);
        }
        if style == CupStyle::Teacup {
            let wall_steps = 8;
            for i in (1..=wall_steps).rev() {
                let f = i as f32 / wall_steps as f32;
                let y = y_surf + (y_bot - y_surf) * f;
                body.line_to(cx - half_w(y), y);
            }
        }
        body.close();

        let top_col = if p.is_dark {
            Color::hex(0x6FD0FF).alpha(0.84)
        } else {
            Color::hex(0x68CEFF).alpha(0.86)
        };
        let mid_col = if p.is_dark {
            Color::hex(0x28A7F8).alpha(0.90)
        } else {
            Color::hex(0x2BA6F7).alpha(0.90)
        };
        let bot_col = if p.is_dark {
            Color::hex(0x0B84E3).alpha(0.94)
        } else {
            Color::hex(0x0F8BE8).alpha(0.92)
        };
        painter.fill_path_gradient(
            &body,
            FillRule::NonZero,
            GradientShape::Linear(90.0),
            &[
                ColorStop::new(top_col, 0.0),
                ColorStop::new(mid_col, 0.55),
                ColorStop::new(bot_col, 1.0),
            ],
            Rect::new(
                cx - hw_surf,
                y_surf - meniscus_ry,
                hw_surf * 2.0,
                (y_bot + bot_arc_dy) - (y_surf - meniscus_ry),
            ),
        );

        // 2. Luminous 3D elliptical meniscus top surface (gently rocking with phase)
        let mut meniscus = Path::new();
        for i in 0..=32 {
            let a = (i as f32 / 32.0) * std::f32::consts::TAU;
            let t = (a.cos() + 1.0) * 0.5;
            let w_off = (t * std::f32::consts::TAU + phase * 2.3).sin() * wave_amp * 0.8;
            let x = cx + hw_surf * a.cos();
            let y = y_surf + meniscus_ry * a.sin() + w_off;
            if i == 0 {
                meniscus.move_to(x, y);
            } else {
                meniscus.line_to(x, y);
            }
        }
        meniscus.close();
        painter.fill_path(
            &meniscus,
            FillRule::NonZero,
            Color::hex(0xBAE8FF).alpha(if p.is_dark { 0.86 } else { 0.90 }),
        );
        painter.stroke_path(
            &meniscus,
            StrokeStyle::new(1.1),
            Color::hex(0xFFFFFF).alpha(0.75),
        );

        // 3. Delicate rising translucent air bubbles inside the water
        let water_h = (y_bot - y_surf).max(1.0);
        if water_h > 10.0 {
            let bubbles = [
                (0.28_f32, 0.15_f32, 1.9_f32, 0.55_f32),
                (0.56_f32, 0.52_f32, 1.4_f32, 0.72_f32),
                (0.72_f32, 0.81_f32, 1.7_f32, 0.48_f32),
                (0.41_f32, 0.34_f32, 1.2_f32, 0.88_f32),
            ];
            for (bx_frac, seed, radius, speed) in bubbles {
                let cycle = (phase * speed * 0.28 + seed) % 1.0;
                let by = y_bot - 4.0 - cycle * (water_h - 6.0).max(1.0);
                let hw_here = half_w(by) * 0.70;
                let bx = (cx - hw_here)
                    + (hw_here * 2.0) * bx_frac
                    + (phase * 1.8 + seed * 6.0).sin() * 1.4;
                let fade = (cycle * 3.5).min(1.0) * ((1.0 - cycle) * 3.5).min(1.0);
                painter.rounded(
                    Rect::new(bx - radius, by - radius, radius * 2.0, radius * 2.0),
                    radius,
                    Color::hex(0xFFFFFF).alpha(0.48 * fade),
                );
            }
        }
    })
}

/// Luminous elliptical progress/ripple ring beneath the water glass (unused when minimalist stage is active).
#[allow(dead_code)]
fn draw_base_progress_ring(
    p_draw: &mut Painter<'_>,
    fill: f32,
    phase: f32,
    splash: f32,
    p: Palette,
) {
    let (w, _) = p_draw.size();
    let cx = w * 0.5;
    let cy = 136.0_f32;
    let rx = 46.0 + splash * 4.0 + (phase * 1.6).sin() * 0.8;
    let ry = 13.5 + splash * 1.2 + (phase * 1.6).sin() * 0.25;

    // Subtle track ellipse
    let mut track = Path::new();
    let steps = 48;
    for i in 0..=steps {
        let a = (i as f32 / steps as f32) * std::f32::consts::TAU;
        let x = cx + rx * a.cos();
        let y = cy + ry * a.sin();
        if i == 0 {
            track.move_to(x, y);
        } else {
            track.line_to(x, y);
        }
    }
    let track_col = if p.is_dark {
        Color::hex(0x3AA0FF).alpha(0.16)
    } else {
        Color::hex(0x64B8FF).alpha(0.22)
    };
    p_draw.stroke_path(
        &track,
        StrokeStyle::new(4.2).cap(LineCap::Round),
        track_col,
    );

    // Active luminous sky-blue arc proportional to fill
    if fill > 0.01 {
        let mut arc = Path::new();
        let sweep = fill.clamp(0.0, 1.0) * std::f32::consts::TAU;
        let start = std::f32::consts::FRAC_PI_2;
        let arc_steps = ((steps as f32 * fill).ceil() as usize).max(6);
        for i in 0..=arc_steps {
            let a = start + (i as f32 / arc_steps as f32) * sweep;
            let x = cx + rx * a.cos();
            let y = cy + ry * a.sin();
            if i == 0 {
                arc.move_to(x, y);
            } else {
                arc.line_to(x, y);
            }
        }
        let ring_col = if p.is_dark {
            Color::hex(0x4CB3FF).alpha(0.88)
        } else {
            Color::hex(0x52B6FF).alpha(0.92)
        };
        p_draw.stroke_path(
            &arc,
            StrokeStyle::new(4.2).cap(LineCap::Round),
            ring_col,
        );
    }
}

/// Compact 66x66 live animated water canvas fitted to any of the 4 Nano Banana 3D crystal
/// vessels, used inside the floating reminder nudge popup to reflect today's real water level.
pub fn nano_vessel_water_nudge(
    ui: &mut Ui<'_>,
    style: CupStyle,
    fill: f32,
    phase: f32,
    p: Palette,
) {
    let fill = fill.clamp(0.0, 1.0);
    ui.canvas(66, 66).paint(move |painter| {
        if fill <= 0.01 {
            return;
        }
        // Scale 144x144 vessel coordinates cleanly into 66x66 (s = 66 / 320)
        let s = 66.0_f32 / 320.0;
        let (cx, gy, gh, bw, y_top_max, y_bot, bot_arc_dy, hw_top_coeff, taper_coeff, u_ref, meniscus_ratio) =
            match style {
                CupStyle::Glass => {
                    let gy = 40.0 * s;
                    let gh = 246.0 * s;
                    let bw = 204.0 * s;
                    (33.0_f32, gy, gh, bw, gy + gh * 0.315, gy + gh * 0.785, gh * 0.052, 0.402, 0.142, 0.25, 0.072)
                }
                CupStyle::Mug => {
                    let gx = 37.0 * s;
                    let gy = 57.0 * s;
                    let gw = 246.0 * s;
                    let gh = 229.0 * s;
                    let bw = gw * 0.72;
                    (gx + gw * 0.37, gy, gh, bw, gy + gh * 0.28, gy + gh * 0.80, gh * 0.048, 0.415, 0.145, 0.22, 0.068)
                }
                CupStyle::Bottle => {
                    let gy = 14.0 * s;
                    let gh = 272.0 * s;
                    let bw = 113.0 * s;
                    (33.0_f32, gy, gh, bw, gy + gh * 0.34, gy + gh * 0.865, gh * 0.036, 0.415, 0.0, 0.34, 0.065)
                }
                CupStyle::Teacup => {
                    let gx = 50.0 * s;
                    let gy = 124.0 * s;
                    let gw = 220.0 * s;
                    let gh = 162.0 * s;
                    let bw = gw * 0.77;
                    (gx + gw * 0.395, gy, gh, bw, gy + gh * 0.34, gy + gh * 0.79, gh * 0.058, 0.430, 0.260, 0.30, 0.075)
                }
            };

        let y_surf = y_bot - (y_bot - y_top_max) * fill;
        let half_w = |y: f32| -> f32 {
            let u = (y - gy) / gh;
            (bw * (hw_top_coeff - (u - u_ref) * taper_coeff)).max(3.5)
        };

        let wave_amp = 0.8_f32;
        let hw_surf = half_w(y_surf);
        let hw_bot = half_w(y_bot);
        let meniscus_ry = bw * meniscus_ratio;

        let mut body = Path::new();
        let segs = 20;
        for i in 0..=segs {
            let t = i as f32 / segs as f32;
            let x = (cx - hw_surf) + (hw_surf * 2.0) * t;
            let w1 = (t * std::f32::consts::TAU + phase * 2.3).sin() * wave_amp;
            let ellipse_front = (t * std::f32::consts::PI).sin() * meniscus_ry;
            let y = y_surf + ellipse_front + w1;
            if i == 0 {
                body.move_to(x, y);
            } else {
                body.line_to(x, y);
            }
        }
        body.line_to(cx + hw_bot, y_bot);
        for i in 0..=12 {
            let a = (i as f32 / 12.0) * std::f32::consts::PI;
            let x = cx + hw_bot * a.cos();
            let y = y_bot + bot_arc_dy * a.sin();
            body.line_to(x, y);
        }
        body.close();

        let top_col = Color::hex(0x68CEFF).alpha(0.86);
        let bot_col = Color::hex(0x0F8BE8).alpha(0.93);
        painter.fill_path_gradient(
            &body,
            FillRule::NonZero,
            GradientShape::Linear(90.0),
            &[ColorStop::new(top_col, 0.0), ColorStop::new(bot_col, 1.0)],
            Rect::new(
                cx - hw_surf,
                y_surf - meniscus_ry,
                hw_surf * 2.0,
                (y_bot + bot_arc_dy) - (y_surf - meniscus_ry),
            ),
        );

        let mut meniscus = Path::new();
        for i in 0..=24 {
            let a = (i as f32 / 24.0) * std::f32::consts::TAU;
            let x = cx + hw_surf * a.cos();
            let y = y_surf + meniscus_ry * a.sin();
            if i == 0 {
                meniscus.move_to(x, y);
            } else {
                meniscus.line_to(x, y);
            }
        }
        meniscus.close();
        painter.fill_path(
            &meniscus,
            FillRule::NonZero,
            Color::hex(0xBAE8FF).alpha(if p.is_dark { 0.85 } else { 0.90 }),
        );
    });
}

/// Compact 54x56 live vector thumbnail of each cup style for the Settings visual picker.
pub fn water_vessel_mini(ui: &mut Ui<'_>, style: CupStyle, p: Palette) -> Response {
    ui.canvas(54, 56).paint(move |painter| {
        draw_mini_vessel(painter, style, p);
    })
}

fn draw_mini_vessel(p_draw: &mut Painter<'_>, style: CupStyle, p: Palette) {
    let (w, h) = p_draw.size();
    let cx = w * 0.5;
    let water_col = Color::hex(0x45AEF8).alpha(if p.is_dark { 0.88 } else { 0.85 });
    let wall_col = if p.is_dark {
        Color::hex(0xFFFFFF).alpha(0.32)
    } else {
        Color::hex(0x000000).alpha(0.24)
    };
    let tint = if p.is_dark {
        Color::hex(0xFFFFFF).alpha(0.04)
    } else {
        Color::hex(0x000000).alpha(0.03)
    };

    match style {
        CupStyle::Glass => {
            let mut body = Path::new();
            body.move_to(cx - 15.0, 9.0);
            body.line_to(cx - 11.0, h - 8.0);
            body.cubic_to(cx - 10.0, h - 5.0, cx + 10.0, h - 5.0, cx + 11.0, h - 8.0);
            body.line_to(cx + 15.0, 9.0);
            body.close();
            p_draw.fill_path(&body, FillRule::NonZero, tint);

            let mut liq = Path::new();
            liq.move_to(cx - 12.2, 24.0);
            liq.cubic_to(cx - 4.0, 22.0, cx + 4.0, 26.0, cx + 12.2, 24.0);
            liq.line_to(cx + 9.6, h - 9.0);
            liq.cubic_to(cx + 8.5, h - 6.8, cx - 8.5, h - 6.8, cx - 9.6, h - 9.0);
            liq.close();
            p_draw.fill_path(&liq, FillRule::NonZero, water_col);

            p_draw.stroke_path(
                &body,
                StrokeStyle::new(1.3).cap(LineCap::Round).join(LineJoin::Round),
                wall_col,
            );
        }
        CupStyle::Mug => {
            let mx = cx - 3.5;
            let mut handle = Path::new();
            handle.move_to(mx + 13.0, 20.0);
            handle.cubic_to(mx + 22.5, 20.0, mx + 22.5, 40.0, mx + 13.0, 40.0);
            p_draw.stroke_path(&handle, StrokeStyle::new(1.5).cap(LineCap::Round), wall_col);

            let mut body = Path::new();
            body.move_to(mx - 13.0, 14.0);
            body.line_to(mx - 13.0, h - 9.0);
            body.cubic_to(mx - 13.0, h - 5.5, mx + 13.0, h - 5.5, mx + 13.0, h - 9.0);
            body.line_to(mx + 13.0, 14.0);
            body.close();
            p_draw.fill_path(&body, FillRule::NonZero, tint);

            let mut liq = Path::new();
            liq.move_to(mx - 11.4, 27.0);
            liq.cubic_to(mx - 4.0, 25.0, mx + 4.0, 29.0, mx + 11.4, 27.0);
            liq.line_to(mx + 11.4, h - 9.5);
            liq.cubic_to(mx + 11.0, h - 7.0, mx - 11.0, h - 7.0, mx - 11.4, h - 9.5);
            liq.close();
            p_draw.fill_path(&liq, FillRule::NonZero, water_col);

            p_draw.stroke_path(
                &body,
                StrokeStyle::new(1.3).cap(LineCap::Round).join(LineJoin::Round),
                wall_col,
            );
        }
        CupStyle::Bottle => {
            let mut body = Path::new();
            body.move_to(cx - 5.5, 13.0);
            body.cubic_to(cx - 5.5, 19.0, cx - 12.5, 19.0, cx - 12.5, 24.0);
            body.line_to(cx - 12.5, h - 9.0);
            body.cubic_to(cx - 12.5, h - 5.5, cx + 12.5, h - 5.5, cx + 12.5, h - 9.0);
            body.line_to(cx + 12.5, 24.0);
            body.cubic_to(cx + 12.5, 19.0, cx + 5.5, 19.0, cx + 5.5, 13.0);
            body.close();
            p_draw.fill_path(&body, FillRule::NonZero, tint);

            let mut liq = Path::new();
            liq.move_to(cx - 10.8, 28.0);
            liq.cubic_to(cx - 3.5, 26.2, cx + 3.5, 29.8, cx + 10.8, 28.0);
            liq.line_to(cx + 10.8, h - 9.5);
            liq.cubic_to(cx + 10.5, h - 7.0, cx - 10.5, h - 7.0, cx - 10.8, h - 9.5);
            liq.close();
            p_draw.fill_path(&liq, FillRule::NonZero, water_col);

            p_draw.stroke_path(
                &body,
                StrokeStyle::new(1.3).cap(LineCap::Round).join(LineJoin::Round),
                wall_col,
            );
            let cap_col = if p.is_dark {
                Color::hex(0x3D3D3D)
            } else {
                Color::hex(0xD8D8D8)
            };
            p_draw.rounded(Rect::new(cx - 6.5, 6.5, 13.0, 6.5), 2.0, cap_col);
        }
        CupStyle::Teacup => {
            let mut body = Path::new();
            body.move_to(cx - 17.5, 19.0);
            body.cubic_to(cx - 17.0, 36.0, cx - 12.0, h - 10.0, cx - 8.5, h - 8.5);
            body.line_to(cx + 8.5, h - 8.5);
            body.cubic_to(cx + 12.0, h - 10.0, cx + 17.0, 36.0, cx + 17.5, 19.0);
            body.close();
            p_draw.fill_path(&body, FillRule::NonZero, tint);

            let mut liq = Path::new();
            liq.move_to(cx - 14.5, 30.0);
            liq.cubic_to(cx - 5.0, 28.0, cx + 5.0, 32.0, cx + 14.5, 30.0);
            liq.cubic_to(cx + 13.0, 40.0, cx + 10.0, h - 10.5, cx + 7.5, h - 10.0);
            liq.line_to(cx - 7.5, h - 10.0);
            liq.cubic_to(cx - 10.0, h - 10.5, cx - 13.0, 40.0, cx - 14.5, 30.0);
            liq.close();
            p_draw.fill_path(&liq, FillRule::NonZero, water_col);

            p_draw.stroke_path(
                &body,
                StrokeStyle::new(1.3).cap(LineCap::Round).join(LineJoin::Round),
                wall_col,
            );
            p_draw.rounded(
                Rect::new(cx - 8.0, h - 8.5, 16.0, 2.5),
                1.2,
                wall_col.alpha(0.5),
            );
        }
    }
}

/// Shared animated dual-wave sky-blue liquid renderer clipped to any vessel's horizontal inner profile.
#[allow(clippy::too_many_arguments)]
fn draw_animated_liquid(
    p_draw: &mut Painter<'_>,
    cx: f32,
    water_top_min: f32,
    water_bot: f32,
    max_half_w: f32,
    fill: f32,
    phase: f32,
    splash: f32,
    p: Palette,
    inner_bounds: &impl Fn(f32) -> (f32, f32),
) {
    if fill <= 0.008 {
        return;
    }

    let base_surface_y = lerp(water_bot - 6.0, water_top_min, fill);
    let edge_damp = (fill * 6.0).min(1.0);
    let amp_front = (3.8 + splash * 5.0) * edge_damp;
    let amp_back = (2.8 + splash * 3.5) * edge_damp;

    // Back counter-moving translucent wave
    let back_wave = build_profile_water_path(
        inner_bounds,
        water_bot,
        base_surface_y - 1.5,
        amp_back,
        phase * 2.1 + 1.8,
        -0.085,
        true,
    );
    let back_color = if p.is_dark {
        Color::hex(0x46AEFF).alpha(0.42)
    } else {
        Color::hex(0x69C2FF).alpha(0.45)
    };
    p_draw.fill_path(&back_wave, FillRule::NonZero, back_color);

    // Front luminous 3D glossy cyan-cerulean water (matches light-skeuomorphic status bar glass)
    let front_wave = build_profile_water_path(
        inner_bounds,
        water_bot,
        base_surface_y,
        amp_front,
        phase * 2.9,
        0.095,
        false,
    );
    let (grad_top, grad_mid, grad_bot) = if p.is_dark {
        (
            Color::hex(0x4AD8FF).alpha(0.92),
            Color::hex(0x0E9DF0).alpha(0.95),
            Color::hex(0x066DC2).alpha(0.97),
        )
    } else {
        (
            Color::hex(0x38D2FF).alpha(0.90),
            Color::hex(0x0A9CF5).alpha(0.93),
            Color::hex(0x0574D1).alpha(0.96),
        )
    };
    let water_rect = Rect::new(
        cx - max_half_w,
        base_surface_y - amp_front - 2.0,
        max_half_w * 2.0,
        (water_bot - base_surface_y + amp_front + 6.0).max(8.0),
    );
    p_draw.fill_path_gradient(
        &front_wave,
        FillRule::NonZero,
        GradientShape::Linear(180.0),
        &[
            ColorStop::new(grad_top, 0.0),
            ColorStop::new(grad_mid, 0.55),
            ColorStop::new(grad_bot, 1.0),
        ],
        water_rect,
    );

    // Subtle glossy elliptical liquid top surface meniscus
    let (lx_s, rx_s) = inner_bounds(base_surface_y);
    let surf_rx = (rx_s - lx_s) * 0.5;
    let mut meniscus_fill = Path::new();
    for i in 0..=32 {
        let a = (i as f32 / 32.0) * std::f32::consts::TAU;
        let x = cx + surf_rx * a.cos();
        let wave_y = (x * 0.095 + phase * 2.9).sin() * (amp_front * 0.55);
        let y = base_surface_y + wave_y + 4.5 * a.sin();
        if i == 0 {
            meniscus_fill.move_to(x, y);
        } else {
            meniscus_fill.line_to(x, y);
        }
    }
    meniscus_fill.close();
    p_draw.fill_path(
        &meniscus_fill,
        FillRule::NonZero,
        Color::hex(0xFFFFFF).alpha(if p.is_dark { 0.16 } else { 0.34 }),
    );

    // Crisp luminous highlight along front wave crest
    let mut crest = Path::new();
    let steps = 28;
    for i in 0..=steps {
        let u = i as f32 / steps as f32;
        let x = lerp(lx_s + 1.0, rx_s - 1.0, u);
        let y = base_surface_y
            + (x * 0.095 + phase * 2.9).sin() * amp_front
            + (x * 0.16 - phase * 1.75).sin() * (amp_front * 0.30);
        if i == 0 {
            crest.move_to(x, y);
        } else {
            crest.line_to(x, y);
        }
    }
    p_draw.stroke_path(
        &crest,
        StrokeStyle::new(1.5).cap(LineCap::Round),
        Color::hex(0xFFFFFF).alpha(if p.is_dark { 0.50 } else { 0.72 }),
    );

    // Lively rising micro-bubbles inside the water volume
    let water_h = (water_bot - base_surface_y).max(0.0);
    if water_h > 14.0 {
        let bubble_seeds: [(f32, f32, f32, f32); 6] = [
            (0.24, 0.12, 0.52, 2.2),
            (0.46, 0.55, 0.68, 1.7),
            (0.72, 0.28, 0.46, 2.3),
            (0.36, 0.78, 0.60, 1.5),
            (0.60, 0.66, 0.64, 1.8),
            (0.80, 0.90, 0.50, 1.4),
        ];
        for (xu, offset, speed, r) in bubble_seeds {
            let prog = (offset + phase * speed * 0.28).fract();
            let by = lerp(water_bot - 6.0, base_surface_y + 7.0, prog);
            let (bl, br) = inner_bounds(by);
            if br - bl > 14.0 {
                let bx = lerp(bl + 6.0, br - 6.0, xu) + (phase * 2.4 + offset * 9.0).sin() * 2.8;
                let fade = (prog * 4.0).min(1.0) * ((1.0 - prog) * 3.5).min(1.0);
                p_draw.rounded(
                    Rect::new(bx - r, by - r, r * 2.0, r * 2.0),
                    r,
                    Color::hex(0xFFFFFF).alpha(0.45 * fade),
                );
            }
        }
    }
}

fn build_profile_water_path(
    inner_bounds: &impl Fn(f32) -> (f32, f32),
    water_bot: f32,
    surface_y: f32,
    amp: f32,
    phase: f32,
    freq: f32,
    simple: bool,
) -> Path {
    let (lx_top, rx_top) = inner_bounds(surface_y);
    let steps = 28;
    let wall_steps = 12;
    let mut path = Path::new();

    for i in 0..=steps {
        let u = i as f32 / steps as f32;
        let x = lerp(lx_top, rx_top, u);
        let wave = if simple {
            (x * freq + phase).sin() * amp
        } else {
            (x * freq + phase).sin() * amp + (x * 0.16 - phase * 0.6).sin() * (amp * 0.30)
        };
        let y = (surface_y + wave).min(water_bot - 1.0);
        if i == 0 {
            path.move_to(x, y);
        } else {
            path.line_to(x, y);
        }
    }

    for i in 1..=wall_steps {
        let v = i as f32 / wall_steps as f32;
        let y = lerp(surface_y, water_bot - 3.0, v);
        let (_, rx) = inner_bounds(y);
        path.line_to(rx, y);
    }

    let (lx_bot, rx_bot) = inner_bounds(water_bot - 3.0);
    path.cubic_to(
        rx_bot - 2.0,
        water_bot + 2.0,
        lx_bot + 2.0,
        water_bot + 2.0,
        lx_bot,
        water_bot - 3.0,
    );

    for i in 1..wall_steps {
        let v = 1.0 - (i as f32 / wall_steps as f32);
        let y = lerp(surface_y, water_bot - 3.0, v);
        let (lx, _) = inner_bounds(y);
        path.line_to(lx, y);
    }

    path.close();
    path
}

fn glass_colors(p: Palette) -> (Color, Color, Color, Color, Color) {
    let shadow = if p.is_dark {
        Color::hex(0x000000).alpha(0.32)
    } else {
        Color::hex(0x000000).alpha(0.06)
    };
    let tint = if p.is_dark {
        Color::hex(0xFFFFFF).alpha(0.045)
    } else {
        Color::hex(0xDCEAF6).alpha(0.34)
    };
    let rim_back = if p.is_dark {
        Color::hex(0xFFFFFF).alpha(0.18)
    } else {
        Color::hex(0x9CB2C7).alpha(0.55)
    };
    let wall = if p.is_dark {
        Color::hex(0xFFFFFF).alpha(0.28)
    } else {
        Color::hex(0x9BB0C5).alpha(0.68)
    };
    let rim_front = if p.is_dark {
        Color::hex(0xFFFFFF).alpha(0.36)
    } else {
        Color::hex(0x8EA5BC).alpha(0.75)
    };
    (shadow, tint, rim_back, wall, rim_front)
}

/// Style 1: Crystal Tapered Glass Tumbler (玻璃杯)
fn draw_glass_tumbler(p_draw: &mut Painter<'_>, fill: f32, phase: f32, splash: f32, p: Palette) {
    let (w, _) = p_draw.size();
    let cx = w * 0.5;
    let top_y = 20.0_f32;
    let bot_y = 135.0_f32;
    let top_hw = 41.0_f32;
    let bot_hw = 30.0_f32;
    let (_, tint, rim_back, wall, rim_front) = glass_colors(p);

    let inner_bounds = |y: f32| -> (f32, f32) {
        let t = ((y - top_y) / (bot_y - top_y)).clamp(0.0, 1.0);
        let half = lerp(top_hw, bot_hw, t) - 4.0;
        (cx - half, cx + half)
    };

    let mut outer = Path::new();
    outer.move_to(cx - top_hw, top_y);
    outer.line_to(cx - bot_hw, bot_y - 7.0);
    outer.cubic_to(
        cx - bot_hw + 1.0,
        bot_y + 2.5,
        cx + bot_hw - 1.0,
        bot_y + 2.5,
        cx + bot_hw,
        bot_y - 7.0,
    );
    outer.line_to(cx + top_hw, top_y);
    let outer_rect = Rect::new(cx - top_hw, top_y, top_hw * 2.0, bot_y - top_y + 4.0);
    // 3D cylindrical glass wall sheen gradient (darker silver-blue edges, translucent crystal center)
    p_draw.fill_path_gradient(
        &outer,
        FillRule::NonZero,
        GradientShape::Linear(90.0),
        &[
            ColorStop::new(
                Color::hex(if p.is_dark { 0x90B0C8 } else { 0x8BA6BF }).alpha(if p.is_dark { 0.22 } else { 0.34 }),
                0.0,
            ),
            ColorStop::new(tint, 0.22),
            ColorStop::new(Color::hex(0xFFFFFF).alpha(if p.is_dark { 0.05 } else { 0.22 }), 0.50),
            ColorStop::new(tint, 0.78),
            ColorStop::new(
                Color::hex(if p.is_dark { 0x90B0C8 } else { 0x8BA6BF }).alpha(if p.is_dark { 0.24 } else { 0.36 }),
                1.0,
            ),
        ],
        outer_rect,
    );

    draw_ellipse_arc(p_draw, cx, top_y, top_hw, 6.2, true, 1.3, rim_back);

    draw_animated_liquid(
        p_draw,
        cx,
        top_y + 19.0,
        bot_y - 7.0,
        top_hw,
        fill,
        phase,
        splash,
        p,
        &inner_bounds,
    );

    // Thick crystal glass base refraction arc
    draw_ellipse_arc(
        p_draw,
        cx,
        bot_y - 7.0,
        bot_hw - 3.5,
        4.5,
        false,
        2.0,
        Color::hex(0xFFFFFF).alpha(if p.is_dark { 0.20 } else { 0.65 }),
    );

    // Left & right crisp glass specular highlights
    let mut left_shine = Path::new();
    left_shine.move_to(cx - top_hw + 7.5, top_y + 13.0);
    left_shine.line_to(cx - bot_hw + 6.5, bot_y - 16.0);
    p_draw.stroke_path(
        &left_shine,
        StrokeStyle::new(3.2).cap(LineCap::Round),
        Color::hex(0xFFFFFF).alpha(if p.is_dark { 0.16 } else { 0.68 }),
    );

    let mut right_shine = Path::new();
    right_shine.move_to(cx + top_hw - 6.5, top_y + 20.0);
    right_shine.line_to(cx + bot_hw - 6.0, bot_y - 24.0);
    p_draw.stroke_path(
        &right_shine,
        StrokeStyle::new(1.8).cap(LineCap::Round),
        Color::hex(0xFFFFFF).alpha(if p.is_dark { 0.12 } else { 0.50 }),
    );

    p_draw.stroke_path(
        &outer,
        StrokeStyle::new(1.7).cap(LineCap::Round).join(LineJoin::Round),
        wall,
    );
    draw_ellipse_arc(p_draw, cx, top_y, top_hw, 6.2, false, 1.6, rim_front);
}

/// Style 2: Minimalist Borosilicate Glass Mug with C-Handle (马克杯)
fn draw_glass_mug(p_draw: &mut Painter<'_>, fill: f32, phase: f32, splash: f32, p: Palette) {
    let (w, _) = p_draw.size();
    let cx = w * 0.5 - 8.0;
    let top_y = 32.0_f32;
    let bot_y = 135.0_f32;
    let hw = 35.0_f32;
    let (_, tint, rim_back, wall, rim_front) = glass_colors(p);

    let inner_bounds = |_y: f32| -> (f32, f32) { (cx - hw + 4.0, cx + hw - 4.0) };

    let mut handle = Path::new();
    handle.move_to(cx + hw, top_y + 18.0);
    handle.cubic_to(
        cx + hw + 25.0,
        top_y + 18.0,
        cx + hw + 25.0,
        bot_y - 22.0,
        cx + hw,
        bot_y - 22.0,
    );
    p_draw.stroke_path(
        &handle,
        StrokeStyle::new(6.0).cap(LineCap::Round),
        tint,
    );
    p_draw.stroke_path(
        &handle,
        StrokeStyle::new(2.0).cap(LineCap::Round),
        wall,
    );

    let mut outer = Path::new();
    outer.move_to(cx - hw, top_y);
    outer.line_to(cx - hw, bot_y - 10.0);
    outer.cubic_to(
        cx - hw,
        bot_y + 2.0,
        cx + hw,
        bot_y + 2.0,
        cx + hw,
        bot_y - 10.0,
    );
    outer.line_to(cx + hw, top_y);
    let outer_rect = Rect::new(cx - hw, top_y, hw * 2.0, bot_y - top_y + 4.0);
    // 3D cylindrical glass wall sheen gradient (darker silver-blue edges, translucent crystal center)
    p_draw.fill_path_gradient(
        &outer,
        FillRule::NonZero,
        GradientShape::Linear(90.0),
        &[
            ColorStop::new(
                Color::hex(if p.is_dark { 0x90B0C8 } else { 0x8BA6BF }).alpha(if p.is_dark { 0.22 } else { 0.34 }),
                0.0,
            ),
            ColorStop::new(tint, 0.22),
            ColorStop::new(Color::hex(0xFFFFFF).alpha(if p.is_dark { 0.05 } else { 0.22 }), 0.50),
            ColorStop::new(tint, 0.78),
            ColorStop::new(
                Color::hex(if p.is_dark { 0x90B0C8 } else { 0x8BA6BF }).alpha(if p.is_dark { 0.24 } else { 0.36 }),
                1.0,
            ),
        ],
        outer_rect,
    );

    draw_ellipse_arc(p_draw, cx, top_y, hw, 5.2, true, 1.2, rim_back);

    draw_animated_liquid(
        p_draw,
        cx,
        top_y + 16.0,
        bot_y - 6.0,
        hw,
        fill,
        phase,
        splash,
        p,
        &inner_bounds,
    );

    let mut left_shine = Path::new();
    left_shine.move_to(cx - hw + 7.5, top_y + 12.0);
    left_shine.line_to(cx - hw + 7.5, bot_y - 18.0);
    p_draw.stroke_path(
        &left_shine,
        StrokeStyle::new(3.0).cap(LineCap::Round),
        Color::hex(0xFFFFFF).alpha(if p.is_dark { 0.16 } else { 0.65 }),
    );

    p_draw.stroke_path(
        &outer,
        StrokeStyle::new(1.7).cap(LineCap::Round).join(LineJoin::Round),
        wall,
    );
    draw_ellipse_arc(p_draw, cx, top_y, hw, 5.2, false, 1.6, rim_front);
}

/// Style 3: Sculptural Minimalist Water Bottle with Brushed Cap (随行杯)
fn draw_water_bottle(p_draw: &mut Painter<'_>, fill: f32, phase: f32, splash: f32, p: Palette) {
    let (w, _) = p_draw.size();
    let cx = w * 0.5;
    let cap_top = 14.0_f32;
    let neck_y = 30.0_f32;
    let shoulder_y = 50.0_f32;
    let bot_y = 136.0_f32;
    let body_hw = 33.0_f32;
    let neck_hw = 15.0_f32;
    let (_, tint, _, wall, _) = glass_colors(p);

    let inner_bounds = |y: f32| -> (f32, f32) {
        let half = if y >= shoulder_y {
            body_hw - 4.0
        } else {
            let u = ((y - neck_y) / (shoulder_y - neck_y)).clamp(0.0, 1.0);
            let smooth = u * u * (3.0 - 2.0 * u);
            lerp(neck_hw, body_hw, smooth) - 4.0
        };
        (cx - half, cx + half)
    };

    let mut body = Path::new();
    body.move_to(cx - neck_hw, neck_y);
    body.cubic_to(
        cx - neck_hw,
        shoulder_y - 6.0,
        cx - body_hw,
        shoulder_y - 8.0,
        cx - body_hw,
        shoulder_y + 4.0,
    );
    body.line_to(cx - body_hw, bot_y - 10.0);
    body.cubic_to(
        cx - body_hw,
        bot_y + 2.0,
        cx + body_hw,
        bot_y + 2.0,
        cx + body_hw,
        bot_y - 10.0,
    );
    body.line_to(cx + body_hw, shoulder_y + 4.0);
    body.cubic_to(
        cx + body_hw,
        shoulder_y - 8.0,
        cx + neck_hw,
        shoulder_y - 6.0,
        cx + neck_hw,
        neck_y,
    );
    body.close();
    p_draw.fill_path(&body, FillRule::NonZero, tint);

    draw_animated_liquid(
        p_draw,
        cx,
        shoulder_y + 2.0,
        bot_y - 6.0,
        body_hw,
        fill,
        phase,
        splash,
        p,
        &inner_bounds,
    );

    let mut shine = Path::new();
    shine.move_to(cx - body_hw + 7.0, shoulder_y + 8.0);
    shine.line_to(cx - body_hw + 7.0, bot_y - 16.0);
    p_draw.stroke_path(
        &shine,
        StrokeStyle::new(3.0).cap(LineCap::Round),
        Color::hex(0xFFFFFF).alpha(if p.is_dark { 0.16 } else { 0.65 }),
    );

    p_draw.stroke_path(
        &body,
        StrokeStyle::new(1.7).cap(LineCap::Round).join(LineJoin::Round),
        wall,
    );

    let cap_rect = Rect::new(cx - neck_hw - 2.0, cap_top, (neck_hw + 2.0) * 2.0, 15.0);
    let cap_col = if p.is_dark {
        Color::hex(0x3A3A3A)
    } else {
        Color::hex(0xDCE4EC)
    };
    p_draw.rounded(cap_rect, 4.5, cap_col);
    p_draw.rect(
        Rect::new(cx - neck_hw + 2.0, cap_top + 7.0, (neck_hw - 2.0) * 2.0, 1.0),
        wall,
    );
}

/// Style 4: Zen Wide-Bellied Artisan Glass Teacup (茶杯)
fn draw_teacup(p_draw: &mut Painter<'_>, fill: f32, phase: f32, splash: f32, p: Palette) {
    let (w, _) = p_draw.size();
    let cx = w * 0.5;
    let top_y = 46.0_f32;
    let bot_y = 132.0_f32;
    let top_hw = 45.0_f32;
    let foot_hw = 22.0_f32;
    let (_, tint, rim_back, wall, rim_front) = glass_colors(p);

    let outer_half_w = |y: f32| -> f32 {
        let t = ((y - top_y) / (bot_y - top_y)).clamp(0.0, 1.0);
        let curve = (1.0 - t * t).sqrt();
        lerp(foot_hw, top_hw, curve)
    };

    let inner_bounds = |y: f32| -> (f32, f32) {
        let half = (outer_half_w(y) - 4.0).max(8.0);
        (cx - half, cx + half)
    };

    let mut outer = Path::new();
    let steps = 20;
    outer.move_to(cx - top_hw, top_y);
    for i in 1..=steps {
        let t = i as f32 / steps as f32;
        let y = lerp(top_y, bot_y, t);
        outer.line_to(cx - outer_half_w(y), y);
    }
    outer.line_to(cx + foot_hw, bot_y);
    for i in (0..steps).rev() {
        let t = i as f32 / steps as f32;
        let y = lerp(top_y, bot_y, t);
        outer.line_to(cx + outer_half_w(y), y);
    }
    let outer_rect = Rect::new(cx - top_hw, top_y, top_hw * 2.0, bot_y - top_y + 4.0);
    // 3D cylindrical glass wall sheen gradient (darker silver-blue edges, translucent crystal center)
    p_draw.fill_path_gradient(
        &outer,
        FillRule::NonZero,
        GradientShape::Linear(90.0),
        &[
            ColorStop::new(
                Color::hex(if p.is_dark { 0x90B0C8 } else { 0x8BA6BF }).alpha(if p.is_dark { 0.22 } else { 0.34 }),
                0.0,
            ),
            ColorStop::new(tint, 0.22),
            ColorStop::new(Color::hex(0xFFFFFF).alpha(if p.is_dark { 0.05 } else { 0.22 }), 0.50),
            ColorStop::new(tint, 0.78),
            ColorStop::new(
                Color::hex(if p.is_dark { 0x90B0C8 } else { 0x8BA6BF }).alpha(if p.is_dark { 0.24 } else { 0.36 }),
                1.0,
            ),
        ],
        outer_rect,
    );

    draw_ellipse_arc(p_draw, cx, top_y, top_hw, 6.5, true, 1.2, rim_back);

    draw_animated_liquid(
        p_draw,
        cx,
        top_y + 15.0,
        bot_y - 5.0,
        top_hw,
        fill,
        phase,
        splash,
        p,
        &inner_bounds,
    );

    p_draw.rounded(
        Rect::new(cx - foot_hw + 1.0, bot_y - 1.0, (foot_hw - 1.0) * 2.0, 4.5),
        2.0,
        wall.alpha(0.45),
    );

    let mut shine = Path::new();
    shine.move_to(cx - top_hw + 9.0, top_y + 16.0);
    shine.cubic_to(
        cx - top_hw + 10.0,
        top_y + 44.0,
        cx - foot_hw - 6.0,
        bot_y - 18.0,
        cx - foot_hw + 1.0,
        bot_y - 10.0,
    );
    p_draw.stroke_path(
        &shine,
        StrokeStyle::new(2.8).cap(LineCap::Round),
        Color::hex(0xFFFFFF).alpha(if p.is_dark { 0.16 } else { 0.65 }),
    );

    p_draw.stroke_path(
        &outer,
        StrokeStyle::new(1.7).cap(LineCap::Round).join(LineJoin::Round),
        wall,
    );
    draw_ellipse_arc(p_draw, cx, top_y, top_hw, 6.5, false, 1.6, rim_front);
}

fn draw_ellipse_arc(
    p_draw: &mut Painter<'_>,
    cx: f32,
    cy: f32,
    rx: f32,
    ry: f32,
    back_half: bool,
    width: f32,
    color: Color,
) {
    let mut arc = Path::new();
    let offset = if back_half { std::f32::consts::PI } else { 0.0 };
    for i in 0..=24 {
        let a = offset + (i as f32 / 24.0) * std::f32::consts::PI;
        let x = cx + rx * a.cos();
        let y = cy + ry * a.sin();
        if i == 0 {
            arc.move_to(x, y);
        } else {
            arc.line_to(x, y);
        }
    }
    p_draw.stroke_path(&arc, StrokeStyle::new(width).cap(LineCap::Round), color);
}

/// Live 60fps light-skeuomorphic 3D satin champagne-gold Sit -> Stand figure
/// matching the exact sculptural metallic-satin model of the macOS status bar icon.
pub fn stand_figure_canvas(ui: &mut Ui<'_>, progress: f32, phase: f32, p: Palette) {
    let progress = progress.clamp(0.0, 1.0);
    ui.canvas(168, 162).paint(move |painter| {
        draw_satin_stand_scene(painter, progress, phase, p);
    });
}

fn draw_satin_stand_scene(p_draw: &mut Painter<'_>, t: f32, phase: f32, p: Palette) {
    let (w, _) = p_draw.size();
    let cx = w * 0.5;
    let floor_y = 144.0_f32;
    let ease = smoothstep(t);
    let breath = (phase * 2.2).sin();
    let sway = (phase * 1.5).cos();
    let type_l = (phase * 4.2).sin() * (1.0 - ease);
    let type_r = (phase * 4.2 + 2.2).sin() * (1.0 - ease);

    // 3D Satin Champagne-Gold metallic ramp (matches status bar figure!)
    let gold_shadow = Color::hex(0x9E6932);
    let gold_mid = Color::hex(0xD89E56);
    let gold_light = Color::hex(0xF3D4A0);
    let gold_spec = Color::hex(0xFFF3DC).alpha(0.75);

    let chair_frame = if p.is_dark {
        Color::hex(0x6E737B)
    } else {
        Color::hex(0x9AA1AC)
    };
    let chair_cushion = if p.is_dark {
        Color::hex(0x3A3D42)
    } else {
        Color::hex(0xE3E6EB)
    };

    // 1. Subtle ground contact ellipse shadow
    p_draw.rounded(
        Rect::new(28.0, floor_y - 2.0, w - 56.0, 6.0),
        3.0,
        if p.is_dark {
            Color::hex(0x000000).alpha(0.32)
        } else {
            Color::hex(0x000000).alpha(0.06)
        },
    );

    // 2. Soft radial warm champagne aura behind figure as it stands up
    if ease > 0.08 {
        let halo_r = lerp(24.0, 50.0, ease) + breath * 2.8;
        let halo_cx = lerp(74.0, cx, ease);
        let halo_cy = lerp(88.0, 74.0, ease);
        let halo_rect = Rect::new(
            halo_cx - halo_r,
            halo_cy - halo_r,
            halo_r * 2.0,
            halo_r * 2.0,
        );
        let mut halo_path = Path::new();
        for i in 0..32 {
            let a = (i as f32 / 32.0) * std::f32::consts::TAU;
            let x = halo_cx + halo_r * a.cos();
            let y = halo_cy + halo_r * a.sin();
            if i == 0 {
                halo_path.move_to(x, y);
            } else {
                halo_path.line_to(x, y);
            }
        }
        halo_path.close();
        p_draw.fill_path_gradient(
            &halo_path,
            FillRule::NonZero,
            GradientShape::Radial,
            &[
                ColorStop::new(
                    gold_mid.alpha(if p.is_dark { 0.16 * ease } else { 0.14 * ease }),
                    0.0,
                ),
                ColorStop::new(gold_mid.alpha(0.0), 1.0),
            ],
            halo_rect,
        );
    }

    // 3. Minimalist brushed-aluminum desk chair (fades subtly as figure rises into stretch)
    let chair_alpha = lerp(0.85, 0.28, ease);
    let chair_x = 42.0_f32;
    let seat_y = 109.0_f32;

    let mut base = Path::new();
    base.move_to(chair_x + 12.0, seat_y + 4.0);
    base.line_to(chair_x + 12.0, floor_y - 6.0);
    base.move_to(chair_x - 2.0, floor_y - 2.5);
    base.line_to(chair_x + 12.0, floor_y - 7.0);
    base.line_to(chair_x + 26.0, floor_y - 2.5);
    p_draw.stroke_path(
        &base,
        StrokeStyle::new(2.8).cap(LineCap::Round).join(LineJoin::Round),
        chair_frame.alpha(chair_alpha),
    );

    let mut backrest = Path::new();
    backrest.move_to(chair_x - 3.0, 68.0);
    backrest.cubic_to(chair_x, 86.0, chair_x + 2.0, 96.0, chair_x + 2.0, seat_y);
    backrest.line_to(chair_x + 28.0, seat_y);
    p_draw.stroke_path(
        &backrest,
        StrokeStyle::new(5.5).cap(LineCap::Round).join(LineJoin::Round),
        chair_cushion.alpha(chair_alpha),
    );
    p_draw.stroke_path(
        &backrest,
        StrokeStyle::new(1.8).cap(LineCap::Round).join(LineJoin::Round),
        chair_frame.alpha(chair_alpha * 0.8),
    );

    // 4. Sculpted 3D Satin-Gold Figure (Seated t=0 -> Standing Arms-Raised Stretch t=1)
    let hip = quad_bezier((58.0, 101.0), (74.0, 95.0), (cx, 91.0), ease);
    let shoulder_base = quad_bezier((60.0, 66.0), (74.0, 58.0), (cx, 54.0), ease);
    let shoulder = (
        shoulder_base.0 + sway * 1.0,
        shoulder_base.1 + breath * 1.9,
    );
    let head = (
        lerp(65.0, cx, ease) + sway * 1.3,
        shoulder.1 - 17.0 + breath * 0.8,
    );

    let foot_l = (lerp(80.0, cx - 14.0, ease), floor_y - 4.0);
    let foot_r = (lerp(90.0, cx + 14.0, ease), floor_y - 4.0);
    let knee_l = quad_bezier((82.0, 102.0), (78.0, 110.0), (cx - 10.5, 117.0), ease);
    let knee_r = quad_bezier((90.0, 103.0), (86.0, 110.0), (cx + 10.5, 117.0), ease);

    // Arms: seated typing -> iconic V-shaped raised stretch from tray_stand!
    let elbow_l = quad_bezier(
        (68.0, 80.0 + type_l),
        (58.0, 64.0),
        (cx - 24.0 + sway * 1.3, 44.0 + sway * 2.0),
        ease,
    );
    let hand_l = quad_bezier(
        (90.0, 80.0 + type_l * 2.4),
        (62.0, 50.0),
        (cx - 33.0 + sway * 2.0, 24.0 + sway * 3.2),
        ease,
    );
    let elbow_r = quad_bezier(
        (72.0, 82.0 + type_r),
        (94.0, 64.0),
        (cx + 24.0 - sway * 1.3, 44.0 - sway * 2.0),
        ease,
    );
    let hand_r = quad_bezier(
        (95.0, 82.0 + type_r * 2.4),
        (102.0, 50.0),
        (cx + 33.0 - sway * 2.0, 24.0 - sway * 3.2),
        ease,
    );

    // Helper: draw 3D beveled satin-gold limb (outer shadow -> mid gold -> inner champagne sheen)
    let draw_satin_limb = |p_draw: &mut Painter<'_>, pts: &[(f32, f32)], w_outer: f32, depth_dim: f32| {
        stroke_polyline(p_draw, pts, w_outer, gold_shadow.alpha(depth_dim));
        stroke_polyline(p_draw, pts, w_outer * 0.78, gold_mid.alpha(depth_dim));
        let shifted: Vec<(f32, f32)> = pts.iter().map(|&(x, y)| (x - 1.1, y - 1.1)).collect();
        stroke_polyline(p_draw, &shifted, w_outer * 0.34, gold_light.alpha(depth_dim * 0.85));
    };

    // Back limbs
    draw_satin_limb(p_draw, &[hip, knee_l, foot_l], 10.5, 0.86);
    draw_satin_limb(p_draw, &[shoulder, elbow_l, hand_l], 8.6, 0.88);

    // Sculpted 3D satin torso capsule
    draw_satin_limb(p_draw, &[hip, shoulder], 18.5, 1.0);

    // Front limbs
    draw_satin_limb(p_draw, &[hip, knee_r, foot_r], 10.8, 1.0);
    draw_satin_limb(p_draw, &[shoulder, elbow_r, hand_r], 8.8, 1.0);

    // Sculpted 3D satin head sphere with radial light gradient + glossy specular dot
    let hr = 11.2_f32;
    let head_rect = Rect::new(head.0 - hr, head.1 - hr, hr * 2.0, hr * 2.0);
    let mut head_path = Path::new();
    for i in 0..28 {
        let a = (i as f32 / 28.0) * std::f32::consts::TAU;
        let x = head.0 + hr * a.cos();
        let y = head.1 + hr * a.sin();
        if i == 0 {
            head_path.move_to(x, y);
        } else {
            head_path.line_to(x, y);
        }
    }
    head_path.close();
    p_draw.fill_path_gradient(
        &head_path,
        FillRule::NonZero,
        GradientShape::Linear(135.0),
        &[
            ColorStop::new(gold_light, 0.0),
            ColorStop::new(gold_mid, 0.55),
            ColorStop::new(gold_shadow, 1.0),
        ],
        head_rect,
    );
    // Crisp satin highlight on upper-left of head
    p_draw.rounded(
        Rect::new(head.0 - hr * 0.48, head.1 - hr * 0.56, 5.4, 3.6),
        1.8,
        gold_spec,
    );
}

fn stroke_polyline(p_draw: &mut Painter<'_>, pts: &[(f32, f32)], width: f32, color: Color) {
    if pts.len() < 2 {
        return;
    }
    let mut path = Path::new();
    path.move_to(pts[0].0, pts[0].1);
    for &(x, y) in &pts[1..] {
        path.line_to(x, y);
    }
    p_draw.stroke_path(
        &path,
        StrokeStyle::new(width).cap(LineCap::Round).join(LineJoin::Round),
        color,
    );
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn smoothstep(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn quad_bezier(p0: (f32, f32), p1: (f32, f32), p2: (f32, f32), t: f32) -> (f32, f32) {
    let u = 1.0 - t;
    (
        u * u * p0.0 + 2.0 * u * t * p1.0 + t * t * p2.0,
        u * u * p0.1 + 2.0 * u * t * p1.1 + t * t * p2.1,
    )
}
