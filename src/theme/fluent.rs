use crate::core::storage::{AccentPreset, TableFelt, ThemeMode};
use iced::widget::{button, container};
use iced::{Background, Border, Color, Shadow, Theme, Vector};

#[derive(Debug, Clone, Copy)]
pub struct FluentPalette {
    pub is_dark: bool,
    pub mica_base: Color,
    pub mica_sidebar: Color,
    pub titlebar_bg: Color,
    pub surface: Color,
    pub surface_hover: Color,
    pub surface_pressed: Color,
    pub surface_subtle: Color,
    pub border: Color,
    pub border_strong: Color,
    pub text_primary: Color,
    pub text_secondary: Color,
    pub text_on_accent: Color,
    pub accent: Color,
    pub accent_hover: Color,
    pub accent_pressed: Color,
    pub close_hover_bg: Color,
    pub danger: Color,
    pub success: Color,
    pub shadow_color: Color,
}

impl FluentPalette {
    pub fn from(mode: ThemeMode, accent: AccentPreset) -> Self {
        let is_dark = matches!(mode, ThemeMode::Dark);
        let (acc, acc_hover, acc_pressed, on_acc) = accent_colors(accent, is_dark);

        if is_dark {
            Self {
                is_dark: true,
                mica_base: rgb(0x20, 0x20, 0x24),
                mica_sidebar: rgb(0x1B, 0x1D, 0x22),
                titlebar_bg: rgb(0x1B, 0x1D, 0x22),
                surface: rgb(0x2B, 0x2D, 0x33),
                surface_hover: rgb(0x34, 0x37, 0x3F),
                surface_pressed: rgb(0x26, 0x28, 0x2E),
                surface_subtle: rgba(0xFF, 0xFF, 0xFF, 0.055),
                border: rgba(0xFF, 0xFF, 0xFF, 0.08),
                border_strong: rgba(0xFF, 0xFF, 0xFF, 0.14),
                text_primary: rgb(0xFF, 0xFF, 0xFF),
                text_secondary: rgb(0xB8, 0xBF, 0xCC),
                text_on_accent: on_acc,
                accent: acc,
                accent_hover: acc_hover,
                accent_pressed: acc_pressed,
                close_hover_bg: rgb(0xC4, 0x2B, 0x1C),
                danger: rgb(0xFF, 0x6B, 0x6B),
                success: rgb(0x4C, 0xC3, 0x8A),
                shadow_color: rgba(0x00, 0x00, 0x00, 0.35),
            }
        } else {
            Self {
                is_dark: false,
                mica_base: rgb(0xF3, 0xF5, 0xF9),
                mica_sidebar: rgb(0xEC, 0xF1, 0xF7),
                titlebar_bg: rgb(0xEC, 0xF1, 0xF7),
                surface: rgb(0xFF, 0xFF, 0xFF),
                surface_hover: rgb(0xF8, 0xFA, 0xFC),
                surface_pressed: rgb(0xEE, 0xF2, 0xF6),
                surface_subtle: rgba(0x00, 0x00, 0x00, 0.045),
                border: rgba(0x00, 0x00, 0x00, 0.075),
                border_strong: rgba(0x00, 0x00, 0x00, 0.14),
                text_primary: rgb(0x1A, 0x1A, 0x1A),
                text_secondary: rgb(0x5C, 0x62, 0x6E),
                text_on_accent: on_acc,
                accent: acc,
                accent_hover: acc_hover,
                accent_pressed: acc_pressed,
                close_hover_bg: rgb(0xC4, 0x2B, 0x1C),
                danger: rgb(0xC4, 0x2B, 0x1C),
                success: rgb(0x0F, 0x7B, 0x0F),
                shadow_color: rgba(0x00, 0x00, 0x00, 0.07),
            }
        }
    }

    pub fn iced_theme(self) -> Theme {
        if self.is_dark {
            Theme::Dark
        } else {
            Theme::Light
        }
    }
}

