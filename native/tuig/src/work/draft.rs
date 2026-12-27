//! The message that a person is writing.

pub const MAX_BYTES: usize = 256 * 1024;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Draft {
    text: String,
    cursor: usize,
}

impl Draft {
    pub fn text(&self) -> &str {
        &self.text
    }

    /// The text before the cursor.
    pub fn before(&self) -> &str {
        &self.text[..self.cursor]
    }

    /// Put text at the cursor; `false` when it does not fit.
    pub fn insert(&mut self, text: &str) -> bool {
        let text = text.replace("\r\n", "\n").replace('\r', "\n");
        let text = crate::task_output::terminal_text(&text);
        if self.text.len() + text.len() > MAX_BYTES {
            return false;
        }
        self.text.insert_str(self.cursor, &text);
        self.cursor += text.len();
        true
    }

    pub fn delete_before(&mut self) {
        let start = self.left_of();
        self.text.replace_range(start..self.cursor, "");
        self.cursor = start;
    }

    pub fn delete_after(&mut self) {
        let end = self.right_of();
        self.text.replace_range(self.cursor..end, "");
    }

    pub fn left(&mut self) {
        self.cursor = self.left_of();
    }

    pub fn right(&mut self) {
        self.cursor = self.right_of();
    }

    pub fn line_start(&mut self) {
        self.cursor = self.before().rfind('\n').map_or(0, |at| at + 1);
    }

    pub fn line_end(&mut self) {
        let rest = &self.text[self.cursor..];
        self.cursor += rest.find('\n').unwrap_or(rest.len());
    }

    /// Whether a new word can start at the cursor.
    pub fn at_word_start(&self) -> bool {
        self.before()
            .chars()
            .next_back()
            .is_none_or(char::is_whitespace)
    }

    /// Go to the line above; false when there is none.
    pub fn up(&mut self) -> bool {
        let line = self.before().rfind('\n');
        let Some(end) = line else { return false };
        let column = self.text[end + 1..self.cursor].chars().count();
        let start = self.text[..end].rfind('\n').map_or(0, |at| at + 1);
        self.cursor = start + bytes_of(&self.text[start..end], column);
        true
    }

    /// Go to the line below; false when there is none.
    pub fn down(&mut self) -> bool {
        let Some(end) = self.text[self.cursor..].find('\n') else {
            return false;
        };
        let start = self.before().rfind('\n').map_or(0, |at| at + 1);
        let column = self.text[start..self.cursor].chars().count();
        let next = self.cursor + end + 1;
        let line = self.text[next..].split('\n').next().unwrap_or_default();
        self.cursor = next + bytes_of(line, column);
        true
    }

    /// Put other text in place of all of it.
    pub fn replace(&mut self, text: &str) {
        self.take();
        self.insert(text);
    }

    /// The whole text; the draft is empty afterwards.
    pub fn take(&mut self) -> String {
        self.cursor = 0;
        std::mem::take(&mut self.text)
    }

    fn left_of(&self) -> usize {
        self.before()
            .char_indices()
            .next_back()
            .map_or(0, |(at, _)| at)
    }

    fn right_of(&self) -> usize {
        let next = self.text[self.cursor..].chars().next();
        self.cursor + next.map_or(0, char::len_utf8)
    }
}

/// How many bytes the first `count` characters of a line have.
fn bytes_of(line: &str, count: usize) -> usize {
    line.char_indices()
        .nth(count)
        .map_or(line.len(), |(at, _)| at)
}
