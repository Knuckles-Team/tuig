//! One connection with every open conversation on it, as a task of its own.
use super::updates::Update;
use super::wire::{FrameReader, FrameWriter, Incoming, Refusal};
use crate::folder::host::{Act, Host, answered};
use crate::folder::question::{Answer, Question};
use serde_json::{Value, json};
use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::sync::mpsc;
use tokio::time::{Duration, timeout};

/// How long the other side has to confirm the end of its turns and conversations.
const LEAVING: Duration = Duration::from_secs(2);

type Frames = mpsc::Receiver<Result<Incoming, &'static str>>;

/// What the screen asks the connection to do. `tab` is the screen's own number.
#[derive(Debug)]
pub enum Wish {
    Open {
        tab: u64,
        folder: PathBuf,
    },
    Say {
        tab: u64,
        text: String,
    },
    Stop {
        tab: u64,
    },
    Answer {
        tab: u64,
        number: u64,
        answer: Answer,
    },
    AskAgain {
        tab: u64,
    },
    Close {
        tab: u64,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ending {
    Finished,
    Stopped,
    Failed(Refusal),
}

/// What the connection tells the screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum News {
    Opened {
        tab: u64,
        session: String,
    },
    Refused {
        tab: u64,
        refusal: Refusal,
    },
    Update {
        tab: u64,
        update: Update,
    },
    Question {
        tab: u64,
        question: Question,
    },
    /// Plain edits need no question any more, or need one again.
    EditsAllowed {
        tab: u64,
        allowed: bool,
    },
    Ended {
        tab: u64,
        ending: Ending,
    },
    Lost(&'static str),
}

enum Waiting {
    Start,
    Open { tab: u64, folder: PathBuf },
    Turn { session: String },
    Close,
}

struct Conversation {
    tab: u64,
    host: Host,
    running: bool,
}

struct Door<W> {
    writer: FrameWriter<W>,
    /// What the screen has not taken yet. The connection reads nothing more until it is empty,
    /// but it still hears what the person wishes.
    untold: VecDeque<News>,
    /// Answers that come later: ends of commands and results of searches.
    later: mpsc::Sender<Value>,
    waiting: HashMap<u64, Waiting>,
    talks: HashMap<String, Conversation>,
    /// Conversations to open once the connection is ready.
    held: Option<Vec<(u64, PathBuf)>>,
    next_id: u64,
}

/// Serve one connection until either side closes it.
pub async fn run<R, W>(
    reader: R,
    writer: W,
    mut wishes: mpsc::Receiver<Wish>,
    news: mpsc::Sender<News>,
) where
    R: AsyncRead + Unpin + Send + 'static,
    W: AsyncWrite + Unpin,
{
    let (later, mut results) = mpsc::channel(64);
    let (frames, mut incoming) = mpsc::channel(64);
    let reading = tokio::spawn(read_all(FrameReader::new(reader), frames));
    let mut door = Door {
        writer: FrameWriter::new(writer),
        untold: VecDeque::new(),
        later,
        waiting: HashMap::new(),
        talks: HashMap::new(),
        held: Some(Vec::new()),
        next_id: 0,
    };
    let outcome = async {
        door.start().await?;
        loop {
            tokio::select! {
                place = news.reserve(), if !door.untold.is_empty() => {
                    let place = place.map_err(|_| "The screen closed")?;
                    if let Some(news) = door.untold.pop_front() {
                        place.send(news);
                    }
                }
                message = incoming.recv(), if door.untold.is_empty() => match message {
                    Some(message) => door.receive(message?).await?,
                    None => return Err("Arbora closed the connection"),
                },
                Some(frame) = results.recv() => door.writer.reply(&frame).await?,
                wish = wishes.recv() => match wish {
                    Some(wish) => door.wish(wish).await?,
                    None => return Ok(()),
                },
            }
        }
    }
    .await;
    let untold = std::mem::take(&mut door.untold);
    let telling = async {
        let Err(why) = outcome else { return };
        for last in untold.into_iter().chain([News::Lost(why)]) {
            let _ = news.send(last).await;
        }
    };
    let leaving = async {
        let _ = timeout(LEAVING, door.leave(&mut incoming)).await;
        door.writer.close().await;
    };
    tokio::join!(telling, leaving);
    reading.abort();
}

async fn read_all<R: AsyncRead + Unpin>(
    mut reader: FrameReader<R>,
    frames: mpsc::Sender<Result<Incoming, &'static str>>,
) {
    while let Some(message) = reader.next().await.transpose() {
        let broken = message.is_err();
        if frames.send(message).await.is_err() || broken {
            return;
        }
    }
}

impl<W: AsyncWrite + Unpin> Door<W> {
    async fn request(
        &mut self,
        waiting: Waiting,
        method: &str,
        params: Value,
    ) -> Result<(), &'static str> {
        self.next_id += 1;
        self.waiting.insert(self.next_id, waiting);
        self.writer.request(self.next_id, method, params).await
    }

    /// Stop what runs, close every conversation, and wait until both are confirmed.
    async fn leave(&mut self, incoming: &mut Frames) -> Result<(), &'static str> {
        self.waiting
            .retain(|_, waiting| matches!(waiting, Waiting::Turn { .. }));
        for (session, talk) in std::mem::take(&mut self.talks) {
            let of = json!({"sessionId": session});
            if talk.running {
                self.writer.note("session/cancel", of.clone()).await?;
            }
            // The commands of the conversation end with it.
            drop(talk);
            self.request(Waiting::Close, "session/close", of).await?;
        }
        while !self.waiting.is_empty() {
            match incoming.recv().await {
                Some(Ok(Incoming::Reply { id, .. })) => {
                    self.waiting.remove(&id);
                }
                Some(Ok(Incoming::Request { id, .. })) => {
                    let refused = Err(crate::folder::place::Refused::Denied);
                    self.writer.reply(&answered(&id, refused)).await?;
                }
                Some(Ok(Incoming::Note { .. })) => {}
                _ => return Ok(()),
            }
        }
        Ok(())
    }

