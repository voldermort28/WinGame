use crate::core::card::Suit;
use crate::core::storage::GameId;
use crate::theme::fluent::{rgb, rgba};
use iced::widget::canvas::gradient::Linear;
use iced::widget::canvas::{Frame, Path, Stroke, Text};
use iced::{alignment, Color, Font, Pixels, Point, Size};

/// Builds a crisp cubic-bezier rounded rectangle path.
pub fn rounded_rect(top_left: Point, size: Size, radius: f32) -> Path {
    let r = radius.min(size.width * 0.5).min(size.height * 0.5).max(0.0);
    let x = top_left.x;
    let y = top_left.y;
    let w = size.width;
    let h = size.height;
    let k = r * 0.552_284_8;

    Path::new(|b| {
        b.move_to(Point::new(x + r, y));
        b.line_to(Point::new(x + w - r, y));
        if r > 0.0 {
            b.bezier_curve_to(
                Point::new(x + w - r + k, y),
                Point::new(x + w, y + r - k),
                Point::new(x + w, y + r),
            );
        }
        b.line_to(Point::new(x + w, y + h - r));
        if r > 0.0 {
            b.bezier_curve_to(
                Point::new(x + w, y + h - r + k),
                Point::new(x + w - r + k, y + h),
                Point::new(x + w - r, y + h),
            );
        }
        b.line_to(Point::new(x + r, y + h));
        if r > 0.0 {
            b.bezier_curve_to(
                Point::new(x + r - k, y + h),
                Point::new(x, y + h - r + k),
                Point::new(x, y + h - r),
            );
        }
        b.line_to(Point::new(x, y + r));
        if r > 0.0 {
            b.bezier_curve_to(
                Point::new(x, y + r - k),
                Point::new(x + r - k, y),
                Point::new(x + r, y),
            );
        }
        b.close();
    })
}

/// Draws a crisp vector suit symbol centered at `center` with total bounding size `size`.
pub fn draw_suit_symbol(frame: &mut Frame, suit: Suit, center: Point, size: f32, color: Color) {
    let r = size * 0.5;
    let cx = center.x;
    let cy = center.y;

    match suit {
        Suit::Diamonds => {
            let path = Path::new(|b| {
                b.move_to(Point::new(cx, cy - r));
                b.line_to(Point::new(cx + r * 0.78, cy));
                b.line_to(Point::new(cx, cy + r));
                b.line_to(Point::new(cx - r * 0.78, cy));
                b.close();
            });
            frame.fill(&path, color);
        }
        Suit::Hearts => {
            let path = Path::new(|b| {
                b.move_to(Point::new(cx, cy + r * 0.92));
                b.bezier_curve_to(
                    Point::new(cx - r * 1.15, cy + r * 0.15),
                    Point::new(cx - r * 1.05, cy - r * 0.95),
                    Point::new(cx, cy - r * 0.30),
                );
                b.bezier_curve_to(
                    Point::new(cx + r * 1.05, cy - r * 0.95),
                    Point::new(cx + r * 1.15, cy + r * 0.15),
                    Point::new(cx, cy + r * 0.92),
                );
                b.close();
            });
            frame.fill(&path, color);
        }
        Suit::Spades => {
            let body = Path::new(|b| {
                b.move_to(Point::new(cx, cy - r * 0.96));
                b.bezier_curve_to(
                    Point::new(cx + r * 1.08, cy - r * 0.10),
                    Point::new(cx + r * 1.02, cy + r * 0.72),
                    Point::new(cx, cy + r * 0.35),
                );
                b.bezier_curve_to(
                    Point::new(cx - r * 1.02, cy + r * 0.72),
                    Point::new(cx - r * 1.08, cy - r * 0.10),
                    Point::new(cx, cy - r * 0.96),
                );
                b.close();
            });
            frame.fill(&body, color);

            let stem = Path::new(|b| {
                b.move_to(Point::new(cx, cy + r * 0.20));
                b.line_to(Point::new(cx + r * 0.34, cy + r * 0.96));
                b.line_to(Point::new(cx - r * 0.34, cy + r * 0.96));
                b.close();
            });
            frame.fill(&stem, color);
        }
        Suit::Clubs => {
            let lobe = r * 0.42;
            frame.fill(&Path::circle(Point::new(cx, cy - r * 0.44), lobe), color);
            frame.fill(
                &Path::circle(Point::new(cx - r * 0.44, cy + r * 0.12), lobe),
                color,
            );
            frame.fill(
                &Path::circle(Point::new(cx + r * 0.44, cy + r * 0.12), lobe),
                color,
            );
            frame.fill(
                &Path::circle(Point::new(cx, cy + r * 0.04), lobe * 0.7),
                color,
            );

            let stem = Path::new(|b| {
                b.move_to(Point::new(cx, cy + r * 0.12));
                b.line_to(Point::new(cx + r * 0.34, cy + r * 0.96));
                b.line_to(Point::new(cx - r * 0.34, cy + r * 0.96));
                b.close();
            });
            frame.fill(&stem, color);
        }
    }
}

