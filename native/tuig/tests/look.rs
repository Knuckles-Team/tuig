//! TUIG-RUNTIME-R036: every role can be read in every palette, and without colour.
#![cfg(unix)]
#[path = "support/screen.rs"]
mod support;
use crossterm::event::{KeyCode, KeyModifiers};
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use support::{painted, press, press_with, text_of, window, write};
use tuig_native::door::updates::ToolState;
use tuig_native::work::look::{Colours, Look, THEMES};
use tuig_native::work::rows::state_words;
use tuig_native::work::window::Deed;

fn luminance(color: Color) -> f64 {
    let Color::Rgb(r, g, b) = color else {
        panic!("a colour of a palette: {color:?}");
    };
    let linear = |channel: u8| {
        let value = f64::from(channel) / 255.0;
        if value <= 0.04045 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b)
}

fn contrast(style: Style, ground: Style) -> f64 {
    let ground = style.bg.or(ground.bg).unwrap();
    let (a, b) = (luminance(style.fg.unwrap()), luminance(ground));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// Every role that carries words. The quiet lines carry none.
fn roles(look: &Look) -> Vec<(&'static str, Style)> {
    vec![
        ("text", look.text),
        ("muted", look.muted),
        ("person", look.person),
        ("agent", look.agent),
        ("thought", look.thought),
        ("tool", look.tool),
        ("heading", look.heading),
        ("code", look.code),
        ("panel", look.panel),
        ("raised", look.raised),
        ("link", look.link),
        ("good", look.good),
        ("bad", look.bad),
        ("asks", look.asks),
        ("added", look.added),
        ("removed", look.removed),
        ("alarm", look.alarm),
        ("word", look.word),
        ("string", look.string),
        ("number", look.number),
    ]
}

// spec: TUIG-RUNTIME-R036.1, TUIG-RUNTIME-R008.3, TUIG-RUNTIME-R008.2.1
#[test]
fn every_role_is_readable_in_every_palette() {
    assert_eq!(THEMES[0], "canopy", "it is the default");
    assert_eq!(
        Look::new("of a later version", Colours::All),
        Look::new("canopy", Colours::All)
    );
    let mut seen = Vec::new();
    for theme in THEMES {
        let look = Look::new(theme, Colours::All);
        for (name, style) in roles(&look) {
            let ratio = contrast(style, look.text);
            assert!(ratio >= 4.5, "{theme} {name}: {ratio:.2}");
        }
        // Words of a list stand on its raised ground.
        for style in [
            look.muted,
            look.person,
            look.asks,
            look.good,
            look.bad,
            look.link,
        ] {
            let ratio = contrast(style.bg(look.raised.bg.unwrap()), look.raised);
            assert!(ratio >= 4.5, "{theme} raised: {ratio:.2}");
        }
        assert!(!seen.contains(&look), "{theme} is a palette of its own");
        seen.push(look);
    }
}

// spec: TUIG-RUNTIME-R036.1, TUIG-RUNTIME-R008.1
#[test]
fn states_differ_without_colour() {
    let look = Look::new("canopy", Colours::None);
    for (name, style) in roles(&look) {
        let colours = (style.fg.unwrap(), style.bg.unwrap());
        assert_eq!(colours, (Color::Reset, Color::Reset), "{name}");
    }
    let states = [
        ToolState::Running,
        ToolState::Done,
        ToolState::Failed,
        ToolState::Refused,
        ToolState::Unclear,
        ToolState::Waits,
    ];
    let mut words = states.map(|state| state_words(state, &look).1).to_vec();
    words.sort_unstable();
    words.dedup();
    assert_eq!(
        words.len(),
        states.len(),
        "each state has a word of its own"
    );
    // A terminal with 256 colours gets the nearest ones and no others.
    for (name, style) in roles(&Look::new("canopy", Colours::Few)) {
        let known = |colour| matches!(colour, Some(Color::Indexed(16..)));
        assert!(known(style.fg) && known(style.bg), "{name}: {style:?}");
    }
}

// spec: TUIG-RUNTIME-R008.6
#[test]
fn every_view_is_drawn_at_every_width() {
    let look = Look::new("canopy", Colours::All);
    let views = [
        KeyCode::F(1),
        KeyCode::F(2),
        KeyCode::F(3),
        KeyCode::F(4),
        KeyCode::F(7),
    ];
    for width in [40, 100, 320] {
        let size = (width, 24);
        let (text, _) = painted(&mut window(), size, &look);
        assert!(text_of(&text).contains("shows every action"), "{width}");
        for view in views {
            let mut window = support::window();
            let (plain, _) = painted(&mut window, size, &look);
            press(&mut window, view);
            let (over, places) = painted(&mut window, size, &look);
            assert_ne!(text_of(&plain), text_of(&over), "{view:?} at {width}");
            let inside = |area: &Rect| area.right() <= width && area.bottom() <= 24;
            assert!(places.buttons.iter().all(|(area, _)| inside(area)));
        }
    }
}

// spec: TUIG-RUNTIME-R015.53, TUIG-RUNTIME-R008.2.3.2.1
#[test]
fn f6_goes_round_the_palettes_and_keeps_the_draft() {
    let mut window = window();
    write(&mut window, "half a thought");
    let deeds = press(&mut window, KeyCode::F(6));
    assert_eq!(deeds, [Deed::Theme]);
    assert_eq!(window.talk().draft.text(), "half a thought");
    for modifiers in [KeyModifiers::CONTROL, KeyModifiers::ALT] {
        assert!(press_with(&mut window, KeyCode::F(6), modifiers).is_empty());
    }
}
