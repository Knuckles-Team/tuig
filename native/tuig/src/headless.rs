use std::{io::Write, time::Duration};
use tuig_native::{
    ArboraClient, TaskSnapshot, TaskSubmission,
    correlation::{TaskCorrelation, TaskState},
    one_shot::{Attestation, OneShotRequest, evidence},
    terminal_event::TerminalEvent,
};

fn result(state: TaskState) -> Result<bool, &'static str> {
    match state {
        TaskState::Submitted | TaskState::Working => Ok(false),
        TaskState::Completed => Ok(true),
        TaskState::InputRequired => Err("Task requires input or approval; no approval was sent"),
        TaskState::AuthRequired => Err("Task requires authentication; no credentials were changed"),
        TaskState::Canceled | TaskState::Failed | TaskState::Rejected => {
            Err("Task did not complete successfully")
        }
    }
}

pub async fn run(
    client: &ArboraClient,
    task_id: Option<&str>,
    submission: Option<&TaskSubmission>,
) -> Result<(), String> {
    tokio::time::timeout(
        Duration::from_secs(4 * 60 * 60),
        observe(client, task_id, submission),
    )
    .await
    .map_err(|_| "Observation timed out. No remote task was canceled.")?
}

async fn observe(
    client: &ArboraClient,
    task_id: Option<&str>,
    submission: Option<&TaskSubmission>,
) -> Result<(), String> {
    let mut snapshot = start(client, task_id, submission).await?;
    let binding = snapshot.correlation.clone();
    let mut previous = String::new();
    loop {
        check_binding(&snapshot, &binding)?;
        if finished(&mut previous, &snapshot)? {
            return Ok(());
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
        stay_signed_in(client).await?;
        snapshot = client.refresh_task(&binding).await?;
    }
}

#[cfg(unix)]
async fn stay_signed_in(client: &ArboraClient) -> Result<(), String> {
    client.stay_signed_in().await
}

#[cfg(not(unix))]
async fn stay_signed_in(_client: &ArboraClient) -> Result<(), String> {
    Ok(())
}

async fn start(
    client: &ArboraClient,
    task_id: Option<&str>,
    submission: Option<&TaskSubmission>,
) -> Result<TaskSnapshot, &'static str> {
    match submission {
        Some(submission) => client.submit_task(submission).await,
        None => {
            client
                .get_task(task_id.ok_or("Missing task identifier")?)
                .await
        }
    }
}

/// The state of a task with its names, its answer and its usage, as plain text.
fn snapshot_status(snapshot: &TaskSnapshot) -> String {
    let state = match snapshot.state {
        TaskState::Submitted => "submitted",
        TaskState::Working => "working",
        TaskState::InputRequired => "input-required",
        TaskState::AuthRequired => "auth-required",
        TaskState::Completed => "completed",
        TaskState::Canceled => "canceled",
        TaskState::Failed => "failed",
        TaskState::Rejected => "rejected",
    };
    let approval = if snapshot.state == TaskState::InputRequired {
        "Approval: pending; not granted locally.\n"
    } else {
        ""
    };
    let profile = snapshot
        .model_profile
        .as_deref()
        .map(|profile| format!("Model profile: {profile}\n"))
        .unwrap_or_default();
    let committed = match &snapshot.terminal_event {
        TerminalEvent::Available(_) => format!("\n\n{}", snapshot.terminal_event.text()),
        _ => String::new(),
    };
    // The answer stands first; what only names and counts the work stands below it.
    format!(
        "State: {state}\n{approval}\n{}\n\n{profile}{}\n\nTask ID: {}\nContext ID: {}\nRun ID: {}{committed}",
        snapshot.output.text(),
        snapshot.usage.text(),
        snapshot.correlation.task_id(),
        snapshot.correlation.context_id(),
        snapshot.correlation.run_id().unwrap_or("unavailable"),
    )
}

