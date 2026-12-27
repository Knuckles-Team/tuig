//! TUIG-RUNTIME-R037.1, R038 and R030: every action, model, file and conversation by its name.
#![cfg(unix)]
#[path = "support/screen.rs"]
mod support;
use crossterm::event::KeyCode;
use std::path::Path;
use support::{click, drawn, opened, press, window, write};
use tuig_native::door::client::{News, Wish};
use tuig_native::door::news::Listed;
use tuig_native::door::wire::Refusal;
use tuig_native::work::actions::{ACTIONS, Action, of_key};
use tuig_native::work::window::{Deed, Errand, Heard, Model, Over, Window};

fn listed(session: &str, folder: &str, updated: &str) -> Listed {
    Listed {
        session: session.to_owned(),
        folder: folder.to_owned(),
        title: format!("about {session}"),
        updated: updated.to_owned(),
    }
}

// spec: TUIG-RUNTIME-R037.1
#[test]
fn every_action_has_a_key_and_stands_in_the_list() {
    let mut keys: Vec<&str> = ACTIONS.iter().map(|entry| entry.key).collect();
    keys.sort_unstable();
    keys.dedup();
    assert_eq!(keys.len(), ACTIONS.len(), "no key does two things");
    let mut window = window();
    press(&mut window, KeyCode::Char('/'));
    write(&mut window, "earlier");
    let (text, _) = drawn(&mut window);
    assert!(
        text.contains("/sessions  F2") && !text.contains("/theme"),
        "{text}"
    );
    press(&mut window, KeyCode::Esc);
    // The sign was meant as text, so nothing of it is lost.
    assert_eq!(window.talk().draft.text(), "/earlier");
    window.talk().draft.take();
    press(&mut window, KeyCode::Char('/'));
    write(&mut window, "/theme");
    assert_eq!(press(&mut window, KeyCode::Enter), [Deed::Theme]);
    assert_eq!(window.talk().draft.text(), "");
    let help = crossterm::event::KeyEvent::from(KeyCode::F(1));
    assert_eq!(of_key(help), Some(Action::Help));
    press(&mut window, KeyCode::F(1));
    let (text, _) = drawn(&mut window);
    assert!(
        text.contains("Alt+Enter") && text.contains("Ctrl+W"),
        "{text}"
    );
}

// spec: TUIG-RUNTIME-R037.1
#[test]
fn an_entry_writes_text_and_starts_nothing() {
    let folder = std::env::temp_dir().join(format!("tuig-files-{}", std::process::id()));
    std::fs::create_dir_all(folder.join("src")).unwrap();
    std::fs::write(folder.join("src/cart.py"), "x").unwrap();
    let mut window = Window::new(None);
    window.open(&folder);
    window.receive(opened(1));
    write(&mut window, "look at @");
    write(&mut window, "cart");
    let (text, places) = drawn(&mut window);
    assert!(text.contains("src/cart.py"), "{text}");
    assert!(click(&mut window, &places, places.picks[0].0).is_empty());
    assert_eq!(window.talk().draft.text(), "look at @src/cart.py ");
    // In the middle of a word it is only a sign.
    write(&mut window, "me@example");
    assert!(window.over.is_none());
    std::fs::remove_dir_all(folder).unwrap();
}

// spec: TUIG-RUNTIME-R038.1
#[test]
fn a_model_is_chosen_from_the_served_list() {
    let mut window = window();
    assert_eq!(
        press(&mut window, KeyCode::F(3)),
        [Deed::Run(Errand::Models)]
    );
    let model = |id: &str, default| Model {
        id: id.to_owned(),
        name: format!("The {id} one"),
        provider: "local".to_owned(),
        default,
    };
    window.heard(Heard::Models(Ok(vec![
        model("fast", true),
        model("deep", false),
    ])));
    let (text, _) = drawn(&mut window);
    assert!(
        text.contains("The fast one") && text.contains("fast  local  default"),
        "{text}"
    );
    write(&mut window, "deep");
    press(&mut window, KeyCode::Enter);
    let (text, _) = drawn(&mut window);
    assert!(
        text.contains("\u{b7} deep"),
        "the choice stands at the message: {text}"
    );
    write(&mut window, "go");
    let deeds = press(&mut window, KeyCode::Enter);
    let with = matches!(&deeds[0], Deed::Ask(Wish::Say { model: Some(id), .. }) if id == "deep");
    assert!(with, "{deeds:?}");
    // The model went away meanwhile: the refusal names the others, and the choice is gone.
    let refusal = Refusal {
        reason: Some("model_not_available".to_owned()),
        allowed: vec!["fast".to_owned()],
        ..Refusal::default()
    };
    let ending = tuig_native::door::client::Ending::Failed(refusal);
    window.receive(News::Ended { tab: 1, ending });
    let (text, _) = drawn(&mut window);
    assert!(text.contains("You can choose: fast."), "{text}");
    assert_eq!(window.talk().model, None);
    press(&mut window, KeyCode::F(3));
    window.heard(Heard::Models(Err(Refusal::said("Sign in first"))));
    let (text, _) = drawn(&mut window);
    assert!(text.contains("Sign in first"), "{text}");
}

