//! What Arbora says about a running turn, as typed values.
//!
//! An update that this version does not know is left out; it never ends a conversation.
use serde_json::Value;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToolKind {
    Read,
    Edit,
    Delete,
    Search,
    Execute,
    Think,
    Fetch,
    #[default]
    Other,
}

impl ToolKind {
    fn parse(value: &Value) -> Self {
        match value.as_str() {
            Some("read") => Self::Read,
            Some("edit" | "move") => Self::Edit,
            Some("delete") => Self::Delete,
            Some("search") => Self::Search,
            Some("execute") => Self::Execute,
            Some("think") => Self::Think,
            Some("fetch") => Self::Fetch,
            _ => Self::Other,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToolState {
    Pending,
    #[default]
    Running,
    Done,
    Failed,
    Refused,
    /// Nobody knows whether it happened.
    Unclear,
    /// It waits for the person.
    Waits,
}

impl ToolState {
    fn parse(value: &Value) -> Option<Self> {
        match value.as_str()? {
            "pending" => Some(Self::Pending),
            "in_progress" => Some(Self::Running),
            "completed" => Some(Self::Done),
            "failed" => Some(Self::Failed),
            _ => None,
        }
    }

    /// The word of arbora says more than the state of the protocol.
    fn told(value: &Value) -> Option<Self> {
        match value.as_str()? {
            "refused" => Some(Self::Refused),
            "unclear" | "unknown" => Some(Self::Unclear),
            "waits" => Some(Self::Waits),
            _ => None,
        }
    }
}

/// One piece of what a tool call shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Shown {
    Text(String),
    Diff {
        path: String,
        old: Option<String>,
        new: String,
    },
}

impl Shown {
    pub fn parse(value: &Value) -> Option<Self> {
        match value["type"].as_str()? {
            "content" => Some(Self::Text(value["content"]["text"].as_str()?.to_owned())),
            "diff" => Some(Self::Diff {
                path: value["path"].as_str()?.to_owned(),
                old: value["oldText"].as_str().map(str::to_owned),
                new: value["newText"].as_str()?.to_owned(),
            }),
            _ => None,
        }
    }

    pub fn list(value: &Value) -> Option<Vec<Self>> {
        Some(value.as_array()?.iter().filter_map(Self::parse).collect())
    }
}

/// The start of a tool call, or a change of one; an absent part stays as it was.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ToolNews {
    pub id: String,
    pub title: Option<String>,
    pub kind: Option<ToolKind>,
    pub state: Option<ToolState>,
    pub path: Option<String>,
    pub shown: Option<Vec<Shown>>,
    /// The call that this one is a part of.
    pub parent: Option<String>,
    /// The person decides this one at the page of arbora; its number there.
    pub approval: Option<String>,
    /// How much its answer brought, in a few words.
    pub came: Option<String>,
}

impl ToolNews {
    pub fn parse(value: &Value) -> Option<Self> {
        let (kind, about) = (&value["kind"], &value["_meta"]["arbora"]);
        let at_page = about["page"] == true;
        let said = ToolState::told(&about["state"]);
        let waits = at_page && value["status"] == "pending";
        let state = if waits { Some(ToolState::Waits) } else { said };
        Some(Self {
            id: value["toolCallId"].as_str()?.to_owned(),
            title: value["title"].as_str().map(str::to_owned),
            kind: (!kind.is_null()).then(|| ToolKind::parse(kind)),
            state: state.or_else(|| ToolState::parse(&value["status"])),
            path: value["locations"][0]["path"].as_str().map(str::to_owned),
            shown: Shown::list(&value["content"]),
            parent: about["parent"].as_str().map(str::to_owned),
            came: about["came"].as_str().map(str::to_owned),
            approval: about["approval"]
                .as_str()
                .filter(|_| at_page)
                .map(str::to_owned),
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanStep {
    pub text: String,
    pub state: ToolState,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Update {
    /// What the person said, when an earlier conversation is loaded.
    Person(String),
    Text(String),
    Thought(String),
    Tool(ToolNews),
    /// How an earlier turn ended that has no answer.
    TurnEnded {
        stopped: bool,
    },
    Plan(Vec<PlanStep>),
    /// Tokens in the context now, and how many fit.
    Usage {
        used: u64,
        size: u64,
    },
    Title(String),
}

impl Update {
    pub fn parse(update: &Value) -> Option<Self> {
        let text = || update["content"]["text"].as_str().map(str::to_owned);
        match update["sessionUpdate"].as_str()? {
            "user_message_chunk" => text().map(Self::Person),
            "agent_message_chunk" => text().map(Self::Text),
            "agent_thought_chunk" => text().map(Self::Thought),
            "tool_call" | "tool_call_update" => match ending(update) {
                Some(stopped) => Some(Self::TurnEnded { stopped }),
                None => ToolNews::parse(update).map(Self::Tool),
            },
            "plan" => Some(Self::Plan(plan(&update["entries"])?)),
            "usage_update" => Some(Self::Usage {
                used: update["used"].as_u64()?,
                size: update["size"].as_u64()?,
            }),
            "session_info_update" => update["title"].as_str().map(|t| Self::Title(t.to_owned())),
            _ => None,
        }
    }
}

/// A card of the history that tells the end of its turn and no step: whether it was stopped.
fn ending(card: &Value) -> Option<bool> {
    let about = &card["_meta"]["arbora"];
    match about["state"]
        .as_str()
        .filter(|_| about["history"] == true)?
    {
        "stopped" => Some(true),
        "turn failed" => Some(false),
        _ => None,
    }
}

fn plan(entries: &Value) -> Option<Vec<PlanStep>> {
    let step = |entry: &Value| {
        Some(PlanStep {
            text: entry["content"].as_str()?.to_owned(),
            state: ToolState::parse(&entry["status"])?,
        })
    };
    Some(entries.as_array()?.iter().filter_map(step).collect())
}
