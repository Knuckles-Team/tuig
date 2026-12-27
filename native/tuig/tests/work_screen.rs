//! TUIG-RUNTIME-R011.17: what the work screen shows, and what counts as an answer.
#![cfg(unix)]
#[path = "support/screen.rs"]
mod support;
use crossterm::event::{Event, KeyCode};
use serde_json::{Value, json};
use std::time::{Duration, Instant};
use support::{click, drawn, press, window};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::sync::mpsc;
use tokio::time::timeout;
use tuig_native::door::carrier::Carrier;
use tuig_native::door::client::{Ending, News, Wish, run};
use tuig_native::door::updates::Update;
use tuig_native::folder::question::{Answer, Question};
use tuig_native::folder::steps::Step;
use tuig_native::work::diff::visible;
use tuig_native::work::draft::{Draft, MAX_BYTES};
use tuig_native::work::input::event;
use tuig_native::work::talk::{Entry, HELD_BYTES, Phase, SETTLE};
use tuig_native::work::window::{Deed, Window};

fn question(scope: Option<&str>) -> News {
    let step = Step::Change {
        target: "/shop/cart.py".into(),
        before: Some("a\nold\n".into()),
        after: "a\nnew\u{202e}\n".into(),
    };
    let question = Question {
        number: 7,
        step,
        place: "cart.py".into(),
        dangers: vec![],
        scope: scope.map(str::to_owned),
        call: None,
        money: false,
    };
    News::Question { tab: 1, question }
}
fn talk(news: impl IntoIterator<Item = News>) -> Window {
    let mut window = window();
    window.talk().phase = Phase::Running;
    for one in news {
        window.receive(one);
    }
    window
}
fn waits(window: &mut Window) -> bool {
    window.talk().asking.is_some()
}
fn asks(deeds: &[Deed]) -> bool {
    !deeds.is_empty()
}
fn answers(deeds: &[Deed], wanted: Answer) -> bool {
    matches!(deeds, [Deed::Ask(Wish::Answer { number: 7, answer, tab: 1 })] if *answer == wanted)
}
fn settle() {
    std::thread::sleep(SETTLE);
}

// spec: TUIG-RUNTIME-R011.17.1
#[test]
fn typing_pasting_and_a_bare_enter_never_approve() {
    let mut talk = talk([question(Some(
        "edits inside /shop, until this session ends",
    ))]);
    let (_, places) = drawn(&mut talk);
    settle();
    for code in [KeyCode::Char('y'), KeyCode::Char('s'), KeyCode::Enter] {
        assert!(!asks(&press(&mut talk, code)));
    }
    assert_eq!(
        talk.talk().queued,
        ["ys"],
        "it is a message for the next turn"
    );
    event(&mut talk, &places, Event::Paste("y\n".into()));
    press(&mut talk, KeyCode::Tab);
    assert!(talk.talk().asking.as_ref().unwrap().chosen.is_none());
    assert!(!asks(&press(&mut talk, KeyCode::Enter)));
    assert!(waits(&mut talk));
    // The first choice that the arrows reach is No.
    press(&mut talk, KeyCode::Right);
    assert!(answers(&press(&mut talk, KeyCode::Enter), Answer::No));
    assert!(!waits(&mut talk));
}

// spec: TUIG-RUNTIME-R011.17.1
#[test]
fn an_answer_counts_only_for_a_question_that_was_seen() {
    let mut talk = talk([question(None)]);
    talk.talk().at_question = true;
    let (text, places) = drawn(&mut talk);
    assert!(!asks(&press(&mut talk, KeyCode::Char('y'))));
    let later = Instant::now() + Duration::from_secs(1);
    let unoffered = talk.talk().answer(Answer::Session, later);
    assert_eq!(unoffered, None, "it is not offered");
    assert!(!text.contains("in this session"), "{text}");
    settle();
    let (area, answer) = places.answers[1];
    assert_eq!(answer, Answer::Once);
    assert!(answers(&click(&mut talk, &places, area), Answer::Once));
}

