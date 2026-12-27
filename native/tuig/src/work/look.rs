//! The roles that text can have on the screen. No other file names a colour.
use crate::theme_tokens as canopy;
use ratatui::style::{Color, Modifier, Style};

/// Every palette by its name; the first one is the default.
pub const THEMES: [&str; 6] = [
    "canopy",
    "canopy-light",
    "tokyo-night",
    "nord",
    "gruvbox",
    "textual-light",
];

/// How many colours the terminal shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Colours {
    /// Weight, marks and words alone.
    None,
    /// The fixed cube of 256 colours.
    Few,
    #[default]
    All,
}

struct Palette {
    text: u32,
    ground: u32,
    panel: u32,
    raised: u32,
    line: u32,
    muted: u32,
    person: u32,
    agent: u32,
    thought: u32,
    tool: u32,
    heading: u32,
    good: u32,
    warning: u32,
    bad: u32,
    added: u32,
    removed: u32,
}

const CANOPY: Palette = Palette {
    text: canopy::CANOPY_FOREGROUND,
    ground: canopy::CANOPY_BACKGROUND,
    panel: canopy::CANOPY_PANEL,
    raised: canopy::CANOPY_RAISED,
    line: canopy::CANOPY_LINE,
    muted: canopy::CANOPY_MUTED,
    person: canopy::CANOPY_PERSON,
    agent: canopy::CANOPY_AGENT,
    thought: canopy::CANOPY_THOUGHT,
    tool: canopy::CANOPY_TOOL,
    heading: canopy::CANOPY_BORDER,
    good: canopy::CANOPY_GOOD,
    warning: canopy::CANOPY_WARNING,
    bad: canopy::CANOPY_BAD,
    added: canopy::CANOPY_ADDED,
    removed: canopy::CANOPY_REMOVED,
};

const CANOPY_LIGHT: Palette = Palette {
    text: canopy::CANOPY_LIGHT_FOREGROUND,
    ground: canopy::CANOPY_LIGHT_BACKGROUND,
    panel: canopy::CANOPY_LIGHT_PANEL,
    raised: canopy::CANOPY_LIGHT_RAISED,
    line: canopy::CANOPY_LIGHT_LINE,
    muted: canopy::CANOPY_LIGHT_MUTED,
    person: canopy::CANOPY_LIGHT_PERSON,
    agent: canopy::CANOPY_LIGHT_AGENT,
    thought: canopy::CANOPY_LIGHT_THOUGHT,
    tool: canopy::CANOPY_LIGHT_TOOL,
    heading: canopy::CANOPY_LIGHT_BORDER,
    good: canopy::CANOPY_LIGHT_GOOD,
    warning: canopy::CANOPY_LIGHT_WARNING,
    bad: canopy::CANOPY_LIGHT_BAD,
    added: canopy::CANOPY_LIGHT_ADDED,
    removed: canopy::CANOPY_LIGHT_REMOVED,
};

const TOKYO_NIGHT: Palette = Palette {
    text: 0xa9b1d6,
    ground: 0x1a1b26,
    panel: 0x24283b,
    raised: 0x2a2f45,
    line: 0x414868,
    muted: 0x939cc4,
    person: 0x7dcfff,
    agent: 0x73daca,
    thought: 0xbb9af7,
    tool: 0x7aa2f7,
    heading: 0xbb9af7,
    good: 0x9ece6a,
    warning: 0xe0af68,
    bad: 0xf7768e,
    added: 0x20303b,
    removed: 0x37222c,
};

const NORD: Palette = Palette {
    text: 0xd8dee9,
    ground: 0x2e3440,
    panel: 0x3b4252,
    raised: 0x3b4252,
    line: 0x4c566a,
    muted: 0xb4bdcf,
    person: 0x88c0d0,
    agent: 0x8fbcbb,
    thought: 0xc9a5c3,
    tool: 0x9ab8d6,
    heading: 0xa3be8c,
    good: 0xa3be8c,
    warning: 0xebcb8b,
    bad: 0xe5a3a9,
    added: 0x36453f,
    removed: 0x4a363d,
};