// spec: TUIG-RUNTIME-R030.1
#[test]
fn earlier_conversations_are_found_opened_taken_and_deleted() {
    let mut window = window();
    let list = Deed::Ask(Wish::List { folder: None });
    assert_eq!(press(&mut window, KeyCode::F(2)), [list]);
    let all = vec![
        listed("other", "/tmp", "2026-12-27T10:00:00Z"),
        listed("old", "/", "2026-12-20T10:00:00Z"),
        listed("new", "/", "2026-12-26T10:00:00Z"),
        listed("away", "/not/on/this/machine", "2026-12-26T10:00:00Z"),
    ];
    window.receive(News::Listed(Ok(all)));
    let (text, _) = drawn(&mut window);
    let at = |words: &str| {
        text.find(words)
            .unwrap_or_else(|| panic!("{words}: {text}"))
    };
    assert!(at("about new") < at("about old") && at("about old") < at("about other"));
    // One press asks, the second one deletes.
    press(&mut window, KeyCode::Down);
    assert!(press(&mut window, KeyCode::Delete).is_empty());
    let session = "old".to_owned();
    let deeds = press(&mut window, KeyCode::Delete);
    assert_eq!(
        deeds,
        [Deed::Ask(Wish::Delete {
            session: session.clone()
        })]
    );
    let refused = None;
    window.receive(News::Deleted { session, refused });
    let (text, _) = drawn(&mut window);
    assert!(
        !text.contains("about old") && text.contains("is deleted"),
        "{text}"
    );
    // The empty first tab makes place for the conversation.
    press(&mut window, KeyCode::Up);
    let deeds = press(&mut window, KeyCode::Enter);
    assert_eq!(deeds[0], Deed::Ask(Wish::Close { tab: 1 }));
    let loads = |deed: &Deed, taken: bool| {
        matches!(deed, Deed::Ask(Wish::Load { tab: 2, session, take, .. })
            if session == "new" && *take == taken)
    };
    assert!(loads(&deeds[1], false), "{deeds:?}");
    let refusal = Refusal {
        reason: Some("session_open_elsewhere".to_owned()),
        ..Refusal::default()
    };
    window.receive(News::Refused { tab: 2, refusal });
    let (text, _) = drawn(&mut window);
    assert!(text.contains("open in another window"), "{text}");
    assert!(loads(&press(&mut window, KeyCode::Enter)[0], true));
    // One that is on another machine is not opened.
    press(&mut window, KeyCode::F(2));
    write(&mut window, "away");
    assert!(press(&mut window, KeyCode::Enter).is_empty());
    assert!(window.said.contains("not on this machine"));
}

// spec: TUIG-RUNTIME-R030.1
#[test]
fn the_newest_conversation_of_the_folder_goes_on() {
    let mut window = Window::new(Some("https://arbora.example".to_owned()));
    let deeds = window.begin(Path::new("/"), Some("go on".to_owned()), true);
    assert_eq!(deeds, [Deed::Ask(Wish::List { folder: None })]);
    let all = vec![
        listed("old", "/", "2026-12-20T10:00:00Z"),
        listed("new", "/", "2026-12-26T10:00:00Z"),
        listed("other", "/tmp", "2026-12-27T10:00:00Z"),
    ];
    let deeds = window.receive(News::Listed(Ok(all)));
    let last =
        matches!(deeds.last(), Some(Deed::Ask(Wish::Load { session, .. })) if session == "new");
    assert!(last, "{deeds:?}");
    assert_eq!(window.talk().queued, ["go on"]);
}

// spec: TUIG-RUNTIME-R029
#[test]
fn another_folder_is_found_by_its_path() {
    let mut window = window();
    press(&mut window, KeyCode::F(7));
    write(&mut window, "us");
    let (text, _) = drawn(&mut window);
    assert!(text.contains("/usr"), "{text}");
    write(&mut window, "r");
    let deeds = press(&mut window, KeyCode::Enter);
    let opens = matches!(&deeds[..], [Deed::Ask(Wish::Open { tab: 2, folder })] if folder == Path::new("/usr"));
    assert!(opens, "{deeds:?}");
    press(&mut window, KeyCode::F(7));
    write(&mut window, "/no-such-folder");
    assert!(press(&mut window, KeyCode::Enter).is_empty());
    assert!(matches!(window.over, Some(Over::Pick(_))));
}

// spec: TUIG-RUNTIME-R030.1
#[test]
fn a_long_title_leaves_the_time_and_the_folder_in_sight() {
    let mut window = window();
    press(&mut window, KeyCode::F(2));
    let long = listed(&"word ".repeat(40), "/tmp", "2026-12-27T10:00:00Z");
    window.receive(News::Listed(Ok(vec![long])));
    let (text, _) = drawn(&mut window);
    let row = text.lines().find(|line| line.contains("word word"));
    let row = row.unwrap_or_else(|| panic!("{text}"));
    assert!(
        row.contains('\u{2026}') && row.contains("2026-12-27 10:00  /tmp"),
        "{row}"
    );
}
