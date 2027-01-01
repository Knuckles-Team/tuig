//! What the arguments and the environment ask of this start.
#[cfg(unix)]
use std::path::PathBuf;
use std::{env, ffi::OsString};
use tuig_native::{ArboraClient, AuthMode, TaskSubmission};
#[cfg(unix)]
use tuig_native::{
    sign_in::CLIENT_ID,
    state_dir::{access_dir, state_dir},
};

use crate::cli;
use crate::presentation::ThemeSelection;

fn selected_task(value: Result<String, env::VarError>) -> Result<Option<String>, &'static str> {
    match value {
        Ok(task)
            if task.trim().is_empty() || task.len() > 512 || task.chars().any(char::is_control) =>
        {
            Err("AGENT_TASK_ID must be a non-empty task identifier")
        }
        Ok(task) => Ok(Some(task)),
        Err(env::VarError::NotPresent) => Ok(None),
        Err(env::VarError::NotUnicode(_)) => Err("AGENT_TASK_ID must be valid Unicode"),
    }
}

fn submission_timeout(
    value: Result<String, env::VarError>,
) -> Result<std::time::Duration, &'static str> {
    let seconds = match value {
        Err(env::VarError::NotPresent) => 300,
        Ok(value) if !value.is_empty() && value.bytes().all(|byte| byte.is_ascii_digit()) => value
            .parse::<u64>()
            .map_err(|_| "AGENT_SUBMISSION_TIMEOUT_SECONDS must be 1..900")?,
        _ => return Err("AGENT_SUBMISSION_TIMEOUT_SECONDS must be 1..900"),
    };
    if !(1..=900).contains(&seconds) {
        return Err("AGENT_SUBMISSION_TIMEOUT_SECONDS must be 1..900");
    }
    Ok(std::time::Duration::from_secs(seconds))
}

fn committed_event_reads(value: Result<String, env::VarError>) -> Result<bool, &'static str> {
    match value {
        Err(env::VarError::NotPresent) => Ok(false),
        Ok(value) if value == "true" => Ok(true),
        Ok(value) if value == "false" => Ok(false),
        _ => Err("AGENT_INCLUDE_COMMITTED_EVENT must be true or false"),
    }
}

pub fn selected_prompt(
    args: &[OsString],
    task_selected: bool,
) -> Result<Option<String>, &'static str> {
    if args.is_empty() {
        return Ok(None);
    }
    let [flag, prompt] = args else {
        return Err("Expected exactly --prompt TEXT, or no arguments");
    };
    if flag != "--prompt" {
        return Err("Unknown argument; expected --prompt TEXT");
    }
    if task_selected {
        return Err("--prompt cannot be combined with AGENT_TASK_ID");
    }
    let prompt = prompt.to_str().ok_or("Prompt must be valid Unicode")?;
    if prompt.trim().is_empty() || prompt.len() > 65_536 {
        return Err("Prompt must contain text and be at most 65536 bytes");
    }
    Ok(Some(prompt.to_owned()))
}

pub fn selected_observation(
    args: &[OsString],
    task_selected: bool,
) -> Result<Option<String>, &'static str> {
    if args.first().is_none_or(|flag| flag != "--observe-task") {
        return Ok(None);
    }
    let [_, task] = args else {
        return Err("Expected exactly --observe-task TASK_ID");
    };
    if task_selected {
        return Err("--observe-task cannot be combined with AGENT_TASK_ID");
    }
    let task = task.to_str().ok_or("Task ID must be valid Unicode")?;
    selected_task(Ok(task.to_owned()))
}

pub fn caller_credential() -> Result<(Option<String>, AuthMode), &'static str> {
    let token = match env::var("AGENT_BEARER_TOKEN") {
        Ok(value) => Some(value),
        Err(env::VarError::NotPresent) => None,
        Err(env::VarError::NotUnicode(_)) => return Err("Invalid caller credential"),
    };
    let mode = match env::var("AGENT_AUTH_MODE") {
        Ok(value) => Some(value),
        Err(env::VarError::NotPresent) => None,
        Err(env::VarError::NotUnicode(_)) => return Err("AGENT_AUTH_MODE must be valid Unicode"),
    };
    Ok((token, AuthMode::parse(mode.as_deref())?))
}