/// Draws a classic spiky mine icon centered at `center`.
pub fn draw_mine_icon(frame: &mut Frame, center: Point, radius: f32, color: Color, glint: bool) {
    // 8 radial spikes
    for i in 0..8 {
        let angle = (i as f32) * std::f32::consts::FRAC_PI_4;
        let tip = Point::new(
            center.x + angle.cos() * radius * 1.12,
            center.y + angle.sin() * radius * 1.12,
        );
        let left = Point::new(
            center.x + (angle + 0.35).cos() * radius * 0.52,
            center.y + (angle + 0.35).sin() * radius * 0.52,
        );
        let right = Point::new(
            center.x + (angle - 0.35).cos() * radius * 0.52,
            center.y + (angle - 0.35).sin() * radius * 0.52,
        );
        let spike = Path::new(|b| {
            b.move_to(tip);
            b.line_to(left);
            b.line_to(right);
            b.close();
        });
        frame.fill(&spike, color);
    }
    frame.fill(&Path::circle(center, radius * 0.68), color);
    if glint {
        frame.fill(
            &Path::circle(
                Point::new(center.x - radius * 0.22, center.y - radius * 0.22),
                radius * 0.18,
            ),
            rgba(0xFF, 0xFF, 0xFF, 0.75),
        );
    }
}

/// Draws a classic red pennant flag inside a Minesweeper tile.
pub fn draw_flag_icon(frame: &mut Frame, center: Point, size: f32) {
    let pole_x = center.x - size * 0.16;
    let top_y = center.y - size * 0.34;
    let bot_y = center.y + size * 0.30;

    // Base pedestal
    let base = rounded_rect(
        Point::new(center.x - size * 0.32, bot_y - size * 0.04),
        Size::new(size * 0.44, size * 0.11),
        2.0,
    );
    frame.fill(&base, rgb(0x1E, 0x29, 0x3B));

    // Flagpole
    let pole = Path::line(Point::new(pole_x, top_y), Point::new(pole_x, bot_y));
    frame.stroke(
        &pole,
        Stroke::default()
            .with_color(rgb(0x1E, 0x29, 0x3B))
            .with_width((size * 0.085).max(1.8)),
    );

    // Pennant triangle
    let pennant = Path::new(|b| {
        b.move_to(Point::new(pole_x, top_y));
        b.line_to(Point::new(center.x + size * 0.36, top_y + size * 0.19));
        b.line_to(Point::new(pole_x, top_y + size * 0.38));
        b.close();
    });
    frame.fill(&pennant, rgb(0xE0, 0x24, 0x24));

    // Bright highlight edge on pennant
    let sheen = Path::new(|b| {
        b.move_to(Point::new(pole_x + 1.0, top_y + 1.5));
        b.line_to(Point::new(center.x + size * 0.22, top_y + size * 0.16));
        b.line_to(Point::new(pole_x + 1.0, top_y + size * 0.18));
        b.close();
    });
    frame.fill(&sheen, rgba(0xFF, 0x99, 0x99, 0.45));
}

/// Draws a golden FreeCell crown icon.
pub fn draw_crown_icon(frame: &mut Frame, center: Point, size: f32, color: Color) {
    let w = size;
    let h = size * 0.72;
    let x0 = center.x - w * 0.5;
    let y0 = center.y - h * 0.5;

    let crown = Path::new(|b| {
        b.move_to(Point::new(x0 + w * 0.1, y0 + h * 0.85));
        b.line_to(Point::new(x0 + w * 0.04, y0 + h * 0.24));
        b.line_to(Point::new(x0 + w * 0.30, y0 + h * 0.50));
        b.line_to(Point::new(x0 + w * 0.50, y0 + h * 0.12));
        b.line_to(Point::new(x0 + w * 0.70, y0 + h * 0.50));
        b.line_to(Point::new(x0 + w * 0.96, y0 + h * 0.24));
        b.line_to(Point::new(x0 + w * 0.90, y0 + h * 0.85));
        b.close();
    });
    frame.fill(&crown, color);

    let band = rounded_rect(
        Point::new(x0 + w * 0.10, y0 + h * 0.88),
        Size::new(w * 0.80, h * 0.14),
        2.0,
    );
    frame.fill(&band, color);
}

