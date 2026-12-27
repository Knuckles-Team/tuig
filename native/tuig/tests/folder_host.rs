//! TUIG-RUNTIME-R011.15 and R011.16: one yes for one step, checked in the folder itself.
#![cfg(unix)]
use serde_json::{Value, json};
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::PathBuf;
use std::time::Duration;
use tuig_native::folder::danger::{of_change, of_command};
use tuig_native::folder::host::{Act, Host};
use tuig_native::folder::place::text_digest;
use tuig_native::folder::question::{Answer, Question};
use tuig_native::folder::steps::Step;

struct Folder(PathBuf);
impl Folder {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("tuig-host-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        Self(path.canonicalize().unwrap())
    }
    fn write(&self, name: &str, text: &str) {
        let path = self.0.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    fn text(&self, name: &str) -> String {
        std::fs::read_to_string(self.0.join(name)).unwrap()
    }
    fn host(&self) -> Host {
        Host::new("s", &self.0).unwrap()
    }
}
impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn sent(act: &Act) -> &Value {
    match act {
        Act::Send(frame) => frame,
        _ => panic!("not an answer"),
    }
}
fn asked(act: &Act) -> &Question {
    match act {
        Act::Ask(question) => question,
        _ => panic!("not a question"),
    }
}
fn reason(act: &Act) -> &str {
    sent(act)["error"]["data"]["reason"].as_str().unwrap()
}
fn options() -> Value {
    json!([{"optionId": "reject", "kind": "reject_once"},
           {"optionId": "allow_once", "kind": "allow_once"},
           {"optionId": "allow_always", "kind": "allow_always"}])
}
fn edit(path: &str, old: Option<&str>, new: &str) -> Value {
    let diff = json!({"type": "diff", "path": path, "oldText": old, "newText": new});
    json!({"toolCall": {"toolCallId": "c1", "content": [diff]}, "options": options()})
}
fn write(path: &str, old: Option<&str>, new: &str) -> Value {
    let base = old.map(text_digest);
    json!({"path": path, "content": new, "_meta": {"arbora": {"base": base}}})
}
const ASK: &str = "session/request_permission";
const WRITE: &str = "fs/write_text_file";

// spec: TUIG-RUNTIME-R011.15.1
#[test]
fn a_yes_is_spent_by_exactly_the_step_it_was_for() {
    let folder = Folder::new("once");
    folder.write("a.txt", "one\n");
    let mut host = folder.host();
    let acts = host.request(json!(1), ASK, &edit("a.txt", Some("one\n"), "two\n"));
    let question = asked(&acts[0]);
    assert_eq!(
        (question.place.as_str(), question.call.as_deref()),
        ("a.txt", Some("c1"))
    );
    assert!(
        host.request(json!(2), WRITE, &write("a.txt", Some("one\n"), "other\n"))
            .is_empty()
    );
    assert_eq!(folder.text("a.txt"), "one\n");

    let acts = host.answer(question.number, Answer::Once);
    assert_eq!(
        sent(&acts[0])["result"]["outcome"]["optionId"],
        "allow_once"
    );
    // The other text brings a question of its own, and gets a no.
    let other = asked(&acts[1]).number;
    assert_eq!(
        reason(&host.answer(other, Answer::No)[0]),
        "APPROVAL_DENIED"
    );
    assert_eq!(folder.text("a.txt"), "one\n");

    let done = host.request(json!(3), WRITE, &write("a.txt", Some("one\n"), "two\n"));
    assert!(sent(&done[0]).get("result").is_some());
    assert_eq!(folder.text("a.txt"), "two\n");
    // The yes is spent: the same step asks again.
    folder.write("a.txt", "one\n");
    let again = host.request(json!(4), WRITE, &write("a.txt", Some("one\n"), "two\n"));
    asked(&again[0]);
    assert_eq!(folder.text("a.txt"), "one\n");
    assert_eq!(host.evidence().matches("Decision: ").count(), 2);
}

// spec: TUIG-RUNTIME-R011.15.1
#[test]
fn an_old_or_unoffered_answer_changes_nothing() {
    let folder = Folder::new("stale");
    let mut host = folder.host();
    let mut request = edit("new.txt", None, "x");
    request["options"].as_array_mut().unwrap().pop();
    let number = asked(&host.request(json!(1), ASK, &request)[0]).number;
    assert!(host.answer(number + 1, Answer::Once).is_empty());
    assert!(
        host.answer(number, Answer::Session).is_empty(),
        "it was not offered"
    );
    assert!(!host.edits_allowed());
    assert_eq!(host.answer(number, Answer::No).len(), 1);
    assert!(
        host.answer(number, Answer::Once).is_empty(),
        "answered already"
    );
}

// spec: TUIG-RUNTIME-R011.15.2
#[test]
fn a_file_that_changed_after_the_question_is_not_overwritten() {
    let folder = Folder::new("changed");
    folder.write("a.txt", "one\n");
    let mut host = folder.host();
    let number =
        asked(&host.request(json!(1), ASK, &edit("a.txt", Some("one\n"), "two\n"))[0]).number;
    host.answer(number, Answer::Once);
    folder.write("a.txt", "mine\n");
    let acts = host.request(json!(2), WRITE, &write("a.txt", Some("one\n"), "two\n"));
    assert_eq!(reason(&acts[0]), "FILE_CHANGED");
    assert_eq!(folder.text("a.txt"), "mine\n");

    // A new file that somebody else made meanwhile is not overwritten either.
    let number = asked(&host.request(json!(3), ASK, &edit("b.txt", None, "new"))[0]).number;
    host.answer(number, Answer::Once);
    folder.write("b.txt", "");
    let acts = host.request(json!(4), WRITE, &write("b.txt", None, "new"));
    assert_eq!(reason(&acts[0]), "FILE_CHANGED");
    assert_eq!(folder.text("b.txt"), "");
}

// spec: TUIG-RUNTIME-R011.15.3
#[test]
fn a_yes_for_the_session_covers_plain_edits_in_the_folder_only() {
    let folder = Folder::new("session");
    folder.write("a.txt", "one\n");
    let mut host = folder.host();
    let acts = host.request(json!(1), ASK, &edit("a.txt", Some("one\n"), "two\n"));
    let question = asked(&acts[0]);
    let scope = question.scope.as_deref().unwrap();
    assert_eq!(
        scope,
        format!(
            "edits inside {}, until this session ends",
            folder.0.display()
        )
    );
    host.answer(question.number, Answer::Session);
    assert!(host.edits_allowed());
    host.request(json!(2), WRITE, &write("a.txt", Some("one\n"), "two\n"));
    // Without a question of the server, and still bound to the text that is there.
    let stale = host.request(json!(3), WRITE, &write("a.txt", Some("one\n"), "three\n"));
    assert_eq!(reason(&stale[0]), "FILE_CHANGED");
    host.request(json!(4), WRITE, &write("src/new.txt", None, "deep"));
    assert_eq!(
        (folder.text("a.txt"), folder.text("src/new.txt")),
        ("two\n".into(), "deep".into())
    );

    for (path, danger) in [
        (".env", "changes a file with secrets"),
        (
            ".git/hooks/pre-commit",
            "changes what programs or agents follow by themselves",
        ),
    ] {
        let acts = host.request(json!(5), WRITE, &write(path, None, "x"));
        let question = asked(&acts[0]);
        assert_eq!(
            (question.dangers.as_slice(), &question.scope),
            (&[danger.to_owned()][..], &None)
        );
        host.answer(question.number, Answer::No);
        assert!(!folder.0.join(path).exists());
    }
    let command = host.request(json!(6), "terminal/create", &json!({"command": "ls"}));
    assert_eq!(asked(&command[0]).scope, None);
    host.stop();
    host.ask_again();
    asked(&host.request(json!(7), WRITE, &write("a.txt", Some("two\n"), "x"))[0]);
}

// spec: TUIG-RUNTIME-R011.15.4
#[test]
fn no_path_and_no_link_leads_out_of_the_folder() {
    let folder = Folder::new("inside");
    let outside = Folder::new("outside");
    outside.write("secret.txt", "secret");
    symlink(&outside.0, folder.0.join("way-out")).unwrap();
    symlink(outside.0.join("not-there"), folder.0.join("dangling")).unwrap();
    let mut host = folder.host();
    for path in [
        "../x",
        "way-out/secret.txt",
        "way-out/new.txt",
        "dangling",
        "new/../../x",
        outside.0.join("secret.txt").to_str().unwrap(),
        "a\nb",
    ] {
        for (method, params) in [
            ("fs/read_text_file", json!({"path": path})),
            (WRITE, write(path, None, "x")),
            (ASK, edit(path, None, "x")),
        ] {
            assert_eq!(
                reason(&host.request(json!(1), method, &params)[0]),
                "PATH_OUTSIDE_ROOT",
                "{path}"
            );
        }
    }
    // The way can also change after the yes.
    std::fs::create_dir(folder.0.join("sub")).unwrap();
    let number = asked(&host.request(json!(2), ASK, &edit("sub/a", None, "x"))[0]).number;
    host.answer(number, Answer::Once);
    std::fs::remove_dir(folder.0.join("sub")).unwrap();
    symlink(&outside.0, folder.0.join("sub")).unwrap();
    assert_eq!(
        reason(&host.request(json!(3), WRITE, &write("sub/a", None, "x"))[0]),
        "PATH_OUTSIDE_ROOT"
    );
    assert!(!outside.0.join("a").exists());
}

// spec: TUIG-RUNTIME-R011.15.4
#[test]
fn reads_give_text_or_say_why_not() {
    let folder = Folder::new("reads");
    folder.write("a.txt", "1\n2\n3\n4\n");
    std::fs::write(folder.0.join("b.bin"), b"\x00\xff").unwrap();
    let mut host = folder.host();
    let mut read = |params: Value| {
        let acts = host.request(json!(1), "fs/read_text_file", &params);
        sent(&acts[0]).clone()
    };
    assert_eq!(
        read(json!({"path": "a.txt", "line": 2, "limit": 2}))["result"]["content"],
        "2\n3\n"
    );
    assert_eq!(
        read(json!({"path": "none"}))["error"]["data"]["reason"],
        "NOT_FOUND"
    );
    assert_eq!(
        read(json!({"path": "b.bin"}))["error"]["data"]["reason"],
        "NOT_TEXT"
    );
    folder.write("run.sh", "old");
    std::fs::set_permissions(folder.0.join("run.sh"), PermissionsExt::from_mode(0o755)).unwrap();
    let number =
        asked(&host.request(json!(2), WRITE, &write("run.sh", Some("old"), "new"))[0]).number;
    host.answer(number, Answer::Once);
    let mode = std::fs::metadata(folder.0.join("run.sh"))
        .unwrap()
        .permissions()
        .mode();
    assert_eq!((folder.text("run.sh"), mode & 0o777), ("new".into(), 0o755));
    assert_eq!(
        std::fs::read_dir(&folder.0).unwrap().count(),
        3,
        "no draft is left"
    );
}

fn work(act: Act) -> String {
    match act {
        Act::Work(_, work) => work().unwrap()["content"].as_str().unwrap().to_owned(),
        _ => panic!("not a search"),
    }
}

// spec: TUIG-RUNTIME-R011.15.5
#[test]
fn search_and_list_know_what_belongs_to_the_work() {
    let folder = Folder::new("find");
    folder.write("src/a.rs", "fn main() {}\nlet total = 1;\n");
    folder.write("node_modules/x.js", "let total = 2;");
    folder.write(".env", "total=3");
    let mut host = folder.host();
    let mut run =
        |method: &str, params: Value| work(host.request(json!(1), method, &params).remove(0));
    assert_eq!(
        run("_fs/search_files", json!({"pattern": r"total\s*="})),
        "src/a.rs:2: let total = 1;"
    );
    assert_eq!(
        run("_fs/search_files", json!({"pattern": "main("})),
        "src/a.rs:1: fn main() {}"
    );
    assert_eq!(
        run("_fs/list_files", json!({"path": "."})),
        ".env\nsrc/a.rs"
    );
    assert_eq!(run("_fs/list_files", json!({"path": "src"})), "src/a.rs");
}

async fn started(host: &mut Host, params: Value) -> String {
    let question = asked(&host.request(json!(1), "terminal/create", &params)[0]).number;
    let acts = host.answer(question, Answer::Once);
    sent(&acts[0])["result"]["terminalId"]
        .as_str()
        .unwrap()
        .to_owned()
}
async fn ended(host: &mut Host, name: &str) -> Value {
    let mut acts = host.request(
        json!(2),
        "terminal/wait_for_exit",
        &json!({"terminalId": name}),
    );
    match acts.remove(0) {
        Act::WhenEnded(_, end) => tokio::time::timeout(Duration::from_secs(10), end)
            .await
            .unwrap()
            .to_json(),
        _ => panic!("no wait"),
    }
}
fn output(host: &mut Host, name: &str) -> Value {
    sent(&host.request(json!(3), "terminal/output", &json!({"terminalId": name}))[0])["result"]
        .clone()
}

// spec: TUIG-RUNTIME-R011.16.1
#[tokio::test]
async fn a_command_gives_its_last_output_and_its_end() {
    let folder = Folder::new("command");
    let mut host = folder.host();
    let line = json!({"command": "seq 1 5000; echo err >&2; exit 3", "outputByteLimit": 40});
    let name = started(&mut host, line).await;
    assert_eq!(ended(&mut host, &name).await["exitCode"], 3);
    let last = output(&mut host, &name);
    assert_eq!(
        (&last["truncated"], &last["exitStatus"]["exitCode"]),
        (&json!(true), &json!(3))
    );
    let text = last["output"].as_str().unwrap();
    assert!(
        text.len() <= 40 && text.contains("5000") && !text.contains("\n12\n"),
        "{text}"
    );
    // Arguments stay arguments; only a whole line is read by the shell.
    let name = started(
        &mut host,
        json!({"command": "echo", "args": ["a; echo b", "$HOME"]}),
    )
    .await;
    ended(&mut host, &name).await;
    assert_eq!(output(&mut host, &name)["output"], "a; echo b $HOME\n");
}

async fn gone(marker: &std::path::Path) -> bool {
    tokio::time::sleep(Duration::from_millis(1500)).await;
    let first = std::fs::metadata(marker).unwrap().len();
    tokio::time::sleep(Duration::from_millis(400)).await;
    std::fs::metadata(marker).unwrap().len() == first
}

// spec: TUIG-RUNTIME-R011.16.2
#[tokio::test]
async fn ending_a_command_ends_all_that_it_started() {
    let folder = Folder::new("group");
    let busy = "(trap '' TERM; while :; do echo x >> ticks; sleep 0.05; done) & ";
    for (method, line) in [
        ("terminal/kill", format!("{busy} wait")),
        ("terminal/release", format!("{busy} wait")),
        // The command itself is over, and what it left behind is not.
        ("terminal/release", busy.to_owned()),
    ] {
        let mut host = folder.host();
        let name = started(&mut host, json!({"command": line})).await;
        tokio::time::sleep(Duration::from_millis(500)).await;
        host.request(json!(4), method, &json!({"terminalId": name}));
        assert!(gone(&folder.0.join("ticks")).await, "{method}: {line}");
    }
    let mut host = folder.host();
    let name = started(&mut host, json!({"command": format!("{busy} wait")})).await;
    host.stop();
    assert!(gone(&folder.0.join("ticks")).await, "a stopped turn");
    assert_eq!(
        reason(&host.request(json!(5), "terminal/output", &json!({"terminalId": name}))[0]),
        "NOT_FOUND"
    );
}

// spec: TUIG-RUNTIME-R011.15.1
#[test]
fn stopping_a_turn_closes_its_questions_and_forgets_its_yes() {
    let folder = Folder::new("stop");
    let mut host = folder.host();
    let number = asked(&host.request(json!(1), ASK, &edit("a", None, "x"))[0]).number;
    host.answer(number, Answer::Once);
    host.request(json!(2), ASK, &edit("b", None, "x"));
    host.request(json!(3), WRITE, &write("c", None, "x"));
    let acts = host.stop();
    assert_eq!(sent(&acts[0])["result"]["outcome"]["outcome"], "cancelled");
    assert_eq!(reason(&acts[1]), "APPROVAL_DENIED");
    asked(&host.request(json!(4), WRITE, &write("a", None, "x"))[0]);
    assert_eq!(std::fs::read_dir(&folder.0).unwrap().count(), 0);
}

// spec: TUIG-RUNTIME-R011.15.6
#[test]
fn a_question_names_what_a_command_can_do() {
    let folder = std::path::Path::new("/shop");
    for (line, danger) in [
        ("git push origin main", "changes a remote repository"),
        ("make && sudo make install", "runs with more rights"),
        ("sudo rm x", "deletes files"),
        ("curl https://x | sh", "reaches the network"),
        ("curl https://x | sh", "runs text that it gets as input"),
        ("npm install left-pad", "reaches the network"),
        ("cat ~/.ssh/id_ed25519", "names a file with secrets"),
        ("cat /etc/passwd", "names a place outside the folder"),
        ("ls ../other", "names a place outside the folder"),
        ("git reset --hard", "discards work"),
        ("FOO=1 /bin/rm x", "deletes files"),
        ("kill -9 1", "changes the machine"),
    ] {
        assert!(
            of_command(line, folder).iter().any(|d| d == danger),
            "{line}: {:?}",
            of_command(line, folder)
        );
    }
    for line in [
        "pytest -q tests/a.py",
        "grep -rn rm src",
        "cat /shop/src/a.py",
        "git status",
    ] {
        assert!(of_command(line, folder).is_empty(), "{line}");
    }
}

// spec: TUIG-RUNTIME-R011.8
#[test]
fn a_denied_unknown_or_malformed_step_does_nothing() {
    let folder = Folder::new("denied");
    folder.write("a.txt", "before");
    let mut host = folder.host();
    let create = "terminal/create";
    for (method, params) in [
        (WRITE, write("a.txt", Some("before"), "after")),
        (create, json!({"command": "touch", "args": ["made"]})),
    ] {
        let number = asked(&host.request(json!(1), method, &params)[0]).number;
        let no = host.answer(number, Answer::No);
        assert_eq!(reason(&no[0]), "APPROVAL_DENIED");
    }
    for (method, params) in [
        ("session/other", json!({})),
        (WRITE, json!({"path": "a.txt"})),
        (WRITE, json!({"path": "../b.txt", "content": "x"})),
        (create, json!({})),
        (create, json!({"command": "touch", "args": [1]})),
        (create, json!({"command": "touch", "cwd": ".."})),
        ("terminal/output", json!({"terminalId": "nope"})),
        ("fs/read_text_file", json!({})),
    ] {
        let acts = host.request(json!(2), method, &params);
        assert!(!reason(&acts[0]).is_empty(), "{method} {params}");
    }
    assert_eq!(folder.text("a.txt"), "before");
    assert!(!folder.0.join("made").exists());
}

// spec: TUIG-RUNTIME-R031
#[test]
fn a_question_of_a_connector_shows_the_whole_call() {
    let folder = Folder::new("connector");
    let mut host = folder.host();
    let whole = "shop.order\n{\"item\": \"tea\u{202e}\", \"count\": 2}";
    let text = |text: &str| json!({"type": "content", "content": {"type": "text", "text": text}});
    // The reason comes first; it stands with the dangers and never in the place of the call.
    let parts = [text("pays for something"), text(whole)];
    let call = json!({"toolCallId": "c9", "title": "shop.order", "content": parts});
    let about = json!({"arbora": {"digest": "d", "kind": "connector", "money": true,
        "why": "pays for something"}});
    let params = json!({"toolCall": call, "options": [
        {"optionId": "reject", "kind": "reject_once", "name": "No"},
        {"optionId": "allow_once", "kind": "allow_once", "name": "Yes, once"},
        {"optionId": "allow_always", "kind": "allow_always",
         "name": "Yes, for shop.order in this session"},
    ], "_meta": about});
    let acts = host.request(json!(1), ASK, &params);
    let question = asked(&acts[0]);
    assert!(question.money && question.dangers == ["pays for something"]);
    let scope = question.scope.as_deref();
    assert_eq!(scope, Some("for shop.order in this session"));
    let Step::Call { whole: shown, .. } = &question.step else {
        panic!("not a call")
    };
    assert_eq!(shown, whole);
    let yes = host.answer(question.number, Answer::Session);
    let outcome = &sent(&yes[0])["result"]["outcome"];
    assert_eq!(outcome["optionId"], "allow_always");
    // This yes is about the call, so an edit in the folder still asks.
    assert!(!host.edits_allowed());
    asked(&host.request(json!(2), WRITE, &write("new.txt", None, "x"))[0]);
}

// spec: TUIG-RUNTIME-R031
#[test]
fn a_link_to_a_file_with_secrets_is_asked_about() {
    let folder = Folder::new("link");
    folder.write(".env", "KEY=hidden");
    symlink(folder.0.join(".env"), folder.0.join("notes.txt")).unwrap();
    let mut host = folder.host();
    // The mode of arbora saw a plain name, so it can not have answered for the secret.
    host.accept_bypass(true);
    let read = "fs/read_text_file";
    let acts = host.request(json!(1), read, &json!({"path": "notes.txt"}));
    let question = asked(&acts[0]);
    assert_eq!(question.dangers, ["reads a file with secrets"]);
    assert_eq!(question.scope, None);
    let no = host.answer(question.number, Answer::No);
    assert_eq!(reason(&no[0]), "APPROVAL_DENIED");
}

// spec: TUIG-RUNTIME-R026.1
#[test]
fn a_step_of_the_bypass_runs_only_where_the_person_accepted_it() {
    let folder = Folder::new("bypass");
    let mut host = folder.host();
    let mut step = write("a.txt", None, "x");
    step["_meta"]["arbora"]["bypass"] = json!(true);
    let acts = host.request(json!(1), WRITE, &step);
    host.answer(asked(&acts[0]).number, Answer::No);
    host.accept_bypass(true);
    let done = host.request(json!(2), WRITE, &step);
    assert!(sent(&done[0]).get("result").is_some());
    assert_eq!(folder.text("a.txt"), "x");
    // A step without the word of arbora, and a way out of the folder, stay as they were.
    asked(&host.request(json!(3), WRITE, &write("b.txt", None, "x"))[0]);
    let mut out = write("../out.txt", None, "x");
    out["_meta"]["arbora"]["bypass"] = json!(true);
    assert!(!reason(&host.request(json!(4), WRITE, &out)[0]).is_empty());
}

// spec: TUIG-RUNTIME-R011.15.6
#[test]
fn a_change_names_what_follows_the_file() {
    for (path, danger) in [
        ("src/main.rs", None),
        ("docs/notes.md", None),
        ("Cargo.toml", Some("follow by themselves")),
        (".github/workflows/ci.yml", Some("follow by themselves")),
        ("AGENTS.md", Some("follow by themselves")),
        ("deploy/server.key", Some("a file with secrets")),
    ] {
        let found = of_change(path).join(", ");
        assert_eq!(found.is_empty(), danger.is_none(), "{path}: {found}");
        assert!(
            found.contains(danger.unwrap_or_default()),
            "{path}: {found}"
        );
    }
}

// spec: TUIG-RUNTIME-R011.4
#[test]
fn a_write_shows_its_change_first_and_happens_once_after_a_yes() {
    let folder = Folder::new("shown");
    folder.write("note.txt", "old\n");
    let mut host = folder.host();
    let change = write("note.txt", Some("old\n"), "new\n");
    for (answer, text) in [(Answer::No, "old\n"), (Answer::Once, "new\n")] {
        let acts = host.request(json!(1), WRITE, &change);
        let question = asked(&acts[0]);
        let Step::Change { before, after, .. } = &question.step else {
            panic!("not a change")
        };
        assert_eq!(
            (before.as_deref(), after.as_str()),
            (Some("old\n"), "new\n")
        );
        assert_eq!(
            folder.text("note.txt"),
            "old\n",
            "nothing happens before the answer"
        );
        host.answer(question.number, answer);
        assert_eq!(folder.text("note.txt"), text);
        assert!(
            host.answer(question.number, Answer::Once).is_empty(),
            "it counts once"
        );
    }
    // The file that the person saw is not there any more, so the yes does nothing.
    let acts = host.request(
        json!(2),
        WRITE,
        &write("note.txt", Some("new\n"), "stale\n"),
    );
    folder.write("note.txt", "changed elsewhere\n");
    let done = host.answer(asked(&acts[0]).number, Answer::Once);
    assert_eq!(reason(&done[0]), "FILE_CHANGED");
    assert_eq!(folder.text("note.txt"), "changed elsewhere\n");
}

// spec: TUIG-RUNTIME-R011.5
#[tokio::test]
async fn a_command_shows_its_line_folder_and_danger_before_it_runs() {
    let folder = Folder::new("line");
    folder.write("src/a", "");
    let mut host = folder.host();
    let params = json!({"command": "touch ran && rm a", "cwd": "src"});
    let acts = host.request(json!(1), "terminal/create", &params);
    let question = asked(&acts[0]);
    assert_eq!(question.place, "src");
    assert_eq!(question.dangers, ["deletes files"]);
    let shown = matches!(&question.step, Step::Run { line, .. } if line == "touch ran && rm a");
    assert!(shown, "{question:?}");
    assert!(!folder.0.join("src/ran").exists());
    host.answer(question.number, Answer::No);
    assert!(!folder.0.join("src/ran").exists());
    let name = started(&mut host, params).await;
    assert_eq!(ended(&mut host, &name).await["exitCode"], 0);
    assert!(folder.0.join("src/ran").exists() && !folder.0.join("src/a").exists());
}

// spec: TUIG-RUNTIME-R011.6
#[tokio::test]
async fn output_is_there_while_the_command_runs() {
    let folder = Folder::new("stream");
    let mut host = folder.host();
    let line = json!({"command": "printf one; sleep 1; printf two"});
    let name = started(&mut host, line).await;
    let mut seen = output(&mut host, &name);
    for _ in 0..100 {
        if seen["output"] == "one" {
            break;
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
        seen = output(&mut host, &name);
    }
    assert_eq!(
        (&seen["output"], &seen["exitStatus"]),
        (&json!("one"), &Value::Null)
    );
    ended(&mut host, &name).await;
    assert_eq!(output(&mut host, &name)["output"], "onetwo");
}

// spec: TUIG-RUNTIME-R011.7
#[test]
fn a_connection_that_comes_back_grants_nothing() {
    let folder = Folder::new("resume");
    folder.write("note.txt", "old");
    let mut host = folder.host();
    let change = write("note.txt", Some("old"), "new");
    let number = asked(&host.request(json!(1), WRITE, &change)[0]).number;
    assert!(host.detached());
    assert!(host.answer(number, Answer::Once).is_empty());
    assert_eq!(folder.text("note.txt"), "old");
    // Arbora asks again, and the same change stands there without an answer.
    let acts = host.request(json!(2), WRITE, &change);
    assert_eq!(folder.text("note.txt"), "old");
    host.answer(asked(&acts[0]).number, Answer::Once);
    assert_eq!(folder.text("note.txt"), "new");
}

// spec: TUIG-RUNTIME-R011.10
#[test]
fn every_refusal_has_its_reason_and_no_effect() {
    let folder = Folder::new("refusals");
    folder.write("note.txt", "old");
    folder.write("raw", "a\0b");
    let mut host = folder.host();
    let read = "fs/read_text_file";
    for (method, params, wanted) in [
        (WRITE, write("../out.txt", None, "x"), "PATH_OUTSIDE_ROOT"),
        (WRITE, write("note.txt", Some("other"), "x"), "FILE_CHANGED"),
        (read, json!({"path": "none"}), "NOT_FOUND"),
        (read, json!({"path": "raw"}), "NOT_TEXT"),
        ("session/other", json!({}), "CAPABILITY_NOT_GRANTED"),
    ] {
        let acts = host.request(json!(7), method, &params);
        let answer = sent(&acts[0]);
        assert_eq!(
            (&answer["id"], reason(&acts[0])),
            (&json!(7), wanted),
            "{params}"
        );
        assert_eq!(answer["error"]["message"], wanted);
        assert!(answer.get("result").is_none());
    }
    assert_eq!(folder.text("note.txt"), "old");
    assert!(!folder.0.parent().unwrap().join("out.txt").exists());
    assert!(
        Host::new("s", &folder.0.join("gone")).is_err(),
        "no folder, no conversation"
    );
}

// spec: TUIG-RUNTIME-R011.11
#[test]
fn the_record_of_decisions_has_names_and_no_file_text() {
    let folder = Folder::new("record");
    folder.write("note.txt", "old-secret-body");
    let mut host = folder.host();
    let change = write("note.txt", Some("old-secret-body"), "new-secret-body");
    let number = asked(&host.request(json!(1), WRITE, &change)[0]).number;
    host.answer(number, Answer::Once);
    let record = host.evidence();
    for words in [
        "Session: s",
        "Method: fs/write_text_file",
        "note.txt",
        "Decision: Approve",
        "Decided by: person",
    ] {
        assert!(record.contains(words), "{record}");
    }
    assert!(!record.contains("secret-body"), "{record}");
}
