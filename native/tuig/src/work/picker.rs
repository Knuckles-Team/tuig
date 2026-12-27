//! A list over the screen from which the person takes one entry, by its name or with the mouse.
use super::actions::{ACTIONS, Action};
use crate::door::news::Listed;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::path::{Path, PathBuf};

const MOST_FOLDERS: usize = 500;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Actions,
    Sessions,
    Models,
    Files,
    Folders,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    Act(Action),
    Session(Listed),
    /// `None` is the choice of arbora.
    Model(Option<String>),
    File(String),
    Folder(PathBuf),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub name: String,
    pub about: String,
    pub value: Value,
}

pub struct Picker {
    pub kind: Kind,
    pub title: &'static str,
    pub items: Vec<Item>,
    pub typed: String,
    pub at: usize,
    /// Why the list is empty, or what is on its way.
    pub note: String,
    /// The entry that a second press deletes.
    pub delete: Option<String>,
    /// The sign in the message that opened the list; it comes back when nothing is taken.
    pub mark: Option<char>,
    home: String,
}

pub enum Picked {
    Nothing,
    Close,
    Take(Value),
    /// Delete the conversation with this name.
    Delete(String),
}

impl Picker {
    pub fn new(kind: Kind, items: Vec<Item>) -> Self {
        let title = match kind {
            Kind::Actions => "Actions",
            Kind::Sessions => "Earlier conversations",
            Kind::Models => "Model for the next messages",
            Kind::Files => "File of the folder",
            Kind::Folders => "Folder for a new conversation",
        };
        Self {
            kind,
            title,
            items,
            typed: String::new(),
            at: 0,
            note: String::new(),
            delete: None,
            mark: None,
            home: String::new(),
        }
    }

    pub fn actions() -> Self {
        let item = |entry: &super::actions::Entry| Item {
            name: entry.name.to_owned(),
            about: format!("/{}  {}", entry.slash, entry.key),
            value: Value::Act(entry.action),
        };
        Self::new(Kind::Actions, ACTIONS.iter().map(item).collect())
    }

    /// The folders below `from`; `~` stands for `home`.
    pub fn folders(from: &Path, home: &str) -> Self {
        let mut picker = Self::new(Kind::Folders, Vec::new());
        home.clone_into(&mut picker.home);
        picker.typed = format!("{}/", from.display()).replace("//", "/");
        picker.look_for_folders();
        picker
    }

    /// The entries that fit what was typed, in their order.
    pub fn shown(&self) -> Vec<&Item> {
        if self.kind == Kind::Folders {
            return self.items.iter().collect();
        }
        let typed = self.typed.to_lowercase();
        let words: Vec<&str> = typed.split_whitespace().collect();
        let fits = |item: &&Item| {
            let text = format!("{} {}", item.name, item.about).to_lowercase();
            words.iter().all(|word| text.contains(word))
        };
        self.items.iter().filter(fits).collect()
    }

    /// The folder that was typed, and the ones in it that go on like it.
    fn look_for_folders(&mut self) {
        let typed = match self.typed.strip_prefix('~') {
            Some(rest) => format!("{}{rest}", self.home),
            None => self.typed.clone(),
        };
        let (parent, start) = typed.rsplit_once('/').unwrap_or(("", &typed));
        let parent = PathBuf::from(format!("{parent}/"));
        let item = |path: PathBuf, about: &str| Item {
            name: path.display().to_string(),
            about: about.to_owned(),
            value: Value::Folder(path),
        };
        let read = std::fs::read_dir(&parent).into_iter().flatten().flatten();
        let names = read
            .take(MOST_FOLDERS)
            .filter(|entry| entry.path().is_dir());
        let names = names.map(|entry| entry.file_name().to_string_lossy().into_owned());
        let wanted = |name: &String| {
            name.to_lowercase().starts_with(&start.to_lowercase())
                && (start.starts_with('.') || !name.starts_with('.'))
        };
        let mut names: Vec<String> = names.filter(wanted).collect();
        names.sort();
        let inside = names.into_iter().map(|name| item(parent.join(name), ""));
        let whole = PathBuf::from(&typed);
        let this = (whole.is_absolute() && whole.is_dir()).then(|| item(whole, "this folder"));
        self.items = this.into_iter().chain(inside).collect();
        self.note = if self.items.is_empty() {
            "There is no such folder"
        } else {
            ""
        }
        .to_owned();
    }

    fn typed_changed(&mut self) {
        self.at = 0;
        self.delete = None;
        if self.kind == Kind::Folders {
            self.look_for_folders();
        }
    }

    pub fn write(&mut self, text: &str) {
        self.typed.extend(text.chars().filter(|c| !c.is_control()));
        self.typed_changed();
    }

    pub fn key(&mut self, key: KeyEvent) -> Picked {
        let control = key.modifiers.contains(KeyModifiers::CONTROL);
        let last = self.shown().len().saturating_sub(1);
        match key.code {
            KeyCode::Esc => return Picked::Close,
            KeyCode::Char('c') if control => return Picked::Close,
            KeyCode::Up => self.at = self.at.saturating_sub(1),
            KeyCode::Down => self.at = (self.at + 1).min(last),
            KeyCode::PageUp => self.at = self.at.saturating_sub(10),
            KeyCode::PageDown => self.at = (self.at + 10).min(last),
            KeyCode::Enter => return self.take(self.at),
            KeyCode::Delete if self.kind == Kind::Sessions => return self.delete(),
            KeyCode::Tab if self.kind == Kind::Folders => {
                if let Some(item) = self.shown().get(self.at) {
                    self.typed = format!("{}/", item.name.trim_end_matches('/'));
                    self.typed_changed();
                }
            }
            KeyCode::Backspace => {
                self.typed.pop();
                self.typed_changed();
            }
            KeyCode::Char(c) if !control => self.write(c.encode_utf8(&mut [0; 4])),
            _ => {}
        }
        Picked::Nothing
    }

    pub fn take(&self, at: usize) -> Picked {
        let shown = self.shown();
        let taken = shown.get(at).map(|item| item.value.clone());
        taken.map_or(Picked::Nothing, Picked::Take)
    }

    /// The first press asks, the second one deletes.
    fn delete(&mut self) -> Picked {
        let shown = self.shown();
        let Some(Value::Session(listed)) = shown.get(self.at).map(|item| &item.value) else {
            return Picked::Nothing;
        };
        let session = listed.session.clone();
        if self.delete.as_ref() == Some(&session) {
            self.delete = None;
            return Picked::Delete(session);
        }
        self.note = "Press Delete again to delete this conversation for good".to_owned();
        self.delete = Some(session);
        Picked::Nothing
    }
}
