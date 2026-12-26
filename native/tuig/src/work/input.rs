//! What keys and clicks do on the work screen.
use super::paint::Places;
use super::talk::{Detail, Entry, Phase, Talk};
use crate::door::client::Wish;
use crate::folder::question::Answer;
use crossterm::event::{
    Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use std::time::Instant;

/// What the loop has to do after an event.
pub enum Deed {
    Nothing,
    Ask(Wish),
    Quit,
}

const TAB: u64 = 1;
const WHEEL: usize = 3;

pub fn event(talk: &mut Talk, places: &Places, event: Event) -> Deed {
    match event {
        Event::Key(key) if key.kind != KeyEventKind::Release => on_key(talk, places, key),
        Event::Mouse(mouse) => on_mouse(talk, places, mouse),
        Event::Paste(text) => {
            // Pasted text is only ever text of the message.
            write(talk, &text);
            Deed::Nothing
        }
        _ => Deed::Nothing,
    }
}

fn write(talk: &mut Talk, text: &str) {
    if !talk.draft.insert(text) {
        talk.note("The message is too long for one turn.", true);
    }
}

fn on_key(talk: &mut Talk, places: &Places, key: KeyEvent) -> Deed {
    let control = key.modifiers.contains(KeyModifiers::CONTROL);
    let page = places.talk.height.saturating_sub(2).into();
    match key.code {
        KeyCode::Char('c') if control => stop_or_quit(talk),
        KeyCode::Char('d') if control && talk.draft.text().is_empty() => Deed::Quit,
        KeyCode::Char('o') if control => {
            fold_last(talk);
            Deed::Nothing
        }
        KeyCode::PageUp => scroll(talk, places, true, page),
        KeyCode::PageDown => scroll(talk, places, false, page),
        KeyCode::Tab => {
            talk.at_question = !talk.at_question && talk.asking.is_some();
            Deed::Nothing
        }
        _ if talk.at_question => at_question(talk, key),
        KeyCode::Esc if talk.phase == Phase::Running => stop(talk),
        _ => at_draft(talk, key, control),
    }
}

fn stop(talk: &mut Talk) -> Deed {
    talk.phase = Phase::Stopping;
    talk.asking = None;
    talk.at_question = false;
    Deed::Ask(Wish::Stop { tab: TAB })
}

/// The first press stops the turn; the second one leaves, confirmed or not.
fn stop_or_quit(talk: &mut Talk) -> Deed {
    if talk.phase == Phase::Running {
        stop(talk)
    } else {
        Deed::Quit
    }
}

fn at_question(talk: &mut Talk, key: KeyEvent) -> Deed {
    let Some(asking) = &mut talk.asking else {
        return Deed::Nothing;
    };
    let answers = asking.answers();
    let at = asking
        .chosen
        .and_then(|chosen| answers.iter().position(|answer| *answer == chosen));
    match key.code {
        KeyCode::Left => {
            let next = at.unwrap_or(0).saturating_sub(1);
            asking.chosen = Some(answers[next]);
        }
        KeyCode::Right => {
            let next = at.map_or(0, |at| at + 1).min(answers.len() - 1);
            asking.chosen = Some(answers[next]);
        }
        KeyCode::Up => asking.scroll = asking.scroll.saturating_sub(1),
        KeyCode::Down => asking.scroll += 1,
        // A held key repeats, and a repeat never answers.
        _ if key.kind != KeyEventKind::Press => {}
        KeyCode::Enter => {
            if let Some(chosen) = asking.chosen {
                return answered(talk, chosen);
            }
        }
        KeyCode::Char('n') => return answered(talk, Answer::No),
        KeyCode::Char('y') => return answered(talk, Answer::Once),
        KeyCode::Char('s') => return answered(talk, Answer::Session),
        KeyCode::Esc => talk.at_question = false,
        _ => {}
    }
    Deed::Nothing
}

fn answered(talk: &mut Talk, answer: Answer) -> Deed {
    match talk.answer(answer, Instant::now()) {
        Some((number, answer)) => Deed::Ask(Wish::Answer {
            tab: TAB,
            number,
            answer,
        }),
        None => Deed::Nothing,
    }
}

fn at_draft(talk: &mut Talk, key: KeyEvent, control: bool) -> Deed {
    let new_line = key
        .modifiers
        .intersects(KeyModifiers::ALT | KeyModifiers::SHIFT);
    match key.code {
        KeyCode::Enter if new_line => write(talk, "\n"),
        KeyCode::Enter if !talk.draft.text().trim().is_empty() => {
            let text = talk.draft.take();
            if let Some(text) = talk.say(text) {
                return Deed::Ask(Wish::Say { tab: TAB, text });
            }
        }
        KeyCode::Char('j') if control => write(talk, "\n"),
        KeyCode::Char(c) if !control => write(talk, c.encode_utf8(&mut [0; 4])),
        _ => edit(talk, key.code),
    }
    Deed::Nothing
}

fn edit(talk: &mut Talk, code: KeyCode) {
    match code {
        KeyCode::Backspace => talk.draft.delete_before(),
        KeyCode::Delete => talk.draft.delete_after(),
        KeyCode::Left => talk.draft.left(),
        KeyCode::Right => talk.draft.right(),
        KeyCode::Home => talk.draft.line_start(),
        KeyCode::End => talk.draft.line_end(),
        _ => {}
    }
}

fn scroll(talk: &mut Talk, places: &Places, up: bool, lines: usize) -> Deed {
    talk.above_end = if up {
        (talk.above_end + lines).min(places.most_above)
    } else {
        talk.above_end.saturating_sub(lines)
    };
    Deed::Nothing
}

fn on_mouse(talk: &mut Talk, places: &Places, mouse: MouseEvent) -> Deed {
    let at = ratatui::layout::Position::new(mouse.column, mouse.row);
    let over_question = places.question.contains(at);
    match mouse.kind {
        MouseEventKind::ScrollUp | MouseEventKind::ScrollDown => {
            let up = mouse.kind == MouseEventKind::ScrollUp;
            match &mut talk.asking {
                Some(asking) if over_question && up => {
                    asking.scroll = asking.scroll.saturating_sub(WHEEL);
                }
                Some(asking) if over_question => asking.scroll += WHEEL,
                _ => return scroll(talk, places, up, WHEEL),
            }
        }
        MouseEventKind::Down(MouseButton::Left) => {
            let button = places.answers.iter().find(|(area, _)| area.contains(at));
            if let Some((_, answer)) = button {
                return answered(talk, *answer);
            }
            talk.at_question = over_question && talk.asking.is_some();
            let fold = places.folds.iter().find(|(area, _)| area.contains(at));
            if let Some((_, entry)) = fold {
                turn_fold(talk.entries.get_mut(*entry));
            }
        }
        _ => {}
    }
    Deed::Nothing
}

fn turn_fold(entry: Option<&mut Entry>) {
    match entry {
        Some(Entry::Tool(tool)) => tool.open = !tool.open,
        Some(Entry::Thought { open, .. }) => *open = !*open,
        _ => {}
    }
}

fn fold_last(talk: &mut Talk) {
    let folds = |entry: &&mut Entry| match entry {
        Entry::Tool(tool) => tool.details.iter().any(|d| matches!(d, Detail::Text(_))),
        Entry::Thought { .. } => true,
        _ => false,
    };
    turn_fold(talk.entries.iter_mut().rev().find(folds));
}
