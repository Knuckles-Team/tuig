//! The text of the model as rich text: headings, lists, tables, code and links.
//!
//! The text comes from outside. It can colour nothing but its own words: a link shows where it
//! leads, a picture is named and never fetched, and markup of a page stands as it was written.
use super::code;
use super::diff::visible;
use super::look::Look;
use super::wrap::{filled, put, rows, width_of};
use pulldown_cmark::{CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};

/// Deeper quotes and lists stand at this depth.
const DEEPEST: usize = 8;

type Spans = Vec<Span<'static>>;

/// What stands before the lines of a list item or of a quote.
struct Inset {
    first: Option<Span<'static>>,
    rest: Span<'static>,
}

#[derive(Default)]
struct Table {
    rows: Vec<Vec<Spans>>,
    cell: Spans,
}

struct Writer<'a> {
    look: &'a Look,
    width: usize,
    lines: Vec<Line<'static>>,
    spans: Spans,
    styles: Vec<Style>,
    insets: Vec<Inset>,
    /// The next number of each open list; `None` where it has points.
    lists: Vec<Option<u64>>,
    code: Option<(String, String)>,
    table: Option<Table>,
    /// Where the open link or picture leads, and where its words start.
    links: Vec<(String, usize)>,
    /// Nothing was written since a list item began, so no empty line belongs here.
    fresh: bool,
}

/// `text` in rows of `width` cells.
pub fn lines(text: &str, width: usize, look: &Look) -> Vec<Line<'static>> {
    let mut writer = Writer {
        look,
        width: width.max(8),
        lines: Vec::new(),
        spans: Vec::new(),
        styles: vec![look.text],
        insets: Vec::new(),
        lists: Vec::new(),
        code: None,
        table: None,
        links: Vec::new(),
        fresh: true,
    };
    let known = Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS;
    for event in Parser::new_ext(text, known) {
        writer.event(event);
    }
    writer.flush();
    writer.lines
}

