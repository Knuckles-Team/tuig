use std::{env, ffi::OsString, process::ExitCode};
use tuig_native::{
    one_shot::{self, OneShotRequest},
    workstream,
};

mod cli;
#[cfg(unix)]
mod desk;
mod headless;
mod launch;
mod local_runtime;
#[cfg(unix)]
mod local_terminal;
#[cfg(unix)]
mod local_work;
#[cfg(unix)]
mod pipe;
mod presentation;
#[cfg(unix)]
mod remote_work;
use launch::{caller_credential, launch_targets, remote_client, require_credential};
use tuig_native::{ArboraClient, AuthMode};

#[cfg(unix)]
type Kept = tuig_native::sign_in::Keeper;
#[cfg(not(unix))]
type Kept = std::convert::Infallible;

const CLI_HELP: &str = "Tuig: native Arbora terminal

Usage: tuig [FOLDER] [--prompt TEXT | --resume]
       tuig --sign-in | --sign-out
       tuig --headless [--continue CONTEXT_ID] --prompt TEXT
       tuig --headless --observe-task TASK_ID
       tuig --local-runtime --local-model PROVIDER:MODEL [--workspace-root PATH] [--prompt TEXT]
       tuig --local-runtime --local-model PROVIDER:MODEL --headless --prompt TEXT
       tuig --one-shot < REQUEST.json
       tuig --pipe [FOLDER] [--prompt TEXT | --resume]
       tuig --help

With no arguments, tuig opens a conversation about the current folder at the running Arbora.
The agent works in this folder of this machine, and each change and command asks you first.

Options:
  FOLDER                  Work in this folder instead of the current one.
  --prompt TEXT           Say this first (1..65536 bytes).
  --resume                Go on with the newest conversation of the folder.
  --sign-in               Sign in with your browser. The sign-in is kept and renewed for you.
  --sign-out              Forget the sign-in on this machine.
  --headless              Print unary snapshots without opening a terminal.
                          Requires --prompt or --observe-task.
  --continue CONTEXT_ID   Continue an advertised durable context with --headless --prompt.
  --observe-task TASK_ID  Print the state of an existing task until it ends.
  --one-shot              Submit one governed tool task read as a JSON object from standard
                          input: operation, parameters, optional idempotency_key and
                          preapproval_ref. Prints its lifecycle and evidence.
  --pipe                  Give the window to another program: its state as JSON lines on
                          standard output, what the person does on standard input.
  --local-runtime         Spawn internal arbora-acp (POSIX) instead of a running Arbora.
  --local-model VALUE     Provider:model for explicit local runtime only.
  --workspace-root PATH   Directory the local session opens in (default: current directory).
  -h, --help              Print this help without connecting or opening a terminal.

In the window: Enter sends, Alt+Enter adds a line, / shows every action, @ names a file.
F1 shows every key. The mouse reaches the same actions.
--prompt and --observe-task cannot be combined with each other or AGENT_TASK_ID.

Environment:
  AGENT_URL                        Endpoint (default: http://localhost:8000).
  AGENT_BEARER_TOKEN               Caller credential in place of a kept sign-in.
  AGENT_AUTH_MODE                  bearer (default), or none for local loopback.
  AGENT_SIGN_IN_CLIENT             Client of the sign-in (default: arbora-terminal).
  AGENT_WORKSTREAM                 Attach a local coding session to the workstream.
  AGENT_TASK_ID                    Existing task to print; does not resume chat.
  AGENT_SUBMISSION_TIMEOUT_SECONDS Submission timeout, 1..900 (default: 300).
  AGENT_INCLUDE_COMMITTED_EVENT    Include committed event reads: true or false.
  AGENT_THEME                      canopy (default), canopy-light, tokyo-night, nord, gruvbox
                                   or textual-light.
  AGENT_REDUCED_MOTION             Nonempty value keeps every sign still.
  AGENT_TLS_CA_FILE                PEM file of an operator CA, trusted beside the bundled roots.
  NO_COLOR                         Nonempty value disables theme colors.
  COLORTERM                        truecolor or 24bit gives the exact colors.

Remote access requires TLS. Anonymous loopback mode rejects bearer credentials.
Headless exits nonzero on input/auth required, failed, canceled or rejected tasks.
Headless observation is bounded to four hours and never cancels backend work.
Local ACP requires a separately installed compatible Arbora/AU backend.
A local conversation is not kept after you leave.
Legacy --override, --bg, --model and --session are unsupported.
";

#[tokio::main(flavor = "multi_thread", worker_threads = 2)]
async fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).collect();
    if help_requested(&args) {
        print!("{CLI_HELP}");
        return ExitCode::SUCCESS;
    }
    let result = launch_app(args).await;
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            report_error(&error);
            ExitCode::FAILURE
        }
    }
}

