//! What the window shows, as values for a program that draws it (TUIG-RUNTIME-R042).
use super::actions::Action;
use super::diff::{Change, Mark};
use super::look::Look;
use super::panels::question_words;
use super::picker::Value as Picked;
use super::rows::{family, lone, state_words};
use super::talk::{Asking, Detail, Entry, Phase, Talk, Tool};
use super::tree;
use super::window::{Over, Window};
use crate::folder::question::Answer;
use serde_json::{Value, json};

fn phase(phase: Phase) -> &'static str {
    match phase {
        Phase::Opening => "opening",
        Phase::Ready => "ready",
        Phase::Running => "running",
        Phase::Stopping => "stopping",
        Phase::Away => "away",
        Phase::Closed => "closed",
    }
}

fn change(change: &Change) -> Value {
    let line = |line: &super::diff::DiffLine| {
        let mark = match line.mark {
            Mark::Same => " ",
            Mark::Added => "+",
            Mark::Removed => "-",
            Mark::Gap => "~",
        };
        json!([mark, line.number, line.text])
    };
    let lines: Vec<Value> = change.lines.iter().map(line).collect();
    json!({"added": change.added, "removed": change.removed, "lines": lines})
}

fn detail(detail: &Detail) -> Value {
    match detail {
        Detail::Text(text) => json!({"text": text}),
        Detail::Change(one) => json!({"change": change(one)}),
    }
}

pub fn answer_name(answer: Answer) -> &'static str {
    match answer {
        Answer::No => "no",
        Answer::Once => "once",
        Answer::Session => "session",
    }
}

fn question(asking: &Asking) -> Value {
    let answers: Vec<_> = asking.answers().iter().copied().map(answer_name).collect();
    let about = &asking.question;
    json!({
        "number": about.number, "words": question_words(asking), "detail": detail(&asking.detail),
        "answers": answers, "scope": about.scope, "dangers": about.dangers,
        "money": about.money, "call": about.call,
    })
}

fn plan(talk: &Talk) -> Vec<Value> {
    let words = |state| state_words(state, &Look::default());
    let steps = talk.steps.iter();
    steps
        .map(|step| json!({"text": step.text, "state": words(step.state).1}))
        .collect()
}

fn tab(talk: &Talk) -> Value {
    json!({
        "tab": talk.tab, "name": talk.name(), "folder": talk.folder, "branch": talk.branch,
        "session": talk.session, "model": talk.model, "phase": phase(talk.phase),
        "asking": talk.asking.as_ref().map(question), "news": talk.news, "plan": plan(talk),
        "queued": talk.queued, "elsewhere": talk.elsewhere, "edits_allowed": talk.edits_allowed,
        "usage": talk.usage, "away": talk.away, "lost": talk.lost, "no_model": talk.no_model,
    })
}

fn of_a_terminal(action: Action) -> bool {
    matches!(
        action,
        Action::Theme | Action::Fold | Action::ToEnd | Action::Help | Action::Quit
    )
}

fn over(window: &Window) -> Value {
    let Some(Over::Pick(picker)) = &window.over else {
        return Value::Null;
    };
    let items = picker.shown().into_iter().enumerate();
    // What only a terminal has stands in no list of another window.
    let items = items
        .filter(|(_, item)| !matches!(item.value, Picked::Act(action) if of_a_terminal(action)));
    let items: Vec<_> = items
        .map(|(at, item)| json!([at, item.name, item.about]))
        .collect();
    json!({"title": picker.title, "kind": format!("{:?}", picker.kind).to_lowercase(),
        "note": picker.note, "typed": picker.typed, "items": items})
}

fn bypass(window: &Window) -> Value {
    let session = window.talks.get(window.at);
    let session = session.and_then(|talk| talk.session.as_deref());
    let told = window.mode.told.clone().unwrap_or_default();
    json!({
        "known": window.mode.told.is_some(), "on": told.on, "allowed": told.allowed,
        "accepted": window.mode.accepted, "covers": told.covers, "stays": told.stays,
        "warning": told.warning, "why": window.mode.why, "page": window.bypass_page(),
        "label": window.mode.label(session, window.now_ms), "can_accept": window.can_accept(),
        "shown": matches!(window.over, Some(Over::Bypass)),
    })
}

// contract: TUIG-RUNTIME-R042
/// Everything of the window except the conversation itself.
pub fn state(window: &Window) -> Value {
    json!({
        "kind": "state", "at": window.talks.get(window.at).map(|talk| talk.tab),
        "tabs": window.talks.iter().map(tab).collect::<Vec<_>>(), "said": window.said,
        "lost": window.lost, "address": window.address, "over": over(window),
        "bypass": bypass(window), "earlier": window.sessions.len(),
    })
}

fn tool(tool: &Tool, alone: bool, hidden: bool) -> Value {
    json!({
        "k": "tool", "id": tool.id, "title": tool.title, "program": tool.program,
        "state": state_words(tool.state, &Look::default()).1, "came": tool.came,
        "page": tool.page, "below": tool.parent.is_some() && !alone, "hidden": hidden,
        "details": tool.details.iter().map(detail).collect::<Vec<_>>(),
    })
}

fn entry(entries: &[Entry], at: usize) -> Value {
    match &entries[at] {
        Entry::Person(text) => json!({"k": "person", "text": text.trim_end()}),
        Entry::Agent(text) => json!({"k": "agent", "text": text, "parts": tree::parts(text)}),
        Entry::Thought { text, .. } => json!({"k": "thought", "text": text.trim()}),
        Entry::Note { text, bad } => json!({"k": "note", "text": text, "bad": bad}),
        Entry::Tool(one) => {
            let group = family(entries, at);
            let alone = lone(entries, &group);
            tool(one, alone, alone && at == group.start)
        }
    }
}

// contract: TUIG-RUNTIME-R042
/// The parts of the shown conversation that changed since this was asked last.
pub fn changed(talk: &mut Talk) -> Option<Value> {
    let count = talk.entries.len();
    let (whole, fresh) = talk.rows.told(count)?;
    let one = |at: usize| json!([at, entry(&talk.entries, at)]);
    let parts: Vec<Value> = fresh.into_iter().map(one).collect();
    Some(
        json!({"kind": "entries", "tab": talk.tab, "count": count, "whole": whole,
        "parts": parts}),
    )
}
