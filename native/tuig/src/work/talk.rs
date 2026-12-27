//! One conversation as the screen knows it.
use super::diff::{Change, visible};
use super::draft::Draft;
use super::rows::Rows;
use crate::door::news::{Ending, Loaded, News};
use crate::door::updates::{PlanStep, Shown, ToolKind, ToolNews, ToolState, Update};
use crate::door::wire::Refusal;
use crate::folder::question::{Answer, Question};
use crate::folder::steps::Step;
use crate::task_output::terminal_text;
use std::time::{Duration, Instant};

/// The most text of one conversation that the screen holds.
pub const HELD_BYTES: usize = 4 * 1024 * 1024;
const MEASURE_BYTES: usize = HELD_BYTES / 16;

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
    pub parent: Option<String>,
    /// A program that the model wrote; its steps are its parts.
    pub program: bool,
    /// How much its answer brought, in a few words; the answer itself shows when it is open.
    pub came: Option<String>,
    /// The page of arbora where the person decides this one.
    pub page: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Entry {
    Person(String),
    Agent(String),
    Thought { text: String, open: bool },
    Tool(Tool),
    Note { text: String, bad: bool },
}

impl Entry {
    fn bytes(&self) -> usize {
        match self {
            Self::Person(text) | Self::Agent(text) => text.len(),
            Self::Thought { text, .. } | Self::Note { text, .. } => text.len(),
            Self::Tool(tool) => tool.details.iter().map(Detail::bytes).sum(),
        }
    }
}

impl Detail {
    fn bytes(&self) -> usize {
        match self {
            Self::Text(text) => text.len(),
            Self::Change(change) => change.lines.iter().map(|line| line.text.len() + 48).sum(),
        }
    }
}

fn update_bytes(update: &Update) -> usize {
    match update {
        Update::Person(text) | Update::Text(text) | Update::Thought(text) => text.len(),
        Update::Tool(news) => news.shown.iter().flatten().map(shown_bytes).sum(),
        _ => 0,
    }
}

fn shown_bytes(shown: &Shown) -> usize {
    match shown {
        Shown::Text(text) => text.len(),
        Shown::Diff { old, new, .. } => new.len() + old.as_ref().map_or(0, String::len),
    }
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
            Step::Read { target } => Detail::Text(visible(&target.to_string_lossy())),
            Step::Call { whole, .. } => {
                Detail::Text(whole.lines().map(visible).collect::<Vec<_>>().join("\n"))
            }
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
    /// The person stopped the turn, and Arbora has not confirmed it yet.
    Stopping,
    /// The connection is made again; nothing is lost.
    Away,
    /// The connection or the conversation is over.
    Closed,
}

#[derive(Default)]
pub struct Talk {
    /// An earlier conversation is on its way, and it brings its model.
    pub restores: bool,
    /// The model of the conversation is gone; nothing is sent until the person chose.
    pub no_model: bool,
    /// The list of the models has to come up.
    pub asks_model: bool,
    /// The number of its tab.
    pub tab: u64,
    pub folder: String,
    pub branch: Option<String>,
    /// The name that arbora keeps it under.
    pub session: Option<String>,
    pub title: String,
    /// The model that the person chose for the next turns.
    pub model: Option<String>,
    /// Where arbora is, when it has pages.
    pub address: Option<String>,
    pub steps: Vec<PlanStep>,
    /// Something ended or came while another tab was shown.
    pub news: bool,
    /// Since when the turn runs.
    pub since: Option<Instant>,
    /// Another window has this conversation, and this one can take it.
    pub elsewhere: bool,
    /// How many messages back the box shows an earlier message; zero is the own draft.
    recalled: usize,
    /// The person wants to close it although a turn runs.
    pub closing: Option<Instant>,
    pub rows: Rows,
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
    /// Lines of the conversation when it was drawn last.
    pub whole: usize,
    /// Why the connection is over, when it broke.
    pub lost: Option<String>,
    /// Why the connection is away, while it is.
    pub away: Option<String>,
    /// What went on when the connection broke.
    before: Phase,
    /// The message of the running turn, until arbora has it for sure.
    sent: Option<String>,
    /// Bytes that came in since the conversation was last measured.
    grown: usize,
}

