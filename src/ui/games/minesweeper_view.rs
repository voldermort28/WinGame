use crate::core::storage::{format_short_duration, MinesweeperTheme, Settings};
use crate::games::minesweeper::{CellState, Difficulty, MinesweeperGame, MinesweeperStatus};
use crate::messages::Message;
use crate::theme::fluent::{accent_button_style, dark_pill_button_style, rgb, rgba, FluentPalette};
use crate::theme::icons;
use crate::ui::canvas_utils::{draw_flag_icon, draw_mine_icon, rounded_rect};
use iced::widget::canvas::gradient::Linear;
use iced::widget::canvas::{self, Event, Frame, Geometry, Path, Program, Stroke, Text};
use iced::widget::{button, column, container, mouse_area, row, text, text_input, Canvas, Space};
use iced::{
    alignment, keyboard, mouse, Background, Border, Color, Element, Font, Length, Pixels, Point,
    Rectangle, Renderer, Size, Theme,
};

pub struct MinesweeperViewState<'a> {
    pub game: &'a MinesweeperGame,
    pub settings: &'a Settings,
    pub palette: FluentPalette,
    pub hovered: Option<(usize, usize)>,
    pub pressing_board: bool,
    pub show_custom: bool,
    pub custom_w: &'a str,
    pub custom_h: &'a str,
    pub custom_m: &'a str,
}

