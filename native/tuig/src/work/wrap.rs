//! Styled text in rows of a width, broken between words.
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use unicode_width::UnicodeWidthChar;

/// One character with its style, as the place of the style in a list.
struct Cell {
    c: char,
    width: usize,
    style: usize,
}

pub fn width_of(text: &str) -> usize {
    text.chars().map(|c| c.width().unwrap_or(0)).sum()
}

// contract: TUIG-RUNTIME-R033.1
/// The rows of `spans`, none wider than `width`.
pub fn rows(spans: &[Span<'static>], width: usize) -> Vec<Vec<Span<'static>>> {
    let width = width.max(2);
    let styles: Vec<Style> = spans.iter().map(|span| span.style).collect();
    let cells = spans.iter().enumerate().flat_map(|(style, span)| {
        let all = span.content.chars();
        all.map(move |c| Cell {
            c,
            width: c.width().unwrap_or(0),
            style,
        })
    });
    let cells: Vec<Cell> = cells.collect();
    let mut rows = Vec::new();
    let (mut start, mut used, mut space) = (0, 0, None);
    let mut at = 0;
    while at < cells.len() {
        let cell = &cells[at];
        if cell.c == '\n' {
            rows.push(row(&cells[start..at], &styles));
            (start, used, space) = (at + 1, 0, None);
        } else if used + cell.width > width && cell.c != ' ' {
            // Go back to the last space, or cut a word that is longer than the row.
            let end = space.filter(|space| *space > start).unwrap_or(at);
            rows.push(row(&cells[start..end], &styles));
            start = if cells[end].c == ' ' { end + 1 } else { end };
            used = cells[start..at].iter().map(|cell| cell.width).sum();
            space = None;
            continue;
        } else {
            if cell.c == ' ' {
                space = Some(at);
            }
            used += cell.width;
        }
        at += 1;
    }
    rows.push(row(&cells[start.min(cells.len())..], &styles));
    rows
}

fn row(cells: &[Cell], styles: &[Style]) -> Vec<Span<'static>> {
    cells
        .chunk_by(|a, b| a.style == b.style)
        .map(|same| {
            let text = same.iter().map(|cell| cell.c).collect::<String>();
            Span::styled(text, styles[same[0].style])
        })
        .collect()
}

/// Put the rows of `spans` below each other: `first` stands before the first one, `rest`
/// before each of the others.
pub fn put(
    lines: &mut Vec<Line<'static>>,
    spans: &[Span<'static>],
    (first, rest): (&[Span<'static>], &[Span<'static>]),
    width: usize,
) {
    let before = |spans: &[Span]| {
        spans
            .iter()
            .map(|span| width_of(&span.content))
            .sum::<usize>()
    };
    let room = width.saturating_sub(before(first).max(before(rest)));
    for (at, row) in rows(spans, room).into_iter().enumerate() {
        let start = if at == 0 { first } else { rest };
        lines.push(Line::from([start.to_vec(), row].concat()));
    }
}

/// `line` on its own ground up to `width`.
pub fn filled(mut line: Line<'static>, width: usize, style: Style) -> Line<'static> {
    let used = line.width();
    if used < width {
        line.spans
            .push(Span::styled(" ".repeat(width - used), style));
    }
    line
}
