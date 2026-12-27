//! One window on a terminal that is not there. Each test crate uses a part of it.
#![allow(dead_code)]
use crossterm::event::{
    Event, KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use ratatui::{Terminal, backend::TestBackend, buffer::Buffer, layout::Rect};
use std::path::Path;
use tuig_native::door::client::News;
use tuig_native::work::input::event;
use tuig_native::work::look::{Colours, Look};
use tuig_native::work::paint::{Places, screen};
use tuig_native::work::window::{Deed, Window};

pub const SIZE: (u16, u16) = (100, 30);

/// A window at an arbora, with one open conversation in a folder that is there.
pub fn window() -> Window {
    let mut window = Window::new(Some("https://arbora.example".to_owned()));
    window.quiet = true;
    window.open(Path::new("/"));
    window.receive(opened(1));
    window
}

pub fn opened(tab: u64) -> News {
    let session = format!("s{tab}");
    News::Opened { tab, session }
}

pub fn text_of(buffer: &Buffer) -> String {
    let rows = buffer.content.chunks(buffer.area.width.into());
    let rows = rows.map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>());
    rows.collect::<Vec<_>>().join("\n")
}

pub fn painted(window: &mut Window, (width, height): (u16, u16), look: &Look) -> (Buffer, Places) {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    let mut places = Places::default();
    terminal
        .draw(|frame| places = screen(frame, window, look))
        .unwrap();
    (terminal.backend().buffer().clone(), places)
}

pub fn drawn(window: &mut Window) -> (String, Places) {
    let (buffer, places) = painted(window, SIZE, &Look::new("canopy", Colours::None));
    (text_of(&buffer), places)
}

pub fn press_with(window: &mut Window, code: KeyCode, modifiers: KeyModifiers) -> Vec<Deed> {
    let (_, places) = drawn(window);
    event(window, &places, Event::Key(KeyEvent::new(code, modifiers)))
}

pub fn press(window: &mut Window, code: KeyCode) -> Vec<Deed> {
    press_with(window, code, KeyModifiers::NONE)
}

pub fn write(window: &mut Window, text: &str) {
    for c in text.chars() {
        press(window, KeyCode::Char(c));
    }
}

pub fn click(window: &mut Window, places: &Places, area: Rect) -> Vec<Deed> {
    let mouse = MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column: area.x,
        row: area.y,
        modifiers: KeyModifiers::NONE,
    };
    event(window, places, Event::Mouse(mouse))
}