pub fn view_minesweeper(state: MinesweeperViewState<'_>) -> Element<'_, Message> {
    let game = state.game;
    let theme = state.settings.minesweeper_theme;

    // 1. Slim dark command strip matching our approved Microsoft Minesweeper demo
    let diff_pills = row![
        diff_btn(
            "Easy 9x9",
            matches!(game.difficulty, Difficulty::Easy),
            Message::MineNewGame(Difficulty::Easy)
        ),
        diff_btn(
            "Medium 16x16",
            matches!(game.difficulty, Difficulty::Medium),
            Message::MineNewGame(Difficulty::Medium)
        ),
        diff_btn(
            "Expert 30x16",
            matches!(game.difficulty, Difficulty::Expert),
            Message::MineNewGame(Difficulty::Expert)
        ),
        diff_btn(
            "Custom",
            matches!(game.difficulty, Difficulty::Custom { .. }) || state.show_custom,
            Message::MineToggleCustomPanel
        ),
    ]
    .spacing(6);

    let flag_btn = button(
        row![
            icons::icon(
                icons::FLAG,
                14.0,
                if game.flag_mode {
                    Color::WHITE
                } else {
                    rgb(0xE2, 0xE8, 0xF0)
                }
            ),
            text(if game.flag_mode {
                "Flag Mode: ON"
            } else {
                "Flag Mode"
            })
            .size(12.5),
        ]
        .spacing(6)
        .align_y(alignment::Vertical::Center),
    )
    .padding([6, 12])
    .style(dark_pill_button_style(game.flag_mode))
    .on_press(Message::MineToggleFlagMode);

    let new_btn = button(
        row![
            icons::icon(icons::NEW_GAME, 14.0, rgb(0xE2, 0xE8, 0xF0)),
            text("New Game").size(12.5),
        ]
        .spacing(6)
        .align_y(alignment::Vertical::Center),
    )
    .padding([6, 12])
    .style(dark_pill_button_style(false))
    .on_press(Message::MineNewGame(game.difficulty));

    let daily_btn = button(
        row![
            icons::icon(icons::CALENDAR, 14.0, rgb(0xE2, 0xE8, 0xF0)),
            text("Daily").size(12.5),
        ]
        .spacing(6)
        .align_y(alignment::Vertical::Center),
    )
    .padding([6, 12])
    .style(dark_pill_button_style(game.is_daily))
    .on_press(Message::MineDaily);

    let top_bar = container(
        row![
            diff_pills,
            Space::with_width(Length::Fill),
            flag_btn,
            new_btn,
            daily_btn,
        ]
        .spacing(8)
        .align_y(alignment::Vertical::Center)
        .width(Length::Fill),
    )
    .padding([9, 16])
    .width(Length::Fill)
    .style(|_| container::Style {
        background: Some(Background::Color(rgb(0x1E, 0x20, 0x2B))),
        border: Border {
            color: rgba(0xFF, 0xFF, 0xFF, 0.07),
            width: 1.0,
            radius: 0.0.into(),
        },
        ..Default::default()
    });

    // Optional inline Custom Board editor
    let mut main_col = column![top_bar].width(Length::Fill).height(Length::Fill);

    if state.show_custom {
        let custom_bar = container(
            row![
                text("Width (5-30):")
                    .size(12.5)
                    .color(rgb(0xCB, 0xD5, 0xE1)),
                text_input("16", state.custom_w)
                    .on_input(Message::MineCustomWidth)
                    .width(Length::Fixed(62.0))
                    .size(13),
                text("Height (5-24):")
                    .size(12.5)
                    .color(rgb(0xCB, 0xD5, 0xE1)),
                text_input("16", state.custom_h)
                    .on_input(Message::MineCustomHeight)
                    .width(Length::Fixed(62.0))
                    .size(13),
                text("Mines:").size(12.5).color(rgb(0xCB, 0xD5, 0xE1)),
                text_input("40", state.custom_m)
                    .on_input(Message::MineCustomMines)
                    .width(Length::Fixed(68.0))
                    .size(13),
                button(text("Apply & Play").size(12.5))
                    .padding([6, 14])
                    .style(accent_button_style(state.palette))
                    .on_press(Message::MineApplyCustom),
            ]
            .spacing(10)
            .align_y(alignment::Vertical::Center),
        )
        .padding([8, 16])
        .width(Length::Fill)
        .style(|_| container::Style {
            background: Some(Background::Color(rgb(0x23, 0x26, 0x35))),
            border: Border {
                color: rgba(0xFF, 0xFF, 0xFF, 0.06),
                width: 1.0,
                radius: 0.0.into(),
            },
            ..Default::default()
        });
        main_col = main_col.push(custom_bar);
    }

    // 2. Left/Center Play Board Canvas (authentic #252736 deep slate-indigo in Modern Blue)
    let board_bg = match theme {
        MinesweeperTheme::ModernBlue => rgb(0x25, 0x27, 0x36),
        MinesweeperTheme::ClassicGray => rgb(0xC0, 0xC0, 0xC0),
        MinesweeperTheme::DarkSlate => rgb(0x1B, 0x1E, 0x26),
    };

    let board_canvas = Canvas::new(MinesweeperBoardProgram {
        game: game.clone(),
        theme,
        hovered: state.hovered,
    })
    .width(Length::Fill)
    .height(Length::Fill);

    let board_container = container(board_canvas)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(18)
        .style(move |_| container::Style {
            background: Some(Background::Color(board_bg)),
            ..Default::default()
        });

    // 3. Right Status Panel (#1B1C22 — exact Microsoft Minesweeper Modern HUD!)
    let smiley_face = mouse_area(
        Canvas::new(SmileyFaceProgram {
            status: game.status,
            pressing: state.pressing_board,
        })
        .width(Length::Fixed(94.0))
        .height(Length::Fixed(94.0)),
    )
    .on_press(Message::MineNewGame(game.difficulty));

    let mine_hud = row![
        Canvas::new(HudIconProgram { is_mine: true })
            .width(Length::Fixed(28.0))
            .height(Length::Fixed(28.0)),
        text(format!("{:02}", game.remaining_mines()))
            .size(30)
            .font(Font {
                weight: iced::font::Weight::Semibold,
                ..Font::DEFAULT
            })
            .color(Color::WHITE),
    ]
    .spacing(12)
    .align_y(alignment::Vertical::Center);

    let time_hud = row![
        Canvas::new(HudIconProgram { is_mine: false })
            .width(Length::Fixed(28.0))
            .height(Length::Fixed(28.0)),
        text(format_short_duration(game.elapsed_secs))
            .size(28)
            .font(Font {
                weight: iced::font::Weight::Medium,
                ..Font::DEFAULT
            })
            .color(Color::WHITE),
    ]
    .spacing(12)
    .align_y(alignment::Vertical::Center);

    let mut right_col = column![
        Space::with_height(46),
        smiley_face,
        Space::with_height(30),
        mine_hud,
        Space::with_height(14),
        time_hud,
    ]
    .align_x(alignment::Horizontal::Center)
    .width(Length::Fill);

    match game.status {
        MinesweeperStatus::Won => {
            right_col = right_col.push(Space::with_height(32)).push(
                container(
                    column![
                        text("You Won!")
                            .size(18)
                            .font(Font {
                                weight: iced::font::Weight::Semibold,
                                ..Font::DEFAULT
                            })
                            .color(rgb(0x4C, 0xDE, 0x80)),
                        text(format!(
                            "Cleared in {}",
                            format_short_duration(game.elapsed_secs)
                        ))
                        .size(12.5)
                        .color(rgb(0xCB, 0xD5, 0xE1)),
                        Space::with_height(6),
                        button(text("Play Again").size(13))
                            .padding([8, 18])
                            .style(accent_button_style(state.palette))
                            .on_press(Message::MineNewGame(game.difficulty)),
                    ]
                    .spacing(4)
                    .align_x(alignment::Horizontal::Center),
                )
                .padding([14, 16])
                .style(|_| container::Style {
                    background: Some(Background::Color(rgba(0xFF, 0xFF, 0xFF, 0.06))),
                    border: Border {
                        color: rgba(0x4C, 0xDE, 0x80, 0.45),
                        width: 1.0,
                        radius: 8.0.into(),
                    },
                    ..Default::default()
                }),
            );
        }
        MinesweeperStatus::Lost => {
            right_col = right_col.push(Space::with_height(32)).push(
                container(
                    column![
                        text("Boom!")
                            .size(18)
                            .font(Font {
                                weight: iced::font::Weight::Semibold,
                                ..Font::DEFAULT
                            })
                            .color(rgb(0xF8, 0x71, 0x71)),
                        text("Hit a mine — try again")
                            .size(12.5)
                            .color(rgb(0xCB, 0xD5, 0xE1)),
                        Space::with_height(6),
                        button(text("Try Again").size(13))
                            .padding([8, 18])
                            .style(accent_button_style(state.palette))
                            .on_press(Message::MineNewGame(game.difficulty)),
                    ]
                    .spacing(4)
                    .align_x(alignment::Horizontal::Center),
                )
                .padding([14, 16])
                .style(|_| container::Style {
                    background: Some(Background::Color(rgba(0xFF, 0xFF, 0xFF, 0.06))),
                    border: Border {
                        color: rgba(0xF8, 0x71, 0x71, 0.45),
                        width: 1.0,
                        radius: 8.0.into(),
                    },
                    ..Default::default()
                }),
            );
        }
        _ => {
            right_col = right_col
                .push(Space::with_height(Length::Fill))
                .push(
                    column![
                        text("Click: Reveal / Chord")
                            .size(11.5)
                            .color(rgb(0x88, 0x92, 0xA6)),
                        text("Right-click / Ctrl+Click / F: Flag")
                            .size(11.5)
                            .color(rgb(0x88, 0x92, 0xA6)),
                    ]
                    .spacing(3)
                    .align_x(alignment::Horizontal::Center),
                )
                .push(Space::with_height(18));
        }
    }

    let right_panel = container(right_col)
        .width(Length::Fixed(224.0))
        .height(Length::Fill)
        .padding([0, 14])
        .style(|_| container::Style {
            background: Some(Background::Color(rgb(0x1B, 0x1C, 0x22))),
            border: Border {
                color: rgba(0xFF, 0xFF, 0xFF, 0.06),
                width: 1.0,
                radius: 0.0.into(),
            },
            ..Default::default()
        });

    let split_area = row![board_container, right_panel]
        .width(Length::Fill)
        .height(Length::Fill);

    main_col.push(split_area).into()
}

fn diff_btn<'a>(label: &'static str, active: bool, msg: Message) -> Element<'a, Message> {
    button(text(label).size(12.5))
        .padding([6, 12])
        .style(dark_pill_button_style(active))
        .on_press(msg)
        .into()
}

