use crate::core::storage::Settings;
use crate::messages::{InfoNotice, Message, Route};
use crate::theme::fluent::{
    content_pane_style, infobar_style, mica_window_style, nav_item_style, subtle_button_style,
    titlebar_button_style, FluentPalette,
};
use crate::theme::icons;
use iced::widget::{button, column, container, mouse_area, row, text, Space};
use iced::{alignment, Background, Border, Color, Element, Length, Padding};

pub fn view_shell<'a>(
    palette: FluentPalette,
    route: Route,
    sidebar_expanded: bool,
    settings: &Settings,
    notice: Option<&'a InfoNotice>,
    content: Element<'a, Message>,
) -> Element<'a, Message> {
    let titlebar = view_titlebar(palette, route, settings);
    let sidebar = view_sidebar(palette, route, sidebar_expanded);

    let mut content_col = column![].width(Length::Fill).height(Length::Fill);
    if let Some(info) = notice {
        let bar = container(
            row![
                text(&info.text).size(13).color(palette.text_primary),
                Space::with_width(Length::Fill),
                button(icons::icon(icons::CLOSE, 12.0, palette.text_secondary))
                    .padding([4, 8])
                    .style(subtle_button_style(palette))
                    .on_press(Message::DismissNotice),
            ]
            .align_y(alignment::Vertical::Center)
            .spacing(10),
        )
        .padding([8, 14])
        .width(Length::Fill)
        .style(infobar_style(palette, info.is_error));

        content_col = content_col.push(
            container(bar)
                .padding(Padding {
                    top: 10.0,
                    right: 16.0,
                    bottom: 0.0,
                    left: 16.0,
                })
                .width(Length::Fill),
        );
    }
    content_col = content_col.push(content);

    let main_pane = container(content_col)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(content_pane_style(palette));

    let body = row![sidebar, main_pane]
        .width(Length::Fill)
        .height(Length::Fill);

    container(
        column![titlebar, body]
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .style(mica_window_style(palette))
    .into()
}

fn view_titlebar<'a>(
    palette: FluentPalette,
    route: Route,
    settings: &Settings,
) -> Element<'a, Message> {
    let drag_region = mouse_area(
        row![
            Space::with_width(14),
            icons::color_icon(icons::WINGAME_LOGO, 16.0),
            Space::with_width(10),
            text(route.window_title())
                .size(13)
                .color(palette.text_primary),
            Space::with_width(Length::Fill),
        ]
        .align_y(alignment::Vertical::Center)
        .height(Length::Fixed(38.0))
        .width(Length::Fill),
    )
    .on_press(Message::DragWindow);

    let sound_btn = button(icons::icon(
        if settings.sound_enabled {
            icons::VOLUME_ON
        } else {
            icons::VOLUME_OFF
        },
        15.0,
        palette.text_secondary,
    ))
    .padding([6, 10])
    .style(subtle_button_style(palette))
    .on_press(Message::ToggleSound);

    let theme_btn = button(icons::icon(
        if palette.is_dark {
            icons::SUN
        } else {
            icons::MOON
        },
        15.0,
        palette.text_secondary,
    ))
    .padding([6, 10])
    .style(subtle_button_style(palette))
    .on_press(Message::ToggleTheme);

    let min_btn = button(
        container(icons::icon(icons::MINIMIZE, 12.0, palette.text_primary))
            .center_x(Length::Fill)
            .center_y(Length::Fill),
    )
    .width(Length::Fixed(46.0))
    .height(Length::Fixed(38.0))
    .style(titlebar_button_style(palette, false))
    .on_press(Message::MinimizeWindow);

    let max_btn = button(
        container(icons::icon(icons::MAXIMIZE, 11.0, palette.text_primary))
            .center_x(Length::Fill)
            .center_y(Length::Fill),
    )
    .width(Length::Fixed(46.0))
    .height(Length::Fixed(38.0))
    .style(titlebar_button_style(palette, false))
    .on_press(Message::ToggleMaximizeWindow);

    let close_btn = button(
        container(icons::icon(icons::CLOSE, 11.0, palette.text_primary))
            .center_x(Length::Fill)
            .center_y(Length::Fill),
    )
    .width(Length::Fixed(46.0))
    .height(Length::Fixed(38.0))
    .style(titlebar_button_style(palette, true))
    .on_press(Message::CloseWindow);

    container(
        row![
            drag_region,
            sound_btn,
            Space::with_width(2),
            theme_btn,
            Space::with_width(6),
            min_btn,
            max_btn,
            close_btn,
        ]
        .align_y(alignment::Vertical::Center)
        .height(Length::Fixed(38.0))
        .width(Length::Fill),
    )
    .style(move |_| container::Style {
        background: Some(Background::Color(palette.titlebar_bg)),
        ..Default::default()
    })
    .width(Length::Fill)
    .height(Length::Fixed(38.0))
    .into()
}

