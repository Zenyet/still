use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

use cpui::{
    App, AppControl, Color, IconName, Key, Motion, Options, Rect, Shortcut, Sizing, Ui, Window,
};

use crate::animations::{
    nano_vessel_water_canvas, nano_vessel_water_nudge, stand_figure_canvas, water_vessel_canvas,
    water_vessel_mini,
};
use crate::assets::AppAssets;
use crate::icons::{stand_icon, water_icon};
use crate::macos::{
    is_launch_at_login_enabled, play_gentle_sound, send_system_notification, set_launch_at_login,
};
use crate::state::{
    ActiveNudge, AppearancePref, CatBreed, CupStyle, EventKind, ReminderEngine, ScheduleMode,
    SciencePreset, format_countdown,
};
use crate::theme::{Palette, dark_theme, light_theme};
use crate::tray::{TrayCommand, TrayController};

pub const POPOVER_W: f32 = 476.0;
pub const POPOVER_H: f32 = 386.0;
pub const SETTINGS_W: f32 = 460.0;
pub const SETTINGS_H: f32 = 548.0;
pub const NUDGE_W: f32 = 384.0;
pub const NUDGE_H: f32 = 104.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsTab {
    Rhythm,
    Schedule,
    History,
    Appearance,
    Alerts,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreviewTarget {
    PopoverLight,
    SettingsRhythmLight,
    SettingsRhythmDark,
    SettingsAppearanceLight,
    SettingsAppearanceDark,
    SettingsAlertsLight,
}

pub struct StillApp {
    pub engine: ReminderEngine,
    pub assets: AppAssets,
    pub preview_override: Option<PreviewTarget>,

    tray: Option<TrayController>,
    tray_rx: Option<Receiver<TrayCommand>>,
    ticker_started: bool,

    /// Physical pixel coordinates (bottom-center of clicked macOS status bar item).
    popover_anchor_phys: Option<(f64, f64, f64)>,
    popover_positioned: bool,
    popover_was_focused: bool,
    popover_opened_at: Instant,
    popover_last_hidden_at: Option<Instant>,

    settings_positioned: bool,
    settings_tab: SettingsTab,
    /// Per-field custom mode flags (water_interval, cup_ml, daily_goal, stand_interval, break_mins, stand_goal).
    custom_modes: [bool; 6],
    /// Isolated preview-only nudge state so previewing in Settings NEVER mutates real timers or logs.
    preview_nudge: Option<ActiveNudge>,
    nudge_positioned: bool,
    appearance_applied: Option<AppearancePref>,

    anim_start: Instant,
    last_drink_at: Option<Instant>,
    /// Transient inline confirmation after undoing a drink (`(undone_ml, timestamp)`).
    last_undo_toast: Option<(u32, Instant)>,
    /// Tracks which popover bottom action button is hovered/pressed (full-area hit-test).
    popover_hot_btn: Option<u8>,
    popover_pressed_btn: Option<u8>,
    nudge_hot_btn: Option<u8>,
    nudge_pressed_btn: Option<u8>,
    launch_at_login: bool,
}

impl StillApp {
    pub fn new() -> Self {
        let now = Instant::now();
        Self {
            engine: ReminderEngine::load_or_default(),
            assets: AppAssets::load(),
            preview_override: None,
            tray: None,
            tray_rx: None,
            ticker_started: false,
            popover_anchor_phys: None,
            popover_positioned: false,
            popover_was_focused: false,
            popover_opened_at: now,
            popover_last_hidden_at: None,
            settings_positioned: false,
            settings_tab: SettingsTab::Rhythm,
            custom_modes: [false; 6],
            preview_nudge: None,
            nudge_positioned: false,
            appearance_applied: None,
            anim_start: now,
            last_drink_at: None,
            last_undo_toast: None,
            popover_hot_btn: None,
            popover_pressed_btn: None,
            nudge_hot_btn: None,
            nudge_pressed_btn: None,
            launch_at_login: is_launch_at_login_enabled(),
        }
    }

    /// Creates a deterministic state for offscreen Visual QA rendering.
    pub fn for_qa(target: PreviewTarget) -> Self {
        let now = Instant::now();
        let mut engine = ReminderEngine::sample_for_qa();
        engine.daily.water_ml = 1500;
        engine.daily.water_cups = 6;
        engine.daily.stand_count = 3;
        let settings_tab = match target {
            PreviewTarget::SettingsAppearanceLight | PreviewTarget::SettingsAppearanceDark => {
                SettingsTab::Appearance
            }
            PreviewTarget::SettingsAlertsLight => SettingsTab::Alerts,
            _ => SettingsTab::Rhythm,
        };
        Self {
            engine,
            assets: AppAssets::load(),
            preview_override: Some(target),
            tray: None,
            tray_rx: None,
            ticker_started: true,
            popover_anchor_phys: None,
            popover_positioned: true,
            popover_was_focused: true,
            popover_opened_at: now,
            popover_last_hidden_at: None,
            settings_positioned: true,
            settings_tab,
            custom_modes: [false, true, false, false, false, false],
            preview_nudge: None,
            nudge_positioned: true,
            appearance_applied: None,
            anim_start: now,
            last_drink_at: None,
            last_undo_toast: None,
            popover_hot_btn: None,
            popover_pressed_btn: None,
            nudge_hot_btn: None,
            nudge_pressed_btn: None,
            launch_at_login: false,
        }
    }

    pub fn popover_window() -> Window {
        Window::named("popover")
    }

    pub fn settings_window() -> Window {
        Window::named("settings")
    }

    pub fn nudge_window() -> Window {
        Window::named("nudge")
    }

    pub fn popover_options() -> Options {
        Options::new("Still")
            .size(POPOVER_W, POPOVER_H)
            .resizable(false)
            .decorations(false)
            .transparent(true)
            .always_on_top(true)
            .skip_taskbar(true)
            .themes(light_theme(), dark_theme())
    }

    /// Native macOS Settings window with real red/yellow/green traffic lights & integrated title bar.
    /// Kept floating (`always_on_top`) so macOS accessory-app activation never buries it behind
    /// other windows when the user clicks the status bar icon.
    pub fn settings_options() -> Options {
        Options::new("偏好设置")
            .size(SETTINGS_W, SETTINGS_H)
            .resizable(false)
            .integrated_title_bar(true)
            .always_on_top(true)
            .themes(light_theme(), dark_theme())
    }

    pub fn nudge_options() -> Options {
        Options::new("Still Reminder")
            .size(NUDGE_W, NUDGE_H)
            .resizable(false)
            .decorations(false)
            .transparent(true)
            .always_on_top(true)
            .focused(false)
            .skip_taskbar(true)
            .themes(light_theme(), dark_theme())
    }

    fn trigger_nudge(&mut self, kind: ActiveNudge, app: &mut AppControl<'_>) {
        self.engine.active_nudge = Some(kind);
        if self.engine.settings.sound_enabled {
            play_gentle_sound(kind);
        }
        if self.engine.settings.system_notification {
            match kind {
                ActiveNudge::Water => send_system_notification(
                    "Still · 该喝水了",
                    &format!(
                        "今日已饮用 {} / {} ml",
                        self.engine.daily.water_ml, self.engine.settings.daily_goal_ml
                    ),
                ),
                ActiveNudge::Stand => send_system_notification(
                    "Still · 起身活动一下",
                    &format!(
                        "已连续久坐 {} 分钟，离开屏幕远眺 {} 分钟",
                        self.engine.settings.stand_interval_mins,
                        self.engine.settings.break_duration_mins
                    ),
                ),
                ActiveNudge::BreakDone => send_system_notification(
                    "Still · 活动完成",
                    &format!(
                        "已起身活动 {} 分钟，可以回去坐下继续专注了",
                        self.engine.settings.break_duration_mins
                    ),
                ),
            }
        }
        if self.engine.settings.floating_nudge {
            self.nudge_positioned = false;
            app.open_window(Self::nudge_window(), Self::nudge_options());
        }
    }

    fn open_or_toggle_popover(
        &mut self,
        app: &mut AppControl<'_>,
        toggle: bool,
        anchor_phys: Option<(f64, f64, f64)>,
    ) {
        let win = Self::popover_window();
        if let Some((px, pt, pb)) = anchor_phys {
            if px != 0.0 || pt != 0.0 || pb != 0.0 {
                self.popover_anchor_phys = Some((px, pt, pb));
            }
        }

        if toggle {
            if app.is_window_visible(win) {
                app.hide_window(win);
                self.popover_was_focused = false;
                self.popover_last_hidden_at = Some(Instant::now());
                return;
            }
            if let Some(hidden_at) = self.popover_last_hidden_at
                && hidden_at.elapsed() < Duration::from_millis(280)
            {
                return;
            }
        }

        self.popover_positioned = false;
        self.popover_was_focused = false;
        self.popover_opened_at = Instant::now();
        if app.windows().contains(&win) {
            app.focus_window(win);
        } else {
            app.open_window(win, Self::popover_options());
        }
    }

    fn open_settings_from_app(&mut self, app: &mut AppControl<'_>) {
        self.settings_positioned = false;
        app.hide_window(Self::popover_window());
        app.open_window(Self::settings_window(), Self::settings_options());
    }

    fn handle_popover_shortcuts(&mut self, ui: &mut Ui<'_>) {
        if ui.shortcut_pressed(Shortcut::command('d')) {
            let ml = self.engine.settings.cup_ml;
            self.engine.record_water(ml);
            self.last_drink_at = Some(Instant::now());
        } else if ui.shortcut_pressed(Shortcut::command('s')) {
            if self.engine.is_on_break() {
                self.engine.finish_stand_break();
            } else {
                self.engine.start_stand_break();
            }
        } else if ui.shortcut_pressed(Shortcut::command('p')) {
            self.engine.toggle_pause();
        } else if ui.shortcut_pressed(Shortcut::command(',')) {
            self.settings_positioned = false;
            ui.open_window(Self::settings_window(), Self::settings_options());
            ui.hide_window();
        } else if ui.key_pressed(Key::Escape) {
            self.popover_was_focused = false;
            self.popover_last_hidden_at = Some(Instant::now());
            ui.hide_window();
        }
    }

    fn sync_appearance(&mut self, ui: &mut Ui<'_>) {
        if self.preview_override.is_some() {
            return;
        }
        if self.appearance_applied != Some(self.engine.settings.appearance) {
            ui.set_appearance(self.engine.settings.appearance.to_cpui());
            self.appearance_applied = Some(self.engine.settings.appearance);
        }
    }

    fn ui_popover(&mut self, ui: &mut Ui<'_>) {
        self.sync_appearance(ui);
        self.handle_popover_shortcuts(ui);

        if self.preview_override.is_none() {
            let focused = ui.window_focused();
            if focused {
                self.popover_was_focused = true;
            } else if self.popover_was_focused
                || self.popover_opened_at.elapsed() > Duration::from_millis(500)
            {
                self.popover_was_focused = false;
                self.popover_last_hidden_at = Some(Instant::now());
                ui.hide_window();
                return;
            }
        }

        if !self.popover_positioned {
            if let Some((phys_x, phys_top, phys_bottom)) = self.popover_anchor_phys {
                let monitors = ui.monitors();
                let target_monitor = monitors
                    .iter()
                    .copied()
                    .find(|m| {
                        let scale = m.scale.max(1.0) as f64;
                        let lx = (phys_x / scale) as f32;
                        let ly = ((phys_top + phys_bottom) * 0.5 / scale) as f32;
                        lx >= m.bounds.x
                            && lx <= m.bounds.right()
                            && ly >= m.bounds.y
                            && ly <= m.bounds.y + m.bounds.h
                    })
                    .or_else(|| {
                        monitors.iter().copied().find(|m| {
                            let scale = m.scale.max(1.0) as f64;
                            let lx = (phys_x / scale) as f32;
                            lx >= m.bounds.x && lx <= m.bounds.right()
                        })
                    })
                    .or_else(|| ui.window_monitor());

                if let Some(monitor) = target_monitor {
                    let scale = monitor.scale.max(1.0) as f64;
                    let logical_x = (phys_x / scale) as f32;
                    let logical_top = (phys_top / scale) as f32;
                    let logical_bottom = (phys_bottom / scale) as f32;
                    let logical_center_y = (logical_top + logical_bottom) * 0.5;
                    let area = monitor.work_area;
                    let area_bottom = area.y + area.h;
                    let min_x = area.x + 8.0;
                    let max_x = (area.right() - POPOVER_W - 8.0).max(min_x);
                    let clamped_x = (logical_x - POPOVER_W * 0.5).clamp(min_x, max_x);

                    let min_y = area.y + 4.0;
                    let max_y = (area_bottom - POPOVER_H - 8.0).max(min_y);
                    let is_bottom_tray = logical_center_y > monitor.bounds.y + monitor.bounds.h * 0.5
                        || logical_bottom + 6.0 + POPOVER_H > area_bottom;
                    let raw_y = if is_bottom_tray {
                        // Windows taskbar / Linux bottom panel: anchor popover above the tray icon.
                        (logical_top - POPOVER_H - 8.0).min(area_bottom - POPOVER_H - 8.0)
                    } else {
                        // macOS menu bar / Linux top panel: anchor popover below the tray icon.
                        logical_bottom + 6.0
                    };
                    let clamped_y = raw_y.clamp(min_y, max_y);
                    ui.set_window_position(clamped_x, clamped_y);
                }
            } else if let Some(monitor) = ui.window_monitor() {
                let area = monitor.work_area;
                let x = (area.right() - POPOVER_W - 14.0).max(area.x + 8.0);
                #[cfg(target_os = "windows")]
                let y = (area.y + area.h - POPOVER_H - 12.0).max(area.y + 8.0);
                #[cfg(not(target_os = "windows"))]
                let y = area.y + 8.0;
                ui.set_window_position(x, y);
            }
            self.popover_positioned = true;
        }

        let p = Palette::from_theme(&ui.theme());

        let phase = if self.preview_override.is_some() {
            1.2_f32
        } else {
            self.anim_start.elapsed().as_secs_f32()
        };

        let splash = match self.last_drink_at {
            Some(at) => {
                let dt = at.elapsed().as_secs_f32();
                if dt < 1.6 {
                    (1.0 - dt / 1.6).powi(2)
                } else {
                    0.0
                }
            }
            None => 0.0,
        };

        let target_water = self.engine.water_goal_ratio();
        let on_break = self.engine.is_on_break();
        let break_rem = self.engine.break_remaining();
        let target_stand = if on_break {
            1.0
        } else {
            self.engine.stand_goal_ratio()
        };

        let smooth_water = if self.preview_override.is_some() {
            target_water
        } else {
            ui.spring("water_fill", target_water)
        };
        let smooth_stand = if self.preview_override.is_some() {
            target_stand
        } else {
            ui.spring("stand_prog", target_stand)
        };

        let cup_ml = self.engine.settings.cup_ml;
        let goal_ml = self.engine.settings.daily_goal_ml;
        let cup_style = self.engine.settings.cup_style;
        let cat_breed = self.engine.settings.cat_breed;
        let water_ml = self.engine.daily.water_ml;
        let water_cups = self.engine.daily.water_cups;
        let water_rem = self.engine.water_remaining();

        let stand_count = self.engine.daily.stand_count;
        let stand_goal = self.engine.settings.daily_stand_goal;
        let stand_rem = self.engine.stand_remaining();
        let stand_interval = self.engine.settings.stand_interval_mins;
        let elapsed_sit_mins = ((self.engine.stand_elapsed_ratio() * stand_interval as f32).floor()
            as u32)
            .min(stand_interval);

        let water_pct = ((water_ml as f32 / goal_ml.max(1) as f32) * 100.0).round() as u32;
        let water_reached = water_ml >= goal_ml;
        let sched = self.engine.schedule_status();
        let sched_quiet = !sched.is_active();
        let base_quiet = !self.engine.base_schedule_status().is_active();

        // Clean typographic accents (zero heavy pill fills on main popover)
        let mint_fg = if p.is_dark {
            Color::hex(0x4CD972)
        } else {
            Color::hex(0x1E874B)
        };
        let blue_accent = if p.is_dark {
            Color::hex(0x0A84FF)
        } else {
            Color::hex(0x007AFF)
        };
        let gold_accent = if p.is_dark {
            Color::hex(0xE2AA63)
        } else {
            Color::hex(0xC2843C)
        };

        let coral_btn = if p.is_dark {
            Color::hex(0xEA6436)
        } else {
            Color::hex(0xFA6E3E)
        };

        // Track full-area hover/press across all 4 popover bottom buttons this frame
        let prev_hot = self.popover_hot_btn;
        let prev_pressed = self.popover_pressed_btn;
        let mut next_hot: Option<u8> = None;
        let mut next_pressed: Option<u8> = None;

        ui.stack()
            .fill()
            .bg(p.bg)
            .border(1, p.border)
            .rounded(20)
            .children(|ui| {
                ui.row().fill().children(|ui| {
                    // ── Left Half: Hydration (Flat unified surface, no nested card) ──
                    ui.column()
                        .fill()
                        .px(20)
                        .pt(50)
                        .pb(18)
                        .items_center()
                        .justify_between()
                        .children(|ui| {
                            // Top header: 喝水 + Clear "下次 MM:SS" countdown
                            ui.row().gap(7).items_center().children(|ui| {
                                ui.text("喝水")
                                    .text_size(14.0)
                                    .font_semibold()
                                    .text_color(p.text_primary);
                                let water_urgent = water_rem.as_secs() <= 180;
                                let (time_str, time_col, bold_time) =
                                    if !self.engine.settings.water_enabled {
                                        ("已关闭".to_string(), p.text_tertiary, false)
                                    } else if self.engine.paused {
                                        ("已暂停".to_string(), p.text_tertiary, false)
                                    } else if sched_quiet {
                                        (sched.short_label().to_string(), p.text_tertiary, false)
                                    } else if self.engine.active_nudge == Some(ActiveNudge::Water) {
                                        ("该喝水了".to_string(), blue_accent, true)
                                    } else if self.engine.is_water_goal_stopped() {
                                        ("今日已达标".to_string(), mint_fg, true)
                                    } else {
                                        (
                                            format!("下次 {}", format_countdown(water_rem)),
                                            if water_urgent {
                                                blue_accent
                                            } else {
                                                p.text_secondary
                                            },
                                            water_urgent,
                                        )
                                    };
                                let mut t_node = ui
                                    .text(time_str)
                                    .text_size(12.0)
                                    .tabular_nums(true)
                                    .text_color(time_col);
                                t_node = if bold_time {
                                    t_node.font_semibold()
                                } else {
                                    t_node.font_medium()
                                };
                                let _ = t_node;
                            });

                            // Center Nano Banana 3D crystal glass (or alternate 3D vessel)
                            if water_cup_stage(
                                ui,
                                &self.assets,
                                cup_style,
                                smooth_water,
                                phase,
                                splash,
                                p,
                            ) {
                                self.engine.settings.cup_style = cup_style.next();
                                self.engine.save();
                            }

                            // Hero metric + clean status / transient undo confirmation
                            ui.column().items_center().gap(4).children(|ui| {
                                ui.row().gap(4).items_baseline().children(|ui| {
                                    ui.text(format!("{water_ml}"))
                                        .text_size(21.0)
                                        .font_bold()
                                        .tabular_nums(true)
                                        .text_color(p.text_primary);
                                    ui.text(format!("/ {goal_ml} ml"))
                                        .text_size(12.5)
                                        .tabular_nums(true)
                                        .text_color(p.text_secondary);
                                });

                                let undo_msg = self.last_undo_toast.and_then(|(ml, at)| {
                                    if at.elapsed() < Duration::from_millis(2600) {
                                        Some(ml)
                                    } else {
                                        None
                                    }
                                });

                                if let Some(undone_ml) = undo_msg {
                                    ui.text(format!("已倒回 {undone_ml} ml"))
                                        .text_size(11.5)
                                        .font_medium()
                                        .tabular_nums(true)
                                        .text_color(gold_accent);
                                } else if water_reached {
                                    ui.row().gap(5).items_center().children(|ui| {
                                        check_circle_icon(ui, mint_fg);
                                        ui.text(format!("已达标 {water_pct}%"))
                                            .text_size(11.5)
                                            .font_medium()
                                            .tabular_nums(true)
                                            .text_color(mint_fg);
                                    });
                                } else {
                                    ui.text(format!("今日进度 {water_pct}%"))
                                        .text_size(11.5)
                                        .tabular_nums(true)
                                        .text_color(p.text_secondary);
                                }
                            });

                            // Bottom 3D icon action bar: neutral at rest, vibrant blue ONLY on hover/press, 100% area clickable
                            let tile_w = if water_cups > 0 { 62.0 } else { 95.0 };
                            ui.row()
                                .w_fill()
                                .gap(6)
                                .items_center()
                                .justify_center()
                                .children(|ui| {
                                    let (clicked, hov, prs) = water_3d_action_tile(
                                        ui,
                                        tile_w,
                                        self.assets.tray_cups[2].as_ref(),
                                        &format!("+{cup_ml} ml"),
                                        Some(blue_accent),
                                        prev_hot == Some(1),
                                        prev_pressed == Some(1),
                                        p,
                                    );
                                    if hov {
                                        next_hot = Some(1);
                                    }
                                    if prs {
                                        next_pressed = Some(1);
                                    }
                                    if clicked {
                                        self.engine.record_water(cup_ml);
                                        self.last_drink_at = Some(Instant::now());
                                        self.last_undo_toast = None;
                                    }

                                    let (clicked, hov, prs) = water_3d_action_tile(
                                        ui,
                                        tile_w,
                                        self.assets.tray_cups[1].as_ref(),
                                        "+50 ml",
                                        Some(blue_accent),
                                        prev_hot == Some(2),
                                        prev_pressed == Some(2),
                                        p,
                                    );
                                    if hov {
                                        next_hot = Some(2);
                                    }
                                    if prs {
                                        next_pressed = Some(2);
                                    }
                                    if clicked {
                                        self.engine.record_water(50);
                                        self.last_drink_at = Some(Instant::now());
                                        self.last_undo_toast = None;
                                    }

                                    if water_cups > 0 {
                                        let (clicked, hov, prs) = water_3d_action_tile(
                                            ui,
                                            tile_w,
                                            self.assets.cup_pour.as_ref(),
                                            "倒回去",
                                            None,
                                            prev_hot == Some(3),
                                            prev_pressed == Some(3),
                                            p,
                                        );
                                        if hov {
                                            next_hot = Some(3);
                                        }
                                        if prs {
                                            next_pressed = Some(3);
                                        }
                                        if clicked
                                            && let Some(undone_ml) = self.engine.undo_last_water()
                                        {
                                            self.last_undo_toast =
                                                Some((undone_ml, Instant::now()));
                                        }
                                    }
                                });
                        });

                    // ── Right Half: Stand-Up (Flat unified surface, no nested card) ──
                    ui.column()
                        .fill()
                        .px(20)
                        .pt(50)
                        .pb(18)
                        .items_center()
                        .justify_between()
                        .children(|ui| {
                            // Top header: 起身活动 + Clear "下次 MM:SS" countdown
                            ui.row().gap(7).items_center().children(|ui| {
                                ui.text("起身活动")
                                    .text_size(14.0)
                                    .font_semibold()
                                    .text_color(p.text_primary);
                                let stand_urgent = stand_rem.as_secs() <= 180;
                                let (time_str, time_col, bold_time) = if let Some(rem) = break_rem {
                                    (format!("活动中 {}", format_countdown(rem)), mint_fg, true)
                                } else if !self.engine.settings.stand_enabled {
                                    ("已关闭".to_string(), p.text_tertiary, false)
                                } else if self.engine.paused {
                                    ("已暂停".to_string(), p.text_tertiary, false)
                                } else if sched_quiet {
                                    (sched.short_label().to_string(), p.text_tertiary, false)
                                } else if self.engine.active_nudge == Some(ActiveNudge::Stand) {
                                    ("该起身了".to_string(), gold_accent, true)
                                } else if self.engine.active_nudge == Some(ActiveNudge::BreakDone) {
                                    ("可就坐".to_string(), mint_fg, true)
                                } else if self.engine.is_stand_goal_stopped() {
                                    ("今日已达标".to_string(), mint_fg, true)
                                } else {
                                    (
                                        format!("下次 {}", format_countdown(stand_rem)),
                                        if stand_urgent {
                                            gold_accent
                                        } else {
                                            p.text_secondary
                                        },
                                        stand_urgent,
                                    )
                                };
                                let mut t_node = ui
                                    .text(time_str)
                                    .text_size(12.0)
                                    .tabular_nums(true)
                                    .text_color(time_col);
                                t_node = if bold_time {
                                    t_node.font_semibold()
                                } else {
                                    t_node.font_medium()
                                };
                                let _ = t_node;
                            });

                            // Center Nano Banana 3D Cat stage (click to switch breed)
                            if stand_cat_stage(ui, &self.assets, cat_breed, smooth_stand, phase, p)
                            {
                                self.engine.settings.cat_breed = cat_breed.next();
                                self.engine.save();
                            }

                            // Hero count (celebratory achievement state when >= goal) + dot strip + sitting minutes
                            let stand_reached = stand_count >= stand_goal;
                            let stand_extra = stand_count.saturating_sub(stand_goal);
                            ui.column().items_center().gap(5).children(|ui| {
                                ui.row().gap(8).items_center().children(|ui| {
                                    if stand_reached {
                                        check_circle_icon(ui, mint_fg);
                                        ui.text(format!("已达标 {stand_goal}/{stand_goal}"))
                                            .text_size(14.0)
                                            .font_bold()
                                            .tabular_nums(true)
                                            .text_color(mint_fg);
                                    } else {
                                        ui.text(format!("{stand_count} / {stand_goal} 次"))
                                            .text_size(16.0)
                                            .font_bold()
                                            .tabular_nums(true)
                                            .text_color(p.text_primary);
                                    }

                                    let dots_total = stand_goal.clamp(2, 12);
                                    let dots_done = stand_count.min(dots_total);
                                    let dot_on = if stand_reached { mint_fg } else { gold_accent };
                                    let dot_off = if p.is_dark {
                                        Color::hex(0x363636)
                                    } else {
                                        Color::hex(0xDCDCDC)
                                    };
                                    let strip_w = (dots_total as f32) * 10.0 - 3.0;
                                    ui.canvas(strip_w, 8).paint(move |painter| {
                                        for i in 0..dots_total {
                                            let x = (i as f32) * 10.0;
                                            let c = if i < dots_done { dot_on } else { dot_off };
                                            painter.rounded(Rect::new(x, 0.5, 7.0, 7.0), 3.5, c);
                                        }
                                    });
                                });

                                if on_break {
                                    ui.text("远眺放松肩颈，倒计时结束提醒就坐")
                                        .text_size(11.5)
                                        .text_color(mint_fg);
                                } else if self.engine.is_stand_goal_stopped() {
                                    let done_sub = if stand_extra > 0 {
                                        format!("多起身 {stand_extra} 次 · 次日恢复提醒")
                                    } else {
                                        "今日目标已完成 · 次日恢复提醒".to_string()
                                    };
                                    ui.text(done_sub)
                                        .text_size(11.5)
                                        .tabular_nums(true)
                                        .text_color(p.text_secondary);
                                } else if sched_quiet {
                                    ui.text(sched.detail_label())
                                        .text_size(11.5)
                                        .text_color(p.text_tertiary);
                                } else {
                                    ui.row().gap(5).items_center().children(|ui| {
                                        mini_chair_icon(ui, p.text_secondary);
                                        let sub = if stand_extra > 0 {
                                            format!(
                                                "多起身 {stand_extra} 次 · 已坐 {elapsed_sit_mins} 分钟"
                                            )
                                        } else {
                                            format!("已坐 {elapsed_sit_mins} 分钟")
                                        };
                                        ui.text(sub)
                                            .text_size(11.5)
                                            .tabular_nums(true)
                                            .text_color(p.text_secondary);
                                    });
                                }
                            });

                            // Full-width coral-orange / emerald 3D cat action button (100% area clickable)
                            let break_mins = self.engine.settings.break_duration_mins;
                            let cat_set = self.assets.cat(cat_breed);
                            let (clicked, hov, prs) = if on_break {
                                stand_3d_cat_button(
                                    ui,
                                    cat_set.sit.as_ref(),
                                    "回去坐",
                                    mint_fg,
                                    prev_hot == Some(4),
                                    prev_pressed == Some(4),
                                )
                            } else {
                                stand_3d_cat_button(
                                    ui,
                                    cat_set.stretch.as_ref(),
                                    &format!("起身 {break_mins} 分钟"),
                                    coral_btn,
                                    prev_hot == Some(4),
                                    prev_pressed == Some(4),
                                )
                            };
                            if hov {
                                next_hot = Some(4);
                            }
                            if prs {
                                next_pressed = Some(4);
                            }
                            if clicked {
                                if on_break {
                                    self.engine.finish_stand_break();
                                } else {
                                    self.engine.start_stand_break();
                                }
                            }
                        });
                });

                // Top-left compact Schedule Mode pill (click to cycle Auto -> Custom -> AlwaysOn)
                // plus optional same-day override pill when outside scheduled hours.
                ui.row()
                    .absolute()
                    .top(12)
                    .left(14)
                    .gap(6)
                    .items_center()
                    .children(|ui| {
                        let mode = self.engine.settings.schedule_mode;
                        let mode_icon = match mode {
                            ScheduleMode::Auto => IconName::Moon,
                            ScheduleMode::Custom => IconName::Clock,
                            ScheduleMode::AlwaysOn => IconName::Sun,
                        };
                        if ui
                            .button(mode.label())
                            .icon(mode_icon)
                            .ghost()
                            .small()
                            .clicked()
                        {
                            self.engine.settings.schedule_mode = mode.next();
                            if self.engine.is_schedule_active() {
                                if self.engine.water_remaining().is_zero() {
                                    self.engine.reset_water_timer();
                                }
                                if self.engine.stand_remaining().is_zero() {
                                    self.engine.reset_stand_timer();
                                }
                            }
                            self.engine.save();
                        }

                        if base_quiet && self.preview_override.is_none() {
                            let overridden = self.engine.is_schedule_overridden_today();
                            let label = if overridden {
                                "已临时开启"
                            } else {
                                "临时开启"
                            };
                            let btn = if overridden {
                                ui.button(label).icon(IconName::Check).primary().small()
                            } else {
                                ui.button(label).icon(IconName::Play).ghost().small()
                            };
                            if btn.clicked() {
                                self.engine.toggle_schedule_override_today();
                            }
                        }
                    });

                // Refined circular top-right utility buttons (Pause/Play + Bespoke Gear SVG)
                ui.row()
                    .absolute()
                    .top(12)
                    .right(14)
                    .gap(6)
                    .items_center()
                    .children(|ui| {
                        let pause_resp = pause_circle_button(ui, self.engine.paused, p);
                        if pause_resp.clicked() {
                            self.engine.toggle_pause();
                        }

                        let gear_resp = gear_circle_button(ui, p);
                        if gear_resp.clicked() {
                            self.settings_positioned = false;
                            ui.open_window(Self::settings_window(), Self::settings_options());
                            self.popover_was_focused = false;
                            ui.hide_window();
                        }
                    });
            });

        self.popover_hot_btn = next_hot;
        self.popover_pressed_btn = next_pressed;

        if self.preview_override.is_none() {
            ui.request_repaint();
        }
    }

    fn ui_settings_dialog(&mut self, ui: &mut Ui<'_>) {
        self.sync_appearance(ui);
        if ui.key_pressed(Key::Escape) {
            ui.close_window();
            return;
        }

        if !self.settings_positioned {
            if let Some(monitor) = ui.window_monitor() {
                let area = monitor.work_area;
                let x = area.x + (area.w - SETTINGS_W) * 0.5;
                let y = area.y + (area.h - SETTINGS_H) * 0.32;
                ui.set_window_position(x, y);
            }
            self.settings_positioned = true;
        }

        let p = Palette::from_theme(&ui.theme());
        let insets = ui.title_bar_insets();
        // Match macOS native traffic-lights strip height exactly so title is vertically centered with them.
        let bar_h = if insets.height > 0.0 {
            insets.height
        } else {
            28.0
        };
        let pad_left = insets.left.max(16.0);
        let pad_right = insets.right.max(16.0);

        let mut changed = false;
        let was_water_stopped = self.engine.is_water_goal_stopped();
        let was_stand_stopped = self.engine.is_stand_goal_stopped();

        ui.column().fill().bg(p.bg).children(|ui| {
            // ── Native Traffic-Light Integrated Title Bar ──
            ui.row()
                .w_fill()
                .h(bar_h)
                .pl(pad_left)
                .pr(pad_right)
                .items_center()
                .drag_window()
                .children(|ui| {
                    ui.text("偏好设置")
                        .text_size(12.5)
                        .font_semibold()
                        .text_color(p.text_primary);
                    ui.spacer();
                });

            // ── Clean 3-Tab macOS Segmented Navigation ──
            ui.row()
                .w_fill()
                .px(18)
                .pt(4)
                .pb(12)
                .justify_center()
                .children(|ui| {
                    let tabs = [
                        (SettingsTab::Rhythm, IconName::Clock, "节律"),
                        (SettingsTab::Schedule, IconName::Calendar, "计划"),
                        (SettingsTab::History, IconName::Heart, "足迹"),
                        (SettingsTab::Appearance, IconName::Sun, "外观"),
                        (SettingsTab::Alerts, IconName::Bell, "提醒"),
                    ];
                    ui.row()
                        .w_fill()
                        .p(3)
                        .gap(3)
                        .bg(p.surface_hover)
                        .rounded(14)
                        .children(|ui| {
                            for (tab, icon, label) in tabs {
                                let active = self.settings_tab == tab;
                                let btn = if active {
                                    ui.button(label).icon(icon).primary().small().w_fill()
                                } else {
                                    ui.button(label).icon(icon).ghost().small().w_fill()
                                };
                                if btn.clicked() {
                                    self.settings_tab = tab;
                                }
                            }
                        });
                });

            hairline(ui, p.divider);

            // ── Focused Tab Content (Zero cognitive overload, zero scrolling needed) ──
            ui.column().fill().px(18).py(14).gap(14).children(|ui| {
                match self.settings_tab {
                    SettingsTab::Rhythm => {
                        changed |= self.ui_settings_tab_rhythm(ui, p);
                    }
                    SettingsTab::Schedule => {
                        changed |= self.ui_settings_tab_schedule(ui, p);
                    }
                    SettingsTab::History => {
                        self.ui_settings_tab_history(ui, p);
                    }
                    SettingsTab::Appearance => {
                        changed |= self.ui_settings_tab_appearance(ui, p);
                    }
                    SettingsTab::Alerts => {
                        changed |= self.ui_settings_tab_alerts(ui, p);
                    }
                }
            });

            hairline(ui, p.divider);

            // ── Refined macOS Footer Bar (strictly centered, aligned with px(18) content edges) ──
            ui.row()
                .w_fill()
                .h(52)
                .px(18)
                .gap(6)
                .items_center()
                .bg(p.surface)
                .children(|ui| {
                    if ui
                        .button("重置今日")
                        .icon(IconName::RotateCcw)
                        .ghost()
                        .small()
                        .clicked()
                    {
                        self.engine.reset_today();
                    }
                    if ui
                        .button("退出 Still")
                        .icon(IconName::Power)
                        .ghost()
                        .small()
                        .clicked()
                    {
                        ui.quit();
                    }
                    ui.spacer();
                    if ui
                        .button("完成")
                        .icon(IconName::Check)
                        .primary()
                        .small()
                        .clicked()
                    {
                        ui.close_window();
                    }
                });
        });

        if changed {
            if was_water_stopped
                && self.engine.is_water_timer_active()
                && self.engine.water_remaining().is_zero()
            {
                self.engine.reset_water_timer();
            }
            if was_stand_stopped
                && self.engine.is_stand_timer_active()
                && self.engine.stand_remaining().is_zero()
            {
                self.engine.reset_stand_timer();
            }
            self.engine.save();
        }
    }

    fn ui_settings_tab_rhythm(&mut self, ui: &mut Ui<'_>, p: Palette) -> bool {
        let mut changed = false;
        let active_preset = SciencePreset::detect(&self.engine.settings);

        // 1. One-click Science Presets with Icons (preserves already-elapsed countdowns!)
        ui.column().w_fill().gap(7).children(|ui| {
            ui.row().w_fill().items_center().children(|ui| {
                ui.text("科学方案")
                    .text_size(11.5)
                    .font_medium()
                    .text_color(p.text_secondary);
                ui.spacer();
                if active_preset.is_none() {
                    ui.text("已自定义")
                        .text_size(11.0)
                        .text_color(p.text_tertiary);
                }
            });

            let preset_icons = [
                (SciencePreset::Balanced, IconName::Heart),
                (SciencePreset::Pomodoro, IconName::Eye),
                (SciencePreset::DeepFocus, IconName::Zap),
                (SciencePreset::Gentle, IconName::Coffee),
            ];
            ui.row()
                .w_fill()
                .p(3)
                .gap(3)
                .bg(p.surface_hover)
                .rounded(14)
                .children(|ui| {
                    for (preset, icon) in preset_icons {
                        let selected = active_preset == Some(preset);
                        let btn = if selected {
                            ui.button(preset.label()).icon(icon).primary().small().w_fill()
                        } else {
                            ui.button(preset.label()).icon(icon).ghost().small().w_fill()
                        };
                        if btn.clicked() {
                            preset.apply_to(&mut self.engine.settings);
                            self.custom_modes = [false; 6];
                            changed = true;
                        }
                    }
                });

            let note = match active_preset {
                Some(pr) => pr.science_note(),
                None => "修改参数会保留当前已进行的倒计时进度，不会重置。",
            };
            ui.text(note)
                .text_size(11.0)
                .line_height(15.5)
                .text_color(p.text_tertiary);
        });

        hairline(ui, p.divider);

        // 2. Hydration Rhythm: 1-click quick chips + expandable custom exact input
        ui.column().w_fill().gap(8).children(|ui| {
            ui.row().w_fill().items_center().gap(7).children(|ui| {
                water_icon(ui, 15.0, p.water);
                ui.text("喝水节奏")
                    .text_size(12.5)
                    .font_semibold()
                    .text_color(p.text_primary);
                ui.spacer();
                if ui
                    .switch(&mut self.engine.settings.water_enabled, "")
                    .changed()
                {
                    changed = true;
                }
            });

            changed |= smart_select_or_custom(
                ui,
                0,
                "提醒间隔",
                &mut self.engine.settings.water_interval_mins,
                &[20, 30, 40, 45, 60, 90],
                10..=180,
                5,
                "分钟",
                &mut self.custom_modes[0],
                self.preview_override.is_some(),
                p,
            );

            changed |= smart_select_or_custom(
                ui,
                1,
                "单杯水量",
                &mut self.engine.settings.cup_ml,
                &[100, 150, 200, 250, 300],
                30..=1000,
                10,
                "ml",
                &mut self.custom_modes[1],
                self.preview_override.is_some(),
                p,
            );

            changed |= smart_select_or_custom(
                ui,
                2,
                "每日目标",
                &mut self.engine.settings.daily_goal_ml,
                &[1500, 1800, 2000, 2500, 3000],
                500..=5000,
                100,
                "ml",
                &mut self.custom_modes[2],
                self.preview_override.is_some(),
                p,
            );
        });

        hairline(ui, p.divider);

        // 3. Stand-Up Rhythm: Native macOS Dropdowns + Custom Switch
        ui.column().w_fill().gap(8).children(|ui| {
            ui.row().w_fill().items_center().gap(7).children(|ui| {
                stand_icon(ui, 15.0, p.stand);
                ui.text("起身节奏")
                    .text_size(12.5)
                    .font_semibold()
                    .text_color(p.text_primary);
                ui.spacer();
                if ui
                    .switch(&mut self.engine.settings.stand_enabled, "")
                    .changed()
                {
                    changed = true;
                }
            });

            changed |= smart_select_or_custom(
                ui,
                3,
                "久坐提醒",
                &mut self.engine.settings.stand_interval_mins,
                &[25, 30, 45, 50, 60, 90],
                15..=120,
                5,
                "分钟",
                &mut self.custom_modes[3],
                self.preview_override.is_some(),
                p,
            );

            changed |= smart_select_or_custom(
                ui,
                4,
                "活动时长",
                &mut self.engine.settings.break_duration_mins,
                &[1, 2, 3, 5, 10],
                1..=15,
                1,
                "分钟",
                &mut self.custom_modes[4],
                self.preview_override.is_some(),
                p,
            );

            changed |= smart_select_or_custom(
                ui,
                5,
                "每日目标",
                &mut self.engine.settings.daily_stand_goal,
                &[6, 8, 10, 12],
                2..=20,
                1,
                "次",
                &mut self.custom_modes[5],
                self.preview_override.is_some(),
                p,
            );
        });

        changed
    }

    fn ui_settings_tab_schedule(&mut self, ui: &mut Ui<'_>, p: Palette) -> bool {
        let mut changed = false;

        // 1. Schedule Mode Segmented Selector
        ui.column().w_fill().gap(8).children(|ui| {
            ui.text("计划模式")
                .text_size(12.5)
                .font_semibold()
                .text_color(p.text_primary);

            let mode_icons = [
                (ScheduleMode::Auto, IconName::Moon),
                (ScheduleMode::Custom, IconName::Clock),
                (ScheduleMode::AlwaysOn, IconName::Sun),
            ];
            ui.row()
                .w_fill()
                .p(3)
                .gap(3)
                .bg(p.surface_hover)
                .rounded(14)
                .children(|ui| {
                    for (mode, icon) in mode_icons {
                        let active = self.engine.settings.schedule_mode == mode;
                        let btn = if active {
                            ui.button(mode.label()).icon(icon).primary().small().w_fill()
                        } else {
                            ui.button(mode.label()).icon(icon).ghost().small().w_fill()
                        };
                        if btn.clicked() && !active {
                            self.engine.settings.schedule_mode = mode;
                            changed = true;
                        }
                    }
                });

            ui.text(self.engine.settings.schedule_mode.description())
                .text_size(11.0)
                .line_height(15.5)
                .text_color(p.text_tertiary);
        });

        hairline(ui, p.divider);

        // 2. Mode-specific configuration
        match self.engine.settings.schedule_mode {
            ScheduleMode::Auto => {
                ui.column()
                    .w_fill()
                    .p(12)
                    .gap(8)
                    .bg(p.surface)
                    .border(1, p.border)
                    .rounded(12)
                    .children(|ui| {
                        ui.row().w_fill().items_center().children(|ui| {
                            ui.text("自动活跃时段")
                                .text_size(12.0)
                                .text_color(p.text_secondary);
                            ui.spacer();
                            ui.text("08:00 – 24:00")
                                .text_size(12.0)
                                .font_semibold()
                                .tabular_nums(true)
                                .text_color(p.text_primary);
                        });
                        hairline(ui, p.divider);
                        ui.row().w_fill().items_center().children(|ui| {
                            ui.text("夜间自动停止")
                                .text_size(12.0)
                                .text_color(p.text_secondary);
                            ui.spacer();
                            ui.text("00:00 清零并休眠")
                                .text_size(12.0)
                                .font_medium()
                                .text_color(p.text_primary);
                        });
                    });
            }
            ScheduleMode::Custom => {
                // Workdays selector (Mon..Sun)
                ui.column().w_fill().gap(8).children(|ui| {
                    ui.row().w_fill().items_center().children(|ui| {
                        ui.text("工作日")
                            .text_size(12.5)
                            .font_semibold()
                            .text_color(p.text_primary);
                        ui.spacer();
                        if ui.button("周一至周五").ghost().small().clicked() {
                            self.engine.settings.workdays =
                                [true, true, true, true, true, false, false];
                            changed = true;
                        }
                        if ui.button("每天").ghost().small().clicked() {
                            self.engine.settings.workdays = [true; 7];
                            changed = true;
                        }
                    });

                    let day_labels = ["一", "二", "三", "四", "五", "六", "日"];
                    ui.row().w_fill().gap(5).children(|ui| {
                        for (i, label) in day_labels.iter().enumerate() {
                            let on = self.engine.settings.workdays[i];
                            let btn = if on {
                                ui.button(*label).primary().small().w_fill()
                            } else {
                                ui.button(*label).ghost().small().w_fill()
                            };
                            if btn.clicked() {
                                self.engine.settings.workdays[i] = !on;
                                changed = true;
                            }
                        }
                    });
                });

                hairline(ui, p.divider);

                // Work start / end time selects (30-min steps)
                let start_opts: Vec<(u16, String)> = (12..=26)
                    .map(|half| {
                        let m = half * 30;
                        (m, format_hm(m))
                    })
                    .collect();
                let end_opts: Vec<(u16, String)> = (28..=48)
                    .map(|half| {
                        let m = half * 30;
                        (m, format_hm(m))
                    })
                    .collect();

                ui.column().w_fill().gap(8).children(|ui| {
                    ui.row().w_fill().items_center().gap(10).children(|ui| {
                        ui.text("上班时间")
                            .text_size(12.5)
                            .text_color(p.text_primary);
                        ui.spacer();
                        if ui
                            .select(&mut self.engine.settings.work_start_mins, &start_opts)
                            .small()
                            .w(118)
                            .changed()
                        {
                            if self.engine.settings.work_end_mins
                                <= self.engine.settings.work_start_mins
                            {
                                self.engine.settings.work_end_mins =
                                    (self.engine.settings.work_start_mins + 60).min(24 * 60);
                            }
                            changed = true;
                        }
                    });

                    ui.row().w_fill().items_center().gap(10).children(|ui| {
                        ui.text("下班时间")
                            .text_size(12.5)
                            .text_color(p.text_primary);
                        ui.spacer();
                        if ui
                            .select(&mut self.engine.settings.work_end_mins, &end_opts)
                            .small()
                            .w(118)
                            .changed()
                        {
                            if self.engine.settings.work_end_mins
                                <= self.engine.settings.work_start_mins
                            {
                                self.engine.settings.work_start_mins =
                                    self.engine.settings.work_end_mins.saturating_sub(60);
                            }
                            changed = true;
                        }
                    });
                });

                hairline(ui, p.divider);

                // Optional Lunch Break Quiet Window
                let lunch_start_opts: Vec<(u16, String)> = (22..=28)
                    .map(|half| (half * 30, format_hm(half * 30)))
                    .collect();
                let lunch_end_opts: Vec<(u16, String)> = (24..=31)
                    .map(|half| (half * 30, format_hm(half * 30)))
                    .collect();

                ui.column().w_fill().gap(8).children(|ui| {
                    ui.row().w_fill().items_center().children(|ui| {
                        ui.text("午休免打扰")
                            .text_size(12.5)
                            .font_medium()
                            .text_color(p.text_primary);
                        ui.spacer();
                        if ui
                            .switch(&mut self.engine.settings.lunch_break_enabled, "")
                            .changed()
                        {
                            changed = true;
                        }
                    });

                    if self.engine.settings.lunch_break_enabled {
                        ui.row().w_fill().items_center().gap(8).children(|ui| {
                            ui.text("免打扰时段")
                                .text_size(11.5)
                                .text_color(p.text_secondary);
                            ui.spacer();
                            if ui
                                .select(
                                    &mut self.engine.settings.lunch_start_mins,
                                    &lunch_start_opts,
                                )
                                .small()
                                .w(88)
                                .changed()
                            {
                                if self.engine.settings.lunch_end_mins
                                    <= self.engine.settings.lunch_start_mins
                                {
                                    self.engine.settings.lunch_end_mins =
                                        (self.engine.settings.lunch_start_mins + 30).min(15 * 60 + 30);
                                }
                                changed = true;
                            }
                            ui.text("–").text_size(12.0).text_color(p.text_tertiary);
                            if ui
                                .select(
                                    &mut self.engine.settings.lunch_end_mins,
                                    &lunch_end_opts,
                                )
                                .small()
                                .w(88)
                                .changed()
                            {
                                if self.engine.settings.lunch_end_mins
                                    <= self.engine.settings.lunch_start_mins
                                {
                                    self.engine.settings.lunch_start_mins =
                                        self.engine.settings.lunch_end_mins.saturating_sub(30);
                                }
                                changed = true;
                            }
                        });
                    }
                });

                // Smart water interval suggestion based on effective work hours
                if let Some(rec) = self.engine.settings.recommended_water_interval_mins() {
                    let hrs = self.engine.settings.custom_work_minutes() as f32 / 60.0;
                    ui.row()
                        .w_fill()
                        .px(10)
                        .py(7)
                        .gap(8)
                        .items_center()
                        .bg(p.surface)
                        .border(1, p.border)
                        .rounded(10)
                        .children(|ui| {
                            ui.text(format!(
                                "有效工作 {hrs:.1} 小时 · 建议每 {rec} 分钟喝一杯"
                            ))
                            .text_size(11.0)
                            .tabular_nums(true)
                            .text_color(p.text_secondary);
                            ui.spacer();
                            if self.engine.settings.water_interval_mins != rec
                                && ui.button("套用").ghost().small().clicked()
                            {
                                self.engine.settings.water_interval_mins = rec;
                                self.custom_modes[0] = false;
                                changed = true;
                            }
                        });
                }
            }
            ScheduleMode::AlwaysOn => {
                ui.column()
                    .w_fill()
                    .p(12)
                    .gap(6)
                    .bg(p.surface)
                    .border(1, p.border)
                    .rounded(12)
                    .children(|ui| {
                        ui.text("全天候持续提醒")
                            .text_size(12.0)
                            .font_semibold()
                            .text_color(p.text_primary);
                        ui.text("适合自由职业或倒班作息。建议在「提醒」页开启「达标后停止今日提醒」，喝满今日水量或完成起身次数后自动安静下来。")
                            .text_size(11.0)
                            .line_height(15.5)
                            .text_color(p.text_tertiary);
                    });
            }
        }

        // 3. Same-day temporary override row when currently outside scheduled hours
        let base_status = self.engine.base_schedule_status();
        if !base_status.is_active() {
            let overridden = self.engine.is_schedule_overridden_today();
            ui.row()
                .w_fill()
                .px(10)
                .py(7)
                .items_center()
                .bg(p.surface)
                .border(1, p.border)
                .rounded(10)
                .children(|ui| {
                    let status_text = if overridden {
                        "当前已临时开启今日计划（00:00 自动恢复原计划）"
                    } else {
                        base_status.detail_label()
                    };
                    ui.text(status_text)
                        .text_size(11.0)
                        .text_color(p.text_secondary);
                    ui.spacer();
                    let btn_label = if overridden { "取消临时" } else { "今日临时开启" };
                    if ui.button(btn_label).ghost().small().clicked() {
                        self.engine.toggle_schedule_override_today();
                    }
                });
        }

        changed
    }

    fn ui_settings_tab_history(&mut self, ui: &mut Ui<'_>, p: Palette) {
        let days = self.engine.recent_7_days();
        let streak = self.engine.active_streak_days();
        let water_done_days = days.iter().filter(|d| d.water_done).count();
        let stand_done_days = days.iter().filter(|d| d.stand_done).count();

        let blue_col = if p.is_dark {
            Color::hex(0x0A84FF)
        } else {
            Color::hex(0x007AFF)
        };
        let gold_col = if p.is_dark {
            Color::hex(0xE2AA63)
        } else {
            Color::hex(0xC2843C)
        };
        let mint_col = if p.is_dark {
            Color::hex(0x4CD972)
        } else {
            Color::hex(0x1E874B)
        };
        let track_col = if p.is_dark {
            Color::hex(0x2B2B2E)
        } else {
            Color::hex(0xE9EBEF)
        };

        // 1. Calm 2-column summary strip (Streak + 7-day completion counts)
        ui.row().w_fill().gap(10).children(|ui| {
            ui.column()
                .w_fill()
                .p(12)
                .gap(4)
                .bg(p.surface)
                .border(1, p.border)
                .rounded(12)
                .children(|ui| {
                    ui.text("连续达标")
                        .text_size(11.0)
                        .text_color(p.text_tertiary);
                    ui.row().gap(4).items_baseline().children(|ui| {
                        ui.text(format!("{streak}"))
                            .text_size(22.0)
                            .font_bold()
                            .tabular_nums(true)
                            .text_color(if streak > 0 { mint_col } else { p.text_primary });
                        ui.text("天")
                            .text_size(12.0)
                            .text_color(p.text_secondary);
                    });
                });

            ui.column()
                .w_fill()
                .p(12)
                .gap(4)
                .bg(p.surface)
                .border(1, p.border)
                .rounded(12)
                .children(|ui| {
                    ui.text("近 7 日达标")
                        .text_size(11.0)
                        .text_color(p.text_tertiary);
                    ui.row().gap(12).items_baseline().children(|ui| {
                        ui.row().gap(4).items_baseline().children(|ui| {
                            ui.text(format!("{water_done_days}/7"))
                                .text_size(16.0)
                                .font_bold()
                                .tabular_nums(true)
                                .text_color(blue_col);
                            ui.text("喝水")
                                .text_size(11.0)
                                .text_color(p.text_secondary);
                        });
                        ui.row().gap(4).items_baseline().children(|ui| {
                            ui.text(format!("{stand_done_days}/7"))
                                .text_size(16.0)
                                .font_bold()
                                .tabular_nums(true)
                                .text_color(gold_col);
                            ui.text("起身")
                                .text_size(11.0)
                                .text_color(p.text_secondary);
                        });
                    });
                });
        });

        // 2. 7-Day Dual-Track Minimal Bar Matrix
        ui.column()
            .w_fill()
            .p(12)
            .gap(10)
            .bg(p.surface)
            .border(1, p.border)
            .rounded(12)
            .children(|ui| {
                ui.row().w_fill().items_center().children(|ui| {
                    ui.text("本周节律")
                        .text_size(12.0)
                        .font_semibold()
                        .text_color(p.text_primary);
                    ui.spacer();
                    ui.row().gap(10).items_center().children(|ui| {
                        ui.row().gap(4).items_center().children(|ui| {
                            ui.canvas(7, 7).paint(move |painter| {
                                painter.rounded(Rect::new(0.0, 0.0, 7.0, 7.0), 3.5, blue_col);
                            });
                            ui.text("喝水").text_size(10.5).text_color(p.text_tertiary);
                        });
                        ui.row().gap(4).items_center().children(|ui| {
                            ui.canvas(7, 7).paint(move |painter| {
                                painter.rounded(Rect::new(0.0, 0.0, 7.0, 7.0), 3.5, gold_col);
                            });
                            ui.text("起身").text_size(10.5).text_color(p.text_tertiary);
                        });
                    });
                });

                let bar_data: Vec<(f32, f32, bool, bool)> = days
                    .iter()
                    .map(|d| (d.water_ratio, d.stand_ratio, d.water_done, d.stand_done))
                    .collect();

                ui.canvas(Sizing::FILL, 78).paint(move |painter| {
                    let (w, h) = painter.size();
                    let col_w = w / 7.0;
                    let max_bar_h = h - 14.0;
                    let bar_w = 10.0_f32;
                    let pair_gap = 4.0_f32;

                    for (i, &(wr, sr, wd, sd)) in bar_data.iter().enumerate() {
                        let cx = col_w * (i as f32 + 0.5);
                        let x_water = cx - pair_gap * 0.5 - bar_w;
                        let x_stand = cx + pair_gap * 0.5;
                        let top_y = 10.0;

                        // Background tracks
                        painter.rounded(
                            Rect::new(x_water, top_y, bar_w, max_bar_h),
                            5.0,
                            track_col,
                        );
                        painter.rounded(
                            Rect::new(x_stand, top_y, bar_w, max_bar_h),
                            5.0,
                            track_col,
                        );

                        // Filled water bar
                        if wr > 0.01 {
                            let bh = (max_bar_h * wr).max(8.0);
                            let by = top_y + max_bar_h - bh;
                            painter.rounded(
                                Rect::new(x_water, by, bar_w, bh),
                                5.0,
                                if wd { blue_col } else { blue_col.alpha(0.65) },
                            );
                        }
                        // Filled stand bar
                        if sr > 0.01 {
                            let bh = (max_bar_h * sr).max(8.0);
                            let by = top_y + max_bar_h - bh;
                            painter.rounded(
                                Rect::new(x_stand, by, bar_w, bh),
                                5.0,
                                if sd { gold_col } else { gold_col.alpha(0.65) },
                            );
                        }

                        // Subtle completion dot above column when both goals reached
                        if wd && sd {
                            painter.rounded(
                                Rect::new(cx - 2.5, 1.0, 5.0, 5.0),
                                2.5,
                                mint_col,
                            );
                        }
                    }
                });

                ui.row().w_fill().children(|ui| {
                    for d in &days {
                        ui.row().w_fill().justify_center().children(|ui| {
                            let mut lbl = ui.text(d.label).text_size(11.0).text_color(if d.is_today {
                                p.text_primary
                            } else {
                                p.text_tertiary
                            });
                            if d.is_today {
                                lbl = lbl.font_semibold();
                            }
                            let _ = lbl;
                        });
                    }
                });
            });

        // 3. Today's recent activity timeline (latest 5 entries)
        ui.column().w_fill().gap(6).children(|ui| {
            ui.row().w_fill().items_center().children(|ui| {
                ui.text("今日记录")
                    .text_size(12.0)
                    .font_semibold()
                    .text_color(p.text_primary);
                ui.spacer();
                ui.text(format!(
                    "{} 杯水 · {} 次起身",
                    self.engine.daily.water_cups, self.engine.daily.stand_count
                ))
                .text_size(11.0)
                .tabular_nums(true)
                .text_color(p.text_tertiary);
            });

            if self.engine.daily.events.is_empty() {
                ui.row()
                    .w_fill()
                    .py(18)
                    .justify_center()
                    .bg(p.surface)
                    .border(1, p.border)
                    .rounded(12)
                    .children(|ui| {
                        ui.text("今天还没有记录，喝口水或起身活动一下吧")
                            .text_size(11.5)
                            .text_color(p.text_tertiary);
                    });
            } else {
                ui.column()
                    .w_fill()
                    .px(12)
                    .py(8)
                    .gap(6)
                    .bg(p.surface)
                    .border(1, p.border)
                    .rounded(12)
                    .children(|ui| {
                        for ev in self.engine.daily.events.iter().rev().take(5) {
                            let dot_col = match ev.kind {
                                EventKind::Water => blue_col,
                                EventKind::Stand => gold_col,
                            };
                            let desc = match ev.kind {
                                EventKind::Water => format!("喝水 +{} ml", ev.value),
                                EventKind::Stand => format!("起身活动 {} 分钟", ev.value),
                            };
                            ui.row().w_fill().items_center().gap(8).children(|ui| {
                                ui.canvas(6, 6).paint(move |painter| {
                                    painter.rounded(Rect::new(0.0, 0.0, 6.0, 6.0), 3.0, dot_col);
                                });
                                ui.text(format_hm(ev.minute_of_day))
                                    .text_size(11.5)
                                    .tabular_nums(true)
                                    .text_color(p.text_tertiary);
                                ui.text(desc)
                                    .text_size(11.5)
                                    .text_color(p.text_primary);
                                ui.spacer();
                            });
                        }
                    });
            }
        });
    }

    fn ui_settings_tab_appearance(&mut self, ui: &mut Ui<'_>, p: Palette) -> bool {
        let mut changed = false;

        // 1. Visual Cup Style Picker with 3D crystal thumbnails
        ui.column().w_fill().gap(8).children(|ui| {
            ui.row().w_fill().items_center().children(|ui| {
                ui.text("水杯风格")
                    .text_size(12.5)
                    .font_semibold()
                    .text_color(p.text_primary);
                ui.spacer();
                ui.text("主面板点击水杯也可切换")
                    .text_size(11.0)
                    .text_color(p.text_tertiary);
            });

            ui.row().w_fill().gap(8).children(|ui| {
                for style in CupStyle::ALL {
                    let selected = self.engine.settings.cup_style == style;
                    let border_col = if selected { p.water } else { p.border };
                    let bg_col = if selected { p.water_soft } else { p.surface };
                    let clicked = ui
                        .column()
                        .w_fill()
                        .py(6)
                        .gap(3)
                        .items_center()
                        .bg(bg_col)
                        .border(if selected { 1.5 } else { 1.0 }, border_col)
                        .rounded(12)
                        .children(|ui| {
                            let mut hit = false;
                            if let Some(shell) = &self.assets.cup(style).shell {
                                ui.stack().size(44, 44).center().children(|ui| {
                                    ui.image(shell).size(42, 42);
                                    if ui.canvas(44, 44).paint(|_| {}).clicked() {
                                        hit = true;
                                    }
                                });
                            } else if water_vessel_mini(ui, style, p).clicked() {
                                hit = true;
                            }
                            let lbl_click = if selected {
                                ui.button(style.label()).primary().small().clicked()
                            } else {
                                ui.button(style.label()).ghost().small().clicked()
                            };
                            hit || lbl_click
                        });
                    if clicked {
                        self.engine.settings.cup_style = style;
                        changed = true;
                    }
                }
            });
        });

        hairline(ui, p.divider);

        // 2. Visual Cat Breed Picker (7 breeds in a clean 4 + 3 grid)
        ui.column().w_fill().gap(8).children(|ui| {
            ui.row().w_fill().items_center().children(|ui| {
                ui.text("小猫品种")
                    .text_size(12.5)
                    .font_semibold()
                    .text_color(p.text_primary);
                ui.spacer();
                ui.text("主面板点击小猫也可切换")
                    .text_size(11.0)
                    .text_color(p.text_tertiary);
            });

            let rows: [&[CatBreed]; 2] = [&CatBreed::ALL[0..4], &CatBreed::ALL[4..7]];
            for row_breeds in rows {
                ui.row().w_fill().gap(8).children(|ui| {
                    for &breed in row_breeds {
                        let selected = self.engine.settings.cat_breed == breed;
                        let border_col = if selected { p.water } else { p.border };
                        let bg_col = if selected { p.water_soft } else { p.surface };
                        let clicked = ui
                            .row()
                            .w_fill()
                            .px(6)
                            .py(5)
                            .gap(5)
                            .items_center()
                            .justify_center()
                            .bg(bg_col)
                            .border(if selected { 1.5 } else { 1.0 }, border_col)
                            .rounded(11)
                            .children(|ui| {
                                let mut hit = false;
                                if let Some(bmp) = &self.assets.cat(breed).mid {
                                    ui.stack().size(28, 28).center().children(|ui| {
                                        ui.image(bmp).size(28, 28);
                                        if ui.canvas(28, 28).paint(|_| {}).clicked() {
                                            hit = true;
                                        }
                                    });
                                }
                                let lbl_click = if selected {
                                    ui.button(breed.label()).primary().small().clicked()
                                } else {
                                    ui.button(breed.label()).ghost().small().clicked()
                                };
                                hit || lbl_click
                            });
                        if clicked {
                            self.engine.settings.cat_breed = breed;
                            changed = true;
                        }
                    }
                    // Keep 2nd row (3 items) balanced with 4-column visual alignment
                    if row_breeds.len() < 4 {
                        ui.row().w_fill().children(|_| {});
                    }
                });
            }
        });

        hairline(ui, p.divider);

        // 3. Theme Selector with Icons
        ui.column().w_fill().gap(10).children(|ui| {
            ui.text("外观主题")
                .text_size(12.5)
                .font_semibold()
                .text_color(p.text_primary);

            let opts = [
                (AppearancePref::System, IconName::Monitor, "跟随系统"),
                (AppearancePref::Light, IconName::Sun, "浅色"),
                (AppearancePref::Dark, IconName::Moon, "深色"),
            ];
            ui.row()
                .w_fill()
                .p(3)
                .gap(3)
                .bg(p.surface_hover)
                .rounded(14)
                .children(|ui| {
                    for (pref, icon, label) in opts {
                        let active = self.engine.settings.appearance == pref;
                        let btn = if active {
                            ui.button(label).icon(icon).primary().small().w_fill()
                        } else {
                            ui.button(label).icon(icon).ghost().small().w_fill()
                        };
                        if btn.clicked() {
                            self.engine.settings.appearance = pref;
                            self.appearance_applied = None;
                            changed = true;
                        }
                    }
                });
        });

        changed
    }

    fn ui_settings_tab_alerts(&mut self, ui: &mut Ui<'_>, p: Palette) -> bool {
        let mut changed = false;

        ui.column().w_fill().gap(9).children(|ui| {
            // Row 1: Floating nudge
            ui.row().w_fill().items_center().gap(12).children(|ui| {
                ui.icon(IconName::Bell).size(16).text_color(p.water);
                ui.column().gap(2).children(|ui| {
                    #[cfg(target_os = "windows")]
                    let nudge_title = "右下角悬浮提醒";
                    #[cfg(not(target_os = "windows"))]
                    let nudge_title = "右上角悬浮提醒";
                    ui.text(nudge_title)
                        .text_size(12.5)
                        .font_medium()
                        .text_color(p.text_primary);
                    ui.text("到点轻柔浮现，不抢占当前窗口输入焦点")
                        .text_size(11.0)
                        .text_color(p.text_tertiary);
                });
                ui.spacer();
                if ui
                    .switch(&mut self.engine.settings.floating_nudge, "")
                    .changed()
                {
                    changed = true;
                }
            });

            hairline(ui, p.divider);

            // Row 2: Sound
            ui.row().w_fill().items_center().gap(12).children(|ui| {
                ui.icon(IconName::Volume).size(16).text_color(p.water);
                ui.column().gap(2).children(|ui| {
                    ui.text("轻柔提示音")
                        .text_size(12.5)
                        .font_medium()
                        .text_color(p.text_primary);
                    #[cfg(target_os = "macos")]
                    let sound_desc = "播放 macOS 原生水滴与轻铃音效";
                    #[cfg(not(target_os = "macos"))]
                    let sound_desc = "播放系统原生提示音效";
                    ui.text(sound_desc)
                        .text_size(11.0)
                        .text_color(p.text_tertiary);
                });
                ui.spacer();
                if ui
                    .switch(&mut self.engine.settings.sound_enabled, "")
                    .changed()
                {
                    changed = true;
                }
            });

            hairline(ui, p.divider);

            // Row 3: System Notification
            ui.row().w_fill().items_center().gap(12).children(|ui| {
                ui.icon(IconName::AlarmClock).size(16).text_color(p.water);
                ui.column().gap(2).children(|ui| {
                    #[cfg(target_os = "macos")]
                    let notif_title = "macOS 系统通知";
                    #[cfg(target_os = "windows")]
                    let notif_title = "Windows 系统通知";
                    #[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
                    let notif_title = "系统通知";
                    ui.text(notif_title)
                        .text_size(12.5)
                        .font_medium()
                        .text_color(p.text_primary);
                    ui.text("同时推送横幅到系统通知中心")
                        .text_size(11.0)
                        .text_color(p.text_tertiary);
                });
                ui.spacer();
                if ui
                    .switch(&mut self.engine.settings.system_notification, "")
                    .changed()
                {
                    changed = true;
                }
            });

            hairline(ui, p.divider);

            // Row 4: Stop reminders once today's goal is reached
            ui.row().w_fill().items_center().gap(12).children(|ui| {
                ui.icon(IconName::Check).size(16).text_color(p.water);
                ui.column().gap(2).children(|ui| {
                    ui.text("达标后停止今日提醒")
                        .text_size(12.5)
                        .font_medium()
                        .text_color(p.text_primary);
                    ui.text("完成今日喝水或起身目标后停止对应倒计时，次日恢复")
                        .text_size(11.0)
                        .text_color(p.text_tertiary);
                });
                ui.spacer();
                if ui
                    .switch(&mut self.engine.settings.stop_when_goal_reached, "")
                    .changed()
                {
                    // If user re-enables reminders after goal was already reached, reset overdue timers
                    // so a stale reminder doesn't fire immediately.
                    if !self.engine.settings.stop_when_goal_reached {
                        if self.engine.is_water_goal_reached()
                            && self.engine.water_remaining().is_zero()
                        {
                            self.engine.reset_water_timer();
                        }
                        if self.engine.is_stand_goal_reached()
                            && self.engine.stand_remaining().is_zero()
                        {
                            self.engine.reset_stand_timer();
                        }
                    }
                    changed = true;
                }
            });

            hairline(ui, p.divider);

            // Row 5: Idle / Lock-screen auto-reset for sitting timer
            ui.row().w_fill().items_center().gap(12).children(|ui| {
                ui.icon(IconName::Monitor).size(16).text_color(p.water);
                ui.column().gap(2).children(|ui| {
                    ui.text("离开自动重置久坐")
                        .text_size(12.5)
                        .font_medium()
                        .text_color(p.text_primary);
                    ui.text("锁屏或离开电脑超 5 分钟，回来自动重置久坐计时")
                        .text_size(11.0)
                        .text_color(p.text_tertiary);
                });
                ui.spacer();
                if ui
                    .switch(&mut self.engine.settings.idle_reset_stand, "")
                    .changed()
                {
                    changed = true;
                }
            });

            hairline(ui, p.divider);

            // Row 6: Launch at OS login (macOS LaunchAgents / Windows Registry / Linux autostart)
            ui.row().w_fill().items_center().gap(12).children(|ui| {
                ui.icon(IconName::Power).size(16).text_color(p.water);
                ui.column().gap(2).children(|ui| {
                    ui.text("开机自动启动")
                        .text_size(12.5)
                        .font_medium()
                        .text_color(p.text_primary);
                    ui.text("登录系统后自动在后台安静运行")
                        .text_size(11.0)
                        .text_color(p.text_tertiary);
                });
                ui.spacer();
                if ui.switch(&mut self.launch_at_login, "").changed()
                    && set_launch_at_login(self.launch_at_login).is_err()
                {
                    self.launch_at_login = is_launch_at_login_enabled();
                }
            });
        });

        hairline(ui, p.divider);

        // Instant Preview section
        ui.column().w_fill().gap(8).children(|ui| {
            ui.text("立即体验提醒效果")
                .text_size(11.5)
                .font_medium()
                .text_color(p.text_secondary);

            ui.row().w_fill().gap(8).children(|ui| {
                if ui.button("预览喝水浮窗").small().w_fill().clicked() {
                    self.preview_nudge = Some(ActiveNudge::Water);
                    if self.engine.settings.sound_enabled {
                        play_gentle_sound(ActiveNudge::Water);
                    }
                    self.nudge_positioned = false;
                    ui.open_window(Self::nudge_window(), Self::nudge_options());
                }
                if ui.button("预览起身浮窗").small().w_fill().clicked() {
                    self.preview_nudge = Some(ActiveNudge::Stand);
                    if self.engine.settings.sound_enabled {
                        play_gentle_sound(ActiveNudge::Stand);
                    }
                    self.nudge_positioned = false;
                    ui.open_window(Self::nudge_window(), Self::nudge_options());
                }
            });
        });

        changed
    }

    fn ui_nudge(&mut self, ui: &mut Ui<'_>) {
        self.sync_appearance(ui);
        let is_preview = self.preview_nudge.is_some();

        if ui.key_pressed(Key::Escape) {
            if is_preview {
                self.preview_nudge = None;
            } else {
                self.engine.dismiss_nudge();
            }
            ui.close_window();
            return;
        }

        if !self.nudge_positioned {
            if let Some(monitor) = ui.window_monitor() {
                let area = monitor.work_area;
                let x = (area.right() - NUDGE_W - 16.0).max(area.x + 8.0);
                #[cfg(target_os = "windows")]
                let y = (area.y + area.h - NUDGE_H - 14.0).max(area.y + 14.0);
                #[cfg(not(target_os = "windows"))]
                let y = area.y + 14.0;
                ui.set_window_position(x, y);
            }
            self.nudge_positioned = true;
        }

        let Some(kind) = self.preview_nudge.or(self.engine.active_nudge) else {
            ui.close_window();
            return;
        };

        let p = Palette::from_theme(&ui.theme());
        let cup_ml = self.engine.settings.cup_ml;
        let water_ml = self.engine.daily.water_ml;
        let goal_ml = self.engine.settings.daily_goal_ml;
        let stand_mins = self.engine.settings.stand_interval_mins;
        let break_mins = self.engine.settings.break_duration_mins;

        let (title, subtitle, primary_label, secondary_label) = match kind {
            ActiveNudge::Water => (
                "该喝口水了".to_string(),
                format!("少量多次更易吸收 · 今日 {water_ml} / {goal_ml} ml"),
                format!("喝了 (+{cup_ml} ml)"),
                "小口 (+50)".to_string(),
            ),
            ActiveNudge::Stand => (
                format!("已久坐 {stand_mins} 分钟"),
                format!("起身活动肩颈，倒计时 {break_mins} 分钟后提醒就坐"),
                format!("开始起身 ({break_mins} 分钟)"),
                "5 分钟后".to_string(),
            ),
            ActiveNudge::BreakDone => (
                "活动完成，可以回去坐了".to_string(),
                format!("已完成 {break_mins} 分钟伸展放松，开始新一轮专注"),
                "好的，回去坐".to_string(),
                "再活动 2 分钟".to_string(),
            ),
        };

        let cup_style = self.engine.settings.cup_style;
        let cat_breed = self.engine.settings.cat_breed;
        let water_ratio = self.engine.water_goal_ratio();
        let stand_ratio = if self.engine.is_on_break() || kind == ActiveNudge::BreakDone {
            1.0
        } else {
            self.engine.stand_goal_ratio()
        };
        let phase = self.anim_start.elapsed().as_secs_f32();
        let blue_accent = if p.is_dark {
            Color::hex(0x0A84FF)
        } else {
            Color::hex(0x007AFF)
        };
        let prev_nudge_hot = self.nudge_hot_btn;
        let prev_nudge_pressed = self.nudge_pressed_btn;
        let mut next_nudge_hot: Option<u8> = None;
        let mut next_nudge_pressed: Option<u8> = None;

        ui.row()
            .fill()
            .p(12)
            .gap(13)
            .items_center()
            .bg(p.surface)
            .border(1, p.border)
            .rounded(16)
            .drag_window()
            .children(|ui| {
                // Dynamic progress-matched 3D artwork tile (selected 3D vessel with real fill / selected 3D cat pose)
                ui.stack()
                    .size(72, 72)
                    .bg(p.bg)
                    .rounded(12)
                    .border(1, p.divider)
                    .center()
                    .children(|ui| match kind {
                        ActiveNudge::Water => {
                            let cup_set = self.assets.cup(cup_style);
                            if let Some(shell) = &cup_set.shell {
                                if let Some(back) = &cup_set.back {
                                    ui.image(back).size(66, 66);
                                }
                                nano_vessel_water_nudge(ui, cup_style, water_ratio, phase, p);
                                ui.image(shell).size(66, 66);
                            } else {
                                water_icon(ui, 26.0, p.water);
                            }
                        }
                        ActiveNudge::Stand | ActiveNudge::BreakDone => {
                            let cat_set = self.assets.cat(cat_breed);
                            let cat_bmp = if stand_ratio < 0.34 {
                                cat_set.sit.as_ref()
                            } else if stand_ratio < 0.75 {
                                cat_set.mid.as_ref()
                            } else {
                                cat_set.stretch.as_ref()
                            };
                            if let Some(bmp) = cat_bmp {
                                ui.image(bmp).size(66, 66);
                            } else {
                                stand_icon(ui, 26.0, p.stand);
                            }
                        }
                    });

                ui.column().fill().justify_between().gap(8).children(|ui| {
                    ui.row().w_fill().items_start().gap(6).children(|ui| {
                        ui.column().gap(3).children(|ui| {
                            ui.text(title)
                                .text_size(13.5)
                                .font_semibold()
                                .text_color(p.text_primary);
                            ui.text(subtitle)
                                .text_size(11.5)
                                .text_color(p.text_secondary);
                        });
                        ui.spacer();
                        if ui
                            .button("")
                            .icon(IconName::Close)
                            .icon_only()
                            .small()
                            .ghost()
                            .tooltip("忽略")
                            .clicked()
                        {
                            if is_preview {
                                self.preview_nudge = None;
                            } else {
                                self.engine.dismiss_nudge();
                            }
                            ui.close_window();
                        }
                    });

                    ui.row().w_fill().gap(6).items_center().children(|ui| {
                        if kind == ActiveNudge::Water {
                            let (c1, h1, p1) = nudge_water_icon_button(
                                ui,
                                92.0,
                                self.assets.tray_cups[2].as_ref(),
                                &format!("+{cup_ml} ml"),
                                blue_accent,
                                prev_nudge_hot == Some(1),
                                prev_nudge_pressed == Some(1),
                                p,
                            );
                            if h1 {
                                next_nudge_hot = Some(1);
                            }
                            if p1 {
                                next_nudge_pressed = Some(1);
                            }
                            if c1 {
                                if is_preview {
                                    self.preview_nudge = None;
                                } else {
                                    self.engine.record_water(cup_ml);
                                    self.last_drink_at = Some(Instant::now());
                                }
                                ui.close_window();
                            }

                            let (c2, h2, p2) = nudge_water_icon_button(
                                ui,
                                80.0,
                                self.assets.tray_cups[1].as_ref(),
                                "+50 ml",
                                blue_accent,
                                prev_nudge_hot == Some(2),
                                prev_nudge_pressed == Some(2),
                                p,
                            );
                            if h2 {
                                next_nudge_hot = Some(2);
                            }
                            if p2 {
                                next_nudge_pressed = Some(2);
                            }
                            if c2 {
                                if is_preview {
                                    self.preview_nudge = None;
                                } else {
                                    self.engine.record_water(50);
                                    self.last_drink_at = Some(Instant::now());
                                }
                                ui.close_window();
                            }
                        } else {
                            if ui.button(primary_label).primary().small().clicked() {
                                if is_preview {
                                    self.preview_nudge = None;
                                } else {
                                    match kind {
                                        ActiveNudge::Water => {
                                            self.engine.record_water(cup_ml);
                                            self.last_drink_at = Some(Instant::now());
                                        }
                                        ActiveNudge::Stand => {
                                            self.engine.start_stand_break();
                                        }
                                        ActiveNudge::BreakDone => {
                                            self.engine.dismiss_nudge();
                                        }
                                    }
                                }
                                ui.close_window();
                            }
                            if ui.button(secondary_label).small().clicked() {
                                if is_preview {
                                    self.preview_nudge = None;
                                } else {
                                    match kind {
                                        ActiveNudge::Water => {
                                            self.engine.record_water(50);
                                            self.last_drink_at = Some(Instant::now());
                                        }
                                        ActiveNudge::Stand => {
                                            self.engine.snooze(kind, 5);
                                        }
                                        ActiveNudge::BreakDone => {
                                            self.engine.snooze(kind, 2);
                                        }
                                    }
                                }
                                ui.close_window();
                            }
                        }
                    });
                });
            });

        self.nudge_hot_btn = next_nudge_hot;
        self.nudge_pressed_btn = next_nudge_pressed;

        if self.preview_override.is_none()
            && (kind == ActiveNudge::Water
                || next_nudge_hot != prev_nudge_hot
                || next_nudge_pressed != prev_nudge_pressed)
        {
            ui.request_repaint();
        }
    }
}

impl App for StillApp {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        if let Some(target) = self.preview_override {
            match target {
                PreviewTarget::PopoverLight => self.ui_popover(ui),
                _ => self.ui_settings_dialog(ui),
            }
            return;
        }

        let win = ui.window();
        if win == Self::nudge_window() {
            self.ui_nudge(ui);
        } else if win == Self::settings_window() {
            self.ui_settings_dialog(ui);
        } else {
            self.ui_popover(ui);
        }
    }

    fn close_requested(&mut self, window: Window) -> bool {
        if window == Self::nudge_window() {
            if self.preview_nudge.is_some() {
                self.preview_nudge = None;
            } else {
                self.engine.dismiss_nudge();
            }
        }
        true
    }

    fn update(&mut self, app: &mut AppControl<'_>) {
        if self.preview_override.is_some() {
            return;
        }

        if self.tray.is_none() {
            let (tx, rx) = channel::<TrayCommand>();
            let waker = app.waker();
            let initial_title = self.engine.tray_title();
            let initial_visual = self.engine.tray_visual();
            let initial_progress = match initial_visual {
                crate::state::TrayVisualKind::Water => self.engine.water_goal_ratio(),
                crate::state::TrayVisualKind::Stand => {
                    if self.engine.is_on_break() {
                        1.0
                    } else {
                        self.engine.stand_goal_ratio()
                    }
                }
                crate::state::TrayVisualKind::Paused => 0.0,
            };
            match TrayController::new(
                tx,
                waker.clone(),
                &initial_title,
                initial_visual,
                initial_progress,
                self.engine.settings.cat_breed,
                &self.assets,
            ) {
                Ok(controller) => {
                    self.tray = Some(controller);
                    self.tray_rx = Some(rx);
                }
                Err(err) => {
                    eprintln!("Failed to initialize menu bar icon: {err}");
                }
            }

            if !self.ticker_started {
                self.ticker_started = true;
                std::thread::spawn(move || {
                    loop {
                        std::thread::sleep(Duration::from_secs(1));
                        waker.wake();
                    }
                });
            }
        }

        let mut commands = Vec::new();
        if let Some(rx) = &self.tray_rx {
            while let Ok(cmd) = rx.try_recv() {
                commands.push(cmd);
            }
        }
        for cmd in commands {
            match cmd {
                TrayCommand::TogglePopover {
                    phys_x,
                    phys_top,
                    phys_bottom,
                } => {
                    self.open_or_toggle_popover(app, true, Some((phys_x, phys_top, phys_bottom)));
                }
                TrayCommand::OpenPopover => {
                    self.open_or_toggle_popover(app, false, None);
                }
                TrayCommand::OpenSettings => {
                    self.open_settings_from_app(app);
                }
                TrayCommand::RecordWater => {
                    let ml = self.engine.settings.cup_ml;
                    self.engine.record_water(ml);
                    self.last_drink_at = Some(Instant::now());
                    app.close_window(Self::nudge_window());
                }
                TrayCommand::RecordStand => {
                    if self.engine.is_on_break() {
                        self.engine.finish_stand_break();
                    } else {
                        self.engine.start_stand_break();
                    }
                    app.close_window(Self::nudge_window());
                }
                TrayCommand::TogglePause => {
                    self.engine.toggle_pause();
                }
                TrayCommand::PauseOneHour => {
                    self.engine.pause_for_mins(60);
                }
                TrayCommand::Quit => {
                    self.engine.save();
                    app.quit();
                    return;
                }
            }
        }

        if app.reopened() {
            self.open_or_toggle_popover(app, false, None);
        }

        let editing_settings = app.is_window_visible(Self::settings_window());
        if let Some(kind) = self.engine.tick(editing_settings) {
            self.preview_nudge = None;
            self.trigger_nudge(kind, app);
        }

        if let Some(tray) = &mut self.tray {
            let title = self.engine.tray_title();
            let visual = self.engine.tray_visual();
            let progress = match visual {
                crate::state::TrayVisualKind::Water => self.engine.water_goal_ratio(),
                crate::state::TrayVisualKind::Stand => {
                    if self.engine.is_on_break() {
                        1.0
                    } else {
                        self.engine.stand_goal_ratio()
                    }
                }
                crate::state::TrayVisualKind::Paused => 0.0,
            };
            tray.update_status(
                &title,
                self.engine.paused,
                visual,
                progress,
                self.engine.settings.cat_breed,
            );
        }
    }
}

