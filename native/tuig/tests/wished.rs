//! TUIG-RUNTIME-R042: every wish of a program that draws the window itself.
#![cfg(unix)]
#[path = "support/screen.rs"]
mod support;
use serde_json::{Value, json};
use std::path::Path;
use support::{opened, window};
use tuig_native::door::client::{News, Wish};
use tuig_native::door::news::Listed;
use tuig_native::folder::question::{Answer, Question};
use tuig_native::folder::steps::Step;
use tuig_native::work::picker::Kind;
use tuig_native::work::talk::{Phase, SETTLE};
use tuig_native::work::window::{Deed, Errand, Over, Window};
use tuig_native::work::wished::{named_files, wish};

fn kind(window: &Window) -> Option<Kind> {
    match &window.over {
        Some(Over::Pick(picker)) => Some(picker.kind),
        _ => None,
    }
}

fn listed(session: &str, folder: &str) -> Listed {
    Listed {
        session: session.to_owned(),
        folder: folder.to_owned(),
        title: session.to_owned(),
        updated: String::new(),
    }
}

// spec: TUIG-RUNTIME-R042
#[test]
fn a_wish_reaches_only_the_tab_that_it_names() {
    let mut window = window();
    window.open(Path::new("/"));
    window.receive(opened(2));
    assert_eq!(window.at, 1);
    let say = |tab: Value, text: &str| json!({"do": "say", "tab": tab, "text": text});
    for gone in [json!(99), json!("1"), Value::Null] {
        assert!(wish(&mut window, &say(gone, "hello")).is_empty());
        assert_eq!(window.at, 1, "nothing else is shown");
    }
    assert!(wish(&mut window, &say(json!(1), " \n")).is_empty());
    assert_eq!(window.at, 0, "the tab that is meant stands in front");
    let deeds = wish(&mut window, &say(json!(1), "hello"));
    assert!(
        matches!(&deeds[..], [Deed::Ask(Wish::Say { tab: 1, text, .. }), ..] if text == "hello"),
        "{deeds:?}"
    );
    let stop = wish(&mut window, &json!({"do": "stop", "tab": 1}));
    assert_eq!(stop, [Deed::Ask(Wish::Stop { tab: 1 })]);
    assert!(wish(&mut window, &json!({"do": "stop", "tab": 2})).is_empty());
    let close = wish(&mut window, &json!({"do": "close", "tab": 2}));
    assert_eq!(close, [Deed::Ask(Wish::Close { tab: 2 })]);
    assert!(wish(&mut window, &json!({"do": "show", "tab": 2})).is_empty());
    assert_eq!(window.talks.len(), 1);
}

// spec: TUIG-RUNTIME-R042
#[test]
fn only_an_offered_answer_to_the_shown_question_counts() {
    let mut window = window();
    window.talk().phase = Phase::Running;
    let answer = |number: Value, answer: &str| json!({"do": "answer", "tab": 1, "number": number, "answer": answer});
    assert!(
        wish(&mut window, &answer(Value::Null, "once")).is_empty(),
        "there is no question"
    );
    let question = Question {
        number: 7,
        step: Step::Change {
            target: "/shop/cart.py".into(),
            before: None,
            after: "a\n".into(),
        },
        place: "cart.py".into(),
        dangers: vec![],
        scope: None,
        call: None,
        money: false,
    };
    window.receive(News::Question { tab: 1, question });
    support::drawn(&mut window);
    std::thread::sleep(SETTLE);
    for (number, word) in [(json!(8), "once"), (json!(7), "yes"), (json!(7), "session")] {
        assert!(
            wish(&mut window, &answer(number, word)).is_empty(),
            "{word}"
        );
        assert!(window.talk().asking.is_some());
    }
    let (tab, number, answer_no) = (1, 7, Answer::No);
    let deeds = wish(&mut window, &answer(json!(7), "no"));
    let wanted = Wish::Answer {
        tab,
        number,
        answer: answer_no,
    };
    assert_eq!(deeds, [Deed::Ask(wanted)]);
}

