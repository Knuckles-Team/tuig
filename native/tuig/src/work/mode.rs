//! What this window knows about the mode of arbora that answers questions for the person.
//!
//! The mode is switched on at the page of arbora only. Here the person sees it, lets it count
//! in this window, and ends it (TUIG-RUNTIME-R026).
use crate::door::wire::names;
use serde_json::Value;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Switch {
    /// Empty for every conversation.
    pub session: String,
    pub until_ms: u64,
}

/// The mode as arbora tells it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Told {
    pub on: bool,
    pub allowed: bool,
    pub switches: Vec<Switch>,
    pub covers: Vec<String>,
    pub stays: Vec<String>,
    pub warning: String,
    pub page: String,
}

impl Told {
    pub fn parse(value: &Value) -> Self {
        let said = |key: &str| value[key].as_str().unwrap_or_default().to_owned();
        let switches = value["switches"].as_array().into_iter().flatten();
        let switch = |one: &Value| Switch {
            session: one["session"].as_str().unwrap_or_default().to_owned(),
            until_ms: one["until_ms"].as_u64().unwrap_or_default(),
        };
        Self {
            on: value["on"] == true,
            allowed: value["allowed"] == true,
            switches: switches.map(switch).collect(),
            covers: names(&value["covers"]),
            stays: names(&value["stays"]),
            warning: said("warning"),
            page: said("page"),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Mode {
    pub told: Option<Told>,
    /// Why arbora did not tell it.
    pub why: String,
    /// The person lets it count in this window.
    pub accepted: bool,
}

impl Mode {
    /// How long it still answers in this conversation, in milliseconds.
    pub fn lasts(&self, session: Option<&str>, now_ms: u64) -> Option<u64> {
        let told = self.told.as_ref().filter(|told| told.on)?;
        let here = |switch: &&Switch| {
            switch.session.is_empty() || Some(switch.session.as_str()) == session
        };
        let until = told
            .switches
            .iter()
            .filter(here)
            .map(|switch| switch.until_ms);
        until.max()?.checked_sub(now_ms).filter(|left| *left > 0)
    }

    /// The words that stand on the screen the whole time while the mode is on.
    pub fn label(&self, session: Option<&str>, now_ms: u64) -> Option<String> {
        let left = length(self.lasts(session, now_ms)?);
        Some(if self.accepted {
            format!("BYPASS ON, {left} left: changes, commands and calls run without a question")
        } else {
            format!("Bypass is on at Arbora, {left} left. It does not count here yet: F4")
        })
    }
}

/// A time in words, rounded up to a minute.
pub fn length(ms: u64) -> String {
    let minutes = ms.div_ceil(60_000);
    match (minutes / 60, minutes % 60) {
        (0, minutes) => format!("{minutes} min"),
        (hours, 0) => format!("{hours} h"),
        (hours, minutes) => format!("{hours} h {minutes} min"),
    }
}
