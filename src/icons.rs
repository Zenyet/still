use cpui::{Color, FillRule, LineCap, LineJoin, Painter, Path, StrokeStyle, Ui};

/// Minimalist brand mark: open ring + centered droplet silhouette (16x16).
pub fn brand_mark(ui: &mut Ui<'_>, color: Color) {
    ui.canvas(16, 16).paint(move |p| {
        draw_brand_mark(p, color);
    });
}

fn draw_brand_mark(p: &mut Painter<'_>, color: Color) {
    let mut ring = Path::new();
    let cx = 8.0;
    let cy = 8.2;
    let r = 6.2;
    let steps = 28;
    let start_deg: f32 = -52.0;
    let end_deg: f32 = 232.0;
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let deg = start_deg + (end_deg - start_deg) * t;
        let rad = deg.to_radians();
        let x = cx + r * rad.cos();
        let y = cy + r * rad.sin();
        if i == 0 {
            ring.move_to(x, y);
        } else {
            ring.line_to(x, y);
        }
    }
    p.stroke_path(
        &ring,
        StrokeStyle::new(1.35).cap(LineCap::Round),
        color.alpha(0.55),
    );

    let mut drop = Path::new();
    drop.move_to(8.0, 3.0);
    drop.cubic_to(8.0, 3.0, 11.2, 6.8, 11.2, 8.9);
    drop.cubic_to(11.2, 10.7, 9.77, 12.1, 8.0, 12.1);
    drop.cubic_to(6.23, 12.1, 4.8, 10.7, 4.8, 8.9);
    drop.cubic_to(4.8, 6.8, 8.0, 3.0, 8.0, 3.0);
    drop.close();
    p.fill_path(&drop, FillRule::NonZero, color);
}

/// Precision vector water droplet icon (18x18), SVG-grade cubic curves.
pub fn water_icon(ui: &mut Ui<'_>, size: f32, color: Color) {
    ui.canvas(size, size).paint(move |p| {
        let (w, h) = p.size();
        let s = w.min(h) / 18.0;

        let mut drop = Path::new();
        drop.move_to(9.0 * s, 2.2 * s);
        drop.cubic_to(9.0 * s, 2.2 * s, 14.3 * s, 8.2 * s, 14.3 * s, 11.3 * s);
        drop.cubic_to(14.3 * s, 14.23 * s, 11.93 * s, 16.4 * s, 9.0 * s, 16.4 * s);
        drop.cubic_to(6.07 * s, 16.4 * s, 3.7 * s, 14.23 * s, 3.7 * s, 11.3 * s);
        drop.cubic_to(3.7 * s, 8.2 * s, 9.0 * s, 2.2 * s, 9.0 * s, 2.2 * s);
        drop.close();

        p.fill_path(&drop, FillRule::NonZero, color.alpha(0.14));
        p.stroke_path(
            &drop,
            StrokeStyle::new(1.45 * s)
                .cap(LineCap::Round)
                .join(LineJoin::Round),
            color,
        );

        let mut shine = Path::new();
        shine.move_to(6.5 * s, 11.2 * s);
        shine.cubic_to(6.5 * s, 12.6 * s, 7.4 * s, 13.7 * s, 8.8 * s, 13.9 * s);
        p.stroke_path(
            &shine,
            StrokeStyle::new(1.25 * s).cap(LineCap::Round),
            color.alpha(0.85),
        );
    });
}

