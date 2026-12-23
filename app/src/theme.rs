use iced::font::{Family, Weight};
use iced::widget::{button, container, text_input};
use iced::{Background, Border, Color, Font, Shadow, Theme};
use std::sync::atomic::{AtomicBool, Ordering};

/// Global runtime Dark/Light mode flag. Defaults to `true` (Dark Mode).
static IS_DARK: AtomicBool = AtomicBool::new(true);

pub fn is_dark() -> bool {
    IS_DARK.load(Ordering::Relaxed)
}

pub fn set_dark(dark: bool) {
    IS_DARK.store(dark, Ordering::Relaxed);
}

pub fn toggle_mode() -> bool {
    let next = !is_dark();
    set_dark(next);
    next
}

/// Centralized color schema — edit `DARK_THEME` or `LIGHT_THEME` below to re-theme the app.
#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub bg_canvas: Color,
    pub bg_surface: Color,
    pub bg_elevated: Color,
    pub bg_hover: Color,
    pub bg_ink: Color,
    pub bg_ghost_vector: Color,

    pub glass_fill: Color,
    pub border_subtle: Color,
    pub border_strong: Color,

    pub text_primary: Color,
    pub text_secondary: Color,
    pub text_muted: Color,
    pub text_on_accent: Color,
    pub text_on_ink: Color,

    pub accent: Color,
    pub accent_bright: Color,
    pub info: Color,
    pub success: Color,
    pub warning: Color,
    pub danger: Color,

    // --- Colored WANTED Poster tokens ---
    pub poster_paper: Color,
    pub poster_panel: Color,
    pub poster_ink: Color,
    pub poster_muted: Color,
    pub poster_crimson: Color,
}

/// Default Dark Mode — crisp obsidian studio × Vectorheart signal crimson.
pub const DARK_THEME: Palette = Palette {
    bg_canvas: Color::from_rgb(0.051, 0.059, 0.075),       // #0D0F13
    bg_surface: Color::from_rgb(0.082, 0.094, 0.122),      // #15181F
    bg_elevated: Color::from_rgb(0.114, 0.133, 0.173),     // #1D222C
    bg_hover: Color::from_rgb(0.149, 0.173, 0.220),        // #262C38
    bg_ink: Color::from_rgb(0.949, 0.949, 0.933),          // #F2F2EE
    bg_ghost_vector: Color::from_rgb(0.106, 0.122, 0.157), // #1B1F28

    glass_fill: Color::from_rgba(0.059, 0.067, 0.086, 0.96),
    border_subtle: Color::from_rgb(0.165, 0.188, 0.235),   // #2A303C
    border_strong: Color::from_rgb(0.278, 0.314, 0.384),   // #475062

    text_primary: Color::from_rgb(0.957, 0.961, 0.969),    // #F4F5F7
    text_secondary: Color::from_rgb(0.690, 0.714, 0.765),  // #B0B6C3
    text_muted: Color::from_rgb(0.486, 0.518, 0.580),      // #7C8494
    text_on_accent: Color::from_rgb(1.000, 1.000, 1.000),  // #FFFFFF
    text_on_ink: Color::from_rgb(0.067, 0.075, 0.094),     // #111318

    accent: Color::from_rgb(0.910, 0.176, 0.220),          // #E82D38
    accent_bright: Color::from_rgb(1.000, 0.278, 0.322),   // #FF4752
    info: Color::from_rgb(0.329, 0.710, 0.980),            // #54B5FA
    success: Color::from_rgb(0.188, 0.820, 0.345),         // #30D158
    warning: Color::from_rgb(0.961, 0.651, 0.137),         // #F5A623
    danger: Color::from_rgb(1.000, 0.322, 0.365),          // #FF525D

    poster_paper: Color::from_rgb(0.961, 0.941, 0.898),    // #F5F0E5 (warm colored paper)
    poster_panel: Color::from_rgb(0.918, 0.890, 0.831),    // #EAE3D4
    poster_ink: Color::from_rgb(0.094, 0.094, 0.106),      // #18181B
    poster_muted: Color::from_rgb(0.322, 0.310, 0.294),    // #524F4B
    poster_crimson: Color::from_rgb(0.784, 0.118, 0.169),  // #C81E2B
};