// spec: TUIG-RUNTIME-R011.17.2
#[test]
fn a_question_hides_nothing_of_the_change() {
    let scope = "edits inside /shop, until this session ends";
    let (text, _) = drawn(&mut talk([question(Some(scope))]));
    for words in [
        "Change cart.py?  +1 -1",
        "- old",
        "+ new<U+202E>",
        scope,
        "waits for your answer",
    ] {
        assert!(text.contains(words), "{words}: {text}");
    }
    assert_eq!(
        visible("a\u{1b}[2J\u{200b}\tb"),
        "a<U+001B>[2J<U+200B>    b"
    );
}

// spec: TUIG-RUNTIME-R011.17.3
#[test]
fn a_message_waits_for_the_end_of_the_turn() {
    let mut talk = talk([]);
    assert_eq!(talk.talk().say("next".into()), None);
    let ending = Ending::Finished;
    let deeds = talk.receive(News::Ended { tab: 1, ending });
    let said = matches!(&deeds[0], Deed::Ask(Wish::Say { tab: 1, text, .. }) if text == "next");
    assert!(said, "{deeds:?}");
    assert_eq!(talk.talk().phase, Phase::Running);
    // Text of the model can not move the cursor or colour the screen.
    let update = Update::Text("fine\u{1b}[31m".into());
    talk.receive(News::Update { tab: 1, update });
    let (text, _) = drawn(&mut talk);
    assert!(
        text.contains("fine[31m") && !text.contains('\u{1b}'),
        "{text}"
    );
}

// spec: TUIG-RUNTIME-R027
#[test]
fn a_program_and_its_calls_are_one_group() {
    let call = |id: &str, about: Value, status: &str| {
        let call = json!({"sessionUpdate": "tool_call", "toolCallId": id, "status": status,
            "title": id, "_meta": {"arbora": about}});
        let update = Update::parse(&call).unwrap();
        News::Update { tab: 1, update }
    };
    let page = json!({"approval": "ap-1", "page": true, "next_step": "x"});
    let mut talk = talk([
        call("program", json!({}), "in_progress"),
        call("later", json!({}), "in_progress"),
        call(
            "program__1",
            json!({"parent": "program", "state": "done"}),
            "completed",
        ),
        call(
            "program__2",
            json!({"parent": "program", "state": "refused"}),
            "failed",
        ),
        call(
            "program__3",
            json!({"parent": "program", "state": "unclear"}),
            "failed",
        ),
        call("asks", page, "pending"),
        call(
            "evil",
            json!({"approval": "../x?y", "page": true}),
            "pending",
        ),
    ]);
    let (text, places) = drawn(&mut talk);
    let row = |words: &str| {
        let at = text.lines().position(|line| line.contains(words));
        at.unwrap_or_else(|| panic!("{words}: {text}"))
    };
    let first = row("program  running");
    assert_eq!(row("\u{2514} \u{2713} program__1  done"), first + 1);
    assert_eq!(row("\u{2514} \u{2298} program__2  refused"), first + 2);
    assert_eq!(row("\u{2514} ? program__3  unclear"), first + 3);
    assert!(row("later  running") > first + 3);
    // What waits at the page of arbora carries the way to exactly this question.
    assert!(row("asks  waits for you") < row("https://arbora.example/console/approve/ap-1"));
    assert!(!text.contains("../x"), "{text}");
    assert!(!places.folds.is_empty());
}

