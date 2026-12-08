//! R010.4.2: the production run read against a served current-plan producer.
//!
//! Drives ArboraClient::get_run — the exact read the inspector opens through —
//! against a served fixture that answers with the producer's plan scaffold.
//! Missing, stale, foreign and regressing plan states must disclose no items
//! and never reconstruct a plan the caller did not receive.
use serde_json::{Value, json};
use std::time::{Duration, Instant};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    task::JoinHandle,
};
use tuig_native::{ArboraClient, run_inspector::RunInspector};

mod support;

const RUN: &str = "run-live";
const TASK: &str = "work-item:owner";
const DIGEST: &str = "live-plan-fixture";

fn registry() -> Value {
    json!({"api_version":"v1", "registry_digest":DIGEST, "ops":[{"id":"runs.get"}]})
}

fn snapshot(revision: u64, expires: &str, run_id: &str) -> Value {
    json!({"run_id": run_id, "revision": revision,
    "observed_at": "2020-01-01T00:00:00Z", "expires_at": expires,
    "items": [
        {"text":"first-item", "status":"done"},
        {"text":"second-item", "status":"in_progress"},
        {"text":"third-item", "status":"pending"}
    ]})
}

fn summary(current_plan: Value) -> Value {
    json!({"availability":"available", "run_id": RUN,
        "peak_context_tokens": 44, "context_budget_tokens": 128000,
        "cost_usd": 0.25, "termination_reason": "final_answer",
        "harness_config_ref": "decision-9",
        "harness_config": {
            "context_policy":"recorded-policy",
            "plan_scaffold":"recorded-scaffold",
            "action_space":"recorded-actions"
        },
        "current_plan": current_plan})
}

fn envelope(value: Value) -> Value {
    json!({"ok":true, "meta":{"api_version":"v1", "registry_digest":DIGEST}, "result":{"value": value}})
}

async fn server(responses: Vec<(u16, Value)>) -> (String, JoinHandle<Vec<String>>) {
    let (listener, endpoint) = support::bind().await;
    let task = tokio::spawn(async move {
        let mut requests = Vec::new();
        for (status, body) in responses {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut bytes = Vec::new();
            loop {
                let mut buffer = [0; 4096];
                let count = socket.read(&mut buffer).await.unwrap();
                assert!(count > 0);
                bytes.extend_from_slice(&buffer[..count]);
                assert!(bytes.len() < 65536);
                let request = String::from_utf8_lossy(&bytes);
                if let Some((head, body)) = request.split_once("\r\n\r\n") {
                    let length: usize = head
                        .lines()
                        .find_map(|line| {
                            let (key, value) = line.split_once(':')?;
                            key.eq_ignore_ascii_case("content-length")
                                .then(|| value.trim().parse().unwrap())
                        })
                        .unwrap_or(0);
                    if body.len() >= length {
                        break;
                    }
                }
            }
            requests.push(String::from_utf8(bytes).unwrap());
            let body = body.to_string();
            socket
                .write_all(
                    format!(
                        "HTTP/1.1 {status} Test\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                        body.len()
                    )
                    .as_bytes(),
                )
                .await
                .unwrap();
        }
        assert!(
            tokio::time::timeout(Duration::from_millis(50), listener.accept())
                .await
                .is_err(),
            "Unexpected retry or fallback request"
        );
        requests
    });
    (endpoint, task)
}

// spec: TUIG-RUNTIME-R010.4.2, TUIG-RUNTIME-R010.4
#[tokio::test]
async fn live_plan_refuses_missing_stale_and_other_caller() {
    let responses = vec![
        (200, registry()),
        (
            200,
            envelope(summary(json!({"availability":"available",
                "snapshot": snapshot(7, "2099-01-01T00:00:00Z", RUN)}))),
        ),
        (200, registry()),
        (
            200,
            envelope(summary(
                json!({"availability":"unavailable", "snapshot": null}),
            )),
        ),
        (200, registry()),
        (
            200,
            envelope(summary(json!({"availability":"available",
                "snapshot": snapshot(8, "2021-01-01T00:00:00Z", RUN)}))),
        ),
        (200, registry()),
        (
            200,
            envelope(summary(json!({"availability":"available",
                "snapshot": snapshot(9, "2099-01-01T00:00:00Z", "other-run")}))),
        ),
        (200, registry()),
        (
            200,
            envelope(summary(json!({"availability":"available",
                "snapshot": snapshot(3, "2099-01-01T00:00:00Z", RUN)}))),
        ),
    ];
    let (endpoint, requests) = server(responses).await;
    let client = ArboraClient::new(&endpoint, Some("fixture-token")).unwrap();
    let now = Instant::now();
    let mut state = RunInspector::new(RUN.into());

    // A fresh matching snapshot renders the served scaffold in producer order.
    state
        .accept_read(client.get_run(RUN, TASK).await, now)
        .unwrap();
    let text = state.text(now);
    assert!(text.contains("Peak context tokens: 44"));
    assert!(text.contains("Context budget tokens: 128000"));
    assert!(text.contains("Per-run cost (USD): 0.25"));
    assert!(text.contains("Final answer"));
    assert!(text.contains("decision-9"));
    assert!(text.contains("recorded-policy"));
    assert!(text.contains("Current plan revision: 7"));
    assert!(text.contains("Observed at: 2020-01-01T00:00:00Z"));
    let first = text.find("[done] first-item").unwrap();
    let second = text.find("[in_progress] second-item").unwrap();
    let third = text.find("[pending] third-item").unwrap();
    assert!(first < second && second < third, "item order is preserved");

    // Missing plan state discloses no items and never reconstructs one.
    state
        .accept_read(client.get_run(RUN, TASK).await, now)
        .unwrap();
    let text = state.text(now);
    assert!(text.contains("Current plan: unavailable"));
    assert!(!text.contains("first-item"));

    // A stale snapshot discloses no items.
    state
        .accept_read(client.get_run(RUN, TASK).await, now)
        .unwrap();
    let text = state.text(now);
    assert!(text.contains("Current plan: unavailable"));
    assert!(!text.contains("first-item"));

    // Another caller's snapshot is refused without reconstruction.
    state
        .accept_read(client.get_run(RUN, TASK).await, now)
        .unwrap();
    let text = state.text(now);
    assert!(text.contains("Current plan: unavailable"));
    assert!(!text.contains("first-item"));

    // A regressing revision never replaces the accepted revision.
    state
        .accept_read(client.get_run(RUN, TASK).await, now)
        .unwrap();
    let text = state.text(now);
    assert!(text.contains("Current plan: unavailable"));
    assert!(!text.contains("first-item"));

    // Every read went through its registry read and the advertised operation.
    let requests = requests.await.unwrap();
    assert_eq!(requests.len(), 10);
    for (index, request) in requests.iter().enumerate() {
        if index % 2 == 0 {
            assert!(request.starts_with("GET /api/v1/registry "));
        } else {
            assert!(request.starts_with("POST /api/v1/ops/runs.get "));
            let params: Value =
                serde_json::from_str(request.split_once("\r\n\r\n").unwrap().1).unwrap();
            assert_eq!(params, json!({"run_id": RUN, "task_id": TASK}));
        }
    }
}