// contract: TUIG-RUNTIME-R002.8.2
pub async fn one_shot(client: &ArboraClient, request: &OneShotRequest) -> Result<(), String> {
    let submission = TaskSubmission::tool_task(request);
    tokio::select! {
        biased;
        _ = tokio::signal::ctrl_c() => Err("Detached from the one-shot task; no remote task was canceled.".to_owned()),
        result = tokio::time::timeout(
            Duration::from_secs(4 * 60 * 60),
            observe_one_shot(client, request, &submission),
        ) => result.map_err(|_| "Observation timed out. No remote task was canceled.")?,
    }
}

async fn observe_one_shot(
    client: &ArboraClient,
    request: &OneShotRequest,
    submission: &TaskSubmission,
) -> Result<(), String> {
    let mut snapshot = client.submit_task(submission).await?;
    let binding = snapshot.correlation.clone();
    let mut previous = String::new();
    loop {
        check_binding(&snapshot, &binding)?;
        let attestation = Attestation::evaluate(request, &snapshot, client.now_ms());
        let display = format!("{}\n{}", snapshot_status(&snapshot), attestation.text());
        if display != previous {
            write_status(&display)?;
            previous = display;
        }
        let outcome = result(snapshot.state);
        if outcome != Ok(false) {
            write_status(&evidence(request, &snapshot, &attestation))?;
            return outcome.map(|_| ()).map_err(str::to_owned);
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
        stay_signed_in(client).await?;
        snapshot = client.refresh_task(&binding).await?;
    }
}

fn check_binding(snapshot: &TaskSnapshot, binding: &TaskCorrelation) -> Result<(), &'static str> {
    binding.validate_binding(&snapshot.correlation)?;
    snapshot.terminal_event.validate_binding(binding)
}

fn finished(previous: &mut String, snapshot: &TaskSnapshot) -> Result<bool, &'static str> {
    let display = snapshot_status(snapshot);
    if display != *previous {
        write_status(&display)?;
        *previous = display;
    }
    result(snapshot.state)
}

