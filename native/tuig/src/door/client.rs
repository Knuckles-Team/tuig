//! One connection with every open conversation on it, as a task of its own.
//!
//! The conversations live longer than the connection: when it breaks it is made again, and
//! each conversation is loaded where it was (TUIG-RUNTIME-R029).
use super::carrier::{Broken, Carrier, Reader, Writer};
pub use super::news::{Ending, Listed, Loaded, News, Wish};
use super::updates::Update;
use super::wire::{FrameReader, FrameWriter, Incoming, Refusal};
use crate::folder::host::{Act, Host, answered};
use crate::folder::place::{Refused, text_digest};
use crate::folder::question::{Answer, Question};
use serde_json::{Value, json};
use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use tokio::sync::mpsc;
use tokio::time::{Duration, Instant, sleep_until, timeout};

/// How long the other side has to confirm the end of its turns and conversations.
const LEAVING: Duration = Duration::from_secs(2);
/// The pause before a broken connection is made again; it doubles up to the longest one.
const PAUSE: Duration = Duration::from_millis(250);
const LONGEST_PAUSE: Duration = Duration::from_secs(15);
/// While a turn runs, a small message goes out at least this often, with a fresh sign-in.
const SIGN_OF_LIFE: Duration = Duration::from_secs(30);
/// How often a conversation is asked for again that arbora still holds for the old connection.
const HELD_PAUSE: Duration = Duration::from_secs(1);
const HELD_TRIES: u32 = 10;

type Frames = mpsc::Receiver<Result<Incoming, &'static str>>;
type Done = Result<(), String>;

enum Waiting {
    Start,
    Open { tab: u64, folder: PathBuf },
    Load(Load),
    Turn { session: String },
    List,
    Delete { session: String },
    Close,
    Life,
}

/// A conversation that comes back.
#[derive(Clone)]
struct Load {
    tab: u64,
    folder: PathBuf,
    session: String,
    take: bool,
    /// Tries that are left while arbora still holds it for the connection that broke.
    tries: u32,
}

struct Conversation {
    tab: u64,
    folder: PathBuf,
    host: Host,
    running: bool,
    /// The person closed it while the connection was away.
    gone: bool,
}

struct Door {
    writer: Option<FrameWriter<Writer>>,
    /// What the screen has not taken yet. The connection reads nothing more until it is empty,
    /// but it still hears what the person wishes.
    untold: VecDeque<News>,
    /// Answers that come later: ends of commands and results of searches.
    later: mpsc::Sender<Value>,
    waiting: HashMap<u64, Waiting>,
    talks: HashMap<String, Conversation>,
    /// Wishes that wait for the connection.
    held: Vec<Wish>,
    /// Conversations to ask for again, and when.
    again: Vec<(Instant, Load)>,
    ready: bool,
    next_id: u64,
    bypass: bool,
    last_sent: Instant,
}

// contract: TUIG-RUNTIME-R029
/// Serve the conversations of one window until the window closes.
pub async fn run(mut carrier: Carrier, mut wishes: mpsc::Receiver<Wish>, news: mpsc::Sender<News>) {
    let (later, mut results) = mpsc::channel(64);
    let mut door = Door {
        writer: None,
        untold: VecDeque::new(),
        later,
        waiting: HashMap::new(),
        talks: HashMap::new(),
        held: Vec::new(),
        again: Vec::new(),
        ready: false,
        next_id: 0,
        bypass: false,
        last_sent: Instant::now(),
    };
    let mut pause = PAUSE;
    loop {
        let why = match carrier.open().await {
            Ok((reader, writer)) => {
                let served = door
                    .serve(&carrier, reader, writer, &mut wishes, &mut results, &news)
                    .await;
                let Err(why) = served else { return };
                if door.ready {
                    pause = PAUSE;
                }
                why
            }
            Err(why) => why,
        };
        door.detach(&mut results);
        if !(why.again && carrier.comes_back()) {
            door.untold.push_back(News::Lost(why.why));
            door.tell_all(&news).await;
            return;
        }
        door.untold.push_back(News::Away(why.why));
        door.tell_all(&news).await;
        if !door.away(&mut wishes, pause).await {
            return;
        }
        pause = (pause * 2).min(LONGEST_PAUSE);
    }
}

