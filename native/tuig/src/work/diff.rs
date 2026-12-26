//! A change as lines with their numbers, three lines of the surroundings with each part.
use similar::{ChangeTag, TextDiff};

const AROUND: usize = 3;
/// A text above this size is compared only for a short time; the result stays correct.
const COMPARE: std::time::Duration = std::time::Duration::from_millis(200);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Same,
    Added,
    Removed,
    /// Lines between two parts are left out.
    Gap,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiffLine {
    pub mark: Mark,
    pub number: Option<usize>,
    pub text: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Change {
    pub lines: Vec<DiffLine>,
    pub added: usize,
    pub removed: usize,
}

impl Change {
    pub fn between(old: &str, new: &str) -> Self {
        let diff = TextDiff::configure().timeout(COMPARE).diff_lines(old, new);
        let mut change = Self::default();
        for (at, group) in diff.grouped_ops(AROUND).iter().enumerate() {
            if at > 0 {
                change.push(Mark::Gap, None, "");
            }
            for piece in group.iter().flat_map(|op| diff.iter_changes(op)) {
                let (mark, index) = match piece.tag() {
                    ChangeTag::Equal => (Mark::Same, piece.new_index()),
                    ChangeTag::Insert => (Mark::Added, piece.new_index()),
                    ChangeTag::Delete => (Mark::Removed, piece.old_index()),
                };
                change.push(mark, index.map(|n| n + 1), piece.value());
                if piece.missing_newline() {
                    change.push(Mark::Gap, None, "no line end at the end of the file");
                }
            }
        }
        change
    }

    fn push(&mut self, mark: Mark, number: Option<usize>, text: &str) {
        self.added += usize::from(mark == Mark::Added);
        self.removed += usize::from(mark == Mark::Removed);
        self.lines.push(DiffLine {
            mark,
            number,
            text: visible(text.strip_suffix('\n').unwrap_or(text)),
        });
    }
}

/// Text in which nothing is hidden: a control or direction character is shown as its code.
///
/// A person decides by this text, so it must not leave anything out.
pub fn visible(text: &str) -> String {
    let mut shown = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\t' => shown.push_str("    "),
            '\n' => shown.push('\n'),
            c if hidden(c) => shown.push_str(&format!("<U+{:04X}>", u32::from(c))),
            c => shown.push(c),
        }
    }
    shown
}

fn hidden(c: char) -> bool {
    c.is_control()
        || matches!(c, '\u{ad}' | '\u{61c}' | '\u{feff}' | '\u{200b}'..='\u{200f}'
            | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{e0000}'..='\u{e007f}')
}
