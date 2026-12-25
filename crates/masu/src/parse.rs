//! Markdown → IR. Every construct is either represented or reported.

use crate::diag::Diagnostic;
use crate::diagram;
use crate::ir::*;
use crate::{math, sandbox};
use comrak::nodes::{AstNode, ListType, NodeValue, TableAlignment};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Arc;

const MAX_NESTING: usize = 64;

pub struct Context<'c> {
    /// Canonical project root.
    pub root: &'c Path,
    /// Directory image paths are relative to.
    pub base: &'c Path,
    /// Name used in diagnostics.
    pub file: &'c str,
    /// Citation keys; `None` when no bibliography is configured.
    pub bib_keys: Option<&'c BTreeSet<String>>,
}

pub struct Parsed {
    pub document: Document,
    pub diagnostics: Vec<Diagnostic>,
}

fn options() -> comrak::Options<'static> {
    let mut o = comrak::Options::default();
    let e = &mut o.extension;
    e.strikethrough = true;
    e.table = true;
    e.autolink = true;
    e.tasklist = true;
    e.footnotes = true;
    e.inline_footnotes = true;
    e.front_matter_delimiter = Some("---".into());
    e.math_dollars = true;
    e.math_latex = true;
    e.math_code = true;
    e.alerts = true;
    e.header_attributes = true;
    e.link_attributes = true;
    e.cjk_friendly_emphasis = true;
    o.parse.leave_footnote_definitions = true;
    o
}

struct Builder<'c, 'a> {
    cx: &'c Context<'c>,
    diagnostics: Vec<Diagnostic>,
    assets: Vec<Asset>,
    asset_ids: HashMap<PathBuf, usize>,
    total_asset_bytes: u64,
    diagrams: Vec<Diagram>,
    footnotes: BTreeMap<String, &'a AstNode<'a>>,
    used_footnotes: BTreeSet<String>,
    footnote_stack: Vec<String>,
    /// label -> line of definition
    labels: BTreeMap<String, usize>,
    refs: Vec<(String, usize)>,
    slugs: HashMap<String, usize>,
    anchors: Vec<(String, usize)>,
    first_heading: Option<String>,
    depth: usize,
    line: usize,
}

pub fn valid_label(s: &str) -> bool {
    s.chars().next().is_some_and(char::is_alphanumeric)
        && s.chars().last().is_some_and(char::is_alphanumeric)
        && s.chars().all(|c| c.is_alphanumeric() || "_-.:".contains(c))
}

const REF_PREFIXES: [&str; 4] = ["fig:", "tbl:", "eq:", "sec:"];

fn is_ref(key: &str) -> bool {
    REF_PREFIXES.iter().any(|p| key.starts_with(p))
}

/// Read `@key` at the start of `s`, returning the key.
fn read_key(s: &str, ascii: bool) -> Option<&str> {
    let rest = s.strip_prefix('@')?;
    let end = rest
        .find(|c: char| {
            let alnum = if ascii { c.is_ascii_alphanumeric() } else { c.is_alphanumeric() };
            !(alnum || "_-.:/+".contains(c))
        })
        .unwrap_or(rest.len());
    let key = rest[..end].trim_end_matches(['.', ':', '-', '/', '+']);
    key.chars().next().filter(|c| c.is_alphanumeric() || *c == '_').map(|_| key)
}

/// Split a trailing `{#label}` off a string.
fn trailing_label(s: &str) -> Option<(&str, &str)> {
    let t = s.trim_end();
    let body = t.strip_suffix('}')?;
    let i = body.rfind("{#")?;
    Some((&t[..i], &body[i + 2..]))
}

fn plain_text(inlines: &[Inline]) -> String {
    let mut s = String::new();
    for i in inlines {
        match i {
            Inline::Text(t) | Inline::Code(t) => s.push_str(t),
            Inline::SoftBreak | Inline::HardBreak => s.push(' '),
            Inline::Emph(c) | Inline::Strong(c) | Inline::Strike(c) | Inline::Link { content: c, .. } => {
                s.push_str(&plain_text(c))
            }
            _ => {}
        }
    }
    s
}

/// GitHub-compatible heading anchor.
fn slug(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .filter_map(|c| match c {
            c if c.is_alphanumeric() || c == '-' || c == '_' => Some(c),
            ' ' => Some('-'),
            _ => None,
        })
        .collect()
}

fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%'
            && i + 2 < b.len()
            && let Ok(v) = u8::from_str_radix(std::str::from_utf8(&b[i + 1..i + 3]).unwrap_or("?"), 16)
        {
            out.push(v);
            i += 3;
            continue;
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn valid_width(w: &str) -> bool {
    ["%", "cm", "mm", "pt", "in", "em"].iter().any(|unit| {
        w.strip_suffix(unit)
            .and_then(|n| n.parse::<f64>().ok())
            .is_some_and(|n| n.is_finite() && n > 0.0 && n <= 1000.0)
    })
}

fn attr<'a>(node: &'a AstNode<'a>) -> (Option<String>, Vec<String>, Vec<(String, String)>) {
    node.data
        .borrow()
        .attrs
        .as_ref()
        .map(|a| (a.id.clone(), a.classes.clone(), a.pairs.clone()))
        .unwrap_or_default()
}

impl<'c, 'a> Builder<'c, 'a> {
    fn error(&mut self, code: &str, message: impl Into<String>) {
        let d = Diagnostic::error(code, message).at(self.cx.file, self.line);
        self.diagnostics.push(d);
    }
    fn hint(&mut self, hint: &str) {
        if let Some(d) = self.diagnostics.last_mut() {
            d.hint = Some(hint.to_string());
        }
    }
    fn warn(&mut self, code: &str, message: impl Into<String>) {
        let d = Diagnostic::warning(code, message).at(self.cx.file, self.line);
        self.diagnostics.push(d);
    }

    fn define(&mut self, label: &str) -> Option<String> {
        if !valid_label(label) {
            self.error("invalid-label", format!("invalid label `{label}`"));
            return None;
        }
        if let Some(first) = self.labels.get(label) {
            let first = *first;
            self.error("duplicate-label", format!("label `{label}` is already defined on line {first}"));
            return None;
        }
        self.labels.insert(label.to_string(), self.line);
        Some(label.to_string())
    }

    fn math(&mut self, latex: &str) -> Option<math::Math> {
        match math::convert(latex) {
            Ok(m) => Some(m),
            Err(e) => {
                let shown: String = latex.chars().take(80).collect();
                self.error("math", format!("{e} in `{}`", shown.trim()));
                None
            }
        }
    }

    fn blocks(&mut self, parent: &'a AstNode<'a>) -> Vec<Block> {
        let mut out = Vec::new();
        self.depth += 1;
        if self.depth > MAX_NESTING {
            self.error("resource-limit", "document is nested too deeply");
        } else {
            for node in parent.children() {
                self.block(node, &mut out);
            }
        }
        self.depth -= 1;
        out
    }

    fn html(&mut self, html: &str, out: Option<&mut Vec<Block>>) {
        let mut rest = html.trim();
        let mut out = out;
        while let Some(after) = rest.strip_prefix("<!--") {
            let Some(end) = after.find("-->") else { break };
            if after[..end].trim().eq_ignore_ascii_case("pagebreak") {
                if let Some(out) = out.as_deref_mut() {
                    out.push(Block::PageBreak);
                }
            } else if after[..end].trim().eq_ignore_ascii_case("bibliography")
                && let Some(out) = out.as_deref_mut()
            {
                out.push(Block::Bibliography);
            }
            rest = after[end + 3..].trim_start();
        }
        if !rest.is_empty() {
            let shown: String = rest.chars().take(40).collect();
            self.error("unsupported-html", format!("raw HTML is not supported: `{shown}`"));
            self.hint("use Markdown syntax, or put the HTML in a code block to show it literally");
        }
    }