async fn read_all(
    mut reader: FrameReader<Reader>,
    frames: mpsc::Sender<Result<Incoming, &'static str>>,
) {
    while let Some(message) = reader.next().await.transpose() {
        let broken = message.is_err();
        if frames.send(message).await.is_err() || broken {
            return;
        }
    }
}

/// The name that this machine has for a folder; it says nothing about either.
fn place_of(folder: &Path) -> String {
    let machine = std::fs::read_to_string("/etc/machine-id")
        .or_else(|_| std::fs::read_to_string("/etc/hostname"))
        .unwrap_or_default();
    let user = rustix::process::getuid().as_raw();
    text_digest(&format!("{machine}\0{user}\0{}", folder.display()))
}

fn about(load: &Load) -> Value {
    let place = place_of(&load.folder);
    json!({"arbora": {"folder": "client", "place": place, "take": load.take}})
}

impl Door {
    /// Serve one connection; `Ok` means that the person left.
    async fn serve(
        &mut self,
        carrier: &Carrier,
        reader: Reader,
        writer: Writer,
        wishes: &mut mpsc::Receiver<Wish>,
        results: &mut mpsc::Receiver<Value>,
        news: &mpsc::Sender<News>,
    ) -> Result<(), Broken> {
        let (frames, mut incoming) = mpsc::channel(64);
        let reading = tokio::spawn(read_all(FrameReader::new(reader), frames));
        self.writer = Some(FrameWriter::new(writer));
        let outcome = self
            .exchange(carrier, &mut incoming, wishes, results, news)
            .await;
        if outcome.is_ok() {
            let untold = std::mem::take(&mut self.untold);
            let telling = async {
                for last in untold {
                    let _ = news.send(last).await;
                }
            };
            let leaving = async {
                let _ = timeout(LEAVING, self.leave(&mut incoming)).await;
                if let Some(mut writer) = self.writer.take() {
                    writer.close().await;
                }
            };
            tokio::join!(telling, leaving);
        } else {
            if !carrier.comes_back() {
                // Nobody can come back for the turns, so they end with this connection.
                let _ = timeout(LEAVING, self.leave(&mut incoming)).await;
            }
            if let Some(mut writer) = self.writer.take() {
                let _ = timeout(LEAVING, writer.close()).await;
            }
        }
        reading.abort();
        outcome
    }

    async fn exchange(
        &mut self,
        carrier: &Carrier,
        incoming: &mut Frames,
        wishes: &mut mpsc::Receiver<Wish>,
        results: &mut mpsc::Receiver<Value>,
        news: &mpsc::Sender<News>,
    ) -> Result<(), Broken> {
        self.start().await.map_err(Broken::soon)?;
        let mut life = tokio::time::interval(SIGN_OF_LIFE / 3);
        life.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        loop {
            let next = self.again.iter().map(|(when, _)| *when).min();
            let when = next.unwrap_or_else(Instant::now);
            tokio::select! {
                place = news.reserve(), if !self.untold.is_empty() => {
                    let Ok(place) = place else { return Ok(()) };
                    if let Some(news) = self.untold.pop_front() {
                        place.send(news);
                    }
                }
                message = incoming.recv(), if self.untold.is_empty() => match message {
                    Some(message) => self.receive(message.map_err(Broken::soon)?).await?,
                    None => return Err(Broken::soon("Arbora closed the connection")),
                },
                Some(frame) = results.recv() => self.reply(&frame).await.map_err(Broken::soon)?,
                () = sleep_until(when), if next.is_some() => {
                    self.load_again().await.map_err(Broken::soon)?;
                }
                _ = life.tick() => self.sign_of_life(carrier).await.map_err(Broken::soon)?,
                wish = wishes.recv() => match wish {
                    Some(wish) => self.wish(wish).await.map_err(Broken::soon)?,
                    None => return Ok(()),
                },
            }
        }
    }

