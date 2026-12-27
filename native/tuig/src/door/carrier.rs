//! How the frames of a conversation travel: a pipe to a local backend, or HTTP to arbora.
use super::access::Access;
use super::wire::MAX_FRAME_BYTES;
use reqwest::{Method, Response, StatusCode};
use serde_json::{Value, json};
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{
    AsyncBufReadExt, AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, BufReader, DuplexStream,
    ReadHalf, WriteHalf,
};

pub type Reader = Box<dyn AsyncRead + Unpin + Send + Sync>;
pub type Writer = Box<dyn AsyncWrite + Unpin + Send + Sync>;

const PIPE_BYTES: usize = 64 * 1024;
/// How long one message has to reach arbora.
const SENDING: Duration = Duration::from_secs(30);

/// Why there is no connection now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Broken {
    pub why: String,
    /// Whether it helps to try again without the person.
    pub again: bool,
}

impl Broken {
    pub fn soon(why: impl Into<String>) -> Self {
        let (why, again) = (why.into(), true);
        Self { why, again }
    }

    pub fn over(why: impl Into<String>) -> Self {
        let (why, again) = (why.into(), false);
        Self { why, again }
    }
}

/// A connection that can be made more than once, or only once.
pub enum Carrier {
    /// The pipe to a process of this window; it ends with the process.
    Pipe(Option<(Reader, Writer)>),
    Http(Arc<Access>),
}

impl Carrier {
    pub fn pipe(
        reader: impl AsyncRead + Unpin + Send + Sync + 'static,
        writer: impl AsyncWrite + Unpin + Send + Sync + 'static,
    ) -> Self {
        Self::Pipe(Some((Box::new(reader), Box::new(writer))))
    }

    /// Whether conversations go on over a new connection.
    pub fn comes_back(&self) -> bool {
        matches!(self, Self::Http(_))
    }

    /// Whether a message should go out only so that the sign-in stays fresh.
    pub fn wants_sign_of_life(&self) -> bool {
        matches!(self, Self::Http(access) if access.is_stale())
    }

    pub async fn open(&mut self) -> Result<(Reader, Writer), Broken> {
        match self {
            Self::Pipe(pipe) => pipe
                .take()
                .ok_or_else(|| Broken::over("The local Arbora has ended")),
            Self::Http(access) => over_http(access.clone()).await,
        }
    }
}

/// One connection at arbora: a stream of events for what it says, a request for each answer.
async fn over_http(access: Arc<Access>) -> Result<(Reader, Writer), Broken> {
    let made = access.send(Method::POST, "/api/acp/connections", None, Some(SENDING));
    let made = refused_as_broken(&access, made.await?).await?;
    let about: Value = made
        .json()
        .await
        .map_err(|_| Broken::soon("Arbora gave no connection"))?;
    let id = about["connectionId"].as_str().unwrap_or_default();
    if id.is_empty() || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return Err(Broken::over("Arbora gave no connection"));
    }
    let path = format!("/api/acp/connections/{id}");
    let events = access.send(Method::GET, &path, None, None).await?;
    let events = refused_as_broken(&access, events).await?;
    let (here, there) = tokio::io::duplex(PIPE_BYTES);
    let (reader, writer) = tokio::io::split(here);
    let (outgoing, incoming) = tokio::io::split(there);
    let (events_gone, gone) = tokio::sync::oneshot::channel();
    let incoming = Arc::new(tokio::sync::Mutex::new(incoming));
    let shown = incoming.clone();
    tokio::spawn(async move {
        receive(events, &shown).await;
        // The end of the stream ends both ways, also while nothing is sent.
        let _ = shown.lock().await.shutdown().await;
        let _ = events_gone.send(());
    });
    tokio::spawn(async move {
        tokio::select! {
            () = send_all(&access, &path, outgoing, &incoming) => {
                // The window leaves by its own word, so its turns end with it.
                let _ = access.send(Method::DELETE, &path, None, Some(Duration::from_secs(2))).await;
            }
            _ = gone => {}
        }
        let _ = incoming.lock().await.shutdown().await;
    });
    Ok((Box::new(reader), Box::new(writer)))
}

type Incoming = tokio::sync::Mutex<WriteHalf<DuplexStream>>;

/// Hand on the data of each event as one line.
async fn receive(mut events: Response, pipe: &Incoming) {
    let mut held: Vec<u8> = Vec::new();
    while let Ok(Some(chunk)) = events.chunk().await {
        held.extend_from_slice(&chunk);
        let Some(end) = held.iter().rposition(|byte| *byte == b'\n') else {
            if held.len() > MAX_FRAME_BYTES {
                return;
            }
            continue;
        };
        let rest = held.split_off(end + 1);
        for line in held.split(|byte| *byte == b'\n') {
            if let Some(data) = line.strip_prefix(b"data:") {
                let frame = data.trim_ascii();
                let mut pipe = pipe.lock().await;
                let written = async {
                    pipe.write_all(frame).await?;
                    pipe.write_all(b"\n").await?;
                    pipe.flush().await
                };
                if written.await.is_err() {
                    return;
                }
            }
        }
        held = rest;
    }
}