    fn block(&mut self, node: &'a AstNode<'a>, out: &mut Vec<Block>) {
        let data = node.data.borrow();
        self.line = data.sourcepos.start.line;
        match &data.value {
            NodeValue::FrontMatter(_) | NodeValue::FootnoteDefinition(_) => {}
            NodeValue::Paragraph => {
                drop(data);
                self.paragraph(node, out);
            }
            NodeValue::Heading(h) => {
                let level = h.level;
                drop(data);
                let (id, classes, _) = attr(node);
                let content = self.inlines(node);
                let text = plain_text(&content);
                // Only a heading that opens the document can name it.
                if level == 1 && self.depth == 1 && out.iter().all(|b| matches!(b, Block::PageBreak)) {
                    self.first_heading = Some(text.clone());
                }
                let base = slug(&text);
                let n = self.slugs.entry(base.clone()).or_insert(0);
                let anchor = if *n == 0 { base.clone() } else { format!("{base}-{n}") };
                *n += 1;
                let label = id.and_then(|id| self.define(&id));
                let numbered = !classes.iter().any(|c| c == "unnumbered");
                out.push(Block::Heading { level, content, anchor, label, numbered });
            }
            NodeValue::List(list) => {
                let start = (list.list_type == ListType::Ordered).then_some(list.start);
                let tight = list.tight;
                drop(data);
                let mut items = Vec::new();
                for child in node.children() {
                    let task = match &child.data.borrow().value {
                        NodeValue::TaskItem(t) => Some(t.symbol.is_some()),
                        _ => None,
                    };
                    items.push(Item { task, blocks: self.blocks(child) });
                }
                out.push(Block::List { start, tight, items });
            }
            NodeValue::CodeBlock(c) => {
                let lang = c.info.split([' ', '{', ',']).next().unwrap_or("").to_string();
                let text = c.literal.strip_suffix('\n').unwrap_or(&c.literal).to_string();
                let info = c.info.clone();
                drop(data);
                match lang.as_str() {
                    "math" => {
                        if let Some(m) = self.math(&text) {
                            let label = m.label.as_deref().and_then(|l| self.define(l));
                            out.push(Block::Equation { typst: m.typst, label, numbered: !m.unnumbered });
                        }
                    }
                    "mermaid" => self.diagram(&info, text, out),
                    "dot" | "graphviz" | "plantuml" => {
                        self.error(
                            "unsupported-diagram",
                            format!("`{lang}` diagrams cannot be rendered offline by Masu"),
                        );
                        self.hint("write it as ```mermaid, include an SVG drawn by its own tool, or use ```text to show the source");
                    }
                    _ => out.push(Block::Code { lang: (!lang.is_empty()).then_some(lang), text }),
                }
            }
            NodeValue::BlockQuote => {
                drop(data);
                let blocks = self.blocks(node);
                out.push(Block::Quote(blocks));
            }
            NodeValue::Alert(a) => {
                let kind = format!("{:?}", a.alert_type).to_ascii_lowercase();
                let title = a.title.clone().unwrap_or_else(|| format!("{:?}", a.alert_type));
                drop(data);
                let blocks = self.blocks(node);
                out.push(Block::Alert { kind, title, blocks });
            }
            NodeValue::Table(t) => {
                let aligns = t
                    .alignments
                    .iter()
                    .map(|a| match a {
                        TableAlignment::Left => Align::Left,
                        TableAlignment::Center => Align::Center,
                        TableAlignment::Right => Align::Right,
                        TableAlignment::None => Align::Auto,
                    })
                    .collect();
                drop(data);
                let mut header = Vec::new();
                let mut rows = Vec::new();
                for row in node.children() {
                    let is_header = matches!(row.data.borrow().value, NodeValue::TableRow(ref r) if r.header);
                    let mut cells = Vec::new();
                    for cell in row.children() {
                        cells.push(self.inlines(cell));
                    }
                    if is_header { header = cells } else { rows.push(cells) }
                }
                out.push(Block::Table { aligns, header, rows, caption: None, label: None });
            }
            NodeValue::ThematicBreak(_) => out.push(Block::Rule),
            NodeValue::HtmlBlock(h) => {
                let literal = h.literal.clone();
                drop(data);
                self.html(&literal, Some(out));
            }
            NodeValue::LinkReferenceDefinition(_) => {}
            other => {
                let name = format!("{other:?}");
                let name = name.split(['(', ' ']).next().unwrap_or("?").to_string();
                drop(data);
                self.error("unsupported-syntax", format!("unsupported Markdown construct: {name}"));
            }
        }
    }

