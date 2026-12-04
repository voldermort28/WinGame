use crate::core::card::{Card, Rank};
use crate::core::storage::{format_duration, Settings};
use crate::games::spider::{SpiderDifficulty, SpiderGame};
use crate::messages::Message;
use crate::theme::fluent::{
    accent_button_style, felt_action_button_style, felt_colors, rgba, FluentPalette,
};
use crate::theme::icons;
use crate::ui::games::card_canvas::{
    draw_card_back, draw_card_face, draw_felt_background, draw_slot, CardDrawOpts, SlotEmblem,
    VictoryCascade,
};
use crate::ui::games::klondike_view::overlap_area;
use iced::widget::canvas::{self, Event, Frame, Geometry, Program};
use iced::widget::{button, column, container, row, stack, text, Canvas, Space};
use iced::{
    alignment, mouse, Background, Border, Color, Element, Font, Length, Point, Rectangle, Renderer,
    Size, Theme,
};
use std::time::Instant;

pub fn view_spider<'a>(
    game: &'a SpiderGame,
    settings: &'a Settings,
    palette: FluentPalette,
    cascade: &'a VictoryCascade,
) -> Element<'a, Message> {
    let (_, edge_col) = felt_colors(settings.table_felt);

    let suit_pills = row![
        button(text("1 Suit").size(12.5))
            .padding([5, 11])
            .style(felt_action_button_style(
                game.difficulty == SpiderDifficulty::OneSuit
            ))
            .on_press(Message::SpiderNewGame(SpiderDifficulty::OneSuit)),
        button(text("2 Suits").size(12.5))
            .padding([5, 11])
            .style(felt_action_button_style(
                game.difficulty == SpiderDifficulty::TwoSuits
            ))
            .on_press(Message::SpiderNewGame(SpiderDifficulty::TwoSuits)),
        button(text("4 Suits").size(12.5))
            .padding([5, 11])
            .style(felt_action_button_style(
                game.difficulty == SpiderDifficulty::FourSuits
            ))
            .on_press(Message::SpiderNewGame(SpiderDifficulty::FourSuits)),
    ]
    .spacing(4);

    let metrics = row![
        hud_metric("SCORE", game.score.to_string()),
        hud_metric("TIME", format_duration(game.elapsed_secs)),
        hud_metric("MOVES", game.moves.to_string()),
    ]
    .spacing(34)
    .align_y(alignment::Vertical::Center);

    let daily_btn = button(
        row![
            icons::icon(icons::CALENDAR, 13.0, Color::WHITE),
            text("Daily").size(12.5),
        ]
        .spacing(6)
        .align_y(alignment::Vertical::Center),
    )
    .padding([5, 12])
    .style(felt_action_button_style(game.is_daily))
    .on_press(Message::SpiderDaily);

    let top_hud = container(
        row![
            suit_pills,
            Space::with_width(Length::Fill),
            metrics,
            Space::with_width(Length::Fill),
            daily_btn,
        ]
        .align_y(alignment::Vertical::Center)
        .width(Length::Fill),
    )
    .padding([9, 18])
    .width(Length::Fill)
    .style(|_| container::Style {
        background: Some(Background::Color(rgba(0x00, 0x00, 0x00, 0.24))),
        border: Border {
            color: rgba(0xFF, 0xFF, 0xFF, 0.08),
            width: 1.0,
            radius: 0.0.into(),
        },
        ..Default::default()
    });

    let canvas_widget = Canvas::new(SpiderCanvasProgram {
        game: game.clone(),
        settings: settings.clone(),
        cascade: cascade.clone(),
    })
    .width(Length::Fill)
    .height(Length::Fill);

    let board_layer: Element<'a, Message> = if game.won {
        let win_overlay = container(
            container(
                column![
                    text("Spider Solitaire Complete!")
                        .size(26)
                        .font(Font {
                            weight: iced::font::Weight::Semibold,
                            ..Font::DEFAULT
                        })
                        .color(Color::WHITE),
                    text(format!(
                        "{}  •  Score {}  •  Time {}",
                        game.difficulty.label(),
                        game.score,
                        format_duration(game.elapsed_secs),
                    ))
                    .size(14)
                    .color(Color::from_rgba(1.0, 1.0, 1.0, 0.90)),
                    Space::with_height(8),
                    button(text("Play New Deal").size(14))
                        .padding([9, 22])
                        .style(accent_button_style(palette))
                        .on_press(Message::SpiderNewGame(game.difficulty)),
                ]
                .spacing(6)
                .align_x(alignment::Horizontal::Center),
            )
            .padding([22, 34])
            .style(|_| container::Style {
                background: Some(Background::Color(rgba(0x0D, 0x1A, 0x14, 0.86))),
                border: Border {
                    color: rgba(0xFF, 0xFF, 0xFF, 0.22),
                    width: 1.0,
                    radius: 12.0.into(),
                },
                ..Default::default()
            }),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill);

        stack![canvas_widget, win_overlay]
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    } else {
        canvas_widget.into()
    };

    let bottom_bar = container(
        row![
            Space::with_width(Length::Fill),
            button(
                row![
                    icons::icon(icons::NEW_GAME, 14.0, Color::WHITE),
                    text("New Game").size(13),
                ]
                .spacing(7)
                .align_y(alignment::Vertical::Center)
            )
            .padding([7, 14])
            .style(felt_action_button_style(false))
            .on_press(Message::SpiderNewGame(game.difficulty)),
            button(
                row![
                    icons::icon(icons::UNDO, 14.0, Color::WHITE),
                    text("Undo").size(13),
                ]
                .spacing(7)
                .align_y(alignment::Vertical::Center)
            )
            .padding([7, 14])
            .style(felt_action_button_style(false))
            .on_press_maybe(game.can_undo().then_some(Message::SpiderUndo)),
            button(
                row![
                    icons::icon(icons::HINT, 14.0, Color::WHITE),
                    text("Hint").size(13),
                ]
                .spacing(7)
                .align_y(alignment::Vertical::Center)
            )
            .padding([7, 14])
            .style(felt_action_button_style(false))
            .on_press(Message::SpiderHint),
            Space::with_width(Length::Fill),
        ]
        .spacing(12)
        .align_y(alignment::Vertical::Center)
        .width(Length::Fill),
    )
    .padding([10, 18])
    .width(Length::Fill)
    .style(|_| container::Style {
        background: Some(Background::Color(rgba(0x00, 0x00, 0x00, 0.24))),
        border: Border {
            color: rgba(0xFF, 0xFF, 0xFF, 0.08),
            width: 1.0,
            radius: 0.0.into(),
        },
        ..Default::default()
    });

    container(
        column![top_hud, board_layer, bottom_bar]
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .style(move |_| container::Style {
        background: Some(Background::Color(edge_col)),
        ..Default::default()
    })
    .into()
}

