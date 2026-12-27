//! Work in a folder with the local Arbora beside this program.
use crate::desk::Desk;
use crate::launch::surroundings;
use crate::local_runtime::{Options, spawn_process};
use crate::presentation::ThemeSelection;
use std::path::Path;
use std::time::Duration;
use tokio::sync::mpsc;
use tokio::time::timeout;
use tuig_native::door::carrier::Carrier;
use tuig_native::door::client::run as serve;
use tuig_native::work::window::{Deed, Window};

/// How long the connection, and then the backend, have to end by themselves.
const LEAVING: Duration = Duration::from_secs(3);
/// The local Arbora forgets with its process, and a person must know that before the first word.
const NOT_KEPT: &str = "Local Arbora. This conversation is not kept after you leave.";

// contract: TUIG-RUNTIME-R011.17
pub async fn run(options: Options, themes: ThemeSelection) -> Result<(), String> {
    let (mut child, cwd) = spawn_process(&options.model, options.root.as_deref())?;
    let stdout = child.stdout.take().ok_or("Missing ACP output pipe")?;
    let stdin = child.stdin.take().ok_or("Missing ACP input pipe")?;
    let (wishes, wished) = mpsc::channel(16);
    let (told, news) = mpsc::channel(256);
    let connection = tokio::spawn(serve(Carrier::pipe(stdout, stdin), wished, told));
    let mut window = Window::new(None);
    let here = surroundings();
    window.quiet = here.less_motion;
    window.home = here.home;
    for deed in window.begin(Path::new(&cwd), options.prompt, false) {
        if let Deed::Ask(wish) = deed {
            let _ = wishes.send(wish).await;
        }
    }
    window.talk().note(NOT_KEPT, false);
    if let Some(context) = &options.context {
        window.talk().note(context.as_str(), false);
    }
    let mut desk = Desk::new(window, None, wishes, themes);
    let shown = desk.show(news).await.map_err(str::to_owned);
    let shown = shown.and(desk.window.lost.take().map_or(Ok(()), Err));
    // The connection ends with the last wish, and the backend with the connection.
    drop(desk);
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