/// Light Mode — bone-paper Vectorheart × Swiss poster palette.
pub const LIGHT_THEME: Palette = Palette {
    bg_canvas: Color::from_rgb(0.9608, 0.9608, 0.9529),    // #F5F5F3
    bg_surface: Color::from_rgb(1.000, 1.000, 1.000),      // #FFFFFF
    bg_elevated: Color::from_rgb(0.925, 0.925, 0.910),     // #ECECE8
    bg_hover: Color::from_rgb(0.886, 0.886, 0.867),        // #E2E2DD
    bg_ink: Color::from_rgb(0.118, 0.122, 0.133),          // #1E1F22
    bg_ghost_vector: Color::from_rgb(0.902, 0.910, 0.922), // #E6E8EB

    glass_fill: Color::from_rgba(0.9608, 0.9608, 0.9529, 0.97),
    border_subtle: Color::from_rgb(0.831, 0.835, 0.808),   // #D4D5CE
    border_strong: Color::from_rgb(0.118, 0.122, 0.133),   // #1E1F22

    text_primary: Color::from_rgb(0.086, 0.090, 0.102),    // #16171A
    text_secondary: Color::from_rgb(0.282, 0.294, 0.322),  // #484B52
    text_muted: Color::from_rgb(0.420, 0.439, 0.478),      // #6B707A
    text_on_accent: Color::from_rgb(1.000, 1.000, 1.000),  // #FFFFFF
    text_on_ink: Color::from_rgb(0.9608, 0.9608, 0.9529),  // #F5F5F3

    accent: Color::from_rgb(0.8784, 0.1490, 0.1922),       // #E02631
    accent_bright: Color::from_rgb(0.957, 0.184, 0.231),   // #F42F3B
    info: Color::from_rgb(0.118, 0.122, 0.133),            // #1E1F22
    success: Color::from_rgb(0.055, 0.624, 0.341),         // #0E9F57
    warning: Color::from_rgb(0.788, 0.478, 0.000),         // #C97A00
    danger: Color::from_rgb(0.761, 0.063, 0.141),          // #C21024

    poster_paper: Color::from_rgb(0.973, 0.953, 0.914),    // #F8F3E9
    poster_panel: Color::from_rgb(0.922, 0.894, 0.835),    // #EBE4D5
    poster_ink: Color::from_rgb(0.094, 0.094, 0.106),      // #18181B
    poster_muted: Color::from_rgb(0.322, 0.310, 0.294),    // #524F4B
    poster_crimson: Color::from_rgb(0.784, 0.118, 0.169),  // #C81E2B
};

/// Returns the currently active palette (Dark Mode by default, toggleable on the fly).
pub fn palette() -> Palette {
    if is_dark() {
        DARK_THEME
    } else {
        LIGHT_THEME
    }
}

/// Editorial Serif + Swiss Sans + Technical Mono font system (IBM Plex super-family).
pub mod fonts {
    use super::{Family, Font, Weight};

    pub const SERIF_BOLD: Font = Font {
        family: Family::Name("IBM Plex Serif"),
        weight: Weight::Bold,
        ..Font::DEFAULT
    };

    pub const SERIF_SEMIBOLD: Font = Font {
        family: Family::Name("IBM Plex Serif"),
        weight: Weight::Semibold,
        ..Font::DEFAULT
    };

    pub const SANS: Font = Font {
        family: Family::Name("IBM Plex Sans"),
        weight: Weight::Normal,
        ..Font::DEFAULT
    };

    pub const SANS_MEDIUM: Font = Font {
        family: Family::Name("IBM Plex Sans"),
        weight: Weight::Medium,
        ..Font::DEFAULT
    };

    pub const SANS_SEMIBOLD: Font = Font {
        family: Family::Name("IBM Plex Sans"),
        weight: Weight::Semibold,
        ..Font::DEFAULT
    };

    pub const SANS_BOLD: Font = Font {
        family: Family::Name("IBM Plex Sans"),
        weight: Weight::Bold,
        ..Font::DEFAULT
    };

    pub const MONO: Font = Font {
        family: Family::Name("IBM Plex Mono"),
        weight: Weight::Medium,
        ..Font::DEFAULT
    };

    pub const MONO_BOLD: Font = Font {
        family: Family::Name("IBM Plex Mono"),
        weight: Weight::Bold,
        ..Font::DEFAULT
    };
}

pub mod radius {
    pub const SM: f32 = 2.0;
    pub const MD: f32 = 4.0;
    pub const LG: f32 = 6.0;
    pub const PILL: f32 = 999.0;
}

