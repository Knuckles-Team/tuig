//! Draws the window, and says where things are for the mouse.
use super::actions::{Action, key_of};
use super::look::Look;
use super::panels;
use super::rows::state_words;
use super::talk::{Phase, Talk};
use super::window::{Press, Window};
use crate::folder::question::Answer;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Position, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph};
use unicode_width::UnicodeWidthStr;

/// The most steps of a plan that stand over the message.
const STEPS: usize = 6;
/// Pictures of the sign that turns while an agent works.
const TURNING: [&str; 10] = [
    "\u{280b}", "\u{2819}", "\u{2839}", "\u{2838}", "\u{283c}", "\u{2834}", "\u{2826}", "\u{2827}",
    "\u{2807}", "\u{280f}",
];
const PICTURE_MS: u128 = 100;

#[derive(Default)]
pub struct Places {
    pub talk: Rect,
    pub question: Rect,
    pub answers: Vec<(Rect, Answer)>,
    /// Where a click opens or closes an entry.
    pub folds: Vec<(Rect, usize)>,
    pub tabs: Vec<(Rect, usize)>,
    pub buttons: Vec<(Rect, Press)>,
    /// The list or panel over the screen, its entries and its buttons.
    pub panel: Rect,
    pub picks: Vec<(Rect, usize)>,
    pub over: Vec<(Rect, Press)>,
    /// How far up the conversation goes.
    pub most_above: usize,
}

// contract: TUIG-RUNTIME-R011.17.1
pub fn screen(frame: &mut Frame, window: &mut Window, look: &Look) -> Places {
    let area = frame.area();
    frame.buffer_mut().set_style(area, look.text);
    window.talk();
    let talk = &window.talks[window.at];
    let label = window.mode.label(talk.session.as_deref(), window.now_ms);
    let steps = if talk.works() {
        talk.steps.len().min(STEPS)
    } else {
        0
    };
    let question = talk.asking.as_ref();
    let question = question.map_or(0, |asking| panels::question_height(asking, area));
    let [tabs, alarm, body, plan, ask, write, foot] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(u16::from(label.is_some())),
        Constraint::Min(1),
        Constraint::Length(u16::try_from(steps).unwrap_or(0)),
        Constraint::Length(question),
        Constraint::Length(message_height(talk, area)),
        Constraint::Length(1),
    ])
    .areas(area);
    let mut places = Places {
        talk: body,
        question: ask,
        ..Places::default()
    };
    tab_line(frame, tabs, window, look, &mut places);
    if let Some(label) = label {
        let style = if window.mode.accepted {
            look.alarm
        } else {
            look.asks
        };
        let line = Line::styled(format!(" {label}  (F4 ends it) "), style);
        frame.render_widget(line, alarm);
        places.buttons.push((alarm, Press::Act(Action::Bypass)));
    }
    conversation(frame, window, look, &mut places);
    let talk = &window.talks[window.at];
    plan_lines(frame, plan, talk, look);
    if let Some(asking) = &talk.asking {
        panels::question(frame, asking, talk.at_question, look, &mut places);
    }
    message_box(frame, write, talk, look, window.over.is_none());
    footer(frame, foot, window, look, &mut places);
    panels::over(frame, window, look, &mut places);
    places
}

fn turning(window: &Window) -> &'static str {
    if window.quiet {
        return "\u{25cb}";
    }
    let at = window.started.elapsed().as_millis() / PICTURE_MS;
    TURNING[usize::try_from(at).unwrap_or(0) % TURNING.len()]
}

fn cells(count: usize) -> u16 {
    u16::try_from(count).unwrap_or(u16::MAX)
}

fn short(text: &str, most: usize) -> String {
    if text.chars().count() <= most {
        return text.to_owned();
    }
    let start = text.chars().take(most.saturating_sub(1));
    start.chain(['\u{2026}']).collect()
}