impl Talk {
    pub fn new(folder: impl Into<String>) -> Self {
        Self {
            folder: folder.into(),
            ..Self::default()
        }
    }

    pub fn note(&mut self, text: impl Into<String>, bad: bool) {
        let text = visible(&text.into());
        self.entries.push(Entry::Note { text, bad });
    }

    /// The name of its tab: what it is about, or its folder.
    pub fn name(&self) -> &str {
        let folder = self.folder.trim_end_matches('/').rsplit('/').next();
        match self.title.as_str() {
            "" => folder.filter(|name| !name.is_empty()).unwrap_or("/"),
            title => title,
        }
    }

    /// Nothing was said in it yet.
    pub fn is_empty(&self) -> bool {
        let said = |entry: &Entry| !matches!(entry, Entry::Note { .. });
        !self.entries.iter().any(said) && self.queued.is_empty() && self.draft.text().is_empty()
    }

    /// Show an earlier message in the box, or go back towards the empty one.
    pub fn recall(&mut self, back: bool) {
        let said = self.entries.iter().rev().filter_map(|entry| match entry {
            Entry::Person(text) => Some(text.trim_end()),
            _ => None,
        });
        let said: Vec<&str> = said.collect();
        // Words that are not sent yet are never lost to an earlier message.
        let shown = self.recalled.checked_sub(1).and_then(|at| said.get(at));
        if self.draft.text() != shown.copied().unwrap_or_default() {
            return;
        }
        let next = if back {
            (self.recalled + 1).min(said.len())
        } else {
            self.recalled.saturating_sub(1)
        };
        let text = next.checked_sub(1).map_or("", |at| said[at]).to_owned();
        self.recalled = next;
        self.draft.replace(&text);
    }

    pub fn turn_fold(&mut self, at: usize) {
        match self.entries.get_mut(at) {
            Some(Entry::Tool(tool)) => tool.open = !tool.open,
            Some(Entry::Thought { open, .. }) => *open = !*open,
            _ => {}
        }
        self.rows.changed(at);
    }

    pub fn fold_last(&mut self) {
        let folds = |entry: &Entry| match entry {
            Entry::Tool(tool) => !tool.details.is_empty(),
            Entry::Thought { .. } => true,
            _ => false,
        };
        if let Some(at) = self.entries.iter().rposition(folds) {
            self.turn_fold(at);
        }
    }

    pub fn works(&self) -> bool {
        matches!(
            self.phase,
            Phase::Running | Phase::Stopping | Phase::Opening
        )
    }

    // contract: TUIG-RUNTIME-R011.17.3
    /// Take the news of the connection in; a message to send next comes back.
    pub fn receive(&mut self, news: News) -> Option<String> {
        match news {
            News::Opened { session, .. } => {
                self.session = Some(session);
                self.phase = Phase::Ready;
            }
            News::Refused { refusal, .. } => {
                self.phase = Phase::Closed;
                self.elsewhere = refusal.reason.as_deref() == Some("session_open_elsewhere");
                self.note(why(&refusal), true);
            }
            News::Update { update, .. } => self.update(update),
            News::Question { question, .. } => self.ask(question),
            News::EditsAllowed { allowed, .. } => self.edits_allowed = allowed,
            News::Ended { ending, .. } => self.ended(ending),
            News::Reloading { .. } => self.reload(),
            News::Loaded {
                loaded, session, ..
            } => {
                self.session = Some(session);
                self.loaded(&loaded);
            }
            News::QuestionGone { .. } => self.no_question(),
            News::Away(why) => {
                self.no_question();
                if self.away.replace(why).is_none() && self.phase != Phase::Closed {
                    self.before = self.phase;
                    self.phase = Phase::Away;
                }
            }
            News::Connected => {
                self.away = None;
                if self.phase == Phase::Away {
                    self.phase = self.before;
                }
            }
            News::Lost(why) => {
                self.no_question();
                self.phase = Phase::Closed;
                self.away = None;
                self.note(why.clone(), true);
                self.lost = Some(why);
            }
            News::Listed(_) | News::Deleted { .. } => {}
        }
        self.next_message()
    }

