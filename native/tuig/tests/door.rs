//! TUIG-RUNTIME-R029 and R030: work through a running arbora, also when the way to it breaks.
#![cfg(unix)]
#[path = "support/arbora.rs"]
mod support;
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use support::Arbora;
use tokio::sync::mpsc;
use tokio::time::timeout;
use tuig_native::door::access::{Access, address, client};
use tuig_native::door::carrier::Carrier;
use tuig_native::door::client::{Ending, News, Wish, run};
use tuig_native::door::updates::Update;
use tuig_native::folder::question::Answer;
use tuig_native::sign_in::Keeper;

struct Person {
    wishes: mpsc::Sender<Wish>,
    news: mpsc::Receiver<News>,
    folder: PathBuf,
}

impl Person {
    async fn next(&mut self) -> News {
        let news = timeout(Duration::from_secs(20), self.news.recv()).await;
        news.expect("no news").expect("the connection task ended")
    }

    async fn wish(&self, wish: Wish) {
        self.wishes.send(wish).await.unwrap();
    }

    async fn open(&mut self, arbora: &Arbora, session: &str) {
        let (tab, folder) = (1, self.folder.clone());
        self.wish(Wish::Open { tab, folder }).await;
        arbora.answer("initialize", json!({})).await;
        assert_eq!(self.next().await, News::Connected);
        let asked = arbora
            .answer("session/new", json!({"sessionId": session}))
            .await;
        let about = &asked["params"]["_meta"]["arbora"];
        assert_eq!(about["folder"], "client");
        // The place says which folder of which machine it is, and names neither.
        let place = about["place"].as_str().unwrap();
        assert!(place.len() <= 128 && !place.contains(self.folder.to_str().unwrap()));
        assert!(matches!(self.next().await, News::Opened { tab: 1, .. }));
    }
}

