//! TUIG-RUNTIME-R034.1 and R035: several conversations in one window that rests when they do.
#![cfg(unix)]
#[path = "support/screen.rs"]
mod support;
use crossterm::event::{Event, KeyCode, KeyModifiers, MouseEvent, MouseEventKind};
use std::path::Path;
use support::{click, drawn, opened, painted, press, press_with, text_of, window, write};
use tuig_native::door::client::{Ending, News, Wish};
use tuig_native::door::news::Loaded;
use tuig_native::door::updates::{PlanStep, ToolState, Update};
use tuig_native::door::wire::Refusal;
use tuig_native::folder::question::Question;
use tuig_native::folder::steps::Step;
use tuig_native::work::input::event;
use tuig_native::work::look::{Colours, Look};
use tuig_native::work::talk::Phase;
use tuig_native::work::window::{Deed, Errand, Window};

fn words(window: &mut Window, tab: u64, text: &str) {
    let update = Update::Text(text.to_owned());
    window.receive(News::Update { tab, update });
}

fn command(tab: u64) -> News {
    let step = Step::Run {
        line: "ls".to_owned(),
        folder: "/".into(),
    };
    let question = Question {
        number: 1,
        step,
        place: String::new(),
        dangers: vec![],
        scope: None,
        call: None,
        money: false,
    };
    News::Question { tab, question }
}

// spec: TUIG-RUNTIME-R034.1
#[test]
fn tabs_open_move_close_and_show_who_waits() {
    let mut window = window();
    write(&mut window, "fix the cart");
    let deeds = press(&mut window, KeyCode::Enter);
    let said = Wish::Say {
        tab: 1,
        text: "fix the cart".to_owned(),
        model: None,
    };
    // A turn starts, and with it the look at what answers for the person.
    assert_eq!(deeds, [Deed::Ask(said), Deed::Run(Errand::Bypass)]);
    let deeds = press_with(&mut window, KeyCode::Char('t'), KeyModifiers::CONTROL);
    assert!(matches!(&deeds[..], [Deed::Ask(Wish::Open { tab: 2, .. })]));
    window.receive(opened(2));
    words(&mut window, 1, "in the first tab");
    let (text, places) = drawn(&mut window);
    assert!(
        text.contains("fix the cart") && !text.contains("in the first tab"),
        "{text}"
    );
    // A question in the background shows at its tab and in the title of the terminal.
    window.receive(command(1));
    let (text, _) = drawn(&mut window);
    assert!(text.lines().next().unwrap().contains("? "), "{text}");
    assert!(window.title().starts_with("? 1 waiting"));
    assert!(window.talk().asking.is_none(), "the shown tab asks nothing");
    click(&mut window, &places, places.tabs[0].0);
    let (text, _) = drawn(&mut window);
    assert!(
        text.contains("in the first tab") && text.contains("Run this command"),
        "{text}"
    );
    press_with(&mut window, KeyCode::Right, KeyModifiers::ALT);
    assert_eq!(window.at, 1);
    press_with(&mut window, KeyCode::Char('1'), KeyModifiers::ALT);
    assert_eq!(window.at, 0);
    // A running turn is not closed by one press.
    let close = |window: &mut Window| press_with(window, KeyCode::Char('w'), KeyModifiers::CONTROL);
    assert!(close(&mut window).is_empty());
    assert_eq!(close(&mut window), [Deed::Ask(Wish::Close { tab: 1 })]);
    assert_eq!(window.talks.len(), 1);
    // The last tab makes place for a new one.
    let deeds = close(&mut window);
    assert_eq!(deeds.len(), 2);
    assert!(matches!(deeds[1], Deed::Ask(Wish::Open { tab: 3, .. })));
}

// spec: TUIG-RUNTIME-R034.1
#[test]
fn many_tabs_keep_the_shown_one_in_sight() {
    let mut window = window();
    for tab in 2..=12 {
        window.open(Path::new("/"));
        window.receive(opened(tab));
        window.talk().title = format!("conversation number {tab}");
    }
    let look = Look::new("canopy", Colours::All);
    for size in [(100, 30), (40, 24), (320, 60)] {
        let (buffer, places) = painted(&mut window, size, &look);
        let first = text_of(&buffer).lines().next().unwrap().to_owned();
        assert!(first.contains("12 "), "{first}");
        assert!(places.tabs.iter().any(|(_, at)| *at == 11));
        for (area, _) in &places.buttons {
            assert!(area.right() <= size.0 && area.bottom() <= size.1);
        }
    }
}

// spec: TUIG-RUNTIME-R035.1
#[test]
fn nothing_moves_at_rest() {
    let mut window = window();
    assert!(!window.moves(), "a conversation that waits for words rests");
    write(&mut window, "go");
    press(&mut window, KeyCode::Enter);
    assert!(window.moves());
    let (text, _) = drawn(&mut window);
    // With less motion the state stands there as a word and a still sign.
    assert!(text.contains("\u{25cb} works 0 s"), "{text}");
    window.quiet = false;
    let (text, _) = drawn(&mut window);
    assert!(!text.contains("\u{25cb} works"), "{text}");
    let ending = Ending::Finished;
    window.receive(News::Ended { tab: 1, ending });
    assert!(!window.moves());
}

