//! Every action of the window: its name, its key and its word after a slash.
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Palette,
    New,
    Folder,
    CloseTab,
    Next,
    Previous,
    Sessions,
    Model,
    Bypass,
    Stop,
    AskAgain,
    Fold,
    Copy,
    ToEnd,
    Theme,
    Help,
    Quit,
}

pub struct Entry {
    pub action: Action,
    pub slash: &'static str,
    pub name: &'static str,
    code: KeyCode,
    modifiers: KeyModifiers,
    /// The key in words.
    pub key: &'static str,
}

const fn entry(
    action: Action,
    (slash, name): (&'static str, &'static str),
    (code, modifiers, key): (KeyCode, KeyModifiers, &'static str),
) -> Entry {
    Entry {
        action,
        slash,
        name,
        code,
        modifiers,
        key,
    }
}

const CONTROL: KeyModifiers = KeyModifiers::CONTROL;
const ALT: KeyModifiers = KeyModifiers::ALT;
const PLAIN: KeyModifiers = KeyModifiers::NONE;

pub const ACTIONS: &[Entry] = &[
    entry(
        Action::New,
        ("new", "New conversation in this folder"),
        (KeyCode::Char('t'), CONTROL, "Ctrl+T"),
    ),
    entry(
        Action::Folder,
        ("folder", "New conversation in another folder"),
        (KeyCode::F(7), PLAIN, "F7"),
    ),
    entry(
        Action::Sessions,
        ("sessions", "Earlier conversations"),
        (KeyCode::F(2), PLAIN, "F2"),
    ),
    entry(
        Action::Model,
        ("model", "Choose the model"),
        (KeyCode::F(3), PLAIN, "F3"),
    ),
    entry(
        Action::Bypass,
        ("bypass", "Bypass of approvals: see it, switch it on or off"),
        (KeyCode::F(4), PLAIN, "F4"),
    ),
    entry(
        Action::AskAgain,
        ("ask", "Ask again before every edit"),
        (KeyCode::F(5), PLAIN, "F5"),
    ),
    entry(
        Action::Stop,
        ("stop", "Stop the running turn"),
        (KeyCode::Esc, PLAIN, "Esc"),
    ),
    entry(
        Action::Copy,
        ("copy", "Copy the last answer"),
        (KeyCode::Char('y'), CONTROL, "Ctrl+Y"),
    ),
    entry(
        Action::Fold,
        ("fold", "Open or close the last details"),
        (KeyCode::Char('o'), CONTROL, "Ctrl+O"),
    ),
    entry(
        Action::ToEnd,
        ("end", "Go to the newest text"),
        (KeyCode::End, CONTROL, "Ctrl+End"),
    ),
    entry(
        Action::Next,
        ("next", "Next tab"),
        (KeyCode::Right, ALT, "Alt+Right"),
    ),
    entry(
        Action::Previous,
        ("previous", "Tab before this one"),
        (KeyCode::Left, ALT, "Alt+Left"),
    ),
    entry(
        Action::CloseTab,
        ("close", "Close this tab"),
        (KeyCode::Char('w'), CONTROL, "Ctrl+W"),
    ),
    entry(
        Action::Theme,
        ("theme", "Next colours"),
        (KeyCode::F(6), PLAIN, "F6"),
    ),
    entry(
        Action::Palette,
        ("actions", "All actions"),
        (KeyCode::Char('p'), CONTROL, "Ctrl+P"),
    ),
    entry(
        Action::Help,
        ("help", "Keys and what they do"),
        (KeyCode::F(1), PLAIN, "F1"),
    ),
    entry(
        Action::Quit,
        ("quit", "Leave tuig"),
        (KeyCode::Char('q'), CONTROL, "Ctrl+Q"),
    ),
];

/// The action of a key. Escape means several things, so the window decides about it.
pub fn of_key(key: KeyEvent) -> Option<Action> {
    let mut all = ACTIONS.iter();
    let known = all.find(|entry| entry.code == key.code && entry.modifiers == key.modifiers)?;
    (known.code != KeyCode::Esc).then_some(known.action)
}

/// The key of an action, in words.
pub fn key_of(action: Action) -> &'static str {
    let mut all = ACTIONS.iter();
    all.find(|entry| entry.action == action)
        .map_or("", |entry| entry.key)
}