/// Fixed-width (138px) Select <-> NumberInput control with a left-side "自定义" Switch
/// and smooth 180ms crossfade + subtle vertical slide transition (zero layout jump).
#[allow(clippy::too_many_arguments)]
fn smart_select_or_custom(
    ui: &mut Ui<'_>,
    idx: usize,
    label: &str,
    value: &mut u32,
    presets: &[u32],
    range: std::ops::RangeInclusive<u32>,
    step: u32,
    unit: &str,
    custom_mode: &mut bool,
    is_qa: bool,
    p: Palette,
) -> bool {
    let mut changed = false;

    if !*custom_mode && !presets.contains(value) {
        *custom_mode = true;
    }

    let options: Vec<(u32, String)> = presets
        .iter()
        .map(|&v| (v, format!("{v} {unit}")))
        .collect();

    let target = if *custom_mode { 1.0_f32 } else { 0.0_f32 };
    let t = if is_qa {
        target
    } else {
        ui.animate_with(("custom_swap", idx), target, Motion::new(0.18))
    };

    ui.row().w_fill().items_center().gap(10).children(|ui| {
        ui.text(label)
            .text_size(12.5)
            .text_color(p.text_primary);
        ui.spacer();

        // Left of control: compact "自定义" Switch
        ui.row().gap(6).items_center().children(|ui| {
            ui.text("自定义")
                .text_size(11.0)
                .text_color(if *custom_mode {
                    p.text_secondary
                } else {
                    p.text_tertiary
                });
            if ui.switch(custom_mode, "").changed() && !*custom_mode && !presets.contains(value) {
                if let Some(&nearest) = presets
                    .iter()
                    .min_by_key(|&&pr| pr.abs_diff(*value))
                {
                    *value = nearest;
                    changed = true;
                }
            }
        });

        // Fixed 138x24 slot with smooth crossfade + 4px vertical glide between Select and NumberInput
        ui.stack().w(138).h(24).items_center().children(|ui| {
            if t < 0.99 {
                let select_opacity = (1.0 - t).clamp(0.0, 1.0);
                let select_dy = -4.0 * t;
                ui.row()
                    .w(138)
                    .h(24)
                    .items_center()
                    .opacity(select_opacity)
                    .offset(0.0, select_dy)
                    .children(|ui| {
                        if ui.select(value, &options).small().w(138).changed() {
                            changed = true;
                        }
                    });
            }

            if t > 0.01 {
                let input_opacity = t.clamp(0.0, 1.0);
                let input_dy = 4.0 * (1.0 - t);
                ui.row()
                    .w(138)
                    .h(24)
                    .gap(4)
                    .items_center()
                    .opacity(input_opacity)
                    .offset(0.0, input_dy)
                    .children(|ui| {
                        if ui
                            .number_input(value, range)
                            .step(step)
                            .no_steppers()
                            .small()
                            .w(104)
                            .changed()
                        {
                            changed = true;
                        }
                        ui.text(unit)
                            .text_size(11.5)
                            .text_color(p.text_secondary)
                            .w(30);
                    });
            }
        });
    });

    changed
}

