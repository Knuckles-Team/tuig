use crate::presentation::ThemeSelection;
use std::ffi::OsString;
#[cfg(unix)]
use std::{path::PathBuf, process::Stdio, time::Duration};
#[cfg(unix)]
use tokio::{process::Command, time::timeout};
#[cfg(unix)]
use tuig_native::acp::{TextClient, completed};

pub struct Options {
    pub model: String,
    pub root: Option<String>,
    pub prompt: Option<String>,
    pub headless: bool,
    /// Workstream context shown above the first prompt of an interactive session.
    pub context: Option<String>,
}

// contract: TUIG-RUNTIME-R011.14
// contract: TUIG-RUNTIME-R011.9
pub fn options(args: &[OsString]) -> Result<Option<Options>, &'static str> {
    let mut flags = LocalArgs::default();
    let mut index = 0;
    while index < args.len() {
        flags.next(args, &mut index);
    }
    if !flags.local {
        return Ok(None);
    }
    if flags.other {
        return Err(
            "Local runtime accepts --local-model PROVIDER:MODEL, optional --workspace-root PATH, optional --prompt TEXT and --headless only",
        );
    }
    let model = flags
        .model
        .filter(|value| model_shape_ok(value))
        .ok_or("Local runtime requires --local-model PROVIDER:MODEL")?;
    if flags
        .prompt
        .as_ref()
        .is_some_and(|text| prompt_shape_bad(text))
        || (flags.headless && flags.prompt.is_none())
    {
        return Err("Local runtime requires --prompt TEXT (1..16384 bytes) in headless mode");
    }
    Ok(Some(Options {
        model,
        root: flags.root,
        prompt: flags.prompt,
        headless: flags.headless,
        context: None,
    }))
}

#[derive(Default)]
struct LocalArgs {
    local: bool,
    headless: bool,
    model: Option<String>,
    prompt: Option<String>,
    root: Option<String>,
    other: bool,
}

impl LocalArgs {
    fn next(&mut self, args: &[OsString], index: &mut usize) {
        match args[*index].to_str() {
            Some("--local-runtime") if !self.local => self.local = true,
            Some("--headless") if !self.headless => self.headless = true,
            Some("--local-model") | Some("--prompt") | Some("--workspace-root") => {
                self.value_flag(args, index)
            }
            Some("--observe-task") => {
                self.other = true;
                *index += 1;
            }
            _ => self.other = true,
        }
        *index += 1;
    }

    fn value_flag(&mut self, args: &[OsString], index: &mut usize) {
        let flag = args[*index].to_str();
        *index += 1;
        let value = args.get(*index).and_then(|arg| arg.to_str());
        let target = match flag {
            Some("--local-model") => &mut self.model,
            Some("--workspace-root") => &mut self.root,
            _ => &mut self.prompt,
        };
        if target.is_some() || value.is_none() {
            self.other = true;
        }
        *target = value.map(str::to_owned);
    }
}

fn model_shape_ok(value: &str) -> bool {
    value.len() <= 512
        && !value.chars().any(char::is_whitespace)
        && value
            .split_once(':')
            .is_some_and(|(provider, name)| !provider.is_empty() && !name.is_empty())
        && !value.starts_with('-')
}

fn prompt_shape_bad(text: &str) -> bool {
    text.trim().is_empty() || text.len() > 16_384
}

#[cfg(unix)]
pub(super) struct Output {
    stdout: std::io::Stdout,
    flags: rustix::fs::OFlags,
}

#[cfg(unix)]
impl Output {
    pub(super) fn new() -> Result<Self, &'static str> {
        let stdout = std::io::stdout();
        let flags = rustix::fs::fcntl_getfl(&stdout).map_err(|_| "Cannot inspect ACP output")?;
        rustix::fs::fcntl_setfl(&stdout, flags | rustix::fs::OFlags::NONBLOCK)
            .map_err(|_| "Cannot make ACP output cancelable")?;
        Ok(Self { stdout, flags })
    }

    async fn write(&self, text: &str) -> Result<(), &'static str> {
        let safe = tuig_native::task_output::terminal_text(text);
        let mut remaining = safe.as_bytes();
        while !remaining.is_empty() {
            match rustix::io::write(&self.stdout, remaining) {
                Ok(0) => return Err("ACP output closed"),
                Ok(count) => remaining = &remaining[count..],
                Err(rustix::io::Errno::AGAIN | rustix::io::Errno::INTR) => {
                    tokio::time::sleep(Duration::from_millis(10)).await;
                }
                Err(_) => return Err("Cannot write ACP output"),
            }
        }
        Ok(())
    }
}