    fn paragraph(&mut self, node: &'a AstNode<'a>, out: &mut Vec<Block>) {
        let children: Vec<_> = node.children().collect();
        // `![caption](file){#fig:x}` alone on its line is a figure.
        if let Some(first) = children.first() {
            let is_image = matches!(first.data.borrow().value, NodeValue::Image(_));
            let rest: Option<String> = children[1..]
                .iter()
                .map(|c| match &c.data.borrow().value {
                    NodeValue::Text(t) => Some(t.to_string()),
                    _ => None,
                })
                .collect();
            if is_image
                && let Some(rest) = rest.filter(|r| {
                    r.trim().is_empty() || (r.trim().starts_with("{#") && r.trim().ends_with('}'))
                })
            {
                let outer = trailing_label(&rest).map(|(_, l)| l.to_string());
                let (id, _, _) = attr(first);
                let caption = self.inlines(first);
                if let Some((asset, width)) = self.image(first) {
                    let label = id.or(outer).and_then(|l| self.define(&l));
                    let alt = plain_text(&caption);
                    let source = FigureSource::Image(asset);
                    out.push(Block::Figure { source, alt, width, caption, label });
                }
                return;
            }
        }

        let mut inlines = self.inlines(node);
        if let [Inline::Text(t)] = inlines.as_slice()
            && matches!(t.trim(), "\\pagebreak" | "\\newpage")
        {
            out.push(Block::PageBreak);
            return;
        }

        // `Figure: caption {#fig:x}` after a diagram.
        if let Some(Inline::Text(first)) = inlines.first()
            && let Some(caption) = first.strip_prefix("Figure:")
            && let Some(Block::Figure { source: FigureSource::Diagram(_), caption: c, label: None, .. }) =
                out.last()
            && c.is_empty()
        {
            inlines[0] = Inline::Text(caption.trim_start().to_string());
            let label = self.caption_label(&mut inlines);
            if let Some(Block::Figure { alt, caption: c, label: l, .. }) = out.last_mut() {
                *alt = plain_text(&inlines);
                *c = inlines;
                *l = label;
            }
            return;
        }

        // `Table: caption {#tbl:x}` (or `: caption`) next to a table.
        if let Some(Inline::Text(first)) = inlines.first() {
            let caption = first.strip_prefix("Table:").or_else(|| first.strip_prefix(": "));
            if let (Some(caption), Some(Block::Table { caption: None, .. })) = (caption, out.last()) {
                let caption = caption.trim_start().to_string();
                inlines[0] = Inline::Text(caption);
                let label = self.caption_label(&mut inlines);
                if let Some(Block::Table { caption: c, label: l, .. }) = out.last_mut() {
                    *c = Some(inlines);
                    *l = label;
                }
                return;
            }
        }

        // A paragraph that is only display math is a numbered equation.
        let display_only = match inlines.as_slice() {
            [Inline::Math { display: true, .. }] => Some(None),
            [Inline::Math { display: true, .. }, Inline::Text(t)]
            | [Inline::Math { display: true, .. }, Inline::SoftBreak, Inline::Text(t)] => {
                trailing_label(t).filter(|(head, _)| head.trim().is_empty()).map(|(_, l)| Some(l.to_string()))
            }
            _ => None,
        };
        if let Some(outer) = display_only {
            // Re-read the source so `\label` and `\nonumber` are honoured.
            let literal = node.children().find_map(|c| match &c.data.borrow().value {
                NodeValue::Math(m) => Some(m.literal.clone()),
                _ => None,
            });
            if let Some(m) = literal.and_then(|l| math::convert(&l).ok()) {
                let label = outer.or(m.label).and_then(|l| self.define(&l));
                out.push(Block::Equation { typst: m.typst, label, numbered: !m.unnumbered });
                return;
            }
        }
        if !inlines.is_empty() {
            out.push(Block::Paragraph(inlines));
        }
    }

    /// Takes a trailing `{#label}` off a caption.
    fn caption_label(&mut self, inlines: &mut [Inline]) -> Option<String> {
        let Some(Inline::Text(last)) = inlines.last_mut() else { return None };
        let (head, id) = trailing_label(last)?;
        let id = id.to_string();
        *last = head.trim_end().to_string();
        self.define(&id)
    }