/// Precision vector posture / stand-up icon (18x18): balanced horizon & rising arrow.
pub fn stand_icon(ui: &mut Ui<'_>, size: f32, color: Color) {
    ui.canvas(size, size).paint(move |p| {
        let (w, h) = p.size();
        let s = w.min(h) / 18.0;

        let mut base = Path::new();
        base.move_to(3.2 * s, 15.0 * s);
        base.line_to(14.8 * s, 15.0 * s);
        p.stroke_path(
            &base,
            StrokeStyle::new(1.45 * s).cap(LineCap::Round),
            color.alpha(0.55),
        );

        let mut stem = Path::new();
        stem.move_to(9.0 * s, 12.2 * s);
        stem.line_to(9.0 * s, 3.4 * s);
        p.stroke_path(
            &stem,
            StrokeStyle::new(1.5 * s).cap(LineCap::Round),
            color,
        );

        let mut head = Path::new();
        head.move_to(5.4 * s, 6.8 * s);
        head.line_to(9.0 * s, 3.2 * s);
        head.line_to(12.6 * s, 6.8 * s);
        p.stroke_path(
            &head,
            StrokeStyle::new(1.5 * s)
                .cap(LineCap::Round)
                .join(LineJoin::Round),
            color,
        );

        let mut wings = Path::new();
        wings.move_to(5.5 * s, 11.5 * s);
        wings.line_to(12.5 * s, 11.5 * s);
        p.stroke_path(
            &wings,
            StrokeStyle::new(1.25 * s).cap(LineCap::Round),
            color.alpha(0.45),
        );
    });
}

/// Dynamically renders a 44x44 (@2x Retina) light-skeuomorphic 3D glass tumbler
/// whose bright cyan-blue liquid level rises smoothly from `0.0` (empty) to `1.0` (full).
pub fn render_tray_water_rgba(progress: f32) -> (Vec<u8>, u32, u32) {
    let size: u32 = 44;
    let fill = progress.clamp(0.0, 1.0);
    let mut rgba = vec![0u8; (size * size * 4) as usize];

    let top_y = 0.14_f32;
    let bot_y = 0.87_f32;
    let top_hw = 0.34_f32;
    let bot_hw = 0.24_f32;
    let wall_t = 0.055_f32;

    let water_bot = bot_y - 0.08;
    let water_top = lerp(water_bot, top_y + 0.12, fill);

    for py in 0..size {
        for px in 0..size {
            let mut acc_r = 0.0_f32;
            let mut acc_g = 0.0_f32;
            let mut acc_b = 0.0_f32;
            let mut acc_a = 0.0_f32;

            for sy in 0..3 {
                for sx in 0..3 {
                    let x = (px as f32 + (sx as f32 + 0.5) / 3.0) / size as f32;
                    let y = (py as f32 + (sy as f32 + 0.5) / 3.0) / size as f32;

                    let mut sr = 0.0_f32;
                    let mut sg = 0.0_f32;
                    let mut sb = 0.0_f32;
                    let mut sa = 0.0_f32;

                    // Glass body bounds at y
                    if y >= top_y - 0.055 && y <= bot_y + 0.045 {
                        let ty = ((y - top_y) / (bot_y - top_y)).clamp(0.0, 1.0);
                        let hw = lerp(top_hw, bot_hw, ty);
                        let dx = (x - 0.5).abs();

                        // Elliptical top rim
                        let rim_dx = (x - 0.5) / top_hw;
                        let rim_dy = (y - top_y) / 0.052;
                        let rim_d = (rim_dx * rim_dx + rim_dy * rim_dy).sqrt();

                        // Elliptical bottom base
                        let base_dx = (x - 0.5) / bot_hw;
                        let base_dy = (y - bot_y) / 0.042;
                        let base_d = (base_dx * base_dx + base_dy * base_dy).sqrt();

                        let in_body = y >= top_y && y <= bot_y && dx <= hw;
                        let in_base = y > bot_y && base_d <= 1.0;

                        if in_body || in_base || rim_d <= 1.0 {
                            // Subtle translucent frosted glass interior
                            blend_over(&mut sr, &mut sg, &mut sb, &mut sa, 225.0, 236.0, 246.0, 0.34);

                            // Water fill inside glass walls
                            if fill > 0.02 && dx <= (hw - wall_t) && y <= water_bot + 0.03 {
                                let surf_dy = (y - water_top) / 0.04;
                                let surf_dx = (x - 0.5) / (hw - wall_t).max(0.05);
                                let in_surf = surf_dx * surf_dx + surf_dy * surf_dy <= 1.0;
                                let in_liq = y >= water_top && y <= water_bot;

                                if in_liq || in_surf {
                                    // 3D cylindrical liquid shading: bright glossy aqua center, rich cyan sides
                                    let norm_x = (dx / (hw - wall_t).max(0.05)).clamp(0.0, 1.0);
                                    let depth = ((y - water_top) / (water_bot - water_top).max(0.05)).clamp(0.0, 1.0);
                                    let wr = lerp(38.0, 8.0, norm_x * 0.65 + depth * 0.35);
                                    let wg = lerp(214.0, 148.0, norm_x * 0.55 + depth * 0.45);
                                    let wb = lerp(255.0, 232.0, norm_x * 0.35 + depth * 0.30);
                                    blend_over(&mut sr, &mut sg, &mut sb, &mut sa, wr, wg, wb, 0.94);

                                    if in_surf && y <= water_top + 0.04 {
                                        // Luminous water top surface highlight
                                        blend_over(&mut sr, &mut sg, &mut sb, &mut sa, 180.0, 240.0, 255.0, 0.45);
                                    }
                                }
                            }

                            // Thick glass base bevel
                            if (y >= bot_y - 0.075 && y <= bot_y && dx <= hw) || in_base {
                                blend_over(&mut sr, &mut sg, &mut sb, &mut sa, 210.0, 224.0, 238.0, 0.48);
                            }

                            // Left glossy specular highlight streak on glass
                            let shine_x = 0.5 - hw + wall_t * 1.45;
                            if y >= top_y + 0.08 && y <= bot_y - 0.10 && (x - shine_x).abs() <= 0.028 {
                                blend_over(&mut sr, &mut sg, &mut sb, &mut sa, 255.0, 255.0, 255.0, 0.58);
                            }

                            // Crisp 3D slate-silver glass wall rim outline
                            if (in_body && dx >= hw - wall_t)
                                || (rim_d >= 0.84 && rim_d <= 1.05)
                                || (in_base && base_d >= 0.78)
                            {
                                blend_over(&mut sr, &mut sg, &mut sb, &mut sa, 112.0, 136.0, 160.0, 0.88);
                            }
                        }
                    }

                    acc_r += sr * sa;
                    acc_g += sg * sa;
                    acc_b += sb * sa;
                    acc_a += sa;
                }
            }

            let out_a = (acc_a / 9.0).clamp(0.0, 1.0);
            let idx = ((py * size + px) * 4) as usize;
            if out_a > 0.004 {
                rgba[idx] = (acc_r / acc_a).clamp(0.0, 255.0).round() as u8;
                rgba[idx + 1] = (acc_g / acc_a).clamp(0.0, 255.0).round() as u8;
                rgba[idx + 2] = (acc_b / acc_a).clamp(0.0, 255.0).round() as u8;
                rgba[idx + 3] = (out_a * 255.0).round() as u8;
            }
        }
    }

    (rgba, size, size)
}