/// Draws a faint Spider watermark icon for Spider Solitaire foundation slots.
pub fn draw_spider_emblem(frame: &mut Frame, center: Point, size: f32, color: Color) {
    let cx = center.x;
    let cy = center.y;
    let r = size * 0.5;

    frame.fill(
        &Path::circle(Point::new(cx, cy + r * 0.18), r * 0.30),
        color,
    );
    frame.fill(
        &Path::circle(Point::new(cx, cy - r * 0.24), r * 0.18),
        color,
    );

    let leg_stroke = Stroke::default()
        .with_color(color)
        .with_width((size * 0.055).max(1.4));

    type LegPoints = ((f32, f32), (f32, f32), (f32, f32));
    let legs: [LegPoints; 4] = [
        ((-0.18, -0.10), (-0.58, -0.45), (-0.75, -0.78)),
        ((-0.24, 0.04), (-0.68, -0.10), (-0.88, -0.28)),
        ((-0.24, 0.18), (-0.68, 0.28), (-0.86, 0.52)),
        ((-0.18, 0.34), (-0.52, 0.58), (-0.66, 0.86)),
    ];
    for ((x1, y1), (x2, y2), (x3, y3)) in legs {
        let left = Path::new(|b| {
            b.move_to(Point::new(cx + x1 * r, cy + y1 * r));
            b.line_to(Point::new(cx + x2 * r, cy + y2 * r));
            b.line_to(Point::new(cx + x3 * r, cy + y3 * r));
        });
        frame.stroke(&left, leg_stroke);

        let right = Path::new(|b| {
            b.move_to(Point::new(cx - x1 * r, cy + y1 * r));
            b.line_to(Point::new(cx - x2 * r, cy + y2 * r));
            b.line_to(Point::new(cx - x3 * r, cy + y3 * r));
        });
        frame.stroke(&right, leg_stroke);
    }
}

