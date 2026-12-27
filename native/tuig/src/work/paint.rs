//! Draws the work screen, and says where things are for the mouse.
use super::diff::{Change, Mark};
use super::look::Look;
use super::talk::{Asking, Detail, Entry, Phase, Talk, Tool};
use crate::door::updates::ToolState;
use crate::folder::question::Answer;
use crate::folder::steps::Step;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Position, Rect};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};

/// Lines of a closed tool card.
const PEEK: usize = 6;

#[derive(Default)]
pub struct Places {
    pub talk: Rect,
    pub question: Rect,
    pub answers: Vec<(Rect, Answer)>,
    /// Where a click opens or closes an entry.
    pub folds: Vec<(Rect, usize)>,
    /// How far up the conversation goes.
    pub most_above: usize,
}

pub fn screen(frame: &mut Frame, talk: &Talk, look: &Look) -> Places {
    let area = frame.area();
    frame.buffer_mut().set_style(area, look.text);
    let message = message_height(talk, area);
    let asking = talk.asking.as_ref();
    let question = asking.map_or(0, |asking| question_height(asking, area));
    let [head, body, ask, write, foot] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(1),
        Constraint::Length(question),
        Constraint::Length(message),
        Constraint::Length(1),
    ])
    .areas(area);
    let mut places = Places {
        talk: body,
        question: ask,
        ..Places::default()
    };
    header(frame, head, talk, look);
    conversation(frame, talk, look, &mut places);
    if let Some(asking) = asking {
        question_box(frame, asking, talk.at_question, look, &mut places);
    }
    message_box(frame, write, talk, look);
    footer(frame, foot, talk, look);
    places
}

fn header(frame: &mut Frame, area: Rect, talk: &Talk, look: &Look) {
    let mut words = vec![
        Span::styled(" tuig ", look.agent),
        Span::styled(talk.folder.clone(), look.text),
    ];
    if talk.edits_allowed {
        words.push(Span::styled("  edits allowed until the end", look.asks));
    }
    frame.render_widget(Line::from(words), area);
}

/// Wrapped rows of the conversation, and which entry each foldable head belongs to.
fn conversation(frame: &mut Frame, talk: &Talk, look: &Look, places: &mut Places) {
    let area = places.talk;
    let mut lines = Vec::new();
    let mut heads = Vec::new();
    for (at, entry) in talk.entries.iter().enumerate() {
        lines.push(Line::default());
        if matches!(entry, Entry::Tool(_) | Entry::Thought { .. }) {
            heads.push((lines.len(), at));
        }
        entry_lines(entry, look, &mut lines);
    }
    let rows = |lines: &[Line<'static>]| {
        Paragraph::new(lines.to_vec())
            .wrap(Wrap { trim: false })
            .line_count(area.width)
    };
    let whole = rows(&lines);
    let height = usize::from(area.height);
    places.most_above = whole.saturating_sub(height);
    let top = places.most_above.saturating_sub(talk.above_end);
    for (line, entry) in heads {
        let row = rows(&lines[..line]);
        if (top..top + height).contains(&row) {
            let y = area.y + u16::try_from(row - top).unwrap_or(0);
            places
                .folds
                .push((Rect::new(area.x, y, area.width, 1), entry));
        }
    }
    let shown = Paragraph::new(lines)
        .wrap(Wrap { trim: false })
        .scroll((u16::try_from(top).unwrap_or(u16::MAX), 0));
    frame.render_widget(shown, area);
}

fn entry_lines(entry: &Entry, look: &Look, lines: &mut Vec<Line<'static>>) {
    match entry {
        Entry::Person(text) => spoken(lines, "\u{203a} ", look.person, text, look.person),
        Entry::Agent(text) => spoken(lines, "\u{2022} ", look.agent, text, look.text),
        Entry::Thought { text, open } => {
            let mark = if *open { "\u{25be}" } else { "\u{25b8}" };
            let head = format!("  {mark} Thinking");
            lines.push(Line::styled(head, look.thought));
            if *open {
                spoken(lines, "    ", look.muted, text, look.thought);
            }
        }
        Entry::Tool(tool) => tool_lines(tool, look, lines),
        Entry::Note { text, bad } => {
            let (mark, style) = if *bad {
                ("! ", look.bad)
            } else {
                ("- ", look.muted)
            };
            spoken(lines, mark, style, text, style);
        }
    }
}

fn spoken(
    lines: &mut Vec<Line<'static>>,
    mark: &'static str,
    mark_style: Style,
    text: &str,
    style: Style,
) {
    for (at, line) in text.trim_end().split('\n').enumerate() {
        let first = if at == 0 || mark.trim().is_empty() {
            mark
        } else {
            "  "
        };
        lines.push(Line::from(vec![
            Span::styled(first, mark_style),
            Span::styled(line.replace('\t', "    "), style),
        ]));
    }
}