fn format_hm(mins: u16) -> String {
    let h = mins / 60;
    let m = mins % 60;
    format!("{h:02}:{m:02}")
}

fn hairline(ui: &mut Ui<'_>, color: Color) {
    ui.canvas(Sizing::FILL, 1).paint(move |painter| {
        let (w, _) = painter.size();
        painter.rect(Rect::new(0.0, 0.0, w, 1.0), color);
    });
}

/// Renders the Nano Banana 3D crystal vessel with live 60fps animated water inside for all 4
/// cup styles (`Glass`, `Mug`, `Bottle`, `Teacup`), falling back to the procedural vessel canvas
/// only if an asset file is missing.
fn water_cup_stage(
    ui: &mut Ui<'_>,
    assets: &AppAssets,
    cup_style: CupStyle,
    fill: f32,
    phase: f32,
    splash: f32,
    p: Palette,
) -> bool {
    let cup_set = assets.cup(cup_style);
    let Some(shell) = &cup_set.shell else {
        return water_vessel_canvas(ui, cup_style, fill, phase, splash, p).clicked();
    };

    let bob_y = -splash * 2.6;
    let mut clicked = false;
    ui.stack().size(168, 162).center().children(|ui| {
        // Subtle icy glass backdrop so the empty crystal glass reads cleanly on Dark Mode too
        if let Some(back) = &cup_set.back {
            ui.row()
                .size(148, 148)
                .center()
                .offset(0.0, bob_y)
                .children(|ui| {
                    ui.image(back).size(144, 144);
                });
        }

        // Live 60fps rippling water clipped to the exact cavity of this 3D vessel
        nano_vessel_water_canvas(ui, cup_style, fill, phase, splash, p);

        // Real Nano Banana 3D crystal vessel shell composited OVER the animated water
        ui.row()
            .size(148, 148)
            .center()
            .offset(0.0, bob_y)
            .children(|ui| {
                ui.image(shell).size(144, 144);
            });

        // Transparent hit-test layer so clicking the 3D crystal vessel cycles cup styles
        if ui.canvas(168, 162).paint(|_| {}).clicked() {
            clicked = true;
        }
    });
    clicked
}

