//! One conversation as the screen knows it.
use super::diff::{Change, visible};
use super::draft::Draft;
use crate::door::client::{Ending, News};
use crate::door::updates::{Shown, ToolKind, ToolNews, ToolState, Update};
use crate::door::wire::Refusal;
use crate::folder::question::{Answer, Question};
use crate::folder::steps::Step;
use crate::task_output::terminal_text;
use std::time::{Duration, Instant};

/// An answer sooner than this after the question appeared was meant for something else.
pub const SETTLE: Duration = Duration::from_millis(400);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Detail {
    Text(String),
    Change(Change),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tool {
    pub id: String,
    pub title: String,
    pub kind: ToolKind,
    pub state: ToolState,
    pub details: Vec<Detail>,
    pub open: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Entry {
    Person(String),
    Agent(String),
    Thought { text: String, open: bool },
    Tool(Tool),
    Note { text: String, bad: bool },
}

/// A question on the screen. Nothing is chosen until the person chooses.
#[derive(Clone, Debug)]
pub struct Asking {
    pub question: Question,
    /// The change or the command, ready to be shown.
    pub detail: Detail,
    pub chosen: Option<Answer>,
    pub scroll: usize,
    since: Instant,
}

impl Asking {
    fn new(question: Question) -> Self {
        let detail = match &question.step {
            Step::Change { before, after, .. } => {
                Detail::Change(Change::between(before.as_deref().unwrap_or(""), after))
            }
            Step::Run { line, .. } => Detail::Text(visible(line)),
        };
        Self {
            question,
            detail,
            chosen: None,
            scroll: 0,
            since: Instant::now(),
        }
    }

    pub fn answers(&self) -> &'static [Answer] {
        if self.question.scope.is_some() {
            &[Answer::No, Answer::Once, Answer::Session]
        } else {
            &[Answer::No, Answer::Once]
        }
    }

    /// Whether the person had time to see what an answer is for.
    pub fn seen(&self, now: Instant) -> bool {
        now.duration_since(self.since) >= SETTLE
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Phase {
    #[default]
    Opening,
    Ready,
    Running,
    /// The connection or the conversation is over.
    Closed,
}

#[derive(Default)]
pub struct Talk {
    pub folder: String,
    pub phase: Phase,
    pub entries: Vec<Entry>,
    pub asking: Option<Asking>,
    /// Keys go to the question and not to the message.
    pub at_question: bool,
    pub draft: Draft,
    /// Messages that wait for the end of the running turn.
    pub queued: Vec<String>,
    pub edits_allowed: bool,
    /// Tokens in the context, and how many fit.
    pub usage: Option<(u64, u64)>,
    /// Lines between the end of the conversation and the view; zero follows the end.
    pub above_end: usize,
}

impl Talk {
    pub fn note(&mut self, text: impl Into<String>, bad: bool) {
        self.entries.push(Entry::Note {
            text: visible(&text.into()),
            bad,
        });
    }

    /// Take the news of the connection in; a message to send next comes back.
    pub fn receive(&mut self, news: News) -> Option<String> {
        match news {
            News::Opened { .. } => self.phase = Phase::Ready,
            News::Refused { refusal, .. } => {
                self.phase = Phase::Closed;
                self.note(why(&refusal), true);
            }
            News::Update { update, .. } => self.update(update),
            News::Question { question, .. } => self.ask(question),
            News::EditsAllowed { allowed, .. } => self.edits_allowed = allowed,
            News::Ended { ending, .. } => self.ended(ending),
            News::Lost(why) => {
                self.asking = None;
                self.phase = Phase::Closed;
                self.note(why, true);
            }
        }
        self.next_message()
    }

    /// Write a message: it is sent now, or after the running turn.
    pub fn say(&mut self, text: String) -> Option<String> {
        self.above_end = 0;
        self.queued.push(text);
        self.next_message()
    }

    fn next_message(&mut self) -> Option<String> {
        if self.phase != Phase::Ready || self.queued.is_empty() {
            return None;
        }
        let text = self.queued.remove(0);
        self.entries.push(Entry::Person(terminal_text(&text)));
        self.phase = Phase::Running;
        Some(text)
    }

    fn ask(&mut self, question: Question) {
        self.asking = Some(Asking::new(question));
    }

    /// The person's answer, when it can be one: the number of the question and what it was.
    pub fn answer(&mut self, answer: Answer, now: Instant) -> Option<(u64, Answer)> {
        let asking = self.asking.as_ref()?;
        if !asking.seen(now) || !asking.answers().contains(&answer) {
            return None;
        }
        let number = asking.question.number;
        let asked = self.asking.take();
        self.at_question = false;
        self.keep(asked?);
        Some((number, answer))
    }

    /// The change that was asked about stays to be read at its tool call.
    fn keep(&mut self, asked: Asking) {
        let call = asked.question.call;
        let mut tools = self
            .entries
            .iter_mut()
            .rev()
            .filter_map(|entry| match entry {
                Entry::Tool(tool) => Some(tool),
                _ => None,
            });
        if let Some(tool) = tools.find(|tool| Some(&tool.id) == call.as_ref())
            && matches!(asked.detail, Detail::Change(_))
        {
            tool.details = vec![asked.detail];
        }
    }

    fn update(&mut self, update: Update) {
        match update {
            Update::Person(text) => self.entries.push(Entry::Person(terminal_text(&text))),
            Update::Text(text) => {
                let text = terminal_text(&text);
                if let Some(Entry::Agent(known)) = self.entries.last_mut() {
                    known.push_str(&text);
                } else {
                    self.entries.push(Entry::Agent(text));
                }
            }
            Update::Thought(text) => {
                let text = terminal_text(&text);
                if let Some(Entry::Thought { text: known, .. }) = self.entries.last_mut() {
                    known.push_str(&text);
                } else {
                    let open = false;
                    self.entries.push(Entry::Thought { text, open });
                }
            }
            Update::Tool(news) => self.tool(news),
            Update::Usage { used, size } => self.usage = Some((used, size)),
            Update::Plan(_) | Update::Title(_) => {}
        }
    }

    fn tool(&mut self, news: ToolNews) {
        let known = self.entries.iter().rposition(|entry| match entry {
            Entry::Tool(tool) => tool.id == news.id,
            _ => false,
        });
        let at = known.unwrap_or_else(|| {
            self.entries.push(Entry::Tool(Tool {
                id: news.id.clone(),
                ..Tool::default()
            }));
            self.entries.len() - 1
        });
        if let Entry::Tool(tool) = &mut self.entries[at] {
            tool.change(news);
        }
    }

    fn ended(&mut self, ending: Ending) {
        self.phase = Phase::Ready;
        self.asking = None;
        self.at_question = false;
        for entry in &mut self.entries {
            if let Entry::Tool(tool) = entry
                && matches!(tool.state, ToolState::Running | ToolState::Pending)
            {
                tool.state = ToolState::Failed;
            }
        }
        match ending {
            Ending::Finished => {}
            Ending::Stopped => self.note("Stopped.", false),
            Ending::Failed(refusal) => self.note(why(&refusal), true),
        }
    }
}

impl Tool {
    fn change(&mut self, news: ToolNews) {
        if let Some(title) = news.title {
            self.title = visible(&title);
        }
        self.kind = news.kind.unwrap_or(self.kind);
        self.state = news.state.unwrap_or(self.state);
        let Some(shown) = news.shown.filter(|shown| !shown.is_empty()) else {
            return;
        };
        // The change stays when only the words of the result come after it.
        let changes = |detail: &Detail| matches!(detail, Detail::Change(_));
        if shown.iter().any(|s| matches!(s, Shown::Diff { .. })) {
            self.details.clear();
        } else {
            self.details.retain(changes);
        }
        self.details.extend(shown.into_iter().map(|one| match one {
            Shown::Text(text) => Detail::Text(terminal_text(&text)),
            Shown::Diff { old, new, .. } => {
                Detail::Change(Change::between(old.as_deref().unwrap_or(""), &new))
            }
        }));
    }
}

/// What went wrong and what helps, in one line.
fn why(refusal: &Refusal) -> String {
    match (&refusal.setting, &refusal.cause) {
        (Some(setting), _) => {
            format!("The turn ended at a limit. The setting {setting} in Arbora raises it.")
        }
        (_, Some(cause)) => format!("The turn failed: {cause}."),
        _ if refusal.message.is_empty() => "Arbora refused, without a reason.".to_owned(),
        _ => format!("Arbora refused: {}.", refusal.message),
    }
}
