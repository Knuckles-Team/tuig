//! TUIG-RUNTIME-R032: a person signs in with their browser, and the sign-in stays fresh.
#![cfg(unix)]
#[path = "support/arbora.rs"]
mod support;
use serde_json::json;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::sync::{LazyLock, Mutex};
use support::Arbora;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tuig_native::ArboraClient;
use tuig_native::door::access::{address, client};
use tuig_native::sign_in::{CLIENT_ID, Keeper, sign_in, sign_out};

/// The callback has one fixed place, so one sign-in goes at a time.
static ONE: LazyLock<tokio::sync::Mutex<()>> = LazyLock::new(tokio::sync::Mutex::default);

fn state_dir() -> PathBuf {
    std::env::temp_dir().join(format!("tuig-sign-in-{}", std::process::id()))
}

/// An arbora that is its own identity provider.
async fn provider(token: serde_json::Value) -> Arbora {
    let arbora = Arbora::start().await;
    let url = arbora.url.clone();
    let named = json!({"authorization_servers": [url]});
    arbora.page("/.well-known/oauth-protected-resource/api/v1", 200, named);
    let about = json!({"authorization_endpoint": format!("{url}/page"),
        "token_endpoint": format!("{url}/token")});
    arbora.page("/.well-known/openid-configuration", 200, about);
    arbora.page("/token", 200, token);
    arbora
}

/// What a browser sends to the waiting terminal.
async fn browser(path: &str) -> String {
    let mut socket = TcpStream::connect("127.0.0.1:33421").await.unwrap();
    let asked = format!("GET {path} HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n");
    socket.write_all(asked.as_bytes()).await.unwrap();
    let mut answer = String::new();
    socket.read_to_string(&mut answer).await.unwrap();
    answer
}

fn part(page: &str, name: &str) -> String {
    let page = reqwest::Url::parse(page).unwrap();
    let mut pairs = page.query_pairs();
    let found = pairs.find(|(key, _)| key == name).unwrap();
    found.1.into_owned()
}

/// Sign in, with `visits` of a browser after the page is known.
async fn signed(arbora: &Arbora, visits: fn(&str) -> Vec<String>) -> (Result<(), String>, String) {
    let state = state_dir();
    let page = Mutex::new(String::new());
    let (shown, told) = tokio::sync::oneshot::channel();
    let shown = Mutex::new(Some(shown));
    let show = |text: &str| {
        text.clone_into(&mut page.lock().unwrap());
        let _ = shown.lock().unwrap().take().unwrap().send(text.to_owned());
    };
    let visiting = async {
        let page = told.await.unwrap();
        let mut answers = Vec::new();
        for path in visits(&part(&page, "state")) {
            answers.push(browser(&path).await);
        }
        answers.join("\n")
    };
    let (result, answers) = tokio::join!(
        sign_in(&arbora.url, CLIENT_ID, &state, None, show),
        visiting
    );
    let page = page.into_inner().unwrap();
    for (name, value) in [
        ("client_id", "arbora-terminal"),
        ("code_challenge_method", "S256"),
        ("redirect_uri", "http://127.0.0.1:33421/callback"),
        ("response_type", "code"),
    ] {
        assert_eq!(part(&page, name), value);
    }
    (result, answers)
}

// spec: TUIG-RUNTIME-R032
#[tokio::test]
async fn a_person_signs_in_and_the_credential_is_renewed() {
    let _one = ONE.lock().await;
    let first = json!({"access_token": "a1", "refresh_token": "r1", "expires_in": 30});
    let arbora = provider(first).await;
    let good = |state: &str| vec![format!("/callback?code=c1&state={state}")];
    let (result, answers) = signed(&arbora, good).await;
    assert_eq!(result, Ok(()));
    assert!(answers.contains("You are signed in"), "{answers}");
    let sent = arbora.asked("POST", "/token");
    assert!(sent[0].body.contains("grant_type=authorization_code"));
    assert!(sent[0].body.contains("code_verifier=") && !sent[0].body.contains("secret"));

    let base = address(&arbora.url).unwrap();
    let http = client(&base, None).unwrap();
    let keeper = Keeper::kept(&state_dir(), &base, CLIENT_ID).expect("the sign-in is kept");
    let Keeper::Kept { file, .. } = &keeper else {
        panic!("not kept")
    };
    let mode = std::fs::metadata(file).unwrap().permissions().mode();
    assert_eq!(mode & 0o077, 0, "only the person reads it");
    // It ends soon, so the next message renews it, also when two windows send at once.
    let next = json!({"access_token": "a2", "refresh_token": "r2", "expires_in": 3600});
    arbora.page("/token", 200, next);
    let other = Keeper::at(file.clone());
    let (one, two) = tokio::join!(keeper.bearer(&http), other.bearer(&http));
    assert_eq!((one, two), (Ok(Some("a2".into())), Ok(Some("a2".into()))));
    let sent = arbora.asked("POST", "/token");
    assert_eq!(sent.len(), 2, "one renewal for both");
    assert!(sent[1].body.contains("refresh_token=r1"));
    assert_eq!(sign_out(&arbora.url, CLIENT_ID, &state_dir()), Ok(true));
    assert_eq!(sign_out(&arbora.url, CLIENT_ID, &state_dir()), Ok(false));
}

