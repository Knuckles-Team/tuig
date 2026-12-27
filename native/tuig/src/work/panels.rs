//! What stands over the conversation: a question, a list, the bypass and the help.
use super::actions::{ACTIONS, Action, key_of};
use super::look::Look;
use super::mode::length;
use super::paint::Places;
use super::picker::Picker;
use super::rows::change_lines;
use super::talk::{Asking, Detail, Talk};
use super::window::{Over, Press, Window};
use super::wrap::{put, width_of};
use crate::folder::question::Answer;
use crate::folder::steps::Step;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Clear, Paragraph};

const WIDEST: u16 = 100;

pub fn question_height(asking: &Asking, area: Rect) -> u16 {
    let lines = match &asking.detail {
        Detail::Change(change) => change.lines.len(),
        Detail::Text(text) => text.len() / usize::from(area.width.max(1)) + text.lines().count(),
    };
    let wanted = u16::try_from(lines + 6).unwrap_or(u16::MAX);
    wanted.min(area.height * 3 / 5)
}

pub fn question_words(asking: &Asking) -> String {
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

// contract: TUIG-RUNTIME-R011.17.2
pub fn question(
    frame: &mut Frame,
    asking: &Asking,
    focused: bool,
    look: &Look,
    places: &mut Places,
) {
    let kind = if focused {
        BorderType::Thick
    } else {
        BorderType::Rounded
    };
    let block = Block::bordered()
        .border_type(kind)
        .border_style(look.asks)
        .title(format!(" {} ", question_words(asking)));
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
    let width = usize::from(detail.width);
    match &asking.detail {
        Detail::Change(change) => change_lines(change, width, look, &mut lines),
        Detail::Text(text) => {
            let words = Span::styled(text.clone(), look.text);
            put(&mut lines, &[words], (&[], &[]), width);
        }
    }
    let most = lines.len().saturating_sub(detail.height.into());
    let top = asking.scroll.min(most);
    let shown = lines.into_iter().skip(top).take(detail.height.into());
    frame.render_widget(Paragraph::new(shown.collect::<Vec<_>>()), detail);
    answer_buttons(frame, buttons, asking, look, places);
    let hint = match (&asking.question.scope, most > top) {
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
        let (words, style) = match answer {
            Answer::No => (" No (n) ", look.bad),
            Answer::Once => (" Yes, this once (y) ", look.good),
            Answer::Session => (" Yes, in this session (s) ", look.asks),
        };
        let button = place(&mut x, words, area);
        let chosen = asking.chosen == Some(*answer);
        let raised = style.bg(look.raised.bg.unwrap_or_default());
        let style = if chosen { look.chosen } else { raised };
        frame.render_widget(Span::styled(words, style), button);
        places.answers.push((button, *answer));
    }
}

/// The next place in a row of buttons.
fn place(x: &mut u16, words: &str, area: Rect) -> Rect {
    let width = u16::try_from(width_of(words)).unwrap_or(u16::MAX);
    let button = Rect::new(*x, area.y, width, 1).intersection(area);
    *x = x.saturating_add(width + 2);
    button
}

// contract: TUIG-RUNTIME-R037.1
/// What an empty conversation shows.
pub fn welcome(frame: &mut Frame, area: Rect, talk: &Talk, earlier: usize, look: &Look) {
    let letters = [
        ("t", look.agent),
        ("u", look.person),
        ("i", look.thought),
        ("g", look.heading),
    ];
    let name = letters.map(|(letter, style)| Span::styled(format!("{letter} "), style));
    let mut lines = vec![
        Line::from(name.to_vec()),
        Line::default(),
        Line::styled(
            format!("What do you want to do in {}?", talk.folder),
            look.text,
        ),
        Line::default(),
    ];
    let mut hint = |key: &str, words: &str| {
        lines.push(Line::from(vec![
            Span::styled(format!("{key}  "), look.person),
            Span::styled(words.to_owned(), look.muted),
        ]));
    };
    hint("@", "names a file");
    hint("/", "shows every action");
    if earlier > 0 {
        hint(
            key_of(Action::Sessions),
            &format!("{earlier} earlier conversations"),
        );
    }
    hint(key_of(Action::Help), "shows the keys");
    // Notes, for example about the local arbora, stay in sight.
    for entry in &talk.entries {
        lines.extend(super::rows::entry_lines(entry, area.width.into(), look));
    }
    let height = u16::try_from(lines.len())
        .unwrap_or(u16::MAX)
        .min(area.height);
    let top = area.y + (area.height - height) / 3;
    let middle = Rect::new(area.x, top, area.width, height);
    frame.render_widget(Paragraph::new(lines).centered(), middle);
}

/// A box in the middle of the screen, with nothing of the screen below it.
fn boxed(frame: &mut Frame, title: &str, lines: usize, look: &Look, places: &mut Places) -> Rect {
    let whole = frame.area();
    let width = whole.width.saturating_sub(4).min(WIDEST);
    let height = u16::try_from(lines + 2).unwrap_or(u16::MAX);
    let height = height.min(whole.height.saturating_sub(2)).max(3);
    let area = Rect::new(
        (whole.width - width.min(whole.width)) / 2,
        whole.height.saturating_sub(height) / 3,
        width,
        height,
    )
    .intersection(whole);
    let border = look.person.bg(look.raised.bg.unwrap_or_default());
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(border)
        .style(look.raised)
        .title(format!(" {title} "));
    let inner = block.inner(area);
    frame.render_widget(Clear, area);
    frame.render_widget(block, area);
    places.panel = area;
    inner
}

pub fn over(frame: &mut Frame, window: &Window, look: &Look, places: &mut Places) {
    match &window.over {
        None => {}
        Some(over) => {
            places.over.clear();
            match over {
                Over::Pick(picker) => list(frame, picker, look, places),
                Over::Bypass => bypass(frame, window, look, places),
                Over::Help => help(frame, look, places),
            }
        }
    }
}

fn list(frame: &mut Frame, picker: &Picker, look: &Look, places: &mut Places) {
    let shown = picker.shown();
    let inner = boxed(frame, picker.title, shown.len().max(1) + 3, look, places);
    let [typed, note, body] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Min(0),
    ])
    .areas(inner);
    let on = |style: Style| style.bg(look.raised.bg.unwrap_or_default());
    let words = Line::from(vec![
        Span::styled(" \u{203a} ", on(look.person)),
        Span::styled(picker.typed.clone(), look.raised),
    ]);
    let cursor = (
        typed.x + 3 + u16::try_from(width_of(&picker.typed)).unwrap_or(0),
        typed.y,
    );
    frame.render_widget(words, typed);
    frame.set_cursor_position(cursor);
    let hint = match picker.note.as_str() {
        "" if shown.is_empty() => "Nothing has this name",
        note => note,
    };
    frame.render_widget(Line::styled(format!("   {hint}"), on(look.muted)), note);
    let height = usize::from(body.height).max(1);
    let first = (picker.at + 1).saturating_sub(height);
    for (row, (at, item)) in shown
        .iter()
        .enumerate()
        .skip(first)
        .take(height)
        .enumerate()
    {
        let place = Rect::new(
            body.x,
            body.y + u16::try_from(row).unwrap_or(0),
            body.width,
            1,
        );
        let taken = at == picker.at;
        let (name, about) = if taken {
            (look.chosen, look.chosen)
        } else {
            (look.raised, on(look.muted))
        };
        let room = usize::from(place.width).saturating_sub(width_of(&item.about) + 6);
        let label = clipped(&item.name, room.max(12));
        let gap = (room + 2).saturating_sub(width_of(&label)).max(2);
        let line = Line::from(vec![
            Span::styled(format!("  {label}"), name),
            Span::styled(" ".repeat(gap), about),
            Span::styled(format!("{}  ", item.about), about),
        ]);
        frame.render_widget(line, place);
        places.picks.push((place, at));
    }
}

