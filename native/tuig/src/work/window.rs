//! One window with its tabs. It holds what the person sees and never waits for anything:
//! what has to be done comes back as deeds.
use super::actions::Action;
use super::mode::{Mode, Told};
use super::picker::{Item, Kind, Picker, Value};
use super::talk::{Entry, Phase, Talk, why};
use crate::door::client::Wish;
use crate::door::news::{Listed, News};
use crate::door::wire::Refusal;
use std::path::{Path, PathBuf};
use std::time::Instant;

/// What the loop has to do after an event or after news.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Deed {
    Ask(Wish),
    Run(Errand),
    Theme,
    Copy(String),
    Quit,
}

/// A served operation for the window, or a page for the person.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Errand {
    Models,
    Bypass,
    BypassOff,
    Page(String),
}

/// A model that the person can choose.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Model {
    pub id: String,
    pub name: String,
    pub provider: String,
    pub default: bool,
}

/// What came back from an errand.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Heard {
    Models(Result<Vec<Model>, Refusal>),
    Bypass(Result<Told, Refusal>),
    Note(String),
}

pub enum Over {
    Pick(Picker),
    Bypass,
    Help,
}

/// What a click on a word of the screen does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Press {
    Act(Action),
    Accept(bool),
    Off,
    Look,
    Page(String),
    CloseOver,
}

pub struct Window {
    pub talks: Vec<Talk>,
    pub at: usize,
    pub over: Option<Over>,
    /// Where arbora is; `None` for the local one beside this program.
    pub address: Option<String>,
    pub mode: Mode,
    pub sessions: Vec<Listed>,
    /// A short answer to the last action.
    pub said: String,
    /// The connection is over for good, and why.
    pub lost: Option<String>,
    pub quiet: bool,
    /// The home folder of the person.
    pub home: String,
    pub now_ms: u64,
    pub started: Instant,
    numbers: u64,
    /// The newest conversation of the folder is wanted, and the list is on its way.
    resume: bool,
}

impl Window {
    pub fn new(address: Option<String>) -> Self {
        Self {
            talks: Vec::new(),
            at: 0,
            over: None,
            address,
            mode: Mode::default(),
            sessions: Vec::new(),
            said: String::new(),
            lost: None,
            quiet: false,
            home: String::new(),
            now_ms: 0,
            started: Instant::now(),
            numbers: 0,
            resume: false,
        }
    }

    /// The conversation that is shown; there is always one.
    pub fn talk(&mut self) -> &mut Talk {
        if self.talks.is_empty() {
            self.talks.push(Talk::new("/"));
        }
        self.at = self.at.min(self.talks.len() - 1);
        &mut self.talks[self.at]
    }

    fn add(&mut self, folder: &Path) -> u64 {
        self.numbers += 1;
        let mut talk = Talk::new(folder.to_string_lossy());
        (talk.tab, talk.address) = (self.numbers, self.address.clone());
        talk.branch = branch(folder);
        // A new conversation goes on with the model that the person works with.
        talk.model = self.talks.get(self.at).and_then(|talk| talk.model.clone());
        self.talks.push(talk);
        self.show(self.talks.len() - 1);
        self.numbers
    }

    /// The first tab: a new conversation, or the newest one of the folder.
    pub fn begin(&mut self, folder: &Path, prompt: Option<String>, resume: bool) -> Vec<Deed> {
        self.resume = resume;
        let mut deeds = Vec::new();
        if resume {
            self.add(folder);
            self.talk().queued.extend(prompt);
        } else {
            deeds.push(self.open(folder));
            self.talk().queued.extend(prompt);
        }
        if self.address.is_some() {
            deeds.push(Deed::Ask(Wish::List { folder: None }));
        }
        deeds
    }