#[cfg(unix)]
impl Drop for Output {
    fn drop(&mut self) {
        // Restore the inherited file description even after a canceled write.
        let _ = rustix::fs::fcntl_setfl(&self.stdout, self.flags);
    }
}

#[cfg(not(unix))]
pub async fn run(_options: Options, _themes: ThemeSelection) -> Result<(), String> {
    Err("Local ACP runtime currently requires a POSIX host".to_owned())
}

#[cfg(unix)]
fn backend_executable() -> Result<PathBuf, &'static str> {
    let executable = std::env::current_exe()
        .and_then(std::fs::canonicalize)
        .map_err(|_| "Cannot resolve installed tuig executable")?;
    let candidate = executable
        .parent()
        .ok_or("Cannot resolve installed tuig directory")?
        .join("arbora-acp");
    match std::fs::symlink_metadata(&candidate) {
        Ok(_) => Ok(candidate),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            Ok(PathBuf::from("arbora-acp"))
        }
        Err(_) => Err("Cannot inspect installed Arbora local runtime"),
    }
}

// contract: TUIG-RUNTIME-R011.14
#[cfg(unix)]
pub async fn run(options: Options, themes: ThemeSelection) -> Result<(), String> {
    if !options.headless {
        return crate::local_work::run(options, themes).await;
    }
    let output = Output::new()?;
    let (mut child, mut client, cwd) = spawn_backend(&options.model, options.root.as_deref())?;
    let prompt = options.prompt.as_deref().ok_or("Missing local prompt")?;
    let result = tokio::select! {
        biased;
        _ = tokio::signal::ctrl_c() => Err("Local ACP interrupted; cancellation requested"),
        result = timeout(
            Duration::from_secs(330),
            headless_exchange(&mut client, &cwd, prompt, &output),
        ) => {
            result.unwrap_or(Err("Local ACP turn timed out; cancellation requested"))
        }
    };
    let turn = match result {
        Ok(value) => completed(&value),
        Err(error) => {
            drain_cancel(&mut client).await;
            Err(error)
        }
    };
    Ok(finish_backend(client, &mut child, turn).await?)
}

#[cfg(unix)]
async fn headless_exchange(
    client: &mut LocalClient,
    cwd: &str,
    prompt: &str,
    output: &Output,
) -> Result<serde_json::Value, &'static str> {
    timeout(Duration::from_secs(30), client.initialize(cwd))
        .await
        .map_err(|_| "Local ACP initialization timed out")??;
    client.prompt(prompt).await?;
    client
        .response(3, async |text| output.write(text).await)
        .await
}

#[cfg(unix)]
async fn drain_cancel(client: &mut LocalClient) {
    // A cancel notification is not an acknowledgement. Drain briefly, then reap.
    let _ = timeout(Duration::from_secs(5), async {
        client.cancel().await?;
        client.response(3, async |_| Ok(())).await
    })
    .await;
}

#[cfg(unix)]
pub(super) type LocalClient = TextClient<tokio::process::ChildStdout, tokio::process::ChildStdin>;

#[cfg(unix)]
pub(super) fn spawn_backend(
    model: &str,
    workspace_root: Option<&str>,
) -> Result<(tokio::process::Child, LocalClient, String), &'static str> {
    let (mut child, cwd) = spawn_process(model, workspace_root)?;
    let stdout = child.stdout.take().ok_or("Missing ACP output pipe")?;
    let stdin = child.stdin.take().ok_or("Missing ACP input pipe")?;
    Ok((child, TextClient::new(stdout, stdin), cwd))
}

/// Start the local Arbora for one folder, and name the folder.
#[cfg(unix)]
pub(super) fn spawn_process(
    model: &str,
    workspace_root: Option<&str>,
) -> Result<(tokio::process::Child, String), &'static str> {
    let root = match workspace_root {
        Some(path) => std::fs::canonicalize(path)
            .ok()
            .filter(|resolved| resolved.is_dir())
            .ok_or("Workspace root must be an existing directory")?,
        None => std::env::current_dir()
            .and_then(std::fs::canonicalize)
            .map_err(|_| "Cannot resolve local workspace")?,
    };
    let cwd = root
        .to_str()
        .ok_or("Local workspace must be valid Unicode")?;
    let child = Command::new(backend_executable()?)
        .args(["--local", "--model", model, "--workspace-root", cwd])
        .current_dir(&root)
        .env_remove("AGENT_BEARER_TOKEN")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .map_err(|_| "Cannot start arbora-acp; install the compatible Arbora local runtime")?;
    Ok((child, cwd.to_owned()))
}

