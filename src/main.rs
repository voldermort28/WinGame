mod bridge;
mod core;
mod games;

use bridge::{AppController, ClientAction};
use core::storage::ThemeMode;
use std::borrow::Cow;
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::window::WindowBuilder;
use wry::http::{header::CONTENT_TYPE, Response};
use wry::WebViewBuilder;

#[cfg(target_os = "macos")]
mod macos_glass {
    use objc2::msg_send;
    use objc2::runtime::{AnyClass, AnyObject};
    use objc2_foundation::{NSRect, NSString};
    use tao::platform::macos::WindowExtMacOS;
    use tao::window::Window;

    /// Installs a real native macOS `NSVisualEffectView` (BehindWindow frosted glass)
    /// underneath the transparent WKWebView so desktop translucency shines smoothly
    /// through the glossy Windows 11 Acrylic/Mica outer shell.
    pub fn install_vibrancy(window: &Window, is_dark: bool) {
        unsafe {
            let ns_win = window.ns_window() as *mut AnyObject;
            if ns_win.is_null() {
                return;
            }
            let _: () = msg_send![ns_win, setOpaque: false];
            if let Some(color_cls) = AnyClass::get("NSColor") {
                let clear: *mut AnyObject = msg_send![color_cls, clearColor];
                if !clear.is_null() {
                    let _: () = msg_send![ns_win, setBackgroundColor: clear];
                }
            }

            let content_view: *mut AnyObject = msg_send![ns_win, contentView];
            if content_view.is_null() {
                return;
            }
            let bounds: NSRect = msg_send![content_view, bounds];

            let Some(vev_cls) = AnyClass::get("NSVisualEffectView") else {
                return;
            };
            let vev: *mut AnyObject = msg_send![vev_cls, alloc];
            let vev: *mut AnyObject = msg_send![vev, initWithFrame: bounds];
            if vev.is_null() {
                return;
            }
            // NSViewWidthSizable (2) | NSViewHeightSizable (16) = 18
            let _: () = msg_send![vev, setAutoresizingMask: 18usize];
            // NSVisualEffectBlendingModeBehindWindow = 0
            let _: () = msg_send![vev, setBlendingMode: 0isize];
            // NSVisualEffectMaterialHUDWindow = 13 (luminous, ultra-translucent Apple glass)
            let _: () = msg_send![vev, setMaterial: 13isize];
            // NSVisualEffectStateActive = 1 (always frosted & vibrant)
            let _: () = msg_send![vev, setState: 1isize];
            // Place below WKWebView (NSWindowBelow = -1)
            let nil: *mut AnyObject = std::ptr::null_mut();
            let _: () =
                msg_send![content_view, addSubview: vev, positioned: -1isize, relativeTo: nil];
            let _: () = msg_send![vev, release];

            set_appearance(window, is_dark);
        }
    }

    pub fn set_appearance(window: &Window, is_dark: bool) {
        unsafe {
            let ns_win = window.ns_window() as *mut AnyObject;
            if ns_win.is_null() {
                return;
            }
            let Some(app_cls) = AnyClass::get("NSAppearance") else {
                return;
            };
            let name = if is_dark {
                NSString::from_str("NSAppearanceNameDarkAqua")
            } else {
                NSString::from_str("NSAppearanceNameAqua")
            };
            let appearance: *mut AnyObject = msg_send![app_cls, appearanceNamed: &*name];
            if !appearance.is_null() {
                let _: () = msg_send![ns_win, setAppearance: appearance];
            }
        }
    }
}

enum UserEvent {
    Ipc(String),
}

const INDEX_HTML: &[u8] = include_bytes!("../ui/index.html");
const STYLES_CSS: &[u8] = include_bytes!("../ui/styles.css");
const CARDS_JS: &[u8] = include_bytes!("../ui/cards.js");
const MINESWEEPER_JS: &[u8] = include_bytes!("../ui/minesweeper.js");
const APP_JS: &[u8] = include_bytes!("../ui/app.js");
const BLOOM_HERO_JPG: &[u8] = include_bytes!("../ui/assets/bloom_hero.jpg");
const COURT_KING_RED: &[u8] = include_bytes!("../ui/assets/court_king_red.jpg");
const COURT_KING_BLACK: &[u8] = include_bytes!("../ui/assets/court_king_black.jpg");
const COURT_QUEEN_RED: &[u8] = include_bytes!("../ui/assets/court_queen_red.jpg");
const COURT_QUEEN_BLACK: &[u8] = include_bytes!("../ui/assets/court_queen_black.jpg");
const COURT_JACK_RED: &[u8] = include_bytes!("../ui/assets/court_jack_red.jpg");
const COURT_JACK_BLACK: &[u8] = include_bytes!("../ui/assets/court_jack_black.jpg");