pub mod spacing {
    pub const XS: f32 = 4.0;
    pub const SM: f32 = 8.0;
    pub const MD: f32 = 12.0;
    pub const LG: f32 = 16.0;
    pub const XL: f32 = 24.0;
    pub const XXL: f32 = 36.0;
}

/// Generous, readable typographic scale (larger serif headings for effortless legibility).
pub mod type_scale {
    pub const HERO: u32 = 60;
    pub const TITLE_LG: u32 = 34;
    pub const TITLE_MD: u32 = 28;
    pub const TITLE_SM: u32 = 22;
    pub const NAV: u32 = 15;
    pub const BODY: u32 = 15;
    pub const CALLOUT: u32 = 14;
    pub const CAPTION: u32 = 12;
    pub const MICRO: u32 = 11;
}

pub fn with_alpha(color: Color, alpha: f32) -> Color {
    Color {
        a: alpha.clamp(0.0, 1.0),
        ..color
    }
}

pub fn mix(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: a.a + (b.a - a.a) * t,
    }
}

// --- Shared Container Styles (Dynamic Dark/Light) ---

pub fn canvas_style(_theme: &Theme) -> container::Style {
    let p = palette();
    container::Style {
        background: Some(Background::Color(p.bg_canvas)),
        text_color: Some(p.text_primary),
        ..Default::default()
    }
}

pub fn card_style(_theme: &Theme) -> container::Style {
    let p = palette();
    container::Style {
        background: Some(Background::Color(p.bg_surface)),
        border: Border {
            color: p.border_strong,
            width: 1.5,
            radius: radius::MD.into(),
        },
        shadow: Shadow::default(),
        text_color: Some(p.text_primary),
        ..Default::default()
    }
}

pub fn elevated_card_style(_theme: &Theme) -> container::Style {
    let p = palette();
    container::Style {
        background: Some(Background::Color(p.bg_elevated)),
        border: Border {
            color: p.border_subtle,
            width: 1.0,
            radius: radius::MD.into(),
        },
        text_color: Some(p.text_primary),
        ..Default::default()
    }
}

pub fn ink_block_style(_theme: &Theme) -> container::Style {
    let p = palette();
    container::Style {
        background: Some(Background::Color(p.bg_ink)),
        border: Border {
            color: p.bg_ink,
            width: 1.0,
            radius: radius::SM.into(),
        },
        text_color: Some(p.text_on_ink),
        ..Default::default()
    }
}

pub fn media_stage_style(accent: Color) -> impl Fn(&Theme) -> container::Style {
    move |_theme: &Theme| {
        let p = palette();
        container::Style {
            background: Some(Background::Color(p.bg_surface)),
            border: Border {
                color: accent,
                width: 1.5,
                radius: radius::MD.into(),
            },
            shadow: Shadow::default(),
            ..Default::default()
        }
    }
}

pub fn banner_style(tint: Color) -> impl Fn(&Theme) -> container::Style {
    move |_theme: &Theme| {
        let p = palette();
        container::Style {
            background: Some(Background::Color(with_alpha(tint, 0.12))),
            border: Border {
                color: tint,
                width: 1.5,
                radius: radius::SM.into(),
            },
            text_color: Some(p.text_primary),
            ..Default::default()
        }
    }
}

// --- Shared Button Styles ---

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonVariant {
    #[default]
    Solid,
    Soft,
    Outline,
    Ghost,
    Danger,
}

