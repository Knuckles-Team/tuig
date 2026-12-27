//! The loop of the window: the terminal on one side, the connection and arbora on the other.
use crate::local_runtime::Output;
use crate::local_terminal::{LocalTerminal, TerminalOutput, setup_terminal};
use crate::presentation::ThemeSelection;
use crossterm::event::{Event, EventStream};
use futures_util::StreamExt;
use ratatui::{Terminal, backend::CrosstermBackend};
use serde_json::{Value, json};
use std::io::{IsTerminal, Write};
use std::pin::pin;
use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;
use tokio::signal::unix::{SignalKind, signal};
use tokio::sync::mpsc;
use tokio::time::Instant;
use tuig_native::clock::Clock;
use tuig_native::door::access::Access;
use tuig_native::door::client::{News, Wish};
use tuig_native::sign_in::base64;
use tuig_native::work::input::event;
use tuig_native::work::look::Look;
use tuig_native::work::mode::Told;
use tuig_native::work::paint::{Places, screen};
use tuig_native::work::window::{Deed, Errand, Heard, Model, Window};

/// The shortest time between two frames that news alone asks for.
const FRAME: Duration = Duration::from_millis(33);
/// The time between two pictures of a sign that moves.
const PICTURE: Duration = Duration::from_millis(100);
/// Without motion only the seconds of a turn go on.
const SECOND: Duration = Duration::from_secs(1);
/// How often arbora is asked about its bypass while it is on or its panel is open.
const LOOKING: Duration = Duration::from_secs(20);
const MOST_PAGES: usize = 20;

type Screen = Terminal<CrosstermBackend<TerminalOutput<std::fs::File>>>;

pub struct Desk {
    pub window: Window,
    pub access: Option<Arc<Access>>,
    pub wishes: mpsc::Sender<Wish>,
    pub themes: ThemeSelection,
    /// Whether a browser can open on this machine.
    pub has_screen: bool,
    places: Places,
    look: Look,
    heard: mpsc::Sender<Heard>,
    hears: Option<mpsc::Receiver<Heard>>,
    title: String,
    asked: Instant,
}

impl Desk {
    pub fn new(
        window: Window,
        access: Option<Arc<Access>>,
        wishes: mpsc::Sender<Wish>,
        themes: ThemeSelection,
    ) -> Self {
        let (heard, hears) = mpsc::channel(16);
        Self {
            window,
            access,
            wishes,
            look: themes.look(),
            themes,
            has_screen: false,
            places: Places::default(),
            heard,
            hears: Some(hears),
            title: String::new(),
            asked: Instant::now(),
        }
    }

