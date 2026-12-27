//! Serves the steps of one conversation in its folder (TUIG-RUNTIME-R011.15).
//!
//! The server asks first and acts later. A yes is kept here for exactly one step and is
//! spent by it. A step that comes without its yes is asked about here, so a server can not
//! leave the question out.
use super::command::{Exit, RunningCommand};
use super::place::{Place, Refused};
use super::question::{Answer, Question};
use super::steps::Step;
use super::{danger, find};
use crate::coding_approval::{ApprovalRequest, Capability, Choice, CodingApprovalState};
use serde_json::{Value, json};
use std::collections::{BTreeMap, VecDeque};
use std::path::Path;
use std::pin::Pin;

const PERSON: &str = "person at the terminal";
const MAX_COMMANDS: usize = 16;
const DEFAULT_OUTPUT_BYTES: usize = 64 * 1024;

/// What the connection has to do next.
pub enum Act {
    /// Send this frame.
    Send(Value),
    /// Show this question; its answer comes back through [`Host::answer`].
    Ask(Question),
    /// Answer with how the command ended, when it has.
    WhenEnded(Value, Pin<Box<dyn Future<Output = Exit> + Send>>),
    /// Answer with the result of this work, which can take long.
    Work(Value, Box<dyn FnOnce() -> Result<Value, Refused> + Send>),
}

enum Origin {
    /// The server asks before a step in the folder.
    Permission,
    /// The server asks about a call that leaves the folder; nothing is done here.
    Call,
    /// The step came without a question; it runs on a yes, with these parameters.
    Effect(Value),
}

struct Asked {
    question: Question,
    origin: Origin,
    reply_to: Value,
}

pub struct Host {
    session: String,
    place: Place,
    state: CodingApprovalState,
    granted: Vec<Step>,
    edits_allowed: bool,
    /// The person of this window lets the mode of arbora answer for them.
    bypass: bool,
    asked: VecDeque<Asked>,
    commands: BTreeMap<String, RunningCommand>,
    numbers: u64,
}

pub fn answered(id: &Value, result: Result<Value, Refused>) -> Value {
    match result {
        Ok(result) => json!({"jsonrpc": "2.0", "id": id, "result": result}),
        Err(refused) => json!({"jsonrpc": "2.0", "id": id, "error": {
            "code": -32001, "message": refused.reason(), "data": {"reason": refused.reason()},
        }}),
    }
}

impl Host {
    pub fn new(session: &str, folder: &Path) -> Result<Self, Refused> {
        let place = Place::new(folder)?;
        let root = place.root().to_string_lossy().into_owned();
        let mut state = CodingApprovalState::new(session.to_owned(), root, Capability::ALL.into());
        state.set_connected(true);
        Ok(Self {
            session: session.to_owned(),
            place,
            state,
            granted: Vec::new(),
            edits_allowed: false,
            bypass: false,
            asked: VecDeque::new(),
            commands: BTreeMap::new(),
            numbers: 0,
        })
    }

    /// Whether plain edits need no question until this session ends.
    pub fn edits_allowed(&self) -> bool {
        self.edits_allowed
    }

    /// Take the yes for the session back.
    pub fn ask_again(&mut self) {
        self.edits_allowed = false;
    }

    /// Whether a step that arbora marks as answered by its mode runs without a question here.
    pub fn accept_bypass(&mut self, accepted: bool) {
        self.bypass = accepted;
    }

    /// The connection is gone, and with it every question; whether one was open.
    ///
    /// Arbora asks again over the next connection. A yes that it has already stays with its step.
    pub fn detached(&mut self) -> bool {
        if let Some(preview) = self.state.preview() {
            let _ = self.state.decide(&preview, Choice::Deny, PERSON);
        }
        let asked = !self.asked.is_empty();
        self.asked.clear();
        asked
    }

    /// The decisions of this conversation: names only, no file text.
    pub fn evidence(&self) -> String {
        self.state.evidence_text()
    }

    /// Serve one request of the server.
    pub fn request(&mut self, id: Value, method: &str, params: &Value) -> Vec<Act> {
        match self.serve(&id, method, params) {
            Ok(acts) => acts,
            Err(refused) => vec![Act::Send(answered(&id, Err(refused)))],
        }
    }