// spec: TUIG-RUNTIME-R027
#[test]
fn a_step_of_a_later_turn_never_changes_an_earlier_one() {
    let call = |status: &str, title: &str| {
        let call = json!({"sessionUpdate": "tool_call", "toolCallId": "call-1", "status": status,
            "title": title});
        let update = Update::parse(&call).unwrap();
        News::Update { tab: 1, update }
    };
    let again = News::Update {
        tab: 1,
        update: Update::Person("again".to_owned()),
    };
    let mut talk = talk([
        call("in_progress", "run_code"),
        call("completed", "run_code"),
        again,
        call("in_progress", "second"),
        call("failed", "second"),
    ]);
    let (text, _) = drawn(&mut talk);
    assert!(text.contains("Program  done"), "{text}");
    assert_eq!(text.matches("second  failed").count(), 1, "{text}");
}

/// A scripted other side of the connection.
struct Peer {
    lines: tokio::io::Lines<BufReader<tokio::io::ReadHalf<tokio::io::DuplexStream>>>,
    sink: tokio::io::WriteHalf<tokio::io::DuplexStream>,
}
impl Peer {
    async fn get(&mut self) -> Value {
        serde_json::from_str(&self.lines.next_line().await.unwrap().unwrap()).unwrap()
    }
    async fn put(&mut self, frame: Value) {
        self.sink
            .write_all(format!("{frame}\n").as_bytes())
            .await
            .unwrap();
    }
    async fn answer(&mut self, method: &str, result: Value) -> Value {
        let asked = self.get().await;
        assert_eq!(asked["method"], method);
        self.put(json!({"jsonrpc": "2.0", "id": asked["id"], "result": result}))
            .await;
        asked
    }
    async fn note(&mut self, session: &str, update: Value) {
        let params = json!({"sessionId": session, "update": update});
        self.put(json!({"jsonrpc": "2.0", "method": "session/update", "params": params}))
            .await;
    }
}
/// The first words of a connection, and the names of the conversations that open on it.
async fn greeted(peer: &mut Peer, news: &mut mpsc::Receiver<News>, sessions: &[&str]) -> Value {
    let hello = peer
        .answer("initialize", json!({"protocolVersion": 1}))
        .await;
    assert_eq!(news.recv().await, Some(News::Connected));
    for (at, name) in sessions.iter().enumerate() {
        peer.answer("session/new", json!({"sessionId": name})).await;
        let (tab, session) = (at as u64 + 1, (*name).to_owned());
        assert_eq!(news.recv().await, Some(News::Opened { tab, session }));
    }
    hello
}
fn connected() -> (Peer, mpsc::Sender<Wish>, mpsc::Receiver<News>) {
    let (here, there) = tokio::io::duplex(64 * 1024);
    let (reader, writer) = tokio::io::split(here);
    let (wishes, wished) = mpsc::channel(16);
    let (told, news) = mpsc::channel(16);
    tokio::spawn(run(Carrier::pipe(reader, writer), wished, told));
    let (source, sink) = tokio::io::split(there);
    let lines = BufReader::new(source).lines();
    (Peer { lines, sink }, wishes, news)
}

// spec: TUIG-RUNTIME-R011.15.7
#[tokio::test]
async fn one_connection_keeps_conversations_apart_and_survives_unknown_news() {
    let (mut peer, wishes, mut news) = connected();
    for tab in [1, 2] {
        let folder = std::env::temp_dir();
        wishes.send(Wish::Open { tab, folder }).await.unwrap();
    }
    let hello = greeted(&mut peer, &mut news, &["one", "two"]).await;
    let can = &hello["params"]["clientCapabilities"];
    assert_eq!(
        (&can["terminal"], &can["_meta"]["arbora"]["fileSearch"]),
        (&json!(true), &json!(true))
    );
    peer.note(
        "one",
        json!({"sessionUpdate": "of_a_later_version", "x": 1}),
    )
    .await;
    peer.note(
        "nobody",
        json!({"sessionUpdate": "agent_message_chunk", "content": {"text": "no"}}),
    )
    .await;
    peer.note(
        "two",
        json!({"sessionUpdate": "agent_message_chunk", "content": {"text": "hi"}}),
    )
    .await;
    let update = Update::Text("hi".into());
    assert_eq!(news.recv().await, Some(News::Update { tab: 2, update }));
    // A step of a conversation that is not open here is refused.
    let params = json!({"sessionId": "nobody", "path": "x"});
    peer.put(json!({"jsonrpc": "2.0", "id": 9, "method": "fs/read_text_file", "params": params}))
        .await;
    assert_eq!(
        peer.get().await["error"]["data"]["reason"],
        "CAPABILITY_NOT_GRANTED"
    );
}