/// Send each frame by itself and in order, until the window closes the pipe.
async fn send_all(
    access: &Arc<Access>,
    path: &str,
    outgoing: ReadHalf<DuplexStream>,
    incoming: &Incoming,
) {
    let mut lines = BufReader::new(outgoing);
    let mut frame = Vec::new();
    loop {
        frame.clear();
        let limit = MAX_FRAME_BYTES as u64 + 1;
        match (&mut lines).take(limit).read_until(b'\n', &mut frame).await {
            Ok(1..) if frame.last() == Some(&b'\n') => frame.pop(),
            _ => return,
        };
        let sent = access
            .send(Method::POST, path, Some(frame.clone()), Some(SENDING))
            .await;
        match sent {
            Ok(answer) if answer.status().is_success() => {}
            Ok(answer) => {
                let status = answer.status();
                let said = answer.json::<Value>().await.unwrap_or_default();
                if !told(access, path, &frame, &said, incoming).await || is_final(status) {
                    broken(incoming, &said).await;
                    return;
                }
            }
            Err(why) => {
                broken(incoming, &json!({"message": why.why})).await;
                return;
            }
        }
    }
}

fn is_final(status: StatusCode) -> bool {
    matches!(
        status,
        StatusCode::UNAUTHORIZED
            | StatusCode::FORBIDDEN
            | StatusCode::NOT_FOUND
            | StatusCode::GONE
            | StatusCode::CONFLICT
    )
}

/// Say to the one who waits for this frame that it did not arrive; false ends the connection.
async fn told(
    access: &Arc<Access>,
    path: &str,
    frame: &[u8],
    said: &Value,
    incoming: &Incoming,
) -> bool {
    let reason = said["error"].as_str().unwrap_or_default();
    if reason != "frame_limit" {
        // An answer that arbora does not wait for any more changes nothing.
        return matches!(reason, "unexpected_response" | "duplicate_request");
    }
    let sent: Value = serde_json::from_slice(frame).unwrap_or_default();
    let data = json!({"reason": "REQUEST_LIMIT", "setting": said["setting"]});
    let error = json!({"code": -32001, "message": "REQUEST_LIMIT", "data": data});
    let answer = json!({"jsonrpc": "2.0", "id": sent["id"], "error": error});
    if sent.get("method").is_some() {
        let line = format!("{answer}\n");
        return incoming
            .lock()
            .await
            .write_all(line.as_bytes())
            .await
            .is_ok();
    }
    let body = answer.to_string().into_bytes();
    let sent = access.send(Method::POST, path, Some(body), Some(SENDING));
    sent.await.is_ok_and(|answer| answer.status().is_success())
}

/// The words of arbora about the end, as if they had come with the stream.
async fn broken(incoming: &Incoming, said: &Value) {
    let reason = said["error"].as_str().unwrap_or("connection_closed");
    let params = json!({"reason": reason, "message": said["message"], "setting": said["setting"]});
    let notice = json!({"jsonrpc": "2.0", "method": "_connection/ended", "params": params});
    let line = format!("{notice}\n");
    let _ = incoming.lock().await.write_all(line.as_bytes()).await;
}

/// The answer, or why arbora gave none, in words that help.
async fn refused_as_broken(access: &Access, answer: Response) -> Result<Response, Broken> {
    let status = answer.status();
    if status.is_success() {
        return Ok(answer);
    }
    let said = answer.json::<Value>().await.unwrap_or_default();
    let reason = said["error"].as_str().unwrap_or_default().to_owned();
    let setting = said["setting"].as_str().unwrap_or_default();
    Err(match (status, reason.as_str()) {
        (StatusCode::UNAUTHORIZED, _) => Broken::over(access.sign_in_words()),
        (StatusCode::FORBIDDEN, _) => {
            Broken::over("This account may not start its own work at this Arbora")
        }
        (StatusCode::NOT_FOUND, _) => Broken::over(format!(
            "{} does not serve work in a folder. A newer Arbora does",
            access.address()
        )),
        (_, "coding_door_not_composed" | "chat_adapter_unavailable") => {
            Broken::over("This Arbora does not serve work in a folder")
        }
        (_, "host rejected") => Broken::over(format!(
            "Arbora does not serve under {}. Its setting MCP_ALLOWED_HOSTS names the addresses",
            access.address()
        )),
        (StatusCode::TOO_MANY_REQUESTS, _) => Broken::soon(format!(
            "Too many windows are connected. The setting {setting} in Arbora raises it"
        )),
        _ => Broken::soon(format!("Arbora answered with {}", status.as_u16())),
    })
}