fn person(arbora: &Arbora, keeper: Keeper) -> Person {
    let base = address(&arbora.url).unwrap();
    let http = client(&base, None).unwrap();
    let access = Arc::new(Access::new(base, http, keeper));
    let (wishes, wished) = mpsc::channel(16);
    let (told, news) = mpsc::channel(64);
    tokio::spawn(run(Carrier::Http(access), wished, told));
    let name = format!(
        "tuig-door-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    );
    let folder = std::env::temp_dir().join(name.replace(['(', ')'], ""));
    std::fs::create_dir_all(&folder).unwrap();
    let folder = folder.canonicalize().unwrap();
    Person {
        wishes,
        news,
        folder,
    }
}

fn words(text: &str) -> Value {
    json!({"sessionUpdate": "agent_message_chunk", "content": {"type": "text", "text": text}})
}

fn write_request(id: u64, session: &str) -> Value {
    let params = json!({"sessionId": session, "path": "made.txt", "content": "x",
        "_meta": {"arbora": {"base": null}}});
    json!({"jsonrpc": "2.0", "id": id, "method": "fs/write_text_file", "params": params})
}

// spec: TUIG-RUNTIME-R029
#[tokio::test]
async fn a_broken_connection_goes_on_without_a_second_effect() {
    let arbora = Arbora::start().await;
    let mut person = person(&arbora, Keeper::Given("token-1".to_owned()));
    person.open(&arbora, "s").await;
    let (text, model) = ("go".to_owned(), Some("fast".to_owned()));
    person
        .wish(Wish::Say {
            tab: 1,
            text,
            model,
        })
        .await;
    let turn = arbora.frame().await;
    assert_eq!(turn["method"], "session/prompt");
    assert_eq!(turn["params"]["_meta"]["arbora"]["model"], "fast");
    arbora.note("s", words("before"));
    let update = Update::Text("before".to_owned());
    assert_eq!(person.next().await, News::Update { tab: 1, update });
    arbora.say(write_request(5, "s"));
    let News::Question { question, .. } = person.next().await else {
        panic!("no question")
    };

    arbora.cut();
    // The question belonged to the connection. A late yes to it must do nothing.
    assert_eq!(person.next().await, News::QuestionGone { tab: 1 });
    assert!(matches!(person.next().await, News::Away(_)));
    let (number, answer) = (question.number, Answer::Once);
    person
        .wish(Wish::Answer {
            tab: 1,
            number,
            answer,
        })
        .await;

    arbora.answer("initialize", json!({})).await;
    assert_eq!(person.next().await, News::Connected);
    assert_eq!(person.next().await, News::Reloading { tab: 1 });
    // Arbora still holds it for the old connection, so it is asked for once more.
    let held = json!({"reason": "session_open_elsewhere"});
    let load = arbora.refuse("session/load", held).await;
    assert_eq!(load["params"]["sessionId"], "s");
    assert_eq!(load["params"]["_meta"]["arbora"]["take"], false);
    assert_eq!(person.next().await, News::Reloading { tab: 1 });
    let load = arbora.frame().await;
    assert_eq!(load["method"], "session/load");
    arbora.note("s", words("earlier"));
    let about = json!({"running": true, "leftOut": 2,
        "effects": [{"kind": "write", "digest": "d", "state": "unknown"}]});
    arbora.say(json!({"jsonrpc": "2.0", "id": load["id"], "result": {"_meta": {"arbora": about}}}));
    let update = Update::Text("earlier".to_owned());
    assert_eq!(person.next().await, News::Update { tab: 1, update });
    let News::Loaded { loaded, .. } = person.next().await else {
        panic!("not loaded")
    };
    assert_eq!((loaded.running, loaded.left_out), (true, 2));
    assert_eq!(loaded.unknown, ["write"]);

    // The turn goes on and ends here. The message went out once, and the file was not made.
    let ended = json!({"sessionId": "s", "stopReason": "end_turn"});
    arbora.say(json!({"jsonrpc": "2.0", "method": "_session/turn_ended", "params": ended}));
    let ending = Ending::Finished;
    assert_eq!(person.next().await, News::Ended { tab: 1, ending });
    let sent = arbora.asked("POST", "/api/acp/connections/");
    let prompts = sent
        .iter()
        .filter(|one| one.body.contains("session/prompt"));
    assert_eq!(prompts.count(), 1);
    assert!(!person.folder.join("made.txt").exists());
    assert!(
        sent.iter()
            .all(|one| one.bearer.as_deref() == Some("token-1"))
    );

    // Leaving says goodbye, so that nothing runs on for nobody.
    drop(person.wishes);
    arbora.answer("session/close", json!({})).await;
    while person.news.recv().await.is_some() {}
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(arbora.asked("DELETE", "/api/acp/connections/c2").len(), 1);
}

// spec: TUIG-RUNTIME-R029
#[tokio::test]
async fn a_refusal_names_its_reason_and_its_setting() {
    for (status, body, words) in [
        (
            401,
            json!({"error": "authentication_required"}),
            "tuig --sign-in",
        ),
        (
            403,
            json!({"error": "scope_required"}),
            "may not start its own work",
        ),
        (
            404,
            json!({"error": "x"}),
            "does not serve work in a folder",
        ),
        (400, json!({"error": "host rejected"}), "MCP_ALLOWED_HOSTS"),
        (
            503,
            json!({"error": "coding_door_not_composed"}),
            "does not serve work",
        ),
    ] {
        let arbora = Arbora::start().await;
        arbora.with(|state| state.refusals.push_back((status, body)));
        let mut person = person(&arbora, Keeper::Nobody);
        let News::Lost(why) = person.next().await else {
            panic!("{status} is not the end")
        };
        assert!(why.contains(words), "{why}");
        assert_eq!(arbora.asked("POST", "/").len(), 1, "it is not tried again");
    }
    // Too many windows is no end: the setting is named, and the connection is made later.
    let arbora = Arbora::start().await;
    let full = json!({"error": "connection_limit", "setting": "ACP_CONNECTIONS"});
    arbora.with(|state| state.refusals.push_back((429, full)));
    let mut person = person(&arbora, Keeper::Nobody);
    let News::Away(why) = person.next().await else {
        panic!("not away")
    };
    assert!(why.contains("ACP_CONNECTIONS"), "{why}");
    arbora.answer("initialize", json!({})).await;
    assert_eq!(person.next().await, News::Connected);
    // A word about the person is final, and one about the connection is not.
    let params = json!({"reason": "ACCOUNT_DISABLED", "message": "This account is closed."});
    arbora.say(json!({"jsonrpc": "2.0", "method": "_connection/ended", "params": params}));
    assert_eq!(
        person.next().await,
        News::Lost("This account is closed".to_owned())
    );
}

// spec: TUIG-RUNTIME-R029
#[tokio::test]
async fn an_arbora_that_is_not_there_is_named_and_asked_again() {
    let mut arbora = Arbora::start().await;
    arbora.url = "http://127.0.0.1:9".to_owned();
    let mut person = person(&arbora, Keeper::Nobody);
    let News::Away(why) = person.next().await else {
        panic!("not away")
    };
    assert_eq!(why, "No Arbora answers at http://127.0.0.1:9");
    assert!(matches!(person.next().await, News::Away(_)));
    assert_eq!(
        address("http://arbora.example/"),
        Err("Remote Arbora requires TLS")
    );
    assert!(address("https://user:word@arbora.example/").is_err());
}

// spec: TUIG-RUNTIME-R030.1
#[tokio::test]
async fn a_conversation_is_listed_loaded_taken_over_and_deleted() {
    let arbora = Arbora::start().await;
    let mut person = person(&arbora, Keeper::Nobody);
    person.open(&arbora, "new").await;
    person.wish(Wish::List { folder: None }).await;
    let one = json!({"sessionId": "old", "cwd": person.folder, "title": "Fix the cart",
        "updatedAt": "2026-12-27T08:00:00Z"});
    let list = json!({"sessions": [one, {"cwd": "/without/a/name"}, 7]});
    arbora.answer("session/list", list).await;
    let News::Listed(Ok(listed)) = person.next().await else {
        panic!("no list")
    };
    assert_eq!(listed.len(), 1);
    assert_eq!(
        (listed[0].session.as_str(), listed[0].title.as_str()),
        ("old", "Fix the cart")
    );

    let load = |take| Wish::Load {
        tab: 2,
        folder: person.folder.clone(),
        session: "old".to_owned(),
        take,
    };
    // Another window has it: this one is told so, and takes it only on the person's word.
    person.wish(load(false)).await;
    let (first, second) = (load(false), load(true));
    drop(first);
    let held = json!({"reason": "session_open_elsewhere"});
    arbora.refuse("session/load", held).await;
    assert_eq!(person.next().await, News::Reloading { tab: 2 });
    let News::Refused { tab: 2, refusal } = person.next().await else {
        panic!("not refused")
    };
    assert_eq!(refusal.reason.as_deref(), Some("session_open_elsewhere"));
    person.wish(second).await;
    let asked = arbora.answer("session/load", json!({})).await;
    assert_eq!(asked["params"]["_meta"]["arbora"]["take"], true);
    assert_eq!(person.next().await, News::Reloading { tab: 2 });
    assert!(matches!(person.next().await, News::Loaded { tab: 2, .. }));

    let session = "older".to_owned();
    person
        .wish(Wish::Delete {
            session: session.clone(),
        })
        .await;
    arbora.answer("_session/delete", json!({})).await;
    let refused = None;
    assert_eq!(person.next().await, News::Deleted { session, refused });
}

// spec: TUIG-RUNTIME-R038.1
#[tokio::test]
async fn a_model_that_is_gone_is_refused_with_the_ones_that_are_there() {
    let arbora = Arbora::start().await;
    let mut person = person(&arbora, Keeper::Nobody);
    person.open(&arbora, "s").await;
    let (text, model) = ("go".to_owned(), Some("gone".to_owned()));
    person
        .wish(Wish::Say {
            tab: 1,
            text,
            model,
        })
        .await;
    let data = json!({"reason": "model_not_available", "allowed": ["fast", "deep"]});
    arbora.refuse("session/prompt", data).await;
    let News::Ended {
        ending: Ending::Failed(refusal),
        ..
    } = person.next().await
    else {
        panic!("not refused")
    };
    assert_eq!(refusal.allowed, ["fast", "deep"]);
}