    /// A ```` ```mermaid {width=60%} ```` block. It is drawn once the theme is known.
    fn diagram(&mut self, info: &str, source: String, out: &mut Vec<Block>) {
        let mut width = None;
        let attributes = info.trim_start_matches("mermaid").trim();
        let attributes = attributes.trim_start_matches(['{', ',']).trim_end_matches('}');
        for pair in attributes.split([' ', ',']).filter(|p| !p.is_empty()) {
            match pair.split_once('=') {
                Some(("width", value)) => {
                    let value = value.trim_matches('"');
                    if valid_width(value) {
                        width = Some(value.to_string());
                    } else {
                        self.error(
                            "invalid-width",
                            format!("invalid diagram width `{value}` (use %, cm, mm, pt, in or em)"),
                        );
                    }
                }
                _ => self.warn("unknown-attribute", format!("diagram attribute `{pair}` is ignored")),
            }
        }
        if source.len() > diagram::MAX_SOURCE || self.diagrams.len() >= diagram::MAX_DIAGRAMS {
            self.error("resource-limit", "diagram is too long, or there are too many diagrams");
            return;
        }
        if let Some(what) = diagram::unsupported_feature(&source) {
            self.error("unsupported-diagram", what);
            self.hint("use a text label, or include a finished SVG as an image");
            return;
        }
        if source.lines().any(|l| l.trim_start().starts_with("click ")) {
            self.warn("diagram-link-ignored", "`click` actions in diagrams do not work in the PDF");
        }
        let index = self.diagrams.len();
        self.diagrams.push(Diagram { source, line: self.line });
        out.push(Block::Figure {
            source: FigureSource::Diagram(index),
            alt: "diagram".into(),
            width,
            caption: Vec::new(),
            label: None,
        });
    }

    fn image(&mut self, node: &'a AstNode<'a>) -> Option<(usize, Option<String>)> {
        let url = match &node.data.borrow().value {
            NodeValue::Image(l) => l.url.clone(),
            _ => return None,
        };
        let (_, _, pairs) = attr(node);
        let width = pairs.iter().find(|(k, _)| k == "width").map(|(_, v)| v.clone());
        for (key, _) in pairs.iter().filter(|(k, _)| k != "width") {
            self.warn("unknown-attribute", format!("image attribute `{key}` is ignored"));
        }
        if let Some(w) = width.as_deref().filter(|w| !valid_width(w)) {
            self.error("invalid-width", format!("invalid image width `{w}` (use %, cm, mm, pt, in or em)"));
        }
        if url.contains("://") || url.starts_with("//") || url.starts_with("data:") {
            self.error(
                "remote-image",
                format!(
                    "only local image files are allowed, got `{}`",
                    url.chars().take(60).collect::<String>()
                ),
            );
            self.hint("download the image into the project and reference it by relative path");
            return None;
        }
        let decoded = percent_decode(&url);
        let path = match sandbox::resolve(self.cx.root, self.cx.base, &decoded) {
            Ok(p) => p,
            Err(e) => {
                let d = &e.diagnostics[0];
                let (code, message) = (d.code.clone(), d.message.clone());
                self.error(&code, message);
                return None;
            }
        };
        if let Some(&id) = self.asset_ids.get(&path) {
            return Some((id, width));
        }
        let extension = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
        if !["png", "jpg", "jpeg", "gif", "svg", "webp"].contains(&extension.as_str()) {
            self.error(
                "unsupported-image",
                format!("`{decoded}`: supported image types are PNG, JPEG, GIF, SVG and WebP"),
            );
            return None;
        }
        let data = match sandbox::read_limited(&path, sandbox::MAX_ASSET) {
            Ok(d) => d,
            Err(e) => {
                let m = e.diagnostics[0].message.clone();
                self.error("resource-limit", m);
                return None;
            }
        };
        self.total_asset_bytes += data.len() as u64;
        if self.total_asset_bytes > sandbox::MAX_TOTAL_ASSETS {
            self.error("resource-limit", "images exceed the total size limit");
            return None;
        }
        if extension != "svg" {
            match imagesize::blob_size(&data) {
                Ok(s) if s.width.saturating_mul(s.height) <= sandbox::MAX_PIXELS => {}
                Ok(s) => {
                    self.error(
                        "resource-limit",
                        format!("`{decoded}` is {}x{} pixels, above the limit", s.width, s.height),
                    );
                    return None;
                }
                Err(_) => {
                    self.error("invalid-image", format!("`{decoded}` is not a readable image"));
                    return None;
                }
            }
        }
        let id = self.assets.len();
        self.assets.push(Asset {
            path: sandbox::relative(self.cx.root, &path),
            extension,
            data: Arc::new(data),
        });
        self.asset_ids.insert(path, id);
        Some((id, width))
    }