fn hud_metric<'a>(label: &'static str, value: String) -> Element<'a, Message> {
    row![
        text(label)
            .size(12.5)
            .color(Color::from_rgba(1.0, 1.0, 1.0, 0.72)),
        text(value)
            .size(15.5)
            .font(Font {
                weight: iced::font::Weight::Semibold,
                ..Font::DEFAULT
            })
            .color(Color::WHITE),
    ]
    .spacing(7)
    .align_y(alignment::Vertical::Center)
    .into()
}

// ---------- Spider Solitaire Interactive Canvas ----------

struct SpiderCanvasProgram {
    game: SpiderGame,
    settings: Settings,
    cascade: VictoryCascade,
}

#[derive(Default)]
struct SpiderDragState {
    selected: Option<(usize, usize)>,
    dragging: Option<SpiderDrag>,
    last_click: Option<(usize, usize, Instant)>,
}

struct SpiderDrag {
    from_col: usize,
    card_index: usize,
    cards: Vec<Card>,
    grab_offset: Point,
    start_pos: Point,
    cursor_pos: Point,
    moved_enough: bool,
}

struct SpiderLayout {
    card_w: f32,
    card_h: f32,
    col_x: [f32; 10],
    top_y: f32,
    tab_y: f32,
    face_down_dy: f32,
    face_up_dy: f32,
}