/// Renders the 3 Nano Banana light-skeuomorphic 3D cat poses for the selected breed with crisp
/// 260ms crossfade (`sit` -> `mid` -> `stretch`) and subtle 60fps living breathing motion.
fn stand_cat_stage(
    ui: &mut Ui<'_>,
    assets: &AppAssets,
    breed: CatBreed,
    progress: f32,
    phase: f32,
    p: Palette,
) -> bool {
    let t = progress.clamp(0.0, 1.0);
    let breath_y = (phase * 2.1).sin() * 2.2;
    let breath_x = (phase * 1.3).cos() * 0.8;

    // Select crisp active pose (zero permanent double-exposure ghosting at rest)
    // and animate cleanly over 260ms only when stepping between poses.
    let active_idx: usize = if t < 0.34 {
        0
    } else if t < 0.75 {
        1
    } else {
        2
    };
    let w_sit = ui.animate_with(
        "cat_pose_0",
        if active_idx == 0 { 1.0 } else { 0.0 },
        Motion::new(0.26),
    );
    let w_mid = ui.animate_with(
        "cat_pose_1",
        if active_idx == 1 { 1.0 } else { 0.0 },
        Motion::new(0.26),
    );
    let w_stretch = ui.animate_with(
        "cat_pose_2",
        if active_idx == 2 { 1.0 } else { 0.0 },
        Motion::new(0.26),
    );

    let cat_set = assets.cat(breed);
    let has_cats = cat_set.sit.is_some() && cat_set.mid.is_some() && cat_set.stretch.is_some();

    if !has_cats {
        stand_figure_canvas(ui, progress, phase, p);
        return false;
    }

    let mut clicked = false;
    ui.stack().size(168, 162).center().children(|ui| {
        // Subtle warm champagne aura behind the cat
        ui.canvas(168, 162).paint(move |painter| {
            let (w, _) = painter.size();
            let cx = w * 0.5;
            if t > 0.08 {
                let r = 46.0 + t * 14.0 + (phase * 2.1).sin() * 2.5;
                let mut halo = cpui::Path::new();
                for i in 0..32 {
                    let a = (i as f32 / 32.0) * std::f32::consts::TAU;
                    let x = cx + r * a.cos();
                    let y = 84.0 + r * a.sin();
                    if i == 0 {
                        halo.move_to(x, y);
                    } else {
                        halo.line_to(x, y);
                    }
                }
                halo.close();
                let glow = Color::hex(0xE8AD66);
                painter.fill_path_gradient(
                    &halo,
                    cpui::FillRule::NonZero,
                    cpui::GradientShape::Radial,
                    &[
                        cpui::ColorStop::new(
                            glow.alpha(if p.is_dark { 0.14 * t } else { 0.16 * t }),
                            0.0,
                        ),
                        cpui::ColorStop::new(glow.alpha(0.0), 1.0),
                    ],
                    Rect::new(cx - r, 84.0 - r, r * 2.0, r * 2.0),
                );
            }
        });

        // Crossfading 3D cat poses with organic breathing motion
        if w_sit > 0.01
            && let Some(bmp) = &cat_set.sit
        {
            ui.row()
                .size(148, 148)
                .center()
                .opacity(w_sit)
                .offset(breath_x * 0.5, breath_y * 0.7)
                .children(|ui| {
                    ui.image(bmp).size(144, 144);
                });
        }
        if w_mid > 0.01
            && let Some(bmp) = &cat_set.mid
        {
            ui.row()
                .size(148, 148)
                .center()
                .opacity(w_mid)
                .offset(breath_x, breath_y)
                .children(|ui| {
                    ui.image(bmp).size(144, 144);
                });
        }
        if w_stretch > 0.01
            && let Some(bmp) = &cat_set.stretch
        {
            ui.row()
                .size(148, 148)
                .center()
                .opacity(w_stretch)
                .offset(breath_x * 1.2, breath_y * 1.1)
                .children(|ui| {
                    ui.image(bmp).size(144, 144);
                });
        }

        // Transparent hit-test layer so clicking the cat cycles breeds
        if ui.canvas(168, 162).paint(|_| {}).clicked() {
            clicked = true;
        }
    });
    clicked
}