/// The start of a name, for one line.
fn clipped(name: &str, room: usize) -> String {
    if width_of(name) <= room {
        return name.to_owned();
    }
    let mut width = 1;
    let fits = |c: &char| {
        width += width_of(c.encode_utf8(&mut [0; 4]));
        width <= room
    };
    name.chars().take_while(fits).chain(['\u{2026}']).collect()
}

type Said = Vec<(String, Style)>;
type Buttons = Vec<(&'static str, Press)>;

/// What the mode is now, and what the person can do about it here.
fn mode_words(window: &Window, look: &Look) -> (Said, Buttons) {
    let talk = window.talks.get(window.at);
    let session = talk.and_then(|talk| talk.session.as_deref());
    let Some(told) = &window.mode.told else {
        let words = match window.mode.why.as_str() {
            "" => ("Arbora is asked".to_owned(), look.muted),
            why => (why.to_owned(), look.bad),
        };
        return (vec![words], Vec::new());
    };
    let warning = (told.warning.clone(), look.bad);
    let Some(left) = window.mode.lasts(session, window.now_ms).map(length) else {
        let off = "The bypass is off: every step that needs a yes asks you.";
        let next = if told.allowed {
            ("Switch it on at the page of Arbora:", look.text)
        } else {
            let words = "Your account may not switch it on. An operator of Arbora allows it.";
            (words, look.asks)
        };
        let said = [(off, look.good), next].map(|(text, style)| (text.to_owned(), style));
        return ([said.to_vec(), vec![warning]].concat(), Vec::new());
    };
    let off = (" Switch it off everywhere (x) ", Press::Off);
    if window.mode.accepted {
        let words = format!("The bypass is ON in this window for another {left}.");
        let here = (" Not in this window (n) ", Press::Accept(false));
        return (vec![(words, look.alarm), warning], vec![here, off]);
    }
    let words = format!("The bypass is on at Arbora for another {left}, but not in this window.");
    let here = (" Use it in this window (a) ", Press::Accept(true));
    (vec![(words, look.asks), warning], vec![here, off])
}

fn bypass(frame: &mut Frame, window: &Window, look: &Look, places: &mut Places) {
    let (mut said, mut buttons) = mode_words(window, look);
    if let Some(page) = window.bypass_page() {
        said.push((page.clone(), look.link));
        buttons.push((" Open the page (o) ", Press::Page(page)));
    }
    if let Some(told) = &window.mode.told {
        for (title, list) in [
            ("It covers:", &told.covers),
            ("It never covers:", &told.stays),
        ]
        .into_iter()
        .filter(|(_, list)| !list.is_empty())
        {
            said.push((String::new(), look.text));
            said.push((title.to_owned(), look.heading));
            let point = |one: &String| format!("\u{2022} {}", super::diff::visible(one));
            said.extend(list.iter().map(|one| (point(one), look.text)));
        }
    }
    buttons.push((" Look again (r) ", Press::Look));
    buttons.push((" Close (Esc) ", Press::CloseOver));
    let width = usize::from(frame.area().width.saturating_sub(8).min(WIDEST - 4));
    let mut lines = Vec::new();
    for (text, style) in said {
        let style = style.bg(look.raised.bg.unwrap_or_default());
        put(&mut lines, &[Span::styled(text, style)], (&[], &[]), width);
    }
    let inner = boxed(frame, "Bypass of approvals", lines.len() + 2, look, places);
    let [body, row] = Layout::vertical([Constraint::Min(0), Constraint::Length(2)]).areas(inner);
    let body = body.inner(ratatui::layout::Margin::new(1, 0));
    frame.render_widget(Paragraph::new(lines), body);
    button_rows(frame, row, buttons, look, places);
}

/// The buttons beside each other, and below when a row is full.
fn button_rows(frame: &mut Frame, area: Rect, all: Buttons, look: &Look, places: &mut Places) {
    let (mut x, mut row) = (area.x + 1, area);
    for (words, press) in all {
        if x + u16::try_from(words.len()).unwrap_or(0) > row.right() && row.height > 1 {
            row = Rect::new(row.x, row.y + 1, row.width, 1);
            x = row.x + 1;
        }
        let button = place(&mut x, words, row);
        frame.render_widget(Span::styled(words, look.chosen), button);
        places.over.push((button, press));
    }
}

fn help(frame: &mut Frame, look: &Look, places: &mut Places) {
    let on = |style: Style| style.bg(look.raised.bg.unwrap_or_default());
    let more = [
        (
            "Enter",
            "Send the message, or keep it for the end of the turn",
        ),
        ("Alt+Enter", "New line; Ctrl+J does the same"),
        ("Up", "An earlier message, when the box is empty"),
        ("Tab", "Go to the question and back"),
        (
            "n  y  s",
            "In a question: no, yes once, yes in this session",
        ),
        ("Alt+1..9", "Go to a tab"),
        ("PageUp", "Read back; the mouse wheel does the same"),
        ("Shift+mouse", "Select text with the terminal"),
        ("Ctrl+C", "Stop the turn, and then leave"),
    ];
    let actions = ACTIONS.iter().map(|entry| (entry.key, entry.name));
    let line = |(key, words): (&str, &str)| {
        Line::from(vec![
            Span::styled(format!(" {key:<13}"), on(look.person)),
            Span::styled(words.to_owned(), look.raised),
        ])
    };
    let lines: Vec<_> = more.into_iter().chain(actions).map(line).collect();
    let inner = boxed(frame, "Keys", lines.len(), look, places);
    frame.render_widget(Paragraph::new(lines), inner);
    places.over.push((places.panel, Press::CloseOver));
}
