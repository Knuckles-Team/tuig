//! The colours that the person chose for the window.
use tuig_native::work::look::{Colours, Look, THEMES};

pub struct ThemeSelection {
    index: usize,
    colours: Colours,
}

impl ThemeSelection {
    pub fn new(theme: &str, no_color: &str, terminal: &str) -> Self {
        let colours = match terminal {
            _ if !no_color.is_empty() => Colours::None,
            "truecolor" | "24bit" => Colours::All,
            _ => Colours::Few,
        };
        Self {
            index: THEMES.iter().position(|name| *name == theme).unwrap_or(0),
            colours,
        }
    }

    pub fn look(&self) -> Look {
        Look::new(THEMES[self.index], self.colours)
    }

    /// Go to the next colours, and say their name.
    pub fn next(&mut self) -> &'static str {
        self.index = (self.index + 1) % THEMES.len();
        THEMES[self.index]
    }
}
