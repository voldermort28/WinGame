use crate::core::storage::{
    AccentPreset, CardBackStyle, MinesweeperTheme, Settings, TableFelt, ThemeMode,
};
use crate::messages::Message;
use crate::theme::fluent::{
    accent_button_style, accent_swatch, felt_colors, fluent_card_style, standard_button_style,
    FluentPalette,
};
use iced::widget::{button, column, container, row, scrollable, text, toggler, Space};
use iced::{alignment, Background, Border, Color, Element, Font, Length};

pub fn view_settings<'a>(palette: FluentPalette, settings: &Settings) -> Element<'a, Message> {
    let header = column![
        text("Settings")
            .size(26)
            .font(Font {
                weight: iced::font::Weight::Semibold,
                ..Font::DEFAULT
            })
            .color(palette.text_primary),
        text("Customize Windows 11 appearance, classic card tables, and controls")
            .size(13.5)
            .color(palette.text_secondary),
    ]
    .spacing(4);

    // 1. Appearance section
    let theme_buttons = row![
        choice_button(
            palette,
            "Light",
            settings.theme == ThemeMode::Light,
            Message::SetTheme(ThemeMode::Light),
        ),
        choice_button(
            palette,
            "Dark",
            settings.theme == ThemeMode::Dark,
            Message::SetTheme(ThemeMode::Dark),
        ),
    ]
    .spacing(8);

    let mut accent_row = row![].spacing(10).align_y(alignment::Vertical::Center);
    for preset in AccentPreset::ALL {
        let swatch = accent_swatch(preset);
        let selected = settings.accent == preset;
        let dot = button(Space::new(Length::Fixed(24.0), Length::Fixed(24.0)))
            .width(Length::Fixed(28.0))
            .height(Length::Fixed(28.0))
            .style(move |_, _| button::Style {
                background: Some(Background::Color(swatch)),
                border: Border {
                    color: if selected {
                        palette.text_primary
                    } else {
                        Color::TRANSPARENT
                    },
                    width: if selected { 2.5 } else { 0.0 },
                    radius: 14.0.into(),
                },
                ..Default::default()
            })
            .on_press(Message::SetAccent(preset));
        accent_row = accent_row.push(dot);
    }

    // 2. Minesweeper section
    let mut mine_themes = row![].spacing(8);
    for mt in MinesweeperTheme::ALL {
        mine_themes = mine_themes.push(choice_button(
            palette,
            mt.label(),
            settings.minesweeper_theme == mt,
            Message::SetMinesweeperTheme(mt),
        ));
    }

    // 3. Card table section
    let mut felt_row = row![].spacing(8);
    for felt in TableFelt::ALL {
        let (c1, _) = felt_colors(felt);
        let selected = settings.table_felt == felt;
        let btn = button(
            row![
                container(Space::new(Length::Fixed(14.0), Length::Fixed(14.0))).style(move |_| {
                    container::Style {
                        background: Some(Background::Color(c1)),
                        border: Border {
                            color: Color::from_rgba(1.0, 1.0, 1.0, 0.4),
                            width: 1.0,
                            radius: 7.0.into(),
                        },
                        ..Default::default()
                    }
                }),
                text(felt.label()).size(12.5),
            ]
            .spacing(6)
            .align_y(alignment::Vertical::Center),
        )
        .padding([7, 12])
        .style(move |theme, status| {
            if selected {
                accent_button_style(palette)(theme, status)
            } else {
                standard_button_style(palette)(theme, status)
            }
        })
        .on_press(Message::SetTableFelt(felt));
        felt_row = felt_row.push(btn);
    }

    let mut back_row = row![].spacing(8);
    for back in CardBackStyle::ALL {
        back_row = back_row.push(choice_button(
            palette,
            back.label(),
            settings.card_back == back,
            Message::SetCardBack(back),
        ));
    }

    let content = column![
        header,
        section_label(palette, "Personalization"),
        setting_row(
            palette,
            "App Theme",
            "Switch between Windows 11 Light and Dark Mica themes",
            theme_buttons.into(),
        ),
        setting_row(
            palette,
            "Accent Color",
            "Highlight color for active sidebar pill, buttons, and controls",
            accent_row.into(),
        ),
        section_label(palette, "Minesweeper"),
        setting_row(
            palette,
            "Board Appearance",
            "Default uses the authentic Microsoft Minesweeper Modern Blue style",
            mine_themes.into(),
        ),
        setting_row(
            palette,
            "Question Marks (?)",
            "Cycle Hidden -> Flag -> Question Mark -> Hidden on right-click",
            toggler(settings.minesweeper_question_marks)
                .on_toggle(Message::ToggleQuestionMarks)
                .into(),
        ),
        section_label(palette, "Card Games (Solitaire, Spider, FreeCell)"),
        setting_row(
            palette,
            "Table Felt Color",
            "Classic Microsoft Solitaire green felt or modern dark surfaces",
            felt_row.into(),
        ),
        setting_row(
            palette,
            "Card Back Design",
            "Classic Windows blue diamond trellis or Windows 11 Bloom wave",
            back_row.into(),
        ),
        setting_row(
            palette,
            "4-Color Deck",
            "Use Blue Diamonds and Green Clubs for quick scanning in Spider & FreeCell",
            toggler(settings.four_color_deck)
                .on_toggle(Message::ToggleFourColorDeck)
                .into(),
        ),
        setting_row(
            palette,
            "Safe Auto-Foundation (FreeCell)",
            "Automatically send safe cards to Foundations after each move",
            toggler(settings.auto_foundation)
                .on_toggle(Message::ToggleAutoFoundation)
                .into(),
        ),
        section_label(palette, "Audio & Controls"),
        setting_row(
            palette,
            "Sound Effects",
            "Play subtle Windows 11 chimes, card snaps, and Minesweeper clicks",
            toggler(settings.sound_enabled)
                .on_toggle(Message::SetSound)
                .into(),
        ),
        setting_row(
            palette,
            "macOS Shortcuts",
            "Cmd+Z Undo  •  Cmd+N New Game  •  H Hint  •  F / Ctrl+Click Flag",
            text("Always active")
                .size(12.5)
                .color(palette.text_secondary)
                .into(),
        ),
    ]
    .spacing(10)
    .padding([24, 28])
    .width(Length::Fill);

    scrollable(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn section_label<'a>(palette: FluentPalette, title: &'static str) -> Element<'a, Message> {
    container(
        text(title)
            .size(14)
            .font(Font {
                weight: iced::font::Weight::Semibold,
                ..Font::DEFAULT
            })
            .color(palette.text_primary),
    )
    .padding(iced::Padding {
        top: 10.0,
        right: 0.0,
        bottom: 2.0,
        left: 2.0,
    })
    .into()
}

fn setting_row<'a>(
    palette: FluentPalette,
    title: &'static str,
    subtitle: &'static str,
    control: Element<'a, Message>,
) -> Element<'a, Message> {
    container(
        row![
            column![
                text(title)
                    .size(14)
                    .font(Font {
                        weight: iced::font::Weight::Medium,
                        ..Font::DEFAULT
                    })
                    .color(palette.text_primary),
                text(subtitle).size(12.5).color(palette.text_secondary),
            ]
            .spacing(2)
            .width(Length::Fill),
            control,
        ]
        .spacing(16)
        .align_y(alignment::Vertical::Center)
        .width(Length::Fill),
    )
    .padding([14, 18])
    .width(Length::Fill)
    .style(fluent_card_style(palette))
    .into()
}

fn choice_button<'a>(
    palette: FluentPalette,
    label: &'static str,
    selected: bool,
    msg: Message,
) -> Element<'a, Message> {
    button(text(label).size(12.5))
        .padding([7, 13])
        .style(move |theme, status| {
            if selected {
                accent_button_style(palette)(theme, status)
            } else {
                standard_button_style(palette)(theme, status)
            }
        })
        .on_press(msg)
        .into()
}