// spec: TUIG-RUNTIME-R011.15.7
#[tokio::test]
async fn a_yes_after_the_stop_does_nothing() {
    let (mut peer, wishes, mut news) = connected();
    let folder = std::env::temp_dir();
    wishes.send(Wish::Open { tab: 1, folder }).await.unwrap();
    greeted(&mut peer, &mut news, &["s"]).await;
    wishes
        .send(Wish::Say {
            tab: 1,
            text: "go".into(),
            model: None,
        })
        .await
        .unwrap();
    let turn = peer.get().await["id"].clone();
    let params = json!({"sessionId": "s", "command": "touch tuig-must-not-run"});
    peer.put(json!({"jsonrpc": "2.0", "id": 5, "method": "terminal/create", "params": params}))
        .await;
    let Some(News::Question { question, .. }) = news.recv().await else {
        panic!("no question")
    };
    wishes.send(Wish::Stop { tab: 1 }).await.unwrap();
    let (number, answer) = (question.number, Answer::Once);
    wishes
        .send(Wish::Answer {
            tab: 1,
            number,
            answer,
        })
        .await
        .unwrap();
    assert_eq!(peer.get().await["method"], "session/cancel");
    assert_eq!(
        peer.get().await["error"]["data"]["reason"],
        "APPROVAL_DENIED"
    );
    peer.put(json!({"jsonrpc": "2.0", "id": turn, "result": {"stopReason": "cancelled"}}))
        .await;
    let ending = Ending::Stopped;
    assert_eq!(news.recv().await, Some(News::Ended { tab: 1, ending }));
    assert!(!std::env::temp_dir().join("tuig-must-not-run").exists());
}

// spec: TUIG-RUNTIME-R011.17.3
#[test]
fn a_message_has_a_byte_limit_and_is_empty_after_it_is_sent() {
    let mut draft = Draft::default();
    assert!(draft.insert(&"x".repeat(MAX_BYTES)));
    assert!(!draft.insert("界"));
    assert_eq!(draft.take().len(), MAX_BYTES);
    assert_eq!(draft.text(), "");
    draft.insert("next\r\n\u{1b}turn");
    assert_eq!(draft.text(), "next\nturn");
}

// spec: TUIG-RUNTIME-R011.17.3
#[test]
fn a_long_conversation_is_bounded_and_says_so() {
    let mut talk = talk([]);
    talk.talk().say("the first words".into());
    for _ in 0..40 {
        let update = Update::Text("界".repeat(HELD_BYTES / 60));
        talk.receive(News::Update { tab: 1, update });
    }
    let update = Update::Text("the end".into());
    talk.receive(News::Update { tab: 1, update });
    let texts = talk.talk().entries.iter().map(|entry| match entry {
        Entry::Agent(text) => text.len(),
        Entry::Note { text, .. } => {
            assert!(text.contains("not held"), "{text}");
            0
        }
        other => panic!("{other:?}"),
    });
    let held = texts.sum::<usize>();
    assert!(
        held > HELD_BYTES / 2 && held < HELD_BYTES + HELD_BYTES / 8,
        "{held}"
    );
    assert!(
        matches!(talk.talk().entries.last(), Some(Entry::Agent(text)) if text.ends_with("the end"))
    );
}