fn tool_lines(tool: &Tool, look: &Look, lines: &mut Vec<Line<'static>>) {
    let (mark, words, style) = match tool.state {
        ToolState::Pending | ToolState::Running => ("\u{25cb}", "running", look.tool),
        ToolState::Done => ("\u{2713}", "done", look.good),
        ToolState::Failed => ("\u{2717}", "failed", look.bad),
    };
    lines.push(Line::from(vec![
        Span::styled(format!("  {mark} "), style),
        Span::styled(tool.title.clone(), look.tool),
        Span::styled(format!("  {words}"), style),
    ]));
    let mut inside = Vec::new();
    for detail in &tool.details {
        detail_lines(detail, look, &mut inside);
    }
    let hidden = inside.len().saturating_sub(PEEK);
    if !tool.open && hidden > 0 {
        inside.truncate(PEEK);
        inside.push(Line::styled(format!("{hidden} more lines"), look.muted));
    }
    for mut line in inside {
        line.spans.insert(0, Span::styled("    ", look.muted));
        lines.push(line);
    }
}

fn detail_lines(detail: &Detail, look: &Look, lines: &mut Vec<Line<'static>>) {
    match detail {
        Detail::Text(text) => {
            let text = text.trim_end().split('\n');
            lines.extend(text.map(|line| Line::styled(line.replace('\t', "    "), look.muted)));
        }
        Detail::Change(change) => change_lines(change, look, lines),
    }
}

fn change_lines(change: &Change, look: &Look, lines: &mut Vec<Line<'static>>) {
    for line in &change.lines {
        let (sign, style) = match line.mark {
            Mark::Same => (' ', look.text),
            Mark::Added => ('+', look.added),
            Mark::Removed => ('-', look.removed),
            Mark::Gap => {
                let words = if line.text.is_empty() {
                    "..."
                } else {
                    &line.text
                };
                lines.push(Line::styled(format!("     {words}"), look.muted));
                continue;
            }
        };
        let number = line.number.map(|n| n.to_string()).unwrap_or_default();
        lines.push(Line::from(vec![
            Span::styled(format!("{number:>4} "), look.muted),
            Span::styled(format!("{sign} {}", line.text), style),
        ]));
    }
}

fn question_height(asking: &Asking, area: Rect) -> u16 {
    let lines = match &asking.detail {
        Detail::Change(change) => change.lines.len(),
        Detail::Text(text) => text.len() / usize::from(area.width.max(1)) + text.lines().count(),
    };
    let wanted = u16::try_from(lines + 6).unwrap_or(u16::MAX);
    wanted.min(area.height * 3 / 5)
}

fn question_words(asking: &Asking) -> String {
    let question = &asking.question;
    match (&question.step, &asking.detail) {
        (Step::Change { before, .. }, Detail::Change(change)) => {
            let what = if before.is_some() {
                "Change"
            } else {
                "Make the new file"
            };
            let (added, removed) = (change.added, change.removed);
            format!("{what} {}?  +{added} -{removed}", question.place)
        }
        (Step::Read { .. }, _) => format!("Give {} to the model?", question.place),
        (Step::Call { .. }, _) if question.money => format!("Pay with {}?", question.place),
        (Step::Call { .. }, _) => format!("Send this call to {}?", question.place),
        _ if question.place.is_empty() => "Run this command in the folder?".to_owned(),
        _ => format!("Run this command in {}?", question.place),
    }
}

fn question_box(
    frame: &mut Frame,
    asking: &Asking,
    focused: bool,
    look: &Look,
    places: &mut Places,
) {
    let title = format!(" {} ", question_words(asking));
    let block = Block::new()
        .borders(Borders::ALL)
        .border_style(look.asks)
        .title(title);
    let inner = block.inner(places.question);
    frame.render_widget(block, places.question);
    let [danger, detail, buttons, scope] = Layout::vertical([
        Constraint::Length(u16::from(!asking.question.dangers.is_empty())),
        Constraint::Min(1),
        Constraint::Length(1),
        Constraint::Length(1),
    ])
    .areas(inner);
    let words = format!("! It {}", asking.question.dangers.join(", "));
    frame.render_widget(Line::styled(words, look.bad), danger);

    let mut lines = Vec::new();
    match &asking.detail {
        Detail::Change(change) => change_lines(change, look, &mut lines),
        Detail::Text(text) => {
            let text = text.split('\n');
            lines.extend(text.map(|line| Line::styled(line.to_owned(), look.text)));
        }
    }
    let shown = Paragraph::new(lines).wrap(Wrap { trim: false });
    let most = shown
        .line_count(detail.width)
        .saturating_sub(detail.height.into());
    let top = u16::try_from(asking.scroll.min(most)).unwrap_or(u16::MAX);
    frame.render_widget(shown.scroll((top, 0)), detail);
    answer_buttons(frame, buttons, asking, look, places);
    let hint = match (&asking.question.scope, most > usize::from(top)) {
        (_, true) => "There is more below: Up and Down show it.".to_owned(),
        (Some(words), _) => format!("Yes in this session: {words}."),
        _ if focused => "This yes is for this one step only.".to_owned(),
        _ => "Tab goes to the question.".to_owned(),
    };
    frame.render_widget(Line::styled(hint, look.muted), scope);
}