pub fn require_credential(
    requested: bool,
    authenticated: bool,
    auth_mode: AuthMode,
    message: &'static str,
) -> Result<(), &'static str> {
    if requested && !authenticated && auth_mode != AuthMode::None {
        return Err(message);
    }
    Ok(())
}

pub fn launch_targets(
    args: &[OsString],
    authenticated: bool,
    auth_mode: AuthMode,
) -> Result<(Option<String>, Option<TaskSubmission>), &'static str> {
    let task_id = selected_task(env::var("AGENT_TASK_ID"))?;
    let (context_id, args) = cli::continuation(args, task_id.is_some())?;
    let observation = selected_observation(&args, task_id.is_some())?;
    let observe = observation.is_some();
    require_credential(
        observe,
        authenticated,
        auth_mode,
        "Observation requires a caller credential",
    )?;
    let prompt = if observe {
        None
    } else {
        selected_prompt(&args, task_id.is_some())?
    };
    let task_id = observation.or(task_id);
    require_credential(
        prompt.is_some(),
        authenticated,
        auth_mode,
        "Submission requires a caller credential",
    )?;
    Ok((task_id, submission_from(prompt, context_id)?))
}

fn submission_from(
    prompt: Option<String>,
    context_id: Option<String>,
) -> Result<Option<TaskSubmission>, &'static str> {
    prompt
        .as_deref()
        .map(|text| match context_id.as_deref() {
            Some(context) => TaskSubmission::continuing(text, context),
            None => TaskSubmission::new(text),
        })
        .transpose()
}

pub fn remote_client(
    endpoint: &str,
    token: Option<&str>,
    auth_mode: AuthMode,
) -> Result<ArboraClient, &'static str> {
    let operator_ca = env::var_os("AGENT_TLS_CA_FILE").filter(|value| !value.is_empty());
    let trusted = operator_ca.as_deref().map(std::path::Path::new);
    as_wished(ArboraClient::with_trust(
        endpoint, token, auth_mode, trusted,
    )?)
}

/// The same client for a person who signed in; the sign-in stays fresh.
#[cfg(unix)]
pub async fn signed_client(
    endpoint: &str,
    keeper: tuig_native::sign_in::Keeper,
) -> Result<ArboraClient, String> {
    let operator_ca = surroundings().operator_ca;
    let signed = ArboraClient::signed_in(endpoint, keeper, operator_ca.as_deref()).await?;
    Ok(as_wished(signed)?)
}

/// What the environment says about waiting and reading.
fn as_wished(client: ArboraClient) -> Result<ArboraClient, &'static str> {
    let timeout = submission_timeout(env::var("AGENT_SUBMISSION_TIMEOUT_SECONDS"))?;
    let include_event = committed_event_reads(env::var("AGENT_INCLUDE_COMMITTED_EVENT"))?;
    Ok(client
        .with_submission_timeout(timeout)?
        .with_committed_event_reads(include_event))
}

/// The colours that the person asked for.
pub fn themes() -> ThemeSelection {
    ThemeSelection::new(
        &env::var("AGENT_THEME").unwrap_or_default(),
        &env::var("NO_COLOR").unwrap_or_default(),
        &env::var("COLORTERM").unwrap_or_default(),
    )
}

/// What a window needs to know about this machine and its person.
#[cfg(unix)]
pub struct Surroundings {
    pub operator_ca: Option<PathBuf>,
    pub less_motion: bool,
    /// Whether a browser can open here.
    pub has_screen: bool,
    pub home: String,
    /// The public client of a sign-in.
    pub client: String,
    /// The folder of the small files that the program keeps for itself.
    pub state: Option<PathBuf>,
    /// The folder with the secret of an arbora without a sign-in on this machine.
    pub access: Option<PathBuf>,
}