// ---------- Minesweeper Board Canvas ----------

struct MinesweeperBoardProgram {
    game: MinesweeperGame,
    theme: MinesweeperTheme,
    hovered: Option<(usize, usize)>,
}

#[derive(Default)]
struct BoardInteractionState {
    modifiers: keyboard::Modifiers,
    left_down: bool,
}

impl MinesweeperBoardProgram {
    fn layout(&self, bounds: Size) -> (f32, f32, f32, f32) {
        let gap = if self.game.width >= 24 { 1.6 } else { 2.4 };
        let max_w = (bounds.width - 12.0).max(40.0);
        let max_h = (bounds.height - 12.0).max(40.0);
        let cell_w =
            (max_w - gap * (self.game.width.saturating_sub(1) as f32)) / self.game.width as f32;
        let cell_h =
            (max_h - gap * (self.game.height.saturating_sub(1) as f32)) / self.game.height as f32;
        let cell = cell_w.min(cell_h).clamp(16.0, 56.0);
        let total_w =
            cell * self.game.width as f32 + gap * (self.game.width.saturating_sub(1) as f32);
        let total_h =
            cell * self.game.height as f32 + gap * (self.game.height.saturating_sub(1) as f32);
        let ox = (bounds.width - total_w) * 0.5;
        let oy = (bounds.height - total_h) * 0.5;
        (ox, oy, cell, gap)
    }