const GRUVBOX: Palette = Palette {
    text: 0xfbf1c7,
    ground: 0x282828,
    panel: 0x3c3836,
    raised: 0x3c3836,
    line: 0x504945,
    muted: 0xbdae93,
    person: 0x94b3a6,
    agent: 0xb8bb26,
    thought: 0xe09cb0,
    tool: 0x8ec07c,
    heading: 0xfabd2f,
    good: 0xb8bb26,
    warning: 0xfabd2f,
    bad: 0xff8a78,
    added: 0x32361a,
    removed: 0x4c2523,
};

const TEXTUAL_LIGHT: Palette = Palette {
    text: 0x1f1f1f,
    ground: 0xe0e0e0,
    panel: 0xf0f0f0,
    raised: 0xfafafa,
    line: 0xb0b0b0,
    muted: 0x4a4a4a,
    person: 0x005070,
    agent: 0x1f5c2e,
    thought: 0x6a2c91,
    tool: 0x234f9c,
    heading: 0x6a2c91,
    good: 0x1f5c2e,
    warning: 0x6b4700,
    bad: 0x9b1c1c,
    added: 0xcfe8d3,
    removed: 0xf2d5d5,
};

fn palette(theme: &str) -> &'static Palette {
    match theme {
        "canopy-light" => &CANOPY_LIGHT,
        "tokyo-night" => &TOKYO_NIGHT,
        "nord" => &NORD,
        "gruvbox" => &GRUVBOX,
        "textual-light" => &TEXTUAL_LIGHT,
        _ => &CANOPY,
    }
}

/// The nearest colour of the fixed cube, for a terminal that has no others.
fn nearest(colour: u32) -> Color {
    let part = |shift: u32| ((colour >> shift) & 0xff) as u8;
    let step = |value: u8| match value {
        0..48 => 0,
        48..115 => 1,
        _ => (value - 35) / 40,
    };
    let (red, green, blue) = (part(16), part(8), part(0));
    let spread = red.max(green).max(blue) - red.min(green).min(blue);
    if spread < 24 && (8..=238).contains(&green) {
        return Color::Indexed(232 + ((u16::from(green) - 8) / 10).min(23) as u8);
    }
    Color::Indexed(16 + 36 * step(red) + 6 * step(green) + step(blue))
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Look {
    pub text: Style,
    pub muted: Style,
    /// Quiet lines between the parts.
    pub line: Style,
    pub person: Style,
    pub agent: Style,
    pub thought: Style,
    pub tool: Style,
    pub heading: Style,
    /// Code in a sentence, and the ground of a block of code.
    pub code: Style,
    pub panel: Style,
    pub raised: Style,
    pub link: Style,
    pub good: Style,
    pub bad: Style,
    pub asks: Style,
    pub added: Style,
    pub removed: Style,
    pub chosen: Style,
    /// What must be seen the whole time while it is on.
    pub alarm: Style,
    pub word: Style,
    pub string: Style,
    pub number: Style,
}

impl Look {
    // contract: TUIG-RUNTIME-R036.1
    pub fn new(theme: &str, colours: Colours) -> Self {
        let set = palette(theme);
        let paint = |colour: u32| match colours {
            Colours::None => Color::Reset,
            Colours::Few => nearest(colour),
            Colours::All => Color::from_u32(colour),
        };
        let base = Style::new().fg(paint(set.text)).bg(paint(set.ground));
        let role = |colour: u32, weight: Modifier| base.fg(paint(colour)).add_modifier(weight);
        let on = |ground: u32, style: Style| style.bg(paint(ground));
        let (plain, bold) = (Modifier::empty(), Modifier::BOLD);
        Self {
            text: base,
            muted: role(set.muted, plain),
            line: role(set.line, plain),
            person: role(set.person, bold),
            agent: role(set.agent, bold),
            thought: role(set.thought, Modifier::ITALIC),
            tool: role(set.tool, plain),
            heading: role(set.heading, bold),
            code: on(set.panel, role(set.warning, plain)),
            panel: on(set.panel, base),
            raised: on(set.raised, base),
            link: role(set.tool, Modifier::UNDERLINED),
            good: role(set.good, plain),
            bad: role(set.bad, bold),
            asks: role(set.warning, bold),
            added: on(set.added, base),
            removed: on(set.removed, base),
            chosen: base.add_modifier(Modifier::REVERSED | bold),
            alarm: role(set.bad, Modifier::REVERSED | bold),
            word: on(set.panel, role(set.person, bold)),
            string: on(set.panel, role(set.good, plain)),
            number: on(set.panel, role(set.thought, plain)),
        }
    }
}