#[cfg(unix)]
pub fn surroundings() -> Surroundings {
    let named = |name: &str| env::var_os(name).filter(|value| !value.is_empty());
    let client = env::var("AGENT_SIGN_IN_CLIENT").ok();
    let operator_ca = env::var_os("AGENT_TLS_CA_FILE").filter(|name| !name.is_empty());
    let less_motion = env::var_os("AGENT_REDUCED_MOTION").is_some_and(|value| !value.is_empty());
    Surroundings {
        operator_ca: operator_ca.map(PathBuf::from),
        less_motion,
        has_screen: cfg!(target_os = "macos")
            || named("DISPLAY").is_some()
            || named("WAYLAND_DISPLAY").is_some(),
        home: env::home_dir().unwrap_or_default().display().to_string(),
        client: client
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| CLIENT_ID.to_owned()),
        state: state_dir(named),
        access: access_dir(named),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env::VarError;

    // spec: TUIG-RUNTIME-R002.1.3.1
    #[test]
    fn prompt_arguments_allow_only_one_text_submission() {
        let arguments = |values: &[&str]| values.iter().map(OsString::from).collect::<Vec<_>>();
        assert_eq!(selected_prompt(&[], false), Ok(None));
        assert_eq!(selected_prompt(&[], true), Ok(None));
        assert_eq!(
            selected_prompt(&arguments(&["--prompt", "ordinary text"]), false),
            Ok(Some("ordinary text".to_owned()))
        );
        for invalid in [
            vec!["--prompt"],
            vec!["ordinary text"],
            vec!["--override", "text"],
            vec!["--prompt", "text", "--prompt", "again"],
            vec!["--prompt", "text", "extra"],
            vec!["--prompt", "  "],
            vec!["--prompt=other"],
        ] {
            assert!(selected_prompt(&arguments(&invalid), false).is_err());
        }
        assert!(selected_prompt(&arguments(&["--prompt", "text"]), true).is_err());
        assert!(selected_prompt(&arguments(&["--prompt", &"x".repeat(65_537)]), false).is_err());
    }

    // spec: TUIG-RUNTIME-R002.1.4
    #[test]
    fn task_selection_rejects_empty_and_control_identifiers() {
        assert_eq!(selected_task(Err(VarError::NotPresent)), Ok(None));
        assert_eq!(
            selected_task(Ok("task-one".to_owned())),
            Ok(Some("task-one".to_owned()))
        );
        for invalid in ["", " ", "task\nsecret", "task\u{1b}"] {
            assert!(selected_task(Ok(invalid.to_owned())).is_err());
        }
    }

    #[test]
    fn observation_arguments_are_explicit_and_exclusive() {
        let arguments = |values: &[&str]| values.iter().map(OsString::from).collect::<Vec<_>>();
        assert_eq!(
            super::selected_observation(&arguments(&["--observe-task", "task-1"]), false),
            Ok(Some("task-1".to_owned()))
        );
        for values in [
            vec!["--observe-task"],
            vec!["--observe-task", ""],
            vec!["--observe-task", "x", "--prompt", "effect"],
            vec!["--observe-task", "x", "--override"],
            vec!["--observe-task", "bad\nidentity"],
        ] {
            assert!(super::selected_observation(&arguments(&values), false).is_err());
        }
        assert!(super::selected_observation(&arguments(&["--observe-task", "x"]), true).is_err());
        assert!(
            super::selected_observation(&arguments(&["--observe-task", &"x".repeat(513)]), false)
                .is_err()
        );
    }
}

#[cfg(test)]
mod request_settings_tests {
    use super::*;
    // spec: TUIG-RUNTIME-R002.1.3.2.2.2.2
    #[test]
    fn queue_timeout_is_bounded_and_does_not_accept_ambiguous_values() {
        assert_eq!(
            submission_timeout(Err(env::VarError::NotPresent))
                .unwrap()
                .as_secs(),
            300
        );
        for value in ["1", "120", "900"] {
            assert_eq!(
                submission_timeout(Ok(value.into())).unwrap().as_secs(),
                value.parse::<u64>().unwrap()
            );
        }
        for value in [
            "",
            "0",
            "901",
            "-1",
            "1.5",
            " 120",
            "+120",
            "18446744073709551616",
        ] {
            assert!(submission_timeout(Ok(value.into())).is_err());
        }
    }
    // spec: TUIG-RUNTIME-R002.1.3.2.2.2.3
    #[test]
    fn committed_events_require_explicit_true() {
        assert!(!committed_event_reads(Err(env::VarError::NotPresent)).unwrap());
        assert!(!committed_event_reads(Ok("false".into())).unwrap());
        assert!(committed_event_reads(Ok("true".into())).unwrap());
        for value in ["", "1", "yes", "TRUE", " true"] {
            assert!(committed_event_reads(Ok(value.into())).is_err());
        }
    }
}
