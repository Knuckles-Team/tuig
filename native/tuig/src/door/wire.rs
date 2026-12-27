//! Bounded newline-framed JSON-RPC, both directions.
use serde_json::{Value, json};
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, BufReader};

/// One frame can carry the old and the new text of a large file.
pub const MAX_FRAME_BYTES: usize = 8 * 1024 * 1024;

/// One message from the other side, sorted by what it wants.
#[derive(Debug, PartialEq)]
pub enum Incoming {
    Reply {
        id: u64,
        result: Result<Value, Refusal>,
    },
    Request {
        id: Value,
        method: String,
        params: Value,
    },
    Note {
        method: String,
        params: Value,
    },
}

/// A typed refusal; `reason` and `setting` come from the error data when it has them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Refusal {
    pub code: i64,
    pub message: String,
    pub reason: Option<String>,
    pub setting: Option<String>,
    pub cause: Option<String>,
    /// What this person can choose instead.
    pub allowed: Vec<String>,
    /// How long to wait before the same is asked again, when that can help.
    pub wait: Option<Duration>,
    /// What waits for the person instead of being done: the plan of the call.
    pub plan: Option<Value>,
}

impl Refusal {
    /// A refusal in the words of this program.
    pub fn said(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            ..Self::default()
        }
    }

    pub fn parse(error: &Value) -> Self {
        let said = |key: &str| error["data"][key].as_str().map(str::to_owned);
        Self {
            code: error["code"].as_i64().unwrap_or_default(),
            message: error["message"].as_str().unwrap_or_default().to_owned(),
            reason: said("reason"),
            setting: said("setting"),
            cause: said("cause"),
            allowed: names(&error["data"]["allowed"]),
            wait: None,
            plan: None,
        }
    }
}

/// The names in a list, without what is no name.
pub fn names(list: &Value) -> Vec<String> {
    let all = list.as_array().into_iter().flatten();
    all.filter_map(Value::as_str).map(str::to_owned).collect()
}

impl Incoming {
    pub fn parse(frame: &[u8]) -> Result<Self, &'static str> {
        let mut value: Value =
            serde_json::from_slice(frame).map_err(|_| "Arbora sent a frame that is no JSON")?;
        if value["jsonrpc"] != "2.0" {
            return Err("Arbora sent a frame of another protocol");
        }
        let params = value["params"].take();
        let id = value["id"].take();
        if let Some(method) = value["method"].as_str() {
            let method = method.to_owned();
            return Ok(if id.is_null() {
                Self::Note { method, params }
            } else {
                Self::Request { id, method, params }
            });
        }
        let id = id.as_u64().ok_or("Arbora answered without an identifier")?;
        let result = match value.get("error") {
            Some(error) => Err(Refusal::parse(error)),
            None => Ok(value["result"].take()),
        };
        Ok(Self::Reply { id, result })
    }
}

/// Reads whole frames; a frame over the limit ends the connection.
pub struct FrameReader<R> {
    source: BufReader<R>,
    frame: Vec<u8>,
}

impl<R: AsyncRead + Unpin> FrameReader<R> {
    pub fn new(source: R) -> Self {
        Self {
            source: BufReader::with_capacity(16 * 1024, source),
            frame: Vec::new(),
        }
    }

    /// The next message, or `None` when the other side closed the connection.
    pub async fn next(&mut self) -> Result<Option<Incoming>, &'static str> {
        self.frame.clear();
        let limit = MAX_FRAME_BYTES as u64 + 1;
        let read = (&mut self.source)
            .take(limit)
            .read_until(b'\n', &mut self.frame)
            .await
            .map_err(|_| "The connection to Arbora broke")?;
        if read == 0 {
            return Ok(None);
        }
        if self.frame.last() != Some(&b'\n') {
            return Err("Arbora sent a frame that is cut or too long");
        }
        let message = Incoming::parse(&self.frame);
        // One large diff must not keep its memory for the rest of the session.
        self.frame.shrink_to(64 * 1024);
        message.map(Some)
    }
}

pub struct FrameWriter<W> {
    sink: W,
}

impl<W: AsyncWrite + Unpin> FrameWriter<W> {
    pub fn new(sink: W) -> Self {
        Self { sink }
    }

    async fn send(&mut self, value: &Value) -> Result<(), &'static str> {
        let mut frame = serde_json::to_vec(value).map_err(|_| "Cannot write a message")?;
        frame.push(b'\n');
        if frame.len() > MAX_FRAME_BYTES {
            return Err("A message is too long for the connection");
        }
        let written = async {
            self.sink.write_all(&frame).await?;
            self.sink.flush().await
        };
        written.await.map_err(|_| "The connection to Arbora broke")
    }

    pub async fn request(
        &mut self,
        id: u64,
        method: &str,
        params: Value,
    ) -> Result<(), &'static str> {
        self.send(&json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}))
            .await
    }

    pub async fn note(&mut self, method: &str, params: Value) -> Result<(), &'static str> {
        self.send(&json!({"jsonrpc": "2.0", "method": method, "params": params}))
            .await
    }

    pub async fn reply(&mut self, frame: &Value) -> Result<(), &'static str> {
        self.send(frame).await
    }

    pub async fn close(&mut self) {
        let _ = self.sink.shutdown().await;
    }
}
