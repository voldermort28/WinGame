use crate::core::card::{Card, Suit};
use crate::core::storage::{format_duration, Settings};
use crate::games::klondike::{DrawMode, KlondikeGame, KlondikePile};
use crate::messages::Message;
use crate::theme::fluent::{
    accent_button_style, felt_action_button_style, felt_colors, rgba, FluentPalette,
};
use crate::theme::icons;
use crate::ui::games::card_canvas::{
    draw_card_back, draw_card_face, draw_felt_background, draw_slot, CardDrawOpts, SlotEmblem,
    VictoryCascade,
};
use iced::widget::canvas::{self, Event, Frame, Geometry, Program};
use iced::widget::{button, column, container, row, stack, text, Canvas, Space};
use iced::{
    alignment, mouse, Background, Border, Color, Element, Font, Length, Point, Rectangle, Renderer,
    Size, Theme,
};
use std::time::Instant;

pub fn view_klondike<'a>(
    game: &'a KlondikeGame,
    settings: &'a Settings,
    palette: FluentPalette,
    cascade: &'a VictoryCascade,
) -> Element<'a, Message> {
    let (_, edge_col) = felt_colors(settings.table_felt);

    // Top HUD strip inside the felt (matching Microsoft Solitaire Collection Classic)
    let draw_toggle = row![
        button(text("Draw 1").size(12.5))
            .padding([5, 11])
            .style(felt_action_button_style(
                game.draw_mode == DrawMode::DrawOne
            ))
            .on_press(Message::KlondikeNewGame(DrawMode::DrawOne)),
        button(text("Draw 3").size(12.5))
            .padding([5, 11])
            .style(felt_action_button_style(
                game.draw_mode == DrawMode::DrawThree
            ))
            .on_press(Message::KlondikeNewGame(DrawMode::DrawThree)),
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
    .on_press(Message::KlondikeDaily);

    let top_hud = container(
        row![
            draw_toggle,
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

    // Main interactive felt board
    let canvas_widget = Canvas::new(KlondikeCanvasProgram {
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
                    text("Solitaire Complete!")
                        .size(26)
                        .font(Font {
                            weight: iced::font::Weight::Semibold,
                            ..Font::DEFAULT
                        })
                        .color(Color::WHITE),
                    text(format!(
                        "Score {}  •  Time {}  •  {} Moves",
                        game.score,
                        format_duration(game.elapsed_secs),
                        game.moves
                    ))
                    .size(14)
                    .color(Color::from_rgba(1.0, 1.0, 1.0, 0.90)),
                    Space::with_height(8),
                    button(text("Play New Deal").size(14))
                        .padding([9, 22])
                        .style(accent_button_style(palette))
                        .on_press(Message::KlondikeNewGame(game.draw_mode)),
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

    // Bottom translucent action bar (New Game, Undo, Hint, Auto-Complete)
    let mut bottom_row = row![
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
        .on_press(Message::KlondikeNewGame(game.draw_mode)),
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
        .on_press_maybe(game.can_undo().then_some(Message::KlondikeUndo)),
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
        .on_press(Message::KlondikeHint),
        Space::with_width(Length::Fill),
    ]
    .spacing(10)
    .align_y(alignment::Vertical::Center)
    .width(Length::Fill);

    if game.can_auto_complete() {
        bottom_row = bottom_row.push(
            button(text("Auto-Complete").size(13.5).font(Font {
                weight: iced::font::Weight::Medium,
                ..Font::DEFAULT
            }))
            .padding([8, 18])
            .style(felt_action_button_style(true))
            .on_press(Message::KlondikeStartAutoComplete),
        );
    }

    let bottom_bar = container(bottom_row)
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

// ---------- Klondike Interactive Canvas ----------

struct KlondikeCanvasProgram {
    game: KlondikeGame,
    settings: Settings,
    cascade: VictoryCascade,
}

#[derive(Default)]
struct KlondikeDragState {
    selected: Option<(KlondikePile, usize)>,
    dragging: Option<KlondikeDrag>,
    last_click: Option<(KlondikePile, usize, Instant)>,
}

struct KlondikeDrag {
    from: KlondikePile,
    card_index: usize,
    cards: Vec<Card>,
    grab_offset: Point,
    start_pos: Point,
    cursor_pos: Point,
    moved_enough: bool,
}

struct KlondikeLayout {
    card_w: f32,
    card_h: f32,
    col_x: [f32; 7],
    top_y: f32,
    tab_y: f32,
    face_down_dy: f32,
    face_up_dy: f32,
}

impl KlondikeLayout {
    fn compute(size: Size, game: &KlondikeGame) -> Self {
        let pad_x = (size.width * 0.035).clamp(16.0, 44.0);
        let gap = (size.width * 0.016).clamp(10.0, 22.0);
        let usable_w = (size.width - pad_x * 2.0 - gap * 6.0).max(280.0);
        let card_w = (usable_w / 7.0).clamp(64.0, 118.0);
        let card_h = card_w * 1.40;
        let total_w = card_w * 7.0 + gap * 6.0;
        let start_x = (size.width - total_w) * 0.5;
        let mut col_x = [0.0; 7];
        for (i, x) in col_x.iter_mut().enumerate() {
            *x = start_x + i as f32 * (card_w + gap);
        }
        let top_y = 18.0;
        let tab_y = top_y + card_h + 22.0;

        // Dynamically compress face-up vertical step if a column gets very tall
        let max_cards = game.tableau.iter().map(|c| c.len()).max().unwrap_or(1);
        let avail_h = (size.height - tab_y - card_h - 14.0).max(80.0);
        let ideal_up = (card_h * 0.255).clamp(22.0, 34.0);
        let ideal_down = (card_h * 0.11).clamp(10.0, 16.0);
        let face_up_dy = if max_cards > 1 {
            ideal_up.min(avail_h / (max_cards as f32 - 1.0)).max(16.0)
        } else {
            ideal_up
        };
        let face_down_dy = ideal_down.min(face_up_dy * 0.65);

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

    fn stock_rect(&self) -> Rectangle {
        Rectangle::new(
            Point::new(self.col_x[0], self.top_y),
            Size::new(self.card_w, self.card_h),
        )
    }

    fn waste_card_rect(&self, fan_slot: usize) -> Rectangle {
        let fan_dx = (self.card_w * 0.26).clamp(18.0, 30.0);
        Rectangle::new(
            Point::new(self.col_x[1] + fan_slot as f32 * fan_dx, self.top_y),
            Size::new(self.card_w, self.card_h),
        )
    }

    fn foundation_rect(&self, idx: usize) -> Rectangle {
        Rectangle::new(
            Point::new(self.col_x[3 + idx], self.top_y),
            Size::new(self.card_w, self.card_h),
        )
    }

    fn tableau_card_rect(&self, game: &KlondikeGame, col_idx: usize, row: usize) -> Rectangle {
        let mut y = self.tab_y;
        for i in 0..row {
            let dy = if game.tableau[col_idx][i].face_up {
                self.face_up_dy
            } else {
                self.face_down_dy
            };
            y += dy;
        }
        Rectangle::new(
            Point::new(self.col_x[col_idx], y),
            Size::new(self.card_w, self.card_h),
        )
    }

    fn tableau_slot_rect(&self, col_idx: usize) -> Rectangle {
        Rectangle::new(
            Point::new(self.col_x[col_idx], self.tab_y),
            Size::new(self.card_w, self.card_h),
        )
    }
}

impl KlondikeCanvasProgram {
    fn hit_card(
        &self,
        lay: &KlondikeLayout,
        pos: Point,
    ) -> Option<(KlondikePile, usize, Rectangle)> {
        if lay.stock_rect().contains(pos) {
            return Some((KlondikePile::Stock, 0, lay.stock_rect()));
        }
        // Waste top card (fanned up to 3 in DrawThree)
        if !self.game.waste.is_empty() {
            let visible = match self.game.draw_mode {
                DrawMode::DrawOne => 1,
                DrawMode::DrawThree => self.game.waste.len().min(3),
            };
            let top_rect = lay.waste_card_rect(visible - 1);
            if top_rect.contains(pos) {
                return Some((KlondikePile::Waste, self.game.waste.len() - 1, top_rect));
            }
        }
        // Foundations
        for f in 0..4 {
            let r = lay.foundation_rect(f);
            if r.contains(pos) {
                let idx = self.game.foundations[f].len().saturating_sub(1);
                return Some((KlondikePile::Foundation(f), idx, r));
            }
        }
        // Tableau (check top-most card first!)
        for t in 0..7 {
            let col = &self.game.tableau[t];
            if col.is_empty() {
                let r = lay.tableau_slot_rect(t);
                if r.contains(pos) {
                    return Some((KlondikePile::Tableau(t), 0, r));
                }
            } else {
                for row in (0..col.len()).rev() {
                    let r = lay.tableau_card_rect(&self.game, t, row);
                    if r.contains(pos) {
                        return Some((KlondikePile::Tableau(t), row, r));
                    }
                }
            }
        }
        None
    }

    fn best_drop_target(
        &self,
        lay: &KlondikeLayout,
        from: KlondikePile,
        card_index: usize,
        drag_rect: Rectangle,
    ) -> Option<KlondikePile> {
        let mut best: Option<(KlondikePile, f32)> = None;
        for f in 0..4 {
            let target = KlondikePile::Foundation(f);
            if self.game.can_move(from, card_index, target) {
                let area = overlap_area(drag_rect, lay.foundation_rect(f));
                if area > 0.0 && best.map_or(true, |(_, a)| area > a) {
                    best = Some((target, area));
                }
            }
        }
        for t in 0..7 {
            let target = KlondikePile::Tableau(t);
            if self.game.can_move(from, card_index, target) {
                let target_rect = if self.game.tableau[t].is_empty() {
                    lay.tableau_slot_rect(t)
                } else {
                    lay.tableau_card_rect(&self.game, t, self.game.tableau[t].len() - 1)
                };
                let area = overlap_area(drag_rect, target_rect);
                if area > 0.0 && best.map_or(true, |(_, a)| area > a) {
                    best = Some((target, area));
                }
            }
        }
        best.map(|(pile, _)| pile)
    }
}

impl Program<Message> for KlondikeCanvasProgram {
    type State = KlondikeDragState;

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

        let lay = KlondikeLayout::compute(bounds.size(), &self.game);

        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                let Some(pos) = cursor.position_in(bounds) else {
                    state.selected = None;
                    return (canvas::event::Status::Ignored, None);
                };

                if let Some((pile, idx, rect)) = self.hit_card(&lay, pos) {
                    if pile == KlondikePile::Stock {
                        state.selected = None;
                        state.dragging = None;
                        return (
                            canvas::event::Status::Captured,
                            Some(Message::KlondikeDrawStock),
                        );
                    }

                    // If we already selected a card, try click-to-move onto this pile first!
                    if let Some((sel_from, sel_idx)) = state.selected {
                        if sel_from != pile && self.game.can_move(sel_from, sel_idx, pile) {
                            state.selected = None;
                            state.last_click = None;
                            return (
                                canvas::event::Status::Captured,
                                Some(Message::KlondikeMove(sel_from, sel_idx, pile)),
                            );
                        }
                    }

                    // Start potential drag if the clicked card is movable
                    if let Some(cards) = self.game.movable_cards(pile, idx) {
                        state.dragging = Some(KlondikeDrag {
                            from: pile,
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
                    if let Some(target) =
                        self.best_drop_target(&lay, drag.from, drag.card_index, drop_rect)
                    {
                        return (
                            canvas::event::Status::Captured,
                            Some(Message::KlondikeMove(drag.from, drag.card_index, target)),
                        );
                    }
                    return (canvas::event::Status::Captured, None);
                }

                // Short click -> check for double-click auto-move or select toggle
                let now = Instant::now();
                let is_double = state.last_click.is_some_and(|(p, i, t)| {
                    p == drag.from
                        && i == drag.card_index
                        && now.duration_since(t).as_millis() < 420
                });
                if is_double {
                    state.last_click = None;
                    state.selected = None;
                    return (
                        canvas::event::Status::Captured,
                        Some(Message::KlondikeAutoMove(drag.from, drag.card_index)),
                    );
                }

                state.last_click = Some((drag.from, drag.card_index, now));
                if state.selected == Some((drag.from, drag.card_index)) {
                    state.selected = None;
                } else {
                    state.selected = Some((drag.from, drag.card_index));
                }
                (canvas::event::Status::Captured, None)
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)) => {
                // Right-click quick auto-move to Foundation/Tableau
                if let Some(pos) = cursor.position_in(bounds) {
                    if let Some((pile, idx, _)) = self.hit_card(&lay, pos) {
                        if self.game.movable_cards(pile, idx).is_some() {
                            state.selected = None;
                            return (
                                canvas::event::Status::Captured,
                                Some(Message::KlondikeAutoMove(pile, idx)),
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
            let lay = KlondikeLayout::compute(bounds.size(), &self.game);
            if let Some((pile, idx, _)) = self.hit_card(&lay, pos) {
                if pile == KlondikePile::Stock || self.game.movable_cards(pile, idx).is_some() {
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

        let lay = KlondikeLayout::compute(bounds.size(), &self.game);
        let dragging = state.dragging.as_ref().filter(|d| d.moved_enough);
        let hint = self.game.hint;

        // 1. Stock Pile
        let stock_hint = hint.is_some_and(|h| h.from == KlondikePile::Stock);
        if self.game.stock.is_empty() {
            draw_slot(
                &mut frame,
                lay.stock_rect(),
                SlotEmblem::Recycle,
                stock_hint,
            );
        } else {
            draw_card_back(
                &mut frame,
                lay.stock_rect(),
                self.settings.card_back,
                stock_hint,
            );
        }

        // 2. Waste Pile (fan up to 3 visible cards in Draw 3)
        if !self.game.waste.is_empty() {
            let visible = match self.game.draw_mode {
                DrawMode::DrawOne => 1,
                DrawMode::DrawThree => self.game.waste.len().min(3),
            };
            let start = self.game.waste.len() - visible;
            for (slot, idx) in (start..self.game.waste.len()).enumerate() {
                if dragging.is_some_and(|d| d.from == KlondikePile::Waste && idx == d.card_index) {
                    continue;
                }
                let card = self.game.waste[idx];
                let is_top = idx + 1 == self.game.waste.len();
                draw_card_face(
                    &mut frame,
                    lay.waste_card_rect(slot),
                    card,
                    CardDrawOpts {
                        four_color: self.settings.four_color_deck,
                        selected: is_top && state.selected == Some((KlondikePile::Waste, idx)),
                        hinted: is_top && hint.is_some_and(|h| h.from == KlondikePile::Waste),
                        ..Default::default()
                    },
                );
            }
        }

        // 3. Foundations (4 slots with subtle Spades/Hearts/Diamonds/Clubs outlines)
        let emblems = [Suit::Spades, Suit::Hearts, Suit::Diamonds, Suit::Clubs];
        for (f, &emblem) in emblems.iter().enumerate() {
            let rect = lay.foundation_rect(f);
            let is_hint_dst = hint.is_some_and(|h| h.to == KlondikePile::Foundation(f));
            draw_slot(&mut frame, rect, SlotEmblem::Suit(emblem), is_hint_dst);

            let hide_top = dragging.is_some_and(|d| d.from == KlondikePile::Foundation(f));
            let visible_len = if hide_top {
                self.game.foundations[f].len().saturating_sub(1)
            } else {
                self.game.foundations[f].len()
            };
            if visible_len > 0 {
                let top = self.game.foundations[f][visible_len - 1];
                draw_card_face(
                    &mut frame,
                    rect,
                    top,
                    CardDrawOpts {
                        four_color: self.settings.four_color_deck,
                        selected: state.selected
                            == Some((KlondikePile::Foundation(f), visible_len - 1)),
                        hinted: is_hint_dst,
                        ..Default::default()
                    },
                );
            }
        }

        // 4. 7 Tableau Columns
        for t in 0..7 {
            let slot = lay.tableau_slot_rect(t);
            let is_hint_dst = hint.is_some_and(|h| h.to == KlondikePile::Tableau(t));
            draw_slot(
                &mut frame,
                slot,
                SlotEmblem::Empty,
                is_hint_dst && self.game.tableau[t].is_empty(),
            );

            let col = &self.game.tableau[t];
            for (row, &card) in col.iter().enumerate() {
                if dragging
                    .is_some_and(|d| d.from == KlondikePile::Tableau(t) && row >= d.card_index)
                {
                    continue;
                }
                let rect = lay.tableau_card_rect(&self.game, t, row);
                if card.face_up {
                    let is_hint_src = hint
                        .is_some_and(|h| h.from == KlondikePile::Tableau(t) && row >= h.card_index);
                    let is_hint_top_dst = is_hint_dst && row + 1 == col.len();
                    let is_selected = state
                        .selected
                        .is_some_and(|(p, si)| p == KlondikePile::Tableau(t) && row >= si);
                    draw_card_face(
                        &mut frame,
                        rect,
                        card,
                        CardDrawOpts {
                            four_color: self.settings.four_color_deck,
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

        // 5. Actively dragged card stack on top with elevated Fluent shadow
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

        // 6. Victory Cascade animation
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

pub fn overlap_area(a: Rectangle, b: Rectangle) -> f32 {
    let x1 = a.x.max(b.x);
    let y1 = a.y.max(b.y);
    let x2 = (a.x + a.width).min(b.x + b.width);
    let y2 = (a.y + a.height).min(b.y + b.height);
    if x2 > x1 && y2 > y1 {
        (x2 - x1) * (y2 - y1)
    } else {
        0.0
    }
}
