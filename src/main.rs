mod app;
mod core;
mod games;
mod messages;
mod theme;
mod ui;

use app::WinGameApp;
use iced::{window, Size};

fn main() -> iced::Result {
    iced::application(WinGameApp::title, WinGameApp::update, WinGameApp::view)
        .subscription(WinGameApp::subscription)
        .theme(WinGameApp::theme)
        .antialiasing(true)
        .window(window::Settings {
            size: Size::new(1240.0, 790.0),
            min_size: Some(Size::new(960.0, 640.0)),
            decorations: false,
            resizable: true,
            ..Default::default()
        })
        .run_with(WinGameApp::new)
}
