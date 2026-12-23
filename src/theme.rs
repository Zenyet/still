use cpui::{Color, Theme};

/// Custom semantic palette for Still — pure neutral Light & Dark tokens (zero bluish cast).
/// Inspired by Apple macOS Sequoia/Sonoma native surfaces, Braun, and Linear.
#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub is_dark: bool,
    pub bg: Color,
    pub surface: Color,
    pub surface_hover: Color,
    pub divider: Color,
    pub border: Color,
    pub text_primary: Color,
    pub text_secondary: Color,
    pub text_tertiary: Color,
    pub water: Color,
    pub water_soft: Color,
    pub water_track: Color,
    pub stand: Color,
    pub stand_soft: Color,
    pub stand_track: Color,
    pub active_dot: Color,
    pub paused_dot: Color,
}

impl Palette {
    pub fn from_theme(theme: &Theme) -> Self {
        if theme.is_dark() {
            Self::dark()
        } else {
            Self::light()
        }
    }

    pub fn light() -> Self {
        Self {
            is_dark: false,
            bg: Color::hex(0xFAFAFA),
            surface: Color::hex(0xFFFFFF),
            surface_hover: Color::hex(0xEFEFEF),
            divider: Color::hex(0xEAEAEA),
            border: Color::hex(0xDCDCDC),
            text_primary: Color::hex(0x171717),
            text_secondary: Color::hex(0x525252),
            text_tertiary: Color::hex(0x6E6E6E),
            water: Color::hex(0x247B8E),
            water_soft: Color::hex(0x247B8E).alpha(0.11),
            water_track: Color::hex(0xE8E8E8),
            stand: Color::hex(0x9E6B3B),
            stand_soft: Color::hex(0x9E6B3B).alpha(0.11),
            stand_track: Color::hex(0xEBE8E4),
            active_dot: Color::hex(0x2F8F6B),
            paused_dot: Color::hex(0xA3A3A3),
        }
    }

    pub fn dark() -> Self {
        // Pure neutral carbon/graphite — strictly R == G == B on all neutral surfaces, zero blue tint.
        Self {
            is_dark: true,
            bg: Color::hex(0x181818),
            surface: Color::hex(0x212121),
            surface_hover: Color::hex(0x2B2B2B),
            divider: Color::hex(0x2A2A2A),
            border: Color::hex(0x363636),
            text_primary: Color::hex(0xF2F2F2),
            text_secondary: Color::hex(0xADADAD),
            text_tertiary: Color::hex(0x8A8A8A),
            water: Color::hex(0x4EA6BA),
            water_soft: Color::hex(0x4EA6BA).alpha(0.16),
            water_track: Color::hex(0x2C2C2C),
            stand: Color::hex(0xD09A64),
            stand_soft: Color::hex(0xD09A64).alpha(0.16),
            stand_track: Color::hex(0x2E2A26),
            active_dot: Color::hex(0x4BB68E),
            paused_dot: Color::hex(0x666666),
        }
    }
}

/// Builds Still's tailored CPUI Light Theme (macOS pill controls + pure neutrals).
pub fn light_theme() -> Theme {
    let p = Palette::light();
    Theme {
        background: p.bg,
        foreground: p.text_primary,
        surface: p.surface,
        muted: p.surface_hover,
        muted_foreground: p.text_secondary,
        border: p.border,
        border_strong: Color::hex(0xC6C6C6),
        accent: Color::hex(0x007AFF),
        accent_hover: Color::hex(0x0066D6),
        accent_active: Color::hex(0x0052AD),
        accent_foreground: Color::hex(0xFFFFFF),
        secondary: Color::hex(0xEDEDED),
        secondary_foreground: p.text_primary,
        danger: Color::hex(0xC23B3B),
        danger_hover: Color::hex(0xA62F2F),
        danger_active: Color::hex(0x8B2525),
        danger_foreground: Color::hex(0xFFFFFF),
        ring: p.water.alpha(0.30),
        selection: p.water.alpha(0.18),
        radius_sm: 12.0,
        radius: 14.0,
        radius_lg: 18.0,
        control_height_sm: 24.0,
        control_height: 28.0,
        control_height_lg: 34.0,
        row_height: 26.0,
        spacing: 8.0,
        motion: 0.12,
        ..Theme::light().with_font_size(13.0)
    }
}

/// Builds Still's tailored CPUI Dark Theme (pure neutral graphite, zero blue cast, pill controls).
pub fn dark_theme() -> Theme {
    let p = Palette::dark();
    Theme {
        background: p.bg,
        foreground: p.text_primary,
        surface: p.surface,
        muted: p.surface_hover,
        muted_foreground: p.text_secondary,
        border: p.border,
        border_strong: Color::hex(0x484848),
        accent: Color::hex(0x0A84FF),
        accent_hover: Color::hex(0x2B95FF),
        accent_active: Color::hex(0x006FE0),
        accent_foreground: Color::hex(0xFFFFFF),
        secondary: Color::hex(0x2B2B2B),
        secondary_foreground: p.text_primary,
        danger: Color::hex(0xDF5A5A),
        danger_hover: Color::hex(0xE87171),
        danger_active: Color::hex(0xC94444),
        danger_foreground: Color::hex(0x111111),
        ring: p.water.alpha(0.34),
        selection: p.water.alpha(0.22),
        radius_sm: 12.0,
        radius: 14.0,
        radius_lg: 18.0,
        control_height_sm: 24.0,
        control_height: 28.0,
        control_height_lg: 34.0,
        row_height: 26.0,
        spacing: 8.0,
        motion: 0.12,
        ..Theme::dark().with_font_size(13.0)
    }
}
