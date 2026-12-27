//! What a command or a change can do beyond the folder, in words for the question.
//!
//! The lists are the same as those of arbora. They help a person to decide and protect
//! nothing: a name says little about what a program does, so every command is asked about.
use regex::Regex;
use std::path::Path;
use std::sync::LazyLock;

pub const READS_SECRETS: &str = "reads a file with secrets";
const NAMES_SECRETS: &str = "names a file with secrets";
const CHANGES_SECRETS: &str = "changes a file with secrets";
const NETWORK: &str = "reaches the network";
const OUTSIDE: &str = "names a place outside the folder";
const FOLLOWED: &str = "changes what programs or agents follow by themselves";

/// Commands by what they can do, matched against each command of a line.
const DANGERS: &[(&str, &str)] = &[
    (
        "deletes files",
        r#"rm|rmdir|unlink|shred|truncate|find\b.*\s-delete|git\s+clean"#,
    ),
    (
        "reaches the network",
        r#"curl|wget|aria2c|ssh|scp|sftp|rsync|nc|ncat|netcat|socat|telnet|ftp|dig|host|nslookup|ping|openssl\s+s_client|gh|glab|aws|gcloud|az|kubectl|mail|sendmail|(?:docker|podman)\s+(?:.*\s)?(?:push|pull|login)|git\s+(?:.*\s)?(?:clone|fetch|pull|push|ls-remote|send-email)|(?:pip3?|npm|pnpm|yarn|cargo|uv|apt|apt-get|brew)\s+.*(?:install|add|publish)"#,
    ),
    ("changes a remote repository", r#"git\s+(?:.*\s)?push|gh\s"#),
    (
        "discards work",
        r#"git\s+(?:.*\s)?(?:reset\s+--hard|checkout\s+--|restore|stash)"#,
    ),
    ("runs with more rights", r#"sudo|doas|su|pkexec"#),
    (
        "changes the machine",
        r#"systemctl|service|shutdown|reboot|mkfs\S*|dd|kill\S*"#,
    ),
    (
        "runs text that it gets as input",
        r#"eval|(?:ba|z|da)?sh\s*$"#,
    ),
];
const COMMAND: &str = r#"(?:^|[;&|(\n`]|\$\()\s*(?:\w+=\S*\s+)*(?:\S*/)?"#;
const SECRET: &str = r#"(?:^|[/\s'"=])(?:\.env(?:\.\w+)?|\.netrc|\.pgpass|\.npmrc|\.pypirc|id_[a-z0-9]+|credentials(?:\.\w+)?|secrets?\.\w+|\S+\.(?:pem|key|p12|pfx|kdbx)|\.(?:ssh|aws|gnupg|kube)/\S*)(?:$|[\s'"`;|&)])"#;
const PLACE_OUTSIDE: &str = r#"(?:^|[\s'\"=])(~[/\s]|~$|\.\.(?:/|\s|$)|/[^\s'\";|&)]*)"#;
/// What a program or an agent reads and follows by itself.
const FOLLOWED_FILES: &str = r#"(?i)(?:^|/)\.(?:git|husky|githooks|vscode|idea|zed|devcontainer|github|gitlab|circleci|cargo|claude|cursor|codex|gemini|opencode|agents|arbora|specify|direnv)/|(?:^|/)(?:\.git(?:modules|attributes|config)|\.gitlab-ci\.ya?ml|\.travis\.yml|jenkinsfile\S*|azure-pipelines\S*|\.pre-commit-config\.yaml|lefthook\.ya?ml|package(?:-lock)?\.json|pnpm-\S+\.yaml|yarn\.lock|\.(?:npm|yarn|pnp)\S*rc\S*|(?:gnu)?makefile|\S+\.mk|justfile|taskfile\.ya?ml|cmakelists\.txt|meson\.build|build\.\S+|settings\.gradle\S*|gradlew\S*|mvnw\S*|pom\.xml|\S+\.(?:cs|fs|vcx)proj|cargo\.(?:toml|lock)|rust-toolchain\S*|go\.(?:mod|work)|gemfile\S*|rakefile|composer\.json|pyproject\.toml|setup\.(?:py|cfg)|(?:tox|pytest)\.ini|noxfile\.py|(?:conftest|sitecustomize|usercustomize)\.py|\S+\.pth|requirements\S*\.txt|uv\.lock|\S+\.config\.[cm]?[jt]s|(?:docker|container)file\S*|(?:docker-)?compose\S*\.ya?ml|\.envrc|\.tool-versions|mise\.toml|\S+\.(?:service|timer|desktop)|crontab|\.(?:ba|z|k)?sh(?:rc|env)|\.(?:bash_|z)?(?:profile|login|logout)|\.vimrc|\.exrc|(?:agents|claude|gemini|skill)(?:\.\w+)?\.md|copilot-instructions\.md|\.(?:cursor|windsurf|cline)rules|\.?mcp(?:_config)?\.json|arbora\S*\.(?:json|ya?ml|toml))$"#;
const ADDRESS: &str = r#"(?i)\b[a-z][a-z0-9+.-]*://|\bmailto:\S|\bwww\.\w|/dev/(?:tcp|udp)/|(?:^|[^\w.])\d{1,3}(?:\.\d{1,3}){3}(?:$|[^\w.])"#;

/// The pattern is a part of this program, so a broken one shows in every test.
fn pattern(text: &str) -> Regex {
    Regex::new(text).expect("a pattern of this program")
}

static STARTS: LazyLock<Regex> = LazyLock::new(|| pattern(COMMAND));
static SECRETS: LazyLock<Regex> = LazyLock::new(|| pattern(SECRET));
static LEAVES: LazyLock<Regex> = LazyLock::new(|| pattern(PLACE_OUTSIDE));
static FOLLOWS: LazyLock<Regex> = LazyLock::new(|| pattern(FOLLOWED_FILES));
static ADDRESSES: LazyLock<Regex> = LazyLock::new(|| pattern(ADDRESS));
static KNOWN: LazyLock<Vec<(&str, Regex)>> = LazyLock::new(|| {
    let whole = |text: &str| pattern(&format!(r"^(?:{text})(?:$|[\s;&|)])"));
    let all = DANGERS.iter();
    all.map(|(words, text)| (*words, whole(text))).collect()
});

/// Whether a path names a file that commonly holds secrets.
pub fn holds_secrets(path: &str) -> bool {
    SECRETS.is_match(path)
}

/// The dangers of a change of the file at `path`, which is relative to the folder.
pub fn of_change(path: &str) -> Vec<String> {
    let mut found = Vec::new();
    if holds_secrets(path) {
        found.push(CHANGES_SECRETS.to_owned());
    }
    if FOLLOWS.is_match(path) {
        found.push(FOLLOWED.to_owned());
    }
    found
}

// contract: TUIG-RUNTIME-R011.15.6
/// The dangers of a command line that runs in `folder`.
pub fn of_command(line: &str, folder: &Path) -> Vec<String> {
    let mut starts: Vec<&str> = STARTS
        .find_iter(line)
        .map(|found| &line[found.end()..])
        .collect();
    // The command behind one that gives it more rights counts too.
    let mut behind = Vec::new();
    for part in &starts {
        let rest = part.strip_prefix("sudo ").or(part.strip_prefix("doas "));
        behind.extend(rest.map(str::trim_start));
    }
    starts.append(&mut behind);
    let known = KNOWN.iter();
    let known = known.filter(|(_, danger)| starts.iter().any(|part| danger.is_match(part)));
    let mut found: Vec<&str> = known.map(|(words, _)| *words).collect();
    if ADDRESSES.is_match(line) && !found.contains(&NETWORK) {
        found.push(NETWORK);
    }
    if holds_secrets(line) {
        found.push(NAMES_SECRETS);
    }
    let outside = LEAVES.captures_iter(line).any(|found| {
        let place = found.get(1).map_or("", |place| place.as_str().trim());
        let steps_up = place.split('/').any(|part| part == "..");
        steps_up || !Path::new(place).starts_with(folder)
    });
    if outside {
        found.push(OUTSIDE);
    }
    found.into_iter().map(str::to_owned).collect()
}
