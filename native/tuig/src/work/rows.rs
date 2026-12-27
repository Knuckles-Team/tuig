//! The rows of a conversation. The height of every entry is known, and only the entries near
//! the view keep their text a second time, so a long conversation stays quick and small.
use super::diff::{Change, Mark};
use super::look::Look;
use super::rich;
use super::talk::{Detail, Entry, Tool};
use super::wrap::{filled, put};
use crate::door::updates::ToolState;
use ratatui::style::Style;
use ratatui::text::{Line, Span};

/// Rows of a closed tool card.
const PEEK: usize = 6;
/// A closed change shows more, because the person has to know what was done.
const PEEK_CHANGE: usize = 14;

#[derive(Default)]
struct Row {
    height: usize,
    lines: Option<Vec<Line<'static>>>,
}

#[derive(Default)]
pub struct Rows {
    known: Vec<Option<Row>>,
    width: usize,
    look: Look,
}

/// The part of the conversation that the screen shows.
#[derive(Default)]
pub struct View {
    pub lines: Vec<Line<'static>>,
    /// The first row and the entry of each part that is seen.
    pub parts: Vec<(usize, usize)>,
    pub whole: usize,
    pub top: usize,
}

impl Rows {
    pub fn changed(&mut self, at: usize) {
        if let Some(known) = self.known.get_mut(at) {
            *known = None;
        }
    }

    pub fn forget(&mut self) {
        self.known.clear();
    }

    /// The entries that changed since this was asked last, and whether all of them did.
    /// It is for a window without rows, so a height says only that the entry is known.
    pub fn told(&mut self, count: usize) -> Option<(bool, Vec<usize>)> {
        let whole = self.known.is_empty();
        self.known.resize_with(count, || None);
        let is_new = |at: &usize| self.known[*at].is_none();
        let fresh: Vec<usize> = (0..count).filter(is_new).collect();
        for known in &mut self.known {
            known.get_or_insert_with(Row::default);
        }
        (whole || !fresh.is_empty()).then_some((whole, fresh))
    }

    // contract: TUIG-RUNTIME-R041.1
    /// `height` rows that end `above_end` rows before the end.
    pub fn view(
        &mut self,
        entries: &[Entry],
        (width, height): (usize, usize),
        above_end: usize,
        look: &Look,
    ) -> View {
        if self.width != width || self.look != *look {
            self.known.clear();
            (self.width, self.look) = (width, *look);
        }
        self.known.resize_with(entries.len(), || None);
        let mut whole = 0;
        for (at, known) in self.known.iter_mut().enumerate() {
            let row = known.get_or_insert_with(|| {
                let lines = lines_at(entries, at, width, look);
                let height = lines.len();
                Row {
                    height,
                    lines: None,
                }
            });
            whole += row.height;
        }
        let top = whole.saturating_sub(height).saturating_sub(above_end);
        let mut view = View {
            whole,
            top,
            ..View::default()
        };
        let mut start = 0;
        for (at, known) in self.known.iter_mut().enumerate() {
            let Some(row) = known else { continue };
            let end = start + row.height;
            if end > top && start < top + height {
                let lines = row
                    .lines
                    .get_or_insert_with(|| lines_at(entries, at, width, look));
                let seen = lines.iter().skip(top.saturating_sub(start));
                view.parts.push((view.lines.len(), at));
                let left = height - view.lines.len();
                view.lines.extend(seen.take(left).cloned());
            } else {
                row.lines = None;
            }
            start = end;
        }
        view
    }
}

/// A program and its parts around the entry `at`; only that entry when it belongs to none.
pub fn family(entries: &[Entry], at: usize) -> std::ops::Range<usize> {
    let tool = |at: usize| match entries.get(at) {
        Some(Entry::Tool(tool)) => Some(tool),
        _ => None,
    };
    let Some(one) = tool(at) else {
        return at..at + 1;
    };
    let name = one.parent.as_ref().unwrap_or(&one.id);
    let part = |at: usize| tool(at).is_some_and(|tool| tool.parent.as_ref() == Some(name));
    let mut first = at;
    while first > 0 && part(first) {
        first -= 1;
    }
    let mut end = at + 1;
    while part(end) {
        end += 1;
    }
    first..end
}