    fn hit_test(&self, pos: Point, bounds: Size) -> Option<(usize, usize)> {
        let (ox, oy, cell, gap) = self.layout(bounds);
        let step = cell + gap;
        let rx = pos.x - ox;
        let ry = pos.y - oy;
        if rx < 0.0 || ry < 0.0 {
            return None;
        }
        let col = (rx / step) as usize;
        let row = (ry / step) as usize;
        if col < self.game.width && row < self.game.height {
            let in_cell_x = rx - col as f32 * step;
            let in_cell_y = ry - row as f32 * step;
            if in_cell_x <= cell && in_cell_y <= cell {
                return Some((col, row));
            }
        }
        None
    }
}

impl Program<Message> for MinesweeperBoardProgram {
    type State = BoardInteractionState;

    fn update(
        &self,
        state: &mut Self::State,
        event: Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> (canvas::event::Status, Option<Message>) {
        match event {
            Event::Keyboard(keyboard::Event::ModifiersChanged(mods)) => {
                state.modifiers = mods;
                (canvas::event::Status::Ignored, None)
            }
            Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                let next_hover = cursor
                    .position_in(bounds)
                    .and_then(|p| self.hit_test(p, bounds.size()));
                if next_hover != self.hovered {
                    return (
                        canvas::event::Status::Ignored,
                        Some(Message::MineHover(next_hover)),
                    );
                }
                (canvas::event::Status::Ignored, None)
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                if let Some(p) = cursor.position_in(bounds) {
                    if self.hit_test(p, bounds.size()).is_some() {
                        state.left_down = true;
                        return (
                            canvas::event::Status::Captured,
                            Some(Message::MineBoardPress(true)),
                        );
                    }
                }
                (canvas::event::Status::Ignored, None)
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                if state.left_down {
                    state.left_down = false;
                    if let Some(p) = cursor.position_in(bounds) {
                        if let Some((x, y)) = self.hit_test(p, bounds.size()) {
                            let should_flag = self.game.flag_mode || state.modifiers.control();
                            return (
                                canvas::event::Status::Captured,
                                Some(if should_flag {
                                    Message::MineFlag(x, y)
                                } else {
                                    Message::MineReveal(x, y)
                                }),
                            );
                        }
                    }
                    return (
                        canvas::event::Status::Captured,
                        Some(Message::MineBoardPress(false)),
                    );
                }
                (canvas::event::Status::Ignored, None)
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)) => {
                if let Some(p) = cursor.position_in(bounds) {
                    if let Some((x, y)) = self.hit_test(p, bounds.size()) {
                        return (
                            canvas::event::Status::Captured,
                            Some(Message::MineFlag(x, y)),
                        );
                    }
                }
                (canvas::event::Status::Ignored, None)
            }
            _ => (canvas::event::Status::Ignored, None),
        }
    }

    fn mouse_interaction(
        &self,
        _state: &Self::State,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        if let Some(p) = cursor.position_in(bounds) {
            if self.hit_test(p, bounds.size()).is_some() && !self.game.is_finished() {
                return mouse::Interaction::Pointer;
            }
        }
        mouse::Interaction::default()
    }

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let (ox, oy, cell, gap) = self.layout(bounds.size());
        let step = cell + gap;
        let radius = match self.theme {
            MinesweeperTheme::ClassicGray => 1.5,
            _ => (cell * 0.11).clamp(2.5, 5.0),
        };

        // Subtle outer recessed frame around the grid
        let grid_w =
            cell * self.game.width as f32 + gap * (self.game.width.saturating_sub(1) as f32);
        let grid_h =
            cell * self.game.height as f32 + gap * (self.game.height.saturating_sub(1) as f32);
        let outer = rounded_rect(
            Point::new(ox - 5.0, oy - 5.0),
            Size::new(grid_w + 10.0, grid_h + 10.0),
            radius + 3.0,
        );
        frame.fill(
            &outer,
            match self.theme {
                MinesweeperTheme::ClassicGray => rgb(0x88, 0x88, 0x88),
                _ => rgb(0x16, 0x18, 0x23),
            },
        );

        for y in 0..self.game.height {
            for x in 0..self.game.width {
                let c = self.game.cell(x, y);
                let tx = ox + x as f32 * step;
                let ty = oy + y as f32 * step;
                let pos = Point::new(tx, ty);
                let sz = Size::new(cell, cell);
                let is_hovered = self.hovered == Some((x, y)) && !self.game.is_finished();

                match c.state {
                    CellState::Hidden | CellState::Flagged | CellState::Questioned => {
                        draw_unrevealed_tile(&mut frame, pos, sz, radius, self.theme, is_hovered);

                        if c.state == CellState::Flagged {
                            draw_flag_icon(
                                &mut frame,
                                Point::new(tx + cell * 0.5, ty + cell * 0.52),
                                cell * 0.72,
                            );
                            // On loss, mark wrongly placed flags with a crisp red X
                            if self.game.status == MinesweeperStatus::Lost && !c.has_mine {
                                let m = cell * 0.22;
                                let s = Stroke::default()
                                    .with_color(rgb(0xEF, 0x44, 0x44))
                                    .with_width((cell * 0.08).max(2.0));
                                frame.stroke(
                                    &Path::line(
                                        Point::new(tx + m, ty + m),
                                        Point::new(tx + cell - m, ty + cell - m),
                                    ),
                                    s,
                                );
                                frame.stroke(
                                    &Path::line(
                                        Point::new(tx + cell - m, ty + m),
                                        Point::new(tx + m, ty + cell - m),
                                    ),
                                    s,
                                );
                            }
                        } else if c.state == CellState::Questioned {
                            frame.fill_text(Text {
                                content: "?".into(),
                                position: Point::new(tx + cell * 0.5, ty + cell * 0.5),
                                color: match self.theme {
                                    MinesweeperTheme::ModernBlue => rgb(0x0F, 0x26, 0x47),
                                    MinesweeperTheme::ClassicGray => rgb(0x1E, 0x29, 0x3B),
                                    MinesweeperTheme::DarkSlate => Color::WHITE,
                                },
                                size: Pixels(cell * 0.58),
                                font: Font {
                                    weight: iced::font::Weight::Bold,
                                    ..Font::DEFAULT
                                },
                                horizontal_alignment: alignment::Horizontal::Center,
                                vertical_alignment: alignment::Vertical::Center,
                                ..Text::default()
                            });
                        }
                    }
                    CellState::Revealed => {
                        let tile = rounded_rect(pos, sz, radius);
                        let fill = if c.triggered_mine {
                            rgb(0xDC, 0x26, 0x26)
                        } else {
                            match self.theme {
                                MinesweeperTheme::ModernBlue => rgb(0xDC, 0xE2, 0xEC),
                                MinesweeperTheme::ClassicGray => rgb(0xD8, 0xD8, 0xD8),
                                MinesweeperTheme::DarkSlate => rgb(0x21, 0x26, 0x31),
                            }
                        };
                        frame.fill(&tile, fill);
                        frame.stroke(
                            &tile,
                            Stroke::default()
                                .with_color(match self.theme {
                                    MinesweeperTheme::DarkSlate => rgba(0xFF, 0xFF, 0xFF, 0.06),
                                    _ => rgba(0x1E, 0x29, 0x3B, 0.14),
                                })
                                .with_width(1.0),
                        );

                        if c.has_mine {
                            draw_mine_icon(
                                &mut frame,
                                Point::new(tx + cell * 0.5, ty + cell * 0.5),
                                cell * 0.34,
                                if c.triggered_mine {
                                    rgb(0x18, 0x18, 0x1B)
                                } else {
                                    rgb(0x1E, 0x24, 0x30)
                                },
                                true,
                            );
                        } else if c.adjacent > 0 {
                            frame.fill_text(Text {
                                content: c.adjacent.to_string(),
                                position: Point::new(tx + cell * 0.5, ty + cell * 0.51),
                                color: number_color(c.adjacent, self.theme),
                                size: Pixels(cell * 0.62),
                                font: Font {
                                    weight: iced::font::Weight::Bold,
                                    ..Font::DEFAULT
                                },
                                horizontal_alignment: alignment::Horizontal::Center,
                                vertical_alignment: alignment::Vertical::Center,
                                ..Text::default()
                            });
                        }
                    }
                }
            }
        }

        vec![frame.into_geometry()]
    }
}

