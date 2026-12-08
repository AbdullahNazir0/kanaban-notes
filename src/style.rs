use iced::widget::{button, checkbox, container, text_input};
use iced::{Background, Border, Color, Theme};

use crate::model::{NoteColor, Priority};

// shadcn-like zinc tokens
pub fn zinc_50() -> Color {
    Color::from_rgb(0.980, 0.980, 0.980) // #fafafa
}
pub fn zinc_100() -> Color {
    Color::from_rgb(0.957, 0.957, 0.961) // #f4f4f5
}
pub fn zinc_200() -> Color {
    Color::from_rgb(0.894, 0.894, 0.906) // #e4e4e7
}
pub fn zinc_300() -> Color {
    Color::from_rgb(0.831, 0.831, 0.847) // #d4d4d8
}
pub fn zinc_400() -> Color {
    Color::from_rgb(0.631, 0.631, 0.671) // #a1a1aa
}
pub fn zinc_500() -> Color {
    Color::from_rgb(0.443, 0.443, 0.475) // #71717a
}
pub fn zinc_700() -> Color {
    Color::from_rgb(0.247, 0.247, 0.275) // #3f3f46
}
pub fn zinc_900() -> Color {
    Color::from_rgb(0.094, 0.094, 0.106) // #18181b
}
pub fn white() -> Color {
    Color::WHITE
}
pub fn rose_50() -> Color {
    Color::from_rgb(1.0, 0.945, 0.949)
}
pub fn rose_600() -> Color {
    Color::from_rgb(0.882, 0.106, 0.278)
}

pub fn ink() -> Color {
    zinc_900()
}
pub fn muted_ink() -> Color {
    zinc_500()
}

pub fn accent(color: NoteColor) -> Color {
    let [r, g, b] = color.accent_rgb();
    Color::from_rgb(r, g, b)
}

pub fn accent_soft(color: NoteColor) -> Color {
    let [r, g, b] = color.accent_rgb();
    Color::from_rgba(r, g, b, 0.14)
}

pub fn priority_color(p: Priority) -> Color {
    match p {
        Priority::Low => Color::from_rgb(0.133, 0.773, 0.369), // emerald-500
        Priority::Medium => Color::from_rgb(0.918, 0.702, 0.031), // amber-500
        Priority::High => Color::from_rgb(0.976, 0.451, 0.086), // orange-500
        Priority::Urgent => rose_600(),
    }
}

pub fn priority_soft(p: Priority) -> Color {
    let c = priority_color(p);
    Color::from_rgba(c.r, c.g, c.b, 0.12)
}

pub fn note_bg(color: NoteColor, overdue: bool) -> Color {
    let [r, g, b] = color.fill_rgb();
    if overdue {
        Color::from_rgb(
            (r * 0.85 + 0.15).min(1.0),
            (g * 0.75).min(1.0),
            (b * 0.75).min(1.0),
        )
    } else {
        Color::from_rgb(r, g, b)
    }
}

pub fn note_header_bg(color: NoteColor, overdue: bool) -> Color {
    let base = note_bg(color, overdue);
    Color::from_rgb(
        (base.r * 0.92).clamp(0.0, 1.0),
        (base.g * 0.92).clamp(0.0, 1.0),
        (base.b * 0.92).clamp(0.0, 1.0),
    )
}

pub fn sticky_shell(color: NoteColor, overdue: bool) -> impl Fn(&Theme) -> container::Style {
    let accent_c = accent(color);
    let bg = note_bg(color, overdue);
    move |_theme: &Theme| container::Style {
        background: Some(Background::Color(bg)),
        text_color: Some(zinc_900()),
        border: Border {
            color: if overdue {
                Color::from_rgba(rose_600().r, rose_600().g, rose_600().b, 0.45)
            } else {
                Color::from_rgba(accent_c.r, accent_c.g, accent_c.b, 0.45)
            },
            width: 1.0,
            radius: 16.0.into(),
        },
        ..container::Style::default()
    }
}

pub fn sticky_header(color: NoteColor, overdue: bool) -> impl Fn(&Theme) -> container::Style {
    let bg = note_header_bg(color, overdue);
    move |_theme: &Theme| container::Style {
        background: Some(Background::Color(bg)),
        text_color: Some(zinc_900()),
        ..container::Style::default()
    }
}

pub fn accent_bar(color: NoteColor) -> impl Fn(&Theme) -> container::Style {
    move |_theme: &Theme| container::Style {
        background: Some(Background::Color(accent(color))),
        border: Border {
            radius: 16.0.into(),
            ..Border::default()
        },
        ..container::Style::default()
    }
}

pub fn section_label(_theme: &Theme) -> iced::widget::text::Style {
    iced::widget::text::Style {
        color: Some(zinc_500()),
    }
}