    /// Write a message: it is sent now, or after the running turn.
    pub fn say(&mut self, text: String) -> Option<String> {
        (self.above_end, self.recalled) = (0, 0);
        self.asks_model = self.no_model;
        self.queued.push(text);
        self.next_message()
    }

    // contract: TUIG-RUNTIME-R038.1
    /// The person chose; a message that waited for it is sent now.
    pub fn choose(&mut self, model: Option<String>) -> Option<String> {
        (self.model, self.no_model, self.asks_model) = (model, false, false);
        self.next_message()
    }

    fn model_gone(&mut self) {
        (self.model, self.no_model, self.asks_model) = (None, true, true);
    }

    fn next_message(&mut self) -> Option<String> {
        if self.phase != Phase::Ready || self.no_model || self.queued.is_empty() {
            return None;
        }
        let text = self.queued.remove(0);
        self.entries.push(Entry::Person(terminal_text(&text)));
        self.phase = Phase::Running;
        self.since = Some(Instant::now());
        self.sent = Some(text.clone());
        if self.title.is_empty() {
            let first = visible(text.trim().lines().next().unwrap_or_default());
            self.title = first.chars().take(40).collect();
        }
        Some(text)
    }

    fn no_question(&mut self) {
        self.asking = None;
        self.at_question = false;
    }

    /// The conversation comes again from its start.
    fn reload(&mut self) {
        self.no_question();
        self.entries.clear();
        self.steps.clear();
        self.rows.forget();
        self.phase = Phase::Opening;
    }

    fn loaded(&mut self, loaded: &Loaded) {
        if std::mem::take(&mut self.restores) {
            self.model.clone_from(&loaded.model);
            if let Some(gone) = &loaded.model_gone {
                let gone = visible(gone);
                self.model_gone();
                self.note(
                    format!("This conversation worked with {gone}, which is not there for you any more. Choose a model with F3 before you go on."),
                    true,
                );
            }
        }
        if loaded.left_out > 0 {
            let text = format!("{} earlier turns are not shown.", loaded.left_out);
            self.entries.insert(0, Entry::Note { text, bad: false });
            self.rows.forget();
        }
        for kind in &loaded.unknown {
            let words = match kind.as_str() {
                "write" => "a change of a file",
                "command" => "a command",
                "call" => "a call to another system",
                _ => "a step",
            };
            self.note(
                format!("Nobody knows whether {words} happened when the connection broke. Look before you repeat it."),
                true,
            );
        }
        self.phase = if loaded.running {
            self.since = Some(Instant::now());
            Phase::Running
        } else {
            Phase::Ready
        };
        if !loaded.running
            && let Some(sent) = self.sent.take()
        {
            self.give_back(sent);
        }
    }
}

impl Talk {
    /// A message that never arrived goes back into the box; it is not sent twice by itself.
    fn give_back(&mut self, sent: String) {
        let shown = terminal_text(&sent);
        let arrived = self
            .entries
            .iter()
            .any(|entry| matches!(entry, Entry::Person(text) if text.trim() == shown.trim()));
        if !arrived && self.draft.text().is_empty() {
            self.draft.insert(&sent);
            self.note(
                "Your last message did not arrive. It is in the box again.",
                true,
            );
        }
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
        let known = asked.question.call.and_then(|id| self.tool_at(&id));
        if let Some(at) = known
            && matches!(asked.detail, Detail::Change(_))
            && let Entry::Tool(tool) = &mut self.entries[at]
        {
            tool.details = vec![asked.detail];
            self.rows.changed(at);
        }
    }

