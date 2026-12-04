use crate::core::card::{Card, Suit};
use crate::core::storage::{format_duration, Settings};
use crate::games::freecell::{FreeCellGame, FreeCellPile};
use crate::messages::Message;
use crate::theme::fluent::{
    accent_button_style, felt_action_button_style, felt_colors, rgb, rgba, FluentPalette,
};
use crate::theme::icons;
use crate::ui::canvas_utils::draw_crown_icon;
use crate::ui::games::card_canvas::{
    draw_card_face, draw_felt_background, draw_slot, CardDrawOpts, SlotEmblem, VictoryCascade,
};
use crate::ui::games::klondike_view::overlap_area;
use iced::widget::canvas::{self, Event, Frame, Geometry, Program};
use iced::widget::{button, column, container, row, stack, text, text_input, Canvas, Space};
use iced::{
    alignment, mouse, Background, Border, Color, Element, Font, Length, Point, Rectangle, Renderer,
    Size, Theme,
};
use std::time::Instant;

pub struct FreeCellViewState<'a> {
    pub game: &'a FreeCellGame,
    pub settings: &'a Settings,
    pub palette: FluentPalette,
    pub cascade: &'a VictoryCascade,
    pub show_deal_picker: bool,
    pub deal_input: &'a str,
}

pub fn view_freecell(state: FreeCellViewState<'_>) -> Element<'_, Message> {
    let game = state.game;
    let (_, edge_col) = felt_colors(state.settings.table_felt);

    let deal_badge = container(
        text(format!("DEAL #{}", game.deal_number))
            .size(12.5)
            .font(Font {
                weight: iced::font::Weight::Semibold,
                ..Font::DEFAULT
            })
            .color(Color::WHITE),
    )
    .padding([5, 12])
    .style(|_| container::Style {
        background: Some(Background::Color(rgba(0x00, 0x00, 0x00, 0.28))),
        border: Border {
            color: rgba(0xFF, 0xFF, 0xFF, 0.16),
            width: 1.0,
            radius: 6.0.into(),
        },
        ..Default::default()
    });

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
    .on_press(Message::FreeCellDaily);

    let top_hud = container(
        row![
            deal_badge,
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

    let mut page_col = column![top_hud].width(Length::Fill).height(Length::Fill);

    if state.show_deal_picker {
        let picker = container(
            row![
                text("Select Classic Microsoft FreeCell Deal # (1 - 32000):")
                    .size(13)
                    .color(Color::WHITE),
                text_input("11982", state.deal_input)
                    .on_input(Message::FreeCellDealInput)
                    .on_submit(Message::FreeCellApplyDealInput)
                    .width(Length::Fixed(96.0))
                    .size(13),
                button(text("Play Deal").size(12.5))
                    .padding([6, 14])
                    .style(felt_action_button_style(true))
                    .on_press(Message::FreeCellApplyDealInput),
                button(text("Deal #1").size(12.5))
                    .padding([6, 10])
                    .style(felt_action_button_style(false))
                    .on_press(Message::FreeCellNewDeal(1)),
                button(text("Deal #617").size(12.5))
                    .padding([6, 10])
                    .style(felt_action_button_style(false))
                    .on_press(Message::FreeCellNewDeal(617)),
            ]
            .spacing(10)
            .align_y(alignment::Vertical::Center),
        )
        .padding([8, 18])
        .width(Length::Fill)
        .style(|_| container::Style {
            background: Some(Background::Color(rgba(0x00, 0x00, 0x00, 0.34))),
            ..Default::default()
        });
        page_col = page_col.push(picker);
    }

    let canvas_widget = Canvas::new(FreeCellCanvasProgram {
        game: game.clone(),
        settings: state.settings.clone(),
        cascade: state.cascade.clone(),
    })
    .width(Length::Fill)
    .height(Length::Fill);

    let board_layer: Element<'_, Message> = if game.won {
        let win_overlay = container(
            container(
                column![
                    text("FreeCell Complete!")
                        .size(26)
                        .font(Font {
                            weight: iced::font::Weight::Semibold,
                            ..Font::DEFAULT
                        })
                        .color(Color::WHITE),
                    text(format!(
                        "Deal #{}  •  Time {}  •  {} Moves",
                        game.deal_number,
                        format_duration(game.elapsed_secs),
                        game.moves
                    ))
                    .size(14)
                    .color(Color::from_rgba(1.0, 1.0, 1.0, 0.90)),
                    Space::with_height(8),
                    button(text("Play Next Deal").size(14))
                        .padding([9, 22])
                        .style(accent_button_style(state.palette))
                        .on_press(Message::FreeCellNewDeal(game.deal_number.saturating_add(1))),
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
            .on_press(Message::FreeCellNewRandom),
            button(text("Select Deal").size(13))
                .padding([7, 14])
                .style(felt_action_button_style(state.show_deal_picker))
                .on_press(Message::FreeCellToggleDealPicker),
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
            .on_press_maybe(game.can_undo().then_some(Message::FreeCellUndo)),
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
            .on_press(Message::FreeCellHint),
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

    container(page_col.push(board_layer).push(bottom_bar))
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

// ---------- FreeCell Interactive Canvas ----------

struct FreeCellCanvasProgram {
    game: FreeCellGame,
    settings: Settings,
    cascade: VictoryCascade,
}

#[derive(Default)]
struct FreeCellDragState {
    selected: Option<(FreeCellPile, usize)>,
    dragging: Option<FreeCellDrag>,
    last_click: Option<(FreeCellPile, usize, Instant)>,
}

struct FreeCellDrag {
    from: FreeCellPile,
    card_index: usize,
    cards: Vec<Card>,
    grab_offset: Point,
    start_pos: Point,
    cursor_pos: Point,
    moved_enough: bool,
}

struct FreeCellLayout {
    card_w: f32,
    card_h: f32,
    free_x: [f32; 4],
    found_x: [f32; 4],
    crown_center: Point,
    tab_x: [f32; 8],
    top_y: f32,
    tab_y: f32,
    card_dy: f32,
}

impl FreeCellLayout {
    fn compute(size: Size, game: &FreeCellGame) -> Self {
        let pad_x = (size.width * 0.028).clamp(14.0, 34.0);
        let gap = (size.width * 0.012).clamp(8.0, 16.0);
        let center_gap = (size.width * 0.055).clamp(44.0, 74.0);
        let usable_top = (size.width - pad_x * 2.0 - gap * 6.0 - center_gap).max(360.0);
        let card_w = (usable_top / 8.0).clamp(62.0, 106.0);
        let card_h = card_w * 1.40;

        let top_total = card_w * 8.0 + gap * 6.0 + center_gap;
        let top_start = (size.width - top_total) * 0.5;
        let mut free_x = [0.0; 4];
        for (i, x) in free_x.iter_mut().enumerate() {
            *x = top_start + i as f32 * (card_w + gap);
        }
        let found_start = top_start + 4.0 * card_w + 3.0 * gap + center_gap;
        let mut found_x = [0.0; 4];
        for (i, x) in found_x.iter_mut().enumerate() {
            *x = found_start + i as f32 * (card_w + gap);
        }

        let top_y = 16.0;
        let crown_center = Point::new(
            top_start + 4.0 * card_w + 3.0 * gap + center_gap * 0.5,
            top_y + card_h * 0.5,
        );

        let tab_gap = (gap * 1.25).clamp(10.0, 20.0);
        let tab_total = card_w * 8.0 + tab_gap * 7.0;
        let tab_start = (size.width - tab_total) * 0.5;
        let mut tab_x = [0.0; 8];
        for (i, x) in tab_x.iter_mut().enumerate() {
            *x = tab_start + i as f32 * (card_w + tab_gap);
        }

        let tab_y = top_y + card_h + 22.0;
        let max_cards = game.tableau.iter().map(|c| c.len()).max().unwrap_or(1);
        let avail_h = (size.height - tab_y - card_h - 14.0).max(80.0);
        let ideal_dy = (card_h * 0.255).clamp(22.0, 34.0);
        let card_dy = if max_cards > 1 {
            ideal_dy.min(avail_h / (max_cards as f32 - 1.0)).max(15.0)
        } else {
            ideal_dy
        };

        Self {
            card_w,
            card_h,
            free_x,
            found_x,
            crown_center,
            tab_x,
            top_y,
            tab_y,
            card_dy,
        }
    }

    fn free_rect(&self, i: usize) -> Rectangle {
        Rectangle::new(
            Point::new(self.free_x[i], self.top_y),
            Size::new(self.card_w, self.card_h),
        )
    }

    fn found_rect(&self, i: usize) -> Rectangle {
        Rectangle::new(
            Point::new(self.found_x[i], self.top_y),
            Size::new(self.card_w, self.card_h),
        )
    }

    fn tab_slot_rect(&self, c: usize) -> Rectangle {
        Rectangle::new(
            Point::new(self.tab_x[c], self.tab_y),
            Size::new(self.card_w, self.card_h),
        )
    }

    fn tab_card_rect(&self, c: usize, row: usize) -> Rectangle {
        Rectangle::new(
            Point::new(self.tab_x[c], self.tab_y + row as f32 * self.card_dy),
            Size::new(self.card_w, self.card_h),
        )
    }
}

impl FreeCellCanvasProgram {
    fn hit_pile(
        &self,
        lay: &FreeCellLayout,
        pos: Point,
    ) -> Option<(FreeCellPile, usize, Rectangle)> {
        for i in 0..4 {
            let r = lay.free_rect(i);
            if r.contains(pos) {
                return Some((FreeCellPile::FreeCell(i), 0, r));
            }
        }
        for f in 0..4 {
            let r = lay.found_rect(f);
            if r.contains(pos) {
                let idx = self.game.foundations[f].len().saturating_sub(1);
                return Some((FreeCellPile::Foundation(f), idx, r));
            }
        }
        for c in 0..8 {
            let col = &self.game.tableau[c];
            if col.is_empty() {
                let r = lay.tab_slot_rect(c);
                if r.contains(pos) {
                    return Some((FreeCellPile::Tableau(c), 0, r));
                }
            } else {
                for row in (0..col.len()).rev() {
                    let r = lay.tab_card_rect(c, row);
                    if r.contains(pos) {
                        return Some((FreeCellPile::Tableau(c), row, r));
                    }
                }
            }
        }
        None
    }

    fn best_drop_target(
        &self,
        lay: &FreeCellLayout,
        from: FreeCellPile,
        card_index: usize,
        drag_rect: Rectangle,
    ) -> Option<FreeCellPile> {
        let mut best: Option<(FreeCellPile, f32)> = None;
        for f in 0..4 {
            let target = FreeCellPile::Foundation(f);
            if self.game.can_move(from, card_index, target) {
                let area = overlap_area(drag_rect, lay.found_rect(f));
                if area > 0.0 && best.map_or(true, |(_, a)| area > a) {
                    best = Some((target, area));
                }
            }
        }
        for i in 0..4 {
            let target = FreeCellPile::FreeCell(i);
            if self.game.can_move(from, card_index, target) {
                let area = overlap_area(drag_rect, lay.free_rect(i));
                if area > 0.0 && best.map_or(true, |(_, a)| area > a) {
                    best = Some((target, area));
                }
            }
        }
        for c in 0..8 {
            let target = FreeCellPile::Tableau(c);
            if self.game.can_move(from, card_index, target) {
                let target_rect = if self.game.tableau[c].is_empty() {
                    lay.tab_slot_rect(c)
                } else {
                    lay.tab_card_rect(c, self.game.tableau[c].len() - 1)
                };
                let area = overlap_area(drag_rect, target_rect);
                if area > 0.0 && best.map_or(true, |(_, a)| area > a) {
                    best = Some((target, area));
                }
            }
        }
        best.map(|(p, _)| p)
    }
}

impl Program<Message> for FreeCellCanvasProgram {
    type State = FreeCellDragState;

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

        let lay = FreeCellLayout::compute(bounds.size(), &self.game);

        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                let Some(pos) = cursor.position_in(bounds) else {
                    state.selected = None;
                    return (canvas::event::Status::Ignored, None);
                };

                if let Some((pile, idx, rect)) = self.hit_pile(&lay, pos) {
                    if let Some((sel_from, sel_idx)) = state.selected {
                        if sel_from != pile && self.game.can_move(sel_from, sel_idx, pile) {
                            state.selected = None;
                            state.last_click = None;
                            return (
                                canvas::event::Status::Captured,
                                Some(Message::FreeCellMove(sel_from, sel_idx, pile)),
                            );
                        }
                    }

                    if let Some(cards) = self.game.movable_cards(pile, idx) {
                        state.dragging = Some(FreeCellDrag {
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
                            Some(Message::FreeCellMove(drag.from, drag.card_index, target)),
                        );
                    }
                    return (canvas::event::Status::Captured, None);
                }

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
                        Some(Message::FreeCellAutoMove(drag.from, drag.card_index)),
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
                if let Some(pos) = cursor.position_in(bounds) {
                    if let Some((pile, idx, _)) = self.hit_pile(&lay, pos) {
                        if self.game.movable_cards(pile, idx).is_some() {
                            state.selected = None;
                            return (
                                canvas::event::Status::Captured,
                                Some(Message::FreeCellAutoMove(pile, idx)),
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
            let lay = FreeCellLayout::compute(bounds.size(), &self.game);
            if let Some((pile, idx, _)) = self.hit_pile(&lay, pos) {
                if self.game.movable_cards(pile, idx).is_some() {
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

        let lay = FreeCellLayout::compute(bounds.size(), &self.game);
        let dragging = state.dragging.as_ref().filter(|d| d.moved_enough);
        let hint = self.game.hint;

        // 1. 4 Free Cells (Top-Left)
        for i in 0..4 {
            let rect = lay.free_rect(i);
            let is_hint_dst = hint.is_some_and(|h| h.to == FreeCellPile::FreeCell(i));
            draw_slot(&mut frame, rect, SlotEmblem::Empty, is_hint_dst);

            if let Some(card) = self.game.free_cells[i] {
                if !dragging.is_some_and(|d| d.from == FreeCellPile::FreeCell(i)) {
                    draw_card_face(
                        &mut frame,
                        rect,
                        card,
                        CardDrawOpts {
                            four_color: self.settings.four_color_deck,
                            selected: state.selected == Some((FreeCellPile::FreeCell(i), 0)),
                            hinted: hint.is_some_and(|h| h.from == FreeCellPile::FreeCell(i)),
                            ..Default::default()
                        },
                    );
                }
            }
        }

        // 2. Iconic Golden FreeCell Crown Emblem between Free Cells and Foundations
        draw_crown_icon(
            &mut frame,
            lay.crown_center,
            (lay.card_w * 0.42).clamp(24.0, 42.0),
            rgb(0xEC, 0xB8, 0x2E),
        );

        // 3. 4 Foundations (Top-Right)
        let emblems = [Suit::Spades, Suit::Diamonds, Suit::Hearts, Suit::Clubs];
        for (f, &emblem) in emblems.iter().enumerate() {
            let rect = lay.found_rect(f);
            let is_hint_dst = hint.is_some_and(|h| h.to == FreeCellPile::Foundation(f));
            draw_slot(&mut frame, rect, SlotEmblem::Suit(emblem), is_hint_dst);
            if let Some(&top) = self.game.foundations[f].last() {
                draw_card_face(
                    &mut frame,
                    rect,
                    top,
                    CardDrawOpts {
                        four_color: self.settings.four_color_deck,
                        hinted: is_hint_dst,
                        ..Default::default()
                    },
                );
            }
        }

        // 4. 8 Face-Up Tableau Columns
        for c in 0..8 {
            let slot = lay.tab_slot_rect(c);
            let is_hint_dst = hint.is_some_and(|h| h.to == FreeCellPile::Tableau(c));
            draw_slot(
                &mut frame,
                slot,
                SlotEmblem::Empty,
                is_hint_dst && self.game.tableau[c].is_empty(),
            );

            let col = &self.game.tableau[c];
            for (row, &card) in col.iter().enumerate() {
                if dragging
                    .is_some_and(|d| d.from == FreeCellPile::Tableau(c) && row >= d.card_index)
                {
                    continue;
                }
                let rect = lay.tab_card_rect(c, row);
                let is_hint_src =
                    hint.is_some_and(|h| h.from == FreeCellPile::Tableau(c) && row >= h.card_index);
                let is_hint_top_dst = is_hint_dst && row + 1 == col.len();
                let is_selected = state
                    .selected
                    .is_some_and(|(p, si)| p == FreeCellPile::Tableau(c) && row >= si);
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
            }
        }

        // 5. Dragged supermove stack on top
        if let Some(drag) = dragging {
            let base_x = drag.cursor_pos.x - drag.grab_offset.x;
            let base_y = drag.cursor_pos.y - drag.grab_offset.y;
            for (i, &card) in drag.cards.iter().enumerate() {
                let rect = Rectangle::new(
                    Point::new(base_x, base_y + i as f32 * lay.card_dy),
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