    /// Open the newest conversation of the folder, once the list is there.
    fn go_on(&mut self) -> Vec<Deed> {
        if !std::mem::take(&mut self.resume) {
            return Vec::new();
        }
        let folder = self.talk().folder.clone();
        let here = self
            .sessions
            .iter()
            .filter(|listed| listed.folder == folder);
        let newest = here.max_by(|a, b| a.updated.cmp(&b.updated)).cloned();
        let talk = self.talk();
        let (tab, queued) = (talk.tab, std::mem::take(&mut talk.queued));
        let Some(listed) = newest else {
            self.talk().queued = queued;
            self.said = "There is no earlier conversation in this folder".to_owned();
            let folder = PathBuf::from(folder);
            return vec![Deed::Ask(Wish::Open { tab, folder })];
        };
        let deeds = self.load(&listed, false);
        self.talk().queued = queued;
        deeds
    }

    pub fn open(&mut self, folder: &Path) -> Deed {
        let tab = self.add(folder);
        let folder = folder.to_owned();
        Deed::Ask(Wish::Open { tab, folder })
    }

    // contract: TUIG-RUNTIME-R030.1
    /// Open an earlier conversation, or go to it when a tab has it already.
    pub fn load(&mut self, listed: &Listed, take: bool) -> Vec<Deed> {
        let known = |talk: &Talk| {
            talk.session.as_ref() == Some(&listed.session) && talk.phase != Phase::Closed
        };
        if let Some(at) = self.talks.iter().position(known) {
            self.show(at);
            return Vec::new();
        }
        let folder = PathBuf::from(&listed.folder);
        if !folder.is_dir() {
            self.said = format!("{} is not on this machine", listed.folder);
            return Vec::new();
        }
        // An empty tab makes place for it.
        let mut deeds = Vec::new();
        if self.talk().is_empty() {
            deeds.extend(self.close());
        }
        let tab = self.add(&folder);
        let session = listed.session.clone();
        let talk = self.talk();
        talk.title.clone_from(&listed.title);
        // It has a model of its own, and not the one of the tab beside it.
        (talk.model, talk.restores) = (None, true);
        talk.session = Some(session.clone());
        deeds.push(Deed::Ask(Wish::Load {
            tab,
            folder,
            session,
            take,
        }));
        deeds
    }

    /// Take a conversation out of the window that has it now.
    pub fn take_here(&mut self) -> Vec<Deed> {
        let talk = self.talk();
        talk.elsewhere = false;
        talk.phase = Phase::Opening;
        let (tab, folder) = (talk.tab, PathBuf::from(&talk.folder));
        let take = true;
        let wish = |session| Wish::Load {
            tab,
            folder,
            session,
            take,
        };
        let session = talk.session.clone();
        session.map(wish).map(Deed::Ask).into_iter().collect()
    }

    pub fn show_known(&mut self, at: usize) {
        if at < self.talks.len() {
            self.show(at);
        }
    }

    pub fn show(&mut self, at: usize) {
        self.at = at.min(self.talks.len().saturating_sub(1));
        self.said.clear();
        for (other, talk) in self.talks.iter_mut().enumerate() {
            if other == at {
                talk.news = false;
            } else {
                talk.rows.forget();
            }
        }
    }

    /// Close the shown tab.
    fn close(&mut self) -> Option<Deed> {
        if self.talks.is_empty() {
            return None;
        }
        let talk = self.talks.remove(self.at);
        self.show(self.at.min(self.talks.len().saturating_sub(1)));
        Some(Deed::Ask(Wish::Close { tab: talk.tab }))
    }