fn draw_unrevealed_tile(
    frame: &mut Frame,
    pos: Point,
    size: Size,
    radius: f32,
    theme: MinesweeperTheme,
    hovered: bool,
) {
    let tile = rounded_rect(pos, size, radius);
    match theme {
        MinesweeperTheme::ModernBlue => {
            // Authentic Microsoft Minesweeper glossy glowing sky-blue square tile!
            let base = Linear::new(pos, Point::new(pos.x + size.width, pos.y + size.height))
                .add_stop(
                    0.0,
                    if hovered {
                        rgb(0x88, 0xD8, 0xFF)
                    } else {
                        rgb(0x69, 0xC4, 0xFF)
                    },
                )
                .add_stop(
                    0.5,
                    if hovered {
                        rgb(0x5E, 0xB8, 0xFC)
                    } else {
                        rgb(0x49, 0xA6, 0xF5)
                    },
                )
                .add_stop(1.0, rgb(0x31, 0x79, 0xD1));
            frame.fill(&tile, base);

            // Soft luminous pale cyan-white center glow (signature Microsoft Minesweeper look!)
            let cx = pos.x + size.width * 0.5;
            let cy = pos.y + size.height * 0.48;
            let r_outer = size.width * 0.36;
            frame.fill(
                &Path::circle(Point::new(cx, cy), r_outer),
                rgba(0xB8, 0xEC, 0xFF, if hovered { 0.55 } else { 0.42 }),
            );
            frame.fill(
                &Path::circle(Point::new(cx, cy), r_outer * 0.58),
                rgba(0xE8, 0xFA, 0xFF, if hovered { 0.62 } else { 0.46 }),
            );

            // Crisp top specular highlight + subtle cobalt border
            let top_sheen = Path::line(
                Point::new(pos.x + radius, pos.y + 1.2),
                Point::new(pos.x + size.width - radius, pos.y + 1.2),
            );
            frame.stroke(
                &top_sheen,
                Stroke::default()
                    .with_color(rgba(0xFF, 0xFF, 0xFF, 0.55))
                    .with_width(1.2),
            );
            frame.stroke(
                &tile,
                Stroke::default()
                    .with_color(if hovered {
                        rgb(0xA6, 0xE3, 0xFF)
                    } else {
                        rgb(0x28, 0x62, 0xB2)
                    })
                    .with_width(if hovered { 1.5 } else { 1.0 }),
            );
        }
        MinesweeperTheme::ClassicGray => {
            frame.fill(
                &tile,
                if hovered {
                    rgb(0xCE, 0xCE, 0xCE)
                } else {
                    rgb(0xBD, 0xBD, 0xBD)
                },
            );
            // Classic 3D light-top/left, dark-bottom/right bevel
            let hi = Stroke::default()
                .with_color(rgb(0xF5, 0xF5, 0xF5))
                .with_width(2.0);
            frame.stroke(
                &Path::new(|b| {
                    b.move_to(Point::new(pos.x + 1.0, pos.y + size.height - 1.0));
                    b.line_to(Point::new(pos.x + 1.0, pos.y + 1.0));
                    b.line_to(Point::new(pos.x + size.width - 1.0, pos.y + 1.0));
                }),
                hi,
            );
            let lo = Stroke::default()
                .with_color(rgb(0x7B, 0x7B, 0x7B))
                .with_width(2.0);
            frame.stroke(
                &Path::new(|b| {
                    b.move_to(Point::new(pos.x + size.width - 1.0, pos.y + 1.0));
                    b.line_to(Point::new(
                        pos.x + size.width - 1.0,
                        pos.y + size.height - 1.0,
                    ));
                    b.line_to(Point::new(pos.x + 1.0, pos.y + size.height - 1.0));
                }),
                lo,
            );
        }
        MinesweeperTheme::DarkSlate => {
            let grad = Linear::new(pos, Point::new(pos.x, pos.y + size.height))
                .add_stop(
                    0.0,
                    if hovered {
                        rgb(0x45, 0x52, 0x66)
                    } else {
                        rgb(0x37, 0x42, 0x52)
                    },
                )
                .add_stop(1.0, rgb(0x2B, 0x33, 0x42));
            frame.fill(&tile, grad);
            frame.stroke(
                &tile,
                Stroke::default()
                    .with_color(if hovered {
                        rgb(0x60, 0xCD, 0xFF)
                    } else {
                        rgba(0xFF, 0xFF, 0xFF, 0.10)
                    })
                    .with_width(1.2),
            );
        }
    }
}

