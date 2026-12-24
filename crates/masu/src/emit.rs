//! IR → Typst source.
//!
//! Document text only ever appears inside Typst string literals, so Markdown
//! content can never be interpreted as Typst code or markup.

use crate::ir::*;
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

pub struct Emitter<'a> {
    pub assets: &'a [Asset],
    pub number_equations: bool,
    /// Where the bibliography goes, already rendered; consumed once.
    pub bibliography: Option<String>,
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
                Inline::Emph(c) => self.wrap("emph", c, out),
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
                    out.push_str("#footnote[");
                    // A block paragraph would push the text below its number.
                    match blocks.as_slice() {
                        [Block::Paragraph(i)] => self.inlines(i, out),
                        _ => self.blocks(blocks, out),
                    }
                    out.push_str("];");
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
        for block in blocks {
            self.block(block, out);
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
                let _ = write!(out, "#heading(depth: {level}{numbering}){body}");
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
            Block::Alert { title, blocks } => {
                let body = self.block_content(blocks);
                let _ = writeln!(out, "#admonition({}){body}", string(title));
            }
            Block::Table { aligns, header, rows, caption, label } => {
                let aligns: Vec<&str> = aligns
                    .iter()
                    .map(|a| match a {
                        Align::Auto | Align::Left => "left",
                        Align::Center => "center",
                        Align::Right => "right",
                    })
                    .collect();
                let mut table = format!(
                    "data-table(columns: {}, align: ({},), header: (",
                    aligns.len(),
                    aligns.join(", ")
                );
                for cell in header {
                    let _ = write!(table, "{},", self.content(cell));
                }
                table.push_str("), ");
                for row in rows {
                    for cell in row {
                        let _ = write!(table, "{},", self.content(cell));
                    }
                }
                table.push(')');
                if caption.is_none() && label.is_none() {
                    let _ = writeln!(out, "#{table}");
                } else {
                    let caption =
                        caption.as_ref().map_or(String::new(), |c| format!(", caption: {}", self.content(c)));
                    let _ = write!(out, "#figure(kind: table{caption}, {table})");
                    if let Some(l) = label {
                        let _ = write!(out, " #label({})", string(l));
                    }
                    out.push('\n');
                }
            }
            Block::Figure { asset, alt, width, caption, label } => {
                let width = width.as_deref().map_or(String::new(), |w| format!(", width: {w}"));
                let image =
                    format!("figure-image({}, alt: {}{width})", string(&self.asset(*asset)), string(alt));
                if caption.is_empty() && label.is_none() {
                    let _ = writeln!(out, "#align(center, {image})");
                } else {
                    let caption = if caption.is_empty() {
                        String::new()
                    } else {
                        format!(", caption: {}", self.content(caption))
                    };
                    let _ = write!(out, "#figure(kind: image{caption}, {image})");
                    if let Some(l) = label {
                        let _ = write!(out, " #label({})", string(l));
                    }
                    out.push('\n');
                }
            }
            Block::Equation { typst, label, numbered } => {
                let numbering =
                    if *numbered && (self.number_equations || label.is_some()) { "\"(1)\"" } else { "none" };
                let _ = write!(out, "#math.equation(block: true, numbering: {numbering}, $ {typst} $)");
                if let Some(l) = label {
                    let _ = write!(out, " #label({})", string(l));
                }
                out.push('\n');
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
        Emitter { assets: &[], number_equations: true, bibliography: None }.inlines(&list, &mut out);
        out
    }

    #[test]
    fn soft_breaks_add_no_space_between_japanese_characters() {
        assert_eq!(emit("日本", "語"), "#\"日本\";#\"語\";");
        assert_eq!(emit("end", "start"), "#\"end\";#\" \";#\"start\";");
        assert_eq!(emit("日本", "English"), "#\"日本\";#\" \";#\"English\";");
    }

    #[test]
    fn strings_cannot_be_escaped_from() {
        assert_eq!(string("a\"b\\c\n\u{1}"), "\"a\\\"b\\\\c\\n\\u{1}\"");
    }
}