/// Draws the silky Windows 11 Bloom Hero Banner artwork.
pub fn draw_win11_bloom_banner(frame: &mut Frame, size: Size, is_dark: bool) {
    let rect = rounded_rect(Point::ORIGIN, size, 12.0);
    let base_grad = if is_dark {
        Linear::new(Point::ORIGIN, Point::new(size.width, size.height))
            .add_stop(0.0, rgb(0x0A, 0x25, 0x58))
            .add_stop(0.5, rgb(0x10, 0x45, 0x99))
            .add_stop(1.0, rgb(0x0B, 0x1F, 0x4A))
    } else {
        Linear::new(Point::ORIGIN, Point::new(size.width, size.height))
            .add_stop(0.0, rgb(0x88, 0xC6, 0xF7))
            .add_stop(0.45, rgb(0x2F, 0x86, 0xEB))
            .add_stop(1.0, rgb(0x70, 0xB8, 0xF5))
    };
    frame.fill(&rect, base_grad);

    let w = size.width;
    let h = size.height;

    // Silky Windows 11 Bloom layered ribbon petals
    let petal1 = Path::new(|b| {
        b.move_to(Point::new(w * 0.24, h * 1.05));
        b.bezier_curve_to(
            Point::new(w * 0.28, h * 0.25),
            Point::new(w * 0.48, -h * 0.15),
            Point::new(w * 0.66, h * 0.22),
        );
        b.bezier_curve_to(
            Point::new(w * 0.78, h * 0.48),
            Point::new(w * 0.68, h * 0.95),
            Point::new(w * 0.46, h * 1.05),
        );
        b.close();
    });
    let g1 = Linear::new(Point::new(w * 0.24, 0.0), Point::new(w * 0.75, h))
        .add_stop(0.0, rgba(0x52, 0xC4, 0xFF, 0.82))
        .add_stop(0.55, rgba(0x00, 0x62, 0xCC, 0.88))
        .add_stop(1.0, rgba(0x00, 0x35, 0x8E, 0.90));
    frame.fill(&petal1, g1);

    let petal2 = Path::new(|b| {
        b.move_to(Point::new(w * 0.34, h * 1.05));
        b.bezier_curve_to(
            Point::new(w * 0.42, h * 0.35),
            Point::new(w * 0.65, -h * 0.05),
            Point::new(w * 0.82, h * 0.55),
        );
        b.bezier_curve_to(
            Point::new(w * 0.88, h * 0.78),
            Point::new(w * 0.76, h * 1.05),
            Point::new(w * 0.58, h * 1.05),
        );
        b.close();
    });
    let g2 = Linear::new(Point::new(w * 0.35, 0.0), Point::new(w * 0.85, h))
        .add_stop(0.0, rgba(0x7A, 0xDB, 0xFF, 0.65))
        .add_stop(0.6, rgba(0x16, 0x76, 0xDF, 0.85))
        .add_stop(1.0, rgba(0x0B, 0x42, 0xA8, 0.92));
    frame.fill(&petal2, g2);

    let petal3 = Path::new(|b| {
        b.move_to(Point::new(w * 0.14, h * 0.98));
        b.bezier_curve_to(
            Point::new(w * 0.22, h * 0.42),
            Point::new(w * 0.44, h * 0.20),
            Point::new(w * 0.56, h * 0.65),
        );
        b.bezier_curve_to(
            Point::new(w * 0.62, h * 0.86),
            Point::new(w * 0.48, h * 1.05),
            Point::new(w * 0.26, h * 1.05),
        );
        b.close();
    });
    let g3 = Linear::new(Point::new(w * 0.14, h * 0.2), Point::new(w * 0.6, h))
        .add_stop(0.0, rgba(0x9A, 0xE6, 0xFF, 0.65))
        .add_stop(1.0, rgba(0x00, 0x52, 0xB8, 0.85));
    frame.fill(&petal3, g3);

    // Subtle dark readability scrim in center so white headline always pops
    let scrim = rounded_rect(Point::ORIGIN, size, 12.0);
    frame.fill(
        &scrim,
        rgba(0x05, 0x16, 0x38, if is_dark { 0.30 } else { 0.18 }),
    );
}

