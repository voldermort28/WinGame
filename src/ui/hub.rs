use crate::core::card::today_key;
use crate::core::storage::{format_duration, format_playtime, AllStats, GameId};
use crate::messages::{Message, Route};
use crate::theme::fluent::{
    accent_button_style, acrylic_hero_button_style, fluent_card_style, FluentPalette,
};
use crate::ui::canvas_utils::{draw_hub_game_art, draw_win11_bloom_banner};
use iced::widget::canvas::{Frame, Geometry, Program};
use iced::widget::{button, column, container, row, scrollable, stack, text, Canvas, Space};
use iced::{alignment, mouse, Color, Element, Font, Length, Rectangle, Renderer, Theme};

pub struct HubRenderContext<'a> {
    pub palette: FluentPalette,
    pub stats: &'a AllStats,
    pub continue_game: Option<GameId>,
}

pub fn view_hub(ctx: HubRenderContext<'_>) -> Element<'_, Message> {
    let palette = ctx.palette;
    let stats = ctx.stats;
    let today = today_key();

    // 1. Windows 11 Bloom Hero Banner
    let continue_target = ctx.continue_game.or(stats.last_played);
    let primary_cta_label = match continue_target {
        Some(g) => format!("Continue {}", g.short_name()),
        None => "Play Solitaire".to_string(),
    };
    let daily_game = continue_target.unwrap_or(GameId::Klondike);

    let bloom_bg = Canvas::new(BloomBannerProgram {
        is_dark: palette.is_dark,
    })
    .width(Length::Fill)
    .height(Length::Fixed(180.0));

    let hero_overlay = container(
        column![
            text("Welcome back to WinGame")
                .size(30)
                .font(Font {
                    weight: iced::font::Weight::Semibold,
                    ..Font::DEFAULT
                })
                .color(Color::WHITE),
            text("Continue your last game or play today's Daily Challenge")
                .size(14)
                .color(Color::from_rgba(1.0, 1.0, 1.0, 0.90)),
            Space::with_height(10),
            row![
                button(text(primary_cta_label).size(14).font(Font {
                    weight: iced::font::Weight::Medium,
                    ..Font::DEFAULT
                }))
                .padding([9, 20])
                .style(accent_button_style(palette))
                .on_press(Message::ContinueLastGame),
                button(
                    text(format!("Daily Challenge ({})", daily_game.short_name()))
                        .size(14)
                        .font(Font {
                            weight: iced::font::Weight::Medium,
                            ..Font::DEFAULT
                        })
                )
                .padding([9, 20])
                .style(acrylic_hero_button_style())
                .on_press(Message::StartDailyChallenge(daily_game)),
            ]
            .spacing(12)
            .align_y(alignment::Vertical::Center),
        ]
        .spacing(6)
        .align_x(alignment::Horizontal::Center),
    )
    .width(Length::Fill)
    .height(Length::Fixed(180.0))
    .center_x(Length::Fill)
    .center_y(Length::Fixed(180.0));

    let hero = stack![bloom_bg, hero_overlay]
        .width(Length::Fill)
        .height(Length::Fixed(180.0));

    // 2. 2x2 Fluent Game Cards
    let row1 = row![
        view_game_card(palette, GameId::Minesweeper, stats, &today),
        view_game_card(palette, GameId::Klondike, stats, &today),
    ]
    .spacing(16)
    .width(Length::Fill);

    let row2 = row![
        view_game_card(palette, GameId::Spider, stats, &today),
        view_game_card(palette, GameId::FreeCell, stats, &today),
    ]
    .spacing(16)
    .width(Length::Fill);

    // 3. Quick Stats Strip
    let quick_stats = column![
        text("Quick Stats")
            .size(15)
            .font(Font {
                weight: iced::font::Weight::Semibold,
                ..Font::DEFAULT
            })
            .color(palette.text_primary),
        row![
            stat_pill(palette, "Games Won", stats.total_wins().to_string()),
            stat_pill(
                palette,
                "Current Streak",
                format!("{} Wins", stats.best_current_streak())
            ),
            stat_pill(
                palette,
                "Total Playtime",
                format_playtime(stats.total_playtime_secs())
            ),
        ]
        .spacing(14)
        .width(Length::Fill),
    ]
    .spacing(10)
    .width(Length::Fill);

    let page = column![hero, row1, row2, quick_stats]
        .spacing(18)
        .padding([22, 26])
        .width(Length::Fill);

    scrollable(page)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn view_game_card<'a>(
    palette: FluentPalette,
    game: GameId,
    stats: &AllStats,
    today: &str,
) -> Element<'a, Message> {
    let gs = stats.get(game);
    let subtitle = if gs.played > 0 {
        let best = gs
            .best_time_secs
            .map(format_duration)
            .unwrap_or_else(|| "--:--".into());
        format!("Best: {}  •  {}% Win", best, gs.win_rate_percent())
    } else {
        match game {
            GameId::Minesweeper => "Modern Blue Edition • 9x9 to Expert".to_string(),
            GameId::Klondike => "Draw 1 & Draw 3 • Auto-Complete".to_string(),
            GameId::Spider => "1, 2, or 4 Suits • Classic Rules".to_string(),
            GameId::FreeCell => "Classic MS Deals #1–32000 • Supermove".to_string(),
        }
    };

    let daily_done = stats.is_daily_completed(today, game);
    let art = Canvas::new(GameArtProgram { game })
        .width(Length::Fixed(116.0))
        .height(Length::Fixed(104.0));

    let play_row = row![
        button(
            container(text("Play").size(14).font(Font {
                weight: iced::font::Weight::Medium,
                ..Font::DEFAULT
            }))
            .center_x(Length::Fill)
        )
        .width(Length::Fixed(118.0))
        .padding([8, 16])
        .style(accent_button_style(palette))
        .on_press(Message::Navigate(Route::from_game(game))),
        button(text(if daily_done { "Daily ✓" } else { "Daily" }).size(12.5))
            .padding([8, 12])
            .style(crate::theme::fluent::standard_button_style(palette))
            .on_press(Message::StartDailyChallenge(game)),
    ]
    .spacing(8)
    .align_y(alignment::Vertical::Center);

    let info = column![
        text(game.display_name())
            .size(19)
            .font(Font {
                weight: iced::font::Weight::Semibold,
                ..Font::DEFAULT
            })
            .color(palette.text_primary),
        text(subtitle).size(13).color(palette.text_secondary),
        Space::with_height(8),
        play_row,
    ]
    .spacing(4)
    .width(Length::Fill);

    container(
        row![art, Space::with_width(14), info]
            .align_y(alignment::Vertical::Center)
            .width(Length::Fill),
    )
    .padding([16, 18])
    .width(Length::Fill)
    .style(fluent_card_style(palette))
    .into()
}

fn stat_pill<'a>(
    palette: FluentPalette,
    label: &'static str,
    value: String,
) -> Element<'a, Message> {
    container(
        row![
            text(format!("{}: ", label))
                .size(13.5)
                .color(palette.text_secondary),
            text(value)
                .size(14)
                .font(Font {
                    weight: iced::font::Weight::Semibold,
                    ..Font::DEFAULT
                })
                .color(palette.text_primary),
        ]
        .align_y(alignment::Vertical::Center),
    )
    .padding([13, 18])
    .width(Length::Fill)
    .center_x(Length::Fill)
    .style(fluent_card_style(palette))
    .into()
}

struct BloomBannerProgram {
    is_dark: bool,
}

impl Program<Message> for BloomBannerProgram {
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
        draw_win11_bloom_banner(&mut frame, bounds.size(), self.is_dark);
        vec![frame.into_geometry()]
    }
}

struct GameArtProgram {
    game: GameId,
}

impl Program<Message> for GameArtProgram {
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
        draw_hub_game_art(&mut frame, bounds.size(), self.game);
        vec![frame.into_geometry()]
    }
}
