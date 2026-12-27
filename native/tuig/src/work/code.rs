//! Colours for a line of code. It reads words, not grammar, so it fits every language.
use super::look::Look;
use ratatui::style::Style;
use ratatui::text::Span;

const WORDS: &[&str] = &[
    "and",
    "as",
    "async",
    "await",
    "break",
    "case",
    "catch",
    "class",
    "const",
    "continue",
    "crate",
    "def",
    "default",
    "del",
    "do",
    "done",
    "echo",
    "elif",
    "else",
    "enum",
    "esac",
    "except",
    "export",
    "extends",
    "extern",
    "false",
    "False",
    "fi",
    "finally",
    "fn",
    "for",
    "from",
    "func",
    "function",
    "go",
    "if",
    "impl",
    "import",
    "in",
    "interface",
    "is",
    "lambda",
    "let",
    "local",
    "loop",
    "match",
    "mod",
    "move",
    "mut",
    "new",
    "nil",
    "None",
    "not",
    "null",
    "or",
    "package",
    "pass",
    "private",
    "pub",
    "public",
    "raise",
    "ref",
    "return",
    "select",
    "self",
    "Self",
    "static",
    "struct",
    "super",
    "switch",
    "then",
    "this",
    "throw",
    "trait",
    "true",
    "True",
    "try",
    "type",
    "undefined",
    "unsafe",
    "use",
    "var",
    "void",
    "where",
    "while",
    "with",
    "yield",
    "SELECT",
    "FROM",
    "WHERE",
    "INSERT",
    "UPDATE",
    "DELETE",
    "CREATE",
    "TABLE",
    "JOIN",
    "ORDER",
    "GROUP",
    "BY",
    "INTO",
    "VALUES",
    "SET",
    "AND",
    "OR",
    "NOT",
    "NULL",
];

/// What starts a comment that goes to the end of the line.
fn comment(language: &str) -> &'static str {
    match language {
        "py" | "python" | "sh" | "bash" | "shell" | "zsh" | "yaml" | "yml" | "toml" | "ruby"
        | "rb" | "ini" | "conf" | "dockerfile" | "makefile" | "make" => "#",
        "sql" | "lua" | "haskell" => "--",
        _ => "//",
    }
}

/// One line of a block of code, on the ground of the block.
pub fn spans(line: &str, language: &str, look: &Look) -> Vec<Span<'static>> {
    let style = match (language, line.chars().next()) {
        ("diff" | "patch", Some('+')) => Some(look.added),
        ("diff" | "patch", Some('-')) => Some(look.removed),
        ("diff" | "patch", Some('@')) => Some(look.number),
        ("" | "text" | "txt" | "plain" | "console" | "output", _) => Some(look.panel),
        _ => None,
    };
    if let Some(style) = style {
        return vec![Span::styled(line.to_owned(), style)];
    }
    let (comment, mut rest) = (comment(language), line);
    let mut spans = Vec::new();
    while !rest.is_empty() {
        let (end, style) = piece(rest, comment, look);
        let (now, later) = rest.split_at(end);
        spans.push(Span::styled(now.to_owned(), style));
        rest = later;
    }
    spans
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// The end of the next piece that has one style.
fn piece(rest: &str, comment: &str, look: &Look) -> (usize, Style) {
    let quiet = look
        .panel
        .patch(Style::new().fg(look.muted.fg.unwrap_or_default()));
    if rest.starts_with(comment) {
        return (rest.len(), quiet);
    }
    let first = rest.chars().next().unwrap_or(' ');
    if matches!(first, '"' | '\'' | '`')
        && let Some(end) = closed(rest, first)
    {
        return (end, look.string);
    }
    if !is_word(first) {
        let plain = |c: char| is_word(c) || matches!(c, '"' | '\'' | '`');
        let next = rest[first.len_utf8()..].char_indices();
        let next = next.map(|(at, c)| (at + first.len_utf8(), c));
        let mut ends = next.filter(|(at, c)| plain(*c) || rest[*at..].starts_with(comment));
        return (ends.next().map_or(rest.len(), |(at, _)| at), look.panel);
    }
    let end = rest.find(|c| !is_word(c)).unwrap_or(rest.len());
    let word = &rest[..end];
    let style = if first.is_ascii_digit() {
        look.number
    } else if WORDS.contains(&word) {
        look.word
    } else if rest[end..].starts_with('(') {
        look.panel
            .patch(Style::new().fg(look.tool.fg.unwrap_or_default()))
    } else {
        look.panel
    };
    (end, style)
}

/// Where the string that starts here ends, when it ends on this line.
fn closed(rest: &str, quote: char) -> Option<usize> {
    let mut escaped = false;
    for (at, c) in rest.char_indices().skip(1) {
        match c {
            _ if escaped => escaped = false,
            '\\' => escaped = true,
            c if c == quote => return Some(at + 1),
            _ => {}
        }
    }
    None
}