pub fn accent_swatch(preset: AccentPreset) -> Color {
    match preset {
        AccentPreset::WindowsBlue => rgb(0x00, 0x67, 0xC0),
        AccentPreset::Iris => rgb(0x6B, 0x69, 0xD6),
        AccentPreset::Emerald => rgb(0x00, 0x8A, 0x5E),
        AccentPreset::Coral => rgb(0xD1, 0x34, 0x38),
        AccentPreset::Amber => rgb(0xCA, 0x50, 0x10),
    }
}

fn accent_colors(preset: AccentPreset, is_dark: bool) -> (Color, Color, Color, Color) {
    match (preset, is_dark) {
        (AccentPreset::WindowsBlue, false) => (
            rgb(0x00, 0x67, 0xC0),
            rgb(0x16, 0x74, 0xC8),
            rgb(0x00, 0x56, 0xA3),
            Color::WHITE,
        ),
        (AccentPreset::WindowsBlue, true) => (
            rgb(0x60, 0xCD, 0xFF),
            rgb(0x78, 0xD6, 0xFF),
            rgb(0x47, 0xB8, 0xEE),
            rgb(0x08, 0x14, 0x1E),
        ),
        (AccentPreset::Iris, false) => (
            rgb(0x63, 0x5F, 0xCE),
            rgb(0x73, 0x70, 0xD8),
            rgb(0x52, 0x4E, 0xB8),
            Color::WHITE,
        ),
        (AccentPreset::Iris, true) => (
            rgb(0xA6, 0xA4, 0xFF),
            rgb(0xB8, 0xB6, 0xFF),
            rgb(0x8E, 0x8C, 0xEE),
            rgb(0x12, 0x12, 0x26),
        ),
        (AccentPreset::Emerald, false) => (
            rgb(0x00, 0x83, 0x59),
            rgb(0x0D, 0x94, 0x68),
            rgb(0x00, 0x6E, 0x4A),
            Color::WHITE,
        ),
        (AccentPreset::Emerald, true) => (
            rgb(0x54, 0xD9, 0xA4),
            rgb(0x6E, 0xE2, 0xB3),
            rgb(0x3E, 0xC2, 0x8E),
            rgb(0x09, 0x1D, 0x14),
        ),
        (AccentPreset::Coral, false) => (
            rgb(0xC9, 0x32, 0x37),
            rgb(0xD8, 0x42, 0x47),
            rgb(0xAE, 0x26, 0x2A),
            Color::WHITE,
        ),
        (AccentPreset::Coral, true) => (
            rgb(0xFF, 0x84, 0x88),
            rgb(0xFF, 0x9A, 0x9D),
            rgb(0xEB, 0x6A, 0x6E),
            rgb(0x22, 0x0B, 0x0C),
        ),
        (AccentPreset::Amber, false) => (
            rgb(0xC6, 0x52, 0x12),
            rgb(0xD5, 0x62, 0x22),
            rgb(0xAA, 0x43, 0x0C),
            Color::WHITE,
        ),
        (AccentPreset::Amber, true) => (
            rgb(0xFF, 0xB5, 0x66),
            rgb(0xFF, 0xC4, 0x84),
            rgb(0xEE, 0x9D, 0x4A),
            rgb(0x21, 0x12, 0x04),
        ),
    }
}

pub fn felt_colors(felt: TableFelt) -> (Color, Color) {
    match felt {
        // Authentic Microsoft Solitaire Collection Classic Green Felt
        TableFelt::ClassicGreen => (rgb(0x1B, 0x72, 0x38), rgb(0x0E, 0x4D, 0x25)),
        TableFelt::DeepSlate => (rgb(0x24, 0x34, 0x47), rgb(0x14, 0x1E, 0x2A)),
        TableFelt::ClassicTeal => (rgb(0x12, 0x63, 0x68), rgb(0x09, 0x3E, 0x42)),
        TableFelt::DarkVelvet => (rgb(0x2B, 0x21, 0x3B), rgb(0x18, 0x12, 0x24)),
    }
}