    async fn start(&mut self) -> Result<(), &'static str> {
        let can = json!({
            "fs": {"readTextFile": true, "writeTextFile": true},
            "terminal": true,
            "_meta": {"arbora": {"fileSearch": true}},
        });
        let about = json!({"name": "tuig", "version": env!("CARGO_PKG_VERSION")});
        let params = json!({"protocolVersion": 1, "clientCapabilities": can, "clientInfo": about});
        self.request(Waiting::Start, "initialize", params).await
    }

    async fn open(&mut self, tab: u64, folder: PathBuf) -> Result<(), &'static str> {
        if let Some(held) = &mut self.held {
            held.push((tab, folder));
            return Ok(());
        }
        let params = json!({"cwd": folder, "mcpServers": []});
        self.request(Waiting::Open { tab, folder }, "session/new", params)
            .await
    }

    fn session_of(&self, tab: u64) -> Option<String> {
        let mut talks = self.talks.iter();
        talks.find_map(|(id, talk)| (talk.tab == tab).then(|| id.clone()))
    }

    async fn wish(&mut self, wish: Wish) -> Result<(), &'static str> {
        let (Wish::Say { tab, .. }
        | Wish::Stop { tab }
        | Wish::Answer { tab, .. }
        | Wish::AskAgain { tab }
        | Wish::Close { tab }
        | Wish::Open { tab, .. }) = &wish;
        let tab = *tab;
        if let Wish::Open { folder, .. } = wish {
            return self.open(tab, folder).await;
        }
        let Some(session) = self.session_of(tab) else {
            return Ok(());
        };
        match wish {
            Wish::Say { text, .. } => self.say(session, &text).await,
            Wish::Stop { .. } => self.stop(&session).await,
            Wish::Answer { number, answer, .. } => self.answer(&session, number, answer).await,
            Wish::Close { .. } => {
                self.stop(&session).await?;
                self.talks.remove(&session);
                let params = json!({"sessionId": session});
                self.request(Waiting::Close, "session/close", params).await
            }
            _ => {
                if let Some(talk) = self.talks.get_mut(&session) {
                    talk.host.ask_again();
                }
                let allowed = false;
                self.tell(News::EditsAllowed { tab, allowed })
            }
        }
    }

    async fn say(&mut self, session: String, text: &str) -> Result<(), &'static str> {
        if let Some(talk) = self.talks.get_mut(&session) {
            talk.running = true;
        }
        let prompt = json!([{"type": "text", "text": text}]);
        let params = json!({"sessionId": session, "prompt": prompt});
        self.request(Waiting::Turn { session }, "session/prompt", params)
            .await
    }

    async fn stop(&mut self, session: &str) -> Result<(), &'static str> {
        let Some(talk) = self.talks.get_mut(session).filter(|talk| talk.running) else {
            return Ok(());
        };
        let acts = talk.host.stop();
        self.writer
            .note("session/cancel", json!({"sessionId": session}))
            .await?;
        self.act(session, acts).await
    }

    async fn answer(
        &mut self,
        session: &str,
        number: u64,
        answer: Answer,
    ) -> Result<(), &'static str> {
        let Some(talk) = self.talks.get_mut(session) else {
            return Ok(());
        };
        let (tab, before) = (talk.tab, talk.host.edits_allowed());
        let acts = talk.host.answer(number, answer);
        let allowed = talk.host.edits_allowed();
        if allowed != before {
            self.tell(News::EditsAllowed { tab, allowed })?;
        }
        self.act(session, acts).await
    }

    fn tell(&mut self, news: News) -> Result<(), &'static str> {
        self.untold.push_back(news);
        Ok(())
    }

    async fn act(&mut self, session: &str, acts: Vec<Act>) -> Result<(), &'static str> {
        for act in acts {
            let later = self.later.clone();
            match act {
                Act::Send(frame) => self.writer.reply(&frame).await?,
                Act::Ask(question) => {
                    if let Some(tab) = self.talks.get(session).map(|talk| talk.tab) {
                        self.tell(News::Question { tab, question })?;
                    }
                }
                Act::WhenEnded(id, end) => {
                    tokio::spawn(async move {
                        let _ = later.send(answered(&id, Ok(end.await.to_json()))).await;
                    });
                }
                Act::Work(id, work) => {
                    tokio::task::spawn_blocking(move || {
                        let _ = later.blocking_send(answered(&id, work()));
                    });
                }
            }
        }
        Ok(())
    }

    async fn receive(&mut self, message: Incoming) -> Result<(), &'static str> {
        match message {
            Incoming::Reply { id, result } => match self.waiting.remove(&id) {
                Some(waiting) => self.settle(waiting, result).await,
                // Nobody can say which turn it ends, so nothing goes on from here.
                None => Err("Arbora answered a request that was not made"),
            },
            Incoming::Request { id, method, params } => {
                let session = params["sessionId"].as_str().unwrap_or_default().to_owned();
                let Some(talk) = self.talks.get_mut(&session) else {
                    let refused = Err(crate::folder::place::Refused::NotGranted);
                    return self.writer.reply(&answered(&id, refused)).await;
                };
                let acts = talk.host.request(id, &method, &params);
                self.act(&session, acts).await
            }
            Incoming::Note { params, .. } => {
                let talk = params["sessionId"].as_str().and_then(|s| self.talks.get(s));
                match (talk, Update::parse(&params["update"])) {
                    (Some(talk), Some(update)) => {
                        let tab = talk.tab;
                        self.tell(News::Update { tab, update })
                    }
                    _ => Ok(()),
                }
            }
        }
    }

    async fn settle(
        &mut self,
        waiting: Waiting,
        result: Result<Value, Refusal>,
    ) -> Result<(), &'static str> {
        match (waiting, result) {
            (Waiting::Start, Ok(_)) => {
                for (tab, folder) in self.held.take().unwrap_or_default() {
                    self.open(tab, folder).await?;
                }
                Ok(())
            }
            (Waiting::Start, Err(_)) => Err("Arbora refused the connection"),
            (Waiting::Open { tab, folder }, Ok(value)) => self.opened(tab, folder, &value).await,
            (Waiting::Open { tab, .. }, Err(refusal)) => self.tell(News::Refused { tab, refusal }),
            (Waiting::Turn { session }, result) => self.ended(&session, result).await,
            (Waiting::Close, _) => Ok(()),
        }
    }

    async fn opened(
        &mut self,
        tab: u64,
        folder: PathBuf,
        value: &Value,
    ) -> Result<(), &'static str> {
        let session = value["sessionId"].as_str().unwrap_or_default().to_owned();
        let host = Host::new(&session, &folder).map_err(|_| "The folder is not there any more")?;
        let running = false;
        self.talks
            .insert(session.clone(), Conversation { tab, host, running });
        self.tell(News::Opened { tab, session })
    }

    async fn ended(
        &mut self,
        session: &str,
        result: Result<Value, Refusal>,
    ) -> Result<(), &'static str> {
        let Some(talk) = self.talks.get_mut(session) else {
            return Ok(());
        };
        talk.running = false;
        let (tab, acts) = (talk.tab, talk.host.stop());
        self.act(session, acts).await?;
        let ending = match result {
            Ok(value) if value["stopReason"] == "cancelled" => Ending::Stopped,
            Ok(_) => Ending::Finished,
            Err(refusal) => Ending::Failed(refusal),
        };
        self.tell(News::Ended { tab, ending })
    }
}