    fn inlines(&mut self, parent: &'a AstNode<'a>) -> Vec<Inline> {
        let mut out = Vec::new();
        let mut text = String::new();
        self.depth += 1;
        if self.depth > MAX_NESTING {
            self.error("resource-limit", "document is nested too deeply");
        } else {
            for node in parent.children() {
                let line = node.data.borrow().sourcepos.start.line;
                if let NodeValue::Text(t) = &node.data.borrow().value {
                    // Comrak may split text around brackets; rejoin before scanning.
                    if text.is_empty() {
                        self.line = line;
                    }
                    text.push_str(t);
                    continue;
                }
                self.flush(&mut text, &mut out);
                self.line = line;
                self.inline(node, &mut out);
            }
            self.flush(&mut text, &mut out);
        }
        self.depth -= 1;
        out
    }

    /// Find citations and cross references in a run of text.
    fn flush(&mut self, text: &mut String, out: &mut Vec<Inline>) {
        if text.is_empty() {
            return;
        }
        let s = std::mem::take(text);
        if s.contains("[^") {
            self.warn(
                "missing-footnote",
                "`[^...]` has no matching footnote definition and is shown literally",
            );
        }
        let mut plain = String::new();
        let mut i = 0;
        while i < s.len() {
            let rest = &s[i..];
            if rest.starts_with('[')
                && let Some(end) = rest.find(']')
                && let Some(items) = self.bracket(&rest[1..end])
            {
                if !plain.is_empty() {
                    out.push(Inline::Text(std::mem::take(&mut plain)));
                }
                out.extend(items);
                i += end + 1;
                continue;
            }
            let boundary = !s[..i]
                .chars()
                .next_back()
                .is_some_and(|c| c.is_ascii_alphanumeric() || "._-@\\".contains(c));
            if rest.starts_with('@')
                && boundary
                && let Some(key) = read_key(rest, true)
            {
                let found = if is_ref(key) {
                    self.refs.push((key.to_string(), self.line));
                    Some(Inline::Ref { label: key.to_string() })
                } else if self.cx.bib_keys.is_some_and(|k| k.contains(key)) {
                    Some(Inline::Cite { key: key.to_string(), supplement: None, prose: true })
                } else {
                    None
                };
                if let Some(found) = found {
                    if !plain.is_empty() {
                        out.push(Inline::Text(std::mem::take(&mut plain)));
                    }
                    out.push(found);
                    i += key.len() + 1;
                    continue;
                }
            }
            let c = rest.chars().next().expect("in bounds");
            plain.push(c);
            i += c.len_utf8();
        }
        if !plain.is_empty() {
            out.push(Inline::Text(plain));
        }
    }

    /// `[@a; @b, p. 3]` or `[@fig:x]`. `None` means "ordinary text".
    fn bracket(&mut self, inner: &str) -> Option<Vec<Inline>> {
        let parts: Vec<&str> = inner.split(';').map(str::trim).collect();
        if !parts.iter().all(|p| p.starts_with('@')) {
            let known = |p: &str| {
                p.find('@')
                    .and_then(|i| read_key(&p[i..], false))
                    .is_some_and(|k| self.cx.bib_keys.is_some_and(|b| b.contains(k)))
            };
            if parts.iter().any(|p| !p.starts_with('@') && known(p) && !p.contains("\\@")) {
                self.error(
                    "unsupported-citation",
                    format!("citation prefixes are not supported: `[{inner}]`"),
                );
                self.hint("move the words before the citation: `see [@key]`");
                return Some(vec![Inline::Text(format!("[{inner}]"))]);
            }
            return None;
        }
        let mut out = Vec::new();
        for part in parts {
            let key = read_key(part, false)?;
            let tail = part[key.len() + 1..].trim();
            let supplement = match tail.strip_prefix(',') {
                Some(s) => Some(s.trim().to_string()),
                None if tail.is_empty() => None,
                None => return None,
            };
            if is_ref(key) {
                self.refs.push((key.to_string(), self.line));
                out.push(Inline::Ref { label: key.to_string() });
                continue;
            }
            match self.cx.bib_keys {
                Some(keys) if keys.contains(key) => {}
                Some(_) => {
                    self.error("missing-citation", format!("citation `@{key}` is not in the bibliography"));
                }
                None => {
                    self.error(
                        "missing-bibliography",
                        format!("citation `@{key}` used but no bibliography is configured"),
                    );
                    self.hint("set `bibliography: references.bib` in front matter or `[bibliography] source` in masu.toml");
                }
            }
            out.push(Inline::Cite { key: key.to_string(), supplement, prose: false });
        }
        Some(out)
    }