pub const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::from_rgb(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0)
}

pub const fn rgba(r: u8, g: u8, b: u8, a: f32) -> Color {
    Color::from_rgba(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, a)
}

// ---------- Container styles ----------

pub fn mica_window_style(p: FluentPalette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(p.mica_sidebar)),
        text_color: Some(p.text_primary),
        border: Border {
            color: p.border_strong,
            width: 1.0,
            radius: 0.0.into(),
        },
        shadow: Shadow::default(),
    }
}

pub fn content_pane_style(p: FluentPalette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(p.mica_base)),
        text_color: Some(p.text_primary),
        border: Border {
            color: p.border,
            width: 1.0,
            radius: iced::border::Radius {
                top_left: 10.0,
                top_right: 0.0,
                bottom_right: 0.0,
                bottom_left: 0.0,
            },
        },
        shadow: Shadow::default(),
    }
}

pub fn fluent_card_style(p: FluentPalette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(p.surface)),
        text_color: Some(p.text_primary),
        border: Border {
            color: p.border,
            width: 1.0,
            radius: 8.0.into(),
        },
        shadow: Shadow {
            color: p.shadow_color,
            offset: Vector::new(0.0, 2.0),
            blur_radius: 8.0,
        },
    }
}

pub fn infobar_style(p: FluentPalette, is_error: bool) -> impl Fn(&Theme) -> container::Style {
    move |_| {
        let bg = if is_error {
            if p.is_dark {
                rgb(0x44, 0x22, 0x24)
            } else {
                rgb(0xFD, 0xE7, 0xE9)
            }
        } else if p.is_dark {
            rgb(0x1D, 0x35, 0x4A)
        } else {
            rgb(0xE8, 0xF3, 0xFC)
        };
        let border = if is_error { p.danger } else { p.accent };
        container::Style {
            background: Some(Background::Color(bg)),
            text_color: Some(p.text_primary),
            border: Border {
                color: border,
                width: 1.0,
                radius: 6.0.into(),
            },
            shadow: Shadow::default(),
        }
    }
}

// ---------- Button styles ----------

pub fn accent_button_style(p: FluentPalette) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let bg = match status {
            button::Status::Hovered => p.accent_hover,
            button::Status::Pressed => p.accent_pressed,
            _ => p.accent,
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: p.text_on_accent,
            border: Border {
                color: rgba(0x00, 0x00, 0x00, 0.10),
                width: 1.0,
                radius: 6.0.into(),
            },
            shadow: Shadow {
                color: rgba(0x00, 0x00, 0x00, 0.12),
                offset: Vector::new(0.0, 1.0),
                blur_radius: 3.0,
            },
        }
    }
}

pub fn standard_button_style(p: FluentPalette) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let bg = match status {
            button::Status::Hovered => p.surface_hover,
            button::Status::Pressed => p.surface_pressed,
            _ => p.surface,
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: p.text_primary,
            border: Border {
                color: p.border_strong,
                width: 1.0,
                radius: 6.0.into(),
            },
            shadow: Shadow::default(),
        }
    }
}

pub fn subtle_button_style(p: FluentPalette) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let bg = match status {
            button::Status::Hovered => Some(Background::Color(p.surface_subtle)),
            button::Status::Pressed => Some(Background::Color(p.border)),
            _ => None,
        };
        button::Style {
            background: bg,
            text_color: p.text_primary,
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 6.0.into(),
            },
            shadow: Shadow::default(),
        }
    }
}