/// Dynamically renders a 44x44 (@2x Retina) light-skeuomorphic satin champagne-gold figure
/// that smoothly transitions from seated (`0.0`) to full arms-raised standing stretch (`1.0`).
pub fn render_tray_stand_rgba(progress: f32) -> (Vec<u8>, u32, u32) {
    let size: u32 = 44;
    let t = smoothstep(progress.clamp(0.0, 1.0));
    let mut rgba = vec![0u8; (size * size * 4) as usize];

    // Normalized [0..1] articulated joints interpolating from seated -> standing stretch
    let hip = (lerp(0.40, 0.50, t), lerp(0.68, 0.58, t));
    let sh = (lerp(0.42, 0.50, t), lerp(0.42, 0.34, t));
    let head = (lerp(0.46, 0.50, t), lerp(0.24, 0.18, t));
    let head_r = 0.095_f32;

    let knee_l = (lerp(0.62, 0.43, t), lerp(0.69, 0.74, t));
    let foot_l = (lerp(0.64, 0.39, t), 0.89);
    let knee_r = (lerp(0.68, 0.57, t), lerp(0.70, 0.74, t));
    let foot_r = (lerp(0.70, 0.61, t), 0.89);

    let elbow_l = (lerp(0.50, 0.31, t), lerp(0.53, 0.27, t));
    let hand_l = (lerp(0.68, 0.21, t), lerp(0.54, 0.14, t));
    let elbow_r = (lerp(0.54, 0.69, t), lerp(0.55, 0.27, t));
    let hand_r = (lerp(0.72, 0.79, t), lerp(0.56, 0.14, t));

    for py in 0..size {
        for px in 0..size {
            let mut acc_r = 0.0_f32;
            let mut acc_g = 0.0_f32;
            let mut acc_b = 0.0_f32;
            let mut acc_a = 0.0_f32;

            for sy in 0..3 {
                for sx in 0..3 {
                    let x = (px as f32 + (sx as f32 + 0.5) / 3.0) / size as f32;
                    let y = (py as f32 + (sy as f32 + 0.5) / 3.0) / size as f32;

                    // Compute smooth SDF to the sculpted figure
                    let d_head = ((x - head.0).powi(2) + (y - head.1).powi(2)).sqrt() - head_r;
                    let d_torso = dist_segment((x, y), hip, sh) - 0.088;
                    let d_leg_l = dist_segment((x, y), hip, knee_l)
                        .min(dist_segment((x, y), knee_l, foot_l))
                        - 0.050;
                    let d_leg_r = dist_segment((x, y), hip, knee_r)
                        .min(dist_segment((x, y), knee_r, foot_r))
                        - 0.050;
                    let d_arm_l = dist_segment((x, y), sh, elbow_l)
                        .min(dist_segment((x, y), elbow_l, hand_l))
                        - 0.044;
                    let d_arm_r = dist_segment((x, y), sh, elbow_r)
                        .min(dist_segment((x, y), elbow_r, hand_r))
                        - 0.044;

                    let d = d_head
                        .min(d_torso)
                        .min(d_leg_l)
                        .min(d_leg_r)
                        .min(d_arm_l)
                        .min(d_arm_r);

                    // Subtle chair silhouette when seated (fades out as t -> 1)
                    let chair_a = (1.0 - t) * 0.72;
                    let mut sr = 0.0_f32;
                    let mut sg = 0.0_f32;
                    let mut sb = 0.0_f32;
                    let mut sa = 0.0_f32;

                    if chair_a > 0.05 {
                        let d_ch = dist_segment((x, y), (0.24, 0.44), (0.27, 0.75))
                            .min(dist_segment((x, y), (0.27, 0.75), (0.52, 0.75)))
                            .min(dist_segment((x, y), (0.38, 0.75), (0.38, 0.90)))
                            - 0.025;
                        if d_ch <= 0.0 {
                            blend_over(&mut sr, &mut sg, &mut sb, &mut sa, 150.0, 156.0, 166.0, chair_a);
                        }
                    }

                    if d <= 0.0 {
                        // Satin 3D champagne-gold bevel shading based on interior depth & top-left light
                        let bevel = ((-d) / 0.055).clamp(0.0, 1.0);
                        let light = (0.65 - (x - 0.38) * 0.7 - (y - 0.28) * 0.45).clamp(0.0, 1.0);
                        let spec = (bevel * 0.65 + light * 0.35).clamp(0.0, 1.0);
                        let r = lerp(168.0, 246.0, spec);
                        let g = lerp(116.0, 214.0, spec);
                        let b = lerp(66.0, 166.0, spec);
                        blend_over(&mut sr, &mut sg, &mut sb, &mut sa, r, g, b, 1.0);
                    }

                    acc_r += sr * sa;
                    acc_g += sg * sa;
                    acc_b += sb * sa;
                    acc_a += sa;
                }
            }

            let out_a = (acc_a / 9.0).clamp(0.0, 1.0);
            let idx = ((py * size + px) * 4) as usize;
            if out_a > 0.004 {
                rgba[idx] = (acc_r / acc_a).clamp(0.0, 255.0).round() as u8;
                rgba[idx + 1] = (acc_g / acc_a).clamp(0.0, 255.0).round() as u8;
                rgba[idx + 2] = (acc_b / acc_a).clamp(0.0, 255.0).round() as u8;
                rgba[idx + 3] = (out_a * 255.0).round() as u8;
            }
        }
    }

    (rgba, size, size)
}