fn help_requested(args: &[OsString]) -> bool {
    matches!(args, [flag] if flag == "--help" || flag == "-h")
}

async fn read_one_shot_request() -> Result<Vec<u8>, &'static str> {
    use std::io::Read;
    tokio::task::spawn_blocking(|| {
        let mut input = Vec::new();
        std::io::stdin()
            .take(one_shot::MAX_REQUEST_BYTES as u64 + 1)
            .read_to_end(&mut input)
            .map(|_| input)
    })
    .await
    .map_err(|_| "Cannot read the one-shot request")?
    .map_err(|_| "Cannot read the one-shot request")
}

// contract: TUIG-RUNTIME-R002.8.3
async fn run_one_shot(endpoint: &str) -> Result<(), String> {
    if env::var_os("AGENT_TASK_ID").is_some() {
        return Err("--one-shot cannot be combined with AGENT_TASK_ID".to_owned());
    }
    let (token, auth_mode) = caller_credential()?;
    let kept = kept_sign_in(endpoint, token.as_deref(), auth_mode);
    require_credential(
        true,
        token.is_some() || kept.is_some(),
        auth_mode,
        "Submission requires a caller credential",
    )?;
    let request = OneShotRequest::parse(&read_one_shot_request().await?)?;
    let client = printing_client(endpoint, token.as_deref(), auth_mode, kept).await?;
    headless::one_shot(&client, &request).await
}

/// Run the local coding session, attached to the caller's workstream when
/// `AGENT_WORKSTREAM` is set and `AGENT_URL` names an Arbora. A refused or unserved attach never blocks it.
async fn run_local(mut local: local_runtime::Options) -> Result<(), String> {
    let credential = caller_credential().ok();
    let client = env::var_os("AGENT_WORKSTREAM")
        .filter(|_| !local.headless)
        .and_then(|_| env::var("AGENT_URL").ok())
        .zip(credential)
        .and_then(|(endpoint, (token, mode))| {
            remote_client(&endpoint, token.as_deref(), mode).ok()
        });
    let root = local
        .root
        .clone()
        .or_else(|| {
            env::current_dir()
                .ok()
                .map(|dir| dir.to_string_lossy().into_owned())
        })
        .unwrap_or_default();
    let (stream, context) = workstream::attach_optional(client.as_ref(), &root).await;
    local.context = context;
    let result = local_runtime::run(local, launch::themes()).await;
    let notice = workstream::close_optional(client.as_ref(), stream).await;
    if !notice.is_empty() {
        report_error(&notice);
    }
    result
}

/// The address of the running arbora that this start works with.
fn endpoint() -> String {
    env::var("AGENT_URL").unwrap_or_else(|_| "http://localhost:8000".to_owned())
}

#[cfg(unix)]
async fn run_window(window: cli::Window) -> Result<(), String> {
    remote_work::run(&endpoint(), window, launch::themes()).await
}

#[cfg(not(unix))]
async fn run_window(_window: cli::Window) -> Result<(), String> {
    Err("The window currently requires a POSIX host".to_owned())
}

#[cfg(unix)]
async fn run_sign_in(wanted: cli::SignIn) -> Result<(), String> {
    remote_work::sign(&endpoint(), wanted).await
}

