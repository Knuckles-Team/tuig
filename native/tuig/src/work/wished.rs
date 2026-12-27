//! What a person does in a window that another program draws (TUIG-RUNTIME-R042).
//!
//! The same rules hold as for keys: an answer names the question that was shown, and an
//! answer that comes too soon counts for nothing.
use super::actions::{ACTIONS, Action};
use super::input::{answered, files, picked_in};
use super::picker::{Kind, Picker, Value as Picked};
use super::told::answer_name;
use super::window::{Deed, Over, Press, Window};
use crate::folder::question::Answer;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use serde_json::Value;
use std::path::PathBuf;

fn index(value: &Value) -> usize {
    let at = value["at"].as_u64().unwrap_or(u64::MAX);
    usize::try_from(at).unwrap_or(usize::MAX)
}

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().unwrap_or_default()
}

/// Whether the tab that is meant stands in front now; one that is gone is not.
fn shown(window: &mut Window, value: &Value) -> bool {
    let is = |talk: &super::talk::Talk| Some(talk.tab) == value["tab"].as_u64();
    let Some(at) = window.talks.iter().position(is) else {
        return false;
    };
    if at != window.at {
        window.show(at);
    }
    true
}

fn act(window: &mut Window, name: &str) -> Vec<Deed> {
    let known = ACTIONS.iter().find(|entry| entry.slash == name);
    match known.map(|entry| entry.action) {
        Some(Action::Stop) => window.stop().into_iter().collect(),
        Some(action) => window.act(action),
        None => Vec::new(),
    }
}

fn say(window: &mut Window, value: &Value) -> Vec<Deed> {
    let words = text(value, "text").to_owned();
    if words.trim().is_empty() {
        return Vec::new();
    }
    let next = window.talk().say(words);
    window.sent(window.at, next)
}

fn answer(window: &mut Window, value: &Value) -> Vec<Deed> {
    let asked = window.talk().asking.as_ref();
    let same = asked.map(|asking| asking.question.number) == value["number"].as_u64();
    let all = [Answer::No, Answer::Once, Answer::Session];
    let meant = all
        .into_iter()
        .find(|one| answer_name(*one) == text(value, "answer"));
    match meant.filter(|_| same && asked.is_some()) {
        Some(answer) => answered(window.talk(), answer),
        None => Vec::new(),
    }
}

/// Something in the list that stands over the conversation.
fn in_list(window: &mut Window, what: &str, value: &Value) -> Vec<Deed> {
    let Some(Over::Pick(picker)) = &mut window.over else {
        return Vec::new();
    };
    let picked = match what {
        "choose" => picker.take(index(value)),
        "delete" if picker.kind == Kind::Sessions => {
            picker.at = index(value);
            picker.key(KeyEvent::new(KeyCode::Delete, KeyModifiers::NONE))
        }
        _ => {
            picker.typed.clear();
            picker.write(text(value, "text"));
            return Vec::new();
        }
    };
    picked_in(window, picked)
}

fn press(value: &Value, what: &str) -> Option<Press> {
    Some(match what {
        "accept" => Press::Accept(value["yes"] == true),
        "off" => Press::Off,
        "look" => Press::Look,
        "dismiss" => Press::CloseOver,
        _ => return None,
    })
}

// contract: TUIG-RUNTIME-R042
/// Take one wish in; what has to be done comes back.
pub fn wish(window: &mut Window, value: &Value) -> Vec<Deed> {
    let what = text(value, "do");
    let of_tab = matches!(what, "say" | "answer" | "show" | "close" | "stop" | "take");
    if of_tab && !shown(window, value) {
        return Vec::new();
    }
    match what {
        "act" => act(window, text(value, "name")),
        "say" => say(window, value),
        "answer" => answer(window, value),
        "close" => window.act(Action::CloseTab),
        "stop" => window.stop().into_iter().collect(),
        "take" => window.take_here(),
        "open" => match std::fs::canonicalize(text(value, "folder")) {
            Ok(folder) if folder.is_dir() => vec![window.open(&folder)],
            _ => {
                window.said = "There is no such folder".to_owned();
                Vec::new()
            }
        },
        "choose" | "delete" | "filter" => in_list(window, what, value),
        _ => press(value, what).map_or_else(Vec::new, |press| window.press(press)),
    }
}

/// The files of the shown folder that a message can name.
pub fn named_files(window: &mut Window) -> Vec<String> {
    let picker: Picker = files(&PathBuf::from(&window.talk().folder).to_string_lossy());
    let name = |item: super::picker::Item| match item.value {
        Picked::File(name) => Some(name),
        _ => None,
    };
    picker.items.into_iter().filter_map(name).collect()
}