    /// Keep the conversations, and forget everything that belonged to the connection.
    fn detach(&mut self, results: &mut mpsc::Receiver<Value>) {
        // An end of a command that comes later answers a request of the old connection.
        (self.later, *results) = mpsc::channel(64);
        self.writer = None;
        self.ready = false;
        for (_, waiting) in self.waiting.drain() {
            match waiting {
                Waiting::Open { tab, folder } => self.held.push(Wish::Open { tab, folder }),
                Waiting::Load(load) if !self.talks.contains_key(&load.session) => {
                    let (tab, folder) = (load.tab, load.folder);
                    let (session, take) = (load.session, load.take);
                    self.held.push(Wish::Load {
                        tab,
                        folder,
                        session,
                        take,
                    });
                }
                Waiting::List => {
                    let refusal = Refusal::said("The connection broke");
                    self.untold.push_back(News::Listed(Err(refusal)));
                }
                _ => {}
            }
        }
        self.again.clear();
        for talk in self.talks.values_mut() {
            if talk.host.detached() {
                self.untold.push_back(News::QuestionGone { tab: talk.tab });
            }
        }
    }

    async fn tell_all(&mut self, news: &mpsc::Sender<News>) {
        for last in self.untold.drain(..) {
            let _ = news.send(last).await;
        }
    }

    /// Hear the person while there is no connection; false when they left.
    async fn away(&mut self, wishes: &mut mpsc::Receiver<Wish>, pause: Duration) -> bool {
        let until = Instant::now() + pause;
        loop {
            tokio::select! {
                () = sleep_until(until) => return true,
                wish = wishes.recv() => match wish {
                    None => return false,
                    Some(wish) => self.hold(wish),
                },
            }
        }
    }

    /// Keep a wish for the next connection.
    fn hold(&mut self, wish: Wish) {
        match wish {
            Wish::Close { tab } => {
                let of_tab = |held: &Wish| matches!(held, Wish::Open { tab: of, .. } | Wish::Load { tab: of, .. } if *of == tab);
                self.held.retain(|held| !of_tab(held));
                for talk in self.talks.values_mut().filter(|talk| talk.tab == tab) {
                    talk.gone = true;
                }
            }
            // An answer without its question, and a stop without its turn, say nothing.
            Wish::Answer { .. } => {}
            wish => self.held.push(wish),
        }
    }

    async fn reply(&mut self, frame: &Value) -> Done {
        self.last_sent = Instant::now();
        match &mut self.writer {
            Some(writer) => Ok(writer.reply(frame).await?),
            None => Ok(()),
        }
    }

    async fn note(&mut self, method: &str, params: Value) -> Done {
        self.reply(&json!({"jsonrpc": "2.0", "method": method, "params": params}))
            .await
    }

    async fn request(&mut self, waiting: Waiting, method: &str, params: Value) -> Done {
        self.next_id += 1;
        let id = self.next_id;
        self.waiting.insert(id, waiting);
        self.reply(&json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}))
            .await
    }

    /// Stop what runs, close every conversation, and wait until both are confirmed.
    async fn leave(&mut self, incoming: &mut Frames) -> Done {
        self.waiting
            .retain(|_, waiting| matches!(waiting, Waiting::Turn { .. }));
        for (session, talk) in std::mem::take(&mut self.talks) {
            let of = json!({"sessionId": session});
            if talk.running {
                self.note("session/cancel", of.clone()).await?;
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
                    self.reply(&answered(&id, Err(Refused::Denied))).await?;
                }
                Some(Ok(Incoming::Note { .. })) => {}
                _ => return Ok(()),
            }
        }
        Ok(())
    }
}

impl Door {
    async fn start(&mut self) -> Done {
        let can = json!({
            "fs": {"readTextFile": true, "writeTextFile": true},
            "terminal": true,
            "_meta": {"arbora": {"fileSearch": true}},
        });
        let about = json!({"name": "tuig", "version": env!("CARGO_PKG_VERSION")});
        let params = json!({"protocolVersion": 1, "clientCapabilities": can, "clientInfo": about});
        self.request(Waiting::Start, "initialize", params).await
    }