impl SpiderLayout {
    fn compute(size: Size, game: &SpiderGame) -> Self {
        let pad_x = (size.width * 0.025).clamp(12.0, 30.0);
        let gap = (size.width * 0.010).clamp(6.0, 13.0);
        let usable_w = (size.width - pad_x * 2.0 - gap * 9.0).max(360.0);
        let card_w = (usable_w / 10.0).clamp(52.0, 96.0);
        let card_h = card_w * 1.40;
        let total_w = card_w * 10.0 + gap * 9.0;
        let start_x = (size.width - total_w) * 0.5;

        let mut col_x = [0.0; 10];
        for (i, x) in col_x.iter_mut().enumerate() {
            *x = start_x + i as f32 * (card_w + gap);
        }

        let top_y = 14.0;
        let tab_y = top_y + card_h + 18.0;

        let max_cards = game.tableau.iter().map(|c| c.len()).max().unwrap_or(1);
        let avail_h = (size.height - tab_y - card_h - 14.0).max(80.0);
        let ideal_up = (card_h * 0.255).clamp(18.0, 30.0);
        let ideal_down = (card_h * 0.095).clamp(8.0, 13.0);
        let face_up_dy = if max_cards > 1 {
            ideal_up.min(avail_h / (max_cards as f32 - 1.0)).max(13.0)
        } else {
            ideal_up
        };
        let face_down_dy = ideal_down.min(face_up_dy * 0.55);

        Self {
            card_w,
            card_h,
            col_x,
            top_y,
            tab_y,
            face_down_dy,
            face_up_dy,
        }
    }

    /// Staggered horizontal stock stack on top-left (authentic Microsoft Spider!)
    fn stock_layer_rect(&self, layer_idx: usize) -> Rectangle {
        let step = (self.card_w * 0.16).clamp(10.0, 16.0);
        Rectangle::new(
            Point::new(self.col_x[0] + layer_idx as f32 * step, self.top_y),
            Size::new(self.card_w, self.card_h),
        )
    }

    fn stock_hit_rect(&self, remaining_deals: usize) -> Rectangle {
        let layers = remaining_deals.max(1);
        let step = (self.card_w * 0.16).clamp(10.0, 16.0);
        Rectangle::new(
            Point::new(self.col_x[0], self.top_y),
            Size::new(self.card_w + (layers - 1) as f32 * step, self.card_h),
        )
    }

    /// 8 completed foundation slots aligned right across columns 2..10
    fn foundation_rect(&self, idx: usize) -> Rectangle {
        Rectangle::new(
            Point::new(self.col_x[2 + idx], self.top_y),
            Size::new(self.card_w, self.card_h),
        )
    }

    fn tableau_slot_rect(&self, col: usize) -> Rectangle {
        Rectangle::new(
            Point::new(self.col_x[col], self.tab_y),
            Size::new(self.card_w, self.card_h),
        )
    }

    fn tableau_card_rect(&self, game: &SpiderGame, col: usize, row: usize) -> Rectangle {
        let mut y = self.tab_y;
        for i in 0..row {
            let dy = if game.tableau[col][i].face_up {
                self.face_up_dy
            } else {
                self.face_down_dy
            };
            y += dy;
        }
        Rectangle::new(
            Point::new(self.col_x[col], y),
            Size::new(self.card_w, self.card_h),
        )
    }
}

impl SpiderCanvasProgram {
    fn hit_tableau(&self, lay: &SpiderLayout, pos: Point) -> Option<(usize, usize, Rectangle)> {
        for c in 0..10 {
            let col = &self.game.tableau[c];
            if col.is_empty() {
                let r = lay.tableau_slot_rect(c);
                if r.contains(pos) {
                    return Some((c, 0, r));
                }
            } else {
                for row in (0..col.len()).rev() {
                    let r = lay.tableau_card_rect(&self.game, c, row);
                    if r.contains(pos) {
                        return Some((c, row, r));
                    }
                }
            }
        }
        None
    }

    fn best_drop_column(
        &self,
        lay: &SpiderLayout,
        from_col: usize,
        card_index: usize,
        drag_rect: Rectangle,
    ) -> Option<usize> {
        let mut best: Option<(usize, f32)> = None;
        for dst in 0..10 {
            if !self.game.can_move(from_col, card_index, dst) {
                continue;
            }
            let target_rect = if self.game.tableau[dst].is_empty() {
                lay.tableau_slot_rect(dst)
            } else {
                lay.tableau_card_rect(&self.game, dst, self.game.tableau[dst].len() - 1)
            };
            let area = overlap_area(drag_rect, target_rect);
            if area > 0.0 && best.map_or(true, |(_, a)| area > a) {
                best = Some((dst, area));
            }
        }
        best.map(|(col, _)| col)
    }
}

impl Program<Message> for SpiderCanvasProgram {
    type State = SpiderDragState;