/// Generates a crisp 36x36 (18x18 @2x Retina) monochrome RGBA template icon for paused macOS menu bar state.
pub fn tray_template_rgba() -> (Vec<u8>, u32, u32) {
    let size: u32 = 36;
    let mut rgba = vec![0u8; (size * size * 4) as usize];

    for py in 0..size {
        for px in 0..size {
            let mut coverage = 0.0_f32;
            for sy in 0..4 {
                for sx in 0..4 {
                    let x = (px as f32 + (sx as f32 + 0.5) * 0.25) / size as f32;
                    let y = (py as f32 + (sy as f32 + 0.5) * 0.25) / size as f32;

                    let in_drop = point_in_droplet(x, y);

                    let dx = x - 0.5;
                    let dy = y - 0.52;
                    let dist = (dx * dx + dy * dy).sqrt();
                    let angle = dy.atan2(dx).to_degrees();
                    let in_arc = (dist - 0.41).abs() <= 0.036 && !(angle > -128.0 && angle < -52.0);

                    if in_drop || in_arc {
                        coverage += 1.0;
                    }
                }
            }
            let alpha = ((coverage / 16.0).clamp(0.0, 1.0) * 255.0).round() as u8;
            let idx = ((py * size + px) * 4) as usize;
            #[cfg(target_os = "macos")]
            let (r, g, b) = (0_u8, 0_u8, 0_u8);
            // Windows / Linux do not auto-invert template icons; use neutral silver-gray
            // so the paused tray icon stays legible on both dark and light taskbars.
            #[cfg(not(target_os = "macos"))]
            let (r, g, b) = (168_u8, 178_u8, 190_u8);
            rgba[idx] = r;
            rgba[idx + 1] = g;
            rgba[idx + 2] = b;
            rgba[idx + 3] = alpha;
        }
    }

    (rgba, size, size)
}

