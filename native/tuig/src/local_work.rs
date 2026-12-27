//! Work in a folder with the local Arbora beside this program.
use crate::local_runtime::{Options, Output, spawn_process};
use crate::local_terminal::{LocalTerminal, setup_terminal};
use crate::presentation::ThemeSelection;
use crossterm::event::EventStream;
use futures_util::StreamExt;
use std::time::Duration;
use tokio::sync::mpsc;
use tokio::time::timeout;
use tuig_native::door::carrier::Carrier;
use tuig_native::door::client::{News, Wish, run as serve};
use tuig_native::work::input::{Deed, event};
use tuig_native::work::look::Look;
use tuig_native::work::paint::{Places, screen};
use tuig_native::work::talk::Talk;

const TAB: u64 = 1;
/// How long the connection, and then the backend, have to end by themselves.
const LEAVING: Duration = Duration::from_secs(3);
/// The shortest time between two frames that news alone asks for.
const FRAME: Duration = Duration::from_millis(33);

/// The local Arbora forgets with its process, and a person must know that before the first word.
const NOT_KEPT: &str = "Local Arbora. This conversation is not kept after you leave.";

type Screen = ratatui::Terminal<
    ratatui::backend::CrosstermBackend<crate::local_terminal::TerminalOutput<std::fs::File>>,
>;

struct Work {
    talk: Talk,
    places: Places,
    look: Look,
    wishes: mpsc::Sender<Wish>,
}

// contract: TUIG-RUNTIME-R011.17
pub async fn run(options: Options, themes: ThemeSelection) -> Result<(), String> {
    let (mut child, cwd) = spawn_process(&options.model, options.root.as_deref())?;
    let stdout = child.stdout.take().ok_or("Missing ACP output pipe")?;
    let stdin = child.stdin.take().ok_or("Missing ACP input pipe")?;
    let (wishes, wished) = mpsc::channel(16);
    let (told, news) = mpsc::channel(256);
    let connection = tokio::spawn(serve(Carrier::pipe(stdout, stdin), wished, told));
    let mut work = Work {
        talk: Talk::new(cwd.as_str()),
        places: Places::default(),
        look: Look::new(themes.style(), themes.has_colour()),
        wishes,
    };
    work.talk.note(NOT_KEPT, false);
    if let Some(context) = &options.context {
        work.talk.note(context.as_str(), false);
    }
    work.talk.queued.extend(options.prompt);
    let folder = cwd.into();
    let _ = work.wishes.send(Wish::Open { tab: TAB, folder }).await;
    let shown = show(&mut work, news).await.map_err(str::to_owned);
    let shown = shown.and(work.talk.lost.take().map_or(Ok(()), Err));
    // The connection ends with the last wish, and the backend with the connection.
    drop(work);
    let ending = connection.abort_handle();
    if timeout(LEAVING, connection).await.is_err() {
        ending.abort();
    }
    match timeout(LEAVING, child.wait()).await {
        Ok(Ok(status)) if !status.success() => {
            shown.and(Err("Owned ACP backend did not exit successfully".to_owned()))
        }
        Ok(Ok(_)) => shown,
        _ => {
            let killed = child.kill().await;
            shown.and(killed.map_err(|_| "Cannot stop owned ACP backend".to_owned()))
        }
    }
}

async fn show(work: &mut Work, news: mpsc::Receiver<News>) -> Result<(), &'static str> {
    let _output = Output::new()?;
    let mut output = rustix::io::fcntl_dupfd_cloexec(std::io::stdout(), 3)
        .map(std::fs::File::from)
        .map_err(|_| "Cannot open terminal output")?;
    let LocalTerminal {
        mut terminal,
        cleanup,
    } = setup_terminal(&mut output)?;
    let result = frames(work, news, &mut terminal).await;
    drop(cleanup);
    result
}

/// Draw after a key at once, after news at most thirty times a second, and never at rest.
async fn frames(
    work: &mut Work,
    mut news: mpsc::Receiver<News>,
    terminal: &mut Screen,
) -> Result<(), &'static str> {
    let mut events = EventStream::new();
    let interrupt = tokio::signal::ctrl_c();
    tokio::pin!(interrupt);
    let mut connected = true;
    let mut due = Some(tokio::time::Instant::now());
    loop {
        let when = due.unwrap_or_else(tokio::time::Instant::now);
        tokio::select! {
            biased;
            _ = &mut interrupt => return Ok(()),
            event = events.next() => {
                let Some(Ok(event)) = event else { return Err("Terminal input unavailable"); };
                if work.event(event).await {
                    return Ok(());
                }
                due = Some(tokio::time::Instant::now());
            }
            () = tokio::time::sleep_until(when), if due.is_some() => {
                due = None;
                terminal
                    .draw(|frame| work.places = screen(frame, &work.talk, &work.look))
                    .map_err(|_| "Cannot draw terminal")?;
            }
            told = news.recv(), if connected => {
                match told {
                    Some(told) => work.receive(told).await,
                    None => connected = false,
                }
                due = due.or_else(|| Some(tokio::time::Instant::now() + FRAME));
            }
        }
    }
}

impl Work {
    async fn event(&mut self, happened: crossterm::event::Event) -> bool {
        match event(&mut self.talk, &self.places, happened) {
            Deed::Nothing => false,
            Deed::Quit => true,
            Deed::Ask(wish) => {
                let _ = self.wishes.send(wish).await;
                false
            }
        }
    }

    async fn receive(&mut self, told: News) {
        if let Some(text) = self.talk.receive(told) {
            let _ = self.wishes.send(Wish::Say { tab: TAB, text }).await;
        }
    }
}