    // contract: TUIG-RUNTIME-R037.1
    pub fn act(&mut self, action: Action) -> Vec<Deed> {
        self.over = None;
        self.said.clear();
        match action {
            Action::Palette => self.over = Some(Over::Pick(Picker::actions())),
            Action::Help => self.over = Some(Over::Help),
            Action::New => {
                let folder = PathBuf::from(&self.talk().folder);
                return vec![self.open(&folder)];
            }
            Action::Folder => {
                let folder = PathBuf::from(&self.talk().folder);
                self.over = Some(Over::Pick(Picker::folders(&folder, &self.home)));
            }
            Action::CloseTab => return self.close_tab(),
            Action::Next | Action::Previous => {
                let count = self.talks.len().max(1);
                let step = if action == Action::Next { 1 } else { count - 1 };
                self.show((self.at + step) % count);
            }
            Action::Sessions => return self.ask_sessions(),
            Action::Model | Action::Bypass => return self.ask_arbora(action),
            Action::Stop => return self.stop().into_iter().collect(),
            Action::AskAgain => {
                let tab = self.talk().tab;
                return vec![Deed::Ask(Wish::AskAgain { tab })];
            }
            Action::Copy => return self.copy(),
            Action::Fold => self.talk().fold_last(),
            Action::ToEnd => self.talk().above_end = 0,
            Action::Theme => return vec![Deed::Theme],
            Action::Quit => return vec![Deed::Quit],
        }
        Vec::new()
    }
}

impl Window {
    /// The last tab makes place for a new one, so the window never stands empty.
    fn close_tab(&mut self) -> Vec<Deed> {
        if self.talk().phase == Phase::Running && self.talk().closing.is_none() {
            self.talk().closing = Some(Instant::now());
            self.said = "The turn still runs. The same key again stops it and closes".to_owned();
            return Vec::new();
        }
        let folder = PathBuf::from(&self.talk().folder);
        let mut deeds: Vec<Deed> = self.close().into_iter().collect();
        if self.talks.is_empty() {
            deeds.push(self.open(&folder));
        }
        deeds
    }

    fn ask_sessions(&mut self) -> Vec<Deed> {
        let mut picker = Picker::new(Kind::Sessions, self.session_items());
        picker.note = "Arbora is asked for the list".to_owned();
        self.over = Some(Over::Pick(picker));
        vec![Deed::Ask(Wish::List { folder: None })]
    }

    /// The conversations of this folder first, each part with the newest one first.
    fn session_items(&mut self) -> Vec<Item> {
        let folder = self.talk().folder.clone();
        let mut sessions = self.sessions.clone();
        sessions.sort_by(|a, b| b.updated.cmp(&a.updated));
        sessions.sort_by_key(|listed| listed.folder != folder);
        let item = |listed: Listed| {
            let title = super::diff::visible(&listed.title.replace('\n', " "));
            let when = listed
                .updated
                .get(..16)
                .unwrap_or(&listed.updated)
                .replace('T', " ");
            Item {
                name: if title.is_empty() {
                    "Without a title".to_owned()
                } else {
                    title
                },
                about: format!("{when}  {}", super::diff::visible(&listed.folder)),
                value: Value::Session(listed),
            }
        };
        sessions.into_iter().map(item).collect()
    }

    fn ask_arbora(&mut self, action: Action) -> Vec<Deed> {
        if self.address.is_none() {
            self.said = "Only a running Arbora has this, not the local one".to_owned();
            return Vec::new();
        }
        if action == Action::Bypass {
            self.over = Some(Over::Bypass);
            return vec![Deed::Run(Errand::Bypass)];
        }
        let mut picker = Picker::new(Kind::Models, Vec::new());
        picker.note = "Arbora is asked for the models".to_owned();
        self.over = Some(Over::Pick(picker));
        vec![Deed::Run(Errand::Models)]
    }

    pub fn stop(&mut self) -> Option<Deed> {
        let talk = self.talk();
        if talk.phase != Phase::Running {
            return None;
        }
        talk.phase = Phase::Stopping;
        talk.asking = None;
        talk.at_question = false;
        let tab = talk.tab;
        Some(Deed::Ask(Wish::Stop { tab }))
    }

    fn copy(&mut self) -> Vec<Deed> {
        let entries = self.talk().entries.iter().rev();
        let mut answers = entries.filter_map(|entry| match entry {
            Entry::Agent(text) => Some(text.trim().to_owned()),
            _ => None,
        });
        let Some(text) = answers.next() else {
            self.said = "There is no answer to copy yet".to_owned();
            return Vec::new();
        };
        self.said = "The last answer is copied".to_owned();
        vec![Deed::Copy(text)]
    }