    fn inline(&mut self, node: &'a AstNode<'a>, out: &mut Vec<Inline>) {
        let value = node.data.borrow().value.clone();
        match value {
            NodeValue::SoftBreak => out.push(Inline::SoftBreak),
            NodeValue::LineBreak => out.push(Inline::HardBreak),
            NodeValue::Code(c) => out.push(Inline::Code(c.literal)),
            NodeValue::Emph(_) => out.push(Inline::Emph(self.inlines(node))),
            NodeValue::Strong(_) => out.push(Inline::Strong(self.inlines(node))),
            NodeValue::Strikethrough(_) => out.push(Inline::Strike(self.inlines(node))),
            NodeValue::Escaped => out.extend(self.inlines(node)),
            NodeValue::Math(m) => {
                if let Some(c) = self.math(&m.literal) {
                    if c.label.is_some() && !m.display_math {
                        self.error("math", "`\\label` is only allowed in display math");
                    }
                    out.push(Inline::Math { typst: c.typst, display: m.display_math });
                }
            }
            NodeValue::Link(link) => {
                let content = self.inlines(node);
                let url = link.url;
                if let Some(anchor) = url.strip_prefix('#') {
                    let anchor = percent_decode(anchor);
                    self.anchors.push((anchor.clone(), self.line));
                    out.push(Inline::Link { target: LinkTarget::Label(anchor), content });
                    return;
                }
                let scheme = url.split_once(':').map(|(s, _)| s.to_ascii_lowercase());
                match scheme.as_deref() {
                    None | Some("http" | "https" | "mailto" | "tel") if !url.is_empty() => {
                        out.push(Inline::Link { target: LinkTarget::Url(url), content })
                    }
                    _ => {
                        self.error(
                            "unsafe-link",
                            format!(
                                "link target `{}` is not allowed",
                                url.chars().take(60).collect::<String>()
                            ),
                        );
                        out.extend(content);
                    }
                }
            }
            NodeValue::Image(_) => {
                let alt = plain_text(&self.inlines(node));
                if let Some((asset, width)) = self.image(node) {
                    out.push(Inline::Image { asset, alt, width });
                }
            }
            NodeValue::FootnoteReference(r) => {
                if self.footnote_stack.contains(&r.name) {
                    self.error("recursive-footnote", format!("footnote `{}` refers to itself", r.name));
                    return;
                }
                let Some(def) = self.footnotes.get(&r.name).copied() else {
                    self.error("missing-footnote", format!("footnote `{}` is not defined", r.name));
                    return;
                };
                self.used_footnotes.insert(r.name.clone());
                self.footnote_stack.push(r.name.clone());
                let line = self.line;
                let blocks = self.blocks(def);
                self.line = line;
                self.footnote_stack.pop();
                out.push(Inline::Footnote(blocks));
            }
            NodeValue::HtmlInline(h) => {
                let t = h.trim().to_ascii_lowercase();
                if matches!(t.as_str(), "<br>" | "<br/>" | "<br />") {
                    out.push(Inline::HardBreak);
                } else {
                    self.html(&h, None);
                }
            }
            other => {
                let name = format!("{other:?}");
                self.error(
                    "unsupported-syntax",
                    format!(
                        "unsupported Markdown construct: {}",
                        name.split(['(', ' ']).next().unwrap_or("?")
                    ),
                );
            }
        }
    }
}

fn walk<'a>(node: &'a AstNode<'a>, footnotes: &mut BTreeMap<String, &'a AstNode<'a>>) {
    // Iterative: the tree depth is controlled by the input.
    for d in node.descendants() {
        if let NodeValue::FootnoteDefinition(f) = &d.data.borrow().value {
            footnotes.insert(f.name.clone(), d);
        }
    }
}

