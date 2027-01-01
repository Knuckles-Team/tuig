//! Work in folders of this machine through the running arbora (TUIG-RUNTIME-R029).
use crate::cli::{self, SignIn};
use crate::desk::Desk;
use crate::launch::{Surroundings, caller_credential, surroundings};
use crate::presentation::ThemeSelection;
use reqwest::Url;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::mpsc;
use tokio::time::timeout;
use tuig_native::AuthMode;
use tuig_native::door::access::{Access, address, client, is_here};
use tuig_native::door::carrier::Carrier;
use tuig_native::door::client::run as serve;
use tuig_native::sign_in::{self, Keeper};
use tuig_native::state_dir::local_secret;
use tuig_native::work::window::{Deed, Errand, Window};

/// How long the connection has to end the open turns after the person left.
const LEAVING: Duration = Duration::from_secs(4);

/// What an arbora without a sign-in gives to the person whose machine it runs on.
fn own_secret(here: &Surroundings, base: &Url) -> Option<String> {
    let port = is_here(base).then(|| base.port_or_known_default())??;
    local_secret(here.access.as_deref()?, port)
}

fn kept(here: &Surroundings, base: &Url) -> Keeper {
    let kept = |state: &PathBuf| Keeper::kept(state, base, &here.client);
    let kept = here.state.as_ref().and_then(kept);
    kept.or_else(|| own_secret(here, base).map(Keeper::Given))
        .unwrap_or(Keeper::Nobody)
}

/// The kept sign-in for the work without a window, when nothing else says who calls.
// contract: TUIG-RUNTIME-R032.2
pub fn sign_in_for(endpoint: &str) -> Option<Keeper> {
    let here = surroundings();
    match kept(&here, &address(endpoint).ok()?) {
        Keeper::Nobody => None,
        keeper => Some(keeper),
    }
}

fn access(endpoint: &str, here: &Surroundings) -> Result<Access, &'static str> {
    let base = address(endpoint)?;
    let (token, mode) = caller_credential()?;
    let keeper = match (token, mode) {
        (Some(_), AuthMode::None) => {
            return Err("Anonymous mode cannot use a caller credential");
        }
        (Some(token), AuthMode::Bearer) => Keeper::Given(token),
        (None, AuthMode::None) => Keeper::Nobody,
        // An arbora without a sign-in says nothing against it; another one asks for it.
        (None, AuthMode::Bearer) => kept(here, &base),
    };
    let http = client(&base, here.operator_ca.as_deref())?;
    Ok(Access::new(base, http, keeper))
}

// contract: TUIG-RUNTIME-R032
pub async fn sign(endpoint: &str, wanted: SignIn) -> Result<(), String> {
    let here = surroundings();
    let state = here.state.as_deref();
    let state = state.ok_or("There is no home folder to keep the sign-in in")?;
    if wanted == SignIn::Out {
        let known = sign_in::sign_out(endpoint, &here.client, state)?;
        println!(
            "{}",
            if known {
                "Signed out."
            } else {
                "There was no sign-in."
            }
        );
        return Ok(());
    }
    let show = |page: &str| {
        println!("Open this address in the browser of this machine and sign in:\n\n{page}\n");
    };
    sign_in::sign_in(
        endpoint,
        &here.client,
        state,
        here.operator_ca.as_deref(),
        show,
    )
    .await?;
    println!("You are signed in. Start with: tuig");
    Ok(())
}

// contract: TUIG-RUNTIME-R029
pub async fn run(
    endpoint: &str,
    wanted: cli::Window,
    themes: ThemeSelection,
) -> Result<(), String> {
    let here = surroundings();
    let access = Arc::new(access(endpoint, &here)?);
    let folder = match wanted.folder {
        Some(folder) => folder,
        None => std::env::current_dir()
            .and_then(std::fs::canonicalize)
            .map_err(|_| "Cannot find the current folder")?,
    };
    let (wishes, wished) = mpsc::channel(64);
    let (told, news) = mpsc::channel(256);
    let connection = tokio::spawn(serve(Carrier::Http(access.clone()), wished, told));
    let mut window = Window::new(Some(access.address()));
    window.quiet = here.less_motion;
    window.home = here.home;
    let deeds = window.begin(&folder, wanted.prompt, wanted.resume);
    for deed in deeds {
        if let Deed::Ask(wish) = deed {
            let _ = wishes.send(wish).await;
        }
    }
    let mut desk = Desk::new(window, Some(access), wishes, themes);
    desk.has_screen = here.has_screen;
    desk.run(Errand::Bypass);
    let shown = if wanted.pipe {
        crate::pipe::show(&mut desk, news).await
    } else {
        desk.show(news).await
    };
    let shown = shown.map_err(str::to_owned);
    let lost = desk.window.lost.take();
    // The connection ends with the last wish, and with it the turns of this window.
    drop(desk);
    let ending = connection.abort_handle();
    if timeout(LEAVING, connection).await.is_err() {
        ending.abort();
    }
    shown.and(lost.map_or(Ok(()), Err))
}