    pub fn press(&mut self, press: Press) -> Vec<Deed> {
        match press {
            Press::Act(action) => return self.act(action),
            Press::Accept(accepted) => {
                self.mode.accepted = accepted;
                self.over = None;
                return vec![Deed::Ask(Wish::AcceptBypass { accepted })];
            }
            Press::Off => {
                self.mode.accepted = false;
                let accepted = false;
                let here = Deed::Ask(Wish::AcceptBypass { accepted });
                return vec![here, Deed::Run(Errand::BypassOff)];
            }
            Press::Look => return vec![Deed::Run(Errand::Bypass)],
            Press::Page(page) => return vec![Deed::Run(Errand::Page(page))],
            Press::CloseOver => self.over = None,
        }
        Vec::new()
    }

    /// The mode is on, and the person did not let it count here yet.
    pub fn can_accept(&self) -> bool {
        self.mode.told.as_ref().is_some_and(|told| told.on) && !self.mode.accepted
    }

    /// The page of arbora where the person switches the mode on.
    pub fn bypass_page(&self) -> Option<String> {
        let told = self.mode.told.as_ref()?;
        let page = told.page.starts_with('/').then_some(&told.page)?;
        Some(format!("{}{page}", self.address.as_ref()?))
    }
}

impl Window {
    // contract: TUIG-RUNTIME-R034.1
    /// Take the news of the connection in.
    pub fn receive(&mut self, news: News) -> Vec<Deed> {
        let tab = match &news {
            News::Listed(listed) => {
                self.listed(listed.clone());
                return self.go_on();
            }
            News::Deleted { session, refused } => {
                self.deleted(session, refused.as_ref());
                return Vec::new();
            }
            News::Connected | News::Away(_) | News::Lost(_) => return self.for_all(&news),
            other => other.tab(),
        };
        let Some(at) = self.talks.iter().position(|talk| talk.tab == tab) else {
            return Vec::new();
        };
        let ends = matches!(news, News::Ended { .. });
        let calls = ends || matches!(news, News::Question { .. });
        let talk = &mut self.talks[at];
        let next = talk.receive(news);
        if ends {
            talk.closing = None;
            talk.branch = branch(Path::new(&talk.folder));
        }
        if at != self.at {
            talk.news |= calls;
            talk.rows.forget();
        }
        self.sent(at, next)
    }

    fn for_all(&mut self, news: &News) -> Vec<Deed> {
        if let News::Lost(why) = news {
            self.lost = Some(why.clone());
        }
        let count = self.talks.len();
        let mut deeds = Vec::new();
        for at in 0..count {
            let next = self.talks[at].receive(news.clone());
            deeds.extend(self.sent(at, next));
        }
        deeds
    }

    /// The deed for a message that goes out now.
    pub fn sent(&mut self, at: usize, text: Option<String>) -> Vec<Deed> {
        let Some(text) = text else {
            return self.ask_model(at);
        };
        let talk = &self.talks[at];
        let (tab, model) = (talk.tab, talk.model.clone());
        let mut deeds = vec![Deed::Ask(Wish::Say { tab, text, model })];
        if self.address.is_some() {
            // The person sees at each turn whether something answers for them.
            deeds.push(Deed::Run(Errand::Bypass));
        }
        deeds
    }

    /// Bring the list of the models up for a conversation that has lost its own.
    fn ask_model(&mut self, at: usize) -> Vec<Deed> {
        if at != self.at || self.over.is_some() || !std::mem::take(&mut self.talks[at].asks_model) {
            return Vec::new();
        }
        self.ask_arbora(Action::Model)
    }

