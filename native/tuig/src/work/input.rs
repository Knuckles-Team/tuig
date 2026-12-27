//! What keys, pastes and clicks do in the window.
use super::actions::of_key;
use super::paint::Places;
use super::picker::{Item, Kind, Picked, Picker, Value};
use super::talk::{Asking, Talk};
use super::window::{Deed, Over, Press, Window};
use crate::door::client::Wish;
use crate::folder::find;
use crate::folder::place::Place;
use crate::folder::question::Answer;
use crossterm::event::{
    Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use ratatui::layout::{Position, Rect};
use std::path::Path;
use std::time::Instant;

const WHEEL: usize = 3;
/// More files than this are not offered; the name can still be typed.
const MOST_FILES: usize = 20_000;

pub fn event(window: &mut Window, places: &Places, event: Event) -> Vec<Deed> {
    match event {
        Event::Key(key) if key.kind != KeyEventKind::Release => on_key(window, places, key),
        Event::Mouse(mouse) => on_mouse(window, places, mouse),
        Event::Paste(text) => pasted(window, &text),
        _ => Vec::new(),
    }
}

/// Pasted text is only ever text: of the list that is open, or of the message.
fn pasted(window: &mut Window, text: &str) -> Vec<Deed> {
    match &mut window.over {
        Some(Over::Pick(picker)) => picker.write(text),
        Some(_) => {}
        None => write(window.talk(), text),
    }
    Vec::new()
}

fn write(talk: &mut Talk, text: &str) {
    if !talk.draft.insert(text) {
        talk.note("The message is too long for one turn.", true);
    }
}

fn on_key(window: &mut Window, places: &Places, key: KeyEvent) -> Vec<Deed> {
    match &window.over {
        Some(Over::Pick(_)) => in_picker(window, key),
        Some(Over::Bypass) => in_bypass(window, key),
        Some(Over::Help) => closes(key).map_or_else(Vec::new, |press| window.press(press)),
        None => keys_of_window(window, places, key),
    }
}

/// Whether the key only moved what is seen: the text, or the place of the keys.
fn moved_view(window: &mut Window, places: &Places, code: KeyCode) -> bool {
    let page = places.talk.height.saturating_sub(2).into();
    let talk = window.talk();
    match code {
        KeyCode::PageUp => scroll(talk, places, true, page),
        KeyCode::PageDown => scroll(talk, places, false, page),
        KeyCode::Tab => talk.at_question = !talk.at_question && talk.asking.is_some(),
        _ => return false,
    }
    true
}

fn keys_of_window(window: &mut Window, places: &Places, key: KeyEvent) -> Vec<Deed> {
    if moved_view(window, places, key.code) {
        return Vec::new();
    }
    let empty = window.talk().draft.text().is_empty();
    match (key.modifiers, key.code) {
        (KeyModifiers::CONTROL, KeyCode::Char('c')) => stop_or_quit(window),
        (KeyModifiers::CONTROL, KeyCode::Char('d')) if empty => vec![Deed::Quit],
        (KeyModifiers::ALT, KeyCode::Char(c @ '1'..='9')) => {
            window.show_known(usize::from(c as u8 - b'1'));
            Vec::new()
        }
        _ => keys_of_talk(window, key),
    }
}

fn keys_of_talk(window: &mut Window, key: KeyEvent) -> Vec<Deed> {
    // A held key repeats, and a repeat starts nothing.
    if let Some(action) = of_key(key).filter(|_| key.kind == KeyEventKind::Press) {
        return window.act(action);
    }
    let talk = window.talk();
    if talk.at_question {
        return at_question(talk, key);
    }
    let takes = talk.elsewhere && talk.draft.text().is_empty();
    match key.code {
        KeyCode::Esc => window.stop().into_iter().collect(),
        KeyCode::Enter if takes => window.take_here(),
        _ => at_draft(window, key),
    }
}

/// The first press stops the turn; the second one leaves, confirmed or not.
fn stop_or_quit(window: &mut Window) -> Vec<Deed> {
    vec![window.stop().unwrap_or(Deed::Quit)]
}

fn in_picker(window: &mut Window, key: KeyEvent) -> Vec<Deed> {
    let Some(Over::Pick(picker)) = &mut window.over else {
        return Vec::new();
    };
    let picked = picker.key(key);
    picked_in(window, picked)
}

pub(super) fn picked_in(window: &mut Window, picked: Picked) -> Vec<Deed> {
    match picked {
        Picked::Nothing => {}
        Picked::Delete(session) => return vec![Deed::Ask(Wish::Delete { session })],
        Picked::Close => {
            if let Some(Over::Pick(Picker {
                mark: Some(mark),
                typed,
                ..
            })) = window.over.take()
            {
                // The sign was meant as text.
                write(window.talk(), &format!("{mark}{typed}"));
            }
        }
        Picked::Take(value) => {
            window.over = None;
            return taken(window, value);
        }
    }
    Vec::new()
}

fn taken(window: &mut Window, value: Value) -> Vec<Deed> {
    match value {
        Value::Act(action) => window.act(action),
        Value::Session(listed) => window.load(&listed, false),
        Value::Model(model) => {
            let next = window.talk().choose(model);
            window.sent(window.at, next)
        }
        Value::File(name) => {
            // It is a word of the message. The agent reads the file when it needs it.
            write(window.talk(), &format!("@{name} "));
            Vec::new()
        }
        Value::Folder(folder) => vec![window.open(&folder)],
    }
}

/// The keys that close a panel.
fn closes(key: KeyEvent) -> Option<Press> {
    let letter = key.modifiers == KeyModifiers::CONTROL && key.code == KeyCode::Char('c');
    let closes = letter || matches!(key.code, KeyCode::Esc | KeyCode::Char('q'));
    closes.then_some(Press::CloseOver)
}

fn in_bypass(window: &mut Window, key: KeyEvent) -> Vec<Deed> {
    let press = closes(key).or_else(|| bypass_press(window, key));
    press.map_or_else(Vec::new, |press| window.press(press))
}

/// Only a letter for exactly this accepts the mode; Enter does nothing here.
fn bypass_press(window: &Window, key: KeyEvent) -> Option<Press> {
    let KeyCode::Char(letter) = key.code else {
        return None;
    };
    let on = window.mode.told.as_ref().is_some_and(|told| told.on);
    match letter {
        _ if key.kind != KeyEventKind::Press => None,
        'a' => window.can_accept().then_some(Press::Accept(true)),
        'n' => window.mode.accepted.then_some(Press::Accept(false)),
        'x' => on.then_some(Press::Off),
        'o' => window.bypass_page().map(Press::Page),
        'r' => Some(Press::Look),
        _ => None,
    }
}

fn at_question(talk: &mut Talk, key: KeyEvent) -> Vec<Deed> {
    let Some(asking) = &mut talk.asking else {
        return Vec::new();
    };
    match key.code {
        KeyCode::Left => choose(asking, false),
        KeyCode::Right => choose(asking, true),
        KeyCode::Up => asking.scroll = asking.scroll.saturating_sub(1),
        KeyCode::Down => asking.scroll += 1,
        KeyCode::Esc => talk.at_question = false,
        // A held key repeats, and a repeat never answers.
        code if key.kind == KeyEventKind::Press => {
            let answer = answer_of(code, asking.chosen);
            return answer.map_or_else(Vec::new, |answer| answered(talk, answer));
        }
        _ => {}
    }
    Vec::new()
}

/// The first choice that an arrow reaches is No.
fn choose(asking: &mut Asking, forward: bool) {
    let answers = asking.answers();
    let is_chosen = |answer: &Answer| Some(*answer) == asking.chosen;
    let at = answers.iter().position(is_chosen);
    let next = match at {
        Some(at) if forward => (at + 1).min(answers.len() - 1),
        Some(at) => at.saturating_sub(1),
        None => 0,
    };
    asking.chosen = Some(answers[next]);
}

fn answer_of(code: KeyCode, chosen: Option<Answer>) -> Option<Answer> {
    match code {
        KeyCode::Enter => chosen,
        KeyCode::Char('n') => Some(Answer::No),
        KeyCode::Char('y') => Some(Answer::Once),
        KeyCode::Char('s') => Some(Answer::Session),
        _ => None,
    }
}

pub(super) fn answered(talk: &mut Talk, answer: Answer) -> Vec<Deed> {
    let tab = talk.tab;
    let answered = talk.answer(answer, Instant::now());
    let wish = |(number, answer)| Wish::Answer {
        tab,
        number,
        answer,
    };
    answered.map(wish).map(Deed::Ask).into_iter().collect()
}

fn at_draft(window: &mut Window, key: KeyEvent) -> Vec<Deed> {
    let control = key.modifiers.contains(KeyModifiers::CONTROL);
    let new_line = KeyModifiers::ALT | KeyModifiers::SHIFT;
    match key.code {
        KeyCode::Enter if key.modifiers.intersects(new_line) => write(window.talk(), "\n"),
        KeyCode::Enter => return say(window),
        KeyCode::Char('j') if control => write(window.talk(), "\n"),
        KeyCode::Char(c) if !control => typed(window, c),
        code => edit(window.talk(), code),
    }
    Vec::new()
}

fn say(window: &mut Window) -> Vec<Deed> {
    let (at, talk) = (window.at, window.talk());
    if talk.draft.text().trim().is_empty() {
        return Vec::new();
    }
    let text = talk.draft.take();
    let text = talk.say(text);
    window.sent(at, text)
}

/// A letter of the message, or the sign that opens a list.
fn typed(window: &mut Window, letter: char) {
    let talk = window.talk();
    let mut picker = match letter {
        '/' if talk.draft.text().is_empty() => Picker::actions(),
        '@' if talk.draft.at_word_start() => files(&talk.folder),
        _ => return write(talk, letter.encode_utf8(&mut [0; 4])),
    };
    picker.mark = Some(letter);
    window.over = Some(Over::Pick(picker));
}

pub(super) fn files(folder: &str) -> Picker {
    let names = Place::new(Path::new(folder)).map(|place| find::files(&place));
    let names = names.unwrap_or_default().into_iter().take(MOST_FILES);
    let item = |name: String| Item {
        name: super::diff::visible(&name),
        about: String::new(),
        value: Value::File(name),
    };
    Picker::new(Kind::Files, names.map(item).collect())
}

fn edit(talk: &mut Talk, code: KeyCode) {
    match code {
        KeyCode::Backspace => talk.draft.delete_before(),
        KeyCode::Delete => talk.draft.delete_after(),
        KeyCode::Left => talk.draft.left(),
        KeyCode::Right => talk.draft.right(),
        KeyCode::Home => talk.draft.line_start(),
        KeyCode::End => to_end(talk),
        KeyCode::Up | KeyCode::Down => up_or_down(talk, code == KeyCode::Up),
        _ => {}
    }
}

fn to_end(talk: &mut Talk) {
    if talk.draft.text().is_empty() {
        talk.above_end = 0;
    }
    talk.draft.line_end();
}

/// Between the lines of the message, and past them to the earlier messages.
fn up_or_down(talk: &mut Talk, up: bool) {
    let moved = if up {
        talk.draft.up()
    } else {
        talk.draft.down()
    };
    if !moved {
        talk.recall(up);
    }
}

fn scroll(talk: &mut Talk, places: &Places, up: bool, lines: usize) {
    talk.above_end = if up {
        (talk.above_end + lines).min(places.most_above)
    } else {
        talk.above_end.saturating_sub(lines)
    };
}

fn on_mouse(window: &mut Window, places: &Places, mouse: MouseEvent) -> Vec<Deed> {
    let at = Position::new(mouse.column, mouse.row);
    match mouse.kind {
        MouseEventKind::ScrollUp => wheel(window, places, places.question.contains(at), true),
        MouseEventKind::ScrollDown => wheel(window, places, places.question.contains(at), false),
        MouseEventKind::Down(MouseButton::Left) => return click(window, places, at),
        _ => {}
    }
    Vec::new()
}

fn wheel(window: &mut Window, places: &Places, over_question: bool, up: bool) {
    if let Some(over) = &mut window.over {
        if let Over::Pick(picker) = over {
            let code = if up { KeyCode::Up } else { KeyCode::Down };
            picker.key(KeyEvent::new(code, KeyModifiers::NONE));
        }
        return;
    }
    let talk = window.talk();
    match &mut talk.asking {
        Some(asking) if over_question && up => {
            asking.scroll = asking.scroll.saturating_sub(WHEEL);
        }
        Some(asking) if over_question => asking.scroll += WHEEL,
        _ => scroll(talk, places, up, WHEEL),
    }
}

/// What stands at a place of the screen.
fn hit<T: Clone>(places: &[(Rect, T)], at: Position) -> Option<T> {
    let found = places.iter().find(|(area, _)| area.contains(at));
    found.map(|(_, what)| what.clone())
}

fn click(window: &mut Window, places: &Places, at: Position) -> Vec<Deed> {
    // What stands on top is asked first, and nothing below a list is reached.
    if let Some(press) = hit(&places.over, at) {
        return window.press(press);
    }
    if window.over.is_some() {
        return click_over(window, places, at);
    }
    if let Some(answer) = hit(&places.answers, at) {
        return answered(window.talk(), answer);
    }
    if let Some(press) = hit(&places.buttons, at) {
        return window.press(press);
    }
    if let Some(tab) = hit(&places.tabs, at) {
        window.show(tab);
        return Vec::new();
    }
    let talk = window.talk();
    talk.at_question = places.question.contains(at) && talk.asking.is_some();
    if let Some(entry) = hit(&places.folds, at) {
        talk.turn_fold(entry);
    }
    Vec::new()
}

fn click_over(window: &mut Window, places: &Places, at: Position) -> Vec<Deed> {
    if let (Some(Over::Pick(picker)), Some(row)) = (&window.over, hit(&places.picks, at)) {
        let picked = picker.take(row);
        return picked_in(window, picked);
    }
    if !places.panel.contains(at) {
        window.over = None;
    }
    Vec::new()
}
