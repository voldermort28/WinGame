use crate::core::card::today_key;
use crate::core::storage::{format_duration, format_playtime, AllStats, GameId};
use crate::messages::Message;
use crate::theme::fluent::{fluent_card_style, standard_button_style, FluentPalette};
use iced::widget::{button, column, container, progress_bar, row, scrollable, text, Space};
use iced::{alignment, Element, Font, Length};

pub fn view_stats<'a>(palette: FluentPalette, stats: &AllStats) -> Element<'a, Message> {
    let today = today_key();
    let total_played: u32 = GameId::ALL.iter().map(|g| stats.get(*g).played).sum();
    let total_wins = stats.total_wins();
    let overall_rate = if total_played == 0 {
        0
    } else {
        ((total_wins as f64 / total_played as f64) * 100.0).round() as u32
    };

    let header = row![
        column![
            text("Statistics")
                .size(26)
                .font(Font {
                    weight: iced::font::Weight::Semibold,
                    ..Font::DEFAULT
                })
                .color(palette.text_primary),
            text("Track your personal records across all 4 classic Windows games")
                .size(13.5)
                .color(palette.text_secondary),
        ]
        .spacing(4),
        Space::with_width(Length::Fill),
        button(text("Reset Statistics").size(13))
            .padding([8, 14])
            .style(standard_button_style(palette))
            .on_press(Message::ResetStats),
    ]
    .align_y(alignment::Vertical::Center)
    .width(Length::Fill);

    let summary_row = row![
        kpi_card(palette, "Total Played", total_played.to_string()),
        kpi_card(palette, "Total Wins", total_wins.to_string()),
        kpi_card(palette, "Win Rate", format!("{}%", overall_rate)),
        kpi_card(
            palette,
            "Total Playtime",
            format_playtime(stats.total_playtime_secs())
        ),
    ]
    .spacing(14)
    .width(Length::Fill);

    let row1 = row![
        game_stat_card(palette, GameId::Minesweeper, stats, &today),
        game_stat_card(palette, GameId::Klondike, stats, &today),
    ]
    .spacing(16)
    .width(Length::Fill);

    let row2 = row![
        game_stat_card(palette, GameId::Spider, stats, &today),
        game_stat_card(palette, GameId::FreeCell, stats, &today),
    ]
    .spacing(16)
    .width(Length::Fill);

    let content = column![header, summary_row, row1, row2]
        .spacing(18)
        .padding([24, 28])
        .width(Length::Fill);

    scrollable(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn kpi_card<'a>(
    palette: FluentPalette,
    title: &'static str,
    value: String,
) -> Element<'a, Message> {
    container(
        column![
            text(title).size(12.5).color(palette.text_secondary),
            text(value)
                .size(22)
                .font(Font {
                    weight: iced::font::Weight::Semibold,
                    ..Font::DEFAULT
                })
                .color(palette.text_primary),
        ]
        .spacing(4),
    )
    .padding([14, 18])
    .width(Length::Fill)
    .style(fluent_card_style(palette))
    .into()
}

fn game_stat_card<'a>(
    palette: FluentPalette,
    game: GameId,
    stats: &AllStats,
    today: &str,
) -> Element<'a, Message> {
    let gs = stats.get(game);
    let rate = gs.win_rate_percent();
    let best_time = gs
        .best_time_secs
        .map(format_duration)
        .unwrap_or_else(|| "--:--".into());
    let daily_badge = if stats.is_daily_completed(today, game) {
        "Daily Completed ✓"
    } else {
        "Daily Available"
    };

    let header = row![
        text(game.display_name())
            .size(17)
            .font(Font {
                weight: iced::font::Weight::Semibold,
                ..Font::DEFAULT
            })
            .color(palette.text_primary),
        Space::with_width(Length::Fill),
        text(daily_badge)
            .size(12)
            .color(if stats.is_daily_completed(today, game) {
                palette.success
            } else {
                palette.text_secondary
            }),
    ]
    .align_y(alignment::Vertical::Center);

    let bar = progress_bar(0.0..=100.0, rate as f32).height(Length::Fixed(6.0));

    let metrics = column![
        metric_line(
            palette,
            "Played / Won",
            format!("{} / {}", gs.played, gs.won)
        ),
        metric_line(palette, "Win Rate", format!("{}%", rate)),
        metric_line(palette, "Best Time", best_time),
        metric_line(palette, "Best Score", gs.best_score.to_string()),
        metric_line(
            palette,
            "Current / Best Streak",
            format!("{} / {}", gs.current_streak, gs.best_streak)
        ),
        metric_line(
            palette,
            "Time Played",
            format_playtime(gs.total_playtime_secs)
        ),
    ]
    .spacing(6);

    container(column![header, bar, Space::with_height(4), metrics].spacing(10))
        .padding([16, 20])
        .width(Length::Fill)
        .style(fluent_card_style(palette))
        .into()
}

fn metric_line<'a>(
    palette: FluentPalette,
    label: &'static str,
    value: String,
) -> Element<'a, Message> {
    row![
        text(label).size(13).color(palette.text_secondary),
        Space::with_width(Length::Fill),
        text(value)
            .size(13)
            .font(Font {
                weight: iced::font::Weight::Medium,
                ..Font::DEFAULT
            })
            .color(palette.text_primary),
    ]
    .width(Length::Fill)
    .into()
}