/// The tabs with who works, who waits and who has news. The shown one is always in sight.
fn tab_line(frame: &mut Frame, area: Rect, window: &Window, look: &Look, places: &mut Places) {
    let room = usize::from(area.width).saturating_sub(4);
    let most = (room / window.talks.len().clamp(1, 6)).clamp(12, 34) - 6;
    let name = |at: usize| {
        let talk = &window.talks[at];
        let (mark, style) = match talk.phase {
            _ if talk.asking.is_some() => ("?", look.asks),
            Phase::Closed => ("\u{2717}", look.bad),
            _ if talk.works() => (turning(window), look.agent),
            _ if talk.news => ("\u{2022}", look.good),
            _ => (" ", look.muted),
        };
        (
            format!(" {} {} ", at + 1, short(talk.name(), most)),
            mark,
            style,
        )
    };
    let width = |at: usize| name(at).0.width() + 2;
    let mut first = 0;
    while first < window.at && (first..=window.at).map(width).sum::<usize>() > room {
        first += 1;
    }
    let mut x = area.x;
    for at in first..window.talks.len() {
        let (words, mark, style) = name(at);
        let place = Rect::new(x, area.y, cells(words.width() + 2), 1).intersection(area);
        let shown = at == window.at;
        let tab = if shown {
            look.person.patch(look.raised)
        } else {
            look.muted
        };
        let ground = if shown { look.raised } else { look.text };
        let bold = tab.add_modifier(look.person.add_modifier);
        let words = Span::styled(words, if shown { bold } else { tab });
        let mark = Span::styled(format!("{mark} "), style.bg(ground.bg.unwrap_or_default()));
        frame.render_widget(Line::from(vec![mark, words]), place);
        places.tabs.push((place, at));
        x = x.saturating_add(place.width);
    }
    let plus = Rect::new(x, area.y, 3, 1).intersection(area);
    frame.render_widget(Span::styled(" + ", look.agent), plus);
    places.buttons.push((plus, Press::Act(Action::New)));
}

fn conversation(frame: &mut Frame, window: &mut Window, look: &Look, places: &mut Places) {
    let area = places.talk;
    let earlier = window.sessions.len();
    let talk = window.talk();
    if talk.is_empty() && talk.phase != Phase::Closed && talk.phase != Phase::Away {
        panels::welcome(frame, area, talk, earlier, look);
        return;
    }
    let size = (usize::from(area.width), usize::from(area.height));
    let above = talk.above_end;
    let view = talk.rows.view(&talk.entries, size, above, look);
    // Text that comes in below does not move what the person reads.
    if above > 0 && talk.whole > 0 && view.whole > talk.whole {
        talk.above_end += view.whole - talk.whole;
    }
    talk.whole = view.whole;
    places.most_above = view.whole.saturating_sub(size.1);
    talk.above_end = talk.above_end.min(places.most_above);
    for (row, entry) in &view.parts {
        let row = Rect::new(area.x, area.y + cells(*row), area.width, 2);
        places.folds.push((row.intersection(area), *entry));
    }
    frame.render_widget(Paragraph::new(view.lines), area);
    if talk.above_end > 0 {
        let words = format!(" \u{2193} {} lines below ", talk.above_end);
        let width = cells(words.width()).min(area.width);
        let place = Rect::new(area.right() - width, area.bottom() - 1, width, 1);
        frame.render_widget(Span::styled(words, look.chosen), place);
        places.over.push((place, Press::Act(Action::ToEnd)));
    }
}

fn plan_lines(frame: &mut Frame, area: Rect, talk: &Talk, look: &Look) {
    use crate::door::updates::ToolState::{Done, Running};
    // The steps around the first one that is not done.
    let open = talk.steps.iter().position(|step| step.state != Done);
    let most = talk.steps.len().saturating_sub(area.height.into());
    let first = open.unwrap_or(0).saturating_sub(1).min(most);
    let lines = talk.steps.iter().skip(first).map(|step| {
        let (mark, _, style) = state_words(step.state, look);
        let words = super::diff::visible(&step.text.replace('\n', " "));
        let text = if step.state == Running {
            look.text
        } else {
            look.muted
        };
        Line::from(vec![
            Span::styled(format!("  {mark} "), style),
            Span::styled(words, text),
        ])
    });
    frame.render_widget(Paragraph::new(lines.collect::<Vec<_>>()), area);
}

fn message_height(talk: &Talk, area: Rect) -> u16 {
    let width = usize::from(area.width.saturating_sub(4).max(1));
    let lines = talk.draft.text().split('\n');
    let rows = lines
        .map(|line| Span::raw(line).width() / width + 1)
        .sum::<usize>();
    cells(rows).min(area.height / 3) + 2
}

