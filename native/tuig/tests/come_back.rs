//! What a conversation that is opened again brings with it, and how its steps read.
#![cfg(unix)]
#[path = "support/screen.rs"]
mod support;
use crossterm::event::{KeyCode, KeyModifiers};
use serde_json::{Value, json};
use support::{drawn, opened, press, press_with, window, write};
use tuig_native::door::client::{Ending, News, Wish};
use tuig_native::door::news::{Listed, Loaded};
use tuig_native::door::updates::Update;
use tuig_native::door::wire::Refusal;
use tuig_native::work::window::{Deed, Errand, Heard, Model, Window};

/// A window that opens an earlier conversation, and what arbora says about it.
fn restored(told: Value) -> (Window, Vec<Deed>) {
    let mut window = window();
    window.talk().model = Some("of the tab beside".to_owned());
    write(&mut window, "a draft, so the tab stays");
    let folder = std::env::temp_dir().to_string_lossy().into_owned();
    let listed = Listed {
        session: "s9".to_owned(),
        folder,
        ..Listed::default()
    };
    window.load(&listed, false);
    let tab = window.talk().tab;
    let deeds = window.receive(News::Loaded {
        tab,
        session: "s9".to_owned(),
        loaded: Loaded::parse(&json!({"_meta": {"arbora": told}})),
    });
    (window, deeds)
}

fn choose_the_second(window: &mut Window) -> Vec<Deed> {
    let model = |id: &str| Model {
        id: id.to_owned(),
        name: id.to_owned(),
        ..Model::default()
    };
    window.heard(Heard::Models(Ok(vec![model("one"), model("two")])));
    press(window, KeyCode::Down);
    press(window, KeyCode::Down);
    press(window, KeyCode::Enter)
}

fn sent(deeds: &[Deed]) -> Option<(&str, Option<&str>)> {
    deeds.iter().find_map(|deed| match deed {
        Deed::Ask(Wish::Say { text, model, .. }) => Some((text.as_str(), model.as_deref())),
        _ => None,
    })
}

// spec: TUIG-RUNTIME-R038.1
#[test]
fn a_conversation_that_is_opened_again_keeps_its_model() {
    let (mut window, _) = restored(json!({"model": "two"}));
    assert!(drawn(&mut window).0.contains("two"));
    write(&mut window, "go on");
    let deeds = press(&mut window, KeyCode::Enter);
    assert_eq!(sent(&deeds), Some(("go on", Some("two"))));
    // Without a choice it is arbora's, and never the one of another tab.
    let (window, _) = restored(json!({}));
    assert_eq!(window.talks[window.at].model, None);
}

// spec: TUIG-RUNTIME-R038.1
#[test]
fn a_model_that_is_gone_is_named_and_nothing_is_sent_before_a_choice() {
    let (mut window, deeds) = restored(json!({"modelGone": "old", "allowed": ["one", "two"]}));
    assert_eq!(deeds, [Deed::Run(Errand::Models)]);
    press(&mut window, KeyCode::Esc);
    let (text, _) = drawn(&mut window);
    assert!(
        text.contains("worked with old, which is not there"),
        "{text}"
    );
    write(&mut window, "go on");
    // The list comes again, and the message waits for the choice.
    assert_eq!(
        press(&mut window, KeyCode::Enter),
        [Deed::Run(Errand::Models)]
    );
    let deeds = choose_the_second(&mut window);
    assert_eq!(sent(&deeds), Some(("go on", Some("two"))));
}

// spec: TUIG-RUNTIME-R038.1
#[test]
fn a_message_that_was_refused_for_its_model_is_sent_after_the_choice() {
    let mut window = window();
    window.talk().model = Some("old".to_owned());
    write(&mut window, "make it");
    press(&mut window, KeyCode::Enter);
    let refusal = Refusal {
        reason: Some("model_not_available".to_owned()),
        allowed: vec!["one".to_owned(), "two".to_owned()],
        ..Refusal::default()
    };
    let ending = Ending::Failed(refusal);
    let deeds = window.receive(News::Ended { tab: 1, ending });
    assert_eq!(deeds, [Deed::Run(Errand::Models)]);
    let deeds = choose_the_second(&mut window);
    assert_eq!(sent(&deeds), Some(("make it", Some("two"))));
    assert_eq!(drawn(&mut window).0.matches("\u{258c} make it").count(), 1);
}

fn update(value: Value) -> News {
    let update = Update::parse(&value).unwrap();
    News::Update { tab: 1, update }
}

fn step(id: &str, title: &str, about: Value, text: &str) -> News {
    update(
        json!({"sessionUpdate": "tool_call", "toolCallId": id, "title": title,
        "status": "completed", "_meta": {"arbora": about},
        "content": [{"type": "content", "content": {"type": "text", "text": text}}]}),
    )
}

fn program(id: &str) -> News {
    update(
        json!({"sessionUpdate": "tool_call", "toolCallId": id, "title": "run_code",
        "status": "completed"}),
    )
}

// spec: TUIG-RUNTIME-R027
#[test]
fn one_line_says_what_was_asked_and_how_much_came() {
    let mut window = window();
    window.receive(opened(1));
    window.receive(program("p"));
    assert!(drawn(&mut window).0.contains("Program  done"));
    let about = |seq| json!({"parent": "p", "seq": seq, "state": "done", "came": "26 rows"});
    let answer = "{\"items\": [\n1,\n2]}";
    window.receive(step("p__1", "ask fleet.tools mail", about(1), answer));
    let (text, _) = drawn(&mut window);
    // The one step of a program stands for it.
    assert!(
        !text.contains("Program") && !text.contains("items"),
        "{text}"
    );
    assert!(
        text.contains("  \u{2713} ask fleet.tools mail  done  \u{25b8} 26 rows"),
        "{text}"
    );
    press_with(&mut window, KeyCode::Char('o'), KeyModifiers::CONTROL);
    let (text, _) = drawn(&mut window);
    assert!(
        text.contains("\u{25be} 26 rows") && text.contains("items"),
        "{text}"
    );
    // With a second step both stand below their program.
    window.receive(step("p__2", "find mails", about(2), answer));
    let (text, _) = drawn(&mut window);
    assert!(text.contains("Program  done"), "{text}");
    assert_eq!(text.matches("\u{2514} \u{2713}").count(), 2, "{text}");
}

// spec: TUIG-RUNTIME-R030.1
#[test]
fn an_earlier_turn_that_was_stopped_or_failed_says_so() {
    let mut window = window();
    let ended = |state: &str| {
        update(
            json!({"sessionUpdate": "tool_call", "toolCallId": "0:end", "title": "Stopped",
            "status": "completed", "_meta": {"arbora": {"history": true, "state": state}}}),
        )
    };
    window.receive(ended("stopped"));
    window.receive(ended("turn failed"));
    let (text, _) = drawn(&mut window);
    assert!(text.contains("- Stopped."), "{text}");
    assert!(text.contains("! This turn failed."), "{text}");
    assert!(!text.contains("done"), "{text}");
}
