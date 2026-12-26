//! IR → Typst source.
//!
//! Document text only ever appears inside Typst string literals, so Markdown
//! content can never be interpreted as Typst code or markup.

use crate::diagram::Rendered;
use crate::ir::*;
use std::collections::BTreeSet;
use std::fmt::Write;

/// A Typst string literal.
pub fn string(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => {}
            c if c.is_control() => {
                let _ = write!(out, "\\u{{{:x}}}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Characters written without spaces between words.
fn is_cjk(c: char) -> bool {
    matches!(c, '\u{2e80}'..='\u{30ff}' | '\u{3400}'..='\u{9fff}' | '\u{f900}'..='\u{faff}' | '\u{ff00}'..='\u{ff60}' | '\u{20000}'..='\u{3ffff}')
}

fn edge(i: Option<&Inline>, last: bool) -> Option<char> {
    let pick = |s: &str| if last { s.chars().next_back() } else { s.chars().next() };
    match i? {
        Inline::Text(s) => pick(s),
        Inline::Emph(c) | Inline::Strong(c) | Inline::Strike(c) | Inline::Link { content: c, .. } => {
            edge(if last { c.last() } else { c.first() }, last)
        }
        _ => None,
    }
}

/// The plain text of inline content, as far as it matters for layout decisions.
fn plain(list: &[Inline], out: &mut String) {
    for i in list {
        match i {
            Inline::Text(s) | Inline::Code(s) => out.push_str(s),
            Inline::Emph(c) | Inline::Strong(c) | Inline::Strike(c) | Inline::Link { content: c, .. } => {
                plain(c, out);
            }
            Inline::SoftBreak | Inline::HardBreak => out.push(' '),
            Inline::Math { .. } | Inline::Ref { .. } | Inline::Cite { .. } | Inline::Image { .. } => {
                out.push('\u{fffc}');
            }
            Inline::Footnote(_) => {}
        }
    }
}

/// Whether the inline content refers to the labelled element.
fn refers_to(list: &[Inline], label: &str) -> bool {
    list.iter().any(|i| match i {
        Inline::Ref { label: l } => l == label,
        Inline::Emph(c) | Inline::Strong(c) | Inline::Strike(c) | Inline::Link { content: c, .. } => {
            refers_to(c, label)
        }
        _ => false,
    })
}

/// A paragraph that reads on from the equation before it and explains it. Its
/// length is not judged here: the theme sets it and counts the lines.
fn explains(block: Option<&Block>) -> bool {
    let Some(Block::Paragraph(i)) = block else { return false };
    let mut text = String::new();
    plain(i, &mut text);
    let text = text.trim_start();
    let opens = |w: &str| {
        text.strip_prefix(w).is_some_and(|rest| !rest.starts_with(|c: char| c.is_ascii_alphabetic()))
    };
    ["where", "with", "here", "in which"].into_iter().any(opens)
        // A capital starts many sentences; with a symbol in it, it explains one.
        || ["Where", "Here"].into_iter().any(opens) && i.iter().any(|x| matches!(x, Inline::Math { .. }))
        || ["\u{3053}\u{3053}\u{3067}", "\u{305f}\u{3060}\u{3057}"].iter().any(|w| text.starts_with(w))
}

/// Whether an equation is set on several lines, and wants more room around it.
fn tall(block: &Block) -> bool {
    matches!(block, Block::Equation { typst, .. } if typst.contains(" \\ "))
}

/// Says what two neighbouring blocks are to each other, where the space between
/// them depends on it. A theme may turn the mark into that space; to any other
/// theme it is nothing. `previous` and `next` are the depths of headings.
fn gap(before: Option<&Block>, block: &Block, previous: usize, next: usize, out: &mut String) {
    let mut mark = |kind: &str, value: usize| {
        let _ = writeln!(out, "#metadata((\"{kind}\", {value}))<masu-gap>");
    };
    match (before, block) {
        (Some(Block::Heading { .. }), Block::Heading { .. }) => mark("stack", next),
        // A paragraph keeps the space the heading asks for by itself.
        (Some(Block::Heading { .. }), Block::Paragraph(_)) => {}
        (Some(Block::Heading { .. }), _) => mark("under", previous),
        (Some(Block::Equation { .. }), Block::Equation { .. }) => mark("run", 0),
        (Some(_), Block::Equation { .. }) => mark("above", usize::from(tall(block))),
        (Some(last @ Block::Equation { .. }), _) if !matches!(block, Block::Heading { .. }) => {
            mark("below", usize::from(tall(last)));
        }
        _ => {}
    }
}

/// Whether an equation has so many lines that it may not fit on a page. Such a
/// derivation is broken between lines instead of being kept whole.
fn derivation(block: &Block) -> bool {
    matches!(block, Block::Equation { typst, .. } if typst.matches(" \\ ").count() >= 20)
}

/// For blocks that open with a short run of equations followed by their
/// explanation, the position of the explanation.
fn explained(blocks: &[Block]) -> Option<usize> {
    let run = blocks.iter().take_while(|b| matches!(b, Block::Equation { .. })).count();
    ((1..=4).contains(&run) && !blocks[..run].iter().any(derivation) && explains(blocks.get(run)))
        .then_some(run)
}

/// A paragraph that announces what follows: it ends with a colon or refers to
/// the figure or table after it, or it runs into a displayed equation.
fn leads_in(paragraph: &[Inline], next: Option<&Block>) -> bool {
    let mut text = String::new();
    plain(paragraph, &mut text);
    // A long paragraph is not held: keeping it whole would leave a gap.
    if text.chars().count() > 400 {
        return false;
    }
    match next {
        Some(Block::Equation { .. }) => true,
        Some(Block::Figure { label, .. } | Block::Table { label, .. }) => {
            label.as_deref().is_some_and(|l| refers_to(paragraph, l))
                || text.trim_end().ends_with([':', '\u{ff1a}'])
        }
        Some(Block::List { .. } | Block::Code { .. } | Block::Quote(_)) => {
            text.trim_end().ends_with([':', '\u{ff1a}'])
        }
        _ => false,
    }
}

/// `Some(decimal places)` when the text is a number, such as `-1,200.50` or `98%`.
fn number(text: &str) -> Option<usize> {
    let t = text.trim();
    let t = t.strip_prefix(['+', '-', '\u{2212}', '\u{b1}']).unwrap_or(t);
    let t = t.strip_suffix('%').unwrap_or(t);
    let (whole, fraction) = t.split_once('.').map_or((t, None), |(w, f)| (w, Some(f)));
    if !whole.starts_with(|c: char| c.is_ascii_digit())
        || !whole.chars().all(|c| c.is_ascii_digit() || c == ',')
    {
        return None;
    }
    match fraction {
        None => Some(0),
        Some(f) if !f.is_empty() && f.chars().all(|c| c.is_ascii_digit()) => Some(f.len()),
        Some(_) => None,
    }
}

/// For a column of numbers, the most decimal places any of them has.
fn numeric_column(rows: &[Vec<Vec<Inline>>], column: usize) -> Option<usize> {
    let mut places = None;
    for row in rows {
        let mut text = String::new();
        plain(row.get(column)?, &mut text);
        if matches!(text.trim(), "" | "-" | "\u{2013}" | "\u{2014}") {
            continue;
        }
        places = places.max(Some(number(&text)?));
    }
    places
}

#[derive(Default)]
pub struct TableNotes {
    notes: Vec<String>,
    /// The marker hangs outside the cell, so that numbers stay aligned.
    hang: bool,
}

/// a, b, … z, aa, ab, …
fn letters(mut n: usize) -> String {
    let mut out = String::new();
    loop {
        out.insert(0, char::from(b'a' + u8::try_from(n % 26).unwrap_or(0)));
        if n < 26 {
            return out;
        }
        n = n / 26 - 1;
    }
}

pub struct Emitter<'a> {
    pub assets: &'a [Asset],
    pub diagrams: &'a [Rendered],
    pub number_equations: bool,
    /// More than one column: wide tables span them all.
    pub multicolumn: bool,
    /// Where the bibliography goes, already rendered; consumed once.
    pub bibliography: Option<String>,
    /// While a table is rendered, its footnotes are collected here.
    pub table_notes: Option<TableNotes>,
    /// How deeply the block at hand is nested; 1 is the flow of the text.
    pub depth: usize,
    /// Tables are numbered as they are written, to name them across layouts.
    pub table: usize,
    /// Tables a layout found too wide for one column.
    pub spanned: BTreeSet<usize>,
    /// The next heading is the title of the document, not a section.
    pub title: bool,
    /// Source levels of the sections the text is inside of, outermost first.
    pub sections: Vec<u8>,
    /// Levels the title takes above the first section.
    pub offset: usize,
    /// The depth the last heading was written at.
    pub heading: usize,
}

impl Emitter<'_> {
    fn asset(&self, id: usize) -> String {
        format!("/assets/{id}.{}", self.assets[id].extension)
    }

    pub fn inlines(&mut self, list: &[Inline], out: &mut String) {
        for (n, i) in list.iter().enumerate() {
            match i {
                Inline::Text(s) => {
                    let _ = write!(out, "#{};", string(s));
                }
                Inline::SoftBreak => {
                    // A source line break inside Japanese or Chinese text is not a space.
                    let before = edge(n.checked_sub(1).and_then(|p| list.get(p)), true);
                    let after = edge(list.get(n + 1), false);
                    if !(before.is_some_and(is_cjk) && after.is_some_and(is_cjk)) {
                        out.push_str("#\" \";");
                    }
                }
                Inline::HardBreak => out.push_str("#linebreak();"),
                Inline::Code(s) => {
                    let _ = write!(out, "#raw({});", string(s));
                }
                // Labelled, so that a theme can set the author's emphasis apart from
                // the italics of a reference list.
                Inline::Emph(c) => {
                    out.push_str("#[#emph");
                    out.push_str(&self.content(c));
                    out.push_str("<masu-emph>];");
                }
                Inline::Strong(c) => self.wrap("strong", c, out),
                Inline::Strike(c) => self.wrap("strike", c, out),
                Inline::Link { target, content } => {
                    let dest = match target {
                        LinkTarget::Url(u) => string(u),
                        LinkTarget::Label(l) => format!("label({})", string(l)),
                    };
                    self.wrap(&format!("link({dest})"), content, out);
                }
                Inline::Image { asset, alt, width } => {
                    let width = width.as_ref().map_or(String::new(), |w| format!(", width: {w}"));
                    let _ = write!(
                        out,
                        "#box(image({}, alt: {}{width}));",
                        string(&self.asset(*asset)),
                        string(alt)
                    );
                }
                Inline::Math { typst, display } => {
                    if *display {
                        let _ = write!(out, "#math.equation(block: true, numbering: none, $ {typst} $);");
                    } else {
                        let _ = write!(out, "#math.equation(block: false, ${typst}$);");
                    }
                }
                Inline::Footnote(blocks) => {
                    let table = self.table_notes.take();
                    let mut body = String::new();
                    // A block paragraph would push the text below its number.
                    match blocks.as_slice() {
                        [Block::Paragraph(i)] => self.inlines(i, &mut body),
                        _ => self.blocks(blocks, &mut body),
                    }
                    if let Some(mut table) = table {
                        let index = table.notes.iter().position(|n| *n == body).unwrap_or_else(|| {
                            table.notes.push(body);
                            table.notes.len() - 1
                        });
                        let _ =
                            write!(out, "#table-mark({}, hang: {});", string(&letters(index)), table.hang);
                        self.table_notes = Some(table);
                    } else {
                        let _ = write!(out, "#footnote[{body}];");
                    }
                }
                Inline::Cite { key, supplement, prose } => {
                    let _ = write!(out, "#cite(label({})", string(key));
                    if let Some(s) = supplement {
                        let _ = write!(out, ", supplement: {}", string(s));
                    }
                    if *prose {
                        out.push_str(", form: \"prose\"");
                    }
                    out.push_str(");");
                }
                Inline::Ref { label } => {
                    let _ = write!(out, "#ref(label({}));", string(label));
                }
            }
        }
    }

    fn wrap(&mut self, function: &str, content: &[Inline], out: &mut String) {
        let _ = write!(out, "#{function}[");
        self.inlines(content, out);
        out.push_str("];");
    }

    fn content(&mut self, list: &[Inline]) -> String {
        let mut s = String::from("[");
        self.inlines(list, &mut s);
        s.push(']');
        s
    }

    fn block_content(&mut self, blocks: &[Block]) -> String {
        let mut s = String::from("[\n");
        self.blocks(blocks, &mut s);
        s.push(']');
        s
    }

    pub fn blocks(&mut self, blocks: &[Block], out: &mut String) {
        self.depth += 1;
        self.sequence(blocks, out);
        self.depth -= 1;
    }

    /// Where a heading stands in the outline: one below the nearest section of
    /// a higher level, so that a level the author skipped leaves no hole in
    /// the numbers and every depth looks the same everywhere.
    fn outline_depth(&mut self, level: u8) -> usize {
        if std::mem::take(&mut self.title) {
            self.offset = 1;
            return 1;
        }
        let above = self.sections.iter().take_while(|&&outer| outer < level).count();
        // A heading inside a quote or a list opens no section of the text.
        if self.depth == 1 {
            self.sections.truncate(above);
            self.sections.push(level);
        }
        self.offset + above + 1
    }

    /// The space around the title of a document is the theme's own, so no mark
    /// is made under it.
    fn mark_gap(&self, before: Option<&Block>, block: &Block, out: &mut String) {
        let title = self.offset == 1 && self.heading == 1;
        if matches!(before, Some(Block::Heading { .. })) && title {
            return;
        }
        let next = match block {
            Block::Heading { level, .. } => self.depth_under(*level),
            _ => 0,
        };
        gap(before, block, self.heading, next, out);
    }

    /// The depth a heading of this level would have here.
    fn depth_under(&self, level: u8) -> usize {
        self.offset + self.sections.iter().take_while(|&&outer| outer < level).count() + 1
    }

    fn sequence(&mut self, blocks: &[Block], out: &mut String) {
        // The index of the paragraph that closes a group of equations.
        let mut closing = None;
        for (n, block) in blocks.iter().enumerate() {
            let before = n.checked_sub(1).map(|p| &blocks[p]);
            // The explanation is the second argument, after the equations; the
            // theme spaces the two apart itself.
            if closing == Some(n) {
                out.push_str("][\n");
            } else {
                self.mark_gap(before, block, out);
            }
            match block {
                Block::Paragraph(i) if closing != Some(n) && leads_in(i, blocks.get(n + 1)) => {
                    // Keeps the indent and the space above that it would have had.
                    let indented = matches!(before, Some(Block::Paragraph(_)));
                    let heading = matches!(before, Some(Block::Heading { .. }));
                    let _ = write!(out, "#lead-in(indented: {indented}, after-heading: {heading})[");
                    self.inlines(i, out);
                    out.push_str("]\n");
                }
                Block::Equation { .. } if closing.is_none() && explained(&blocks[n..]).is_some() => {
                    // A sticky block does not hold on to an equation here, so
                    // the theme takes the equations and their explanation
                    // together and decides how they may part.
                    let end = n + explained(&blocks[n..]).unwrap_or_default();
                    let onward = match &blocks[end] {
                        Block::Paragraph(i) => leads_in(i, blocks.get(end + 1)),
                        _ => false,
                    };
                    let tall = if tall(&blocks[end - 1]) { ", tall: true" } else { "" };
                    let _ = writeln!(out, "#explained(onward: {onward}{tall})[");
                    self.block(block, out);
                    closing = Some(end);
                }
                Block::Table { caption: None, label: None, .. }
                    if matches!(n.checked_sub(1).and_then(|p| blocks.get(p)), Some(Block::Table { .. })) =>
                {
                    // The rules of two tables in a row must not read as one.
                    out.push_str("#v(0.7em)\n");
                    self.block(block, out);
                }
                _ => self.block(block, out),
            }
            if closing == Some(n) {
                closing = None;
                out.push_str("]\n");
            }
            out.push('\n');
        }
    }

    fn block(&mut self, block: &Block, out: &mut String) {
        match block {
            Block::Paragraph(i) => {
                out.push_str("#par[");
                self.inlines(i, out);
                out.push_str("]\n");
            }
            Block::Heading { level, content, label, numbered, .. } => {
                let numbering = if *numbered { "" } else { ", numbering: none" };
                let body = self.content(content);
                let depth = self.outline_depth(*level);
                self.heading = depth;
                let _ = write!(out, "#before-heading();#heading(depth: {depth}{numbering}){body}");
                if let Some(l) = label {
                    let _ = write!(out, " #label({})", string(l));
                }
                out.push('\n');
            }
            Block::List { start, tight, items } => {
                // Markers are dropped only when every item has a checkbox instead.
                let task = items.iter().all(|i| i.task.is_some());
                let rendered: Vec<String> = items
                    .iter()
                    .map(|item| {
                        let mut s = String::from("[");
                        if let Some(done) = item.task {
                            let _ = write!(s, "#task-box({done});");
                        }
                        // A leading paragraph is inlined so it sits beside the marker.
                        match item.blocks.split_first() {
                            Some((Block::Paragraph(i), rest)) => {
                                self.inlines(i, &mut s);
                                if !rest.is_empty() {
                                    s.push_str("\n\n");
                                    self.blocks(rest, &mut s);
                                }
                            }
                            _ => self.blocks(&item.blocks, &mut s),
                        }
                        s.push(']');
                        s
                    })
                    .collect();
                let function = match start {
                    Some(n) => format!("enum(start: {n}, "),
                    None if task => "list(marker: [], body-indent: 0pt, ".to_string(),
                    None => "list(".to_string(),
                };
                let _ = writeln!(out, "#{function}tight: {tight}, {})", rendered.join(", "));
            }
            Block::Code { lang, text } => {
                let lang = lang.as_ref().map_or(String::new(), |l| format!(", lang: {}", string(l)));
                let _ = writeln!(out, "#raw({}, block: true{lang})", string(text));
            }
            Block::Quote(blocks) => {
                let body = self.block_content(blocks);
                let _ = writeln!(out, "#quote(block: true){body}");
            }
            Block::Alert { kind, title, blocks } => {
                let body = self.block_content(blocks);
                let _ = writeln!(out, "#admonition(kind: {}, {}){body}", string(kind), string(title));
            }
            Block::Table { aligns, header, rows, caption, label } => {
                // Alignment the author did not give follows the data: numbers
                // line up on the right, on their decimal point.
                let columns: Vec<(&str, Option<usize>)> = aligns
                    .iter()
                    .enumerate()
                    .map(|(n, a)| {
                        let numeric = numeric_column(rows, n);
                        match a {
                            Align::Auto if numeric.is_some() => ("right", numeric),
                            Align::Auto | Align::Left => ("left", None),
                            Align::Center => ("center", None),
                            Align::Right => ("right", numeric),
                        }
                    })
                    .collect();
                let names: Vec<&str> = columns.iter().map(|c| c.0).collect();
                // A table with a caption may move, so it may also take the width of
                // the page: at once when it has many columns, otherwise when a
                // first layout finds that it does not fit in one.
                self.table += 1;
                let movable = self.multicolumn
                    && self.depth == 1
                    && (caption.is_some() || label.is_some())
                    && rows.len() <= 25;
                let spans = movable && (aligns.len() >= 5 || self.spanned.contains(&self.table));
                let mut table = format!(
                    "data-table(columns: {}, align: ({},), key: {}, spannable: {}, header: (",
                    aligns.len(),
                    names.join(", "),
                    self.table,
                    movable && !spans
                );
                self.table_notes = Some(TableNotes::default());
                for cell in header {
                    let _ = write!(table, "{},", self.content(cell));
                }
                table.push_str("), ");
                for row in rows {
                    for (cell, (align, places)) in row.iter().zip(&columns) {
                        if let Some(notes) = &mut self.table_notes {
                            notes.hang = *align == "right";
                        }
                        let mut content = self.content(cell);
                        let mut text = String::new();
                        plain(cell, &mut text);
                        if let (Some(places), Some(own)) = (places, number(&text))
                            && own < *places
                        {
                            // Invisible digits stand in for the missing decimals.
                            let point = if own == 0 { "." } else { "" };
                            let pad = format!("{point}{}", "0".repeat(places - own));
                            content.insert_str(content.len() - 1, &format!("#hide[#{};];", string(&pad)));
                        }
                        let _ = write!(table, "{content},");
                    }
                }
                let notes = self.table_notes.take().unwrap_or_default().notes;
                if !notes.is_empty() {
                    table.push_str(" notes: (");
                    for (n, note) in notes.iter().enumerate() {
                        let _ = write!(table, "({}, [{note}]),", string(&letters(n)));
                    }
                    table.push(')');
                }
                table.push(')');
                if caption.is_none() && label.is_none() {
                    let _ = writeln!(out, "#{table}");
                } else {
                    let caption =
                        caption.as_ref().map_or(String::new(), |c| format!(", caption: {}", self.content(c)));
                    let span = if spans { ", placement: auto, scope: \"parent\"" } else { "" };
                    let _ = write!(out, "#figure(kind: table{span}{caption}, {table})");
                    if let Some(l) = label {
                        let _ = write!(out, " #label({})", string(l));
                    }
                    out.push('\n');
                }
            }
            Block::Figure { source, alt, width, caption, label } => {
                let width = width.as_deref().map_or(String::new(), |w| format!(", width: {w}"));
                let image = match *source {
                    FigureSource::Image(asset) => {
                        let path = string(&self.asset(asset));
                        format!("figure-image({path}, alt: {}{width})", string(alt))
                    }
                    FigureSource::Diagram(index) => {
                        let d = &self.diagrams[index];
                        let narrow = d.narrow.as_ref().map_or(String::new(), |n| {
                            format!(
                                ", narrow: ({}, {:.2}pt, {:.4})",
                                string(&format!("/diagrams/{index}-narrow.svg")),
                                n.width_pt,
                                n.ratio,
                            )
                        });
                        format!(
                            "diagram-image({}, alt: {}, natural: {:.2}pt, ratio: {:.4}, label: {:.2}pt, key: {index}{narrow}{width})",
                            string(&format!("/diagrams/{index}.svg")),
                            string(alt),
                            d.drawing.width_pt,
                            d.drawing.ratio,
                            d.label_pt,
                        )
                    }
                };
                if caption.is_empty() && label.is_none() {
                    let _ = writeln!(out, "#align(center, {image})");
                } else {
                    let caption = if caption.is_empty() {
                        String::new()
                    } else {
                        format!(", caption: {}", self.content(caption))
                    };
                    // A drawing much wider than a column would be unreadable
                    // in one, so it spans them all.
                    let span = match *source {
                        FigureSource::Diagram(i)
                            if self.multicolumn
                                && width.is_empty()
                                && self.diagrams[i].drawing.width_pt > 260.0 =>
                        {
                            ", placement: auto, scope: \"parent\""
                        }
                        _ => "",
                    };
                    let _ = write!(out, "#figure(kind: image{span}{caption}, {image})");
                    if let Some(l) = label {
                        let _ = write!(out, " #label({})", string(l));
                    }
                    out.push('\n');
                }
            }
            Block::Equation { typst, label, numbered } => {
                let numbering =
                    if *numbered && (self.number_equations || label.is_some()) { "\"(1)\"" } else { "none" };
                // The rule only takes hold from outside the element it sets.
                let long = derivation(block);
                if long {
                    out.push_str("#[#show math.equation: set block(breakable: true)\n");
                }
                let _ = write!(out, "#math.equation(block: true, numbering: {numbering}, $ {typst} $)");
                if let Some(l) = label {
                    let _ = write!(out, " #label({})", string(l));
                }
                out.push('\n');
                if long {
                    out.push_str("]\n");
                }
            }
            Block::Rule => out.push_str("#thematic-break()\n"),
            Block::PageBreak => out.push_str("#pagebreak(weak: true)\n"),
            Block::Bibliography => {
                if let Some(b) = self.bibliography.take() {
                    out.push_str(&b);
                    out.push('\n');
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn emit(a: &str, b: &str) -> String {
        let mut out = String::new();
        let list = [Inline::Text(a.into()), Inline::SoftBreak, Inline::Text(b.into())];
        Emitter {
            assets: &[],
            diagrams: &[],
            number_equations: true,
            multicolumn: false,
            bibliography: None,
            table_notes: None,
            depth: 0,
            table: 0,
            spanned: Default::default(),
            title: false,
            sections: Vec::new(),
            offset: 0,
            heading: 0,
        }
        .inlines(&list, &mut out);
        out
    }

    #[test]
    fn soft_breaks_add_no_space_between_japanese_characters() {
        assert_eq!(emit("日本", "語"), "#\"日本\";#\"語\";");
        assert_eq!(emit("end", "start"), "#\"end\";#\" \";#\"start\";");
        assert_eq!(emit("日本", "English"), "#\"日本\";#\" \";#\"English\";");
    }

    #[test]
    fn heading_depth_follows_the_outline_not_the_marks() {
        let heading = |level| Block::Heading {
            level,
            content: Vec::new(),
            anchor: String::new(),
            label: None,
            numbered: true,
        };
        let depths = |blocks: &[Block]| {
            let out = render(blocks);
            out.split("depth: ").skip(1).map(|s| s[..1].parse::<u8>().unwrap()).collect::<Vec<_>>()
        };
        // A skipped level leaves no hole, and later sections agree with it.
        let jumps = [2, 4, 2, 3, 2, 4, 3].map(heading);
        assert_eq!(depths(&jumps), [1, 2, 1, 2, 1, 2, 2]);
        assert_eq!(depths(&[3, 2, 3].map(heading)), [1, 1, 2]);
        // A heading inside a quote opens no section of the text.
        let quoted = [heading(1), Block::Quote(vec![heading(4)]), heading(3)];
        assert_eq!(depths(&quoted), [1, 2, 2]);
    }

    #[test]
    fn numbers_are_recognised_for_alignment() {
        assert_eq!(number("1,200"), Some(0));
        assert_eq!(number("\u{2212}3.50%"), Some(2));
        for text in ["", "v1.2", "1.2.3", "2026-01-15", "3 ms", ",5"] {
            assert_eq!(number(text), None, "{text}");
        }
    }

    #[test]
    fn layout_follows_the_meaning_of_blocks() {
        let text = |t: &str| vec![Inline::Text(t.into())];
        let blocks = [
            Block::Paragraph(text("Steps:")),
            Block::Code { lang: None, text: "x".into() },
            Block::Table {
                aligns: vec![Align::Auto, Align::Auto, Align::Left],
                header: vec![text("a"), text("b"), text("c")],
                rows: vec![vec![text("x"), text("1.25"), text("2")], vec![text("y"), text("3"), text("4")]],
                caption: None,
                label: None,
            },
        ];
        let mut out = String::new();
        Emitter {
            assets: &[],
            diagrams: &[],
            number_equations: true,
            multicolumn: false,
            bibliography: None,
            table_notes: None,
            depth: 0,
            table: 0,
            spanned: Default::default(),
            title: false,
            sections: Vec::new(),
            offset: 0,
            heading: 0,
        }
        .blocks(&blocks, &mut out);
        assert!(out.starts_with("#lead-in(indented: false, after-heading: false)["), "{out}");
        // Numbers align right only where the author chose nothing.
        assert!(out.contains("align: (left, right, left,)"), "{out}");
        assert!(out.contains("[#\"3\";#hide[#\".00\";];]"), "{out}");
    }

    fn render(blocks: &[Block]) -> String {
        let mut out = String::new();
        Emitter {
            assets: &[],
            diagrams: &[],
            number_equations: true,
            multicolumn: false,
            bibliography: None,
            table_notes: None,
            depth: 0,
            table: 0,
            spanned: Default::default(),
            title: false,
            sections: Vec::new(),
            offset: 0,
            heading: 0,
        }
        .blocks(blocks, &mut out);
        out
    }

    #[test]
    fn notes_in_a_table_are_lettered_and_stay_with_it() {
        let text = |t: &str| Inline::Text(t.into());
        let note = |t: &str| Inline::Footnote(vec![Block::Paragraph(vec![text(t)])]);
        let out = render(&[
            Block::Paragraph(vec![text("Body"), note("page note")]),
            Block::Table {
                aligns: vec![Align::Left, Align::Right],
                header: vec![vec![text("a")], vec![text("b")]],
                rows: vec![vec![vec![text("x"), note("same")], vec![text("1"), note("same")]]],
                caption: None,
                label: None,
            },
        ]);
        assert_eq!(out.matches("#footnote[").count(), 1, "{out}");
        assert_eq!(out.matches("#table-mark(\"a\", hang: false)").count(), 1, "{out}");
        assert_eq!(out.matches("#table-mark(\"a\", hang: true)").count(), 1, "{out}");
        assert_eq!(out.matches("notes: ((\"a\", [").count(), 1, "{out}");
    }

    #[test]
    fn note_letters_continue_past_z() {
        assert_eq!([0, 25, 26, 27, 52].map(letters), ["a", "z", "aa", "ab", "ba"]);
    }

    #[test]
    fn an_equation_is_grouped_with_its_explanation_only() {
        let after = |t: &str| {
            render(&[
                Block::Equation { typst: "a".into(), label: None, numbered: false },
                Block::Paragraph(vec![Inline::Text(t.into())]),
            ])
        };
        for t in ["where a is the value.", "ここで a は値である。", "ただし a > 0 とする。"] {
            assert!(after(t).starts_with("#explained(onward: false)["), "{t}");
        }
        for t in ["Whereas this is new.", "Without it, nothing holds.", "Next we turn to speed."] {
            assert!(!after(t).contains("#explained"), "{t}");
        }
    }

    fn equation() -> Block {
        Block::Equation { typst: "a".into(), label: None, numbered: false }
    }

    #[test]
    fn a_capital_opener_explains_only_with_a_symbol() {
        let after = |tail: Vec<Inline>| {
            let mut p = vec![Inline::Text("Here ".into())];
            p.extend(tail);
            render(&[equation(), Block::Paragraph(p)])
        };
        let symbol = Inline::Math { typst: "n".into(), display: false };
        assert!(after(vec![symbol]).starts_with("#explained(onward: false)["));
        assert!(!after(vec![Inline::Text("we turn to speed.".into())]).contains("#explained"));
    }

    #[test]
    fn a_short_run_of_equations_stays_with_its_explanation() {
        let why = |t: &str| Block::Paragraph(vec![Inline::Text(t.into())]);
        let run = |count: usize| {
            let mut blocks: Vec<Block> = (0..count).map(|_| equation()).collect();
            blocks.push(why("where a is the value."));
            render(&blocks)
        };
        assert!(run(3).starts_with("#explained(onward: false)["));
        assert_eq!(run(3).matches("#explained").count(), 1);
        // Of a long derivation only the last four are held.
        let long = run(6);
        assert_eq!(long.split("#explained").next().unwrap().matches("#math.equation").count(), 2, "{long}");
        // An explanation that leads on keeps the group with what follows.
        let onward = render(&[equation(), why("where a is the value, so that:"), equation()]);
        assert!(onward.starts_with("#explained(onward: true)["), "{onward}");
    }

    #[test]
    fn strings_cannot_be_escaped_from() {
        assert_eq!(string("a\"b\\c\n\u{1}"), "\"a\\\"b\\\\c\\n\\u{1}\"");
    }
}