    /// With a turn that runs, or a sign-in close to its end, the connection stays fresh.
    async fn sign_of_life(&mut self, carrier: &Carrier) -> Done {
        let quiet = self.last_sent.elapsed() >= SIGN_OF_LIFE;
        let runs = self.talks.values().any(|talk| talk.running);
        let wanted = carrier.wants_sign_of_life() || (quiet && runs);
        let Some(session) = self.talks.keys().next().cloned() else {
            return Ok(());
        };
        if !(self.ready && carrier.comes_back() && wanted) {
            return Ok(());
        }
        let of = json!({"sessionId": session});
        self.request(Waiting::Life, "_session/standing", of).await
    }

    async fn open(&mut self, tab: u64, folder: PathBuf) -> Done {
        let place = place_of(&folder);
        let meta = json!({"arbora": {"folder": "client", "place": place}});
        let params = json!({"cwd": folder, "mcpServers": [], "_meta": meta});
        self.request(Waiting::Open { tab, folder }, "session/new", params)
            .await
    }

    async fn load(&mut self, load: Load) -> Done {
        self.untold.push_back(News::Reloading { tab: load.tab });
        let params = json!({
            "sessionId": load.session, "cwd": load.folder, "mcpServers": [], "_meta": about(&load),
        });
        // Its earlier turns come before the answer, so the conversation has to be known.
        if !self.talks.contains_key(&load.session) {
            let Ok(talk) = self.conversation(load.tab, &load.session, &load.folder) else {
                let refusal = Refusal::said("The folder is not there any more");
                return self.tell(News::Refused {
                    tab: load.tab,
                    refusal,
                });
            };
            self.talks.insert(load.session.clone(), talk);
        }
        self.request(Waiting::Load(load), "session/load", params)
            .await
    }

    async fn load_again(&mut self) -> Done {
        let now = Instant::now();
        let due = |held: &mut (Instant, Load)| held.0 <= now;
        for (_, load) in self.again.extract_if(.., due).collect::<Vec<_>>() {
            self.load(load).await?;
        }
        Ok(())
    }

    fn conversation(
        &self,
        tab: u64,
        session: &str,
        folder: &Path,
    ) -> Result<Conversation, Refused> {
        let mut host = Host::new(session, folder)?;
        host.accept_bypass(self.bypass);
        Ok(Conversation {
            tab,
            folder: folder.to_owned(),
            host,
            running: false,
            gone: false,
        })
    }

    fn session_of(&self, tab: u64) -> Option<String> {
        let mut talks = self.talks.iter();
        talks.find_map(|(id, talk)| (talk.tab == tab).then(|| id.clone()))
    }

    async fn wish(&mut self, wish: Wish) -> Done {
        if !self.ready && !matches!(wish, Wish::Stop { .. } | Wish::Answer { .. }) {
            self.held.push(wish);
            return Ok(());
        }
        match wish {
            Wish::Open { tab, folder } => self.open(tab, folder).await,
            Wish::Load {
                tab,
                folder,
                session,
                take,
            } => {
                let tries = 0;
                self.load(Load {
                    tab,
                    folder,
                    session,
                    take,
                    tries,
                })
                .await
            }
            Wish::List { folder } => {
                let params = folder.map_or(json!({}), |folder| json!({"cwd": folder}));
                self.request(Waiting::List, "session/list", params).await
            }
            Wish::Delete { session } => {
                let of = json!({"sessionId": session});
                self.request(Waiting::Delete { session }, "_session/delete", of)
                    .await
            }
            Wish::AcceptBypass { accepted } => {
                self.bypass = accepted;
                for talk in self.talks.values_mut() {
                    talk.host.accept_bypass(accepted);
                }
                Ok(())
            }
            Wish::Say { tab, .. }
            | Wish::Stop { tab }
            | Wish::Answer { tab, .. }
            | Wish::AskAgain { tab }
            | Wish::Close { tab } => match self.session_of(tab) {
                Some(session) => self.wish_in(session, wish).await,
                None => Ok(()),
            },
        }
    }

