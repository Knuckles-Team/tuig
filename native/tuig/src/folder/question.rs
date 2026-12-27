//! What the person is asked, and what an answer can be.
use super::steps::Step;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Question {
    pub number: u64,
    pub step: Step,
    /// The path or the folder as the person reads it, relative to the folder of the work.
    pub place: String,
    pub dangers: Vec<String>,
    /// What a yes for the session covers; `None` when that answer is not there.
    pub scope: Option<String>,
    /// The tool call that asks, when it is shown already.
    pub call: Option<String>,
    /// The call pays for something.
    pub money: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    No,
    Once,
    /// Until this session ends; only where the question has a scope.
    Session,
}
