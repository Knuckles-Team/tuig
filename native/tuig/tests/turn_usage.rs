mod support;
use serde_json::json;
use tuig_native::{
    ArboraClient, TaskSubmission, correlation::TaskCorrelation, model_choice::ModelChoice,
    served_command::ServedCommand, turn_usage::TurnUsage,
};

// spec: TUIG-RUNTIME-R012.6.1, TUIG-RUNTIME-R012.6.3
#[tokio::test]
async fn served_receipt_is_bound_and_missing_read_receipt_clears_usage() {
    let submission = TaskSubmission::new("Example").unwrap();
    let mut task = json!({"kind":"task","id":"native-work-item","contextId":"conversation",
        "status":{"state":"completed"},"metadata":{"arbora":{"runId":"admitted-run",
        "usage":{"taskId":"native-work-item","contextId":"conversation","runId":"admitted-run",
        "scope":"turn","counts":{"input_tokens":17,"output_tokens":0}}}},
        "artifacts":[{"parts":[{"kind":"text","text":"reply"}]}]});
    let response = json!({"jsonrpc":"2.0","id":submission.message_id(),"result":task});
    let (url, server) = support::serve("200 OK", &response.to_string()).await;
    let snapshot = ArboraClient::new(&url, Some("fixture-token"))
        .unwrap()
        .submit_task(&submission)
        .await
        .unwrap();
    assert!(!matches!(snapshot.usage, TurnUsage::Unavailable));
    assert!(
        server
            .await
            .unwrap()
            .to_lowercase()
            .contains("authorization: bearer fixture-token")
    );
    task["metadata"]["arbora"]
        .as_object_mut()
        .unwrap()
        .remove("usage");
    let response = json!({"jsonrpc":"2.0","id":"task-snapshot","result":task});
    let (url, server) = support::serve("200 OK", &response.to_string()).await;
    let read = ArboraClient::new(&url, Some("fixture-token"))
        .unwrap()
        .refresh_task(&snapshot.correlation)
        .await
        .unwrap();
    assert!(matches!(read.usage, TurnUsage::Unavailable));
    assert_eq!(read.output, snapshot.output);
    server.await.unwrap();
}

// spec: TUIG-RUNTIME-R012.6.1, TUIG-RUNTIME-R012.6.3
#[tokio::test]
async fn foreign_usage_does_not_hide_valid_reply() {
    let submission = TaskSubmission::new("Example").unwrap();
    let response = json!({"jsonrpc":"2.0","id":submission.message_id(),"result":{
        "kind":"task","id":"task","contextId":"context","status":{"state":"completed"},
        "metadata":{"arbora":{"runId":"run","usage":{"taskId":"foreign","contextId":"context",
        "runId":"run","scope":"turn","counts":{"input_tokens":17}}}},
        "artifacts":[{"parts":[{"kind":"text","text":"valid reply"}]}]}});
    let (url, server) = support::serve("200 OK", &response.to_string()).await;
    let task = ArboraClient::new(&url, Some("fixture-token"))
        .unwrap()
        .submit_task(&submission)
        .await
        .unwrap();
    assert!(matches!(task.usage, TurnUsage::Unavailable));
    assert_eq!(task.output.text(), "Reply:\nvalid reply");
    server.await.unwrap();
}

// spec: TUIG-RUNTIME-R012.6, TUIG-RUNTIME-R012.6.2
#[tokio::test]
async fn served_usage_read_renders_turn_and_session_totals_and_refusal_is_unavailable() {
    let task = json!({"kind":"task","id":"task","contextId":"context",
        "status":{"state":"completed"},"metadata":{"arbora":{"runId":"run",
        "usage":{"taskId":"task","contextId":"context","runId":"run","scope":"turn",
        "counts":{"input_tokens":17,"output_tokens":0}}}}});
    let binding = TaskCorrelation::from_task(&task).unwrap();
    let turn = TurnUsage::from_task(&task, &binding).text();
    let totals = json!({"totals": {"total_tokens": 1234.0, "cost": 0.42}});
    let (url, requests) = support::fixture(&[("usage.read", totals)], "served-profile").await;
    let client = ArboraClient::new(&url, Some("fixture-token")).unwrap();
    let shown = ServedCommand::parse("/usage")
        .unwrap()
        .run(&client, &ModelChoice::default(), &turn)
        .await;
    assert!(
        shown.contains(&turn),
        "the bound turn block must render unchanged"
    );
    assert!(shown.contains("Session (usage.read):\nTokens: 1234\nCost: 0.42"));
    let paths: Vec<String> = requests
        .lock()
        .unwrap()
        .iter()
        .map(|(path, _)| path.clone())
        .collect();
    assert_eq!(paths, vec!["/api/v1/registry", "/api/v1/ops/usage.read"]);

    // A measured zero renders as zero, never as unavailable.
    let (url, _requests) = support::fixture(
        &[(
            "usage.read",
            json!({"totals": {"total_tokens": 0.0, "cost": 0.0}}),
        )],
        "served-profile",
    )
    .await;
    let client = ArboraClient::new(&url, Some("fixture-token")).unwrap();
    let shown = ServedCommand::parse("/usage")
        .unwrap()
        .run(&client, &ModelChoice::default(), "t")
        .await;
    assert!(shown.contains("Tokens: 0\nCost: 0"));

    // A refusal shows unavailable, never zero, and never reaches an operation route.
    let (url, requests) = support::fixture(&[], "served-profile").await;
    let client = ArboraClient::new(&url, Some("fixture-token")).unwrap();
    let shown = ServedCommand::parse("/usage")
        .unwrap()
        .run(&client, &ModelChoice::default(), "t")
        .await;
    assert!(shown.contains("Tokens: unavailable"));
    assert!(shown.contains("Cost: unavailable"));
    assert!(shown.contains("usage.read"));
    assert!(!shown.contains("Tokens: 0"));
    assert!(!shown.contains("Cost: 0"));
    let paths: Vec<String> = requests
        .lock()
        .unwrap()
        .iter()
        .map(|(path, _)| path.clone())
        .collect();
    assert_eq!(paths, vec!["/api/v1/registry"]);
}