    async fn wish_in(&mut self, session: String, wish: Wish) -> Done {
        match wish {
            Wish::Say { text, model, .. } => self.say(session, &text, model).await,
            Wish::Stop { .. } => self.stop(&session).await,
            Wish::Answer { number, answer, .. } => self.answer(&session, number, answer).await,
            Wish::Close { .. } => {
                self.stop(&session).await?;
                self.close(session).await
            }
            Wish::AskAgain { tab } => {
                if let Some(talk) = self.talks.get_mut(&session) {
                    talk.host.ask_again();
                }
                let of = json!({"sessionId": session});
                self.request(Waiting::Life, "_session/withdraw", of).await?;
                let allowed = false;
                self.tell(News::EditsAllowed { tab, allowed })
            }
            _ => Ok(()),
        }
    }

    async fn close(&mut self, session: String) -> Done {
        self.talks.remove(&session);
        let params = json!({"sessionId": session});
        self.request(Waiting::Close, "session/close", params).await
    }

    async fn say(&mut self, session: String, text: &str, model: Option<String>) -> Done {
        if let Some(talk) = self.talks.get_mut(&session) {
            talk.running = true;
        }
        let prompt = json!([{"type": "text", "text": text}]);
        let mut params = json!({"sessionId": session, "prompt": prompt});
        if let Some(model) = model {
            params["_meta"] = json!({"arbora": {"model": model}});
        }
        self.request(Waiting::Turn { session }, "session/prompt", params)
            .await
    }

    async fn stop(&mut self, session: &str) -> Done {
        let Some(talk) = self.talks.get_mut(session).filter(|talk| talk.running) else {
            return Ok(());
        };
        let acts = talk.host.stop();
        self.note("session/cancel", json!({"sessionId": session}))
            .await?;
        self.act(session, acts).await
    }
}