/// Whether the group is a program with one step, of which only the step is shown.
pub fn lone(entries: &[Entry], group: &std::ops::Range<usize>) -> bool {
    let first = &entries[group.start];
    group.len() == 2
        && matches!(first, Entry::Tool(tool) if tool.program && tool.details.is_empty())
}

/// The rows of the entry `at`. Of a program with one step only the step is shown.
fn lines_at(entries: &[Entry], at: usize, width: usize, look: &Look) -> Vec<Line<'static>> {
    let group = family(entries, at);
    let lone = lone(entries, &group);
    match (&entries[at], lone) {
        (Entry::Tool(_), true) if at == group.start => Vec::new(),
        (Entry::Tool(tool), true) => {
            let mut lines = vec![Line::default()];
            tool_lines(tool, false, width, look, &mut lines);
            lines
        }
        (entry, _) => entry_lines(entry, width, look),
    }
}

// contract: TUIG-RUNTIME-R027
/// One entry in rows of `width`, with an empty one before it.
pub fn entry_lines(entry: &Entry, width: usize, look: &Look) -> Vec<Line<'static>> {
    let mut lines = vec![Line::default()];
    match entry {
        Entry::Person(text) => {
            let bar = Span::styled(
                "\u{258c} ",
                look.person.patch(Style::new().bg(ground(look))),
            );
            let words = Span::styled(text.trim_end().replace('\t', "    "), look.panel);
            let mut said = Vec::new();
            put(
                &mut said,
                &[words],
                (std::slice::from_ref(&bar), std::slice::from_ref(&bar)),
                width,
            );
            lines.extend(said.into_iter().map(|line| filled(line, width, look.panel)));
        }
        Entry::Agent(text) => {
            let text = rich::lines(text.trim_end(), width.saturating_sub(2), look);
            for (at, mut line) in text.into_iter().enumerate() {
                let mark = if at == 0 { "\u{25c6} " } else { "  " };
                line.spans.insert(0, Span::styled(mark, look.agent));
                lines.push(line);
            }
        }
        Entry::Thought { text, open } => {
            let mark = if *open { "\u{25be}" } else { "\u{25b8}" };
            let count = text.trim().lines().count();
            let more = if count == 1 { "line" } else { "lines" };
            let head = format!("  {mark} Thinking  {count} {more}");
            lines.push(Line::styled(head, look.thought));
            if *open {
                spoken(
                    &mut lines,
                    "  \u{2502} ",
                    look.muted,
                    (text, look.thought),
                    width,
                );
            }
        }
        Entry::Tool(tool) => {
            if tool.parent.is_some() {
                lines.clear();
            }
            tool_lines(tool, tool.parent.is_some(), width, look, &mut lines);
        }
        Entry::Note { text, bad } => {
            let (mark, style) = if *bad {
                ("! ", look.bad)
            } else {
                ("- ", look.muted)
            };
            spoken(&mut lines, mark, style, (text, style), width);
        }
    }
    lines
}

fn ground(look: &Look) -> ratatui::style::Color {
    look.panel.bg.unwrap_or_default()
}

fn spoken(
    lines: &mut Vec<Line<'static>>,
    mark: &'static str,
    mark_style: Style,
    (text, style): (&str, Style),
    width: usize,
) {
    let first = Span::styled(mark, mark_style);
    let rest = if mark.starts_with(' ') { mark } else { "  " };
    let rest = Span::styled(rest, mark_style);
    let words = Span::styled(text.trim_end().replace('\t', "    "), style);
    put(lines, &[words], (&[first], &[rest]), width);
}