fn answer_buttons(
    frame: &mut Frame,
    area: Rect,
    asking: &Asking,
    look: &Look,
    places: &mut Places,
) {
    let mut x = area.x;
    for answer in asking.answers() {
        let words = match answer {
            Answer::No => " No (n) ",
            Answer::Once => " Yes, this once (y) ",
            Answer::Session => " Yes, in this session (s) ",
        };
        let width = u16::try_from(words.len()).unwrap_or(u16::MAX);
        let button = Rect::new(x, area.y, width, 1).intersection(area);
        let chosen = asking.chosen == Some(*answer);
        let style = if chosen { look.chosen } else { look.asks };
        frame.render_widget(Span::styled(words, style), button);
        places.answers.push((button, *answer));
        x = x.saturating_add(width + 2);
    }
}

fn message_height(talk: &Talk, area: Rect) -> u16 {
    let width = usize::from(area.width.saturating_sub(4).max(1));
    let lines = talk.draft.text().split('\n');
    let rows = lines
        .map(|line| Span::raw(line).width() / width + 1)
        .sum::<usize>();
    u16::try_from(rows).unwrap_or(u16::MAX).min(area.height / 3) + 2
}

fn message_box(frame: &mut Frame, area: Rect, talk: &Talk, look: &Look) {
    let focused = !talk.at_question;
    let border = if focused { look.person } else { look.muted };
    let block = Block::new()
        .borders(Borders::TOP | Borders::BOTTOM)
        .border_style(border);
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let width = usize::from(inner.width.saturating_sub(4).max(1));
    let (rows, (x, y)) = folded(talk.draft.text(), talk.draft.before(), width);
    let top = (y + 1).saturating_sub(inner.height.into());
    let lines = rows.into_iter().skip(top).map(|row| {
        let words = Span::styled(row, look.text);
        Line::from(vec![Span::styled("\u{203a} ", look.person), words])
    });
    frame.render_widget(Paragraph::new(lines.collect::<Vec<_>>()), inner);
    if focused {
        let to = |n: usize| u16::try_from(n).unwrap_or(0);
        frame.set_cursor_position(Position::new(
            inner.x + 2 + to(x),
            inner.y + to(y.saturating_sub(top)),
        ));
    }
}

/// The text in rows of at most `width` cells, and the cell of the cursor.
fn folded(text: &str, before: &str, width: usize) -> (Vec<String>, (usize, usize)) {
    let mut rows = vec![String::new()];
    let mut used = 0;
    let mut cursor = (0, 0);
    for (at, c) in text.char_indices() {
        let cells = Span::raw(c.encode_utf8(&mut [0; 4]).to_owned()).width();
        if c == '\n' || used + cells > width {
            if at == before.len() && c == '\n' {
                cursor = (used, rows.len() - 1);
            }
            rows.push(String::new());
            used = 0;
        }
        if c != '\n' {
            if at == before.len() {
                cursor = (used, rows.len() - 1);
            }
            rows.last_mut().expect("one row at least").push(c);
            used += cells;
        }
    }
    if before.len() == text.len() {
        cursor = (used, rows.len() - 1);
    }
    (rows, cursor)
}

fn footer(frame: &mut Frame, area: Rect, talk: &Talk, look: &Look) {
    let state = match talk.phase {
        _ if talk.asking.is_some() => "waits for your answer",
        Phase::Opening => "opens the folder",
        Phase::Ready => "ready",
        Phase::Running => "works",
        Phase::Stopping => "stops",
        Phase::Away => "makes the connection again",
        Phase::Closed => "closed",
    };
    let keys = match talk.phase {
        _ if talk.at_question => "Left/Right choose  Enter answer  Up/Down read  Esc back",
        _ if talk.asking.is_some() => "Tab question  Esc stop",
        Phase::Running => "Esc stop  Enter queue",
        Phase::Stopping => "Ctrl+C quit",
        _ => "Enter send  Alt+Enter new line  Ctrl+C quit",
    };
    let mut words = format!(" {state}");
    if !talk.queued.is_empty() {
        words.push_str(&format!(" \u{b7} {} queued", talk.queued.len()));
    }
    if let Some((used, size)) = talk.usage {
        words.push_str(&format!(" \u{b7} {used} of {size} tokens"));
    }
    let style = if talk.asking.is_some() {
        look.asks
    } else {
        look.muted
    };
    let line = Line::from(vec![
        Span::styled(words, style),
        Span::styled(format!("   {keys}"), look.muted),
    ]);
    frame.render_widget(line, area);
}