impl Door {
    async fn answer(&mut self, session: &str, number: u64, answer: Answer) -> Done {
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

    fn tell(&mut self, news: News) -> Done {
        self.untold.push_back(news);
        Ok(())
    }

    fn show(&mut self, session: &str, question: Question) {
        if let Some(tab) = self.talks.get(session).map(|talk| talk.tab) {
            self.untold.push_back(News::Question { tab, question });
        }
    }

    async fn act(&mut self, session: &str, acts: Vec<Act>) -> Done {
        for act in acts {
            let later = self.later.clone();
            match act {
                Act::Send(frame) => self.reply(&frame).await?,
                Act::Ask(question) => self.show(session, question),
                Act::WhenEnded(id, end) => {
                    let ending = async move {
                        let _ = later.send(answered(&id, Ok(end.await.to_json()))).await;
                    };
                    tokio::spawn(ending);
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

    async fn receive(&mut self, message: Incoming) -> Result<(), Broken> {
        let done = match message {
            Incoming::Reply { id, result } => match self.waiting.remove(&id) {
                Some(waiting) => return self.settle(waiting, result).await,
                // Nobody can say which turn it ends, so nothing goes on from here.
                None => Err("Arbora answered a request that was not made".to_owned()),
            },
            Incoming::Request { id, method, params } => {
                let session = params["sessionId"].as_str().unwrap_or_default().to_owned();
                let Some(talk) = self.talks.get_mut(&session) else {
                    let refused = answered(&id, Err(Refused::NotGranted));
                    return self.reply(&refused).await.map_err(Broken::soon);
                };
                let acts = talk.host.request(id, &method, &params);
                self.act(&session, acts).await
            }
            Incoming::Note { method, params } => return self.noted(&method, &params).await,
        };
        done.map_err(Broken::soon)
    }

    async fn noted(&mut self, method: &str, params: &Value) -> Result<(), Broken> {
        if method == "_connection/ended" {
            return Err(ended_by_arbora(params));
        }
        let session = params["sessionId"].as_str().unwrap_or_default();
        let Some(tab) = self.talks.get(session).map(|talk| talk.tab) else {
            return Ok(());
        };
        if method == "_session/turn_ended" {
            let result = match params.get("error").filter(|error| !error.is_null()) {
                Some(error) => Err(Refusal::parse(error)),
                None => Ok(params.clone()),
            };
            return self.ended(session, result).await.map_err(Broken::soon);
        }
        if let Some(update) = Update::parse(&params["update"]) {
            self.untold.push_back(News::Update { tab, update });
        }
        Ok(())
    }

    async fn settle(
        &mut self,
        waiting: Waiting,
        result: Result<Value, Refusal>,
    ) -> Result<(), Broken> {
        let done = match (waiting, result) {
            (Waiting::Start, Ok(_)) => self.started().await,
            (Waiting::Start, Err(refusal)) => {
                let why = format!("Arbora refused the connection: {}", refusal.message);
                return Err(Broken::over(why));
            }
            (Waiting::Open { tab, folder }, Ok(value)) => self.opened(tab, &folder, &value),
            (Waiting::Open { tab, .. }, Err(refusal)) => self.tell(News::Refused { tab, refusal }),
            (Waiting::Load(load), Ok(value)) => self.loaded(&load, &value).await,
            (Waiting::Load(load), Err(refusal)) => self.not_loaded(load, refusal),
            (Waiting::Turn { session }, result) => self.ended(&session, result).await,
            (Waiting::List, result) => {
                self.tell(News::Listed(result.map(|answer| Listed::all(&answer))))
            }
            (Waiting::Delete { session }, result) => {
                let refused = result.err();
                self.tell(News::Deleted { session, refused })
            }
            (Waiting::Close | Waiting::Life, _) => Ok(()),
        };
        done.map_err(Broken::soon)
    }

    /// The connection is there: bring the conversations back, then do what was wished.
    async fn started(&mut self) -> Done {
        self.ready = true;
        self.tell(News::Connected)?;
        let known = self.talks.iter().map(|(session, talk)| Load {
            tab: talk.tab,
            folder: talk.folder.clone(),
            session: session.clone(),
            take: false,
            tries: HELD_TRIES,
        });
        for load in known.collect::<Vec<_>>() {
            self.load(load).await?;
        }
        for wish in std::mem::take(&mut self.held) {
            self.wish(wish).await?;
        }
        Ok(())
    }

    fn opened(&mut self, tab: u64, folder: &Path, value: &Value) -> Done {
        let session = value["sessionId"].as_str().unwrap_or_default().to_owned();
        let talk = self.conversation(tab, &session, folder);
        let talk = talk.map_err(|_| "The folder is not there any more")?;
        self.talks.insert(session.clone(), talk);
        self.tell(News::Opened { tab, session })
    }

    async fn loaded(&mut self, load: &Load, value: &Value) -> Done {
        let loaded = Loaded::parse(value);
        let session = load.session.clone();
        let Some(talk) = self.talks.get_mut(&session) else {
            return Ok(());
        };
        talk.running = loaded.running;
        if talk.gone {
            self.stop(&session).await?;
            return self.close(session).await;
        }
        let tab = load.tab;
        self.tell(News::Loaded {
            tab,
            session,
            loaded,
        })
    }

    fn not_loaded(&mut self, mut load: Load, refusal: Refusal) -> Done {
        let held = matches!(
            refusal.reason.as_deref(),
            Some("session_open_elsewhere" | "session_is_ending" | "session_busy")
        );
        if held && load.tries > 0 {
            load.tries -= 1;
            self.again.push((Instant::now() + HELD_PAUSE, load));
            return Ok(());
        }
        self.talks.remove(&load.session);
        self.tell(News::Refused {
            tab: load.tab,
            refusal,
        })
    }

    async fn ended(&mut self, session: &str, result: Result<Value, Refusal>) -> Done {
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

/// Why arbora ended the connection, and whether a new one can follow.
fn ended_by_arbora(params: &Value) -> Broken {
    let said = |key: &str| params[key].as_str().filter(|text| !text.is_empty());
    let reason = said("reason").unwrap_or("connection_closed");
    let words = match (said("message"), said("setting")) {
        (_, Some(setting)) => {
            format!("The connection reached a limit. The setting {setting} in Arbora raises it")
        }
        (Some(message), _) => message.trim_end_matches('.').to_owned(),
        _ => "Arbora ended the connection".to_owned(),
    };
    // A code in capitals is about the person, and only a newer sign-in can change it.
    let about_person = reason.chars().all(|c| c.is_ascii_uppercase() || c == '_');
    if about_person && reason != "TOKEN_SUPERSEDED" {
        Broken::over(words)
    } else {
        Broken::soon(words)
    }
}
