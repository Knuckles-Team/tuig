//! How a person of this terminal signs in, and how their sign-in stays fresh (TUIG-RUNTIME-R032).
//!
//! The code flow with a proof key and a public client: no secret is in this program. One
//! file for each arbora holds what the provider gave, and only its person can read it.
use crate::clock::Clock;
use crate::door::access::{address, client, is_here};
use crate::folder::place::text_digest;
use crate::state_dir::keep;
use reqwest::{Client, Url, header};
use serde_json::{Value, json};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};

/// The public client of the terminal at the identity provider.
pub const CLIENT_ID: &str = "arbora-terminal";
const CALLBACK: &str = "http://127.0.0.1:33421/callback";
/// A sign-in with less time left than this is renewed with the next message.
const RENEW: u64 = 90;
/// A message goes out for its sake when less than this is left.
const STALE: u64 = 75;
const WAITING: Duration = Duration::from_secs(300);
const PROVIDER: Duration = Duration::from_secs(20);
const RESOURCE: [&str; 2] = [
    "/.well-known/oauth-protected-resource/api/v1",
    "/.well-known/oauth-protected-resource/mcp",
];
const NO_SIGN_IN: &str = "This Arbora names no identity provider, so it needs no sign-in";
const NO_ANSWER: &str = "Arbora does not answer at this address. Check AGENT_URL";
const NO_DOOR: &str =
    "This address is not the one for programs. Set AGENT_URL to the address of Arbora's MCP door";
const RUN_OUT: &str = "Your sign-in has ended. Sign in again: tuig --sign-in";

/// What the provider gave, as the file holds it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Kept {
    token_endpoint: String,
    client: String,
    refresh: String,
    access: String,
    ends: u64,
}

impl Kept {
    fn parse(text: &str) -> Option<Self> {
        let value: Value = serde_json::from_str(text).ok()?;
        let said = |key: &str| value[key].as_str().map(str::to_owned);
        Some(Self {
            token_endpoint: said("token_endpoint")?,
            client: said("client")?,
            refresh: said("refresh")?,
            access: said("access")?,
            ends: value["ends"].as_u64()?,
        })
    }

    fn text(&self) -> String {
        json!({
            "token_endpoint": self.token_endpoint, "client": self.client,
            "refresh": self.refresh, "access": self.access, "ends": self.ends,
        })
        .to_string()
    }

    fn lasts(&self, seconds: u64) -> bool {
        self.ends > now() + seconds
    }

    fn take(&mut self, answer: &Value) -> Option<()> {
        self.access = answer["access_token"].as_str()?.to_owned();
        if let Some(refresh) = answer["refresh_token"].as_str() {
            self.refresh = refresh.to_owned();
        }
        self.ends = now() + answer["expires_in"].as_u64().unwrap_or(60);
        Some(())
    }
}

fn now() -> u64 {
    Clock::system().now_ms() / 1000
}

/// Where the credential of each message comes from.
pub enum Keeper {
    /// An arbora without sign-in, on this machine.
    Nobody,
    /// The person gave a token to this process; it is never renewed here.
    Given(String),
    Kept {
        file: PathBuf,
        held: Mutex<Option<String>>,
        renewing: tokio::sync::Mutex<()>,
    },
}

impl Keeper {
    /// The kept sign-in for this arbora, when there is one.
    pub fn kept(state: &Path, base: &Url, id: &str) -> Option<Self> {
        let file = file_of(state, base, id);
        let text = std::fs::read_to_string(&file).ok()?;
        Kept::parse(&text)?;
        Some(Self::at(file))
    }

    pub fn at(file: PathBuf) -> Self {
        Self::Kept {
            file,
            held: Mutex::default(),
            renewing: tokio::sync::Mutex::default(),
        }
    }