    fn listed(&mut self, listed: Result<Vec<Listed>, Refusal>) {
        let note = match listed {
            Ok(all) => {
                self.sessions = all;
                match self.sessions.is_empty() {
                    true => "There are no earlier conversations".to_owned(),
                    false => "Enter opens  Delete deletes".to_owned(),
                }
            }
            Err(refusal) => why(&refusal),
        };
        let items = self.session_items();
        if let Some(Over::Pick(picker)) = &mut self.over
            && picker.kind == Kind::Sessions
        {
            (picker.items, picker.note) = (items, note);
        }
    }

    fn deleted(&mut self, session: &str, refused: Option<&Refusal>) {
        let note = match refused {
            Some(refusal) => why(refusal),
            None => {
                self.sessions.retain(|listed| listed.session != session);
                "The conversation is deleted".to_owned()
            }
        };
        let items = self.session_items();
        match &mut self.over {
            Some(Over::Pick(picker)) if picker.kind == Kind::Sessions => {
                (picker.items, picker.note) = (items, note);
            }
            _ => self.said = note,
        }
    }

    pub fn heard(&mut self, heard: Heard) -> Vec<Deed> {
        match heard {
            Heard::Note(text) => self.said = text,
            Heard::Models(models) => self.show_models(models),
            Heard::Bypass(Ok(told)) => {
                self.mode.why.clear();
                let ended = !told.on && self.mode.accepted;
                self.mode.told = Some(told);
                if ended {
                    // The next time that it is on, the person is asked here again.
                    self.mode.accepted = false;
                    let accepted = false;
                    return vec![Deed::Ask(Wish::AcceptBypass { accepted })];
                }
            }
            Heard::Bypass(Err(refusal)) => self.mode.why = why(&refusal),
        }
        Vec::new()
    }

    fn show_models(&mut self, models: Result<Vec<Model>, Refusal>) {
        let Some(Over::Pick(picker)) = &mut self.over else {
            return;
        };
        if picker.kind != Kind::Models {
            return;
        }
        let models = match models {
            Ok(models) => models,
            Err(refusal) => {
                picker.note = why(&refusal);
                return;
            }
        };
        let first = Item {
            name: "The choice of Arbora".to_owned(),
            about: String::new(),
            value: Value::Model(None),
        };
        let item = |model: Model| Item {
            about: match model.default {
                true => format!("{}  {}  default", model.id, model.provider),
                false => format!("{}  {}", model.id, model.provider),
            },
            name: super::diff::visible(&model.name),
            value: Value::Model(Some(model.id)),
        };
        picker.items = std::iter::once(first)
            .chain(models.into_iter().map(item))
            .collect();
        picker.note = "It counts from the next message on, in this tab".to_owned();
    }

    /// Whether something on the screen moves by itself now.
    pub fn moves(&self) -> bool {
        self.talks.iter().any(Talk::works)
    }

    /// The title of the terminal: who waits comes first.
    pub fn title(&self) -> String {
        let waits = self
            .talks
            .iter()
            .filter(|talk| talk.asking.is_some())
            .count();
        let name = self.talks.get(self.at).map_or("", Talk::name);
        match waits {
            0 => format!("{name} - tuig"),
            _ => format!("? {waits} waiting - {name} - tuig"),
        }
    }
}

/// The branch that the folder stands on, when it belongs to a repository.
pub fn branch(folder: &Path) -> Option<String> {
    let git = folder
        .ancestors()
        .map(|up| up.join(".git"))
        .find(|git| git.exists())?;
    let git = if git.is_file() {
        let text = std::fs::read_to_string(&git).ok()?;
        git.parent()?.join(text.strip_prefix("gitdir:")?.trim())
    } else {
        git
    };
    let head = std::fs::read_to_string(git.join("HEAD")).ok()?;
    let name = head.trim().strip_prefix("ref: refs/heads/");
    let name = name.map_or_else(|| head.trim().chars().take(8).collect(), str::to_owned);
    Some(super::diff::visible(&name))
}