    fn update(&mut self, update: Update) {
        self.grown += update_bytes(&update);
        if self.grown > MEASURE_BYTES {
            self.grown = 0;
            self.bound();
        }
        match update {
            Update::Person(text) => self.entries.push(Entry::Person(terminal_text(&text))),
            Update::Text(text) => {
                let text = terminal_text(&text);
                if let Some(Entry::Agent(known)) = self.entries.last_mut() {
                    known.push_str(&text);
                    self.rows.changed(self.entries.len() - 1);
                } else {
                    self.entries.push(Entry::Agent(text));
                }
            }
            Update::Thought(text) => {
                let text = terminal_text(&text);
                if let Some(Entry::Thought { text: known, .. }) = self.entries.last_mut() {
                    known.push_str(&text);
                    self.rows.changed(self.entries.len() - 1);
                } else {
                    let open = false;
                    self.entries.push(Entry::Thought { text, open });
                }
            }
            Update::Tool(news) => self.tool(news),
            Update::TurnEnded { stopped: true } => self.note("Stopped.", false),
            Update::TurnEnded { stopped: false } => self.note("This turn failed.", true),
            Update::Usage { used, size } => self.usage = Some((used, size)),
            Update::Plan(steps) => self.steps = steps,
            Update::Title(title) => self.title = visible(&title.replace('\n', " ")),
        }
    }

    /// Leave out the oldest parts of a conversation that is too long to hold.
    fn bound(&mut self) {
        let mut over = self
            .entries
            .iter()
            .map(Entry::bytes)
            .sum::<usize>()
            .saturating_sub(HELD_BYTES);
        if over == 0 {
            return;
        }
        let last = self.entries.len().saturating_sub(1);
        let mut gone = 0;
        while gone < last && over > 0 {
            over = over.saturating_sub(self.entries[gone].bytes());
            gone += 1;
        }
        self.entries.drain(..gone);
        if let Some(Entry::Agent(text) | Entry::Thought { text, .. }) = self.entries.first_mut() {
            let cut = text.ceil_char_boundary(over.min(text.len()));
            text.drain(..cut);
        }
        let text = "Earlier parts of this conversation are not held here any more.".to_owned();
        self.entries.insert(0, Entry::Note { text, bad: false });
        self.rows.forget();
    }

    /// A message that arbora did not take waits as the next one.
    fn wait_again(&mut self, sent: Option<String>) {
        let Some(sent) = sent else { return };
        let shown = terminal_text(&sent);
        if matches!(self.entries.last(), Some(Entry::Person(text)) if *text == shown) {
            self.entries.pop();
            self.rows.forget();
        }
        self.queued.insert(0, sent);
    }

    fn tool_at(&self, id: &str) -> Option<usize> {
        let is = |entry: &Entry| matches!(entry, Entry::Tool(tool) if tool.id == id);
        self.entries.iter().rposition(is)
    }

    /// Whether a later message of the person came after this ended step. A model can use
    /// the name of a step again, and then it is another step.
    fn is_of_an_earlier_turn(&self, at: usize) -> bool {
        let ended = |tool: &Tool| !matches!(tool.state, ToolState::Running | ToolState::Pending);
        matches!(&self.entries[at], Entry::Tool(tool) if ended(tool))
            && self.entries[at..]
                .iter()
                .any(|entry| matches!(entry, Entry::Person(_)))
    }

    fn tool(&mut self, news: ToolNews) {
        let begins = news.title.is_some();
        let at = self
            .tool_at(&news.id)
            .filter(|at| !begins || !self.is_of_an_earlier_turn(*at))
            .unwrap_or_else(|| self.new_tool(&news));
        if let Entry::Tool(tool) = &mut self.entries[at] {
            let page = news.approval.as_deref().and_then(page_of);
            let page = page.zip(self.address.as_ref());
            tool.page = page
                .map(|(page, address)| format!("{address}{page}"))
                .or(tool.page.take());
            tool.change(news);
        }
        // The number and the end of its parts decide how a program is drawn.
        for part in super::rows::family(&self.entries, at) {
            self.rows.changed(part);
        }
    }