    fn read(&self) -> Option<Kept> {
        let Self::Kept { file, held, .. } = self else {
            return None;
        };
        let mut held = held
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let known = held.as_deref().and_then(Kept::parse);
        if known.as_ref().is_some_and(|kept| kept.lasts(RENEW)) {
            return known;
        }
        // Another window can have renewed it meanwhile.
        let text = std::fs::read_to_string(file).ok()?;
        let kept = Kept::parse(&text);
        *held = Some(text);
        kept
    }

    pub fn is_stale(&self) -> bool {
        self.read().is_some_and(|kept| !kept.lasts(STALE))
    }

    /// The token for the next message, renewed when it is close to its end.
    pub async fn bearer(&self, http: &Client) -> Result<Option<String>, String> {
        match self {
            Self::Nobody => return Ok(None),
            Self::Given(token) => return Ok(Some(token.clone())),
            Self::Kept { .. } => {}
        }
        match self.read() {
            Some(kept) if kept.lasts(RENEW) => Ok(Some(kept.access)),
            Some(_) => self.renewed(http).await.map(Some),
            None => Err(RUN_OUT.to_owned()),
        }
    }

    async fn renewed(&self, http: &Client) -> Result<String, String> {
        let Self::Kept { file, renewing, .. } = self else {
            return Err(RUN_OUT.to_owned());
        };
        let _one = renewing.lock().await;
        // A provider can take each renewal only once, so the windows go one after another.
        let _lock = lock(file).await;
        let mut kept = self.read().ok_or(RUN_OUT)?;
        if kept.lasts(RENEW) {
            return Ok(kept.access);
        }
        let fields = [
            ("grant_type", "refresh_token"),
            ("client_id", &kept.client),
            ("refresh_token", &kept.refresh),
        ];
        let answer = match asked(http, &kept.token_endpoint, &fields).await {
            Ok(answer) => answer,
            // The provider is away; what is left of the sign-in still counts.
            Err(Asked::Away) if kept.lasts(5) => return Ok(kept.access),
            Err(Asked::Away) => return Err("The identity provider does not answer".to_owned()),
            Err(Asked::No) => return Err(RUN_OUT.to_owned()),
        };
        kept.take(&answer).ok_or(RUN_OUT)?;
        keep(file, &kept.text()).map_err(|_| "Cannot keep the sign-in")?;
        Ok(kept.access)
    }
}