fn point_in_droplet(x: f32, y: f32) -> bool {
    let top_y = 0.16;
    let cy = 0.60;
    let r = 0.205;

    if y < top_y || y > cy + r {
        return false;
    }

    let dx = (x - 0.5).abs();
    if y >= cy {
        let dy = y - cy;
        dx * dx + dy * dy <= r * r
    } else {
        let t = ((y - top_y) / (cy - top_y)).clamp(0.0, 1.0);
        let half_w = r * t.powf(0.88) * (1.0 - 0.12 * (1.0 - t));
        dx <= half_w
    }
}

fn dist_segment(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let abx = b.0 - a.0;
    let aby = b.1 - a.1;
    let apx = p.0 - a.0;
    let apy = p.1 - a.1;
    let len2 = abx * abx + aby * aby;
    let t = if len2 > 1e-6 {
        ((apx * abx + apy * aby) / len2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let cx = a.0 + abx * t;
    let cy = a.1 + aby * t;
    ((p.0 - cx).powi(2) + (p.1 - cy).powi(2)).sqrt()
}

fn blend_over(
    dr: &mut f32,
    dg: &mut f32,
    db: &mut f32,
    da: &mut f32,
    sr: f32,
    sg: f32,
    sb: f32,
    sa: f32,
) {
    let out_a = sa + *da * (1.0 - sa);
    if out_a > 1e-6 {
        *dr = (sr * sa + *dr * *da * (1.0 - sa)) / out_a;
        *dg = (sg * sa + *dg * *da * (1.0 - sa)) / out_a;
        *db = (sb * sa + *db * *da * (1.0 - sa)) / out_a;
        *da = out_a;
    }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn smoothstep(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