fn check_circle_icon(ui: &mut Ui<'_>, color: Color) {
    ui.canvas(12, 12).paint(move |p| {
        p.rounded(Rect::new(0.5, 0.5, 11.0, 11.0), 5.5, color);
        let mut tick = cpui::Path::new();
        tick.move_to(3.4, 6.2);
        tick.line_to(5.2, 8.0);
        tick.line_to(8.8, 4.2);
        p.stroke_path(
            &tick,
            cpui::StrokeStyle::new(1.4)
                .cap(cpui::LineCap::Round)
                .join(cpui::LineJoin::Round),
            Color::hex(0xFFFFFF),
        );
    });
}

fn mini_chair_icon(ui: &mut Ui<'_>, color: Color) {
    ui.canvas(12, 13).paint(move |p| {
        let mut ch = cpui::Path::new();
        ch.move_to(2.5, 2.0);
        ch.line_to(3.5, 8.0);
        ch.line_to(9.5, 8.0);
        ch.move_to(6.2, 8.0);
        ch.line_to(6.2, 11.5);
        ch.move_to(3.8, 11.5);
        ch.line_to(8.8, 11.5);
        p.stroke_path(
            &ch,
            cpui::StrokeStyle::new(1.4)
                .cap(cpui::LineCap::Round)
                .join(cpui::LineJoin::Round),
            color,
        );
    });
}

