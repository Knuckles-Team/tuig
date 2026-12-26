//! What a command or a change can do beyond the folder, in words for the question.
//!
//! The words help a person to decide; every command is asked about, with or without them.
use std::path::Path;

const DELETES: &[&str] = &["rm", "rmdir", "unlink", "shred", "truncate"];
const NETWORK: &[&str] = &[
    "curl", "wget", "ssh", "scp", "sftp", "rsync", "nc", "telnet", "ftp",
];
const PACKAGES: &[&str] = &[
    "pip", "pip3", "npm", "pnpm", "yarn", "cargo", "uv", "apt", "apt-get", "brew",
];
const RIGHTS: &[&str] = &["sudo", "doas", "su", "pkexec"];
const MACHINE: &[&str] = &[
    "systemctl",
    "service",
    "shutdown",
    "reboot",
    "dd",
    "kill",
    "pkill",
    "killall",
];
const SHELLS: &[&str] = &["sh", "bash", "zsh", "dash"];
const SECRET_NAMES: &[&str] = &[".netrc", ".pgpass", ".npmrc", ".pypirc"];
const SECRET_ENDS: &[&str] = &[".pem", ".key", ".p12", ".pfx", ".kdbx"];
const SECRET_FOLDERS: &[&str] = &[".ssh", ".aws", ".gnupg", ".kube"];

/// Whether a path names a file that commonly holds secrets.
pub fn holds_secrets(path: &str) -> bool {
    let mut parts = path.split('/').collect::<Vec<_>>();
    let name = parts.pop().unwrap_or_default();
    let stem = name.split('.').next().unwrap_or_default();
    name == ".env"
        || name.starts_with(".env.")
        || SECRET_NAMES.contains(&name)
        || SECRET_ENDS.iter().any(|end| name.ends_with(end))
        || (name.starts_with("id_") && !name.contains('.'))
        || matches!(stem, "credentials" | "secret" | "secrets")
        || parts.iter().any(|part| SECRET_FOLDERS.contains(part))
}

/// The dangers of a change of the file at `path`, which is relative to the folder.
pub fn of_change(path: &str) -> Vec<String> {
    let mut found = Vec::new();
    if holds_secrets(path) {
        found.push("changes a file with secrets".to_owned());
    }
    if path
        .split('/')
        .any(|part| matches!(part, ".git" | ".husky"))
    {
        found.push("changes what the repository runs by itself".to_owned());
    }
    found
}

/// The dangers of a command line that runs in `folder`.
pub fn of_command(line: &str, folder: &Path) -> Vec<String> {
    let mut found: Vec<&str> = Vec::new();
    for part in line.split([';', '&', '|', '\n', '(', ')', '`']) {
        found.extend(of_part(part));
    }
    let words = || {
        line.split([' ', '\t', '\n', '\'', '"', '=', ';', '|', '&', ')', '('])
            .filter(|word| !word.is_empty())
    };
    if words().any(holds_secrets) {
        found.push("names a file with secrets");
    }
    if words().any(|word| leaves(word, folder)) {
        found.push("names a place outside the folder");
    }
    let mut once: Vec<String> = Vec::new();
    for words in found {
        if !once.iter().any(|known| known == words) {
            once.push(words.to_owned());
        }
    }
    once
}

fn leaves(word: &str, folder: &Path) -> bool {
    let absolute = word.starts_with('/') && !Path::new(word).starts_with(folder);
    absolute || word == "~" || word.starts_with("~/") || word.split('/').any(|part| part == "..")
}

/// The dangers of one command of a line.
fn of_part(part: &str) -> Vec<&'static str> {
    let mut words = part
        .split_whitespace()
        .skip_while(|word| word.contains('=') && !word.starts_with('-'));
    let Some(program) = words.next() else {
        return Vec::new();
    };
    let name = program.rsplit('/').next().unwrap_or(program);
    let rest = words.collect::<Vec<_>>();
    let has = |word: &str| rest.contains(&word);
    let packages = PACKAGES.contains(&name) && (has("install") || has("add") || has("publish"));
    let mut found = Vec::new();
    let mut mark = |found_it: bool, words: &'static str| {
        if found_it {
            found.push(words);
        }
    };
    mark(
        DELETES.contains(&name) || (name == "find" && has("-delete")),
        "deletes files",
    );
    mark(NETWORK.contains(&name) || packages, "reaches the network");
    mark(RIGHTS.contains(&name), "runs with more rights");
    mark(
        MACHINE.contains(&name) || name.starts_with("mkfs"),
        "changes the machine",
    );
    mark(
        name == "eval" || (SHELLS.contains(&name) && rest.is_empty()),
        "runs text that it gets as input",
    );
    if name == "gh" {
        found.push("changes a remote repository");
    }
    if name == "git" {
        found.extend(of_git(&rest));
    }
    if RIGHTS.contains(&name) {
        found.extend(of_part(&rest.join(" ")));
    }
    found
}

fn of_git(rest: &[&str]) -> Vec<&'static str> {
    let has = |word: &str| rest.contains(&word);
    let mut found = Vec::new();
    if has("push") {
        found.push("changes a remote repository");
    }
    if ["push", "pull", "fetch", "clone"].iter().any(|w| has(w)) {
        found.push("reaches the network");
    }
    if has("clean") {
        found.push("deletes files");
    }
    if has("restore") || has("stash") || has("--hard") || (has("checkout") && has("--")) {
        found.push("discards work");
    }
    found
}