fn number_color(n: u8, theme: MinesweeperTheme) -> Color {
    match (n, theme) {
        (1, MinesweeperTheme::DarkSlate) => rgb(0x60, 0xCD, 0xFF),
        (2, MinesweeperTheme::DarkSlate) => rgb(0x4C, 0xDE, 0x80),
        (3, MinesweeperTheme::DarkSlate) => rgb(0xF8, 0x71, 0x71),
        (4, MinesweeperTheme::DarkSlate) => rgb(0xC0, 0x84, 0xFC),
        (5, MinesweeperTheme::DarkSlate) => rgb(0xFB, 0x92, 0x3C),
        (6, MinesweeperTheme::DarkSlate) => rgb(0x2D, 0xD4, 0xBF),
        (7, MinesweeperTheme::DarkSlate) => rgb(0xE2, 0xE8, 0xF0),
        (8, MinesweeperTheme::DarkSlate) => rgb(0x94, 0xA3, 0xB8),
        // Classic crisp high-contrast numbers on pale gray revealed tiles
        (1, _) => rgb(0x1D, 0x5E, 0xD8),
        (2, _) => rgb(0x1B, 0x87, 0x3A),
        (3, _) => rgb(0xD9, 0x26, 0x26),
        (4, _) => rgb(0x5E, 0x2D, 0xB0),
        (5, _) => rgb(0x99, 0x1B, 0x1B),
        (6, _) => rgb(0x0E, 0x74, 0x90),
        (7, _) => rgb(0x18, 0x18, 0x1B),
        _ => rgb(0x52, 0x5C, 0x6A),
    }
}