#[cfg(unix)]
pub(super) async fn finish_backend(
    mut client: LocalClient,
    child: &mut tokio::process::Child,
    turn: Result<(), &'static str>,
) -> Result<(), &'static str> {
    let closed = timeout(Duration::from_secs(2), client.close())
        .await
        .unwrap_or(Err("Local ACP close timed out"));
    drop(client);
    let status = match timeout(Duration::from_secs(2), child.wait()).await {
        Ok(result) => result.map_err(|_| "Cannot reap owned ACP backend")?,
        Err(_) => {
            child
                .kill()
                .await
                .map_err(|_| "Cannot stop owned ACP backend")?;
            child
                .wait()
                .await
                .map_err(|_| "Cannot reap owned ACP backend")?
        }
    };
    if turn.is_ok() && !status.success() {
        return Err("Owned ACP backend did not exit successfully");
    }
    turn.and(closed)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn args(values: &[&str]) -> Vec<OsString> {
        values.iter().map(OsString::from).collect()
    }

    // spec: TUIG-RUNTIME-R011.14
    #[test]
    fn interactive_local_options_keep_headless_prompt_requirement() {
        let interactive = options(&args(&["--local-runtime", "--local-model", "test:model"]))
            .unwrap()
            .unwrap();
        assert!(!interactive.headless);
        assert!(interactive.prompt.is_none());
        assert!(
            options(&args(&[
                "--local-runtime",
                "--local-model",
                "test:model",
                "--headless"
            ]))
            .is_err()
        );
    }

    // spec: TUIG-RUNTIME-R011.9
    #[test]
    fn workspace_root_is_a_value_flag_of_the_local_runtime_only() {
        let parsed = options(&args(&[
            "--local-runtime",
            "--local-model",
            "test:model",
            "--workspace-root",
            "--headless",
        ]))
        .unwrap()
        .unwrap();
        assert_eq!(parsed.root.as_deref(), Some("--headless"));
        let default = options(&args(&["--local-runtime", "--local-model", "test:model"]))
            .unwrap()
            .unwrap();
        assert!(default.root.is_none());
        for values in [
            vec![
                "--local-runtime",
                "--local-model",
                "test:model",
                "--workspace-root",
            ],
            vec![
                "--local-runtime",
                "--local-model",
                "test:model",
                "--workspace-root",
                "/a",
                "--workspace-root",
                "/b",
            ],
        ] {
            assert!(options(&args(&values)).is_err());
        }
        assert!(
            options(&args(&["--workspace-root", "/a"]))
                .unwrap()
                .is_none()
        );
    }

    // spec: TUIG-RUNTIME-R011.14
    #[test]
    fn explicit_local_mode_does_not_capture_prompt_data_or_central_mode() {
        assert!(
            options(&args(&["--prompt", "--local-runtime"]))
                .unwrap()
                .is_none()
        );
        assert!(
            options(&args(&["--headless", "--prompt", "text"]))
                .unwrap()
                .is_none()
        );
        assert!(
            options(&args(&["--observe-task", "--local-runtime"]))
                .unwrap()
                .is_none()
        );
        let parsed = options(&args(&[
            "--local-runtime",
            "--headless",
            "--local-model",
            "test:model",
            "--prompt",
            "--headless",
        ]))
        .unwrap()
        .unwrap();
        assert_eq!(parsed.prompt.as_deref(), Some("--headless"));
        assert_eq!(parsed.model, "test:model");
        for values in [
            vec!["--local-runtime"],
            vec![
                "--local-runtime",
                "--headless",
                "--local-model",
                "test:model",
                "--prompt",
                "x",
                "--override",
            ],
            vec![
                "--local-runtime",
                "--headless",
                "--local-model",
                "test:model",
                "--prompt",
                "x",
                "--observe-task",
                "task",
            ],
            vec![
                "--local-runtime",
                "--headless",
                "--local-model",
                "bad",
                "--prompt",
                "x",
            ],
            vec![
                "--local-runtime",
                "--headless",
                "--local-model",
                "test:model",
                "--prompt",
                "x",
                "--local-runtime",
            ],
        ] {
            assert!(options(&args(&values)).is_err());
        }
    }
}