    /// What comes back from the errands; there is one listener.
    pub fn hears(&mut self) -> Result<mpsc::Receiver<Heard>, &'static str> {
        self.hears.take().ok_or("The window was shown already")
    }

    pub async fn ask(&self, wish: Wish) {
        let _ = self.wishes.send(wish).await;
    }

    /// Whether the connection ended because nobody is signed in.
    pub fn needs_sign_in(&self) -> bool {
        let words = self.access.as_ref().map(|access| access.sign_in_words());
        words.is_some() && self.window.lost == words
    }

    /// The credential of the moment, for the program that shows this window.
    pub async fn credential(&self) -> Option<String> {
        self.access.as_ref()?.credential().await
    }

    /// Show the window until the person leaves.
    pub async fn show(&mut self, news: mpsc::Receiver<News>) -> Result<(), &'static str> {
        if !std::io::stdout().is_terminal() || !std::io::stdin().is_terminal() {
            return Err("The window needs a terminal; --headless prints without one");
        }
        let _output = Output::new()?;
        let mut output = rustix::io::fcntl_dupfd_cloexec(std::io::stdout(), 3)
            .map(std::fs::File::from)
            .map_err(|_| "Cannot open terminal output")?;
        let LocalTerminal {
            mut terminal,
            cleanup,
        } = setup_terminal(&mut output)?;
        let result = self.frames(news, &mut terminal).await;
        drop(cleanup);
        result
    }

    /// Draw after a key at once, after news at most thirty times a second, for a sign that
    /// moves ten times a second, and never at rest.
    async fn frames(
        &mut self,
        mut news: mpsc::Receiver<News>,
        terminal: &mut Screen,
    ) -> Result<(), &'static str> {
        let mut events = EventStream::new();
        let mut hears = self.hears()?;
        let mut stopped = pin!(stopped()?);
        let mut connected = true;
        let mut due = Some(Instant::now());
        loop {
            let when = due.unwrap_or_else(Instant::now);
            let later = self.next_look();
            tokio::select! {
                biased;
                () = &mut stopped => return Ok(()),
                event = events.next() => {
                    if self.event(event, terminal).await? {
                        return Ok(());
                    }
                    due = Some(Instant::now());
                }
                () = tokio::time::sleep_until(when), if due.is_some() => {
                    self.draw(terminal)?;
                    due = self.next_picture();
                }
                Some(heard) = hears.recv() => {
                    let deeds = self.window.heard(heard);
                    self.act(deeds, terminal).await;
                    due = Some(sooner(due));
                }
                told = news.recv(), if connected => {
                    connected = told.is_some();
                    let deeds = told.map_or_else(Vec::new, |told| self.window.receive(told));
                    self.act(deeds, terminal).await;
                    due = Some(sooner(due));
                }
                () = tokio::time::sleep_until(later.unwrap_or(when)), if later.is_some() => {
                    self.run(Errand::Bypass);
                    due = Some(Instant::now());
                }
            }
        }
    }

    /// When the next picture of a sign that moves is due; never at rest.
    fn next_picture(&self) -> Option<Instant> {
        let pause = if self.window.quiet { SECOND } else { PICTURE };
        self.window.moves().then(|| Instant::now() + pause)
    }

    /// When arbora is asked about its bypass next; never while it is off.
    pub fn next_look(&self) -> Option<Instant> {
        let on = self.window.mode.told.as_ref().is_some_and(|told| told.on);
        on.then(|| self.asked + LOOKING)
    }

    fn draw(&mut self, terminal: &mut Screen) -> Result<(), &'static str> {
        self.window.now_ms = now_ms();
        let title = self.window.title();
        if title != self.title {
            let named = crossterm::execute!(
                terminal.backend_mut(),
                crossterm::terminal::SetTitle(&title)
            );
            named.map_err(|_| "Cannot draw terminal")?;
            self.title = title;
        }
        terminal
            .draw(|frame| self.places = screen(frame, &mut self.window, &self.look))
            .map_err(|_| "Cannot draw terminal")?;
        Ok(())
    }

    /// Take in what the person did; true when they leave.
    async fn event(
        &mut self,
        happened: Option<std::io::Result<Event>>,
        terminal: &mut Screen,
    ) -> Result<bool, &'static str> {
        let Some(Ok(happened)) = happened else {
            return Err("Terminal input unavailable");
        };
        self.window.now_ms = now_ms();
        let deeds = event(&mut self.window, &self.places, happened);
        Ok(self.act(deeds, terminal).await)
    }

    /// Do what the window asks for; true when the person leaves.
    async fn act(&mut self, deeds: Vec<Deed>, terminal: &mut Screen) -> bool {
        for deed in deeds {
            match deed {
                Deed::Quit => return true,
                Deed::Ask(wish) => self.ask(wish).await,
                Deed::Run(errand) => self.run(errand),
                Deed::Theme => {
                    self.window.said = format!("Colours: {}", self.themes.next());
                    self.look = self.themes.look();
                }
                Deed::Copy(text) => copy(terminal, &text),
            }
        }
        false
    }

    /// Run an errand beside the loop; what comes back is news like any other.
    pub fn run(&mut self, errand: Errand) {
        let heard = self.heard.clone();
        if let Errand::Page(page) = errand {
            let has_screen = self.has_screen;
            tokio::spawn(async move {
                let _ = heard
                    .send(Heard::Note(shown_page(&page, has_screen).await))
                    .await;
            });
            return;
        }
        let Some(access) = self.access.clone() else {
            return;
        };
        self.asked = Instant::now();
        tokio::spawn(async move {
            let nothing = json!({});
            let told = |value: Value| Told::parse(&value);
            let back = match errand {
                Errand::Models => Heard::Models(models(&access).await),
                Errand::BypassOff => {
                    Heard::Bypass(access.ask("approvals.bypass.off", &nothing).await.map(told))
                }
                _ => Heard::Bypass(access.ask("approvals.bypass.get", &nothing).await.map(told)),
            };
            let _ = heard.send(back).await;
        });
    }
}

/// Ends when the system asks this program to end.
pub fn stopped() -> Result<impl Future<Output = ()>, &'static str> {
    let listen = |kind| signal(kind).map_err(|_| "Cannot listen for signals");
    let mut interrupt = listen(SignalKind::interrupt())?;
    let mut terminate = listen(SignalKind::terminate())?;
    let mut hangup = listen(SignalKind::hangup())?;
    Ok(async move {
        tokio::select! {
            _ = interrupt.recv() => {}
            _ = terminate.recv() => {}
            _ = hangup.recv() => {}
        }
    })
}

fn sooner(due: Option<Instant>) -> Instant {
    let soon = Instant::now() + FRAME;
    due.map_or(soon, |due| due.min(soon))
}

pub fn now_ms() -> u64 {
    Clock::system().now_ms()
}

/// Every model that this person may use, in the order of arbora.
async fn models(access: &Access) -> Result<Vec<Model>, tuig_native::door::wire::Refusal> {
    let mut all = Vec::new();
    let mut params = json!({});
    for _ in 0..MOST_PAGES {
        let page = access.ask("models.list", &params).await?;
        let listed = page["models"].as_array().into_iter().flatten();
        let said = |value: &Value| value.as_str().unwrap_or_default().to_owned();
        all.extend(listed.map(|model| Model {
            id: said(&model["id"]),
            name: said(&model["display_name"]),
            provider: said(&model["provider"]),
            default: model["default"] == true,
        }));
        match page["next_cursor"].as_str() {
            Some(cursor) => params = json!({"cursor": cursor}),
            None => break,
        }
    }
    Ok(all)
}

/// Open a page of arbora in the browser of this machine, when it has one.
async fn shown_page(page: &str, has_screen: bool) -> String {
    let opener = if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    let there = "Open the address on any device where you are signed in";
    if !has_screen {
        return there.to_owned();
    }
    let opened = tokio::process::Command::new(opener)
        .arg(page)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    match tokio::time::timeout(Duration::from_secs(10), opened).await {
        Ok(Ok(status)) if status.success() => "The page is open in your browser".to_owned(),
        _ => there.to_owned(),
    }
}

/// Give text to the clipboard of the terminal, also through a remote shell.
fn copy(terminal: &mut Screen, text: &str) {
    let writer = terminal.backend_mut();
    let _ = write!(writer, "\x1b]52;c;{}\x07", base64(text.as_bytes()));
    let _ = Write::flush(writer);
}