/// The mark, the word and the style of a state; each of them says it alone.
pub fn state_words(state: ToolState, look: &Look) -> (&'static str, &'static str, Style) {
    match state {
        ToolState::Pending | ToolState::Running => ("\u{25cb}", "running", look.tool),
        ToolState::Done => ("\u{2713}", "done", look.good),
        ToolState::Failed => ("\u{2717}", "failed", look.bad),
        ToolState::Refused => ("\u{2298}", "refused", look.bad),
        ToolState::Unclear => ("?", "unclear whether it happened", look.asks),
        ToolState::Waits => ("?", "waits for you", look.asks),
    }
}

fn tool_lines(tool: &Tool, below: bool, width: usize, look: &Look, lines: &mut Vec<Line<'static>>) {
    let (mark, words, style) = state_words(tool.state, look);
    let (part, inside) = if below {
        ("    \u{2514} ", "        ")
    } else {
        ("  ", "    ")
    };
    let fold = if tool.open { "\u{25be}" } else { "\u{25b8}" };
    let came = tool.came.iter().map(|came| format!("  {fold} {came}"));
    let head = [
        Span::styled(
            tool.title.clone(),
            look.tool.add_modifier(ratatui::style::Modifier::BOLD),
        ),
        Span::styled(format!("  {words}"), style),
        Span::styled(came.collect::<String>(), look.muted),
    ];
    let first = [
        Span::styled(part, look.line),
        Span::styled(format!("{mark} "), style),
    ];
    put(lines, &head, (&first, &[Span::raw(inside)]), width);
    if let Some(page) = &tool.page {
        let words = [
            Span::styled("Decide it at the page of Arbora: ", look.text),
            Span::styled(page.clone(), look.link),
        ];
        put(
            lines,
            &words,
            (&[Span::raw(inside)], &[Span::raw(inside)]),
            width,
        );
    }
    if tool.came.is_some() && !tool.open {
        return;
    }
    let room = width.saturating_sub(inside.len());
    let mut shown = Vec::new();
    for detail in &tool.details {
        detail_lines(detail, room, look, &mut shown);
    }
    let is_change = tool
        .details
        .iter()
        .any(|detail| matches!(detail, Detail::Change(_)));
    let peek = if is_change { PEEK_CHANGE } else { PEEK };
    let hidden = shown.len().saturating_sub(peek);
    if !tool.open && hidden > 1 {
        shown.truncate(peek);
        shown.push(Line::styled(format!("{hidden} more lines"), look.muted));
    }
    for mut line in shown {
        line.spans.insert(0, Span::raw(inside));
        lines.push(line);
    }
}

pub fn detail_lines(detail: &Detail, width: usize, look: &Look, lines: &mut Vec<Line<'static>>) {
    match detail {
        Detail::Text(text) => {
            let words = Span::styled(text.trim_end().replace('\t', "    "), look.muted);
            put(lines, &[words], (&[], &[]), width);
        }
        Detail::Change(change) => change_lines(change, width, look, lines),
    }
}

// contract: TUIG-RUNTIME-R011.17.2
/// Numbers, signs and grounds: the sign alone says what was added and what was removed.
pub fn change_lines(change: &Change, width: usize, look: &Look, lines: &mut Vec<Line<'static>>) {
    for line in &change.lines {
        let (sign, style) = match line.mark {
            Mark::Same => (' ', look.text),
            Mark::Added => ('+', look.added),
            Mark::Removed => ('-', look.removed),
            Mark::Gap => {
                let words = if line.text.is_empty() {
                    "\u{22ee}"
                } else {
                    &line.text
                };
                lines.push(Line::styled(format!("     {words}"), look.muted));
                continue;
            }
        };
        let number = line.number.map(|n| n.to_string()).unwrap_or_default();
        let first = [
            Span::styled(format!("{number:>4} "), look.muted),
            Span::styled(format!("{sign} "), style),
        ];
        let rest = [Span::raw("     "), Span::styled("  ", style)];
        let mut part = Vec::new();
        put(
            &mut part,
            &[Span::styled(line.text.clone(), style)],
            (&first, &rest),
            width,
        );
        lines.extend(part.into_iter().map(|line| filled(line, width, style)));
    }
}
