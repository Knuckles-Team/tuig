//! What the screen asks of the connection, and what the connection tells the screen.
use super::updates::Update;
use super::wire::Refusal;
use crate::folder::question::{Answer, Question};
use serde_json::Value;
use std::path::PathBuf;

/// What the screen asks the connection to do. `tab` is the screen's own number.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Wish {
    Open {
        tab: u64,
        folder: PathBuf,
    },
    /// Open an earlier conversation; `take` ends it in another window.
    Load {
        tab: u64,
        folder: PathBuf,
        session: String,
        take: bool,
    },
    /// The conversations of the person, of one folder or of all.
    List {
        folder: Option<PathBuf>,
    },
    Delete {
        session: String,
    },
    Say {
        tab: u64,
        text: String,
        /// The name of the model for this turn; without one arbora takes its own choice.
        model: Option<String>,
    },
    Stop {
        tab: u64,
    },
    Answer {
        tab: u64,
        number: u64,
        answer: Answer,
    },
    AskAgain {
        tab: u64,
    },
    /// The person of this window lets arbora's own mode answer for them here.
    AcceptBypass {
        accepted: bool,
    },
    Close {
        tab: u64,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ending {
    Finished,
    Stopped,
    Failed(Refusal),
}

/// One conversation of the list.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Listed {
    pub session: String,
    pub folder: String,
    pub title: String,
    pub updated: String,
}

impl Listed {
    pub fn all(answer: &Value) -> Vec<Self> {
        let said = |value: &Value| value.as_str().unwrap_or_default().to_owned();
        let one = |value: &Value| Self {
            session: said(&value["sessionId"]),
            folder: said(&value["cwd"]),
            title: said(&value["title"]),
            updated: said(&value["updatedAt"]),
        };
        let all = answer["sessions"].as_array().into_iter().flatten();
        all.map(one).filter(|one| !one.session.is_empty()).collect()
    }
}

/// What a loaded conversation says about itself.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Loaded {
    /// A turn works on in it.
    pub running: bool,
    /// How many earlier turns arbora did not send.
    pub left_out: u64,
    /// The kinds of the effects of which nobody knows whether they happened.
    pub unknown: Vec<String>,
    /// The model of its last turn, when the person chose one.
    pub model: Option<String>,
    /// That model, when it is not there for this person any more.
    pub model_gone: Option<String>,
}

impl Loaded {
    pub fn parse(answer: &Value) -> Self {
        let told = &answer["_meta"]["arbora"];
        let effects = told["effects"].as_array().into_iter().flatten();
        let unknown = effects.filter(|effect| effect["state"] == "unknown");
        let named = |key: &str| told[key].as_str().map(str::to_owned);
        Self {
            running: told["running"] == true,
            model: named("model"),
            model_gone: named("modelGone"),
            left_out: told["leftOut"].as_u64().unwrap_or_default(),
            unknown: unknown
                .map(|effect| effect["kind"].as_str().unwrap_or("step").to_owned())
                .collect(),
        }
    }
}

/// What the connection tells the screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum News {
    Opened {
        tab: u64,
        session: String,
    },
    /// The earlier turns of a conversation come next; what is shown of it is replaced.
    Reloading {
        tab: u64,
    },
    Loaded {
        tab: u64,
        session: String,
        loaded: Loaded,
    },
    Refused {
        tab: u64,
        refusal: Refusal,
    },
    Update {
        tab: u64,
        update: Update,
    },
    Question {
        tab: u64,
        question: Question,
    },
    /// The question can not be answered any more.
    QuestionGone {
        tab: u64,
    },
    /// Plain edits need no question any more, or need one again.
    EditsAllowed {
        tab: u64,
        allowed: bool,
    },
    Ended {
        tab: u64,
        ending: Ending,
    },
    /// The list, or why there is none.
    Listed(Result<Vec<Listed>, Refusal>),
    Deleted {
        session: String,
        refused: Option<Refusal>,
    },
    /// The connection is there.
    Connected,
    /// The connection is away for now, and why; it is made again.
    Away(String),
    /// The connection is over for good.
    Lost(String),
}

impl News {
    /// The tab that it is about; zero for the whole window.
    pub fn tab(&self) -> u64 {
        match self {
            Self::Opened { tab, .. }
            | Self::Reloading { tab }
            | Self::Loaded { tab, .. }
            | Self::Refused { tab, .. }
            | Self::Update { tab, .. }
            | Self::Question { tab, .. }
            | Self::QuestionGone { tab }
            | Self::EditsAllowed { tab, .. }
            | Self::Ended { tab, .. } => *tab,
            _ => 0,
        }
    }
}
