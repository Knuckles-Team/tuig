//! One change or one command, exactly as the person is asked about it.
use super::place::{Place, Refused, text_digest};
use super::{command, danger};
use crate::coding_approval::RequestContent;
use crate::door::updates::Shown;
use serde_json::Value;
use std::path::PathBuf;

const MAX_COMMAND_BYTES: usize = 64 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    Change {
        target: PathBuf,
        /// `None` for a new file.
        before: Option<String>,
        after: String,
    },
    Run {
        line: String,
        folder: PathBuf,
    },
    /// A file that holds secrets goes to the model.
    Read {
        target: PathBuf,
    },
    /// A call that leaves the folder, exactly as it would leave.
    Call {
        name: String,
        whole: String,
    },
}

impl Step {
    /// The step that a permission request of the server is about.
    pub fn asked(place: &Place, call: &Value) -> Result<Self, Refused> {
        let shown = Shown::list(&call["content"]).unwrap_or_default();
        match shown.into_iter().next() {
            Some(Shown::Diff { path, old, new }) => Ok(Self::Change {
                target: place.target(&path)?,
                before: old,
                after: new,
            }),
            Some(Shown::Text(path)) if call["kind"] == "read" => Ok(Self::Read {
                target: place.target(&path)?,
            }),
            _ => Self::command(place, &call["rawInput"]),
        }
    }

    /// The call of a connector or of arbora that a question is about; `why` is shown already.
    pub fn call(call: &Value, why: &str) -> Result<Self, Refused> {
        let shown = Shown::list(&call["content"]).unwrap_or_default();
        // Why it is asked can stand before the call itself, so every part is read.
        let texts = shown.into_iter().map(|part| match part {
            Shown::Text(text) => Some(text),
            Shown::Diff { .. } => None,
        });
        let mut texts: Vec<String> = texts.collect::<Option<_>>().ok_or(Refused::NotGranted)?;
        if texts.len() > 1 {
            texts.retain(|text| text != why);
        }
        let whole = texts.join("\n\n");
        if whole.trim().is_empty() {
            return Err(Refused::NotGranted);
        }
        let name = call["title"].as_str().unwrap_or("a call").to_owned();
        Ok(Self::Call { name, whole })
    }

    /// The command of `terminal/create`, or of a question about one.
    pub fn command(place: &Place, params: &Value) -> Result<Self, Refused> {
        let line = command_line(params).ok_or(Refused::NotGranted)?;
        let folder = place.target(params["cwd"].as_str().unwrap_or("."))?;
        if line.trim().is_empty() || line.len() > MAX_COMMAND_BYTES || line.contains('\0') {
            return Err(Refused::NotGranted);
        }
        if !folder.is_dir() {
            return Err(Refused::NotFound);
        }
        Ok(Self::Run { line, folder })
    }

    /// The change of `fs/write_text_file`, from the text that is there now.
    pub fn change(place: &Place, params: &Value) -> Result<Self, Refused> {
        let target = place.target(params["path"].as_str().ok_or(Refused::NotGranted)?)?;
        let after = params["content"].as_str().ok_or(Refused::NotGranted)?;
        let before = place.text(&target)?;
        let base = params["_meta"]["arbora"].get("base");
        if base.is_some_and(|base| base.as_str() != before.as_deref().map(text_digest).as_deref()) {
            return Err(Refused::FileChanged);
        }
        Ok(Self::Change {
            target,
            before,
            after: after.to_owned(),
        })
    }

    /// Whether a yes for `asked` is a yes for this step: the same result at the same place.
    pub fn is_what_was(&self, asked: &Self) -> bool {
        match (self, asked) {
            (
                Self::Change { target, after, .. },
                Self::Change {
                    target: there,
                    after: text,
                    ..
                },
            ) => target == there && after == text,
            _ => self == asked,
        }
    }

    pub fn dangers(&self, place: &Place) -> Vec<String> {
        match self {
            Self::Change { target, .. } => danger::of_change(&place.name(target)),
            Self::Run { line, .. } => danger::of_command(line, place.root()),
            Self::Read { .. } => vec![danger::READS_SECRETS.to_owned()],
            Self::Call { .. } => Vec::new(),
        }
    }

    /// Whether a yes for the whole session can cover it: a change without a danger.
    pub fn can_stand(&self, place: &Place) -> bool {
        matches!(self, Self::Change { .. }) && self.dangers(place).is_empty()
    }

    pub fn change_in(&self, place: &Place) -> Result<(), Refused> {
        match self {
            Self::Change {
                target,
                before,
                after,
            } => place.replace(target, before.as_deref(), after),
            _ => Err(Refused::NotGranted),
        }
    }

    pub fn start(&self, limit: usize) -> Result<command::RunningCommand, Refused> {
        match self {
            Self::Run { line, folder } => command::RunningCommand::start(line, folder, limit),
            _ => Err(Refused::NotGranted),
        }
    }

    /// The step as the approval state records it.
    pub fn content(&self, place: &Place) -> RequestContent {
        match self {
            Self::Change {
                target,
                before,
                after,
            } => RequestContent::Write {
                resolved_path: target.to_string_lossy().into_owned(),
                old_text: before.clone().unwrap_or_default(),
                new_text: after.clone(),
            },
            Self::Run { line, folder } => RequestContent::Command {
                command: line.clone(),
                working_directory: folder.to_string_lossy().into_owned(),
                danger: self.dangers(place).join(", "),
                command_digest: text_digest(&format!("{line}\0{}", folder.display())),
            },
            Self::Read { target } => self.as_named("read", &target.to_string_lossy(), place),
            Self::Call { name, whole } => self.as_named(name, whole, place),
        }
    }

    /// A step without a change and without a command line, for the record of the decisions.
    fn as_named(&self, name: &str, whole: &str, place: &Place) -> RequestContent {
        RequestContent::Command {
            command: format!("{name} {whole}"),
            working_directory: place.root().to_string_lossy().into_owned(),
            danger: self.dangers(place).join(", "),
            command_digest: text_digest(whole),
        }
    }
}

/// The line that the shell gets. A command without arguments is a whole line already.
fn command_line(params: &Value) -> Option<String> {
    let command = params["command"].as_str()?;
    let args = params["args"].as_array().map_or(&[][..], Vec::as_slice);
    if args.is_empty() {
        return Some(command.to_owned());
    }
    let mut line = quoted(command);
    for argument in args {
        line.push(' ');
        line.push_str(&quoted(argument.as_str()?));
    }
    Some(line)
}

fn quoted(word: &str) -> String {
    let plain = |c: char| c.is_alphanumeric() || "-_./=:@%+,".contains(c);
    if !word.is_empty() && word.chars().all(plain) {
        return word.to_owned();
    }
    format!("'{}'", word.replace('\'', "'\\''"))
}
