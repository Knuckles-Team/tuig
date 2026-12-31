//! TUIG-RUNTIME-R042: the window for a program that draws it itself.
#![cfg(unix)]
#[path = "support/arbora.rs"]
mod support;
use serde_json::{Value, json};
use std::path::PathBuf;
use std::process::Stdio;
use std::time::Duration;
use support::Arbora;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, Lines};
use tokio::process::{Child, ChildStdin, ChildStdout, Command};
use tokio::time::timeout;
use tuig_native::work::tree::parts;

/// The program at the other end of the pipe.
struct Other {
    process: Child,
    input: ChildStdin,
    lines: Lines<BufReader<ChildStdout>>,
    folder: PathBuf,
}

impl Other {
    fn start(arbora: &Arbora, name: &str) -> Self {
        let folder = std::env::temp_dir().join(format!("tuig-pipe-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let folder = folder.canonicalize().unwrap();
        let mut process = Command::new(env!("CARGO_BIN_EXE_tuig"))
            .args(["--pipe".as_ref(), folder.as_os_str()])
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", &folder)
            .env("AGENT_URL", &arbora.url)
            .env("AGENT_BEARER_TOKEN", "token-1")
            // Where a run that measures the tests wants the numbers of this process.
            .envs(std::env::var_os("LLVM_PROFILE_FILE").map(|file| ("LLVM_PROFILE_FILE", file)))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .unwrap();
        let input = process.stdin.take().unwrap();
        let lines = BufReader::new(process.stdout.take().unwrap()).lines();
        Self {
            process,
            input,
            lines,
            folder,
        }
    }

    async fn wish(&mut self, value: Value) {
        let line = format!("{value}\n");
        self.input.write_all(line.as_bytes()).await.unwrap();
    }

    /// The next line that says this.
    async fn until(&mut self, says: impl Fn(&Value) -> bool) -> Value {
        let found = async {
            loop {
                let line = self.lines.next_line().await.unwrap();
                let value = serde_json::from_str(&line.expect("the window ended")).unwrap();
                if says(&value) {
                    return value;
                }
            }
        };
        timeout(Duration::from_secs(20), found)
            .await
            .expect("it never came")
    }

    async fn state(&mut self, says: impl Fn(&Value) -> bool) -> Value {
        self.until(|value| value["kind"] == "state" && says(value))
            .await
    }

    /// The person leaves; the program ends by itself and without an error.
    async fn leave(&mut self) {
        self.wish(json!({"do": "quit"})).await;
        let ended = timeout(Duration::from_secs(10), self.process.wait()).await;
        assert!(ended.expect("it goes on alone").unwrap().success());
    }
}

/// The next frame of this kind; the window may ask for its lists in between.
async fn asked(arbora: &Arbora, method: &str) -> Value {
    loop {
        let frame = arbora.frame().await;
        if frame["method"] == method {
            return frame;
        }
    }
}

impl Drop for Other {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

// spec: TUIG-RUNTIME-R042
#[tokio::test]
async fn another_program_shows_a_conversation_and_answers_its_question() {
    let arbora = Arbora::start().await;
    let mut other = Other::start(&arbora, "talk");
    arbora.answer("initialize", json!({})).await;
    let opened = json!({"sessionId": "s"});
    arbora.answer("session/new", opened).await;
    let state = other
        .state(|state| state["tabs"][0]["phase"] == "ready")
        .await;
    let tab = &state["at"];
    other
        .wish(json!({"do": "say", "tab": tab, "text": "make it"}))
        .await;
    let turn = asked(&arbora, "session/prompt").await;
    assert_eq!(turn["params"]["prompt"][0]["text"], "make it");
    let words = |text: &str| {
        json!({"sessionUpdate": "agent_message_chunk",
            "content": {"type": "text", "text": text}})
    };
    let says = |value: &Value, text: &str| value["parts"].to_string().contains(text);
    arbora.note("s", words("**now"));
    other.until(|value| says(value, "now")).await;
    arbora.note("s", words(" more**"));
    let entries = other.until(|value| says(value, "now more")).await;
    assert_eq!(entries["parts"].as_array().unwrap().len(), 1);
    let (at, agent) = (&entries["parts"][0][0], &entries["parts"][0][1]);
    assert_eq!((at, &entries["count"]), (&json!(1), &json!(2)));
    assert_eq!(agent["parts"][0]["c"][0]["t"], "strong");
    let write = json!({"sessionId": "s", "path": "made.txt", "content": "x\n",
        "_meta": {"arbora": {"base": null}}});
    let request =
        json!({"jsonrpc": "2.0", "id": 5, "method": "fs/write_text_file", "params": write});
    arbora.say(request);
    let state = other
        .state(|state| state["tabs"][0]["asking"].is_object())
        .await;
    let asking = &state["tabs"][0]["asking"];
    assert_eq!(asking["detail"]["change"]["lines"][0], json!(["+", 1, "x"]));
    assert_eq!(asking["answers"], json!(["no", "once", "session"]));
    let yes =
        |number: Value| json!({"do": "answer", "tab": tab, "number": number, "answer": "once"});
    // An answer that comes at once was meant for something else, and so is one with
    // another number.
    other.wish(yes(asking["number"].clone())).await;
    tokio::time::sleep(Duration::from_millis(500)).await;
    other.wish(yes(json!(99))).await;
    other.wish(json!({"do": "files", "number": 7})).await;
    let files = other.until(|value| value["kind"] == "files").await;
    assert_eq!(files["answer"], json!([]), "nothing is written yet");
    other.wish(yes(asking["number"].clone())).await;
    other
        .state(|state| state["tabs"][0]["asking"].is_null())
        .await;
    let made = other.folder.join("made.txt");
    for _ in 0..100 {
        if made.exists() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert_eq!(std::fs::read_to_string(made).unwrap(), "x\n");
    other.leave().await;
}

// spec: TUIG-RUNTIME-R042
#[tokio::test]
async fn the_window_ends_with_the_program_that_shows_it() {
    let arbora = Arbora::start().await;
    let mut other = Other::start(&arbora, "end");
    arbora.answer("initialize", json!({})).await;
    other.wish(json!({"do": "credential", "number": 1})).await;
    let told = other.until(|value| value["kind"] == "credential").await;
    assert_eq!(told["answer"], "token-1");
    other.leave().await;
}

// spec: TUIG-RUNTIME-R042
#[test]
fn a_text_is_given_in_its_parts() {
    let text = "# Title\n\nA [link](https://a.example/x) and ![p](https://b.example/y)\n\n\
        | a | b |\n|---|---|\n| 1 | 2 |\n\n```python\nx = 1 # one\n```\n<script>alert(1)</script>\n";
    let all = parts(text);
    let kinds: Vec<_> = all.iter().map(|part| part["t"].as_str().unwrap()).collect();
    assert_eq!(kinds, ["h", "p", "table", "block", "part"]);
    assert_eq!(all[1]["c"][1]["to"], "https://a.example/x");
    assert_eq!(all[1]["c"][3]["t"], "picture");
    assert_eq!(all[2]["c"][1]["c"][1]["c"][0], "2");
    let line = all[3]["lines"][0].as_array().unwrap();
    assert!(line.contains(&json!(["quiet", "# one"])), "{line:?}");
    // Markup of a page is text, and nesting has an end.
    assert_eq!(all[4]["c"][0], "<script>alert(1)</script>\n");
    let deep = parts(&">".repeat(50_000));
    assert!(serde_json::to_string(&deep).is_ok());
}

// spec: TUIG-RUNTIME-R032.1
#[tokio::test]
async fn a_command_gets_no_credential() {
    let arbora = Arbora::start().await;
    let mut other = Other::start(&arbora, "secret");
    arbora.answer("initialize", json!({})).await;
    arbora
        .answer("session/new", json!({"sessionId": "s"}))
        .await;
    other
        .state(|state| state["tabs"][0]["phase"] == "ready")
        .await;
    let command = json!({"sessionId": "s", "command": "env > found.txt"});
    arbora.say(json!({"jsonrpc": "2.0", "id": 5, "method": "terminal/create", "params": command}));
    let state = other
        .state(|state| state["tabs"][0]["asking"].is_object())
        .await;
    tokio::time::sleep(Duration::from_millis(500)).await;
    let number = &state["tabs"][0]["asking"]["number"];
    let yes = json!({"do": "answer", "tab": state["at"], "number": number, "answer": "once"});
    other.wish(yes).await;
    other
        .state(|state| state["tabs"][0]["asking"].is_null())
        .await;
    let found = other.folder.join("found.txt");
    let mut text = String::new();
    for _ in 0..100 {
        text = std::fs::read_to_string(&found).unwrap_or_default();
        if text.contains("PATH=") {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert!(text.contains("PATH="), "{text}");
    assert!(!text.contains("token-1"), "{text}");
    other.leave().await;
}