/// 3D glass icon tile button for the hydration bottom bar (`+150 ml`, `+50 ml`, `倒回去`).
/// Neutral at rest; turns vibrant blue ONLY on hover/press when `hover_accent` is `Some`;
/// uses a top-most full-area hit-test canvas so clicking anywhere (including icon & text) works.
#[allow(clippy::too_many_arguments)]
fn water_3d_action_tile(
    ui: &mut Ui<'_>,
    w: f32,
    icon: Option<&cpui::Bitmap>,
    label: &str,
    hover_accent: Option<Color>,
    is_hovered: bool,
    is_pressed: bool,
    p: Palette,
) -> (bool, bool, bool) {
    let h = 50.0_f32;
    let label_owned = label.to_string();
    let is_active = is_hovered || is_pressed;

    let (bg, border_col, fg) = if is_active {
        if let Some(accent) = hover_accent {
            let fill = if is_pressed {
                accent.alpha(0.86)
            } else {
                accent
            };
            (fill, accent, Color::hex(0xFFFFFF))
        } else {
            let fill = if is_pressed {
                p.border.alpha(0.75)
            } else {
                p.surface_hover
            };
            (fill, p.border, p.text_primary)
        }
    } else {
        (p.surface, p.border, p.text_primary)
    };

    let mut clicked = false;
    let mut hov = false;
    let mut prs = false;

    ui.stack().size(w, h).center().children(|ui| {
        // Layer 1: Crisp rounded button surface + 1px hairline border
        ui.canvas(w, h).paint(move |painter| {
            painter.rounded(Rect::new(0.5, 0.5, w - 1.0, h - 1.0), 12.0, border_col);
            painter.rounded(Rect::new(1.5, 1.5, w - 3.0, h - 3.0), 11.0, bg);
        });

        // Layer 2: 3D icon + label
        ui.column()
            .items_center()
            .justify_center()
            .gap(2)
            .children(|ui| {
                if let Some(bmp) = icon {
                    ui.image(bmp).size(22, 22);
                }
                ui.text(label_owned)
                    .text_size(11.0)
                    .font_semibold()
                    .tabular_nums(true)
                    .text_color(fg);
            });

        // Layer 3 (Top-most): Transparent full-area hit-test layer covering icon, text, and padding!
        let resp = ui.canvas(w, h).paint(|_| {});
        hov = resp.hovered();
        prs = resp.pressed();
        clicked = resp.clicked();
    });
    (clicked, hov, prs)
}