impl Writer<'_> {
    fn style(&self) -> Style {
        self.styles.last().copied().unwrap_or(self.look.text)
    }

    fn event(&mut self, event: Event) {
        match event {
            Event::Start(tag) => self.start(tag),
            Event::End(tag) => self.end(tag),
            Event::Text(text) | Event::Html(text) | Event::InlineHtml(text) => self.text(&text),
            Event::Code(text) => self.span(visible(&text), self.look.code),
            Event::SoftBreak => self.span(" ".to_owned(), self.style()),
            Event::HardBreak => self.span("\n".to_owned(), self.style()),
            Event::Rule => {
                self.gap();
                let line = Span::styled("\u{2500}".repeat(self.room()), self.look.line);
                self.spans.push(line);
                self.flush();
            }
            Event::TaskListMarker(done) => {
                let mark = if done { "[x] " } else { "[ ] " };
                self.span(mark.to_owned(), self.look.asks);
            }
            _ => {}
        }
    }

    fn text(&mut self, text: &str) {
        if let Some((_, code)) = &mut self.code {
            code.push_str(text);
        } else {
            self.span(text.replace('\t', "    "), self.style());
        }
    }

    fn span(&mut self, text: String, style: Style) {
        let span = Span::styled(text, style);
        match &mut self.table {
            Some(table) => table.cell.push(span),
            None => self.spans.push(span),
        }
    }

    fn start(&mut self, tag: Tag) {
        let style = self.style();
        match tag {
            Tag::Paragraph | Tag::HtmlBlock => self.gap(),
            Tag::Heading { level, .. } => {
                self.gap();
                let line = match level {
                    HeadingLevel::H1 | HeadingLevel::H2 => Modifier::UNDERLINED,
                    _ => Modifier::empty(),
                };
                self.styles.push(self.look.heading.add_modifier(line));
            }
            Tag::BlockQuote(_) => {
                self.gap();
                self.inset(None, Span::styled("\u{2502} ", self.look.heading));
                self.styles
                    .push(self.look.muted.add_modifier(Modifier::ITALIC));
            }
            Tag::CodeBlock(kind) => {
                self.gap();
                let language = match kind {
                    CodeBlockKind::Fenced(info) => info.split([' ', ',']).next().map(str::to_owned),
                    CodeBlockKind::Indented => None,
                };
                self.code = Some((visible(&language.unwrap_or_default()), String::new()));
            }
            Tag::List(first) => {
                self.flush();
                if self.lists.is_empty() {
                    self.gap();
                }
                self.lists.push(first);
            }
            Tag::Item => self.item(),
            Tag::Table(_) => {
                self.gap();
                self.table = Some(Table::default());
            }
            Tag::TableHead | Tag::TableRow => {
                if let Some(table) = &mut self.table {
                    table.rows.push(Vec::new());
                }
            }
            Tag::Emphasis => self.styles.push(style.add_modifier(Modifier::ITALIC)),
            Tag::Strong => self.styles.push(style.add_modifier(Modifier::BOLD)),
            Tag::Strikethrough => self.styles.push(style.add_modifier(Modifier::CROSSED_OUT)),
            Tag::Link { dest_url, .. } => self.link(&dest_url, self.look.link),
            Tag::Image { dest_url, .. } => {
                self.span("[picture: ".to_owned(), self.look.muted);
                self.link(&dest_url, style);
            }
            _ => {}
        }
    }

    fn end(&mut self, tag: TagEnd) {
        match tag {
            TagEnd::Paragraph | TagEnd::HtmlBlock => self.flush(),
            TagEnd::Heading(_) => {
                self.flush();
                self.styles.pop();
            }
            TagEnd::BlockQuote(_) => {
                self.flush();
                self.styles.pop();
                self.insets.pop();
            }
            TagEnd::CodeBlock => self.code_block(),
            TagEnd::List(_) => {
                self.lists.pop();
                self.fresh = false;
            }
            TagEnd::Item => {
                self.flush();
                self.insets.pop();
            }
            TagEnd::Table => self.draw_table(),
            TagEnd::TableCell => {
                if let Some(table) = &mut self.table
                    && let Some(row) = table.rows.last_mut()
                {
                    row.push(std::mem::take(&mut table.cell));
                }
            }
            TagEnd::Emphasis | TagEnd::Strong | TagEnd::Strikethrough => {
                self.styles.pop();
            }
            TagEnd::Link => self.link_ends(""),
            TagEnd::Image => self.link_ends("]"),
            _ => {}
        }
    }

    fn inset(&mut self, first: Option<Span<'static>>, rest: Span<'static>) {
        self.insets.push(Inset { first, rest });
    }

    fn item(&mut self) {
        self.flush();
        let deep = self.lists.len().is_multiple_of(2);
        let mark = match self.lists.last_mut() {
            Some(Some(number)) => {
                *number += 1;
                format!("{}. ", *number - 1)
            }
            _ if deep => "\u{25e6} ".to_owned(),
            _ => "\u{2022} ".to_owned(),
        };
        let rest = Span::raw(" ".repeat(width_of(&mark)));
        self.inset(Some(Span::styled(mark, self.look.agent)), rest);
        self.fresh = true;
    }

    fn link(&mut self, to: &str, style: Style) {
        let words = self.table.as_ref().map_or(&self.spans, |table| &table.cell);
        self.links.push((visible(to), words.len()));
        self.styles.push(style);
    }

    /// The words of a link can say anything, so its target always stands beside them.
    fn link_ends(&mut self, close: &str) {
        self.styles.pop();
        let Some((to, start)) = self.links.pop() else {
            return;
        };
        let words = self.table.as_ref().map_or(&self.spans, |table| &table.cell);
        let words = words.iter().skip(start);
        let words = words.map(|span| span.content.as_ref()).collect::<String>();
        let target = if words == to || to.is_empty() {
            close.to_owned()
        } else {
            format!("{close} ({to})")
        };
        self.span(target, self.look.muted);
    }
}

