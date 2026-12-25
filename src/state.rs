use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use chrono::{Datelike, Duration as ChronoDuration, Local, NaiveDate, Timelike};
use cpui::Appearance;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AppearancePref {
    System,
    Light,
    Dark,
}

impl AppearancePref {
    pub fn to_cpui(self) -> Appearance {
        match self {
            AppearancePref::System => Appearance::System,
            AppearancePref::Light => Appearance::Light,
            AppearancePref::Dark => Appearance::Dark,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EventKind {
    Water,
    Stand,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivityEvent {
    pub kind: EventKind,
    /// Minutes since midnight (0..1440) for compact rhythm rendering & display.
    pub minute_of_day: u16,
    /// Milliliters for Water, or minutes rested for Stand.
    pub value: u32,
}

impl ActivityEvent {
    pub fn time_label(&self) -> String {
        let h = self.minute_of_day / 60;
        let m = self.minute_of_day % 60;
        format!("{h:02}:{m:02}")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum CupStyle {
    #[default]
    Glass,
    Mug,
    Bottle,
    Teacup,
}

impl CupStyle {
    pub const ALL: [CupStyle; 4] = [
        CupStyle::Glass,
        CupStyle::Mug,
        CupStyle::Bottle,
        CupStyle::Teacup,
    ];

    pub fn label(self) -> &'static str {
        match self {
            CupStyle::Glass => "玻璃杯",
            CupStyle::Mug => "马克杯",
            CupStyle::Bottle => "随行杯",
            CupStyle::Teacup => "茶杯",
        }
    }

    pub fn next(self) -> Self {
        match self {
            CupStyle::Glass => CupStyle::Mug,
            CupStyle::Mug => CupStyle::Bottle,
            CupStyle::Bottle => CupStyle::Teacup,
            CupStyle::Teacup => CupStyle::Glass,
        }
    }

    pub fn index(self) -> usize {
        match self {
            CupStyle::Glass => 0,
            CupStyle::Mug => 1,
            CupStyle::Bottle => 2,
            CupStyle::Teacup => 3,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum CatBreed {
    #[default]
    Orange,
    Calico,
    Tabby,
    Shorthair,
    Tuxedo,
    Siamese,
    Ragdoll,
}

impl CatBreed {
    pub const ALL: [CatBreed; 7] = [
        CatBreed::Orange,
        CatBreed::Calico,
        CatBreed::Tabby,
        CatBreed::Shorthair,
        CatBreed::Tuxedo,
        CatBreed::Siamese,
        CatBreed::Ragdoll,
    ];

    pub fn label(self) -> &'static str {
        match self {
            CatBreed::Orange => "橘猫",
            CatBreed::Calico => "三花",
            CatBreed::Tabby => "狸花",
            CatBreed::Shorthair => "美短",
            CatBreed::Tuxedo => "奶牛",
            CatBreed::Siamese => "暹罗",
            CatBreed::Ragdoll => "布偶",
        }
    }

    pub fn index(self) -> usize {
        match self {
            CatBreed::Orange => 0,
            CatBreed::Calico => 1,
            CatBreed::Tabby => 2,
            CatBreed::Shorthair => 3,
            CatBreed::Tuxedo => 4,
            CatBreed::Siamese => 5,
            CatBreed::Ragdoll => 6,
        }
    }

    pub fn next(self) -> Self {
        let idx = (self.index() + 1) % Self::ALL.len();
        Self::ALL[idx]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SciencePreset {
    Balanced,
    Pomodoro,
    DeepFocus,
    Gentle,
}

impl SciencePreset {
    pub const ALL: [SciencePreset; 4] = [
        SciencePreset::Balanced,
        SciencePreset::Pomodoro,
        SciencePreset::DeepFocus,
        SciencePreset::Gentle,
    ];

    pub fn label(self) -> &'static str {
        match self {
            SciencePreset::Balanced => "平衡办公",
            SciencePreset::Pomodoro => "番茄护眼",
            SciencePreset::DeepFocus => "深度专注",
            SciencePreset::Gentle => "轻度补水",
        }
    }

    pub fn science_note(self) -> &'static str {
        match self {
            SciencePreset::Balanced => {
                "依据：《中国居民膳食指南》少量多次原则（每次 150 ml，日饮 1800 ml）+ WHO 久坐指南（每 45 分钟起身活动 2 分钟）。"
            }
            SciencePreset::Pomodoro => {
                "依据：AAO 20-20-20 护眼法则与番茄工作法——每 25 分钟起身远眺 2 分钟，每 30 分钟小口补水 100 ml。"
            }
            SciencePreset::DeepFocus => {
                "依据：Kleitman 90 分钟超日节律——减少深度心流打断，每 60 分钟补水 200 ml 并起身伸展 5 分钟。"
            }
            SciencePreset::Gentle => {
                "依据：温和低打扰节律——每 60 分钟小口饮水 150 ml（日饮 1500 ml），每 50 分钟起身 2 分钟。"
            }
        }
    }

    pub fn apply_to(self, s: &mut Settings) {
        match self {
            SciencePreset::Balanced => {
                s.water_interval_mins = 40;
                s.cup_ml = 150;
                s.daily_goal_ml = 1800;
                s.stand_interval_mins = 45;
                s.break_duration_mins = 2;
                s.daily_stand_goal = 8;
            }
            SciencePreset::Pomodoro => {
                s.water_interval_mins = 30;
                s.cup_ml = 100;
                s.daily_goal_ml = 1800;
                s.stand_interval_mins = 25;
                s.break_duration_mins = 2;
                s.daily_stand_goal = 12;
            }
            SciencePreset::DeepFocus => {
                s.water_interval_mins = 60;
                s.cup_ml = 200;
                s.daily_goal_ml = 2000;
                s.stand_interval_mins = 60;
                s.break_duration_mins = 5;
                s.daily_stand_goal = 6;
            }
            SciencePreset::Gentle => {
                s.water_interval_mins = 60;
                s.cup_ml = 150;
                s.daily_goal_ml = 1500;
                s.stand_interval_mins = 50;
                s.break_duration_mins = 2;
                s.daily_stand_goal = 6;
            }
        }
    }

    pub fn detect(s: &Settings) -> Option<SciencePreset> {
        Self::ALL.into_iter().find(|&preset| {
            let mut probe = s.clone();
            preset.apply_to(&mut probe);
            probe.water_interval_mins == s.water_interval_mins
                && probe.cup_ml == s.cup_ml
                && probe.daily_goal_ml == s.daily_goal_ml
                && probe.stand_interval_mins == s.stand_interval_mins
                && probe.break_duration_mins == s.break_duration_mins
                && probe.daily_stand_goal == s.daily_stand_goal
        })
    }
}

fn default_stand_goal() -> u32 {
    8
}

fn default_true() -> bool {
    true
}

fn default_work_start_mins() -> u16 {
    9 * 60
}

fn default_work_end_mins() -> u16 {
    18 * 60 + 30
}

fn default_workdays() -> [bool; 7] {
    [true, true, true, true, true, false, false]
}

fn default_lunch_start_mins() -> u16 {
    12 * 60
}

fn default_lunch_end_mins() -> u16 {
    13 * 60 + 30
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ScheduleMode {
    /// Active 08:00–24:00; automatically stops at 00:00 and resumes at 08:00.
    #[default]
    Auto,
    /// Custom work hours, active weekdays (Mon–Sun), and optional lunch quiet window.
    Custom,
    /// Always active 24/7 unless manually paused or daily goal is reached.
    AlwaysOn,
}

impl ScheduleMode {
    pub const ALL: [Self; 3] = [Self::Auto, Self::Custom, Self::AlwaysOn];

    pub fn next(self) -> Self {
        match self {
            Self::Auto => Self::Custom,
            Self::Custom => Self::AlwaysOn,
            Self::AlwaysOn => Self::Auto,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "自动",
            Self::Custom => "上下班",
            Self::AlwaysOn => "全天候",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Auto => "每天 08:00 自动开启，到 00:00 自动停止今日计划并进入夜间休眠。",
            Self::Custom => "仅在设定的工作日与上下班时段提醒，下班、周末与 00:00 后自动静默。",
            Self::AlwaysOn => "全天 24 小时运行，仅由手动暂停或「达标后停止今日提醒」控制。",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScheduleStatus {
    Active,
    NightSleep,
    RestDay,
    BeforeWork,
    LunchBreak,
    AfterWork,
}

impl ScheduleStatus {
    pub fn is_active(self) -> bool {
        matches!(self, Self::Active)
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Self::Active => "",
            Self::NightSleep => "休眠中",
            Self::RestDay => "休息日",
            Self::BeforeWork => "未上班",
            Self::LunchBreak => "午休中",
            Self::AfterWork => "已下班",
        }
    }

    pub fn detail_label(self) -> &'static str {
        match self {
            Self::Active => "",
            Self::NightSleep => "00:00 已自动停止 · 08:00 恢复",
            Self::RestDay => "今日为非工作日 · 好好休息",
            Self::BeforeWork => "尚未到上班时间 · 稍后开启",
            Self::LunchBreak => "午休免打扰时段 · 暂停提醒",
            Self::AfterWork => "已到下班时间 · 明日恢复",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub water_enabled: bool,
    pub water_interval_mins: u32,
    pub cup_ml: u32,
    pub daily_goal_ml: u32,
    #[serde(default)]
    pub cup_style: CupStyle,
    #[serde(default)]
    pub cat_breed: CatBreed,

    pub stand_enabled: bool,
    pub stand_interval_mins: u32,
    pub break_duration_mins: u32,
    #[serde(default = "default_stand_goal")]
    pub daily_stand_goal: u32,

    pub floating_nudge: bool,
    pub system_notification: bool,
    pub sound_enabled: bool,
    #[serde(default = "default_true")]
    pub stop_when_goal_reached: bool,
    #[serde(default = "default_true")]
    pub idle_reset_stand: bool,

    #[serde(default)]
    pub schedule_mode: ScheduleMode,
    #[serde(default = "default_work_start_mins")]
    pub work_start_mins: u16,
    #[serde(default = "default_work_end_mins")]
    pub work_end_mins: u16,
    #[serde(default = "default_workdays")]
    pub workdays: [bool; 7],
    #[serde(default)]
    pub lunch_break_enabled: bool,
    #[serde(default = "default_lunch_start_mins")]
    pub lunch_start_mins: u16,
    #[serde(default = "default_lunch_end_mins")]
    pub lunch_end_mins: u16,

    pub appearance: AppearancePref,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            water_enabled: true,
            water_interval_mins: 40,
            cup_ml: 150,
            daily_goal_ml: 1800,
            cup_style: CupStyle::Glass,
            cat_breed: CatBreed::Orange,
            stand_enabled: true,
            stand_interval_mins: 45,
            break_duration_mins: 2,
            daily_stand_goal: 8,
            floating_nudge: true,
            system_notification: false,
            sound_enabled: true,
            stop_when_goal_reached: true,
            idle_reset_stand: true,
            schedule_mode: ScheduleMode::Auto,
            work_start_mins: default_work_start_mins(),
            work_end_mins: default_work_end_mins(),
            workdays: default_workdays(),
            lunch_break_enabled: false,
            lunch_start_mins: default_lunch_start_mins(),
            lunch_end_mins: default_lunch_end_mins(),
            appearance: AppearancePref::System,
        }
    }
}

impl Settings {
    /// Total active work minutes in Custom schedule mode (excluding optional lunch break).
    pub fn custom_work_minutes(&self) -> u32 {
        let base = u32::from(self.work_end_mins.saturating_sub(self.work_start_mins));
        if !self.lunch_break_enabled {
            return base;
        }
        let ov_start = self.lunch_start_mins.max(self.work_start_mins);
        let ov_end = self.lunch_end_mins.min(self.work_end_mins);
        let overlap = u32::from(ov_end.saturating_sub(ov_start));
        base.saturating_sub(overlap)
    }

    /// Suggested water reminder interval (in minutes) to comfortably hit `daily_goal_ml` within custom work hours.
    pub fn recommended_water_interval_mins(&self) -> Option<u32> {
        let work_mins = self.custom_work_minutes();
        if work_mins < 60 {
            return None;
        }
        let cups = (self.daily_goal_ml + self.cup_ml.max(1) - 1) / self.cup_ml.max(1);
        let raw = work_mins / cups.max(1);
        // Round to nearest 5 minutes and clamp to sensible range [15, 120]
        let rounded = ((raw + 2) / 5) * 5;
        Some(rounded.clamp(15, 120))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DailyLog {
    /// Local date formatted as YYYY-MM-DD.
    pub date: String,
    pub water_ml: u32,
    pub water_cups: u32,
    pub stand_count: u32,
    pub events: Vec<ActivityEvent>,
}

impl DailyLog {
    pub fn today() -> Self {
        Self {
            date: Local::now().format("%Y-%m-%d").to_string(),
            water_ml: 0,
            water_cups: 0,
            stand_count: 0,
            events: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct PersistedTimers {
    /// Local date (YYYY-MM-DD) these timer timestamps belong to.
    date: String,
    /// Unix timestamp (seconds) when the current hydration cycle started.
    water_started_ts: i64,
    /// Unix timestamp (seconds) when the current sitting cycle started.
    stand_started_ts: i64,
    #[serde(default)]
    water_snooze_until_ts: Option<i64>,
    #[serde(default)]
    stand_snooze_until_ts: Option<i64>,
    /// Optional Unix timestamp when an active standing break ends.
    #[serde(default)]
    break_until_ts: Option<i64>,
    #[serde(default)]
    paused: bool,
    #[serde(default)]
    paused_at_ts: Option<i64>,
    #[serde(default)]
    paused_until_ts: Option<i64>,
    #[serde(default)]
    schedule_override_date: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DaySummary {
    /// Local date formatted as YYYY-MM-DD.
    pub date: String,
    pub water_ml: u32,
    pub water_goal_ml: u32,
    pub stand_count: u32,
    pub stand_goal: u32,
}

impl DaySummary {
    pub fn water_done(&self) -> bool {
        self.water_ml >= self.water_goal_ml.max(1)
    }

    pub fn stand_done(&self) -> bool {
        self.stand_count >= self.stand_goal.max(1)
    }

    pub fn any_done(&self) -> bool {
        self.water_done() || self.stand_done()
    }
}

#[derive(Debug, Clone)]
pub struct RecentDayCell {
    pub label: &'static str,
    pub water_ratio: f32,
    pub stand_ratio: f32,
    pub water_done: bool,
    pub stand_done: bool,
    pub is_today: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct PersistedData {
    settings: Settings,
    daily: DailyLog,
    #[serde(default)]
    timers: Option<PersistedTimers>,
    #[serde(default)]
    history: Vec<DaySummary>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveNudge {
    Water,
    Stand,
    /// Break countdown finished — time to sit back down comfortably.
    BreakDone,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayVisualKind {
    Water,
    Stand,
    Paused,
}

pub struct ReminderEngine {
    pub settings: Settings,
    pub daily: DailyLog,
    pub history: Vec<DaySummary>,
    pub paused: bool,
    pub active_nudge: Option<ActiveNudge>,

    /// Unix timestamp (seconds) when the current hydration cycle started.
    /// Keeping start timestamps means editing interval settings smoothly adjusts remaining time
    /// WITHOUT wiping out already-elapsed progress, and persists cleanly across restarts.
    water_started_ts: i64,
    stand_started_ts: i64,
    /// Optional explicit snooze deadline (Unix timestamp in seconds).
    water_snooze_until_ts: Option<i64>,
    stand_snooze_until_ts: Option<i64>,
    /// When `Some(ts)`, user is currently on an active standing break until Unix timestamp `ts`.
    break_until_ts: Option<i64>,
    paused_at_ts: Option<i64>,
    paused_until_ts: Option<i64>,
    /// When equal to today's YYYY-MM-DD, temporarily bypasses quiet schedule hours ("今天临时开启").
    schedule_override_date: Option<String>,
    /// Runtime-only tracking for sleep/lid-close and user idle detection.
    last_tick_ts: i64,
    was_idle_away: bool,
}

fn now_ts() -> i64 {
    Local::now().timestamp()
}

impl ReminderEngine {
    pub fn load_or_default() -> Self {
        let now = now_ts();
        let today = Local::now().format("%Y-%m-%d").to_string();
        let (settings, mut daily, timers, mut history) = Self::read_disk().unwrap_or_else(|| {
            (Settings::default(), DailyLog::today(), None, Vec::new())
        });
        if daily.date != today {
            archive_day_summary(&mut history, &daily, &settings);
            daily = DailyLog::today();
        }

        let (
            water_started_ts,
            stand_started_ts,
            water_snooze_until_ts,
            stand_snooze_until_ts,
            break_until_ts,
            paused,
            paused_at_ts,
            paused_until_ts,
            schedule_override_date,
        ) = match timers {
            Some(t) if t.date == today => {
                let max_age = 8 * 3600;
                let ws = if now - t.water_started_ts > max_age || t.water_started_ts > now {
                    now
                } else {
                    t.water_started_ts
                };
                let ss = if now - t.stand_started_ts > max_age || t.stand_started_ts > now {
                    now
                } else {
                    t.stand_started_ts
                };
                let w_sn = t.water_snooze_until_ts.filter(|&u| u > now && u - now <= 3600);
                let s_sn = t.stand_snooze_until_ts.filter(|&u| u > now && u - now <= 3600);
                let bu = t.break_until_ts.filter(|&u| u > now && u - now <= 3600);
                let pa = if t.paused {
                    Some(
                        t.paused_at_ts
                            .unwrap_or(now)
                            .max(ws)
                            .max(ss)
                            .min(now),
                    )
                } else {
                    None
                };
                let pu = if t.paused {
                    t.paused_until_ts.filter(|&u| u > now)
                } else {
                    None
                };
                let ov = t.schedule_override_date.filter(|d| d == &today);
                (ws, ss, w_sn, s_sn, bu, t.paused, pa, pu, ov)
            }
            _ => (now, now, None, None, None, false, None, None, None),
        };

        Self {
            settings,
            daily,
            history,
            paused,
            active_nudge: None,
            water_started_ts,
            stand_started_ts,
            water_snooze_until_ts,
            stand_snooze_until_ts,
            break_until_ts,
            paused_at_ts,
            paused_until_ts,
            schedule_override_date,
            last_tick_ts: now,
            was_idle_away: false,
        }
    }

    /// Creates a pre-populated sample engine for Visual QA screenshots.
    #[allow(dead_code)]
    pub fn sample_for_qa() -> Self {
        let now = now_ts();
        let settings = Settings::default();
        let daily = DailyLog {
            date: Local::now().format("%Y-%m-%d").to_string(),
            water_ml: 1350,
            water_cups: 9,
            stand_count: 4,
            events: vec![
                ActivityEvent { kind: EventKind::Water, minute_of_day: 9 * 60 + 15, value: 150 },
                ActivityEvent { kind: EventKind::Stand, minute_of_day: 10 * 60 + 5, value: 2 },
            ],
        };
        Self {
            settings,
            daily,
            history: Vec::new(),
            paused: false,
            active_nudge: None,
            water_started_ts: now - (21 * 60 + 36),
            stand_started_ts: now - (12 * 60 + 50),
            water_snooze_until_ts: None,
            stand_snooze_until_ts: None,
            break_until_ts: None,
            paused_at_ts: None,
            paused_until_ts: None,
            schedule_override_date: None,
            last_tick_ts: now,
            was_idle_away: false,
        }
    }

    fn storage_path() -> Option<PathBuf> {
        #[cfg(target_os = "macos")]
        {
            let home = std::env::var_os("HOME")?;
            let mut path = PathBuf::from(home);
            path.push("Library");
            path.push("Application Support");
            path.push("Still");
            path.push("state.json");
            Some(path)
        }
        #[cfg(target_os = "windows")]
        {
            if let Some(appdata) = std::env::var_os("APPDATA") {
                let mut path = PathBuf::from(appdata);
                path.push("Still");
                path.push("state.json");
                return Some(path);
            }
            let profile = std::env::var_os("USERPROFILE")?;
            let mut path = PathBuf::from(profile);
            path.push(".still");
            path.push("state.json");
            Some(path)
        }
        #[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
        {
            if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME") {
                let mut path = PathBuf::from(xdg);
                path.push("still");
                path.push("state.json");
                return Some(path);
            }
            let home = std::env::var_os("HOME")?;
            let mut path = PathBuf::from(home);
            path.push(".config");
            path.push("still");
            path.push("state.json");
            Some(path)
        }
    }

    fn read_disk() -> Option<(Settings, DailyLog, Option<PersistedTimers>, Vec<DaySummary>)> {
        let path = Self::storage_path()?;
        let text = fs::read_to_string(path).ok()?;
        let data: PersistedData = serde_json::from_str(&text).ok()?;
        Some((data.settings, data.daily, data.timers, data.history))
    }

    pub fn save(&self) {
        let Some(path) = Self::storage_path() else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let data = PersistedData {
            settings: self.settings.clone(),
            daily: self.daily.clone(),
            timers: Some(PersistedTimers {
                date: self.daily.date.clone(),
                water_started_ts: self.water_started_ts,
                stand_started_ts: self.stand_started_ts,
                water_snooze_until_ts: self.water_snooze_until_ts,
                stand_snooze_until_ts: self.stand_snooze_until_ts,
                break_until_ts: self.break_until_ts,
                paused: self.paused,
                paused_at_ts: self.paused_at_ts,
                paused_until_ts: self.paused_until_ts,
                schedule_override_date: self.schedule_override_date.clone(),
            }),
            history: self.history.clone(),
        };
        if let Ok(json) = serde_json::to_string_pretty(&data) {
            let _ = fs::write(path, json);
        }
    }

    pub fn ensure_today(&mut self) {
        let today = Local::now().format("%Y-%m-%d").to_string();
        if self.daily.date != today {
            let now = now_ts();
            archive_day_summary(&mut self.history, &self.daily, &self.settings);
            self.daily = DailyLog::today();
            self.water_started_ts = now;
            self.stand_started_ts = now;
            self.water_snooze_until_ts = None;
            self.stand_snooze_until_ts = None;
            self.break_until_ts = None;
            // Keep paused_at_ts aligned with the new day's reset timestamps so resuming later
            // starts fresh at the full interval instead of shifting started_ts into the future.
            if self.paused {
                self.paused_at_ts = Some(now);
            }
            // Temporary same-day schedule override expires automatically at 00:00.
            if self.schedule_override_date.as_deref() != Some(today.as_str()) {
                self.schedule_override_date = None;
            }
            self.save();
        }
    }

    fn effective_now_ts(&self) -> i64 {
        if self.paused {
            self.paused_at_ts.unwrap_or_else(now_ts)
        } else {
            now_ts()
        }
    }

    fn water_due_ts(&self) -> i64 {
        if let Some(snooze) = self.water_snooze_until_ts {
            return snooze;
        }
        self.water_started_ts + i64::from(self.settings.water_interval_mins.max(1)) * 60
    }

    fn stand_due_ts(&self) -> i64 {
        if let Some(snooze) = self.stand_snooze_until_ts {
            return snooze;
        }
        self.stand_started_ts + i64::from(self.settings.stand_interval_mins.max(1)) * 60
    }

    pub fn water_remaining(&self) -> Duration {
        let rem = (self.water_due_ts() - self.effective_now_ts()).max(0) as u64;
        Duration::from_secs(rem)
    }

    pub fn stand_remaining(&self) -> Duration {
        let rem = (self.stand_due_ts() - self.effective_now_ts()).max(0) as u64;
        Duration::from_secs(rem)
    }

    pub fn stand_elapsed_ratio(&self) -> f32 {
        let total = (self.settings.stand_interval_mins.max(1) as f32) * 60.0;
        let rem = self.stand_remaining().as_secs_f32();
        ((total - rem) / total).clamp(0.0, 1.0)
    }

    pub fn water_goal_ratio(&self) -> f32 {
        let goal = self.settings.daily_goal_ml.max(1) as f32;
        (self.daily.water_ml as f32 / goal).clamp(0.0, 1.0)
    }

    pub fn stand_goal_ratio(&self) -> f32 {
        let goal = self.settings.daily_stand_goal.max(1) as f32;
        (self.daily.stand_count as f32 / goal).clamp(0.0, 1.0)
    }

    /// Returns the last 7 calendar days ending with today (live-synced with `self.daily`).
    pub fn recent_7_days(&self) -> Vec<RecentDayCell> {
        let today = NaiveDate::parse_from_str(&self.daily.date, "%Y-%m-%d")
            .unwrap_or_else(|_| Local::now().date_naive());
        let weekday_names = ["一", "二", "三", "四", "五", "六", "日"];
        let mut out = Vec::with_capacity(7);
        for offset in (0..7).rev() {
            let d = today - ChronoDuration::days(offset);
            let date_str = d.format("%Y-%m-%d").to_string();
            let is_today = offset == 0;
            let label = if is_today {
                "今"
            } else {
                weekday_names[d.weekday().num_days_from_monday() as usize]
            };
            if is_today {
                let water_ratio = self.water_goal_ratio();
                let stand_ratio = self.stand_goal_ratio();
                out.push(RecentDayCell {
                    label,
                    water_ratio,
                    stand_ratio,
                    water_done: self.is_water_goal_reached(),
                    stand_done: self.is_stand_goal_reached(),
                    is_today: true,
                });
            } else if let Some(h) = self.history.iter().find(|h| h.date == date_str) {
                let water_ratio = (h.water_ml as f32 / h.water_goal_ml.max(1) as f32).clamp(0.0, 1.0);
                let stand_ratio = (h.stand_count as f32 / h.stand_goal.max(1) as f32).clamp(0.0, 1.0);
                out.push(RecentDayCell {
                    label,
                    water_ratio,
                    stand_ratio,
                    water_done: h.water_done(),
                    stand_done: h.stand_done(),
                    is_today: false,
                });
            } else {
                out.push(RecentDayCell {
                    label,
                    water_ratio: 0.0,
                    stand_ratio: 0.0,
                    water_done: false,
                    stand_done: false,
                    is_today: false,
                });
            }
        }
        out
    }

    /// Consecutive days with at least one goal (water or stand) reached.
    /// If today isn't completed yet, counts the active streak through yesterday so it doesn't drop mid-day.
    pub fn active_streak_days(&self) -> u32 {
        let today = NaiveDate::parse_from_str(&self.daily.date, "%Y-%m-%d")
            .unwrap_or_else(|_| Local::now().date_naive());
        let today_done = self.is_water_goal_reached() || self.is_stand_goal_reached();
        let mut streak = if today_done { 1 } else { 0 };
        let mut day = today - ChronoDuration::days(1);
        for _ in 0..30 {
            let date_str = day.format("%Y-%m-%d").to_string();
            let done = self
                .history
                .iter()
                .find(|h| h.date == date_str)
                .is_some_and(DaySummary::any_done);
            if done {
                streak += 1;
                day -= ChronoDuration::days(1);
            } else {
                break;
            }
        }
        streak
    }

    pub fn record_water(&mut self, ml: u32) {
        self.ensure_today();
        let now_local = Local::now();
        let minute_of_day = (now_local.hour() * 60 + now_local.minute()) as u16;
        self.daily.water_ml = self.daily.water_ml.saturating_add(ml);
        self.daily.water_cups = self.daily.water_cups.saturating_add(1);
        self.daily.events.push(ActivityEvent {
            kind: EventKind::Water,
            minute_of_day,
            value: ml,
        });
        self.reset_water_timer();
        if self.active_nudge == Some(ActiveNudge::Water) {
            self.active_nudge = None;
        }
        self.save();
    }

    pub fn is_on_break(&self) -> bool {
        self.break_until_ts.is_some()
    }

    pub fn break_remaining(&self) -> Option<Duration> {
        self.break_until_ts
            .map(|until| Duration::from_secs((until - now_ts()).max(0) as u64))
    }

    /// Starts an active standing break countdown (`break_duration_mins` -> 00:00).
    pub fn start_stand_break(&mut self) {
        self.ensure_today();
        let dur_secs = i64::from(self.settings.break_duration_mins.max(1)) * 60;
        self.break_until_ts = Some(now_ts() + dur_secs);
        self.stand_snooze_until_ts = None;
        if self.active_nudge == Some(ActiveNudge::Stand) {
            self.active_nudge = None;
        }
        self.save();
    }

    /// Completes the active standing break (either naturally at 00:00 or early when user sits back down).
    pub fn finish_stand_break(&mut self) {
        self.break_until_ts = None;
        self.record_stand();
    }

    pub fn record_stand(&mut self) {
        self.ensure_today();
        let now_local = Local::now();
        let minute_of_day = (now_local.hour() * 60 + now_local.minute()) as u16;
        self.daily.stand_count = self.daily.stand_count.saturating_add(1);
        self.daily.events.push(ActivityEvent {
            kind: EventKind::Stand,
            minute_of_day,
            value: self.settings.break_duration_mins,
        });
        self.reset_stand_timer();
        if matches!(
            self.active_nudge,
            Some(ActiveNudge::Stand | ActiveNudge::BreakDone)
        ) {
            self.active_nudge = None;
        }
        self.save();
    }

    pub fn undo_last_water(&mut self) -> Option<u32> {
        let was_goal_stopped = self.is_water_goal_stopped();
        if let Some(pos) = self
            .daily
            .events
            .iter()
            .rposition(|e| e.kind == EventKind::Water)
        {
            let removed = self.daily.events.remove(pos);
            self.daily.water_ml = self.daily.water_ml.saturating_sub(removed.value);
            self.daily.water_cups = self.daily.water_cups.saturating_sub(1);
            if was_goal_stopped && !self.is_water_goal_stopped() {
                self.reset_water_timer();
            }
            self.save();
            return Some(removed.value);
        }
        None
    }

    pub fn is_water_goal_reached(&self) -> bool {
        self.daily.water_ml >= self.settings.daily_goal_ml
    }

    pub fn is_stand_goal_reached(&self) -> bool {
        self.daily.stand_count >= self.settings.daily_stand_goal
    }

    pub fn is_water_goal_stopped(&self) -> bool {
        self.settings.water_enabled
            && self.settings.stop_when_goal_reached
            && self.is_water_goal_reached()
    }

    pub fn is_stand_goal_stopped(&self) -> bool {
        self.settings.stand_enabled
            && self.settings.stop_when_goal_reached
            && self.is_stand_goal_reached()
    }

    pub fn is_water_timer_active(&self) -> bool {
        self.settings.water_enabled && !self.is_water_goal_stopped()
    }

    pub fn is_stand_timer_active(&self) -> bool {
        self.settings.stand_enabled && !self.is_stand_goal_stopped()
    }

    pub fn is_schedule_overridden_today(&self) -> bool {
        self.schedule_override_date.as_deref() == Some(self.daily.date.as_str())
    }

    /// Evaluates the schedule status at a given weekday (`0 = Mon .. 6 = Sun`) and `minute_of_day` (`0..1440`).
    pub fn schedule_status_at(&self, weekday_mon0: usize, minute_of_day: u16) -> ScheduleStatus {
        if self.is_schedule_overridden_today() {
            return ScheduleStatus::Active;
        }
        self.base_schedule_status_at(weekday_mon0, minute_of_day)
    }

    /// Evaluates schedule status without considering today's temporary override.
    pub fn base_schedule_status_at(
        &self,
        weekday_mon0: usize,
        minute_of_day: u16,
    ) -> ScheduleStatus {
        match self.settings.schedule_mode {
            ScheduleMode::AlwaysOn => ScheduleStatus::Active,
            ScheduleMode::Auto => {
                // 00:00–08:00: automatic nighttime sleep; 08:00–24:00: active.
                if minute_of_day < 8 * 60 {
                    ScheduleStatus::NightSleep
                } else {
                    ScheduleStatus::Active
                }
            }
            ScheduleMode::Custom => {
                if !self.settings.workdays[weekday_mon0.min(6)] {
                    return ScheduleStatus::RestDay;
                }
                if minute_of_day < self.settings.work_start_mins {
                    return ScheduleStatus::BeforeWork;
                }
                if minute_of_day >= self.settings.work_end_mins {
                    return ScheduleStatus::AfterWork;
                }
                if self.settings.lunch_break_enabled
                    && minute_of_day >= self.settings.lunch_start_mins
                    && minute_of_day < self.settings.lunch_end_mins
                {
                    return ScheduleStatus::LunchBreak;
                }
                ScheduleStatus::Active
            }
        }
    }

    pub fn schedule_status(&self) -> ScheduleStatus {
        let now_local = Local::now();
        let weekday_mon0 = now_local.weekday().num_days_from_monday() as usize;
        let minute_of_day = (now_local.hour() * 60 + now_local.minute()) as u16;
        self.schedule_status_at(weekday_mon0, minute_of_day)
    }

    pub fn base_schedule_status(&self) -> ScheduleStatus {
        let now_local = Local::now();
        let weekday_mon0 = now_local.weekday().num_days_from_monday() as usize;
        let minute_of_day = (now_local.hour() * 60 + now_local.minute()) as u16;
        self.base_schedule_status_at(weekday_mon0, minute_of_day)
    }

    pub fn is_schedule_active(&self) -> bool {
        self.schedule_status().is_active()
    }

    /// Toggles temporary same-day override ("今天临时开启") during quiet schedule hours.
    pub fn toggle_schedule_override_today(&mut self) {
        self.ensure_today();
        if self.is_schedule_overridden_today() {
            self.schedule_override_date = None;
            self.active_nudge = None;
        } else {
            self.schedule_override_date = Some(self.daily.date.clone());
            self.reset_water_timer();
            self.reset_stand_timer();
        }
        self.save();
    }

    pub fn reset_water_timer(&mut self) {
        self.water_started_ts = self.effective_now_ts();
        self.water_snooze_until_ts = None;
    }

    pub fn reset_stand_timer(&mut self) {
        self.stand_started_ts = self.effective_now_ts();
        self.stand_snooze_until_ts = None;
    }

    pub fn snooze(&mut self, kind: ActiveNudge, mins: u32) {
        let secs = i64::from(mins.max(1)) * 60;
        let base = self.effective_now_ts();
        match kind {
            ActiveNudge::Water => {
                self.water_snooze_until_ts = Some(base + secs);
            }
            ActiveNudge::Stand => {
                self.stand_snooze_until_ts = Some(base + secs);
            }
            ActiveNudge::BreakDone => {
                self.break_until_ts = Some(now_ts() + secs);
            }
        }
        if self.active_nudge == Some(kind) {
            self.active_nudge = None;
        }
        self.save();
    }

    pub fn dismiss_nudge(&mut self) {
        if let Some(kind) = self.active_nudge.take() {
            match kind {
                ActiveNudge::Water => self.reset_water_timer(),
                ActiveNudge::Stand => self.reset_stand_timer(),
                ActiveNudge::BreakDone => {}
            }
            self.save();
        }
    }

    pub fn toggle_pause(&mut self) {
        if self.paused {
            self.resume();
        } else {
            self.pause_indefinitely();
        }
    }

    pub fn pause_indefinitely(&mut self) {
        if !self.paused {
            self.paused = true;
            self.paused_at_ts = Some(now_ts());
            self.paused_until_ts = None;
            self.save();
        }
    }

    pub fn pause_for_mins(&mut self, mins: u32) {
        self.pause_indefinitely();
        self.paused_until_ts = Some(now_ts() + i64::from(mins) * 60);
        self.save();
    }

    pub fn resume(&mut self) {
        if self.paused {
            let now = now_ts();
            if let Some(paused_at) = self.paused_at_ts.take() {
                let delta = (now - paused_at).max(0);
                // Clamp started_ts to `now` so a timer can never be pushed into the future
                // (e.g. if a day rollover or clock change occurred while paused).
                self.water_started_ts = (self.water_started_ts + delta).min(now);
                self.stand_started_ts = (self.stand_started_ts + delta).min(now);
                if let Some(s) = &mut self.water_snooze_until_ts {
                    *s += delta;
                }
                if let Some(s) = &mut self.stand_snooze_until_ts {
                    *s += delta;
                }
            }
            self.paused = false;
            self.paused_until_ts = None;
            self.save();
        }
    }

    pub fn reset_today(&mut self) {
        self.daily = DailyLog::today();
        self.save();
    }

    /// Handles user idle / screen lock / laptop sleep detection so returning to the desk
    /// after >= 5 minutes away automatically resets the sitting timer.
    pub fn observe_idle(&mut self, idle_secs: Option<u64>, now: i64) {
        const IDLE_AWAY_SECS: i64 = 5 * 60;
        let wall_gap = (now - self.last_tick_ts).max(0);
        self.last_tick_ts = now;

        if !self.settings.idle_reset_stand
            || self.paused
            || !self.is_schedule_active()
            || self.is_on_break()
        {
            self.was_idle_away = false;
            return;
        }

        // Laptop sleep / screen lock wall-clock jump >= 5 minutes
        if wall_gap >= IDLE_AWAY_SECS {
            self.was_idle_away = false;
            self.stand_started_ts = now;
            self.stand_snooze_until_ts = None;
            if self.active_nudge == Some(ActiveNudge::Stand) {
                self.active_nudge = None;
            }
            self.save();
            return;
        }

        if let Some(secs) = idle_secs {
            if secs >= IDLE_AWAY_SECS as u64 {
                self.was_idle_away = true;
                self.stand_started_ts = now;
                self.stand_snooze_until_ts = None;
                if self.active_nudge == Some(ActiveNudge::Stand) {
                    self.active_nudge = None;
                }
            } else if self.was_idle_away {
                self.was_idle_away = false;
                self.stand_started_ts = now;
                self.stand_snooze_until_ts = None;
                self.save();
            }
        }
    }

    /// Checks timers once per second; returns `Some(ActiveNudge)` if a new reminder just fired.
    /// Pass `defer_new_nudges = true` while the user is actively editing Settings so typing a temporary
    /// small number (e.g. clearing `45` -> `10`) doesn't fire a spurious reminder mid-edit.
    pub fn tick(&mut self, defer_new_nudges: bool) -> Option<ActiveNudge> {
        self.ensure_today();
        let now = now_ts();
        self.observe_idle(crate::macos::system_idle_seconds(), now);

        if let Some(until) = self.break_until_ts {
            if now >= until {
                self.finish_stand_break();
                self.active_nudge = Some(ActiveNudge::BreakDone);
                return Some(ActiveNudge::BreakDone);
            }
            return None;
        }

        if self.paused {
            if let Some(until) = self.paused_until_ts
                && now >= until
            {
                self.resume();
            }
            return None;
        }

        if !self.is_schedule_active() {
            // Keep timers parked at `now` throughout quiet schedule hours so resuming at
            // work_start / 08:00 / after lunch starts fresh instead of firing immediately.
            self.water_started_ts = now;
            self.stand_started_ts = now;
            self.water_snooze_until_ts = None;
            self.stand_snooze_until_ts = None;
            self.active_nudge = None;
            return None;
        }

        if defer_new_nudges || self.active_nudge.is_some() {
            return None;
        }

        if self.is_water_timer_active() && now >= self.water_due_ts() {
            self.active_nudge = Some(ActiveNudge::Water);
            return Some(ActiveNudge::Water);
        }

        if self.is_stand_timer_active() && now >= self.stand_due_ts() {
            self.active_nudge = Some(ActiveNudge::Stand);
            return Some(ActiveNudge::Stand);
        }

        None
    }

    /// Determines which dynamic icon to show in the macOS menu bar based on the nearest upcoming reminder.
    pub fn tray_visual(&self) -> TrayVisualKind {
        if self.is_on_break() {
            return TrayVisualKind::Stand;
        }
        if self.paused || !self.is_schedule_active() {
            return TrayVisualKind::Paused;
        }
        if let Some(nudge) = self.active_nudge {
            return match nudge {
                ActiveNudge::Water => TrayVisualKind::Water,
                ActiveNudge::Stand | ActiveNudge::BreakDone => TrayVisualKind::Stand,
            };
        }
        match (self.is_water_timer_active(), self.is_stand_timer_active()) {
            (true, true) => {
                if self.water_remaining() <= self.stand_remaining() {
                    TrayVisualKind::Water
                } else {
                    TrayVisualKind::Stand
                }
            }
            (true, false) => TrayVisualKind::Water,
            (false, true) => TrayVisualKind::Stand,
            (false, false) => {
                if self.is_water_goal_stopped() {
                    TrayVisualKind::Water
                } else if self.is_stand_goal_stopped() {
                    TrayVisualKind::Stand
                } else {
                    TrayVisualKind::Paused
                }
            }
        }
    }

    /// Concise status text for the macOS menu bar.
    pub fn tray_title(&self) -> String {
        if let Some(rem) = self.break_remaining() {
            return format!("活动 {}", format_countdown(rem));
        }
        if self.paused {
            return "已暂停".to_string();
        }
        let sched = self.schedule_status();
        if !sched.is_active() {
            return sched.short_label().to_string();
        }
        if let Some(nudge) = self.active_nudge {
            return match nudge {
                ActiveNudge::Water => "该喝水".to_string(),
                ActiveNudge::Stand => "该起身".to_string(),
                ActiveNudge::BreakDone => "可就坐".to_string(),
            };
        }
        let mut next: Option<Duration> = None;
        if self.is_water_timer_active() {
            next = Some(self.water_remaining());
        }
        if self.is_stand_timer_active() {
            let s = self.stand_remaining();
            next = Some(match next {
                Some(w) => w.min(s),
                None => s,
            });
        }
        match next {
            Some(dur) => {
                let total_secs = dur.as_secs();
                if total_secs < 60 {
                    format!("{total_secs}s")
                } else {
                    let mins = (total_secs + 59) / 60;
                    format!("{mins}m")
                }
            }
            None => {
                if self.is_water_goal_stopped() || self.is_stand_goal_stopped() {
                    "已达标".to_string()
                } else {
                    String::new()
                }
            }
        }
    }
}

fn archive_day_summary(history: &mut Vec<DaySummary>, daily: &DailyLog, settings: &Settings) {
    if daily.water_ml == 0 && daily.stand_count == 0 {
        return;
    }
    let summary = DaySummary {
        date: daily.date.clone(),
        water_ml: daily.water_ml,
        water_goal_ml: settings.daily_goal_ml,
        stand_count: daily.stand_count,
        stand_goal: settings.daily_stand_goal,
    };
    if let Some(existing) = history.iter_mut().find(|h| h.date == daily.date) {
        *existing = summary;
    } else {
        history.push(summary);
    }
    history.sort_by(|a, b| a.date.cmp(&b.date));
    if history.len() > 30 {
        let excess = history.len() - 30;
        history.drain(0..excess);
    }
}

pub fn format_countdown(dur: Duration) -> String {
    let secs = dur.as_secs();
    let m = secs / 60;
    let s = secs % 60;
    format!("{m:02}:{s:02}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_engine() -> ReminderEngine {
        let now = now_ts();
        let mut settings = Settings::default();
        settings.schedule_mode = ScheduleMode::AlwaysOn;
        ReminderEngine {
            settings,
            daily: DailyLog::today(),
            history: Vec::new(),
            paused: false,
            active_nudge: None,
            water_started_ts: now,
            stand_started_ts: now,
            water_snooze_until_ts: None,
            stand_snooze_until_ts: None,
            break_until_ts: None,
            paused_at_ts: None,
            paused_until_ts: None,
            schedule_override_date: None,
            last_tick_ts: now,
            was_idle_away: false,
        }
    }

    #[test]
    fn resume_after_cross_day_pause_never_exceeds_interval() {
        let now = now_ts();
        let mut engine = test_engine();
        // Simulate pausing last night (10 hours ago) before midnight rollover.
        engine.daily.date = "2000-01-01".to_string();
        engine.paused = true;
        engine.paused_at_ts = Some(now - 10 * 3600);
        engine.water_started_ts = now - 10 * 3600 - 600;
        engine.stand_started_ts = now - 10 * 3600 - 600;

        // Midnight rollover while still paused, then user clicks Resume in the morning.
        engine.ensure_today();
        engine.resume();

        let max_water = u64::from(engine.settings.water_interval_mins) * 60;
        let max_stand = u64::from(engine.settings.stand_interval_mins) * 60;
        assert!(engine.water_remaining().as_secs() <= max_water);
        assert!(engine.stand_remaining().as_secs() <= max_stand);
        assert!(engine.water_remaining().as_secs() >= max_water - 2);
        assert!(engine.stand_remaining().as_secs() >= max_stand - 2);
    }

    #[test]
    fn resume_clamps_started_ts_even_if_paused_at_predates_started_ts() {
        let now = now_ts();
        let mut engine = test_engine();
        engine.paused = true;
        engine.paused_at_ts = Some(now - 3600);
        engine.water_started_ts = now - 1000;
        engine.stand_started_ts = now - 1000;

        engine.resume();

        let max_water = u64::from(engine.settings.water_interval_mins) * 60;
        let max_stand = u64::from(engine.settings.stand_interval_mins) * 60;
        assert!(engine.water_remaining().as_secs() <= max_water);
        assert!(engine.stand_remaining().as_secs() <= max_stand);
    }

    #[test]
    fn goal_reached_stops_only_completed_timer_when_enabled() {
        let mut engine = test_engine();
        engine.settings.stop_when_goal_reached = true;
        engine.daily.water_ml = engine.settings.daily_goal_ml;

        assert!(engine.is_water_goal_stopped());
        assert!(!engine.is_water_timer_active());
        assert!(engine.is_stand_timer_active());
        assert_ne!(engine.tray_title(), "已达标");

        engine.daily.stand_count = engine.settings.daily_stand_goal;
        assert!(engine.is_stand_goal_stopped());
        assert!(!engine.is_stand_timer_active());
        assert_eq!(engine.tray_title(), "已达标");

        engine.settings.stop_when_goal_reached = false;
        assert!(engine.is_water_timer_active());
        assert!(engine.is_stand_timer_active());
    }

    #[test]
    fn auto_schedule_stops_at_midnight_and_resumes_at_eight() {
        let mut engine = test_engine();
        engine.settings.schedule_mode = ScheduleMode::Auto;

        assert_eq!(engine.schedule_status_at(0, 0), ScheduleStatus::NightSleep);
        assert_eq!(engine.schedule_status_at(0, 7 * 60 + 59), ScheduleStatus::NightSleep);
        assert_eq!(engine.schedule_status_at(0, 8 * 60), ScheduleStatus::Active);
        assert_eq!(engine.schedule_status_at(6, 23 * 60 + 59), ScheduleStatus::Active);
    }

    #[test]
    fn custom_schedule_respects_workdays_hours_lunch_and_override() {
        let mut engine = test_engine();
        engine.settings.schedule_mode = ScheduleMode::Custom;
        engine.settings.work_start_mins = 9 * 60;
        engine.settings.work_end_mins = 18 * 60 + 30;
        engine.settings.workdays = [true, true, true, true, true, false, false];
        engine.settings.lunch_break_enabled = true;
        engine.settings.lunch_start_mins = 12 * 60;
        engine.settings.lunch_end_mins = 13 * 60 + 30;

        // Monday before work, during work, lunch break, after work
        assert_eq!(engine.schedule_status_at(0, 8 * 60 + 30), ScheduleStatus::BeforeWork);
        assert_eq!(engine.schedule_status_at(0, 10 * 60), ScheduleStatus::Active);
        assert_eq!(engine.schedule_status_at(0, 12 * 60 + 15), ScheduleStatus::LunchBreak);
        assert_eq!(engine.schedule_status_at(0, 19 * 60), ScheduleStatus::AfterWork);
        // Saturday (weekday 5) is a rest day
        assert_eq!(engine.schedule_status_at(5, 10 * 60), ScheduleStatus::RestDay);

        // Temporary same-day override makes even Saturday active
        engine.schedule_override_date = Some(engine.daily.date.clone());
        assert_eq!(engine.schedule_status_at(5, 10 * 60), ScheduleStatus::Active);
    }

    #[test]
    fn idle_away_resets_stand_timer_without_spurious_nudge() {
        let now = now_ts();
        let mut engine = test_engine();
        engine.settings.idle_reset_stand = true;
        // Simulate sitting for 40 minutes already
        engine.stand_started_ts = now - 40 * 60;
        engine.last_tick_ts = now - 1;

        // User has been idle for 6 minutes (360s)
        engine.observe_idle(Some(360), now);
        assert!(engine.was_idle_away);
        assert_eq!(engine.stand_started_ts, now);

        // User returns and moves mouse (idle = 0s)
        engine.observe_idle(Some(0), now + 2);
        assert!(!engine.was_idle_away);
        assert_eq!(engine.stand_started_ts, now + 2);
    }

    #[test]
    fn recent_7_days_and_streak_track_history_and_today() {
        let mut engine = test_engine();
        let today = NaiveDate::parse_from_str(&engine.daily.date, "%Y-%m-%d").unwrap();
        let d1 = (today - ChronoDuration::days(1)).format("%Y-%m-%d").to_string();
        let d2 = (today - ChronoDuration::days(2)).format("%Y-%m-%d").to_string();
        engine.history.push(DaySummary {
            date: d2,
            water_ml: 1800,
            water_goal_ml: 1800,
            stand_count: 6,
            stand_goal: 8,
        });
        engine.history.push(DaySummary {
            date: d1,
            water_ml: 1200,
            water_goal_ml: 1800,
            stand_count: 8,
            stand_goal: 8,
        });
        // Before finishing today, streak reflects 2 consecutive completed days
        assert_eq!(engine.active_streak_days(), 2);

        // Once today reaches water goal, streak becomes 3
        engine.daily.water_ml = engine.settings.daily_goal_ml;
        assert_eq!(engine.active_streak_days(), 3);

        let days = engine.recent_7_days();
        assert_eq!(days.len(), 7);
        assert!(days[6].is_today);
        assert!(days[6].water_done);
        assert!(days[5].stand_done);
        assert!(days[4].water_done);
    }
}
