//! A stand-in for the coding door of a running arbora: HTTP requests and a stream of events.
#![allow(dead_code)]
use serde_json::{Value, json};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{Notify, mpsc};

/// One request, as it came.
#[derive(Clone, Debug)]
pub struct Asked {
    pub method: String,
    pub path: String,
    pub bearer: Option<String>,
    pub body: String,
}

#[derive(Default)]
pub struct State {
    pub asked: Vec<Asked>,
    /// Answers for the next connections: a status and a body. Without one it is accepted.
    pub refusals: VecDeque<(u16, Value)>,
    /// Answers by path, for everything that is not the door.
    pub pages: Vec<(String, u16, Value)>,
    events: Option<mpsc::UnboundedSender<Option<Value>>>,
    connections: u64,
}

#[derive(Clone, Default)]
pub struct Arbora {
    pub url: String,
    state: Arc<Mutex<State>>,
    frames: Arc<Mutex<VecDeque<Value>>>,
    came: Arc<Notify>,
}

impl Arbora {
    pub async fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let arbora = Self {
            url,
            ..Self::default()
        };
        let serving = arbora.clone();
        tokio::spawn(async move {
            while let Ok((socket, _)) = listener.accept().await {
                let serving = serving.clone();
                tokio::spawn(async move { serving.serve(socket).await });
            }
        });
        arbora
    }

    pub fn with<T>(&self, change: impl FnOnce(&mut State) -> T) -> T {
        change(&mut self.state.lock().unwrap())
    }

    pub fn page(&self, path: &str, status: u16, body: Value) {
        self.with(|state| {
            state.pages.retain(|(known, _, _)| known != path);
            state.pages.push((path.to_owned(), status, body));
        });
    }

    pub fn asked(&self, method: &str, path: &str) -> Vec<Asked> {
        let fits = |one: &&Asked| one.method == method && one.path.starts_with(path);
        self.with(|state| state.asked.iter().filter(fits).cloned().collect())
    }

    /// The next frame that the window sent.
    pub async fn frame(&self) -> Value {
        loop {
            let came = self.came.notified();
            if let Some(frame) = self.frames.lock().unwrap().pop_front() {
                return frame;
            }
            let waited = tokio::time::timeout(std::time::Duration::from_secs(20), came);
            waited.await.expect("the window sends nothing");
        }
    }

    /// Say something on the open connection.
    pub fn say(&self, frame: Value) {
        self.with(|state| {
            let events = state.events.as_ref().expect("no connection");
            events.send(Some(frame)).unwrap();
        });
    }

    pub fn note(&self, session: &str, update: Value) {
        let params = json!({"sessionId": session, "update": update});
        self.say(json!({"jsonrpc": "2.0", "method": "session/update", "params": params}));
    }

    /// Break the connection without a word.
    pub fn cut(&self) {
        self.with(|state| drop(state.events.take()));
    }

    /// Answer the next frame, which has to be `method`.
    pub async fn answer(&self, method: &str, result: Value) -> Value {
        let asked = self.frame().await;
        assert_eq!(asked["method"], method, "{asked}");
        self.say(json!({"jsonrpc": "2.0", "id": asked["id"], "result": result}));
        asked
    }

    pub async fn refuse(&self, method: &str, data: Value) -> Value {
        let asked = self.frame().await;
        assert_eq!(asked["method"], method, "{asked}");
        let error = json!({"code": -32001, "message": "refused", "data": data});
        self.say(json!({"jsonrpc": "2.0", "id": asked["id"], "error": error}));
        asked
    }

    async fn serve(&self, mut socket: TcpStream) {
        let Some(asked) = read(&mut socket).await else {
            return;
        };
        self.with(|state| state.asked.push(asked.clone()));
        let door = "/api/acp/connections";
        if !asked.path.starts_with(door) {
            let known = self.with(|state| {
                let mut pages = state.pages.iter();
                let page = pages.find(|(path, _, _)| *path == asked.path);
                page.map(|(_, status, body)| (*status, body.clone()))
            });
            let (status, body) = known.unwrap_or((404, json!({})));
            return write(&mut socket, status, &body).await;
        }
        match asked.method.as_str() {
            "GET" => return self.events(socket).await,
            "POST" if asked.path == door => {
                let refused = self.with(|state| state.refusals.pop_front());
                let made = self.with(|state| {
                    state.connections += 1;
                    json!({"connectionId": format!("c{}", state.connections)})
                });
                let (status, body) = refused.unwrap_or((201, made));
                write(&mut socket, status, &body).await;
            }
            "POST" => {
                write(&mut socket, 202, &json!({})).await;
                let frame = serde_json::from_str(&asked.body).unwrap();
                self.frames.lock().unwrap().push_back(frame);
                self.came.notify_waiters();
                self.came.notify_one();
            }
            _ => write(&mut socket, 204, &json!({})).await,
        }
    }

    async fn events(&self, mut socket: TcpStream) {
        let (sender, mut events) = mpsc::unbounded_channel();
        self.with(|state| state.events = Some(sender));
        let head =
            "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nConnection: close\r\n\r\n";
        let _ = socket.write_all(head.as_bytes()).await;
        while let Some(Some(frame)) = events.recv().await {
            let event = format!("event: message\ndata: {frame}\n\n");
            if socket.write_all(event.as_bytes()).await.is_err() {
                return;
            }
        }
    }
}

async fn read(socket: &mut TcpStream) -> Option<Asked> {
    let mut held = Vec::new();
    loop {
        let mut part = [0; 8192];
        let count = socket.read(&mut part).await.ok()?;
        held.extend_from_slice(&part[..count]);
        let text = String::from_utf8_lossy(&held).into_owned();
        let Some((head, body)) = text.split_once("\r\n\r\n") else {
            if count == 0 {
                return None;
            }
            continue;
        };
        let header = |name: &str| {
            let mut lines = head.lines();
            lines.find_map(|line| {
                let (key, value) = line.split_once(':')?;
                key.eq_ignore_ascii_case(name)
                    .then(|| value.trim().to_owned())
            })
        };
        let length = header("content-length").map_or(0, |text| text.parse().unwrap());
        if body.len() < length && count > 0 {
            continue;
        }
        let mut first = head.split(' ');
        return Some(Asked {
            method: first.next()?.to_owned(),
            path: first.next()?.to_owned(),
            bearer: header("authorization").map(|text| text.replace("Bearer ", "")),
            body: body.to_owned(),
        });
    }
}

async fn write(socket: &mut TcpStream, status: u16, body: &Value) {
    let text = body.to_string();
    let head =
        format!("HTTP/1.1 {status} X\r\nContent-Type: application/json\r\nConnection: close");
    let answer = format!("{head}\r\nContent-Length: {}\r\n\r\n{text}", text.len());
    let _ = socket.write_all(answer.as_bytes()).await;
}