fn write_status(display: &str) -> Result<(), &'static str> {
    let mut output = std::io::stdout().lock();
    writeln!(output, "{display}").map_err(|_| "Cannot write task output")?;
    output.flush().map_err(|_| "Cannot flush task output")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::arguments;
    use serde_json::{Value, json};
    use std::ffi::OsString;
    use tuig_native::task_output::TaskOutput;
    use tuig_native::turn_usage::TurnUsage;

    fn args(values: &[&str]) -> Vec<OsString> {
        values.iter().map(OsString::from).collect()
    }

    // spec: TUIG-RUNTIME-R012.1.3.1
    #[test]
    fn unsupported_flags_and_turn_combinations_are_rejected() {
        for values in [
            vec!["--headless", "--prompt"],
            vec!["--headless", "--prompt", "x", "--override"],
            vec!["--headless", "--prompt", "x", "--bg"],
            vec!["--headless", "--prompt", "x", "--model", "model"],
            vec!["--headless", "--prompt", "x", "--session", "context"],
            vec!["--headless", "--prompt", "x", "--observe-task", "task"],
        ] {
            let (_, remaining) = arguments(&args(&values)).unwrap();
            assert!(crate::launch::selected_prompt(&remaining, false).is_err());
        }
        let (_, remaining) = arguments(&args(&[
            "--headless",
            "--observe-task",
            "task",
            "--override",
        ]))
        .unwrap();
        assert!(crate::launch::selected_observation(&remaining, false).is_err());
    }

    // spec: TUIG-RUNTIME-R012.1.3.1
    #[test]
    fn only_completed_is_success_and_approvals_fail_closed() {
        assert_eq!(result(TaskState::Completed), Ok(true));
        assert_eq!(result(TaskState::Submitted), Ok(false));
        assert_eq!(result(TaskState::Working), Ok(false));
        for state in [
            TaskState::InputRequired,
            TaskState::AuthRequired,
            TaskState::Canceled,
            TaskState::Failed,
            TaskState::Rejected,
        ] {
            assert!(result(state).is_err());
        }
    }

    /// A read of one task, as arbora answers it.
    fn read(state: TaskState, meta: Value) -> TaskSnapshot {
        let task = json!({"kind": "task", "id": "task-one", "contextId": "context-two",
            "status": {"state": "working"}, "metadata": {"arbora": meta}});
        let correlation = TaskCorrelation::from_task(&task).unwrap();
        TaskSnapshot {
            terminal_event: TerminalEvent::from_task(&task, &correlation, state).unwrap(),
            output: Default::default(),
            usage: TurnUsage::from_task(&task, &correlation),
            correlation,
            state,
            plan: None,
            tool_task: Default::default(),
            model_profile: None,
        }
    }

    // spec: TUIG-RUNTIME-R002.1.4
    #[test]
    fn a_task_shows_its_identifiers_and_a_missing_run() {
        for (meta, run) in [
            (json!({}), "unavailable"),
            (json!({"runId": "run-three"}), "run-three"),
        ] {
            let text = snapshot_status(&read(TaskState::Working, meta));
            for words in [
                "Task ID: task-one",
                "Context ID: context-two",
                "State: working",
            ] {
                assert!(text.contains(words), "{text}");
            }
            assert!(text.contains(&format!("Run ID: {run}")), "{text}");
        }
    }

    // spec: TUIG-RUNTIME-R001.5
    #[test]
    fn a_pending_approval_is_shown_and_no_effect_is_claimed() {
        let text = snapshot_status(&read(
            TaskState::InputRequired,
            json!({"runId": "run-three"}),
        ));
        assert!(text.contains("State: input-required"));
        assert!(text.contains("Approval: pending; not granted locally."));
        for effect in [
            "Approval: granted",
            "approved",
            "confirmed",
            "executed",
            "effect applied",
        ] {
            assert!(!text.contains(effect));
        }
        let text = snapshot_status(&read(TaskState::Working, json!({})));
        assert!(!text.contains("Approval: pending"));
    }

    // spec: TUIG-RUNTIME-R002.1.3.2.2.2.1
    #[test]
    fn the_reply_of_a_task_is_shown_literally() {
        let mut snapshot = read(TaskState::Completed, json!({"runId": "run-three"}));
        snapshot.output = TaskOutput::Text("[bold]model reply\nsecond line".to_owned());
        let text = snapshot_status(&snapshot);
        assert!(text.contains("[bold]model reply\nsecond line"), "{text}");
        assert!(
            text.find("model reply") < text.find("Task ID:"),
            "the answer stands first: {text}"
        );
        assert!(!text.contains("point-read"), "{text}");
    }

    // spec: TUIG-RUNTIME-R012.6.1
    #[test]
    fn the_usage_of_a_turn_names_what_is_missing() {
        let usage = json!({"taskId": "task-one", "contextId": "context-two", "runId": "run-three",
            "scope": "turn", "counts": {"input_tokens": 17, "output_tokens": 0}});
        let snapshot = read(
            TaskState::Working,
            json!({"runId": "run-three", "usage": usage}),
        );
        let text = snapshot_status(&snapshot);
        for words in [
            "Input tokens: 17",
            "Output tokens: 0",
            "Total tokens: unavailable",
            "Session usage: unavailable",
            "Cost: unavailable",
        ] {
            assert!(text.contains(words), "{words}: {text}");
        }
    }

    // spec: TUIG-RUNTIME-R002.1.3.2.2.3
    #[test]
    fn the_committed_end_of_a_task_is_shown_literally() {
        let scope = json!({"tenant": "tenant", "scope": {"kind": "graph", "graph": "graph"},
            "incarnation_id": "inc", "identity_digest": vec![170; 32]});
        let event = json!({"status": "available", "tenant": "tenant", "scope": scope,
            "batch_id": "[bold]actual-batch", "commit_sequence": 7, "ordinal": 0, "run_id": "run",
            "kind": "outcome", "outcome": "succeeded", "result_ref": null,
            "payload_digest": "b".repeat(64)});
        let meta = json!({"runId": "run", "terminalEvent": event});
        let text = snapshot_status(&read(TaskState::Completed, meta));
        assert!(text.contains("[bold]actual-batch"), "{text}");
        assert!(text.contains("Commit sequence: 7"), "{text}");
    }
}