pub fn button_style(variant: ButtonVariant) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme: &Theme, status: button::Status| {
        let p = palette();
        let base = match variant {
            ButtonVariant::Solid => button::Style {
                snap: true,
                background: Some(Background::Color(p.accent)),
                border: Border {
                    color: p.accent,
                    width: 1.5,
                    radius: radius::SM.into(),
                },
                text_color: p.text_on_accent,
                shadow: Shadow::default(),
            },
            ButtonVariant::Soft => button::Style {
                snap: true,
                background: Some(Background::Color(p.bg_ink)),
                border: Border {
                    color: p.bg_ink,
                    width: 1.5,
                    radius: radius::SM.into(),
                },
                text_color: p.text_on_ink,
                shadow: Shadow::default(),
            },
            ButtonVariant::Outline => button::Style {
                snap: true,
                background: Some(Background::Color(p.bg_surface)),
                border: Border {
                    color: p.border_strong,
                    width: 1.5,
                    radius: radius::SM.into(),
                },
                text_color: p.text_primary,
                shadow: Shadow::default(),
            },
            ButtonVariant::Ghost => button::Style {
                snap: true,
                background: Some(Background::Color(Color::TRANSPARENT)),
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 1.0,
                    radius: radius::SM.into(),
                },
                text_color: p.text_secondary,
                shadow: Shadow::default(),
            },
            ButtonVariant::Danger => button::Style {
                snap: true,
                background: Some(Background::Color(with_alpha(p.danger, 0.12))),
                border: Border {
                    color: p.danger,
                    width: 1.5,
                    radius: radius::SM.into(),
                },
                text_color: p.danger,
                shadow: Shadow::default(),
            },
        };

        match status {
            button::Status::Active => base,
            button::Status::Hovered => match variant {
                ButtonVariant::Solid => button::Style {
                    background: Some(Background::Color(p.accent_bright)),
                    border: Border {
                        color: p.accent_bright,
                        ..base.border
                    },
                    ..base
                },
                ButtonVariant::Soft => button::Style {
                    background: Some(Background::Color(p.accent)),
                    border: Border {
                        color: p.accent,
                        ..base.border
                    },
                    text_color: p.text_on_accent,
                    ..base
                },
                ButtonVariant::Outline => button::Style {
                    background: Some(Background::Color(p.bg_hover)),
                    border: Border {
                        color: p.accent,
                        ..base.border
                    },
                    ..base
                },
                ButtonVariant::Ghost => button::Style {
                    background: Some(Background::Color(p.bg_elevated)),
                    text_color: p.text_primary,
                    ..base
                },
                ButtonVariant::Danger => button::Style {
                    background: Some(Background::Color(p.danger)),
                    text_color: p.text_on_accent,
                    ..base
                },
            },
            button::Status::Pressed => button::Style {
                background: Some(Background::Color(mix(p.accent, Color::BLACK, 0.15))),
                border: Border {
                    color: p.accent,
                    ..base.border
                },
                text_color: p.text_on_accent,
                ..base
            },
            button::Status::Disabled => button::Style {
                background: Some(Background::Color(p.bg_elevated)),
                border: Border {
                    color: p.border_subtle,
                    ..base.border
                },
                text_color: p.text_muted,
                ..base
            },
        }
    }
}

pub fn index_row_button_style(accent: Color) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme: &Theme, status: button::Status| {
        let p = palette();
        match status {
            button::Status::Active => button::Style {
                snap: true,
                background: Some(Background::Color(with_alpha(p.bg_surface, 0.72))),
                border: Border {
                    color: p.border_subtle,
                    width: 1.0,
                    radius: radius::MD.into(),
                },
                text_color: p.text_primary,
                shadow: Shadow::default(),
            },
            button::Status::Hovered => button::Style {
                snap: true,
                background: Some(Background::Color(p.bg_elevated)),
                border: Border {
                    color: accent,
                    width: 1.5,
                    radius: radius::MD.into(),
                },
                text_color: p.text_primary,
                shadow: Shadow::default(),
            },
            button::Status::Pressed => button::Style {
                snap: true,
                background: Some(Background::Color(p.bg_hover)),
                border: Border {
                    color: p.accent,
                    width: 1.5,
                    radius: radius::MD.into(),
                },
                text_color: p.text_primary,
                shadow: Shadow::default(),
            },
            button::Status::Disabled => button::Style {
                snap: true,
                background: Some(Background::Color(Color::TRANSPARENT)),
                border: Border::default(),
                text_color: p.text_muted,
                shadow: Shadow::default(),
            },
        }
    }
}

pub fn input_style(_theme: &Theme, status: text_input::Status) -> text_input::Style {
    let p = palette();
    let base = text_input::Style {
        background: Background::Color(p.bg_canvas),
        border: Border {
            color: p.border_subtle,
            width: 1.5,
            radius: radius::SM.into(),
        },
        icon: p.text_secondary,
        placeholder: p.text_muted,
        value: p.text_primary,
        selection: with_alpha(p.accent, 0.25),
    };

    match status {
        text_input::Status::Hovered { .. } => text_input::Style {
            border: Border {
                color: p.border_strong,
                ..base.border
            },
            ..base
        },
        text_input::Status::Focused { .. } => text_input::Style {
            background: Background::Color(p.bg_surface),
            border: Border {
                color: p.accent,
                width: 2.0,
                radius: radius::SM.into(),
            },
            ..base
        },
        text_input::Status::Disabled => text_input::Style {
            background: Background::Color(p.bg_elevated),
            value: p.text_muted,
            ..base
        },
        text_input::Status::Active => base,
    }
}
