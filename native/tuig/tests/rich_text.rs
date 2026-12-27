//! TUIG-RUNTIME-R033: the text of the model is rich text, and stays text.
#![cfg(unix)]
use ratatui::style::Modifier;
use ratatui::text::Line;
use tuig_native::task_output::terminal_text;
use tuig_native::work::look::{Colours, Look};
use tuig_native::work::rich::lines;

const TEXT: &str = "# Plan

Some **bold**, *leaning* and `code` words with a [guide](https://docs.example/a).

1. first
2. second
   - deeper
- [x] done
- [ ] open

> said by somebody

```rust
fn main() { let x = \"text\"; } // why
```

| Name | Count |
|------|-------|
| tea | 2 |
| a longer name | 10 |

![a cat](https://pictures.example/cat.png)

---
the end";

fn look() -> Look {
    Look::new("canopy", Colours::All)
}

fn plain(lines: &[Line]) -> String {
    let rows = lines
        .iter()
        .map(|line| line.to_string().trim_end().to_owned());
    rows.collect::<Vec<_>>().join("\n")
}

/// The style of the first piece that holds `words`.
fn style_of(lines: &[Line], words: &str) -> ratatui::style::Style {
    let mut spans = lines.iter().flat_map(|line| &line.spans);
    let found = spans.find(|span| span.content.contains(words));
    found.unwrap_or_else(|| panic!("{words}")).style
}

// spec: TUIG-RUNTIME-R033.1
#[test]
fn every_kind_of_text_is_drawn_as_what_it_is() {
    let (look, all) = (look(), lines(TEXT, 60, &look()));
    let text = plain(&all);
    for words in [
        "Plan\n\nSome bold, leaning and code words",
        "guide\n(https://docs.example/a)",
        "1. first\n2. second\n   \u{25e6} deeper",
        "\u{2022} [x] done\n\u{2022} [ ] open",
        "\u{2502} said by somebody",
        " rust\n fn main() { let x = \"text\"; } // why",
        "Name          \u{2502} Count",
        "a longer name \u{2502} 10",
        "[picture: a cat] (https://pictures.example/cat.png)",
        "\u{2500}\u{2500}\u{2500}",
    ] {
        assert!(text.contains(words), "{words}\n--\n{text}");
    }
    let has = |words: &str, weight| style_of(&all, words).add_modifier.contains(weight);
    assert!(has("Plan", Modifier::BOLD | Modifier::UNDERLINED));
    assert!(has("bold", Modifier::BOLD) && has("leaning", Modifier::ITALIC));
    assert!(has("guide", Modifier::UNDERLINED) && has("said", Modifier::ITALIC));
    assert_eq!(style_of(&all, "code"), look.code);
    // The parts of code have colours of their own on the ground of the block.
    let of = |words: &str| style_of(&all, words);
    assert_eq!((of("fn"), of("\"text\"")), (look.word, look.string));
    assert_ne!(of("// why").fg, of("fn").fg);
    assert_eq!(of("// why").bg, look.panel.bg);
}

// spec: TUIG-RUNTIME-R033.1
#[test]
fn text_of_the_model_never_controls_the_terminal() {
    let evil = "a\u{1b}]52;c;ZXZpbA==\u{7}b \u{202e}c\n\n```\n\u{1b}[2J\u{9b}31m\n```\n\n[ok](https://evil.example/\u{1b}[8m) <b onclick=x>raw</b>";
    let text = plain(&lines(&terminal_text(evil), 80, &look()));
    assert!(
        !text.chars().any(|c| c.is_control() && c != '\n'),
        "{text:?}"
    );
    assert!(!text.contains('\u{202e}'));
    assert!(text.contains("<b onclick=x>raw</b>"), "{text}");
    assert!(
        text.contains("https://evil.example/"),
        "the target is shown: {text}"
    );
}

// spec: TUIG-RUNTIME-R033.1
#[test]
fn text_in_pieces_ends_as_the_whole_text() {
    let whole = lines(TEXT, 40, &look());
    let mut held = String::new();
    for c in TEXT.chars() {
        held.push(c);
        // No piece of it breaks the screen on the way.
        for line in lines(&held, 40, &look()) {
            assert!(line.width() <= 40, "{line}");
        }
    }
    assert_eq!(lines(&held, 40, &look()), whole);
}

// spec: TUIG-RUNTIME-R033.1
#[test]
fn no_text_is_wider_than_the_screen_or_gets_lost() {
    let deep = format!("{}text at the end", "> ".repeat(60));
    let word = "x".repeat(500);
    let table = format!(
        "|{}\n|{}\n|{}\n",
        "a|".repeat(40),
        "-|".repeat(40),
        "b|".repeat(40)
    );
    for text in [
        TEXT,
        &deep,
        &word,
        &table,
        "",
        "```",
        "|a|",
        "* * *",
        "\u{754c}\u{754c}\u{754c}",
    ] {
        for width in [8, 20, 60] {
            let all = lines(text, width, &look());
            let most = all.iter().map(Line::width).max().unwrap_or(0);
            assert!(most <= width, "{width} {most}: {}", plain(&all));
        }
    }
    let shown = plain(&lines(&word, 20, &look()));
    assert_eq!(shown.matches('x').count(), 500);
    assert!(plain(&lines(&deep, 40, &look())).contains("at the end"));
}