    fn serve(&mut self, id: &Value, method: &str, params: &Value) -> Result<Vec<Act>, Refused> {
        let place = self.place.clone();
        let text = |key: &str| params[key].as_str().unwrap_or_default().to_owned();
        let act = match method {
            "session/request_permission" => return self.permission(id, params),
            "fs/write_text_file" => return self.effect(id, Step::change(&place, params)?, params),
            "terminal/create" => return self.effect(id, Step::command(&place, params)?, params),
            "fs/read_text_file" => return self.reading(id, params),
            "_fs/list_files" => {
                let path = text("path");
                let work = move || find::list(&place, &path).map(|text| json!({"content": text}));
                Act::Work(id.clone(), Box::new(work))
            }
            "_fs/search_files" => {
                let wanted = text("pattern");
                let work =
                    move || find::search(&place, &wanted).map(|text| json!({"content": text}));
                Act::Work(id.clone(), Box::new(work))
            }
            "terminal/wait_for_exit" => {
                Act::WhenEnded(id.clone(), Box::pin(self.command(params)?.ended()))
            }
            _ => Act::Send(answered(id, Ok(self.watch(method, params)?))),
        };
        Ok(vec![act])
    }

    fn command(&self, params: &Value) -> Result<&RunningCommand, Refused> {
        let name = params["terminalId"].as_str().ok_or(Refused::NotFound)?;
        self.commands.get(name).ok_or(Refused::NotFound)
    }

    /// The steps on a command that this conversation started.
    fn watch(&mut self, method: &str, params: &Value) -> Result<Value, Refused> {
        match method {
            "terminal/output" => Ok(self.command(params)?.output()),
            "terminal/kill" => {
                self.command(params)?.kill();
                Ok(json!({}))
            }
            "terminal/release" => {
                self.command(params)?;
                self.commands
                    .remove(params["terminalId"].as_str().unwrap_or_default());
                Ok(json!({}))
            }
            _ => Err(Refused::NotGranted),
        }
    }

    /// Read a file. One with secrets needs its own yes, also when only a link leads there.
    fn reading(&mut self, id: &Value, params: &Value) -> Result<Vec<Act>, Refused> {
        let named = params["path"].as_str().ok_or(Refused::NotGranted)?;
        let target = self.place.target(named)?;
        let secret = danger::holds_secrets(&self.place.name(&target));
        let step = Step::Read { target };
        let known = self.bypass && danger::holds_secrets(named);
        if !secret || known || self.take_yes(&step) {
            return Ok(vec![Act::Send(answered(id, read(&self.place, params)))]);
        }
        let question = self.question(step, false);
        self.ask(question, Origin::Effect(params.clone()), id)
    }
}

impl Host {
    /// Spend the yes that the person gave for exactly this step.
    fn take_yes(&mut self, step: &Step) -> bool {
        let at = self.granted.iter().position(|yes| step.is_what_was(yes));
        at.map(|at| self.granted.remove(at)).is_some()
    }

    /// A question about a call that leaves the folder; arbora does it or leaves it.
    fn leaving(&mut self, id: &Value, params: &Value) -> Result<Vec<Act>, Refused> {
        let (call, about) = (&params["toolCall"], &params["_meta"]["arbora"]);
        let wider = params["options"].as_array().into_iter().flatten();
        let mut wider = wider.filter(|option| option["kind"] == "allow_always");
        let scope = wider.next().and_then(|option| option["name"].as_str());
        let mut question = self.question(
            Step::call(call, about["why"].as_str().unwrap_or(""))?,
            false,
        );
        question.scope = scope.map(|name| name.trim_start_matches("Yes, ").to_owned());
        question.money = about["money"] == true;
        question.dangers = said_dangers(about);
        self.ask(question, Origin::Call, id)
    }

