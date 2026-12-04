use crate::core::card::{Card, Rank, Suit};
use crate::core::storage::{CardBackStyle, TableFelt};
use crate::theme::fluent::{felt_colors, rgb, rgba};
use crate::ui::canvas_utils::{
    draw_crown_icon, draw_spider_emblem, draw_suit_symbol, rounded_rect,
};
use iced::widget::canvas::gradient::Linear;
use iced::widget::canvas::{Frame, Path, Stroke, Text};
use iced::{alignment, Color, Font, Pixels, Point, Rectangle, Size};

#[derive(Debug, Clone, Copy)]
pub enum SlotEmblem {
    Empty,
    Suit(Suit),
    Spider,
    Recycle,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct CardDrawOpts {
    pub four_color: bool,
    pub dimmed: bool,
    pub selected: bool,
    pub hinted: bool,
    pub lifted: bool,
}

/// Draws the classic Microsoft Solitaire Collection felt table background with warm radial center lighting.
pub fn draw_felt_background(frame: &mut Frame, size: Size, felt: TableFelt) {
    let (center_col, edge_col) = felt_colors(felt);
    let bg_grad = Linear::new(Point::ORIGIN, Point::new(0.0, size.height))
        .add_stop(0.0, edge_col)
        .add_stop(0.45, center_col)
        .add_stop(1.0, edge_col);
    frame.fill(&Path::rectangle(Point::ORIGIN, size), bg_grad);

    // Subtle soft radial studio spotlight in the middle of the felt
    let cx = size.width * 0.5;
    let cy = size.height * 0.46;
    let r = size.width.max(size.height) * 0.44;
    frame.fill(
        &Path::circle(Point::new(cx, cy), r),
        rgba(0xFF, 0xFF, 0xFF, 0.055),
    );
    frame.fill(
        &Path::circle(Point::new(cx, cy), r * 0.62),
        rgba(0xFF, 0xFF, 0xFF, 0.045),
    );
}

/// Draws a sleek translucent Microsoft Solitaire slot outline (Foundations, Free Cells, Empty Tableau).
pub fn draw_slot(frame: &mut Frame, rect: Rectangle, emblem: SlotEmblem, highlighted: bool) {
    let radius = (rect.width * 0.095).clamp(5.0, 9.0);
    let path = rounded_rect(rect.position(), rect.size(), radius);

    frame.fill(
        &path,
        if highlighted {
            rgba(0x60, 0xCD, 0xFF, 0.22)
        } else {
            rgba(0xFF, 0xFF, 0xFF, 0.08)
        },
    );
    frame.stroke(
        &path,
        Stroke::default()
            .with_color(if highlighted {
                rgb(0x7D, 0xE0, 0xFF)
            } else {
                rgba(0xFF, 0xFF, 0xFF, 0.28)
            })
            .with_width(if highlighted { 2.2 } else { 1.3 }),
    );

    let center = Point::new(rect.x + rect.width * 0.5, rect.y + rect.height * 0.5);
    let mark_color = rgba(0xFF, 0xFF, 0xFF, 0.26);

    match emblem {
        SlotEmblem::Empty => {}
        SlotEmblem::Suit(suit) => {
            draw_suit_symbol(frame, suit, center, rect.width * 0.42, mark_color);
        }
        SlotEmblem::Spider => {
            draw_spider_emblem(frame, center, rect.width * 0.54, mark_color);
        }
        SlotEmblem::Recycle => {
            let r = rect.width * 0.24;
            frame.stroke(
                &Path::circle(center, r),
                Stroke::default()
                    .with_color(rgba(0xFF, 0xFF, 0xFF, 0.45))
                    .with_width(3.0),
            );
        }
    }
}

/// Draws a classic Windows card back (Classic Blue Diamond, Windows 11 Bloom, or Crimson Royal).
pub fn draw_card_back(frame: &mut Frame, rect: Rectangle, style: CardBackStyle, highlighted: bool) {
    let radius = (rect.width * 0.095).clamp(5.0, 9.0);

    // Drop shadow
    let shadow = rounded_rect(Point::new(rect.x + 1.5, rect.y + 2.5), rect.size(), radius);
    frame.fill(&shadow, rgba(0x00, 0x00, 0x00, 0.24));

    // Crisp white outer card border
    let outer = rounded_rect(rect.position(), rect.size(), radius);
    frame.fill(&outer, Color::WHITE);
    frame.stroke(
        &outer,
        Stroke::default()
            .with_color(if highlighted {
                rgb(0xFF, 0xD4, 0x3B)
            } else {
                rgb(0xCB, 0xD5, 0xE1)
            })
            .with_width(if highlighted { 2.5 } else { 1.0 }),
    );

    let pad = (rect.width * 0.065).clamp(3.0, 6.0);
    let inner_pos = Point::new(rect.x + pad, rect.y + pad);
    let inner_sz = Size::new(rect.width - pad * 2.0, rect.height - pad * 2.0);
    let inner = rounded_rect(inner_pos, inner_sz, (radius - 2.0).max(2.0));

    match style {
        CardBackStyle::ClassicDiamond => {
            // Iconic Windows Classic blue diamond pattern
            let grad = Linear::new(
                inner_pos,
                Point::new(inner_pos.x + inner_sz.width, inner_pos.y + inner_sz.height),
            )
            .add_stop(0.0, rgb(0x1A, 0x76, 0xDA))
            .add_stop(1.0, rgb(0x0D, 0x4C, 0xA6));
            frame.fill(&inner, grad);

            // Inner hairline border
            let inset = 3.5;
            let frame_line = rounded_rect(
                Point::new(inner_pos.x + inset, inner_pos.y + inset),
                Size::new(inner_sz.width - inset * 2.0, inner_sz.height - inset * 2.0),
                2.5,
            );
            frame.stroke(
                &frame_line,
                Stroke::default()
                    .with_color(rgba(0x9E, 0xDB, 0xFF, 0.55))
                    .with_width(1.0),
            );

            // Central layered diamond motif
            let cx = inner_pos.x + inner_sz.width * 0.5;
            let cy = inner_pos.y + inner_sz.height * 0.5;
            let dw = inner_sz.width * 0.34;
            let dh = inner_sz.height * 0.28;
            let diamond = Path::new(|b| {
                b.move_to(Point::new(cx, cy - dh));
                b.line_to(Point::new(cx + dw, cy));
                b.line_to(Point::new(cx, cy + dh));
                b.line_to(Point::new(cx - dw, cy));
                b.close();
            });
            frame.fill(&diamond, rgba(0x52, 0xC4, 0xFF, 0.40));
            frame.stroke(
                &diamond,
                Stroke::default()
                    .with_color(rgba(0xCF, 0xEE, 0xFF, 0.72))
                    .with_width(1.2),
            );

            let inner_d = Path::new(|b| {
                b.move_to(Point::new(cx, cy - dh * 0.52));
                b.line_to(Point::new(cx + dw * 0.52, cy));
                b.line_to(Point::new(cx, cy + dh * 0.52));
                b.line_to(Point::new(cx - dw * 0.52, cy));
                b.close();
            });
            frame.fill(&inner_d, rgba(0x00, 0x52, 0xB8, 0.75));
        }
        CardBackStyle::Win11Bloom => {
            let grad = Linear::new(
                inner_pos,
                Point::new(inner_pos.x, inner_pos.y + inner_sz.height),
            )
            .add_stop(0.0, rgb(0x36, 0x99, 0xF5))
            .add_stop(0.55, rgb(0x0F, 0x62, 0xCE))
            .add_stop(1.0, rgb(0x08, 0x3A, 0x8F));
            frame.fill(&inner, grad);

            let cx = inner_pos.x + inner_sz.width * 0.5;
            let cy = inner_pos.y + inner_sz.height * 0.5;
            frame.fill(
                &Path::circle(
                    Point::new(cx - inner_sz.width * 0.12, cy - inner_sz.height * 0.08),
                    inner_sz.width * 0.36,
                ),
                rgba(0x74, 0xD7, 0xFF, 0.45),
            );
            frame.fill(
                &Path::circle(
                    Point::new(cx + inner_sz.width * 0.14, cy + inner_sz.height * 0.12),
                    inner_sz.width * 0.34,
                ),
                rgba(0x1E, 0x7A, 0xEB, 0.65),
            );
        }
        CardBackStyle::CrimsonClassic => {
            let grad = Linear::new(
                inner_pos,
                Point::new(inner_pos.x + inner_sz.width, inner_pos.y + inner_sz.height),
            )
            .add_stop(0.0, rgb(0xB9, 0x1C, 0x1C))
            .add_stop(1.0, rgb(0x7F, 0x1D, 0x1D));
            frame.fill(&inner, grad);

            let cx = inner_pos.x + inner_sz.width * 0.5;
            let cy = inner_pos.y + inner_sz.height * 0.5;
            let dw = inner_sz.width * 0.30;
            let dh = inner_sz.height * 0.25;
            let diamond = Path::new(|b| {
                b.move_to(Point::new(cx, cy - dh));
                b.line_to(Point::new(cx + dw, cy));
                b.line_to(Point::new(cx, cy + dh));
                b.line_to(Point::new(cx - dw, cy));
                b.close();
            });
            frame.stroke(
                &diamond,
                Stroke::default()
                    .with_color(rgba(0xFC, 0xD3, 0x4D, 0.65))
                    .with_width(1.3),
            );
        }
    }
}

/// Draws a crisp Microsoft Solitaire Collection Classic Jumbo-Top-Row playing card!
/// Features LARGE bold rank on top-left + crisp vector suit on top-right so cascaded stacks are super legible.
pub fn draw_card_face(frame: &mut Frame, rect: Rectangle, card: Card, opts: CardDrawOpts) {
    let radius = (rect.width * 0.095).clamp(5.0, 9.0);

    // Shadow (elevated deeper when dragged!)
    let (sx, sy, sa) = if opts.lifted {
        (5.0, 9.0, 0.38)
    } else {
        (1.5, 2.5, 0.22)
    };
    let shadow = rounded_rect(Point::new(rect.x + sx, rect.y + sy), rect.size(), radius);
    frame.fill(&shadow, rgba(0x00, 0x00, 0x00, sa));

    // Card surface
    let body = rounded_rect(rect.position(), rect.size(), radius);
    let surface_color = if opts.dimmed {
        rgb(0xD2, 0xD8, 0xE2)
    } else {
        rgb(0xFF, 0xFF, 0xFF)
    };
    frame.fill(&body, surface_color);

    let (border_color, border_w) = if opts.hinted {
        (rgb(0xFF, 0xD4, 0x3B), 2.8)
    } else if opts.selected {
        (rgb(0x38, 0xBD, 0xF8), 2.6)
    } else {
        (rgb(0xBE, 0xC8, 0xD6), 1.0)
    };
    frame.stroke(
        &body,
        Stroke::default()
            .with_color(border_color)
            .with_width(border_w),
    );

    let suit_color = card_ink_color(card.suit, opts.four_color, opts.dimmed);

    // --- JUMBO TOP HEADER ROW (Rank Top-Left + Suit Top-Right) ---
    let rank_font = (rect.width * 0.255).clamp(11.0, 24.0);
    let header_y = rect.y + rect.height * 0.045;
    let left_x = rect.x + rect.width * 0.11;

    frame.fill_text(Text {
        content: card.rank.label().to_string(),
        position: Point::new(left_x, header_y),
        color: suit_color,
        size: Pixels(rank_font),
        font: Font {
            weight: iced::font::Weight::Bold,
            ..Font::DEFAULT
        },
        horizontal_alignment: alignment::Horizontal::Left,
        vertical_alignment: alignment::Vertical::Top,
        ..Text::default()
    });

    let top_suit_size = (rect.width * 0.22).clamp(10.0, 21.0);
    draw_suit_symbol(
        frame,
        card.suit,
        Point::new(rect.x + rect.width * 0.80, header_y + rank_font * 0.56),
        top_suit_size,
        suit_color,
    );

    // --- CENTER CARD ARTWORK ---
    let body_top = rect.y + rect.height * 0.28;
    let body_h = rect.height * 0.64;
    let body_cx = rect.x + rect.width * 0.50;
    let body_cy = body_top + body_h * 0.50;

    match card.rank.value() {
        1 => {
            // Grand Ace centerpiece
            draw_suit_symbol(
                frame,
                card.suit,
                Point::new(body_cx, body_cy),
                rect.width * 0.54,
                suit_color,
            );
        }
        11..=13 => {
            // Regal modern-classic court card frame (J / Q / K)
            let inset_x = rect.width * 0.13;
            let frame_rect = rounded_rect(
                Point::new(rect.x + inset_x, body_top),
                Size::new(rect.width - inset_x * 2.0, body_h * 0.94),
                5.0,
            );
            let tint = if card.is_red() {
                rgba(0xDC, 0x26, 0x26, 0.06)
            } else {
                rgba(0x1E, 0x3A, 0x8A, 0.06)
            };
            frame.fill(&frame_rect, tint);
            frame.stroke(
                &frame_rect,
                Stroke::default()
                    .with_color(rgba(0xCA, 0x8A, 0x04, 0.45))
                    .with_width(1.2),
            );

            // Crown above rank/suit medallion
            draw_crown_icon(
                frame,
                Point::new(body_cx, body_top + body_h * 0.22),
                rect.width * 0.34,
                if opts.dimmed {
                    rgb(0xA6, 0x8B, 0x3C)
                } else {
                    rgb(0xD9, 0x9B, 0x16)
                },
            );

            draw_suit_symbol(
                frame,
                card.suit,
                Point::new(body_cx, body_top + body_h * 0.58),
                rect.width * 0.34,
                suit_color,
            );

            // Subtle court letter watermark
            frame.fill_text(Text {
                content: card.rank.label().to_string(),
                position: Point::new(body_cx, body_top + body_h * 0.84),
                color: rgba(
                    (suit_color.r * 255.0) as u8,
                    (suit_color.g * 255.0) as u8,
                    (suit_color.b * 255.0) as u8,
                    0.55,
                ),
                size: Pixels((rect.width * 0.19).clamp(9.0, 16.0)),
                font: Font {
                    weight: iced::font::Weight::Bold,
                    ..Font::DEFAULT
                },
                horizontal_alignment: alignment::Horizontal::Center,
                vertical_alignment: alignment::Vertical::Center,
                ..Text::default()
            });
        }
        val => {
            // Authentic symmetric playing-card pip patterns for 2..10
            let pip_sz = (rect.width * 0.20).clamp(8.5, 19.0);
            let lx = rect.x + rect.width * 0.30;
            let rx = rect.x + rect.width * 0.70;
            let ty = body_top + body_h * 0.14;
            let my = body_cy;
            let by = body_top + body_h * 0.86;
            let q1 = body_top + body_h * 0.36;
            let q3 = body_top + body_h * 0.64;

            let pips: &[(f32, f32)] = match val {
                2 => &[(body_cx, ty), (body_cx, by)],
                3 => &[(body_cx, ty), (body_cx, my), (body_cx, by)],
                4 => &[(lx, ty), (rx, ty), (lx, by), (rx, by)],
                5 => &[(lx, ty), (rx, ty), (body_cx, my), (lx, by), (rx, by)],
                6 => &[(lx, ty), (rx, ty), (lx, my), (rx, my), (lx, by), (rx, by)],
                7 => &[
                    (lx, ty),
                    (rx, ty),
                    (body_cx, q1),
                    (lx, my),
                    (rx, my),
                    (lx, by),
                    (rx, by),
                ],
                8 => &[
                    (lx, ty),
                    (rx, ty),
                    (body_cx, q1),
                    (lx, my),
                    (rx, my),
                    (body_cx, q3),
                    (lx, by),
                    (rx, by),
                ],
                9 => &[
                    (lx, ty),
                    (rx, ty),
                    (lx, q1),
                    (rx, q1),
                    (body_cx, my),
                    (lx, q3),
                    (rx, q3),
                    (lx, by),
                    (rx, by),
                ],
                _ => &[
                    (lx, ty),
                    (rx, ty),
                    (body_cx, body_top + body_h * 0.25),
                    (lx, q1),
                    (rx, q1),
                    (lx, q3),
                    (rx, q3),
                    (body_cx, body_top + body_h * 0.75),
                    (lx, by),
                    (rx, by),
                ],
            };
            for &(px, py) in pips {
                draw_suit_symbol(frame, card.suit, Point::new(px, py), pip_sz, suit_color);
            }
        }
    }
}

fn card_ink_color(suit: Suit, four_color: bool, dimmed: bool) -> Color {
    let base = if four_color {
        match suit {
            Suit::Spades => rgb(0x16, 0x18, 0x1D),
            Suit::Hearts => rgb(0xD9, 0x20, 0x27),
            Suit::Diamonds => rgb(0x0E, 0x62, 0xD0),
            Suit::Clubs => rgb(0x14, 0x80, 0x3C),
        }
    } else if suit.is_red() {
        rgb(0xD9, 0x20, 0x27)
    } else {
        rgb(0x16, 0x18, 0x1D)
    };
    if dimmed {
        Color::from_rgba(base.r, base.g, base.b, 0.58)
    } else {
        base
    }
}

// ---------- Classic Windows Solitaire Victory Cascade Animation ----------

#[derive(Debug, Clone)]
struct BouncingCard {
    card: Card,
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
}

#[derive(Debug, Clone, Default)]
pub struct VictoryCascade {
    pub active: bool,
    frame_counter: u32,
    next_rank: u8,
    next_suit: usize,
    particles: Vec<BouncingCard>,
    trails: Vec<(Card, Point)>,
}

impl VictoryCascade {
    pub fn start(&mut self) {
        self.active = true;
        self.frame_counter = 0;
        self.next_rank = 13;
        self.next_suit = 0;
        self.particles.clear();
        self.trails.clear();
    }

