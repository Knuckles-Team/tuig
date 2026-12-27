//! One command of the person's folder: its output, its end, and all that it started.
use super::place::Refused;
use rustix::process::{Pid, Signal, kill_process_group, test_kill_process_group};
use serde_json::{Value, json};
use std::collections::VecDeque;
use std::path::Path;
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncReadExt};
use tokio::process::{Child, Command};
use tokio::sync::watch;

/// How long a command can finish by itself after it was asked to end.
const GRACE: Duration = Duration::from_secs(1);
/// How long output is still read after the command itself has ended.
const DRAIN: Duration = Duration::from_millis(300);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Exit {
    pub code: Option<i32>,
    pub signal: Option<i32>,
}

impl Exit {
    pub fn to_json(self) -> Value {
        json!({"exitCode": self.code, "signal": self.signal.map(|n| n.to_string())})
    }
}

/// The last bytes of the output, up to a limit.
struct Tail {
    bytes: VecDeque<u8>,
    limit: usize,
    truncated: bool,
}

impl Tail {
    fn push(&mut self, chunk: &[u8]) {
        self.bytes.extend(chunk);
        let over = self.bytes.len().saturating_sub(self.limit);
        if over > 0 {
            self.bytes.drain(..over);
            self.truncated = true;
        }
    }

    fn text(&self) -> String {
        let (one, two) = self.bytes.as_slices();
        let mut bytes = [one, two].concat();
        if self.truncated {
            // The cut can have left the end of a character at the start.
            let start = bytes.iter().position(|byte| byte & 0xc0 != 0x80);
            bytes.drain(..start.unwrap_or(0));
        }
        String::from_utf8_lossy(&bytes).into_owned()
    }
}

/// A command that runs in its own process group; dropping it ends the whole group.
pub struct RunningCommand {
    tail: Arc<Mutex<Tail>>,
    exit: watch::Receiver<Option<Exit>>,
    group: Option<Pid>,
    /// Nothing of the group was left when the command ended; its number is free again.
    over: Arc<AtomicBool>,
    readers: Vec<tokio::task::JoinHandle<()>>,
}

fn held(tail: &Mutex<Tail>) -> MutexGuard<'_, Tail> {
    tail.lock().unwrap_or_else(PoisonError::into_inner)
}

fn process_group(leader: u32) -> Option<Pid> {
    Pid::from_raw(i32::try_from(leader).ok()?)
}

async fn read_into(tail: Arc<Mutex<Tail>>, mut source: impl AsyncRead + Unpin) {
    let mut chunk = vec![0_u8; 8192];
    while let Ok(count @ 1..) = source.read(&mut chunk).await {
        held(&tail).push(&chunk[..count]);
    }
}

impl RunningCommand {
    // contract: TUIG-RUNTIME-R011.16.1
    pub fn start(line: &str, folder: &Path, limit: usize) -> Result<Self, Refused> {
        let mut child = Command::new("sh")
            .arg("-c")
            .arg(line)
            .current_dir(folder)
            // The credential of the person is for this program and not for what the model runs.
            .env_remove("AGENT_BEARER_TOKEN")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .process_group(0)
            .kill_on_drop(true)
            .spawn()
            .map_err(|_| Refused::NotFound)?;
        let tail = Arc::new(Mutex::new(Tail {
            bytes: VecDeque::new(),
            limit: limit.max(1),
            truncated: false,
        }));
        let group = child.id().and_then(process_group);
        let mut readers = Vec::new();
        if let Some(out) = child.stdout.take() {
            readers.push(tokio::spawn(read_into(tail.clone(), out)));
        }
        if let Some(err) = child.stderr.take() {
            readers.push(tokio::spawn(read_into(tail.clone(), err)));
        }
        let open = readers.iter().map(|r| r.abort_handle()).collect();
        let (ended, exit) = watch::channel(None);
        let over = Arc::new(AtomicBool::new(false));
        tokio::spawn(watch_over(child, open, ended, over.clone()));
        Ok(Self {
            tail,
            exit,
            group,
            over,
            readers,
        })
    }

    /// What was printed last, and how the command ended when it has.
    pub fn output(&self) -> Value {
        let tail = held(&self.tail);
        let exit = self.exit.borrow().map(Exit::to_json);
        json!({"output": tail.text(), "truncated": tail.truncated, "exitStatus": exit})
    }

    /// Resolves once the command has ended; it does not hold the command.
    pub fn ended(&self) -> impl Future<Output = Exit> + Send + 'static {
        let mut exit = self.exit.clone();
        async move {
            match exit.wait_for(Option::is_some).await {
                Ok(exit) => exit.unwrap_or_default(),
                Err(_) => Exit::default(),
            }
        }
    }

    /// The process group, while something of it can still run.
    fn open_group(&self) -> Option<Pid> {
        self.group.filter(|_| !self.over.load(Ordering::Acquire))
    }

    /// Ask the whole group to end, and end what does not.
    pub fn kill(&self) {
        let Some(group) = self.open_group() else {
            return;
        };
        let _ = kill_process_group(group, Signal::TERM);
        // The command can be gone while something that it started refuses to end.
        tokio::spawn(async move {
            let gone = async {
                while test_kill_process_group(group).is_ok() {
                    tokio::time::sleep(Duration::from_millis(20)).await;
                }
            };
            if tokio::time::timeout(GRACE, gone).await.is_err() {
                let _ = kill_process_group(group, Signal::KILL);
            }
        });
    }
}

impl Drop for RunningCommand {
    fn drop(&mut self) {
        if let Some(group) = self.open_group() {
            let _ = kill_process_group(group, Signal::KILL);
        }
        for reader in &self.readers {
            reader.abort();
        }
    }
}

/// Tell the end of the command once its last output has been read.
async fn watch_over(
    mut child: Child,
    open: Vec<tokio::task::AbortHandle>,
    ended: watch::Sender<Option<Exit>>,
    over: Arc<AtomicBool>,
) {
    use std::os::unix::process::ExitStatusExt;
    let group = child.id().and_then(process_group);
    let exit = match child.wait().await {
        Ok(status) => Exit {
            code: status.code(),
            signal: status.signal(),
        },
        Err(_) => Exit::default(),
    };
    let left = group.is_some_and(|group| test_kill_process_group(group).is_ok());
    over.store(!left, Ordering::Release);
    let drained = async {
        while !open.iter().all(tokio::task::AbortHandle::is_finished) {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    };
    let _ = tokio::time::timeout(DRAIN, drained).await;
    ended.send_replace(Some(exit));
}