/// Draws crisp custom Fluent artwork for each of the 4 Game Cards on the Hub Home screen.
pub fn draw_hub_game_art(frame: &mut Frame, size: Size, game: GameId) {
    let w = size.width;
    let h = size.height;

    match game {
        GameId::Minesweeper => {
            // Rounded blue grid badge matching Microsoft Minesweeper Modern Blue
            let pad = 6.0;
            let bg = rounded_rect(
                Point::new(pad, pad),
                Size::new(w - pad * 2.0, h - pad * 2.0),
                10.0,
            );
            frame.fill(&bg, rgb(0x25, 0x2B, 0x3D));

            let grid_pad = 12.0;
            let gap = 3.0;
            let cell_w = (w - grid_pad * 2.0 - gap * 2.0) / 3.0;
            let cell_h = (h - grid_pad * 2.0 - gap * 2.0) / 3.0;
            let cell = cell_w.min(cell_h);
            let ox = (w - (cell * 3.0 + gap * 2.0)) * 0.5;
            let oy = (h - (cell * 3.0 + gap * 2.0)) * 0.5;

            for r in 0..3 {
                for c in 0..3 {
                    let x = ox + c as f32 * (cell + gap);
                    let y = oy + r as f32 * (cell + gap);
                    let tile = rounded_rect(Point::new(x, y), Size::new(cell, cell), 4.0);
                    if r == 2 && c == 2 {
                        frame.fill(&tile, rgb(0xD8, 0xDE, 0xE9));
                        draw_mine_icon(
                            frame,
                            Point::new(x + cell * 0.5, y + cell * 0.5),
                            cell * 0.34,
                            rgb(0x1E, 0x29, 0x3B),
                            true,
                        );
                    } else {
                        let grad = Linear::new(Point::new(x, y), Point::new(x + cell, y + cell))
                            .add_stop(0.0, rgb(0x9E, 0xE2, 0xFF))
                            .add_stop(0.55, rgb(0x55, 0xB0, 0xFA))
                            .add_stop(1.0, rgb(0x35, 0x7E, 0xD4));
                        frame.fill(&tile, grad);
                        if r == 0 && c == 2 {
                            draw_flag_icon(
                                frame,
                                Point::new(x + cell * 0.5, y + cell * 0.52),
                                cell * 0.78,
                            );
                        }
                    }
                }
            }
        }
        GameId::Klondike => {
            draw_mini_card(
                frame,
                Point::new(10.0, 14.0),
                Size::new(46.0, 66.0),
                "A",
                Suit::Clubs,
                false,
            );
            draw_mini_card(
                frame,
                Point::new(32.0, 10.0),
                Size::new(48.0, 68.0),
                "A",
                Suit::Spades,
                false,
            );
            draw_mini_card(
                frame,
                Point::new(52.0, 18.0),
                Size::new(50.0, 72.0),
                "K",
                Suit::Hearts,
                false,
            );
        }
        GameId::Spider => {
            draw_mini_card(
                frame,
                Point::new(12.0, 14.0),
                Size::new(46.0, 66.0),
                "K",
                Suit::Spades,
                true,
            );
            draw_mini_card(
                frame,
                Point::new(32.0, 12.0),
                Size::new(48.0, 68.0),
                "Q",
                Suit::Spades,
                false,
            );
            draw_mini_card(
                frame,
                Point::new(52.0, 18.0),
                Size::new(50.0, 72.0),
                "A",
                Suit::Spades,
                false,
            );
            draw_spider_emblem(
                frame,
                Point::new(26.0, 76.0),
                22.0,
                rgba(0x1F, 0x29, 0x37, 0.75),
            );
        }
        GameId::FreeCell => {
            let cw = 23.0;
            let ch = 33.0;
            let gap = 4.0;
            let ox = (w - (cw * 4.0 + gap * 3.0)) * 0.5;
            let suits = [Suit::Spades, Suit::Clubs, Suit::Hearts, Suit::Diamonds];
            for (i, suit) in suits.into_iter().enumerate() {
                let x = ox + i as f32 * (cw + gap);
                draw_mini_card(
                    frame,
                    Point::new(x, 14.0),
                    Size::new(cw, ch),
                    "A",
                    suit,
                    false,
                );
            }
            // Bottom row: 2 cards + 2 empty free-cell slots
            draw_mini_card(
                frame,
                Point::new(ox, 53.0),
                Size::new(cw, ch),
                "K",
                Suit::Hearts,
                false,
            );
            draw_mini_card(
                frame,
                Point::new(ox + cw + gap, 53.0),
                Size::new(cw, ch),
                "Q",
                Suit::Diamonds,
                false,
            );
            for i in 2..4 {
                let x = ox + i as f32 * (cw + gap);
                let slot = rounded_rect(Point::new(x, 53.0), Size::new(cw, ch), 4.0);
                frame.fill(&slot, rgba(0x94, 0xA3, 0xB8, 0.25));
                frame.stroke(
                    &slot,
                    Stroke::default()
                        .with_color(rgba(0x64, 0x74, 0x8B, 0.45))
                        .with_width(1.0),
                );
            }
        }
    }
}

fn draw_mini_card(frame: &mut Frame, pos: Point, size: Size, rank: &str, suit: Suit, dimmed: bool) {
    let shadow = rounded_rect(Point::new(pos.x + 1.5, pos.y + 2.5), size, 5.0);
    frame.fill(&shadow, rgba(0x00, 0x00, 0x00, 0.14));

    let body = rounded_rect(pos, size, 5.0);
    frame.fill(
        &body,
        if dimmed {
            rgb(0xE2, 0xE8, 0xF0)
        } else {
            Color::WHITE
        },
    );
    frame.stroke(
        &body,
        Stroke::default()
            .with_color(rgb(0xCB, 0xD5, 0xE1))
            .with_width(1.0),
    );

    let color = if suit.is_red() {
        rgb(0xD9, 0x26, 0x26)
    } else {
        rgb(0x18, 0x18, 0x1B)
    };

    let font_sz = (size.width * 0.28).clamp(8.5, 13.0);
    frame.fill_text(Text {
        content: rank.to_string(),
        position: Point::new(pos.x + size.width * 0.14, pos.y + size.height * 0.08),
        color,
        size: Pixels(font_sz),
        font: Font {
            weight: iced::font::Weight::Bold,
            ..Font::DEFAULT
        },
        horizontal_alignment: alignment::Horizontal::Left,
        vertical_alignment: alignment::Vertical::Top,
        ..Text::default()
    });

    draw_suit_symbol(
        frame,
        suit,
        Point::new(pos.x + size.width * 0.5, pos.y + size.height * 0.58),
        size.width * 0.42,
        color,
    );
}