/// Give every linked heading a label and record `anchor -> label`.
fn finish_anchors(blocks: &mut [Block], wanted: &BTreeSet<String>, found: &mut BTreeMap<String, String>) {
    for block in blocks {
        match block {
            Block::Heading { anchor, label, .. } if wanted.contains(anchor.as_str()) => {
                let label = label.get_or_insert_with(|| format!("anchor:{anchor}"));
                found.insert(anchor.clone(), label.clone());
            }
            Block::Quote(b) | Block::Alert { blocks: b, .. } => finish_anchors(b, wanted, found),
            Block::List { items, .. } => {
                for item in items {
                    finish_anchors(&mut item.blocks, wanted, found);
                }
            }
            _ => {}
        }
    }
}

pub fn parse(markdown: &str, cx: &Context) -> Parsed {
    let arena = comrak::Arena::new();
    let root = comrak::parse_document(&arena, markdown, &options());
    let mut footnotes = BTreeMap::new();
    walk(root, &mut footnotes);
    let mut b = Builder {
        cx,
        diagnostics: Vec::new(),
        assets: Vec::new(),
        asset_ids: HashMap::new(),
        total_asset_bytes: 0,
        diagrams: Vec::new(),
        footnotes,
        used_footnotes: BTreeSet::new(),
        footnote_stack: Vec::new(),
        labels: BTreeMap::new(),
        refs: Vec::new(),
        slugs: HashMap::new(),
        anchors: Vec::new(),
        first_heading: None,
        depth: 0,
        line: 0,
    };
    let mut blocks = b.blocks(root);

    for (name, node) in b.footnotes.clone() {
        if !b.used_footnotes.contains(&name) {
            b.line = node.data.borrow().sourcepos.start.line;
            b.warn("unused-footnote", format!("footnote `{name}` is never referenced and will not appear"));
        }
    }
    for (label, line) in std::mem::take(&mut b.refs) {
        if !b.labels.contains_key(&label) {
            b.line = line;
            b.error("missing-reference", format!("no element is labelled `{label}`"));
        }
    }
    let wanted: BTreeSet<String> = b.anchors.iter().map(|(a, _)| a.clone()).collect();
    let mut found = BTreeMap::new();
    finish_anchors(&mut blocks, &wanted, &mut found);
    for (anchor, line) in std::mem::take(&mut b.anchors) {
        if !found.contains_key(&anchor) && !b.labels.contains_key(&anchor) {
            b.line = line;
            b.error("missing-reference", format!("link target `#{anchor}` does not exist"));
        }
    }
    // Point `#slug` links at the label of their heading.
    retarget(&mut blocks, &found);

    Parsed {
        document: Document { blocks, assets: b.assets, diagrams: b.diagrams, first_heading: b.first_heading },
        diagnostics: b.diagnostics,
    }
}

fn retarget(blocks: &mut [Block], anchors: &BTreeMap<String, String>) {
    fn inl(list: &mut [Inline], anchors: &BTreeMap<String, String>) {
        for i in list {
            match i {
                Inline::Link { target, content } => {
                    if let LinkTarget::Label(l) = target
                        && let Some(label) = anchors.get(l.as_str())
                    {
                        l.clone_from(label);
                    }
                    inl(content, anchors);
                }
                Inline::Emph(c) | Inline::Strong(c) | Inline::Strike(c) => inl(c, anchors),
                Inline::Footnote(b) => retarget(b, anchors),
                _ => {}
            }
        }
    }
    for block in blocks {
        match block {
            Block::Paragraph(i) | Block::Heading { content: i, .. } => inl(i, anchors),
            Block::Quote(b) | Block::Alert { blocks: b, .. } => retarget(b, anchors),
            Block::List { items, .. } => items.iter_mut().for_each(|i| retarget(&mut i.blocks, anchors)),
            Block::Table { header, rows, caption, .. } => {
                header.iter_mut().for_each(|c| inl(c, anchors));
                rows.iter_mut().flatten().for_each(|c| inl(c, anchors));
                if let Some(c) = caption {
                    inl(c, anchors);
                }
            }
            Block::Figure { caption, .. } => inl(caption, anchors),
            _ => {}
        }
    }
}