/// Held until it is dropped; without a lock file the renewal goes on alone.
async fn lock(file: &Path) -> Option<std::fs::File> {
    let path = file.with_extension("lock");
    let open = std::fs::File::options()
        .write(true)
        .create(true)
        .truncate(false)
        .open(path);
    let open = open.ok()?;
    for _ in 0..200 {
        if rustix::fs::flock(&open, rustix::fs::FlockOperation::NonBlockingLockExclusive).is_ok() {
            return Some(open);
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    None
}

/// One file for each arbora and each program, so that nobody renews what another one holds.
fn file_of(state: &Path, base: &Url, id: &str) -> PathBuf {
    let name = text_digest(&format!("{base}\0{id}")).replace("sha256:", "");
    state.join("sign-in").join(format!("{name}.json"))
}

enum Asked {
    Away,
    No,
}

async fn asked(http: &Client, endpoint: &str, fields: &[(&str, &str)]) -> Result<Value, Asked> {
    let url = safe(endpoint).ok_or(Asked::No)?;
    let mut form = Url::parse("http://form/").map_err(|_| Asked::No)?;
    form.query_pairs_mut().extend_pairs(fields);
    let sent = http
        .post(url)
        .timeout(PROVIDER)
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(form.query().unwrap_or_default().to_owned());
    let answer = sent.send().await.map_err(|_| Asked::Away)?;
    let status = answer.status();
    if status.is_server_error() || status.as_u16() == 429 {
        return Err(Asked::Away);
    }
    if !status.is_success() {
        return Err(Asked::No);
    }
    answer.json().await.map_err(|_| Asked::Away)
}

/// An address of the provider that a credential may go to.
fn safe(text: &str) -> Option<Url> {
    let url = Url::parse(text).ok()?;
    (url.scheme() == "https" || (url.scheme() == "http" && is_here(&url))).then_some(url)
}

async fn document(http: &Client, url: Url) -> Option<Value> {
    let answer = http.get(url).timeout(PROVIDER).send().await.ok()?;
    let answer = answer.error_for_status().ok()?;
    answer.json().await.ok()
}

struct Provider {
    page: Url,
    token_endpoint: String,
}

/// The provider that one page names. "No page" is the only answer that means "no sign-in".
async fn issuer(http: &Client, page: Url) -> Result<String, &'static str> {
    let sent = http.get(page).timeout(PROVIDER).send().await;
    let answer = sent.map_err(|_| NO_ANSWER)?;
    if answer.status() == reqwest::StatusCode::NOT_FOUND {
        return Err(NO_SIGN_IN);
    }
    if !answer.status().is_success() {
        return Err(NO_DOOR);
    }
    let said: Value = answer.json().await.map_err(|_| NO_DOOR)?;
    let named = said["authorization_servers"][0].as_str();
    named.map(str::to_owned).ok_or(NO_SIGN_IN)
}

/// The identity provider that this arbora names itself.
async fn provider(http: &Client, base: &Url) -> Result<Provider, &'static str> {
    let mut found = Err(NO_SIGN_IN);
    for path in RESOURCE {
        let mut url = base.clone();
        url.set_path(path);
        match issuer(http, url).await {
            Err(why) if why == NO_SIGN_IN => {}
            other => {
                found = other;
                break;
            }
        }
    }
    let issuer = found?;
    let about = format!(
        "{}/.well-known/openid-configuration",
        issuer.trim_end_matches('/')
    );
    let about = safe(&about).ok_or("The identity provider needs TLS")?;
    let said = document(http, about)
        .await
        .ok_or("The identity provider does not answer")?;
    let named = |key: &str| said[key].as_str().and_then(safe);
    Ok(Provider {
        page: named("authorization_endpoint").ok_or("The identity provider names no page")?,
        token_endpoint: named("token_endpoint")
            .ok_or("The identity provider names no page")?
            .to_string(),
    })
}

fn random() -> Result<String, &'static str> {
    let mut bytes = [0_u8; 32];
    getrandom::getrandom(&mut bytes).map_err(|_| "Cannot make a proof key")?;
    Ok(base64url(&bytes))
}

/// The alphabet for addresses, without padding.
fn base64url(bytes: &[u8]) -> String {
    let text = base64(bytes).replace('+', "-").replace('/', "_");
    text.trim_end_matches('=').to_owned()
}

pub fn base64(bytes: &[u8]) -> String {
    const LETTERS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut text = String::new();
    for three in bytes.chunks(3) {
        let whole = three
            .iter()
            .chain([0, 0].iter())
            .take(3)
            .fold(0_usize, |sum, byte| (sum << 8) | usize::from(*byte));
        for place in 0..=three.len() {
            text.push(char::from(LETTERS[(whole >> (18 - 6 * place)) & 63]));
        }
        text.push_str(&"=".repeat(3 - three.len()));
    }
    text
}

fn challenge(verifier: &str) -> String {
    let made = aws_lc_rs::digest::digest(&aws_lc_rs::digest::SHA256, verifier.as_bytes());
    base64url(made.as_ref())
}

