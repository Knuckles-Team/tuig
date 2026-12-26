//! The roles that text can have on the screen. No other file names a colour.
use ratatui::style::{Color, Modifier, Style};

#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub text: Style,
    pub muted: Style,
    pub person: Style,
    pub agent: Style,
    pub thought: Style,
    pub tool: Style,
    pub good: Style,
    pub bad: Style,
    pub asks: Style,
    pub added: Style,
    pub removed: Style,
    pub chosen: Style,
}

impl Look {
    /// The colours of the terminal itself, or weight alone without colour.
    pub fn new(base: Style, colour: bool) -> Self {
        let role = |colour_of: Color, weight: Modifier| {
            let style = base.add_modifier(weight);
            if colour { style.fg(colour_of) } else { style }
        };
        Self {
            text: base,
            muted: role(Color::DarkGray, Modifier::DIM),
            person: role(Color::Cyan, Modifier::BOLD),
            agent: role(Color::Green, Modifier::BOLD),
            thought: role(Color::Magenta, Modifier::ITALIC),
            tool: role(Color::Blue, Modifier::empty()),
            good: role(Color::Green, Modifier::empty()),
            bad: role(Color::Red, Modifier::BOLD),
            asks: role(Color::Yellow, Modifier::BOLD),
            added: role(Color::Green, Modifier::empty()),
            removed: role(Color::Red, Modifier::empty()),
            chosen: base.add_modifier(Modifier::REVERSED | Modifier::BOLD),
        }
    }
}