    fn permission(&mut self, id: &Value, params: &Value) -> Result<Vec<Act>, Refused> {
        let kind = params["_meta"]["arbora"]["kind"].as_str();
        if matches!(kind, Some("connector" | "outgoing")) {
            return self.leaving(id, params);
        }
        let call = &params["toolCall"];
        let step = Step::asked(&self.place, call)?;
        if self.edits_allowed && step.can_stand(&self.place) {
            self.granted.push(step);
            return Ok(vec![Act::Send(answered(id, Ok(chosen("allow_once"))))]);
        }
        let offered = |kind: &str| {
            let options = params["options"].as_array();
            options.is_some_and(|all| all.iter().any(|option| option["kind"] == kind))
        };
        let mut question = self.question(step, offered("allow_always"));
        question.call = call["toolCallId"].as_str().map(str::to_owned);
        for said in said_dangers(&params["_meta"]["arbora"]) {
            if !question.dangers.contains(&said) {
                question.dangers.push(said);
            }
        }
        self.ask(question, Origin::Permission, id)
    }

    /// Do a step that has its yes, or ask about it here.
    fn effect(&mut self, id: &Value, step: Step, params: &Value) -> Result<Vec<Act>, Refused> {
        let with_yes = self.granted.iter().position(|yes| step.is_what_was(yes));
        if let Some(at) = with_yes {
            // The step that the person saw is done, with the text that it started from.
            let seen = self.granted.remove(at);
            return Ok(vec![self.done(id, &seen, params)]);
        }
        let by_mode = self.bypass && params["_meta"]["arbora"]["bypass"] == true;
        if by_mode || (self.edits_allowed && step.can_stand(&self.place)) {
            return Ok(vec![self.done(id, &step, params)]);
        }
        let question = self.question(step, true);
        let limits = json!({"outputByteLimit": params["outputByteLimit"]});
        self.ask(question, Origin::Effect(limits), id)
    }

    fn done(&mut self, id: &Value, step: &Step, params: &Value) -> Act {
        let result = match step {
            Step::Change { .. } => step.change_in(&self.place).map(|()| Value::Null),
            Step::Run { .. } => self.started(step, params),
            Step::Read { .. } => read(&self.place, params),
            Step::Call { .. } => Err(Refused::NotGranted),
        };
        Act::Send(answered(id, result))
    }

    fn started(&mut self, step: &Step, params: &Value) -> Result<Value, Refused> {
        if self.commands.len() >= MAX_COMMANDS {
            return Err(Refused::TooLarge);
        }
        let asked = params["outputByteLimit"].as_u64();
        let limit = asked.and_then(|n| usize::try_from(n).ok());
        let running = step.start(limit.unwrap_or(DEFAULT_OUTPUT_BYTES))?;
        self.numbers += 1;
        let name = format!("command-{}", self.numbers);
        self.commands.insert(name.clone(), running);
        Ok(json!({"terminalId": name}))
    }

    fn question(&mut self, step: Step, for_session: bool) -> Question {
        self.numbers += 1;
        let scope = (for_session && step.can_stand(&self.place)).then(|| {
            let folder = self.place.root().display();
            format!("edits inside {folder}, until this session ends")
        });
        let place = match &step {
            Step::Change { target, .. } => self.place.name(target),
            Step::Run { folder, .. } => self.place.name(folder),
            Step::Read { target } => self.place.name(target),
            Step::Call { name, .. } => name.clone(),
        };
        Question {
            number: self.numbers,
            dangers: step.dangers(&self.place),
            step,
            place,
            scope,
            call: None,
            money: false,
        }
    }
}

impl Host {
    fn ask(&mut self, question: Question, origin: Origin, id: &Value) -> Result<Vec<Act>, Refused> {
        self.asked.push_back(Asked {
            question,
            origin,
            reply_to: id.clone(),
        });
        // One question at a time; the next one comes with the answer to this one.
        if self.asked.len() == 1 {
            Ok(self.show_next())
        } else {
            Ok(Vec::new())
        }
    }

    fn show_next(&mut self) -> Vec<Act> {
        let Some(next) = self.asked.front() else {
            return Vec::new();
        };
        let request = ApprovalRequest {
            session_id: self.session.clone(),
            request_id: next.question.number.to_string(),
            workspace_root: self.place.root().to_string_lossy().into_owned(),
            content: next.question.step.content(&self.place),
        };
        if self.state.receive(request).is_err() {
            let asked = self.asked.pop_front();
            let refused = asked.map(|a| Act::Send(answered(&a.reply_to, Err(Refused::NotGranted))));
            return refused.into_iter().chain(self.show_next()).collect();
        }
        vec![Act::Ask(next.question.clone())]
    }