/// What the next message works with: the folder, its branch, the model, and what is allowed.
fn about(talk: &Talk, look: &Look) -> Line<'static> {
    let mut words = vec![Span::styled(format!(" {} ", talk.folder), look.text)];
    if let Some(branch) = &talk.branch {
        words.push(Span::styled(format!("({branch}) "), look.good));
    }
    let model = talk.model.as_deref().unwrap_or("model of Arbora");
    let model = super::diff::visible(model);
    words.push(Span::styled(format!("\u{b7} {model} "), look.thought));
    if talk.edits_allowed {
        let text = "\u{b7} edits here run without a question: F5 ends it ";
        words.push(Span::styled(text, look.asks));
    }
    Line::from(words)
}

fn message_box(frame: &mut Frame, area: Rect, talk: &Talk, look: &Look, on_top: bool) {
    let focused = !talk.at_question;
    let border = if focused { look.person } else { look.line };
    let block = Block::new()
        .borders(Borders::TOP | Borders::BOTTOM)
        .border_style(border)
        .title(about(talk, look));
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
    if focused && on_top {
        let place = (
            inner.x + 2 + cells(x),
            inner.y + cells(y.saturating_sub(top)),
        );
        frame.set_cursor_position(Position::from(place));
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

fn state(window: &Window, talk: &Talk) -> String {
    let words = match talk.phase {
        _ if talk.asking.is_some() => "waits for your answer",
        Phase::Opening => "opens the folder",
        Phase::Ready => "ready",
        Phase::Running => "works",
        Phase::Stopping => "stops",
        Phase::Away => "makes the connection again",
        Phase::Closed => "closed",
    };
    let turning = if talk.works() { turning(window) } else { "" };
    let mut words = format!("{turning} {words}");
    if let Some(since) = talk.since.filter(|_| talk.works()) {
        words.push_str(&format!(" {} s", since.elapsed().as_secs()));
    }
    if let Some(why) = &talk.away {
        words.push_str(&format!(" \u{b7} {why}"));
    }
    if !talk.queued.is_empty() {
        words.push_str(&format!(" \u{b7} {} queued", talk.queued.len()));
    }
    if let Some((used, size)) = talk.usage {
        words.push_str(&format!(" \u{b7} {used} of {size} tokens"));
    }
    words
}

fn footer(frame: &mut Frame, area: Rect, window: &Window, look: &Look, places: &mut Places) {
    let talk = &window.talks[window.at];
    let style = match talk.phase {
        _ if talk.asking.is_some() => look.asks,
        Phase::Away | Phase::Closed => look.bad,
        _ if talk.works() => look.agent,
        _ => look.muted,
    };
    let mut words = vec![Span::styled(state(window, talk), style)];
    if !window.said.is_empty() {
        words.push(Span::styled(format!("  {}", window.said), look.text));
    }
    let line = Line::from(words);
    let mut x = area.right();
    let left = area.x + cells(line.width()) + 2;
    let hints: &[(Action, &str)] = match talk.phase {
        _ if talk.at_question || talk.asking.is_some() => {
            let keys = if talk.at_question {
                "Left/Right choose  Enter answer  Up/Down read  Esc back"
            } else {
                "Tab goes to the question  Esc stops"
            };
            let place = Rect::new(left, area.y, cells(keys.width()), 1).intersection(area);
            frame.render_widget(Span::styled(keys, look.muted), place);
            &[]
        }
        Phase::Running => &[(Action::Palette, "actions"), (Action::Stop, "stop")],
        _ => &[
            (Action::Palette, "actions"),
            (Action::Bypass, "bypass"),
            (Action::Model, "model"),
            (Action::Sessions, "earlier"),
            (Action::New, "new"),
        ],
    };
    frame.render_widget(line, area);
    for (action, name) in hints {
        let key = key_of(*action);
        let width = cells(key.width() + name.width() + 3);
        if x < left + width {
            break;
        }
        x -= width;
        let hint = Line::from(vec![
            Span::styled(format!(" {key} "), look.person),
            Span::styled(format!("{name} "), look.muted),
        ]);
        let place = Rect::new(x, area.y, width, 1);
        frame.render_widget(hint, place);
        places.buttons.push((place, Press::Act(*action)));
    }
}