    /// A part of a call stands below that call and its other parts.
    fn new_tool(&mut self, news: &ToolNews) -> usize {
        let of_parent = |entry: &Entry| match entry {
            Entry::Tool(tool) => {
                Some(&tool.id) == news.parent.as_ref() || tool.parent == news.parent
            }
            _ => false,
        };
        let group = news
            .parent
            .as_ref()
            .and_then(|_| self.entries.iter().rposition(of_parent));
        let at = group.map_or(self.entries.len(), |last| last + 1);
        if at < self.entries.len() {
            self.rows.forget();
        }
        let (id, parent) = (news.id.clone(), news.parent.clone());
        let tool = Tool {
            id,
            parent,
            ..Tool::default()
        };
        self.entries.insert(at, Entry::Tool(tool));
        at
    }

    fn ended(&mut self, ending: Ending) {
        self.phase = Phase::Ready;
        let sent = self.sent.take();
        self.since = None;
        self.no_question();
        for (at, entry) in self.entries.iter_mut().enumerate() {
            if let Entry::Tool(tool) = entry
                && matches!(tool.state, ToolState::Running | ToolState::Pending)
            {
                tool.state = ToolState::Failed;
                self.rows.changed(at);
            }
        }
        match ending {
            Ending::Finished => {}
            Ending::Stopped => self.note("Stopped.", false),
            Ending::Failed(refusal) => {
                if refusal.reason.as_deref() == Some("model_not_available") {
                    self.model_gone();
                    self.wait_again(sent);
                }
                self.note(why(&refusal), true);
            }
        }
    }
}

impl Tool {
    fn change(&mut self, news: ToolNews) {
        if let Some(title) = news.title {
            // The tool in which a model writes a program that makes the steps.
            self.program = title == "run_code";
            self.title = match self.program {
                true => "Program".to_owned(),
                false => visible(&title),
            };
        }
        self.kind = news.kind.unwrap_or(self.kind);
        self.state = news.state.unwrap_or(self.state);
        self.came = news.came.as_deref().map(visible).or(self.came.take());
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

/// The path of the page for one question, when its number can stand in an address.
fn page_of(approval: &str) -> Option<String> {
    let plain = |c: char| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | ':');
    let plain = !approval.is_empty() && approval.chars().all(plain);
    plain.then(|| format!("/console/approve/{approval}"))
}

// contract: TUIG-RUNTIME-R029
/// What went wrong and what helps, in one line.
pub fn why(refusal: &Refusal) -> String {
    let helps = match refusal.reason.as_deref() {
        Some("model_not_available") if refusal.allowed.is_empty() => {
            "This model is not there, and no other one is open to you".to_owned()
        }
        Some("model_not_available") => {
            let names = refusal.allowed.join(", ");
            format!(
                "This model is not there for you, so the message was not sent. You can choose: {names}"
            )
        }
        Some("session_open_elsewhere") => {
            "This conversation is open in another window. Press Enter to take it here".to_owned()
        }
        Some("another_folder") => "This conversation belongs to another folder".to_owned(),
        Some("unknown_session") => "This conversation is not there any more".to_owned(),
        _ => String::new(),
    };
    if !helps.is_empty() {
        return format!("{helps}.");
    }
    match (&refusal.setting, &refusal.cause) {
        (Some(setting), _) => {
            format!("The turn ended at a limit. The setting {setting} in Arbora raises it.")
        }
        (_, Some(cause)) => format!("The turn failed: {}.", cause.trim_end_matches('.')),
        _ if refusal.message.is_empty() => "Arbora refused, without a reason.".to_owned(),
        _ => {
            let reason = refusal.reason.iter().map(|reason| format!(" ({reason})"));
            let message = refusal.message.trim_end_matches('.');
            format!("Arbora refused: {message}{}.", reason.collect::<String>())
        }
    }
}