pub fn nav_item_style(
    p: FluentPalette,
    active: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let bg = if active {
            Some(Background::Color(p.surface))
        } else {
            match status {
                button::Status::Hovered => Some(Background::Color(p.surface_subtle)),
                button::Status::Pressed => Some(Background::Color(p.border)),
                _ => None,
            }
        };
        button::Style {
            background: bg,
            text_color: p.text_primary,
            border: Border {
                color: if active { p.border } else { Color::TRANSPARENT },
                width: if active { 1.0 } else { 0.0 },
                radius: 6.0.into(),
            },
            shadow: if active {
                Shadow {
                    color: p.shadow_color,
                    offset: Vector::new(0.0, 1.0),
                    blur_radius: 3.0,
                }
            } else {
                Shadow::default()
            },
        }
    }
}

pub fn titlebar_button_style(
    p: FluentPalette,
    is_close: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| match status {
        button::Status::Hovered => button::Style {
            background: Some(Background::Color(if is_close {
                p.close_hover_bg
            } else {
                p.surface_subtle
            })),
            text_color: if is_close {
                Color::WHITE
            } else {
                p.text_primary
            },
            border: Border::default(),
            shadow: Shadow::default(),
        },
        button::Status::Pressed => button::Style {
            background: Some(Background::Color(if is_close {
                rgb(0xA6, 0x20, 0x14)
            } else {
                p.border
            })),
            text_color: if is_close {
                Color::WHITE
            } else {
                p.text_primary
            },
            border: Border::default(),
            shadow: Shadow::default(),
        },
        _ => button::Style {
            background: None,
            text_color: p.text_primary,
            border: Border::default(),
            shadow: Shadow::default(),
        },
    }
}

pub fn acrylic_hero_button_style() -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let bg = match status {
            button::Status::Hovered => rgba(0xFF, 0xFF, 0xFF, 0.30),
            button::Status::Pressed => rgba(0xFF, 0xFF, 0xFF, 0.18),
            _ => rgba(0xFF, 0xFF, 0xFF, 0.22),
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: Color::WHITE,
            border: Border {
                color: rgba(0xFF, 0xFF, 0xFF, 0.38),
                width: 1.0,
                radius: 6.0.into(),
            },
            shadow: Shadow::default(),
        }
    }
}

pub fn felt_action_button_style(
    highlighted: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let (bg, text_color, border_color) = if highlighted {
            let c = match status {
                button::Status::Hovered => rgb(0x28, 0x8D, 0xE6),
                button::Status::Pressed => rgb(0x00, 0x5B, 0xAA),
                _ => rgb(0x00, 0x72, 0xD6),
            };
            (c, Color::WHITE, rgba(0xFF, 0xFF, 0xFF, 0.25))
        } else {
            let c = match status {
                button::Status::Hovered => rgba(0xFF, 0xFF, 0xFF, 0.18),
                button::Status::Pressed => rgba(0xFF, 0xFF, 0xFF, 0.10),
                _ => rgba(0x00, 0x00, 0x00, 0.26),
            };
            (c, Color::WHITE, rgba(0xFF, 0xFF, 0xFF, 0.18))
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color,
            border: Border {
                color: border_color,
                width: 1.0,
                radius: 6.0.into(),
            },
            shadow: Shadow::default(),
        }
    }
}

pub fn dark_pill_button_style(active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let (bg, text_color, border) = if active {
            (
                rgb(0x45, 0x99, 0xE8),
                Color::WHITE,
                rgba(0xFF, 0xFF, 0xFF, 0.22),
            )
        } else {
            let c = match status {
                button::Status::Hovered => rgba(0xFF, 0xFF, 0xFF, 0.12),
                button::Status::Pressed => rgba(0xFF, 0xFF, 0xFF, 0.08),
                _ => rgba(0xFF, 0xFF, 0xFF, 0.05),
            };
            (c, rgb(0xE2, 0xE8, 0xF0), rgba(0xFF, 0xFF, 0xFF, 0.10))
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color,
            border: Border {
                color: border,
                width: 1.0,
                radius: 6.0.into(),
            },
            shadow: Shadow::default(),
        }
    }
}