/// Compact horizontal 3D cup icon button for the Water floating nudge popup, matching the
/// main panel's 3D glass icons, neutral rest state, and vibrant blue hover/press feedback.
#[allow(clippy::too_many_arguments)]
fn nudge_water_icon_button(
    ui: &mut Ui<'_>,
    w: f32,
    icon: Option<&cpui::Bitmap>,
    label: &str,
    accent: Color,
    is_hovered: bool,
    is_pressed: bool,
    p: Palette,
) -> (bool, bool, bool) {
    let h = 28.0_f32;
    let label_owned = label.to_string();
    let is_active = is_hovered || is_pressed;
    let (bg, border_col, fg) = if is_active {
        let fill = if is_pressed {
            accent.alpha(0.86)
        } else {
            accent
        };
        (fill, accent, Color::hex(0xFFFFFF))
    } else {
        (p.bg, p.border, p.text_primary)
    };

    let mut clicked = false;
    let mut hov = false;
    let mut prs = false;

    ui.stack().size(w, h).center().children(|ui| {
        ui.canvas(w, h).paint(move |painter| {
            painter.rounded(Rect::new(0.5, 0.5, w - 1.0, h - 1.0), 9.0, border_col);
            painter.rounded(Rect::new(1.5, 1.5, w - 3.0, h - 3.0), 8.0, bg);
        });
        ui.row().gap(4).items_center().justify_center().children(|ui| {
            if let Some(bmp) = icon {
                ui.image(bmp).size(16, 16);
            }
            ui.text(label_owned)
                .text_size(11.5)
                .font_semibold()
                .tabular_nums(true)
                .text_color(fg);
        });
        let resp = ui.canvas(w, h).paint(|_| {});
        hov = resp.hovered();
        prs = resp.pressed();
        clicked = resp.clicked();
    });
    (clicked, hov, prs)
}

