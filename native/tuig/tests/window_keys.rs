//! TUIG-RUNTIME-R037.1: what each key, paste and click does in the window of the work.
#![cfg(unix)]
#[path = "support/screen.rs"]
mod support;
use crossterm::event::{
    Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use ratatui::layout::Rect;
use std::path::Path;
use support::{click, drawn, opened, press, press_with, window, write};
use tuig_native::door::client::{News, Wish};
use tuig_native::door::updates::Update;
use tuig_native::folder::question::{Answer, Question};
use tuig_native::folder::steps::Step;
use tuig_native::work::draft::MAX_BYTES;
use tuig_native::work::input::event;
use tuig_native::work::paint::Places;
use tuig_native::work::picker::Kind;
use tuig_native::work::talk::{Entry, Phase, SETTLE};
use tuig_native::work::window::{Deed, Over, Window};

fn text(window: &mut Window) -> String {
    window.talk().draft.text().to_owned()
}

fn asked(scope: Option<&str>) -> Window {
    let mut window = window();
    window.talk().phase = Phase::Running;
    let question = Question {
        number: 7,
        step: Step::Change {
            target: "/shop/cart.py".into(),
            before: Some("a\n".into()),
            after: "b\n".into(),
        },
        place: "cart.py".into(),
        dangers: vec![],
        scope: scope.map(str::to_owned),
        call: None,
        money: false,
    };
    window.receive(News::Question { tab: 1, question });
    window
}

fn mouse(window: &mut Window, places: &Places, kind: MouseEventKind, at: Rect) -> Vec<Deed> {
    let mouse = MouseEvent {
        kind,
        column: at.x,
        row: at.y,
        modifiers: KeyModifiers::NONE,
    };
    event(window, places, Event::Mouse(mouse))
}

fn key_of_kind(window: &mut Window, code: KeyCode, kind: KeyEventKind) -> Vec<Deed> {
    let (_, places) = drawn(window);
    let key = KeyEvent::new_with_kind(code, KeyModifiers::NONE, kind);
    event(window, &places, Event::Key(key))
}

fn picks(window: &Window) -> Option<(Kind, usize)> {
    match &window.over {
        Some(Over::Pick(picker)) => Some((picker.kind, picker.at)),
        _ => None,
    }
}

// spec: TUIG-RUNTIME-R037.1
#[test]
fn a_message_is_edited_with_the_keys_that_everybody_knows() {
    let mut window = window();
    write(&mut window, "ac");
    press(&mut window, KeyCode::Left);
    write(&mut window, "b");
    press(&mut window, KeyCode::End);
    press_with(&mut window, KeyCode::Enter, KeyModifiers::ALT);
    write(&mut window, "de");
    press_with(&mut window, KeyCode::Char('j'), KeyModifiers::CONTROL);
    assert_eq!(text(&mut window), "abc\nde\n");
    press(&mut window, KeyCode::Backspace);
    press(&mut window, KeyCode::Home);
    press(&mut window, KeyCode::Delete);
    press(&mut window, KeyCode::Right);
    assert_eq!(text(&mut window), "abc\ne");
    // Up goes to the line above, and Down back to the last one.
    press(&mut window, KeyCode::Up);
    press(&mut window, KeyCode::Home);
    write(&mut window, "1");
    press(&mut window, KeyCode::Down);
    press(&mut window, KeyCode::Home);
    write(&mut window, "2");
    assert_eq!(text(&mut window), "1abc\n2e");
    // Keys without a meaning change nothing.
    press(&mut window, KeyCode::Insert);
    press_with(&mut window, KeyCode::Char('z'), KeyModifiers::CONTROL);
    key_of_kind(&mut window, KeyCode::Char('x'), KeyEventKind::Release);
    let (_, places) = drawn(&mut window);
    assert!(event(&mut window, &places, Event::FocusGained).is_empty());
    assert_eq!(text(&mut window), "1abc\n2e");
    let sent = press(&mut window, KeyCode::Enter);
    assert!(
        matches!(&sent[..], [Deed::Ask(Wish::Say { tab: 1, text, .. }), ..] if text == "1abc\n2e"),
        "{sent:?}"
    );
    assert!(text(&mut window).is_empty());
}

// spec: TUIG-RUNTIME-R037.1
#[test]
fn an_empty_message_is_not_sent_and_too_long_a_one_is_refused() {
    let mut window = window();
    assert!(press(&mut window, KeyCode::Enter).is_empty());
    write(&mut window, "  ");
    assert!(press(&mut window, KeyCode::Enter).is_empty());
    let (_, places) = drawn(&mut window);
    event(
        &mut window,
        &places,
        Event::Paste("x".repeat(MAX_BYTES + 1)),
    );
    assert_eq!(
        text(&mut window),
        "  ",
        "a part of it would be another message"
    );
    let last = window.talk().entries.last();
    assert!(
        matches!(last, Some(Entry::Note { text, bad: true }) if text.contains("too long")),
        "{last:?}"
    );
}

// spec: TUIG-RUNTIME-R037.1
#[test]
fn leaving_needs_an_empty_message_or_a_second_press() {
    let control = KeyModifiers::CONTROL;
    let mut window = window();
    write(&mut window, "a");
    assert!(press_with(&mut window, KeyCode::Char('d'), control).is_empty());
    press(&mut window, KeyCode::Backspace);
    let leave = press_with(&mut window, KeyCode::Char('d'), control);
    assert_eq!(leave, [Deed::Quit]);
    window.talk().phase = Phase::Running;
    let first = press_with(&mut window, KeyCode::Char('c'), control);
    assert_eq!(first, [Deed::Ask(Wish::Stop { tab: 1 })]);
    let second = press_with(&mut window, KeyCode::Char('c'), control);
    assert_eq!(second, [Deed::Quit]);
    assert!(press(&mut window, KeyCode::Esc).is_empty(), "nothing runs");
}

// spec: TUIG-RUNTIME-R037.1
#[test]
fn a_held_key_starts_nothing() {
    let mut window = window();
    key_of_kind(&mut window, KeyCode::F(1), KeyEventKind::Repeat);
    assert!(window.over.is_none());
    press(&mut window, KeyCode::F(1));
    assert!(matches!(window.over, Some(Over::Help)));
    // The help takes no text and no paste, and one of three keys closes it.
    let (_, places) = drawn(&mut window);
    event(&mut window, &places, Event::Paste("lost".into()));
    press(&mut window, KeyCode::Char('w'));
    assert!(matches!(window.over, Some(Over::Help)));
    press(&mut window, KeyCode::Char('q'));
    assert!(window.over.is_none());
    press(&mut window, KeyCode::F(1));
    press_with(&mut window, KeyCode::Char('c'), KeyModifiers::CONTROL);
    assert!(window.over.is_none());
    assert_eq!(text(&mut window), "");
    // At a question a repeat never answers.
    let mut window = asked(None);
    window.talk().at_question = true;
    drawn(&mut window);
    std::thread::sleep(SETTLE);
    let held = key_of_kind(&mut window, KeyCode::Char('y'), KeyEventKind::Repeat);
    assert!(held.is_empty() && window.talk().asking.is_some());
}

// spec: TUIG-RUNTIME-R037.1
#[test]
fn a_sign_opens_a_list_and_comes_back_as_text() {
    let folder = std::env::temp_dir().join(format!("tuig-keys-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("cart.py"), "x").unwrap();
    let mut window = window();
    window.talk().folder = folder.to_string_lossy().into_owned();
    write(&mut window, "/he");
    assert_eq!(picks(&window), Some((Kind::Actions, 0)));
    press(&mut window, KeyCode::Esc);
    assert_eq!(text(&mut window), "/he");
    write(&mut window, "/");
    assert!(window.over.is_none(), "inside of a message it is a letter");
    write(&mut window, " a@");
    assert!(window.over.is_none(), "inside of a word it is a letter");
    write(&mut window, " @");
    assert_eq!(picks(&window), Some((Kind::Files, 0)));
    let (_, places) = drawn(&mut window);
    event(&mut window, &places, Event::Paste("cart".into()));
    press(&mut window, KeyCode::Enter);
    assert_eq!(text(&mut window), "/he/ a@ @cart.py ");
    std::fs::remove_dir_all(folder).unwrap();
    // A list that no sign opened leaves nothing behind.
    press_with(&mut window, KeyCode::Char('p'), KeyModifiers::CONTROL);
    press(&mut window, KeyCode::Esc);
    assert!(window.over.is_none());
    assert_eq!(text(&mut window), "/he/ a@ @cart.py ");
}

// spec: TUIG-RUNTIME-R037.1
#[test]
fn a_number_and_a_click_show_a_tab() {
    let mut window = window();
    window.open(Path::new("/"));
    window.receive(opened(2));
    let alt = KeyModifiers::ALT;
    press_with(&mut window, KeyCode::Char('1'), alt);
    assert_eq!(window.at, 0);
    press_with(&mut window, KeyCode::Char('9'), alt);
    assert_eq!(window.at, 0, "there is no ninth tab");
    let (_, places) = drawn(&mut window);
    let (area, tab) = places.tabs[1];
    assert!(click(&mut window, &places, area).is_empty());
    assert_eq!((window.at, tab), (1, 1));
}

// spec: TUIG-RUNTIME-R011.17.1
#[test]
fn the_arrows_move_in_the_question_and_escape_leaves_it() {
    let mut window = asked(Some("edits inside /shop, until this session ends"));
    drawn(&mut window);
    std::thread::sleep(SETTLE);
    let chosen = |window: &mut Window| window.talk().asking.as_ref().unwrap().chosen;
    press(&mut window, KeyCode::Tab);
    assert!(window.talk().at_question);
    press(&mut window, KeyCode::Left);
    assert_eq!(chosen(&mut window), Some(Answer::No));
    for wanted in [Answer::Once, Answer::Session, Answer::Session] {
        press(&mut window, KeyCode::Right);
        assert_eq!(chosen(&mut window), Some(wanted));
    }
    press(&mut window, KeyCode::Left);
    assert_eq!(chosen(&mut window), Some(Answer::Once));
    let (_, places) = drawn(&mut window);
    let at_change = places.question;
    let scrolled = |window: &mut Window| window.talk().asking.as_ref().unwrap().scroll;
    event(
        &mut window,
        &places,
        Event::Key(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)),
    );
    assert_eq!(scrolled(&mut window), 1);
    mouse(&mut window, &places, MouseEventKind::ScrollDown, at_change);
    assert_eq!(scrolled(&mut window), 4);
    mouse(&mut window, &places, MouseEventKind::ScrollUp, at_change);
    event(
        &mut window,
        &places,
        Event::Key(KeyEvent::new(KeyCode::Up, KeyModifiers::NONE)),
    );
    assert_eq!(scrolled(&mut window), 0);
    assert!(press(&mut window, KeyCode::Char('w')).is_empty());
    press(&mut window, KeyCode::Esc);
    assert!(!window.talk().at_question);
    assert_eq!(window.talk().phase, Phase::Running, "Escape only left it");
    press(&mut window, KeyCode::Tab);
    let deeds = press(&mut window, KeyCode::Char('s'));
    let (tab, number, answer) = (1, 7, Answer::Session);
    assert_eq!(
        deeds,
        [Deed::Ask(Wish::Answer {
            tab,
            number,
            answer
        })]
    );
    press(&mut window, KeyCode::Tab);
    assert!(!window.talk().at_question, "there is no question any more");
}

// spec: TUIG-RUNTIME-R037.1
#[test]
fn the_wheel_and_the_page_keys_move_the_conversation() {
    let mut window = window();
    let lines: Vec<String> = (0..200).map(|line| format!("line {line}")).collect();
    let update = Update::Text(lines.join("\n\n"));
    window.receive(News::Update { tab: 1, update });
    let (_, places) = drawn(&mut window);
    let talk = places.talk;
    mouse(&mut window, &places, MouseEventKind::ScrollUp, talk);
    assert_eq!(window.talk().above_end, 3);
    press(&mut window, KeyCode::PageUp);
    let page = window.talk().above_end;
    assert!(page > 10, "{page}");
    press(&mut window, KeyCode::PageDown);
    mouse(&mut window, &places, MouseEventKind::ScrollDown, talk);
    mouse(&mut window, &places, MouseEventKind::ScrollDown, talk);
    assert_eq!(window.talk().above_end, 0);
    press(&mut window, KeyCode::PageUp);
    press(&mut window, KeyCode::End);
    assert_eq!(window.talk().above_end, 0, "End goes to the newest text");
    press(&mut window, KeyCode::PageUp);
    write(&mut window, "a");
    press(&mut window, KeyCode::End);
    assert!(window.talk().above_end > 0, "with a message it is its end");
    // Other buttons and moves do nothing.
    for kind in [
        MouseEventKind::Moved,
        MouseEventKind::Down(MouseButton::Right),
    ] {
        assert!(mouse(&mut window, &places, kind, talk).is_empty());
    }
}

// spec: TUIG-RUNTIME-R037.1
#[test]
fn a_list_lies_over_everything_below_it() {
    let mut window = window();
    press_with(&mut window, KeyCode::Char('p'), KeyModifiers::CONTROL);
    let (_, places) = drawn(&mut window);
    mouse(
        &mut window,
        &places,
        MouseEventKind::ScrollDown,
        places.talk,
    );
    assert_eq!(picks(&window), Some((Kind::Actions, 1)));
    mouse(&mut window, &places, MouseEventKind::ScrollUp, places.talk);
    assert_eq!(picks(&window), Some((Kind::Actions, 0)));
    // Inside of the panel a click beside the rows keeps it, outside it closes.
    let mut edge = places.panel;
    (edge.width, edge.height) = (1, 1);
    click(&mut window, &places, edge);
    assert!(window.over.is_some());
    assert_eq!(places.panel.x.min(1), 1, "there is room beside the panel");
    click(&mut window, &places, Rect::new(0, 0, 1, 1));
    assert!(window.over.is_none());
    press_with(&mut window, KeyCode::Char('p'), KeyModifiers::CONTROL);
    let (_, places) = drawn(&mut window);
    let first = places.picks.iter().find(|(_, row)| *row == 0).unwrap().0;
    let deeds = click(&mut window, &places, first);
    assert!(
        matches!(&deeds[..], [Deed::Ask(Wish::Open { tab: 2, .. })]),
        "{deeds:?}"
    );
    // The wheel over the help moves nothing below it.
    press(&mut window, KeyCode::F(1));
    mouse(&mut window, &places, MouseEventKind::ScrollUp, places.talk);
    assert_eq!(window.talk().above_end, 0);
}

// spec: TUIG-RUNTIME-R037.1, TUIG-RUNTIME-R030.1
#[test]
fn enter_takes_a_conversation_only_while_no_message_is_written() {
    let mut window = window();
    window.talk().elsewhere = true;
    write(&mut window, "a");
    let deeds = press(&mut window, KeyCode::Enter);
    assert!(
        !matches!(&deeds[..], [Deed::Ask(Wish::Load { .. })]),
        "{deeds:?}"
    );
    window.talk().elsewhere = true;
    let deeds = press(&mut window, KeyCode::Enter);
    assert!(
        matches!(&deeds[..], [Deed::Ask(Wish::Load { take: true, .. })]),
        "{deeds:?}"
    );
}
