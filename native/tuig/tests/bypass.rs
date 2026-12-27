//! TUIG-RUNTIME-R026: the mode of arbora that answers for the person, as this window shows it.
#![cfg(unix)]
#[path = "support/screen.rs"]
mod support;
use crossterm::event::KeyCode;
use serde_json::json;
use support::{click, drawn, press, window};
use tuig_native::door::client::Wish;
use tuig_native::door::wire::Refusal;
use tuig_native::work::mode::Told;
use tuig_native::work::window::{Deed, Errand, Heard, Press, Window};

const WARNING: &str = "A command can do everything your account can, also read passwords, send data and extend this mode.";
const NOW: u64 = 1_000_000;

fn told(on: bool, session: &str) -> Heard {
    let switches = json!([{"session": session, "since_ms": 0, "until_ms": NOW + 7_260_000}]);
    Heard::Bypass(Ok(Told::parse(&json!({
        "on": on, "allowed": true, "switches": if on { switches } else { json!([]) },
        "page": "/console/bypass", "warning": WARNING,
        "covers": ["Files and commands"], "stays": ["Payments and orders"],
    }))))
}

fn accepts(accepted: bool) -> Deed {
    Deed::Ask(Wish::AcceptBypass { accepted })
}

fn at_arbora() -> Window {
    let mut window = window();
    window.now_ms = NOW;
    window
}

// spec: TUIG-RUNTIME-R026.1
#[test]
fn the_mode_is_shown_accepted_once_and_ended() {
    let mut window = at_arbora();
    window.heard(told(false, ""));
    let (text, _) = drawn(&mut window);
    assert!(!text.to_lowercase().contains("bypass is on"), "{text}");
    assert_eq!(
        press(&mut window, KeyCode::F(4)),
        [Deed::Run(Errand::Bypass)]
    );
    let (text, places) = drawn(&mut window);
    let text = text
        .replace('\u{2502}', " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    for words in [
        "The bypass is off",
        "/console/bypass",
        "extend this mode",
        "Payments and orders",
    ] {
        assert!(text.contains(words), "{words}: {text}");
    }
    // Here it can only be looked at: the page of arbora switches it on.
    for code in [KeyCode::Enter, KeyCode::Char('a'), KeyCode::Char('y')] {
        assert!(press(&mut window, code).is_empty(), "{code}");
    }
    let page = "https://arbora.example/console/bypass".to_owned();
    let open = places
        .over
        .iter()
        .find(|(_, press)| *press == Press::Page(page.clone()));
    let deeds = click(&mut window, &places, open.unwrap().0);
    assert_eq!(deeds, [Deed::Run(Errand::Page(page))]);

    // It is on now, and this window still asks until its person says so here.
    window.heard(told(true, ""));
    press(&mut window, KeyCode::Esc);
    let (text, _) = drawn(&mut window);
    assert!(
        text.contains("Bypass is on at Arbora, 2 h 1 min left. It does not count here"),
        "{text}"
    );
    press(&mut window, KeyCode::F(4));
    assert!(
        press(&mut window, KeyCode::Enter).is_empty(),
        "Enter alone accepts nothing"
    );
    assert_eq!(press(&mut window, KeyCode::Char('a')), [accepts(true)]);
    let (text, _) = drawn(&mut window);
    assert!(text.contains("BYPASS ON, 2 h 1 min left"), "{text}");

    // It ends here with one press more, and the window asks again at once.
    press(&mut window, KeyCode::F(4));
    let deeds = press(&mut window, KeyCode::Char('x'));
    assert_eq!(deeds, [accepts(false), Deed::Run(Errand::BypassOff)]);
    window.heard(told(false, ""));
    press(&mut window, KeyCode::Esc);
    let (text, _) = drawn(&mut window);
    assert!(!text.contains("BYPASS ON"), "{text}");
}

// spec: TUIG-RUNTIME-R026.1
#[test]
fn an_end_at_arbora_takes_the_word_of_this_window_back() {
    let mut window = at_arbora();
    window.heard(told(true, ""));
    press(&mut window, KeyCode::F(4));
    press(&mut window, KeyCode::Char('a'));
    assert_eq!(window.heard(told(false, "")), [accepts(false)]);
    window.heard(told(true, ""));
    assert!(window.can_accept(), "the next time asks again");
    // A mode of another conversation is not the mode of this one.
    window.heard(told(true, "another"));
    let (text, _) = drawn(&mut window);
    assert!(!text.contains("on at Arbora, "), "{text}");
    // After its time it is not shown any more, also without a word of arbora.
    window.heard(told(true, "s1"));
    window.now_ms = NOW + 7_260_000;
    let (text, _) = drawn(&mut window);
    assert!(!text.contains("on at Arbora, "), "{text}");
}

// spec: TUIG-RUNTIME-R026.1
#[test]
fn an_arbora_that_does_not_tell_it_is_named() {
    let mut window = at_arbora();
    press(&mut window, KeyCode::F(4));
    window.heard(Heard::Bypass(Err(Refusal::said("No Arbora answers at x"))));
    let (text, _) = drawn(&mut window);
    assert!(text.contains("No Arbora answers at x"), "{text}");
    let mut local = Window::new(None);
    assert!(press(&mut local, KeyCode::F(4)).is_empty());
    assert!(local.said.contains("Only a running Arbora"));
}