// spec: TUIG-RUNTIME-R011.15.7
#[tokio::test]
async fn leaving_cancels_and_closes_even_when_nobody_reads_the_news() {
    let (mut peer, wishes, mut news) = connected();
    let folder = std::env::temp_dir();
    wishes.send(Wish::Open { tab: 1, folder }).await.unwrap();
    greeted(&mut peer, &mut news, &["s"]).await;
    wishes
        .send(Wish::Say {
            tab: 1,
            text: "go".into(),
            model: None,
        })
        .await
        .unwrap();
    let turn = peer.get().await["id"].clone();
    // More news than the queue holds, and nobody takes them.
    for _ in 0..40 {
        peer.note(
            "s",
            json!({"sessionUpdate": "agent_message_chunk", "content": {"text": "x"}}),
        )
        .await;
    }
    drop((wishes, news));
    assert_eq!(peer.get().await["method"], "session/cancel");
    let close = peer.get().await;
    assert_eq!(close["method"], "session/close");
    peer.put(json!({"jsonrpc": "2.0", "id": turn, "result": {"stopReason": "cancelled"}}))
        .await;
    peer.put(json!({"jsonrpc": "2.0", "id": close["id"], "result": {}}))
        .await;
    assert_eq!(
        peer.lines.next_line().await.unwrap(),
        None,
        "the connection is closed"
    );
}

// spec: TUIG-RUNTIME-R011.15.7
#[tokio::test]
async fn a_stop_is_sent_at_once_while_the_queue_of_news_is_full() {
    let (mut peer, wishes, mut news) = connected();
    let folder = std::env::temp_dir();
    wishes.send(Wish::Open { tab: 1, folder }).await.unwrap();
    greeted(&mut peer, &mut news, &["s"]).await;
    let text = "go".into();
    wishes
        .send(Wish::Say {
            tab: 1,
            text,
            model: None,
        })
        .await
        .unwrap();
    let turn = peer.get().await["id"].clone();
    let word =
        json!({"sessionUpdate": "agent_message_chunk", "content": {"type": "text", "text": "x"}});
    for _ in 0..40 {
        peer.note("s", word.clone()).await;
    }
    while news.len() < news.max_capacity() {
        tokio::task::yield_now().await;
    }
    wishes.send(Wish::Stop { tab: 1 }).await.unwrap();
    let stop = timeout(Duration::from_secs(5), peer.get()).await;
    assert_eq!(stop.expect("the stop waits")["method"], "session/cancel");
    peer.put(json!({"jsonrpc": "2.0", "id": turn, "result": {"stopReason": "cancelled"}}))
        .await;
    // Nothing that was said is lost, and the end comes after it.
    let mut words = 0;
    while let Some(News::Update { .. }) = news.recv().await {
        words += 1;
    }
    assert_eq!(words, 40);
}

// spec: TUIG-RUNTIME-R011.15.7
#[tokio::test]
async fn an_answer_to_nothing_ends_the_connection_and_sends_nothing_again() {
    let (mut peer, wishes, mut news) = connected();
    let folder = std::env::temp_dir();
    wishes.send(Wish::Open { tab: 1, folder }).await.unwrap();
    greeted(&mut peer, &mut news, &["s"]).await;
    wishes
        .send(Wish::Say {
            tab: 1,
            text: "go".into(),
            model: None,
        })
        .await
        .unwrap();
    assert_eq!(peer.get().await["method"], "session/prompt");
    peer.put(json!({"jsonrpc": "2.0", "id": 999, "result": {"stopReason": "end_turn"}}))
        .await;
    let why = "Arbora answered a request that was not made";
    assert_eq!(news.recv().await, Some(News::Lost(why.to_owned())));
    let mut talk = talk([News::Lost(why.to_owned())]);
    let again = talk.talk().say("again".into());
    assert_eq!((talk.lost.clone(), again), (Some(why.to_owned()), None));
    assert_eq!(peer.get().await["method"], "session/cancel");
    assert_eq!(peer.get().await["method"], "session/close");
}