// ---------- Expressive 3D Yellow Smiley Face (Right HUD Panel) ----------

struct SmileyFaceProgram {
    status: MinesweeperStatus,
    pressing: bool,
}

impl Program<Message> for SmileyFaceProgram {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let c = frame.center();
        let r = bounds.width.min(bounds.height) * 0.44;

        // Soft drop shadow
        frame.fill(
            &Path::circle(Point::new(c.x, c.y + 4.0), r),
            rgba(0x00, 0x00, 0x00, 0.35),
        );

        // 3D golden-yellow gradient sphere
        let face_grad = Linear::new(
            Point::new(c.x - r * 0.4, c.y - r),
            Point::new(c.x + r * 0.4, c.y + r),
        )
        .add_stop(0.0, rgb(0xFF, 0xEC, 0x78))
        .add_stop(0.55, rgb(0xFF, 0xC9, 0x28))
        .add_stop(1.0, rgb(0xE6, 0x8A, 0x00));
        frame.fill(&Path::circle(c, r), face_grad);

        // Top glossy sheen
        frame.fill(
            &Path::circle(Point::new(c.x, c.y - r * 0.36), r * 0.46),
            rgba(0xFF, 0xFF, 0xFF, 0.24),
        );

        // Subtle warm rim stroke
        frame.stroke(
            &Path::circle(c, r),
            Stroke::default()
                .with_color(rgb(0xC9, 0x74, 0x00))
                .with_width(1.6),
        );

        let dark = rgb(0x42, 0x26, 0x06);
        let thick = Stroke::default().with_color(dark).with_width(3.0);