// spec: TUIG-RUNTIME-R029
#[test]
fn a_connection_that_comes_back_replaces_the_conversation_and_says_what_is_unclear() {
    let mut window = window();
    write(&mut window, "make it");
    press(&mut window, KeyCode::Enter);
    words(&mut window, 1, "half");
    window.receive(News::Away("Arbora closed the connection".to_owned()));
    let (text, _) = drawn(&mut window);
    assert!(text.contains("makes the connection again"), "{text}");
    // What is written now waits, and nothing is sent into the void.
    write(&mut window, "and then this");
    assert!(press(&mut window, KeyCode::Enter).is_empty());
    window.receive(News::Connected);
    window.receive(News::Reloading { tab: 1 });
    let update = Update::Person("make it".to_owned());
    window.receive(News::Update { tab: 1, update });
    words(&mut window, 1, "half and whole");
    let loaded = Loaded {
        running: false,
        left_out: 0,
        unknown: vec!["command".to_owned()],
        ..Loaded::default()
    };
    let session = "s1".to_owned();
    let deeds = window.receive(News::Loaded {
        tab: 1,
        session,
        loaded,
    });
    let text_sent =
        matches!(&deeds[0], Deed::Ask(Wish::Say { text, .. }) if text == "and then this");
    assert!(text_sent, "{deeds:?}");
    let (text, _) = drawn(&mut window);
    assert_eq!(text.matches("half").count(), 1, "{text}");
    assert!(
        text.contains("Nobody knows whether a command happened"),
        "{text}"
    );
}

// spec: TUIG-RUNTIME-R011.17.3
#[test]
fn reading_back_stays_where_it_is_while_text_comes_in() {
    let mut window = window();
    window.talk().phase = Phase::Running;
    for at in 0..200 {
        words(&mut window, 1, &format!("line {at}\n\n"));
    }
    press(&mut window, KeyCode::PageUp);
    let (before, _) = drawn(&mut window);
    assert!(!before.contains("line 199"), "{before}");
    let first = |text: &str| text.lines().nth(1).unwrap().to_owned();
    words(&mut window, 1, "more\n\nand more\n\n");
    drawn(&mut window);
    let (after, places) = drawn(&mut window);
    assert_eq!(first(&after), first(&before));
    assert!(after.contains("lines below"), "{after}");
    click(&mut window, &places, places.over[0].0);
    let (text, places) = drawn(&mut window);
    assert!(text.contains("and more"), "{text}");
    let wheel = MouseEvent {
        kind: MouseEventKind::ScrollUp,
        column: 5,
        row: 5,
        modifiers: KeyModifiers::NONE,
    };
    event(&mut window, &places, Event::Mouse(wheel));
    assert_eq!(window.talk().above_end, 3);
}

// spec: TUIG-RUNTIME-R011.17.3
#[test]
fn an_earlier_message_comes_back_and_never_costs_a_draft() {
    let mut window = window();
    for text in ["one", "two"] {
        write(&mut window, text);
        press(&mut window, KeyCode::Enter);
        let ending = Ending::Finished;
        window.receive(News::Ended { tab: 1, ending });
    }
    press(&mut window, KeyCode::Up);
    assert_eq!(window.talk().draft.text(), "two");
    press(&mut window, KeyCode::Up);
    assert_eq!(window.talk().draft.text(), "one");
    press(&mut window, KeyCode::Down);
    press(&mut window, KeyCode::Down);
    assert_eq!(window.talk().draft.text(), "");
    write(&mut window, "new words");
    press(&mut window, KeyCode::Up);
    assert_eq!(window.talk().draft.text(), "new words");
}

// spec: TUIG-RUNTIME-R040.1
#[test]
fn the_steps_of_a_plan_stand_with_their_state_while_it_runs() {
    let mut window = window();
    window.talk().phase = Phase::Running;
    let step = |at: usize, state| PlanStep {
        text: format!("step {at}"),
        state,
    };
    let steps = (0..12).map(|at| {
        step(
            at,
            if at < 5 {
                ToolState::Done
            } else {
                ToolState::Pending
            },
        )
    });
    let update = Update::Plan(steps.collect());
    window.receive(News::Update { tab: 1, update });
    words(&mut window, 1, "x");
    let (text, _) = drawn(&mut window);
    assert!(
        text.contains("\u{2713} step 4") && text.contains("\u{25cb} step 5"),
        "{text}"
    );
    assert!(
        !text.contains("step 3") && !text.contains("step 10"),
        "{text}"
    );
}

// spec: TUIG-RUNTIME-R034.1
#[test]
fn a_tab_whose_conversation_can_not_open_says_why() {
    let mut window = window();
    let refusal = Refusal::said("The folder is not there any more");
    window.receive(News::Refused { tab: 1, refusal });
    let (text, _) = drawn(&mut window);
    assert!(text.contains("The folder is not there any more"), "{text}");
    write(&mut window, "x");
    assert!(press(&mut window, KeyCode::Enter).is_empty());
}
