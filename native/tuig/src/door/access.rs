//! The way to one arbora: its address, the trust in it, and the sign-in of the moment.
use super::carrier::Broken;
use super::wire::{Refusal, names};
use crate::sign_in::Keeper;
use reqwest::{Client, Method, RequestBuilder, Response, Url, header};
use serde_json::{Value, json};
use std::path::Path;
use std::time::Duration;

/// The largest answer of one operation that is read.
const MAX_ANSWER_BYTES: usize = 8 * 1024 * 1024;
const ASKING: Duration = Duration::from_secs(60);
const REACHING: Duration = Duration::from_secs(10);

pub struct Access {
    client: Client,
    base: Url,
    keeper: Keeper,
}

/// Whether the address names this machine.
pub fn is_here(url: &Url) -> bool {
    matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"))
}

/// The address of an arbora, or why it can not be one.
pub fn address(text: &str) -> Result<Url, &'static str> {
    let plain = |c: char| !(c.is_whitespace() || c.is_control() || c == '\\');
    let url = Url::parse(text).map_err(|_| "Invalid Arbora endpoint")?;
    let whole = text.chars().all(plain)
        && matches!(url.scheme(), "http" | "https")
        && url.host_str().is_some()
        && url.username().is_empty()
        && url.password().is_none()
        && url.query().is_none()
        && url.fragment().is_none()
        && url.path() == "/";
    if !whole {
        return Err("Invalid Arbora endpoint");
    }
    if !is_here(&url) && url.scheme() != "https" {
        return Err("Remote Arbora requires TLS");
    }
    Ok(url)
}

/// An HTTP client that trusts the bundled roots and the operator's own, and follows nothing.
pub fn client(base: &Url, operator_ca: Option<&Path>) -> Result<Client, &'static str> {
    let tls = crate::tls::client_config(operator_ca)?;
    let mut builder = Client::builder()
        .tls_backend_preconfigured(tls)
        .redirect(reqwest::redirect::Policy::none())
        .retry(reqwest::retry::never())
        .pool_max_idle_per_host(2)
        .connect_timeout(REACHING);
    if is_here(base) {
        let here = std::net::SocketAddr::from(([127, 0, 0, 1], 0));
        builder = builder.no_proxy().resolve("localhost", here);
    }
    builder
        .build()
        .map_err(|_| "Cannot initialize Arbora transport")
}

impl Access {
    pub fn new(base: Url, client: Client, keeper: Keeper) -> Self {
        Self {
            client,
            base,
            keeper,
        }
    }

    pub fn address(&self) -> String {
        self.base.as_str().trim_end_matches('/').to_owned()
    }

    /// A page of this arbora, by its path.
    pub fn page(&self, path: &str) -> String {
        format!("{}/{}", self.address(), path.trim_start_matches('/'))
    }

    /// Whether the sign-in is close to its end, so that a message should renew it.
    pub fn is_stale(&self) -> bool {
        self.keeper.is_stale()
    }

    pub fn sign_in_words(&self) -> String {
        format!("{} needs a sign-in: tuig --sign-in", self.address())
    }

    /// The credential of the moment, renewed when it is close to its end.
    pub async fn credential(&self) -> Option<String> {
        self.keeper.bearer(&self.client).await.ok().flatten()
    }

    async fn with_sign_in(&self, request: RequestBuilder) -> Result<RequestBuilder, Broken> {
        let bearer = self.keeper.bearer(&self.client).await;
        let Some(token) = bearer.map_err(Broken::over)? else {
            return Ok(request);
        };
        let mut value = header::HeaderValue::from_str(&format!("Bearer {token}"))
            .map_err(|_| Broken::over("Invalid caller credential"))?;
        value.set_sensitive(true);
        Ok(request.header(header::AUTHORIZATION, value))
    }

    pub async fn send(
        &self,
        method: Method,
        path: &str,
        body: Option<Vec<u8>>,
        limit: Option<Duration>,
    ) -> Result<Response, Broken> {
        let mut url = self.base.clone();
        url.set_path(path);
        let mut request = self.client.request(method, url);
        if let Some(limit) = limit {
            request = request.timeout(limit);
        }
        if let Some(body) = body {
            request = request
                .header(header::CONTENT_TYPE, "application/json")
                .body(body);
        }
        let sent = self.with_sign_in(request).await?.send().await;
        sent.map_err(|_| Broken::soon(format!("No Arbora answers at {}", self.address())))
    }

    /// Run one served operation as this person.
    pub async fn ask(&self, operation: &str, params: &Value) -> Result<Value, Refusal> {
        let path = format!("/api/v1/ops/{operation}");
        let body = params.to_string().into_bytes();
        let sent = self.send(Method::POST, &path, Some(body), Some(ASKING));
        let mut answer = sent.await.map_err(|broken| Refusal::said(&broken.why))?;
        let mut bytes = Vec::new();
        while let Ok(Some(chunk)) = answer.chunk().await {
            if bytes.len() + chunk.len() > MAX_ANSWER_BYTES {
                return Err(Refusal::said("The answer of Arbora is too long"));
            }
            bytes.extend_from_slice(&chunk);
        }
        let mut said: Value = serde_json::from_slice(&bytes).unwrap_or(json!({}));
        if answer.status().is_success() && said["ok"] == true {
            return Ok(said["result"]["value"].take());
        }
        Err(refused(&said, answer.status().as_u16()))
    }
}

/// The refusal of an operation, with its reason and what helps.
fn refused(said: &Value, status: u16) -> Refusal {
    let error = &said["error"];
    let text = |value: &Value| value.as_str().map(str::to_owned);
    let message = text(&error["message"]).unwrap_or_else(|| match status {
        401 => "Sign in first: tuig --sign-in".to_owned(),
        _ => format!("Arbora answered with {status}"),
    });
    Refusal {
        code: i64::from(status),
        message,
        reason: text(&error["details"]["reason"]).or_else(|| text(&error["code"])),
        setting: text(&error["details"]["setting"]),
        cause: None,
        allowed: names(&error["details"]["allowed"]),
        wait: error["details"]["retry_after_s"]
            .as_f64()
            .or_else(|| error["retry_after_s"].as_f64())
            .map(Duration::from_secs_f64)
            .filter(|wait| *wait <= Duration::from_secs(60)),
        plan: error
            .get("details")
            .filter(|details| details.get("plan_ref").is_some())
            .cloned(),
    }
}