// contract: TUIG-RUNTIME-R032
/// Sign the person of this terminal in at `endpoint`, with their own browser, as the public
/// client `id`. The sign-in is kept below `state`.
pub async fn sign_in(
    endpoint: &str,
    id: &str,
    state: &Path,
    operator_ca: Option<&Path>,
    show: impl Fn(&str),
) -> Result<(), String> {
    let base = address(endpoint)?;
    let http = client(&base, operator_ca)?;
    let provider = provider(&http, &base).await?;
    let (verifier, proof) = (random()?, random()?);
    let callback = Url::parse(CALLBACK).map_err(|_| "Invalid callback")?;
    let listener = TcpListener::bind(("127.0.0.1", callback.port().unwrap_or_default()));
    let listener = listener.await.map_err(|error| match error.kind() {
        ErrorKind::AddrInUse => "Another sign-in of this terminal is open. End it first",
        _ => "Cannot wait for the browser",
    })?;
    let mut page = provider.page;
    page.query_pairs_mut().extend_pairs([
        ("response_type", "code"),
        ("client_id", id),
        ("redirect_uri", CALLBACK),
        ("scope", "openid offline_access"),
        ("state", &proof),
        ("code_challenge", &challenge(&verifier)),
        ("code_challenge_method", "S256"),
    ]);
    show(page.as_str());
    let code = tokio::time::timeout(WAITING, code(&listener, &proof)).await;
    let code = code.map_err(|_| "Nobody signed in within five minutes")??;
    let fields = [
        ("grant_type", "authorization_code"),
        ("client_id", id),
        ("code", &code),
        ("redirect_uri", CALLBACK),
        ("code_verifier", &verifier),
    ];
    let answer = asked(&http, &provider.token_endpoint, &fields).await;
    let answer = answer.map_err(|_| "The identity provider refused the sign-in")?;
    let mut kept = Kept {
        token_endpoint: provider.token_endpoint,
        client: id.to_owned(),
        ..Kept::default()
    };
    kept.take(&answer)
        .ok_or("The identity provider gave no sign-in")?;
    keep(&file_of(state, &base, id), &kept.text()).map_err(|_| "Cannot keep the sign-in")?;
    Ok(())
}

/// Forget the sign-in for this arbora; whether there was one.
pub fn sign_out(endpoint: &str, id: &str, state: &Path) -> Result<bool, &'static str> {
    let base = address(endpoint)?;
    match std::fs::remove_file(file_of(state, &base, id)) {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
        Err(_) => Err("Cannot remove the sign-in"),
    }
}

/// The code that the browser brings back, once it comes with our own `state`.
async fn code(listener: &TcpListener, state: &str) -> Result<String, String> {
    loop {
        let Ok((mut browser, _)) = listener.accept().await else {
            return Err("Cannot wait for the browser".to_owned());
        };
        let Some(asked) = first_line(&mut browser).await else {
            continue;
        };
        let said = |key: &str| {
            let mut all = asked.query_pairs();
            all.find_map(|(name, value)| (name == key).then(|| value.into_owned()))
        };
        // Any page can send a browser here; only the answer to our own question counts.
        if asked.path() != "/callback" || said("state").as_deref() != Some(state) {
            answer(
                &mut browser,
                "404 Not Found",
                "This is not the answer of a sign-in.",
            )
            .await;
            continue;
        }
        return match said("code") {
            Some(code) => {
                answer(
                    &mut browser,
                    "200 OK",
                    "You are signed in. You can close this page.",
                )
                .await;
                Ok(code)
            }
            None => {
                answer(&mut browser, "200 OK", "The sign-in was refused.").await;
                Err("The identity provider refused the sign-in".to_owned())
            }
        };
    }
}

async fn first_line(browser: &mut TcpStream) -> Option<Url> {
    let mut line = String::new();
    let mut reader = BufReader::new(tokio::io::AsyncReadExt::take(browser, 16 * 1024));
    let read = tokio::time::timeout(Duration::from_secs(5), reader.read_line(&mut line));
    read.await.ok()?.ok()?;
    let path = line.strip_prefix("GET ")?.split(' ').next()?;
    Url::parse("http://127.0.0.1/").ok()?.join(path).ok()
}

async fn answer(browser: &mut TcpStream, status: &str, words: &str) {
    let head =
        "Content-Type: text/plain; charset=utf-8\r\nCache-Control: no-store\r\nConnection: close";
    let text = format!(
        "HTTP/1.1 {status}\r\n{head}\r\nContent-Length: {}\r\n\r\n{words}",
        words.len()
    );
    let _ = browser.write_all(text.as_bytes()).await;
    let _ = browser.shutdown().await;
}