// spec: TUIG-RUNTIME-R042
#[test]
fn a_list_is_filtered_and_an_entry_taken_by_its_place() {
    let mut window = window();
    for alone in ["choose", "delete", "filter"] {
        assert!(wish(&mut window, &json!({"do": alone, "at": 0})).is_empty());
    }
    let act = |name: &str| json!({"do": "act", "name": name});
    assert!(wish(&mut window, &act("nothing-like-this")).is_empty());
    assert!(wish(&mut window, &act("stop")).is_empty(), "nothing runs");
    assert!(wish(&mut window, &act("actions")).is_empty());
    assert_eq!(kind(&window), Some(Kind::Actions));
    // Only the list of conversations deletes.
    assert!(wish(&mut window, &json!({"do": "delete", "at": 0})).is_empty());
    wish(&mut window, &json!({"do": "filter", "text": "leave tuig"}));
    for beside in [json!(5), json!(-1), json!("0")] {
        assert!(wish(&mut window, &json!({"do": "choose", "at": beside})).is_empty());
        assert_eq!(kind(&window), Some(Kind::Actions), "the list stays");
    }
    let deeds = wish(&mut window, &json!({"do": "choose", "at": 0}));
    assert_eq!(deeds, [Deed::Quit]);

    window.sessions = vec![listed("one", "/"), listed("two", "/")];
    let deeds = wish(&mut window, &act("sessions"));
    assert_eq!(deeds, [Deed::Ask(Wish::List { folder: None })]);
    let delete = json!({"do": "delete", "at": 1});
    assert!(
        wish(&mut window, &delete).is_empty(),
        "the first press asks"
    );
    let session = "two".to_owned();
    assert_eq!(
        wish(&mut window, &delete),
        [Deed::Ask(Wish::Delete { session })]
    );
}

// spec: TUIG-RUNTIME-R042
#[test]
fn a_folder_is_opened_only_when_it_is_there() {
    let mut window = window();
    let file = std::env::temp_dir().join(format!("tuig-wished-{}", std::process::id()));
    std::fs::write(&file, "x").unwrap();
    for no_folder in ["/not/there/at/all", "", file.to_str().unwrap()] {
        assert!(wish(&mut window, &json!({"do": "open", "folder": no_folder})).is_empty());
        assert_eq!(window.said, "There is no such folder");
    }
    std::fs::remove_file(file).unwrap();
    let deeds = wish(&mut window, &json!({"do": "open", "folder": "/usr/.."}));
    let (tab, folder) = (2, "/".into());
    assert_eq!(deeds, [Deed::Ask(Wish::Open { tab, folder })]);
}

// spec: TUIG-RUNTIME-R042, TUIG-RUNTIME-R026.1
#[test]
fn the_bypass_is_looked_at_accepted_and_ended() {
    let mut window = window();
    let accepts = |accepted| Deed::Ask(Wish::AcceptBypass { accepted });
    let look = wish(&mut window, &json!({"do": "look"}));
    assert_eq!(look, [Deed::Run(Errand::Bypass)]);
    for (said, accepted) in [
        (json!(true), true),
        (json!("true"), false),
        (json!(1), false),
    ] {
        let deeds = wish(&mut window, &json!({"do": "accept", "yes": said}));
        assert_eq!(deeds, [accepts(accepted)], "only a plain yes is one");
        assert_eq!(window.mode.accepted, accepted);
    }
    let off = wish(&mut window, &json!({"do": "off"}));
    assert_eq!(off, [accepts(false), Deed::Run(Errand::BypassOff)]);
    wish(&mut window, &json!({"do": "act", "name": "help"}));
    assert!(window.over.is_some());
    assert!(wish(&mut window, &json!({"do": "dismiss"})).is_empty());
    assert!(window.over.is_none());
    for unknown in [json!({"do": "dance"}), json!({}), json!([1]), Value::Null] {
        assert!(wish(&mut window, &unknown).is_empty());
    }
}

// spec: TUIG-RUNTIME-R042, TUIG-RUNTIME-R030.1
#[test]
fn a_conversation_is_taken_here_from_another_window() {
    let mut window = window();
    window.talk().elsewhere = true;
    let deeds = wish(&mut window, &json!({"do": "take", "tab": 1}));
    assert!(
        matches!(&deeds[..], [Deed::Ask(Wish::Load { tab: 1, session, take: true, .. })] if session == "s1"),
        "{deeds:?}"
    );
    assert!(!window.talk().elsewhere);
    let folder = std::env::temp_dir().join(format!("tuig-named-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("cart.py"), "x").unwrap();
    window.talk().folder = folder.to_string_lossy().into_owned();
    assert_eq!(named_files(&mut window), ["cart.py"]);
    std::fs::remove_dir_all(folder).unwrap();
    assert!(named_files(&mut window).is_empty(), "the folder is gone");
}