    /// The person's answer to the question with this number; an old number changes nothing.
    pub fn answer(&mut self, number: u64, answer: Answer) -> Vec<Act> {
        let current = self.asked.front().is_some_and(|a| {
            a.question.number == number && (answer != Answer::Session || a.question.scope.is_some())
        });
        let Some(preview) = self.state.preview().filter(|_| current) else {
            return Vec::new();
        };
        let choice = if answer == Answer::No {
            Choice::Deny
        } else {
            Choice::Approve
        };
        if self.state.decide(&preview, choice, PERSON).is_err() {
            return Vec::new();
        }
        let Some(asked) = self.asked.pop_front() else {
            return Vec::new();
        };
        let here = !matches!(asked.origin, Origin::Call);
        self.edits_allowed |= here && answer == Answer::Session;
        let mut acts = vec![self.settled(asked, answer)];
        acts.extend(self.show_next());
        acts
    }

    fn settled(&mut self, asked: Asked, answer: Answer) -> Act {
        let (id, step) = (asked.reply_to, asked.question.step);
        match (asked.origin, answer) {
            (Origin::Permission | Origin::Call, Answer::No) => {
                Act::Send(answered(&id, Ok(chosen("reject"))))
            }
            (Origin::Call, yes) => Act::Send(answered(&id, Ok(chosen(option_of(yes))))),
            (Origin::Permission, yes) => {
                self.granted.push(step);
                Act::Send(answered(&id, Ok(chosen(option_of(yes)))))
            }
            (Origin::Effect(_), Answer::No) => Act::Send(answered(&id, Err(Refused::Denied))),
            (Origin::Effect(params), _) => self.done(&id, &step, &params),
        }
    }

    /// The turn was stopped: nothing that was open can still happen.
    pub fn stop(&mut self) -> Vec<Act> {
        self.granted.clear();
        self.commands.clear();
        let closed = json!({"outcome": {"outcome": "cancelled"}});
        let mut acts = Vec::new();
        while let Some(asked) = self.asked.pop_front() {
            if let Some(preview) = self.state.preview() {
                let _ = self.state.decide(&preview, Choice::Deny, PERSON);
            }
            let result = match asked.origin {
                Origin::Permission | Origin::Call => Ok(closed.clone()),
                Origin::Effect(_) => Err(Refused::Denied),
            };
            acts.push(Act::Send(answered(&asked.reply_to, result)));
        }
        acts
    }
}

fn option_of(yes: Answer) -> &'static str {
    match yes {
        Answer::No => "reject",
        Answer::Once => "allow_once",
        Answer::Session => "allow_always",
    }
}

/// What the server says that the person should look at.
fn said_dangers(about: &Value) -> Vec<String> {
    let listed = about["dangers"].as_array().into_iter().flatten();
    let why = std::iter::once(&about["why"]);
    let said = listed.chain(why).filter_map(Value::as_str);
    said.filter(|text| !text.is_empty())
        .map(str::to_owned)
        .collect()
}

fn chosen(option: &str) -> Value {
    json!({"outcome": {"outcome": "selected", "optionId": option}})
}

fn read(place: &Place, params: &Value) -> Result<Value, Refused> {
    let target = place.target(params["path"].as_str().ok_or(Refused::NotGranted)?)?;
    let text = place.text(&target)?.ok_or(Refused::NotFound)?;
    let number = |key: &str| {
        params[key]
            .as_u64()
            .map(|n| usize::try_from(n).unwrap_or(usize::MAX))
    };
    let (first, count) = (number("line"), number("limit"));
    if first.is_none() && count.is_none() {
        return Ok(json!({"content": text}));
    }
    let lines = text.split_inclusive('\n');
    let wanted = lines
        .skip(first.unwrap_or(1).saturating_sub(1))
        .take(count.unwrap_or(usize::MAX));
    Ok(json!({"content": wanted.collect::<String>()}))
}