fn main() -> wry::Result<()> {
    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let mut builder = WindowBuilder::new()
        .with_title("WinGame")
        .with_inner_size(LogicalSize::new(1260.0, 800.0))
        .with_min_inner_size(LogicalSize::new(980.0, 640.0))
        .with_transparent(true);

    // Native macOS traffic lights seamlessly integrated with frosted live vibrancy glass
    #[cfg(target_os = "macos")]
    {
        use tao::platform::macos::WindowBuilderExtMacOS;
        builder = builder
            .with_titlebar_transparent(true)
            .with_fullsize_content_view(true)
            .with_title_hidden(true);
    }

    let window = builder.build(&event_loop).expect("create native window");
    let mut controller = AppController::new();

    let webview = WebViewBuilder::new()
        .with_transparent(true)
        .with_custom_protocol("wingame".into(), |_id, request| {
            let path = request.uri().path();
            let (mime, bytes): (&str, &'static [u8]) = match path {
                "/" | "/index.html" => ("text/html; charset=utf-8", INDEX_HTML),
                "/styles.css" => ("text/css; charset=utf-8", STYLES_CSS),
                "/cards.js" => ("application/javascript; charset=utf-8", CARDS_JS),
                "/minesweeper.js" => ("application/javascript; charset=utf-8", MINESWEEPER_JS),
                "/app.js" => ("application/javascript; charset=utf-8", APP_JS),
                "/assets/bloom_hero.jpg" => ("image/jpeg", BLOOM_HERO_JPG),
                "/assets/court_king_red.jpg" => ("image/jpeg", COURT_KING_RED),
                "/assets/court_king_black.jpg" => ("image/jpeg", COURT_KING_BLACK),
                "/assets/court_queen_red.jpg" => ("image/jpeg", COURT_QUEEN_RED),
                "/assets/court_queen_black.jpg" => ("image/jpeg", COURT_QUEEN_BLACK),
                "/assets/court_jack_red.jpg" => ("image/jpeg", COURT_JACK_RED),
                "/assets/court_jack_black.jpg" => ("image/jpeg", COURT_JACK_BLACK),
                _ => ("text/plain; charset=utf-8", b"Not Found"),
            };
            Response::builder()
                .header(CONTENT_TYPE, mime)
                .body(Cow::Borrowed(bytes))
                .expect("build protocol response")
        })
        .with_ipc_handler(move |req| {
            let _ = proxy.send_event(UserEvent::Ipc(req.into_body()));
        })
        .with_url("wingame://localhost/")
        .build(&window)?;

    #[cfg(target_os = "macos")]
    macos_glass::install_vibrancy(&window, controller.settings.theme == ThemeMode::Dark);

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                controller.save_all();
                *control_flow = ControlFlow::Exit;
            }
            Event::UserEvent(UserEvent::Ipc(raw)) => {
                if let Ok(action) = serde_json::from_str::<ClientAction>(&raw) {
                    if matches!(action, ClientAction::DragWindow) {
                        let _ = window.drag_window();
                        return;
                    }
                    if matches!(action, ClientAction::TickSecond) {
                        if let Some(tick_json) = controller.tick_second_fast() {
                            let script = format!(
                                "window.__WINGAME_TICK__ && window.__WINGAME_TICK__({tick_json});"
                            );
                            let _ = webview.evaluate_script(&script);
                        }
                        return;
                    }
                    controller.handle_action(action);
                    window.set_title(controller.window_title());
                    #[cfg(target_os = "macos")]
                    macos_glass::set_appearance(
                        &window,
                        controller.settings.theme == ThemeMode::Dark,
                    );
                    let state_json = controller.serialize_state();
                    let script = format!(
                        "window.__WINGAME_RECEIVE__ && window.__WINGAME_RECEIVE__({state_json});"
                    );
                    let _ = webview.evaluate_script(&script);
                }
            }
            _ => {}
        }
    });
}