/// Full-width coral-orange / emerald 3D cat action button (`起身 2 分钟` / `回去坐`)
/// with a top-most full-area hit-test canvas so clicking directly on the cat or text works.
fn stand_3d_cat_button(
    ui: &mut Ui<'_>,
    cat_icon: Option<&cpui::Bitmap>,
    label: &str,
    bg: Color,
    is_hovered: bool,
    is_pressed: bool,
) -> (bool, bool, bool) {
    let w = 196.0_f32;
    let h = 50.0_f32;
    let label_owned = label.to_string();
    let draw_bg = if is_pressed {
        bg.alpha(0.84)
    } else if is_hovered {
        bg.alpha(0.92)
    } else {
        bg
    };

    let mut clicked = false;
    let mut hov = false;
    let mut prs = false;

    ui.stack().size(w, h).center().children(|ui| {
        ui.canvas(w, h).paint(move |painter| {
            painter.rounded(Rect::new(0.0, 0.0, w, h), 12.0, draw_bg);
        });
        ui.row().gap(6).items_center().justify_center().children(|ui| {
            if let Some(bmp) = cat_icon {
                ui.image(bmp).size(28, 28);
            }
            ui.text(label_owned)
                .text_size(14.0)
                .font_bold()
                .tabular_nums(true)
                .text_color(Color::hex(0xFFFFFF));
        });
        let resp = ui.canvas(w, h).paint(|_| {});
        hov = resp.hovered();
        prs = resp.pressed();
        clicked = resp.clicked();
    });
    (clicked, hov, prs)
}

/// Refined 28x28 circular Pause / Play button with subtle tactile hover & state tint.
fn pause_circle_button(ui: &mut Ui<'_>, paused: bool, p: Palette) -> cpui::Response {
    ui.canvas(28, 28).paint(move |painter| {
        let resp = painter.response();
        let hovered = resp.hovered();
        let bg = if paused {
            if hovered {
                Color::hex(0xF5A623).alpha(if p.is_dark { 0.28 } else { 0.22 })
            } else {
                Color::hex(0xF5A623).alpha(if p.is_dark { 0.20 } else { 0.14 })
            }
        } else if resp.pressed() {
            p.border
        } else if hovered {
            p.surface_hover
        } else {
            p.surface
        };
        let border_col = if paused {
            Color::hex(0xF5A623).alpha(0.45)
        } else {
            p.border
        };
        let fg = if paused {
            if p.is_dark {
                Color::hex(0xF5B95B)
            } else {
                Color::hex(0xB87314)
            }
        } else if hovered {
            p.text_primary
        } else {
            p.text_secondary
        };

        // Crisp circular button pill with subtle 1px border
        painter.rounded(Rect::new(0.5, 0.5, 27.0, 27.0), 13.5, border_col);
        painter.rounded(Rect::new(1.5, 1.5, 25.0, 25.0), 12.5, bg);

        if paused {
            // Crisp rounded Play triangle
            let mut play = cpui::Path::new();
            play.move_to(11.6, 9.6);
            play.line_to(18.6, 14.0);
            play.line_to(11.6, 18.4);
            play.close();
            painter.fill_path(&play, cpui::FillRule::NonZero, fg);
        } else {
            // Two balanced rounded pause bars
            painter.rounded(Rect::new(10.6, 9.6, 2.3, 8.8), 1.15, fg);
            painter.rounded(Rect::new(15.1, 9.6, 2.3, 8.8), 1.15, fg);
        }
    })
}

/// Refined 28x28 circular Settings button featuring a bespoke 8-tooth precision Gear SVG icon.
fn gear_circle_button(ui: &mut Ui<'_>, p: Palette) -> cpui::Response {
    ui.canvas(28, 28).paint(move |painter| {
        let resp = painter.response();
        let hovered = resp.hovered();
        let bg = if resp.pressed() {
            p.border
        } else if hovered {
            p.surface_hover
        } else {
            p.surface
        };
        let fg = if hovered {
            p.text_primary
        } else {
            p.text_secondary
        };

        // Crisp circular button shell with subtle 1px hairline ring
        painter.rounded(Rect::new(0.5, 0.5, 27.0, 27.0), 13.5, p.border);
        painter.rounded(Rect::new(1.5, 1.5, 25.0, 25.0), 12.5, bg);

        // Bespoke precision 8-tooth macOS Gear vector path centered at (14, 14)
        let cx = 14.0_f32;
        let cy = 14.0_f32;
        let r_outer = 6.7_f32;
        let r_inner = 4.9_f32;
        let teeth = 8_usize;

        let mut gear = cpui::Path::new();
        for i in 0..teeth {
            let base = (i as f32 / teeth as f32) * std::f32::consts::TAU;
            let step = std::f32::consts::TAU / teeth as f32;
            let a0 = base - step * 0.24;
            let a1 = base - step * 0.14;
            let a2 = base + step * 0.14;
            let a3 = base + step * 0.24;
            let a4 = base + step * 0.50;

            let p0 = (cx + r_inner * a0.cos(), cy + r_inner * a0.sin());
            let p1 = (cx + r_outer * a1.cos(), cy + r_outer * a1.sin());
            let p2 = (cx + r_outer * a2.cos(), cy + r_outer * a2.sin());
            let p3 = (cx + r_inner * a3.cos(), cy + r_inner * a3.sin());
            let p4 = (cx + r_inner * a4.cos(), cy + r_inner * a4.sin());

            if i == 0 {
                gear.move_to(p0.0, p0.1);
            } else {
                gear.line_to(p0.0, p0.1);
            }
            gear.line_to(p1.0, p1.1);
            gear.line_to(p2.0, p2.1);
            gear.line_to(p3.0, p3.1);
            gear.line_to(p4.0, p4.1);
        }
        gear.close();
        painter.stroke_path(
            &gear,
            cpui::StrokeStyle::new(1.3)
                .cap(cpui::LineCap::Round)
                .join(cpui::LineJoin::Round),
            fg,
        );

        // Centered inner hub circle
        let mut hub = cpui::Path::new();
        let hr = 2.15_f32;
        for i in 0..=20 {
            let a = (i as f32 / 20.0) * std::f32::consts::TAU;
            let x = cx + hr * a.cos();
            let y = cy + hr * a.sin();
            if i == 0 {
                hub.move_to(x, y);
            } else {
                hub.line_to(x, y);
            }
        }
        hub.close();
        painter.stroke_path(&hub, cpui::StrokeStyle::new(1.3), fg);
    })
}
