//! The list of files and the text search in the folder.
use super::danger::holds_secrets;
use super::place::{Place, Refused};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const MAX_NAMES: usize = 2000;
const MAX_HITS: usize = 200;
const MAX_LINE_CHARS: usize = 300;
const MAX_WALKED: usize = 50_000;
const MAX_SEARCHED_BYTES: u64 = 1024 * 1024;
/// Folders of tools, left out where no repository says what belongs to it.
const LEFT_OUT: &[&str] = &["node_modules", "target", "__pycache__", "venv", "dist"];

/// Every file of the folder that belongs to the work, relative and sorted.
pub fn files(place: &Place) -> Vec<String> {
    let mut names = tracked(place.root()).unwrap_or_else(|| walked(place));
    names.sort();
    names.dedup();
    names
}

/// The files that the repository knows or would take; `None` outside of a repository.
fn tracked(root: &Path) -> Option<Vec<String>> {
    let listed = Command::new("git")
        .args([
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
        ])
        .current_dir(root)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()
        .filter(|output| output.status.success())?;
    let names = listed.stdout.split(|byte| *byte == 0);
    Some(
        names
            .filter(|name| !name.is_empty())
            .take(MAX_WALKED)
            .map(|name| String::from_utf8_lossy(name).into_owned())
            .collect(),
    )
}

fn walked(place: &Place) -> Vec<String> {
    let mut names = Vec::new();
    let mut open: Vec<PathBuf> = vec![place.root().to_owned()];
    while let Some(folder) = open.pop() {
        let Ok(entries) = std::fs::read_dir(&folder) else {
            continue;
        };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if kind.is_dir() && !name.starts_with('.') && !LEFT_OUT.contains(&name.as_str()) {
                open.push(entry.path());
            } else if kind.is_file() {
                names.push(place.name(&entry.path()));
            }
        }
        if names.len() >= MAX_WALKED {
            break;
        }
    }
    names
}

/// The files below `path`, one on each line, with a marker when some are left out.
pub fn list(place: &Place, path: &str) -> Result<String, Refused> {
    let below = place.target(path)?;
    if !below.is_dir() {
        return Err(Refused::NotFound);
    }
    let prefix = place.name(&below);
    let inside = |name: &String| prefix.is_empty() || Path::new(name).starts_with(&prefix);
    let names = files(place).into_iter().filter(inside).collect::<Vec<_>>();
    let mut text = names
        .iter()
        .take(MAX_NAMES)
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join("\n");
    if names.len() > MAX_NAMES {
        text.push_str(&format!(
            "\n[cut: {MAX_NAMES} of {} files shown; name a folder]",
            names.len()
        ));
    }
    Ok(text)
}

/// The lines that match a regular expression, as `path:line: text`.
///
/// Files that commonly hold secrets are left out, and so is what is no text.
pub fn search(place: &Place, pattern: &str) -> Result<String, Refused> {
    let wanted = regex::Regex::new(pattern)
        .or_else(|_| regex::Regex::new(&regex::escape(pattern)))
        .map_err(|_| Refused::TooLarge)?;
    let mut hits = Vec::new();
    for name in files(place) {
        if hits.len() > MAX_HITS {
            break;
        }
        if !holds_secrets(&name) {
            hits.extend(hits_in(place, &name, &wanted));
        }
    }
    if hits.len() > MAX_HITS {
        hits.truncate(MAX_HITS);
        hits.push(format!(
            "[cut: the first {MAX_HITS} lines shown; search for less]"
        ));
    }
    Ok(hits.join("\n"))
}

fn hits_in(place: &Place, name: &str, wanted: &regex::Regex) -> Vec<String> {
    let Ok(target) = place.target(name) else {
        return Vec::new();
    };
    let small = std::fs::metadata(&target).is_ok_and(|about| about.len() <= MAX_SEARCHED_BYTES);
    let Some(text) = small
        .then(|| place.text(&target).ok().flatten())
        .flatten()
        .filter(|text| wanted.is_match(text))
    else {
        return Vec::new();
    };
    text.lines()
        .enumerate()
        .filter(|(_, line)| wanted.is_match(line))
        .take(MAX_HITS + 1)
        .map(|(at, line)| {
            let line = line.chars().take(MAX_LINE_CHARS).collect::<String>();
            format!("{name}:{}: {line}", at + 1)
        })
        .collect()
}