    pub fn stop(&mut self) {
        self.active = false;
        self.particles.clear();
        self.trails.clear();
    }

    pub fn step(&mut self) {
        if !self.active {
            return;
        }
        self.frame_counter += 1;

        if self.frame_counter % 14 == 1 && self.next_rank >= 1 {
            let suit = Suit::ALL[self.next_suit];
            let card = Card::new(suit, Rank(self.next_rank), true);
            let dir = if (self.next_suit + self.next_rank as usize) % 2 == 0 {
                -1.0
            } else {
                1.0
            };
            let speed_x = dir * (2.8 + ((self.next_rank as f32 * 1.7) % 3.5));
            let speed_y = -(4.0 + ((self.next_suit as f32 * 1.9) % 3.5));
            self.particles.push(BouncingCard {
                card,
                x: 0.45 + self.next_suit as f32 * 0.13,
                y: 0.12,
                vx: speed_x / 900.0,
                vy: speed_y / 620.0,
            });
            self.next_suit += 1;
            if self.next_suit >= 4 {
                self.next_suit = 0;
                self.next_rank -= 1;
            }
        }

        for p in &mut self.particles {
            p.x += p.vx;
            p.y += p.vy;
            p.vy += 0.00055;
            if p.y > 0.80 {
                p.y = 0.80;
                p.vy = -p.vy.abs() * 0.78;
            }
            if self.frame_counter % 2 == 0 {
                self.trails.push((p.card, Point::new(p.x, p.y)));
            }
        }

        if self.trails.len() > 260 {
            let drop_n = self.trails.len() - 260;
            self.trails.drain(0..drop_n);
        }
        self.particles.retain(|p| p.x > -0.15 && p.x < 1.15);
    }

    pub fn draw(&self, frame: &mut Frame, size: Size, card_w: f32, card_h: f32, four_color: bool) {
        if !self.active {
            return;
        }
        for &(card, norm_pos) in &self.trails {
            let rect = Rectangle::new(
                Point::new(norm_pos.x * size.width, norm_pos.y * size.height),
                Size::new(card_w, card_h),
            );
            draw_card_face(
                frame,
                rect,
                card,
                CardDrawOpts {
                    four_color,
                    ..Default::default()
                },
            );
        }
        for p in &self.particles {
            let rect = Rectangle::new(
                Point::new(p.x * size.width, p.y * size.height),
                Size::new(card_w, card_h),
            );
            draw_card_face(
                frame,
                rect,
                p.card,
                CardDrawOpts {
                    four_color,
                    lifted: true,
                    ..Default::default()
                },
            );
        }
    }
}
