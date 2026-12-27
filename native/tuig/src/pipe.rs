//! The window for another program: what it shows goes out as lines on standard output, and what
//! the person does there comes in as lines on standard input (TUIG-RUNTIME-R042).
use crate::desk::{Desk, now_ms, stopped};
use serde_json::{Value, json};
use std::io::{BufRead, Read};
use std::pin::pin;
use std::time::Duration;
use tokio::io::AsyncWriteExt;
use tokio::sync::mpsc;
use tokio::time::Instant;
use tuig_native::door::client::News;
use tuig_native::work::told::{changed, state};
use tuig_native::work::window::{Deed, Errand};
use tuig_native::work::wished::{named_files, wish};

/// The shortest time between two lines about the same thing.
const FRAME: Duration = Duration::from_millis(33);
/// A message of a person, with room for its marks.
const LONGEST_LINE: u64 = 4 * 1024 * 1024;

/// Read in a thread of its own: a read that waits must not hold the end of the program up.
fn wishes() -> mpsc::Receiver<Value> {
    let (told, wishes) = mpsc::channel(64);
    std::thread::spawn(move || {
        let mut input = std::io::BufReader::new(std::io::stdin());
        let mut line = Vec::new();
        loop {
            line.clear();
            let read = (&mut input).take(LONGEST_LINE).read_until(b'\n', &mut line);
            if !matches!(read, Ok(1..)) || line.last() != Some(&b'\n') {
                return;
            }
            let Ok(value) = serde_json::from_slice(&line) else {
                continue;
            };
            if told.blocking_send(value).is_err() {
                return;
            }
        }
    });
    wishes
}

struct Pipe<'a> {
    desk: &'a mut Desk,
    output: tokio::io::Stdout,
    /// What the other program knows already.
    known: Value,
}

// contract: TUIG-RUNTIME-R042
/// Show the window to the program at the other end until it closes the input.
pub async fn show(desk: &mut Desk, mut news: mpsc::Receiver<News>) -> Result<(), &'static str> {
    let mut hears = desk.hears()?;
    let mut wishes = wishes();
    let mut stopped = pin!(stopped()?);
    let mut pipe = Pipe {
        desk,
        output: tokio::io::stdout(),
        known: Value::Null,
    };
    let mut connected = true;
    let mut due = Some(Instant::now());
    loop {
        let when = due.unwrap_or_else(Instant::now);
        let later = pipe.desk.next_look();
        let deeds = tokio::select! {
            biased;
            () = &mut stopped => return Ok(()),
            value = wishes.recv() => {
                let Some(value) = value.filter(|value| value["do"] != "quit") else {
                    return Ok(());
                };
                pipe.wished(&value).await?
            }
            () = tokio::time::sleep_until(when), if due.is_some() => {
                pipe.tell().await?;
                due = None;
                continue;
            }
            Some(heard) = hears.recv() => pipe.desk.window.heard(heard),
            told = news.recv(), if connected => {
                connected = told.is_some();
                told.map_or_else(Vec::new, |told| pipe.desk.window.receive(told))
            }
            () = tokio::time::sleep_until(later.unwrap_or(when)), if later.is_some() => {
                pipe.desk.run(Errand::Bypass);
                Vec::new()
            }
        };
        if pipe.act(deeds).await? {
            return Ok(());
        }
        due = Some(due.unwrap_or_else(|| Instant::now() + FRAME));
    }
}

impl Pipe<'_> {
    async fn line(&mut self, value: &Value) -> Result<(), &'static str> {
        let line = format!("{value}\n");
        let written = async {
            self.output.write_all(line.as_bytes()).await?;
            self.output.flush().await
        };
        written.await.map_err(|_| "Nobody reads the window")
    }

    /// Say what changed, and nothing when nothing did.
    async fn tell(&mut self) -> Result<(), &'static str> {
        self.desk.window.now_ms = now_ms();
        let talk = self.desk.window.talk();
        let (tab, back) = (talk.tab, talk.draft.take());
        if let Some(entries) = changed(talk) {
            self.line(&entries).await?;
        }
        let mut now = state(&self.desk.window);
        now["needs_sign_in"] = json!(self.desk.needs_sign_in());
        if now != self.known {
            self.line(&now).await?;
            self.known = now;
        }
        if back.is_empty() {
            return Ok(());
        }
        // A message that never arrived goes back to the one who wrote it.
        self.line(&json!({"kind": "back", "tab": tab, "text": back}))
            .await
    }

    async fn wished(&mut self, value: &Value) -> Result<Vec<Deed>, &'static str> {
        self.desk.window.now_ms = now_ms();
        let answer = match value["do"].as_str() {
            Some("files") => json!(named_files(&mut self.desk.window)),
            Some("credential") => json!(self.desk.credential().await),
            _ => return Ok(wish(&mut self.desk.window, value)),
        };
        let kind = &value["do"];
        self.line(&json!({"kind": kind, "number": value["number"], "answer": answer}))
            .await?;
        Ok(Vec::new())
    }

    /// Do what the window asks for; true when the person leaves.
    async fn act(&mut self, deeds: Vec<Deed>) -> Result<bool, &'static str> {
        for deed in deeds {
            match deed {
                Deed::Quit => return Ok(true),
                Deed::Ask(wish) => self.desk.ask(wish).await,
                Deed::Run(errand) => self.desk.run(errand),
                Deed::Copy(text) => self.line(&json!({"kind": "copy", "text": text})).await?,
                Deed::Theme => {} // The other program has its own colours.
            }
        }
        Ok(false)
    }
}
