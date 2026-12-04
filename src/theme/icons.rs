use iced::widget::svg::{self, Handle, Svg};
use iced::{Color, Length};

pub fn icon<'a>(bytes: &'static [u8], size: f32, color: Color) -> Svg<'a> {
    Svg::new(Handle::from_memory(bytes))
        .width(Length::Fixed(size))
        .height(Length::Fixed(size))
        .style(move |_, _| svg::Style { color: Some(color) })
}

pub fn color_icon<'a>(bytes: &'static [u8], size: f32) -> Svg<'a> {
    Svg::new(Handle::from_memory(bytes))
        .width(Length::Fixed(size))
        .height(Length::Fixed(size))
}

pub const WINGAME_LOGO: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <rect x="2" y="2" width="9" height="9" rx="2" fill="#0078D4"/>
  <rect x="13" y="2" width="9" height="9" rx="2" fill="#28A8EA"/>
  <rect x="2" y="13" width="9" height="9" rx="2" fill="#1890DC"/>
  <rect x="13" y="13" width="9" height="9" rx="2" fill="#50C8FF"/>
</svg>"##;

pub const MENU: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round">
  <line x1="4" y1="6.5" x2="20" y2="6.5"/>
  <line x1="4" y1="12" x2="20" y2="12"/>
  <line x1="4" y1="17.5" x2="20" y2="17.5"/>
</svg>"#;

pub const HOME: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3.5 10.5L12 3.5l8.5 7V20a1 1 0 0 1-1 1h-5v-6.5h-5V21h-5a1 1 0 0 1-1-1z"/>
</svg>"#;

pub const MINESWEEPER: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round">
  <circle cx="12" cy="12" r="5"/>
  <line x1="12" y1="2.5" x2="12" y2="6"/>
  <line x1="12" y1="18" x2="12" y2="21.5"/>
  <line x1="2.5" y1="12" x2="6" y2="12"/>
  <line x1="18" y1="12" x2="21.5" y2="12"/>
  <line x1="5.3" y1="5.3" x2="7.8" y2="7.8"/>
  <line x1="16.2" y1="16.2" x2="18.7" y2="18.7"/>
  <line x1="18.7" y1="5.3" x2="16.2" y2="7.8"/>
  <line x1="7.8" y1="16.2" x2="5.3" y2="18.7"/>
</svg>"#;

pub const SOLITAIRE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round">
  <rect x="6" y="3" width="12" height="18" rx="2.2"/>
  <path d="M12 8.5c-2 2.2-3 3.4-3 4.6a1.8 1.8 0 0 0 3 1.3 1.8 1.8 0 0 0 3-1.3c0-1.2-1-2.4-3-4.6z" fill="currentColor" stroke="none"/>
  <line x1="12" y1="14.2" x2="12" y2="16.4"/>
</svg>"#;

pub const SPIDER: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round">
  <circle cx="12" cy="14" r="3.5"/>
  <circle cx="12" cy="8.8" r="2"/>
  <path d="M9.5 11.5L4.5 9M9 14H4M9.5 16L5 19.5M14.5 11.5L19.5 9M15 14h5M14.5 16L19 19.5"/>
</svg>"#;

pub const FREECELL: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round">
  <rect x="3" y="4" width="7.5" height="7" rx="1.5"/>
  <rect x="13.5" y="4" width="7.5" height="7" rx="1.5"/>
  <rect x="3" y="13.5" width="7.5" height="6.5" rx="1.5"/>
  <rect x="13.5" y="13.5" width="7.5" height="6.5" rx="1.5"/>
</svg>"#;

pub const STATS: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
  <line x1="4" y1="20" x2="20" y2="20"/>
  <rect x="5.5" y="12" width="3" height="8" rx="0.8"/>
  <rect x="10.5" y="7" width="3" height="13" rx="0.8"/>
  <rect x="15.5" y="4" width="3" height="16" rx="0.8"/>
</svg>"#;

pub const SETTINGS: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round">
  <circle cx="12" cy="12" r="3.2"/>
  <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c.26.6.85 1 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"/>
</svg>"#;

pub const SUN: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round">
  <circle cx="12" cy="12" r="4"/>
  <line x1="12" y1="2.5" x2="12" y2="5"/>
  <line x1="12" y1="19" x2="12" y2="21.5"/>
  <line x1="2.5" y1="12" x2="5" y2="12"/>
  <line x1="19" y1="12" x2="21.5" y2="12"/>
  <line x1="5.3" y1="5.3" x2="7.1" y2="7.1"/>
  <line x1="16.9" y1="16.9" x2="18.7" y2="18.7"/>
  <line x1="18.7" y1="5.3" x2="16.9" y2="7.1"/>
  <line x1="7.1" y1="16.9" x2="5.3" y2="18.7"/>
</svg>"#;

pub const MOON: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
  <path d="M20.2 14.4A8.5 8.5 0 1 1 9.6 3.8a7 7 0 0 0 10.6 10.6z"/>
</svg>"#;

pub const VOLUME_ON: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
  <polygon points="11 5 6 9 2.5 9 2.5 15 6 15 11 19 11 5"/>
  <path d="M15.5 8.5a5 5 0 0 1 0 7"/>
  <path d="M18.8 5.8a9 9 0 0 1 0 12.4"/>
</svg>"#;

pub const VOLUME_OFF: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
  <polygon points="11 5 6 9 2.5 9 2.5 15 6 15 11 19 11 5"/>
  <line x1="22" y1="9" x2="16" y2="15"/>
  <line x1="16" y1="9" x2="22" y2="15"/>
</svg>"#;

pub const UNDO: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
  <path d="M9 14L4 9l5-5"/>
  <path d="M4 9h10.5a5.5 5.5 0 0 1 0 11H11"/>
</svg>"#;

pub const HINT: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
  <path d="M9 18h6"/>
  <path d="M10 21h4"/>
  <path d="M12 2a7 7 0 0 0-4 12.7c.6.5 1 1.2 1 2h6c0-.8.4-1.5 1-2A7 7 0 0 0 12 2z"/>
</svg>"#;

pub const NEW_GAME: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 12a9 9 0 1 0 3-6.7L3 8"/>
  <path d="M3 3v5h5"/>
</svg>"#;

pub const FLAG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
  <line x1="6" y1="21" x2="6" y2="4"/>
  <path d="M6 4l12 4.2L6 13z"/>
</svg>"#;

pub const CALENDAR: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
  <rect x="3" y="4.5" width="18" height="16.5" rx="2"/>
  <line x1="16" y1="2.5" x2="16" y2="6.5"/>
  <line x1="8" y1="2.5" x2="8" y2="6.5"/>
  <line x1="3" y1="10" x2="21" y2="10"/>
</svg>"#;

pub const MINIMIZE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.2">
  <line x1="3" y1="8.5" x2="13" y2="8.5"/>
</svg>"#;

pub const MAXIMIZE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.2">
  <rect x="3.5" y="3.5" width="9" height="9" rx="1"/>
</svg>"#;

pub const CLOSE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.25" stroke-linecap="round">
  <line x1="3.5" y1="3.5" x2="12.5" y2="12.5"/>
  <line x1="12.5" y1="3.5" x2="3.5" y2="12.5"/>
</svg>"#;