fn view_sidebar<'a>(palette: FluentPalette, route: Route, expanded: bool) -> Element<'a, Message> {
    let width = if expanded { 216.0 } else { 58.0 };

    let hamburger = button(
        container(icons::icon(icons::MENU, 16.0, palette.text_primary))
            .width(Length::Fixed(34.0))
            .height(Length::Fixed(30.0))
            .center_x(Length::Fixed(34.0))
            .center_y(Length::Fixed(30.0)),
    )
    .padding(2)
    .style(subtle_button_style(palette))
    .on_press(Message::ToggleSidebar);

    let mut nav = column![
        container(hamburger).padding(Padding {
            top: 4.0,
            right: 8.0,
            bottom: 8.0,
            left: 8.0,
        }),
        nav_button(
            palette,
            Route::Hub,
            route == Route::Hub,
            expanded,
            icons::HOME,
            "Home"
        ),
    ]
    .spacing(3)
    .width(Length::Fixed(width))
    .height(Length::Fill);

    if expanded {
        nav = nav.push(
            container(text("Games").size(12).color(palette.text_secondary)).padding(Padding {
                top: 12.0,
                right: 12.0,
                bottom: 4.0,
                left: 14.0,
            }),
        );
    } else {
        nav = nav.push(Space::with_height(10));
    }

    nav = nav
        .push(nav_button(
            palette,
            Route::Minesweeper,
            route == Route::Minesweeper,
            expanded,
            icons::MINESWEEPER,
            "Minesweeper",
        ))
        .push(nav_button(
            palette,
            Route::Klondike,
            route == Route::Klondike,
            expanded,
            icons::SOLITAIRE,
            "Solitaire",
        ))
        .push(nav_button(
            palette,
            Route::Spider,
            route == Route::Spider,
            expanded,
            icons::SPIDER,
            "Spider Solitaire",
        ))
        .push(nav_button(
            palette,
            Route::FreeCell,
            route == Route::FreeCell,
            expanded,
            icons::FREECELL,
            "FreeCell",
        ))
        .push(Space::with_height(Length::Fill))
        .push(nav_button(
            palette,
            Route::Statistics,
            route == Route::Statistics,
            expanded,
            icons::STATS,
            "Statistics",
        ))
        .push(nav_button(
            palette,
            Route::Settings,
            route == Route::Settings,
            expanded,
            icons::SETTINGS,
            "Settings",
        ))
        .push(Space::with_height(10));

    container(nav)
        .width(Length::Fixed(width))
        .height(Length::Fill)
        .padding([0, 6])
        .into()
}

fn nav_button<'a>(
    palette: FluentPalette,
    target: Route,
    active: bool,
    expanded: bool,
    icon_bytes: &'static [u8],
    label: &'static str,
) -> Element<'a, Message> {
    // Iconic Windows 11 3px vertical Accent pill indicator on left edge of active nav item
    let indicator =
        container(Space::new(Length::Fixed(3.0), Length::Fixed(18.0))).style(move |_| {
            container::Style {
                background: Some(Background::Color(if active {
                    palette.accent
                } else {
                    Color::TRANSPARENT
                })),
                border: Border {
                    radius: 2.0.into(),
                    ..Default::default()
                },
                ..Default::default()
            }
        });

    let icon_color = if active {
        palette.accent
    } else {
        palette.text_primary
    };

    let mut content = row![
        indicator,
        Space::with_width(8),
        icons::icon(icon_bytes, 16.0, icon_color),
    ]
    .align_y(alignment::Vertical::Center);

    if expanded {
        content = content
            .push(Space::with_width(12))
            .push(text(label).size(13.5).color(palette.text_primary));
    }

    button(content)
        .width(Length::Fill)
        .padding([9, 4])
        .style(nav_item_style(palette, active))
        .on_press(Message::Navigate(target))
        .into()
}
