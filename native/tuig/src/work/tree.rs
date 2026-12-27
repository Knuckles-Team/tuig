//! The text of the model as a tree of parts, for a window that draws them itself.
//!
//! The same reader as in `rich` makes it, so both windows see the same parts. A link carries
//! its real target, a picture only its address, and markup of a page is text.
use super::code;
use super::diff::visible;
use super::look::Look;
use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag};
use ratatui::style::{Color, Style};
use serde_json::{Value, json};

/// Deeper parts stand at this depth.
const DEEPEST: usize = 24;
const CLASSES: [&str; 7] = [
    "quiet", "string", "number", "word", "call", "added", "removed",
];

/// Each kind of a piece of code by a colour of its own; the window has the real colours.
fn marks() -> Look {
    let mark = |number: u8| Style::new().fg(Color::Indexed(number));
    Look {
        muted: mark(0),
        string: mark(1),
        number: mark(2),
        word: mark(3),
        tool: mark(4),
        added: mark(5),
        removed: mark(6),
        ..Look::default()
    }
}

/// A block of code in lines, each a list of pieces with their kinds.
pub fn code_lines(text: &str, language: &str) -> Vec<Value> {
    let look = marks();
    let piece = |span: ratatui::text::Span| {
        let class = match span.style.fg {
            Some(Color::Indexed(number)) => CLASSES.get(usize::from(number)).copied(),
            _ => None,
        };
        json!([class.unwrap_or(""), span.content])
    };
    let line = |line: &str| {
        let line = visible(line);
        let pieces = code::spans(&line, language, &look).into_iter().map(piece);
        Value::Array(pieces.collect())
    };
    text.lines().map(line).collect()
}

fn part(tag: &Tag) -> Value {
    let named = |name: &str| json!({"t": name});
    match tag {
        Tag::Paragraph => named("p"),
        Tag::Heading { level, .. } => json!({"t": "h", "level": *level as u8}),
        Tag::BlockQuote(_) => named("quote"),
        Tag::CodeBlock(kind) => {
            let language = match kind {
                CodeBlockKind::Fenced(info) => info.split([' ', ',']).next().unwrap_or_default(),
                CodeBlockKind::Indented => "",
            };
            json!({"t": "block", "language": visible(language)})
        }
        Tag::List(first) => json!({"t": "list", "first": first}),
        Tag::Item => named("item"),
        Tag::Table(_) => named("table"),
        Tag::TableHead => named("head"),
        Tag::TableRow => named("row"),
        Tag::TableCell => named("cell"),
        Tag::Emphasis => named("em"),
        Tag::Strong => named("strong"),
        Tag::Strikethrough => named("del"),
        Tag::Link { dest_url, .. } => json!({"t": "link", "to": visible(dest_url)}),
        Tag::Image { dest_url, .. } => json!({"t": "picture", "to": visible(dest_url)}),
        _ => named("part"),
    }
}

fn leaf(event: &Event) -> Option<Value> {
    Some(match event {
        Event::Text(text) | Event::Html(text) | Event::InlineHtml(text) => json!(&**text),
        Event::Code(text) => json!({"t": "code", "text": visible(text)}),
        Event::SoftBreak => json!(" "),
        Event::HardBreak => json!({"t": "br"}),
        Event::Rule => json!({"t": "hr"}),
        Event::TaskListMarker(done) => json!({"t": "task", "done": done}),
        _ => return None,
    })
}

/// Text that comes in pieces stands as one.
fn add(parts: &mut Vec<Value>, part: Value) {
    if let (Some(Value::String(known)), Value::String(more)) = (parts.last_mut(), &part) {
        known.push_str(more);
    } else {
        parts.push(part);
    }
}

fn closed(mut part: Value, parts: Vec<Value>) -> Value {
    if part["t"] == "block" {
        let text: String = parts.iter().filter_map(Value::as_str).collect();
        let language = part["language"].as_str().unwrap_or_default().to_owned();
        part["lines"] = Value::Array(code_lines(&text, &language));
        part["text"] = json!(text);
    } else {
        part["c"] = Value::Array(parts);
    }
    part
}

// contract: TUIG-RUNTIME-R042
/// The parts of `text`, in their order.
pub fn parts(text: &str) -> Vec<Value> {
    let known = Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS;
    let mut open: Vec<(Value, Vec<Value>)> = Vec::new();
    let mut whole = Vec::new();
    let mut too_deep = 0_usize;
    for event in Parser::new_ext(text, known) {
        let done = match &event {
            Event::Start(_) if open.len() >= DEEPEST => {
                too_deep += 1;
                None
            }
            Event::Start(tag) => {
                open.push((part(tag), Vec::new()));
                None
            }
            Event::End(_) if too_deep > 0 => {
                too_deep -= 1;
                None
            }
            Event::End(_) => open.pop().map(|(part, parts)| closed(part, parts)),
            other => leaf(other),
        };
        if let Some(done) = done {
            add(open.last_mut().map_or(&mut whole, |(_, parts)| parts), done);
        }
    }
    whole
}