// spec: TUIG-RUNTIME-R032
#[tokio::test]
async fn a_renewal_that_is_refused_asks_for_a_new_sign_in() {
    let _one = ONE.lock().await;
    let first = json!({"access_token": "a1", "refresh_token": "r1", "expires_in": 30});
    let arbora = provider(first).await;
    let good = |state: &str| vec![format!("/callback?code=c1&state={state}")];
    signed(&arbora, good).await.0.unwrap();
    let base = address(&arbora.url).unwrap();
    let http = client(&base, None).unwrap();
    let keeper = Keeper::kept(&state_dir(), &base, CLIENT_ID).unwrap();
    // A provider that is away for a moment takes nothing from a sign-in that still counts.
    arbora.page("/token", 503, json!({}));
    assert_eq!(keeper.bearer(&http).await, Ok(Some("a1".to_owned())));
    arbora.page("/token", 400, json!({"error": "invalid_grant"}));
    let why = keeper.bearer(&http).await.unwrap_err();
    assert!(why.contains("tuig --sign-in"), "{why}");
    sign_out(&arbora.url, CLIENT_ID, &state_dir()).unwrap();
}

// spec: TUIG-RUNTIME-R032
#[tokio::test]
async fn an_answer_with_another_state_is_refused() {
    let _one = ONE.lock().await;
    let arbora = provider(json!({"access_token": "a1"})).await;
    let visits = |state: &str| {
        vec![
            "/callback?code=evil&state=other".to_owned(),
            "/callback?code=evil".to_owned(),
            format!("/elsewhere?code=evil&state={state}"),
            format!("/callback?error=access_denied&state={state}"),
        ]
    };
    let (result, answers) = signed(&arbora, visits).await;
    assert_eq!(
        result,
        Err("The identity provider refused the sign-in".to_owned())
    );
    assert_eq!(answers.matches("404 Not Found").count(), 3, "{answers}");
    assert!(
        arbora.asked("POST", "/token").is_empty(),
        "no code was used"
    );
    assert!(Keeper::kept(&state_dir(), &address(&arbora.url).unwrap(), CLIENT_ID).is_none());
}

// spec: TUIG-RUNTIME-R032.2
#[tokio::test]
async fn work_without_a_window_sends_the_kept_sign_in_and_renews_it() {
    let _one = ONE.lock().await;
    let first = json!({"access_token": "a1", "refresh_token": "r1", "expires_in": 92});
    let arbora = provider(first).await;
    let good = |state: &str| vec![format!("/callback?code=c1&state={state}")];
    signed(&arbora, good).await.0.unwrap();
    let base = address(&arbora.url).unwrap();
    let keeper = Keeper::kept(&state_dir(), &base, CLIENT_ID).unwrap();
    let signed_in = ArboraClient::signed_in(&arbora.url, keeper, None).await;
    let signed_in = signed_in.unwrap();
    let _ = signed_in.get_task("work-item:1").await;
    let sent = arbora.with(|state| state.asked.last().unwrap().bearer.clone());
    assert_eq!(sent.as_deref(), Some("a1"));

    // A sign-in with less than 90 seconds left is renewed; that comes while the task goes on.
    let next = json!({"access_token": "a2", "refresh_token": "r2", "expires_in": 3600});
    arbora.page("/token", 200, next);
    tokio::time::sleep(std::time::Duration::from_secs(3)).await;
    signed_in.stay_signed_in().await.unwrap();
    let _ = signed_in.get_task("work-item:1").await;
    let sent = arbora.with(|state| state.asked.last().unwrap().bearer.clone());
    assert_eq!(sent.as_deref(), Some("a2"));
    sign_out(&arbora.url, CLIENT_ID, &state_dir()).unwrap();
}

// spec: TUIG-RUNTIME-R032
#[tokio::test]
async fn an_address_that_refuses_or_is_silent_is_not_an_arbora_without_sign_in() {
    let _one = ONE.lock().await;
    let page = "/.well-known/oauth-protected-resource/api/v1";
    let asked = async |url: &str| {
        let state = state_dir();
        sign_in(url, CLIENT_ID, &state, None, |_| ())
            .await
            .unwrap_err()
    };
    let arbora = Arbora::start().await;
    arbora.page(page, 401, json!({}));
    assert!(
        asked(&arbora.url)
            .await
            .contains("not the one for programs")
    );
    arbora.page(page, 404, json!({}));
    arbora.page("/.well-known/oauth-protected-resource/mcp", 404, json!({}));
    assert!(asked(&arbora.url).await.contains("needs no sign-in"));
    let closed = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let silent = format!("http://{}", closed.local_addr().unwrap());
    drop(closed);
    assert!(asked(&silent).await.contains("does not answer"));
}