        match self.status {
            MinesweeperStatus::Won => {
                // Cool sunglasses!
                let left_lens = rounded_rect(
                    Point::new(c.x - r * 0.58, c.y - r * 0.28),
                    Size::new(r * 0.48, r * 0.32),
                    5.0,
                );
                let right_lens = rounded_rect(
                    Point::new(c.x + r * 0.10, c.y - r * 0.28),
                    Size::new(r * 0.48, r * 0.32),
                    5.0,
                );
                frame.fill(&left_lens, rgb(0x18, 0x18, 0x1B));
                frame.fill(&right_lens, rgb(0x18, 0x18, 0x1B));
                frame.stroke(
                    &Path::line(
                        Point::new(c.x - r * 0.10, c.y - r * 0.15),
                        Point::new(c.x + r * 0.10, c.y - r * 0.15),
                    ),
                    Stroke::default()
                        .with_color(rgb(0x18, 0x18, 0x1B))
                        .with_width(3.0),
                );
                // Big happy grin
                let grin = Path::new(|b| {
                    b.move_to(Point::new(c.x - r * 0.45, c.y + r * 0.20));
                    b.quadratic_curve_to(
                        Point::new(c.x, c.y + r * 0.68),
                        Point::new(c.x + r * 0.45, c.y + r * 0.20),
                    );
                    b.close();
                });
                frame.fill(&grin, Color::WHITE);
                frame.stroke(&grin, thick);
            }
            MinesweeperStatus::Lost => {
                // X eyes
                let e = r * 0.16;
                for ox in [-r * 0.32, r * 0.32] {
                    let ey = c.y - r * 0.15;
                    frame.stroke(
                        &Path::line(
                            Point::new(c.x + ox - e, ey - e),
                            Point::new(c.x + ox + e, ey + e),
                        ),
                        thick,
                    );
                    frame.stroke(
                        &Path::line(
                            Point::new(c.x + ox + e, ey - e),
                            Point::new(c.x + ox - e, ey + e),
                        ),
                        thick,
                    );
                }
                // Sad frown
                let frown = Path::new(|b| {
                    b.move_to(Point::new(c.x - r * 0.36, c.y + r * 0.42));
                    b.quadratic_curve_to(
                        Point::new(c.x, c.y + r * 0.10),
                        Point::new(c.x + r * 0.36, c.y + r * 0.42),
                    );
                });
                frame.stroke(&frown, thick);
            }
            _ if self.pressing => {
                // Surprised O face when pressing tile
                frame.fill(
                    &Path::circle(Point::new(c.x - r * 0.30, c.y - r * 0.14), r * 0.10),
                    dark,
                );
                frame.fill(
                    &Path::circle(Point::new(c.x + r * 0.30, c.y - r * 0.14), r * 0.10),
                    dark,
                );
                frame.fill(
                    &Path::circle(Point::new(c.x, c.y + r * 0.30), r * 0.18),
                    dark,
                );
            }
            _ => {
                // Iconic cheerful Microsoft Minesweeper happy curved eyes + big white grin!
                for ox in [-r * 0.32, r * 0.32] {
                    let eye = Path::new(|b| {
                        b.move_to(Point::new(c.x + ox - r * 0.15, c.y - r * 0.10));
                        b.quadratic_curve_to(
                            Point::new(c.x + ox, c.y - r * 0.30),
                            Point::new(c.x + ox + r * 0.15, c.y - r * 0.10),
                        );
                    });
                    frame.stroke(&eye, thick);
                }
                let grin = Path::new(|b| {
                    b.move_to(Point::new(c.x - r * 0.46, c.y + r * 0.14));
                    b.quadratic_curve_to(
                        Point::new(c.x, c.y + r * 0.72),
                        Point::new(c.x + r * 0.46, c.y + r * 0.14),
                    );
                    b.close();
                });
                frame.fill(&grin, Color::WHITE);
                frame.stroke(&grin, Stroke::default().with_color(dark).with_width(2.2));
            }
        }

        vec![frame.into_geometry()]
    }
}

struct HudIconProgram {
    is_mine: bool,
}

impl Program<Message> for HudIconProgram {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let c = frame.center();
        if self.is_mine {
            draw_mine_icon(&mut frame, c, bounds.width * 0.38, Color::WHITE, false);
        } else {
            // Crisp white stopwatch icon
            let r = bounds.width * 0.36;
            let body_c = Point::new(c.x, c.y + 2.0);
            frame.stroke(
                &Path::circle(body_c, r),
                Stroke::default().with_color(Color::WHITE).with_width(2.2),
            );
            frame.stroke(
                &Path::line(
                    Point::new(c.x - 4.0, body_c.y - r - 3.5),
                    Point::new(c.x + 4.0, body_c.y - r - 3.5),
                ),
                Stroke::default().with_color(Color::WHITE).with_width(2.2),
            );
            frame.stroke(
                &Path::line(body_c, Point::new(body_c.x, body_c.y - r * 0.58)),
                Stroke::default().with_color(Color::WHITE).with_width(2.0),
            );
            frame.stroke(
                &Path::line(body_c, Point::new(body_c.x + r * 0.45, body_c.y)),
                Stroke::default().with_color(Color::WHITE).with_width(2.0),
            );
        }
        vec![frame.into_geometry()]
    }
}