#[cfg(not(unix))]
async fn run_sign_in(_wanted: cli::SignIn) -> Result<(), String> {
    Err("The sign-in currently requires a POSIX host".to_owned())
}

async fn launch_app(args: Vec<OsString>) -> Result<(), String> {
    if let Some(local) = local_runtime::options(&args)? {
        if env::var_os("AGENT_TASK_ID").is_some() {
            return Err("Local runtime cannot be combined with AGENT_TASK_ID".to_owned());
        }
        return run_local(local).await;
    }
    if cli::one_shot(&args)? {
        return run_one_shot(&endpoint()).await;
    }
    if let Some(wanted) = cli::sign_in(&args)? {
        return run_sign_in(wanted).await;
    }
    launch_remote(&args).await
}

/// Who calls without a window: a credential from the environment wins over the kept sign-in.
#[cfg(unix)]
fn kept_sign_in(endpoint: &str, token: Option<&str>, mode: AuthMode) -> Option<Kept> {
    (token.is_none() && mode == AuthMode::Bearer)
        .then(|| remote_work::sign_in_for(endpoint))
        .flatten()
}

#[cfg(not(unix))]
fn kept_sign_in(_endpoint: &str, _token: Option<&str>, _mode: AuthMode) -> Option<Kept> {
    None
}

#[cfg(unix)]
async fn printing_client(
    endpoint: &str,
    token: Option<&str>,
    mode: AuthMode,
    kept: Option<Kept>,
) -> Result<ArboraClient, String> {
    match kept {
        Some(keeper) => launch::signed_client(endpoint, keeper).await,
        None => Ok(remote_client(endpoint, token, mode)?),
    }
}

#[cfg(not(unix))]
async fn printing_client(
    endpoint: &str,
    token: Option<&str>,
    mode: AuthMode,
    _kept: Option<Kept>,
) -> Result<ArboraClient, String> {
    Ok(remote_client(endpoint, token, mode)?)
}

/// Open the window, or print one task without it.
async fn launch_remote(args: &[OsString]) -> Result<(), String> {
    let (headless, args) = cli::arguments(args)?;
    let printed = headless || cli::is_about_a_task(&args) || env::var_os("AGENT_TASK_ID").is_some();
    if !printed {
        return run_window(cli::window(&args)?).await;
    }
    let (token, auth_mode) = caller_credential()?;
    let kept = kept_sign_in(&endpoint(), token.as_deref(), auth_mode);
    let known = token.is_some() || kept.is_some();
    let (task_id, submission) = launch_targets(&args, known, auth_mode)?;
    let client = printing_client(&endpoint(), token.as_deref(), auth_mode, kept).await?;
    headless::run(&client, task_id.as_deref(), submission.as_ref()).await
}

fn report_error(error: &str) {
    #[cfg(unix)]
    {
        write_error(std::io::stderr(), error);
    }
    #[cfg(not(unix))]
    {
        use std::io::Write;
        let _ = writeln!(std::io::stderr(), "{error}");
    }
}

#[cfg(unix)]
fn write_error(output: impl std::os::fd::AsFd, error: &str) {
    if let Ok(flags) = rustix::fs::fcntl_getfl(&output)
        && rustix::fs::fcntl_setfl(&output, flags | rustix::fs::OFlags::NONBLOCK).is_ok()
    {
        let _ = rustix::io::write(&output, format!("{error}\n").as_bytes());
        let _ = rustix::fs::fcntl_setfl(&output, flags);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn error_reporting_does_not_block_and_restores_flags() {
        let (output, _reader) = std::os::unix::net::UnixStream::pair().unwrap();
        let flags = rustix::fs::fcntl_getfl(&output).unwrap();
        output.set_nonblocking(true).unwrap();
        while rustix::io::write(&output, &[0; 4096]).is_ok() {}
        rustix::fs::fcntl_setfl(&output, flags).unwrap();
        super::write_error(&output, "Cannot draw terminal");
        assert_eq!(rustix::fs::fcntl_getfl(&output).unwrap(), flags);
    }
}