    fn update(
        &self,
        state: &mut Self::State,
        event: Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> (canvas::event::Status, Option<Message>) {
        if self.game.won {
            state.dragging = None;
            state.selected = None;
            return (canvas::event::Status::Ignored, None);
        }

        let lay = SpiderLayout::compute(bounds.size(), &self.game);

        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                let Some(pos) = cursor.position_in(bounds) else {
                    state.selected = None;
                    return (canvas::event::Status::Ignored, None);
                };

                // Click Stock to deal a new row of 10 cards
                if self.game.remaining_deals() > 0
                    && lay
                        .stock_hit_rect(self.game.remaining_deals())
                        .contains(pos)
                {
                    state.selected = None;
                    state.dragging = None;
                    return (
                        canvas::event::Status::Captured,
                        Some(Message::SpiderDealRow),
                    );
                }

                if let Some((col, idx, rect)) = self.hit_tableau(&lay, pos) {
                    if let Some((sel_col, sel_idx)) = state.selected {
                        if sel_col != col && self.game.can_move(sel_col, sel_idx, col) {
                            state.selected = None;
                            state.last_click = None;
                            return (
                                canvas::event::Status::Captured,
                                Some(Message::SpiderMove(sel_col, sel_idx, col)),
                            );
                        }
                    }

                    if self.game.is_movable_run(col, idx) {
                        let cards = self.game.tableau[col][idx..].to_vec();
                        state.dragging = Some(SpiderDrag {
                            from_col: col,
                            card_index: idx,
                            cards,
                            grab_offset: Point::new(pos.x - rect.x, pos.y - rect.y),
                            start_pos: pos,
                            cursor_pos: pos,
                            moved_enough: false,
                        });
                        return (canvas::event::Status::Captured, None);
                    }
                }
                state.selected = None;
                (canvas::event::Status::Ignored, None)
            }
            Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                if let Some(drag) = &mut state.dragging {
                    if let Some(pos) = cursor.position_in(bounds) {
                        drag.cursor_pos = pos;
                        let dx = pos.x - drag.start_pos.x;
                        let dy = pos.y - drag.start_pos.y;
                        if dx * dx + dy * dy > 25.0 {
                            drag.moved_enough = true;
                        }
                        return (canvas::event::Status::Captured, None);
                    }
                }
                (canvas::event::Status::Ignored, None)
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                let Some(drag) = state.dragging.take() else {
                    return (canvas::event::Status::Ignored, None);
                };

                if drag.moved_enough {
                    let drop_rect = Rectangle::new(
                        Point::new(
                            drag.cursor_pos.x - drag.grab_offset.x,
                            drag.cursor_pos.y - drag.grab_offset.y,
                        ),
                        Size::new(lay.card_w, lay.card_h),
                    );
                    state.selected = None;
                    state.last_click = None;
                    if let Some(dst) =
                        self.best_drop_column(&lay, drag.from_col, drag.card_index, drop_rect)
                    {
                        return (
                            canvas::event::Status::Captured,
                            Some(Message::SpiderMove(drag.from_col, drag.card_index, dst)),
                        );
                    }
                    return (canvas::event::Status::Captured, None);
                }

                let now = Instant::now();
                let is_double = state.last_click.is_some_and(|(c, i, t)| {
                    c == drag.from_col
                        && i == drag.card_index
                        && now.duration_since(t).as_millis() < 420
                });
                if is_double {
                    state.last_click = None;
                    state.selected = None;
                    return (
                        canvas::event::Status::Captured,
                        Some(Message::SpiderAutoMove(drag.from_col, drag.card_index)),
                    );
                }

                state.last_click = Some((drag.from_col, drag.card_index, now));
                if state.selected == Some((drag.from_col, drag.card_index)) {
                    state.selected = None;
                } else {
                    state.selected = Some((drag.from_col, drag.card_index));
                }
                (canvas::event::Status::Captured, None)
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)) => {
                if let Some(pos) = cursor.position_in(bounds) {
                    if let Some((col, idx, _)) = self.hit_tableau(&lay, pos) {
                        if self.game.is_movable_run(col, idx) {
                            state.selected = None;
                            return (
                                canvas::event::Status::Captured,
                                Some(Message::SpiderAutoMove(col, idx)),
                            );
                        }
                    }
                }
                (canvas::event::Status::Ignored, None)
            }
            _ => (canvas::event::Status::Ignored, None),
        }
    }

    fn mouse_interaction(
        &self,
        state: &Self::State,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        if state.dragging.as_ref().is_some_and(|d| d.moved_enough) {
            return mouse::Interaction::Grabbing;
        }
        if let Some(pos) = cursor.position_in(bounds) {
            let lay = SpiderLayout::compute(bounds.size(), &self.game);
            if self.game.remaining_deals() > 0
                && lay
                    .stock_hit_rect(self.game.remaining_deals())
                    .contains(pos)
            {
                return mouse::Interaction::Pointer;
            }
            if let Some((col, idx, _)) = self.hit_tableau(&lay, pos) {
                if self.game.is_movable_run(col, idx) {
                    return mouse::Interaction::Pointer;
                }
            }
        }
        mouse::Interaction::default()
    }

    fn draw(
        &self,
        state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        draw_felt_background(&mut frame, bounds.size(), self.settings.table_felt);

        let lay = SpiderLayout::compute(bounds.size(), &self.game);
        let dragging = state.dragging.as_ref().filter(|d| d.moved_enough);
        let hint = self.game.hint;

        // 1. Staggered Stock Pile on top-left (exact Microsoft Spider Solitaire!)
        let deals = self.game.remaining_deals();
        if deals == 0 {
            draw_slot(
                &mut frame,
                lay.stock_layer_rect(0),
                SlotEmblem::Empty,
                false,
            );
        } else {
            for layer in 0..deals {
                draw_card_back(
                    &mut frame,
                    lay.stock_layer_rect(layer),
                    self.settings.card_back,
                    false,
                );
            }
        }

        // 2. 8 Completed Foundation Slots with Spider emblem on top-right
        for i in 0..8 {
            let rect = lay.foundation_rect(i);
            if let Some(&suit) = self.game.completed.get(i) {
                draw_card_face(
                    &mut frame,
                    rect,
                    Card::new(suit, Rank::KING, true),
                    CardDrawOpts {
                        four_color: self.settings.four_color_deck,
                        ..Default::default()
                    },
                );
            } else {
                draw_slot(&mut frame, rect, SlotEmblem::Spider, false);
            }
        }

        // 3. 10 Tableau Columns with authentic dimmed non-movable cards
        for c in 0..10 {
            let slot = lay.tableau_slot_rect(c);
            let is_hint_dst = hint.is_some_and(|h| h.to_col == c);
            draw_slot(
                &mut frame,
                slot,
                SlotEmblem::Empty,
                is_hint_dst && self.game.tableau[c].is_empty(),
            );

            let movable_start = self.game.movable_run_start(c);
            let col = &self.game.tableau[c];
            for (row, &card) in col.iter().enumerate() {
                if dragging.is_some_and(|d| d.from_col == c && row >= d.card_index) {
                    continue;
                }
                let rect = lay.tableau_card_rect(&self.game, c, row);
                if card.face_up {
                    let dimmed = row < movable_start;
                    let is_hint_src = hint.is_some_and(|h| h.from_col == c && row >= h.card_index);
                    let is_hint_top_dst = is_hint_dst && row + 1 == col.len();
                    let is_selected = state.selected.is_some_and(|(sc, si)| sc == c && row >= si);
                    draw_card_face(
                        &mut frame,
                        rect,
                        card,
                        CardDrawOpts {
                            four_color: self.settings.four_color_deck,
                            dimmed,
                            selected: is_selected,
                            hinted: is_hint_src || is_hint_top_dst,
                            ..Default::default()
                        },
                    );
                } else {
                    draw_card_back(&mut frame, rect, self.settings.card_back, false);
                }
            }
        }

        // 4. Dragged run on top
        if let Some(drag) = dragging {
            let base_x = drag.cursor_pos.x - drag.grab_offset.x;
            let base_y = drag.cursor_pos.y - drag.grab_offset.y;
            for (i, &card) in drag.cards.iter().enumerate() {
                let rect = Rectangle::new(
                    Point::new(base_x, base_y + i as f32 * lay.face_up_dy),
                    Size::new(lay.card_w, lay.card_h),
                );
                draw_card_face(
                    &mut frame,
                    rect,
                    card,
                    CardDrawOpts {
                        four_color: self.settings.four_color_deck,
                        lifted: true,
                        ..Default::default()
                    },
                );
            }
        }

        self.cascade.draw(
            &mut frame,
            bounds.size(),
            lay.card_w,
            lay.card_h,
            self.settings.four_color_deck,
        );

        vec![frame.into_geometry()]
    }
}