pub fn overview_bg(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(zinc_50())),
        text_color: Some(zinc_900()),
        ..container::Style::default()
    }
}

pub fn badge(fg: Color, bg: Color) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme: &Theme, status: button::Status| {
        let background = match status {
            button::Status::Hovered | button::Status::Pressed => {
                Color::from_rgba(bg.r, bg.g, bg.b, (bg.a + 0.08).min(1.0))
            }
            _ => bg,
        };
        button::Style {
            background: Some(Background::Color(background)),
            text_color: fg,
            border: Border {
                color: Color::from_rgba(fg.r, fg.g, fg.b, 0.18),
                width: 1.0,
                radius: 999.0.into(),
            },
            ..button::Style::default()
        }
    }
}

pub fn ghost_button(_theme: &Theme, status: button::Status) -> button::Style {
    let (bg, fg) = match status {
        button::Status::Hovered => (zinc_100(), zinc_900()),
        button::Status::Pressed => (zinc_200(), zinc_900()),
        _ => (Color::TRANSPARENT, zinc_500()),
    };
    button::Style {
        background: Some(Background::Color(bg)),
        text_color: fg,
        border: Border {
            radius: 10.0.into(),
            ..Border::default()
        },
        ..button::Style::default()
    }
}

pub fn primary_button(_theme: &Theme, status: button::Status) -> button::Style {
    let bg = match status {
        button::Status::Hovered => zinc_700(),
        button::Status::Pressed => zinc_900(),
        _ => zinc_900(),
    };
    button::Style {
        background: Some(Background::Color(bg)),
        text_color: white(),
        border: Border {
            radius: 10.0.into(),
            ..Border::default()
        },
        ..button::Style::default()
    }
}

pub fn outline_button(_theme: &Theme, status: button::Status) -> button::Style {
    let bg = match status {
        button::Status::Hovered => zinc_100(),
        button::Status::Pressed => zinc_200(),
        _ => white(),
    };
    button::Style {
        background: Some(Background::Color(bg)),
        text_color: zinc_900(),
        border: Border {
            color: zinc_200(),
            width: 1.0,
            radius: 10.0.into(),
        },
        ..button::Style::default()
    }
}

pub fn field(_theme: &Theme, status: text_input::Status) -> text_input::Style {
    let border_color = match status {
        text_input::Status::Focused { .. } => zinc_900(),
        text_input::Status::Hovered => zinc_300(),
        text_input::Status::Disabled => zinc_200(),
        text_input::Status::Active => Color::from_rgba(0.094, 0.094, 0.106, 0.18),
    };
    text_input::Style {
        background: Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.72)),
        border: Border {
            color: border_color,
            width: 1.0,
            radius: 10.0.into(),
        },
        icon: zinc_500(),
        placeholder: zinc_400(),
        value: zinc_900(),
        selection: Color::from_rgba(0.094, 0.094, 0.106, 0.15),
    }
}

pub fn title_field(_theme: &Theme, status: text_input::Status) -> text_input::Style {
    let mut s = field(_theme, status);
    s.background = Background::Color(Color::TRANSPARENT);
    s.border = Border {
        color: Color::TRANSPARENT,
        width: 0.0,
        radius: 0.0.into(),
    };
    s
}

pub fn item_field(_theme: &Theme, status: text_input::Status) -> text_input::Style {
    let mut s = field(_theme, status);
    s.background = Background::Color(Color::TRANSPARENT);
    s.border.width = 0.0;
    s.border.color = Color::TRANSPARENT;
    s
}

pub fn check(_theme: &Theme, status: checkbox::Status) -> checkbox::Style {
    match status {
        checkbox::Status::Active { is_checked } | checkbox::Status::Hovered { is_checked } => {
            if is_checked {
                checkbox::Style {
                    background: Background::Color(zinc_900()),
                    icon_color: white(),
                    border: Border {
                        color: zinc_900(),
                        width: 1.0,
                        radius: 4.0.into(),
                    },
                    text_color: Some(zinc_900()),
                }
            } else {
                checkbox::Style {
                    background: Background::Color(white()),
                    icon_color: white(),
                    border: Border {
                        color: zinc_300(),
                        width: 1.0,
                        radius: 4.0.into(),
                    },
                    text_color: Some(zinc_900()),
                }
            }
        }
        checkbox::Status::Disabled { is_checked } => checkbox::Style {
            background: Background::Color(if is_checked { zinc_300() } else { zinc_100() }),
            icon_color: white(),
            border: Border {
                color: zinc_200(),
                width: 1.0,
                radius: 4.0.into(),
            },
            text_color: Some(zinc_400()),
        },
    }
}

// legacy helper used by overview chips
pub fn chip(bg: Color) -> impl Fn(&Theme, button::Status) -> button::Style {
    badge(zinc_900(), bg)
}