impl Writer<'_> {
    /// An empty line before the next part, except at the start of an item.
    fn gap(&mut self) {
        self.flush();
        if !std::mem::take(&mut self.fresh) {
            let rest = self.insets().1;
            self.lines.push(Line::from(rest));
        }
    }

    /// What stands before the next line, and before the ones that follow it.
    fn insets(&self) -> (Spans, Spans) {
        let shown = || self.insets.iter().take(DEEPEST.min(self.width / 6));
        let first = shown().map(|inset| inset.first.clone().unwrap_or(inset.rest.clone()));
        (
            first.collect(),
            shown().map(|inset| inset.rest.clone()).collect(),
        )
    }

    fn room(&self) -> usize {
        let used = self.insets().1.iter().map(Span::width).sum::<usize>();
        self.width.saturating_sub(used).max(4)
    }

    fn flush(&mut self) {
        if self.spans.is_empty() {
            return;
        }
        let spans = std::mem::take(&mut self.spans);
        let (first, rest) = self.insets();
        put(&mut self.lines, &spans, (&first, &rest), self.width);
        self.written();
    }

    /// The marks of the open items stand on the screen now.
    fn written(&mut self) {
        self.fresh = false;
        for inset in &mut self.insets {
            inset.first = None;
        }
    }

    fn code_block(&mut self) {
        let Some((language, text)) = self.code.take() else {
            return;
        };
        let room = self.room();
        let (mut first, rest) = self.insets();
        let mut put_line = |lines: &mut Vec<Line<'static>>, spans: Spans| {
            let line = filled(Line::from(spans), room, self.look.panel);
            let before = std::mem::replace(&mut first, rest.clone());
            lines.push(Line::from([before, line.spans].concat()));
        };
        if !language.is_empty() {
            let quiet = self.look.panel.fg(self.look.muted.fg.unwrap_or_default());
            let name = Span::styled(format!(" {language}"), quiet);
            put_line(&mut self.lines, vec![name]);
        }
        for line in text.trim_end_matches('\n').split('\n') {
            let line = visible(line);
            let spans = code::spans(&line, &language, self.look);
            for mut row in rows(&spans, room.saturating_sub(2)) {
                row.insert(0, Span::styled(" ", self.look.panel));
                put_line(&mut self.lines, row);
            }
        }
        self.written();
    }

    fn draw_table(&mut self) {
        let Some(table) = self.table.take() else {
            return;
        };
        let (first, rest) = self.insets();
        let widths = column_widths(&table.rows, self.room());
        if widths.iter().map(|width| width + 3).sum::<usize>() > self.room() {
            return self.table_as_text(table);
        }
        for (at, row) in table.rows.iter().enumerate() {
            let before = if at == 0 { &first } else { &rest };
            self.table_row(row, &widths, before);
            if at == 0 {
                let line = widths.iter().map(|width| "\u{2500}".repeat(width + 1));
                let line = line.collect::<Vec<_>>().join("\u{253c}\u{2500}");
                let line = Span::styled(line, self.look.line);
                self.lines
                    .push(Line::from([rest.clone(), vec![line]].concat()));
            }
        }
        self.written();
    }

    /// A table with more columns than the screen has room for: one row after another.
    fn table_as_text(&mut self, table: Table) {
        let line = Span::styled(" \u{2502} ", self.look.line);
        for row in table.rows {
            for (at, cell) in row.into_iter().enumerate() {
                if at > 0 {
                    self.spans.push(line.clone());
                }
                self.spans.extend(cell);
            }
            self.flush();
        }
    }

    fn table_row(&mut self, row: &[Spans], widths: &[usize], before: &Spans) {
        let nothing = Vec::new();
        let cells = widths.iter().enumerate().map(|(at, width)| {
            let cell = row.get(at).unwrap_or(&nothing);
            rows(cell, *width)
        });
        let cells: Vec<_> = cells.collect();
        for line in 0..cells.iter().map(Vec::len).max().unwrap_or(0) {
            let mut spans = before.clone();
            for (at, (cell, width)) in cells.iter().zip(widths).enumerate() {
                if at > 0 {
                    spans.push(Span::styled("\u{2502} ", self.look.line));
                }
                let words = Line::from(cell.get(line).cloned().unwrap_or_default());
                spans.extend(filled(words, width + 1, self.look.text).spans);
            }
            self.lines.push(Line::from(spans));
        }
    }
}

/// The widths of the columns: what they need, and less for the widest when that is too much.
fn column_widths(rows: &[Vec<Spans>], room: usize) -> Vec<usize> {
    let columns = rows.first().map_or(0, Vec::len);
    let need = |cell: &Spans| cell.iter().map(Span::width).sum::<usize>();
    let mut widths: Vec<usize> = (0..columns)
        .map(|at| {
            let cells = rows.iter().filter_map(|row| row.get(at));
            cells.map(need).max().unwrap_or(0).max(2)
        })
        .collect();
    // Each column has a space after it, and a line with a space between two of them.
    let room = room.saturating_sub(columns * 3);
    let fair = (room / columns.max(1)).max(2);
    let small: usize = widths.iter().filter(|width| **width <= fair).sum();
    let wide = widths.iter().filter(|width| **width > fair).count();
    if widths.iter().sum::<usize>() > room && wide > 0 {
        let share = (room.saturating_sub(small) / wide).max(fair);
        for width in widths.iter_mut().filter(|width| **width > fair) {
            *width = (*width).min(share);
        }
    }
    widths
}
