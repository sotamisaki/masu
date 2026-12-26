//! The single compilation pipeline behind every interface.

use crate::config::{self, CONFIG_FILE, Settings};
use crate::diag::{Diagnostic, Error, ErrorKind, Result, Severity};
use crate::emit::{Emitter, string};
use crate::ir::Block;
use crate::manifest::*;
use crate::{VERSION, diagram, fonts, parse, sandbox, theme, world::MemoryWorld};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use typst::foundations::Repr;
use typst::foundations::{Bytes, Datetime, Smart};
use typst::introspection::{Introspector, MetadataElem};
use typst::layout::{Frame, FrameItem, Point};

const MAX_PAGES: usize = 5000;

/// What to compile. Everything not given comes from the project files.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Request {
    /// Markdown file. Defaults to `[document] source` in `masu.toml`.
    pub source: Option<PathBuf>,
    /// Markdown text instead of a file; images resolve against `root` or `.`.
    pub markdown: Option<String>,
    /// Configuration file; by default the nearest `masu.toml` is used.
    pub config: Option<PathBuf>,
    /// Directory outside which no resource may be read.
    pub root: Option<PathBuf>,
    /// Highest-precedence settings. Relative paths are relative to the current directory.
    #[serde(default)]
    pub overrides: Settings,
    /// Additional font directories inside the root.
    #[serde(default)]
    pub font_dirs: Vec<PathBuf>,
    /// Unix time used as the document timestamp when the document has no date.
    pub source_date_epoch: Option<i64>,
}

pub struct Output {
    pub pdf: Vec<u8>,
    pub pages: usize,
    pub warnings: Vec<Diagnostic>,
    /// Complete except for the output file name.
    pub manifest: Manifest,
    /// Canonical project root.
    pub root: PathBuf,
    /// Output path requested by `masu.toml`, validated to lie in the root.
    pub configured_output: Option<PathBuf>,
    pub configured_manifest: Option<bool>,
    pub source: Option<PathBuf>,
}

fn find_config(start: &Path) -> Option<PathBuf> {
    start.ancestors().map(|d| d.join(CONFIG_FILE)).find(|p| p.is_file())
}

/// Make path-valued settings absolute relative to the layer that declared them.
fn anchor(settings: &mut Settings, base: &Path) {
    let join = |v: &mut String| *v = base.join(&*v).to_string_lossy().into_owned();
    if let Some(v) = &mut settings.bibliography {
        join(v);
    }
    if let Some(v) = settings.citation_style.as_mut().filter(|v| v.ends_with(".csl")) {
        join(v);
    }
    if let Some(v) = settings.theme.as_mut().filter(|v| !theme::list().iter().any(|t| &t.name == *v))
        && (v.contains(['/', '\\']) || base.join(&*v).is_dir())
    {
        join(v);
    }
}

fn inside(root: &Path, path: &str) -> Result<PathBuf> {
    let real = std::fs::canonicalize(path)
        .map_err(|_| Error::document("missing-file", format!("{path} does not exist")))?;
    if !real.starts_with(root) {
        return Err(Error::document("path-denied", format!("{path} is outside the project root")));
    }
    Ok(real)
}

fn usage(message: impl Into<String>) -> Error {
    Error::usage("invalid-setting", message)
}

fn length(value: &str, what: &str) -> Result<String> {
    let v = value.trim();
    let ok = ["mm", "cm", "pt", "in", "em"].iter().any(|u| {
        v.strip_suffix(u)
            .and_then(|n| n.parse::<f64>().ok())
            .is_some_and(|n| n.is_finite() && (0.0..=1000.0).contains(&n))
    });
    ok.then(|| v.to_string())
        .ok_or_else(|| usage(format!("{what}: `{value}` is not a length such as 25mm or 10.5pt")))
}

/// A length already accepted by [`length`], in points. `em` is taken against
/// Typst's default text size.
fn points(value: &str) -> f64 {
    let v = value.trim();
    [("mm", 72.0 / 25.4), ("cm", 72.0 / 2.54), ("pt", 1.0), ("in", 72.0), ("em", 11.0)]
        .iter()
        .find_map(|(unit, factor)| Some(v.strip_suffix(unit)?.parse::<f64>().ok()? * factor))
        .unwrap_or(10.5)
}

/// CSS-like margin shorthand: one to four lengths.
fn margin(value: &str) -> Result<String> {
    let parts: Vec<String> = value.split_whitespace().map(|p| length(p, "margin")).collect::<Result<_>>()?;
    let [t, r, b, l] = match parts.as_slice() {
        [a] => [a, a, a, a],
        [a, b] => [a, b, a, b],
        [a, b, c] => [a, b, c, b],
        [a, b, c, d] => [a, b, c, d],
        _ => return Err(usage("margin takes one to four lengths")),
    };
    Ok(format!("(top: {t}, right: {r}, bottom: {b}, left: {l})"))
}

fn color(value: &str, what: &str) -> Result<String> {
    let hex = value.strip_prefix('#').unwrap_or("");
    if matches!(hex.len(), 3 | 6) && hex.chars().all(|c| c.is_ascii_hexdigit()) {
        Ok(string(value))
    } else {
        Err(usage(format!("{what}: `{value}` is not a colour such as #1a3f6f")))
    }
}

fn parse_date(s: &str) -> Option<Datetime> {
    let p: Vec<&str> = s.split('-').collect();
    match p.as_slice() {
        [y, m, d] if y.len() == 4 => Datetime::from_ymd(y.parse().ok()?, m.parse().ok()?, d.parse().ok()?),
        _ => None,
    }
}

/// Civil date and time (UTC) from a Unix timestamp.
fn from_epoch(epoch: i64) -> Option<Datetime> {
    let (days, secs) = (epoch.div_euclid(86_400), epoch.rem_euclid(86_400));
    let z = days.checked_add(719_468)?;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    Datetime::from_ymd_hms(
        i32::try_from(year).ok()?,
        month as u8,
        day as u8,
        (secs / 3600) as u8,
        (secs % 3600 / 60) as u8,
        (secs % 60) as u8,
    )
}

/// ISO 7064 mod 11-2 check digit used by ORCID.
fn valid_orcid(s: &str) -> bool {
    let chars: Vec<char> = s.chars().filter(|c| *c != '-').collect();
    if s.len() != 19 || chars.len() != 16 {
        return false;
    }
    let mut total = 0;
    for c in &chars[..15] {
        let Some(d) = c.to_digit(10) else { return false };
        total = (total + d) * 2;
    }
    let check = (12 - total % 11) % 11;
    chars[15] == if check == 10 { 'X' } else { char::from_digit(check, 10).unwrap_or('?') }
}

fn array(items: impl IntoIterator<Item = String>) -> String {
    let mut s = String::from("(");
    for i in items {
        s.push_str(&i);
        s.push(',');
    }
    s.push(')');
    s
}

/// Unset: the theme decides from the kind and length of the document.
fn auto() -> String {
    "auto".into()
}

/// A header or footer template; an empty string turns the theme's own off.
fn running(template: &Option<String>) -> String {
    match template.as_deref() {
        None => auto(),
        Some("") => "none".into(),
        Some(t) => string(t),
    }
}

fn opt(value: &Option<String>) -> String {
    value.as_deref().map_or("none".into(), string)
}

fn bib_keys(path: &Path, data: &[u8]) -> Result<BTreeSet<String>> {
    let name = path.display();
    let text = std::str::from_utf8(data)
        .map_err(|_| Error::document("invalid-bibliography", format!("{name} is not UTF-8")))?;
    let yaml = path.extension().is_some_and(|e| e == "yml" || e == "yaml");
    let library = if yaml {
        hayagriva::io::from_yaml_str(text).map_err(|e| e.to_string())
    } else {
        hayagriva::io::from_biblatex_str(text)
            .map_err(|e| e.iter().map(ToString::to_string).collect::<Vec<_>>().join("; "))
    }
    .map_err(|e| Error::document("invalid-bibliography", format!("{name}: {e}")))?;
    Ok(library.keys().map(str::to_string).collect())
}

/// Characters no loaded font can draw would silently vanish; refuse instead.
type Typeset = typst::diag::Warned<typst::diag::SourceResult<typst_layout::PagedDocument>>;

/// The smallest size, in points, a diagram label may print at.
const MIN_LABEL_PT: f64 = 7.5;
/// How far under it a size may come out and still count as 7.5pt: sizes are
/// reckoned from widths written to hundredths of a point, and reported to the
/// same, so anything that would be shown as under 7.50pt is under it.
const LABEL_TOLERANCE_PT: f64 = 0.005;

/// Compile, then balance the columns of the last page: a full-width spacer at
/// its foot is made as tall as it can be without adding a page. The search
/// works in whole points, so it is as deterministic as typesetting itself.
fn typeset(
    mut files: BTreeMap<String, Bytes>,
    fonts: Vec<typst::text::Font>,
    timestamp: Option<Datetime>,
    config: &str,
    columns: usize,
) -> Typeset {
    let mut tail = 0;
    files.insert("/config.typ".into(), Bytes::from_string(""));
    // One world for every pass: only the two settings below differ.
    let mut world = MemoryWorld::new(std::mem::take(&mut files), fonts, timestamp);
    // How often the document was laid out, for `scripts/bench.py`.
    let mut passes = Passes::default();
    let mut run = |spacer: u32, tail: usize| {
        passes.all += 1;
        passes.balancing += u32::from(spacer > 0);
        let config = format!("{config}#let balance = {spacer}pt\n#let tail-break = {tail}\n");
        world.set_file("/config.typ", Bytes::from_string(config));
        typst::compile::<typst_layout::PagedDocument>(&world)
    };
    let mut best = run(0, tail);
    let Ok(document) = &best.output else { return best };
    let original = Quality::of(document);
    // A few lines alone on the last page: once more, with their section moved
    // there whole.
    if let Some(Some(heading)) = marked(document, "masu-short-tail").first() {
        let attempt = run(0, *heading);
        if attempt.output.as_ref().is_ok_and(|d| Quality::of(d).no_worse_than(&original)) {
            (tail, best) = (*heading, attempt);
        }
    }
    let Ok(document) = &best.output else { return best };
    let Some(last) = document.pages().last() else { return best };
    if columns < 2 || original.pages > MAX_PAGES {
        return best;
    }
    // Balancing takes room away, and an image given less room than it needs is
    // made smaller, down to nothing.
    let unbalanced = Quality::of(document);
    let height = last.frame.height().to_pt() as u32;
    let guess = balancing_guess(&last.frame, columns);
    largest(height, guess, |spacer| {
        let attempt = run(spacer, tail);
        let fits = attempt.output.as_ref().is_ok_and(|d| Quality::of(d).no_worse_than(&unbalanced));
        if fits {
            best = attempt;
        }
        fits
    });
    best
}

/// Layout passes of one `typeset`, reported on stderr when `MASU_TRACE` is set.
/// It reads nothing back, so the pages are the same either way.
#[derive(Default)]
struct Passes {
    all: u32,
    balancing: u32,
}

impl Drop for Passes {
    fn drop(&mut self) {
        if std::env::var_os("MASU_TRACE").is_some() {
            eprintln!("masu-trace: layouts={} balancing={}", self.all, self.balancing);
        }
    }
}

/// The largest number under `limit` that `fits`, taking 0 to fit, `limit` not
/// to, and everything under one that fits to fit as well. It looks near
/// `guess` first, in widening steps, and then halves what is left.
fn largest(limit: u32, guess: u32, mut fits: impl FnMut(u32) -> bool) -> u32 {
    let (mut low, mut high) = (0, limit);
    let mut step = 8;
    let mut probe = guess.clamp(1, limit.saturating_sub(1).max(1));
    // Which side of the guess the answer is on is not known until it is tried.
    let mut up = None;
    while low + 1 < high {
        let fit = fits(probe);
        if fit {
            low = probe;
        } else {
            high = probe;
        }
        if low + 1 >= high {
            break;
        }
        let towards = *up.get_or_insert(fit);
        probe = if fit != towards {
            // Both sides are known.
            step = u32::MAX;
            u32::midpoint(low, high)
        } else if fit {
            low.saturating_add(step)
        } else {
            high.saturating_sub(step)
        };
        if probe <= low || probe >= high {
            step = u32::MAX;
            probe = u32::midpoint(low, high);
        }
        step = step.saturating_mul(2);
    }
    low
}

/// The guess below tends to take a little too much.
const GUESS_MARGIN_PT: f64 = 16.0;

/// About the room that would have to be taken from the foot of the last page
/// for its columns to come out even: what is free once their text is shared
/// out. Only where the search starts; the layout decides.
fn balancing_guess(page: &Frame, columns: usize) -> u32 {
    fn walk(frame: &Frame, at: Point, found: &mut Vec<Point>) {
        for (position, item) in frame.items() {
            let position = at + *position;
            match item {
                FrameItem::Group(group) => walk(&group.frame, position, found),
                FrameItem::Text(_) | FrameItem::Image(..) | FrameItem::Shape(..) => found.push(position),
                _ => {}
            }
        }
    }
    let mut found = Vec::new();
    walk(page, Point::zero(), &mut found);
    let (width, height) = (page.width().to_pt(), page.height().to_pt());
    let Some(top) = found.iter().map(|p| p.y.to_pt()).min_by(f64::total_cmp) else { return 0 };
    // What lies as far down as the top margin reaches is the page number.
    let mut feet = vec![top; columns];
    for point in found.iter().filter(|p| p.y.to_pt() < height - top) {
        let column = ((point.x.to_pt() / width * columns as f64) as usize).min(columns - 1);
        feet[column] = feet[column].max(point.y.to_pt());
    }
    let used: f64 = feet.iter().map(|foot| foot - top).sum();
    (height - 2.0 * top - used / columns as f64 - GUESS_MARGIN_PT).max(0.0) as u32
}

/// What laying a document out again must not make worse, element by element:
/// one thing getting better does not make up for another getting worse.
#[derive(Default)]
struct Quality {
    pages: usize,
    /// Every image with its size in thousandths of a point, sorted, so that
    /// rounding is no change and neither is another order on the page.
    images: Vec<(u128, i64, i64)>,
    /// What did not fit: the mark left and the element it names.
    misfits: Vec<(&'static str, String)>,
    /// Diagrams whose labels print too small, with that size in hundredths.
    small: BTreeMap<usize, usize>,
}

impl Quality {
    fn of(document: &typst_layout::PagedDocument) -> Self {
        fn walk(frame: &Frame, images: &mut Vec<(u128, i64, i64)>) {
            for (_, item) in frame.items() {
                match item {
                    FrameItem::Group(group) => walk(&group.frame, images),
                    FrameItem::Image(image, size, _) => images.push((
                        typst::utils::hash128(image),
                        (size.x.to_pt() * 1000.0) as i64,
                        (size.y.to_pt() * 1000.0) as i64,
                    )),
                    _ => {}
                }
            }
        }
        let mut images = Vec::new();
        for page in document.pages() {
            walk(&page.frame, &mut images);
        }
        images.sort_unstable();
        let mut misfits = Vec::new();
        for label in ["masu-wide-equation", "masu-table-split", "masu-table-wide", "masu-code-wrapped"] {
            misfits.extend(mark_values(document, label).into_iter().map(|v| (label, v)));
        }
        misfits.sort_unstable();
        let small = marked(document, "masu-small-diagram")
            .into_iter()
            .flatten()
            .map(|mark| (mark / 10_000, mark % 10_000))
            .collect();
        Self { pages: document.pages().len(), images, misfits, small }
    }

    fn no_worse_than(&self, before: &Self) -> bool {
        // Both lists are sorted: each misfit now must have been one before.
        let mut old = before.misfits.iter();
        self.pages == before.pages
            && self.images == before.images
            && self.misfits.iter().all(|new| old.any(|o| o == new))
            && self.small.iter().all(|(key, size)| before.small.get(key).is_some_and(|old| old <= size))
    }
}

/// How many level-1 headings there are, wherever they stand.
fn top_headings(blocks: &[Block]) -> usize {
    blocks
        .iter()
        .map(|b| match b {
            Block::Heading { level, .. } => usize::from(*level == 1),
            Block::Quote(b) | Block::Alert { blocks: b, .. } => top_headings(b),
            Block::List { items, .. } => items.iter().map(|i| top_headings(&i.blocks)).sum(),
            _ => 0,
        })
        .sum()
}

/// What the marks left under `label` carry, written out.
fn mark_values(document: &typst_layout::PagedDocument, label: &str) -> Vec<String> {
    document
        .introspector()
        .query_labelled()
        .iter()
        .filter(|c| c.label().is_some_and(|l| l.resolve().as_str() == label))
        .filter_map(|c| c.to_packed::<MetadataElem>().map(|m| m.value.repr().to_string()))
        .collect()
}

/// The invisible marks the theme left under `label`, each with the number it
/// carries, if it carries one.
fn marked(document: &typst_layout::PagedDocument, label: &str) -> Vec<Option<usize>> {
    document
        .introspector()
        .query_labelled()
        .iter()
        .filter(|c| c.label().is_some_and(|l| l.resolve().as_str() == label))
        .map(|c| c.to_packed::<MetadataElem>().and_then(|m| m.value.clone().cast::<i64>().ok()))
        .map(|n| n.and_then(|n| usize::try_from(n).ok()))
        .collect()
}

fn check_glyphs(texts: &[&str], files: &[fonts::FontFile]) -> Result<()> {
    let mut chars: BTreeSet<char> = texts.iter().flat_map(|t| t.chars()).collect();
    chars.retain(|c| {
        !c.is_ascii() && !c.is_whitespace() && !c.is_control()
            && !matches!(c, '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{fe00}'..='\u{fe0f}' | '\u{feff}' | '\u{e0100}'..='\u{e01ef}')
    });
    let missing: Vec<String> = chars
        .into_iter()
        .filter(|&c| !files.iter().flat_map(|f| &f.fonts).any(|f| f.info().coverage.contains(c as u32)))
        .take(20)
        .map(|c| format!("`{c}` (U+{:04X})", c as u32))
        .collect();
    if missing.is_empty() {
        return Ok(());
    }
    Err(Error::new(
        ErrorKind::Document,
        Diagnostic::error("missing-glyph", format!("no available font can draw {}", missing.join(", ")))
            .hint("add a font containing these characters to a directory listed in `[build] font_dirs`"),
    ))
}

fn typst_message(d: &typst::diag::SourceDiagnostic) -> String {
    let hints: Vec<String> = d.hints.iter().map(|h| h.v.to_string()).collect();
    if hints.is_empty() { d.message.to_string() } else { format!("{} ({})", d.message, hints.join("; ")) }
}

pub fn compile(request: &Request) -> Result<Output> {
    // A defect in a dependency must not take down a long-running host.
    let result = std::panic::catch_unwind(|| compile_inner(request)).unwrap_or_else(|_| {
        Err(Error::document("internal", "the typesetting engine failed unexpectedly on this document"))
    });
    // Keep long-running processes from accumulating memoised layout.
    comemo::evict(0);
    result
}

fn compile_inner(request: &Request) -> Result<Output> {
    let mut warnings = Vec::new();
    let cwd = std::env::current_dir().map_err(|e| Error::io(e.to_string()))?;

    // --- locate project -------------------------------------------------
    let source_hint = match &request.source {
        Some(p) => Some(sandbox::canonical(p)?),
        None => None,
    };
    let start = match &source_hint {
        Some(s) => s.parent().unwrap_or(s).to_path_buf(),
        None => sandbox::canonical(request.root.as_deref().unwrap_or(&cwd))?,
    };
    let config_path = match &request.config {
        Some(p) => Some(sandbox::canonical(p)?),
        None => match &request.root {
            // An explicit root also bounds the search for the project file.
            Some(r) => {
                let r = sandbox::canonical(r)?;
                find_config(&start).filter(|c| c.starts_with(&r))
            }
            None => find_config(&start),
        },
    };
    let root = sandbox::canonical(&match (&request.root, &config_path) {
        (Some(r), _) => r.clone(),
        (None, Some(c)) if c.parent().is_some_and(|d| start.starts_with(d)) => {
            c.parent().expect("checked").to_path_buf()
        }
        _ => start.clone(),
    })?;
    let rel = |p: &Path| sandbox::relative(&root, p);

    let mut sources = Vec::new();
    let mut project = config::ProjectConfig::default();
    let mut config_dir = root.clone();
    if let Some(path) = &config_path {
        let data = sandbox::read_limited(path, 1024 * 1024)?;
        let text =
            String::from_utf8(data.clone()).map_err(|_| usage(format!("{} is not UTF-8", path.display())))?;
        project = config::parse_config(&text, &rel(path), &mut warnings)?;
        config_dir = path.parent().unwrap_or(&root).to_path_buf();
        sources.push(FileHash::new(rel(path), &data));
    }

    // --- source ---------------------------------------------------------
    let source_path = match (&source_hint, &request.markdown, &project.source) {
        (Some(p), _, _) => Some(p.clone()),
        (None, Some(_), _) => None,
        (None, None, Some(s)) => Some(inside(&root, &config_dir.join(s).to_string_lossy())?),
        (None, None, None) => {
            return Err(usage(format!(
                "no input: pass a Markdown file or set `[document] source` in {CONFIG_FILE}"
            )));
        }
    };
    let (markdown, file_name) = match (&source_path, &request.markdown) {
        (Some(path), _) => {
            if !path.starts_with(&root) {
                return Err(Error::document("path-denied", "the source file is outside the project root"));
            }
            let data = sandbox::read_limited(path, sandbox::MAX_SOURCE)?;
            let text = String::from_utf8(data)
                .map_err(|_| Error::document("encoding", format!("{} is not UTF-8", path.display())))?;
            (text, rel(path))
        }
        (None, Some(text)) => {
            if text.len() as u64 > sandbox::MAX_SOURCE {
                return Err(Error::document("resource-limit", "source is too large"));
            }
            (text.clone(), "<input>".to_string())
        }
        (None, None) => unreachable!("handled above"),
    };
    // Line endings and a BOM must not change the result.
    let markdown = markdown.trim_start_matches('\u{feff}').replace("\r\n", "\n");
    sources.push(FileHash::new(file_name.clone(), markdown.as_bytes()));
    let base = source_path.as_ref().and_then(|p| p.parent()).unwrap_or(&root).to_path_buf();

    // --- settings -------------------------------------------------------
    let mut front = config::front_matter(&markdown, &file_name, &mut warnings)?;
    let mut configured = project.settings.clone();
    let mut overrides = request.overrides.clone();
    anchor(&mut configured, &config_dir);
    anchor(&mut front, &base);
    anchor(&mut overrides, &cwd);

    let mut merged = configured.clone();
    merged.overlay(&front);
    merged.overlay(&overrides);
    let theme = theme::load(merged.theme.as_deref().unwrap_or("academic"), &root, &mut warnings)?;
    let mut s = theme.defaults.clone();
    match merged.columns.or(s.columns) {
        Some(2) => s.overlay(&theme.two_columns),
        Some(c) if c > 2 => s.overlay(theme.three_columns.as_ref().unwrap_or(&theme.two_columns)),
        _ => {}
    }
    s.overlay(&merged);

    // --- bibliography ---------------------------------------------------
    let mut files: BTreeMap<String, Bytes> = BTreeMap::new();
    let mut bibliography = None;
    let mut keys = None;
    let mut bib_text = String::new();
    if let Some(path) = &s.bibliography {
        let real = inside(&root, path)?;
        let data = sandbox::read_limited(&real, 16 * 1024 * 1024)?;
        let found = bib_keys(&real, &data)?;
        let virtual_name = if real.extension().is_some_and(|e| e == "yml" || e == "yaml") {
            "/bibliography.yml"
        } else {
            "/bibliography.bib"
        };
        sources.push(FileHash::new(rel(&real), &data));
        bib_text = String::from_utf8_lossy(&data).into_owned();
        files.insert(virtual_name.into(), Bytes::new(data));
        let style = match s.citation_style.as_deref() {
            Some(csl) if csl.ends_with(".csl") => {
                let csl = inside(&root, csl)?;
                let data = sandbox::read_limited(&csl, 4 * 1024 * 1024)?;
                sources.push(FileHash::new(rel(&csl), &data));
                files.insert("/style.csl".into(), Bytes::new(data));
                "/style.csl".to_string()
            }
            Some(name) => name.to_string(),
            None => "ieee".to_string(),
        };
        if !found.is_empty() {
            bibliography = Some(format!(
                "#before-heading();#bibliography({}, style: {})",
                string(virtual_name),
                string(&style)
            ));
        }
        keys = Some(found);
    }

    // --- parse ----------------------------------------------------------
    let context = parse::Context { root: &root, base: &base, file: &file_name, bib_keys: keys.as_ref() };
    let parsed = parse::parse(&markdown, &context);
    let abstract_parsed =
        s.abstract_.as_ref().map(|text| parse::parse(text, &parse::Context { file: "abstract", ..context }));
    let mut diagnostics = parsed.diagnostics;
    if let Some(a) = &abstract_parsed {
        diagnostics.extend(a.diagnostics.clone());
        if !a.document.assets.is_empty() || !a.document.diagrams.is_empty() {
            diagnostics.push(Diagnostic::error(
                "unsupported-syntax",
                "images and diagrams are not supported in the abstract",
            ));
        }
    }
    let (errors, more): (Vec<_>, Vec<_>) =
        diagnostics.into_iter().partition(|d| d.severity == Severity::Error);
    warnings.extend(more);
    if !errors.is_empty() {
        let mut all = errors;
        all.extend(warnings);
        return Err(Error { kind: ErrorKind::Document, diagnostics: all });
    }
    let document = parsed.document;
    let diagram_sources = &document.diagrams;

    // --- generate Typst -------------------------------------------------
    let language = s.language.clone().unwrap_or_else(|| "en".into());
    let lang = language.split(['-', '_']).next().unwrap_or("en").to_ascii_lowercase();
    if !(2..=3).contains(&lang.len()) || !lang.chars().all(|c| c.is_ascii_alphabetic()) {
        return Err(usage(format!("language: `{language}` is not a language code such as en or ja")));
    }
    let columns = s.columns.unwrap_or(1);
    if !(1..=3).contains(&columns) {
        return Err(usage("columns must be 1, 2 or 3"));
    }
    let paper = match s.paper.as_deref().unwrap_or("a4").to_ascii_lowercase().as_str() {
        "letter" => "us-letter".to_string(),
        "legal" => "us-legal".to_string(),
        other => other.to_string(),
    };
    let table_style = s.table_style.clone().unwrap_or_else(|| "booktabs".into());
    if !["booktabs", "grid"].contains(&table_style.as_str()) {
        return Err(usage("table_style must be `booktabs` or `grid`"));
    }
    if let Some(rule) = &s.title_rule
        && !["none", "ruled", "top", "bottom"].contains(&rule.as_str())
    {
        return Err(usage("title_rule must be `none`, `ruled`, `top` or `bottom`"));
    }
    let toc_depth = s.toc_depth.unwrap_or(3);
    if !(1..=6).contains(&toc_depth) {
        return Err(usage("toc_depth must be between 1 and 6"));
    }

    let font_dirs = {
        let mut dirs = Vec::new();
        for d in &project.font_dirs {
            dirs.push(inside(&root, &config_dir.join(d).to_string_lossy())?);
        }
        for d in &request.font_dirs {
            dirs.push(inside(&root, &cwd.join(d).to_string_lossy())?);
        }
        dirs
    };
    let font_files = fonts::load(&root, &font_dirs)?;
    let families: BTreeSet<String> = font_files.iter().map(|f| f.family().to_lowercase()).collect();
    let family = |name: &Option<String>, default: &str| -> Result<String> {
        let name = name.clone().unwrap_or_else(|| default.to_string());
        if families.contains(&name.to_lowercase()) {
            Ok(name)
        } else {
            Err(usage(format!(
                "font `{name}` is not available; add it to `[build] font_dirs` (see `masu doctor`)"
            )))
        }
    };
    let font = family(&s.font, "Libertinus Serif")?;
    let cjk = family(&s.cjk_font, "Noto Serif JP")?;
    let mono = family(&s.mono_font, "DejaVu Sans Mono")?;
    let text_fonts = array([string(&font), string(&cjk)]);

    let number_equations = s.number_equations.unwrap_or(true);
    let cfg = [
        ("paper", string(&paper)),
        ("landscape", s.landscape.unwrap_or(false).to_string()),
        ("margin", margin(s.margin.as_deref().unwrap_or("25mm"))?),
        ("columns", columns.to_string()),
        ("fonts", text_fonts),
        ("mono-fonts", array([string(&mono), string(&cjk)])),
        ("font-size", length(s.font_size.as_deref().unwrap_or("10.5pt"), "font_size")?),
        ("line-spacing", s.line_spacing.as_deref().map_or(Ok(auto()), |v| length(v, "line_spacing"))?),
        ("justify", s.justify.map_or_else(auto, |v| v.to_string())),
        ("toc", s.toc.map_or_else(auto, |v| v.to_string())),
        ("toc-depth", toc_depth.to_string()),
        ("number-headings", s.number_headings.unwrap_or(true).to_string()),
        ("page-numbers", s.page_numbers.map_or_else(auto, |v| v.to_string())),
        ("header", running(&s.header)),
        ("footer", running(&s.footer)),
        ("table-style", string(&table_style)),
        ("title-rule", s.title_rule.as_deref().map_or_else(auto, string)),
        ("accent", color(s.accent_color.as_deref().unwrap_or("#1a3f6f"), "accent_color")?),
        ("text-color", color(s.text_color.as_deref().unwrap_or("#111111"), "text_color")?),
        ("lang", string(&lang)),
        ("min-label", format!("{}pt", MIN_LABEL_PT - LABEL_TOLERANCE_PT)),
    ];

    let mut affiliations: Vec<String> = Vec::new();
    let authors: Vec<String> = s
        .authors
        .iter()
        .flatten()
        .map(|a| {
            let marks: Vec<String> = a
                .affiliation
                .iter()
                .map(|f| {
                    let i = affiliations.iter().position(|x| x == f).unwrap_or_else(|| {
                        affiliations.push(f.clone());
                        affiliations.len() - 1
                    });
                    (i + 1).to_string()
                })
                .collect();
            if let Some(o) = a.orcid.as_deref().filter(|o| !valid_orcid(o)) {
                warnings.push(Diagnostic::warning("invalid-orcid", format!("`{o}` is not a valid ORCID iD")));
            }
            format!(
                "(name: {}, marks: {}, email: {}, orcid: {})",
                string(&a.name),
                array(marks),
                opt(&a.email),
                opt(&a.orcid)
            )
        })
        .collect();
    if let Some(d) = s.doi.as_deref().filter(|d| !d.starts_with("10.") || !d.contains('/')) {
        warnings.push(Diagnostic::warning("invalid-doi", format!("`{d}` does not look like a DOI")));
    }

    // --- diagrams -------------------------------------------------------
    let body_size = s.font_size.as_deref().unwrap_or("10.5pt");
    let style = diagram::Style {
        families: [&font, &cjk],
        body_pt: points(body_size),
        text_color: s.text_color.as_deref().unwrap_or("#111111"),
    };
    let mut diagrams = Vec::new();
    let mut failed = Vec::new();
    for (i, d) in document.diagrams.iter().enumerate() {
        match diagram::render(&d.source, i, &style, &font_files) {
            Ok(r) => diagrams.push(r),
            Err(e) => failed.push(
                Diagnostic::error("invalid-diagram", format!("cannot draw this Mermaid diagram: {e}"))
                    .at(&file_name, d.line)
                    .hint("check the syntax; HTML, math and icons inside labels are not supported"),
            ),
        }
    }
    if !failed.is_empty() {
        failed.extend(warnings);
        return Err(Error { kind: ErrorKind::Document, diagnostics: failed });
    }

    let mut emitter = Emitter {
        assets: &document.assets,
        diagrams: &diagrams,
        number_equations,
        multicolumn: columns > 1,
        bibliography: None,
        table_notes: None,
        // The abstract is part of the title block: nothing in it moves.
        depth: 1,
        table: 0,
        spanned: BTreeSet::new(),
        title: false,
        sections: Vec::new(),
        offset: 0,
        heading: 0,
    };
    let abstract_content = match &abstract_parsed {
        Some(a) => {
            let mut out = String::from("[\n");
            emitter.blocks(&a.document.blocks, &mut out);
            out.push(']');
            out
        }
        None => "none".into(),
    };
    let keywords = s.keywords.clone().unwrap_or_default();
    // Without a title in the metadata, a single top-level heading that opens
    // the document is its title.
    let lone_title =
        s.title.is_none() && document.first_heading.is_some() && top_headings(&document.blocks) == 1;
    let mut config_typ = String::from("#let cfg = (\n");
    for (k, v) in cfg {
        config_typ.push_str(&format!("  {k}: {v},\n"));
    }
    config_typ.push_str(&format!(
        ")\n#let meta = (\n  title: {},\n  subtitle: {},\n  authors: {},\n  affiliations: {},\n  date: {},\n  doi: {},\n  keywords: {},\n  abstract: {},\n  lone-title: {},\n)\n",
        opt(&s.title),
        opt(&s.subtitle),
        array(authors),
        array(affiliations.iter().map(|a| string(a))),
        opt(&s.date),
        opt(&s.doi),
        array(keywords.iter().map(|k| string(k))),
        abstract_content,
        lone_title,
    ));

    let title = s.title.clone().or_else(|| document.first_heading.clone());
    let date = match s.date.as_deref() {
        Some(d) => match parse_date(d) {
            Some(_) => {
                let p: Vec<u32> = d.split('-').filter_map(|x| x.parse().ok()).collect();
                format!("datetime(year: {}, month: {}, day: {})", p[0], p[1], p[2])
            }
            None => "none".into(),
        },
        None if request.source_date_epoch.is_some() => "auto".into(),
        None => "none".into(),
    };
    let author_names = array(s.authors.iter().flatten().map(|a| string(&a.name)));
    let abstract_tables = emitter.table;
    let mut emit_main = |spanned: BTreeSet<usize>| {
        emitter.depth = 0;
        emitter.table = abstract_tables;
        emitter.spanned = spanned;
        emitter.title = lone_title;
        emitter.sections.clear();
        emitter.offset = 0;
        emitter.bibliography = bibliography.clone();
        let mut body = String::new();
        emitter.blocks(&document.blocks, &mut body);
        if let Some(rest) = emitter.bibliography.take() {
            body.push_str(&rest);
            body.push('\n');
        }
        format!(
            "#import \"/common.typ\": *\n#import \"/theme/theme.typ\": *\n#set document(title: {}, author: {author_names}, keywords: {}, date: {date})\n#show: theme\n{body}",
            opt(&title),
            array(keywords.iter().map(|k| string(k))),
        )
    };
    let main = emit_main(BTreeSet::new());

    let mut drawn: Vec<&str> = vec![&main, &config_typ, &bib_text];
    drawn.extend(
        diagrams.iter().flat_map(|d| std::iter::once(&d.drawing).chain(&d.narrow)).map(|d| d.svg.as_str()),
    );
    check_glyphs(&drawn, &font_files)?;

    files.insert("/main.typ".into(), Bytes::from_string(main.clone()));
    files.insert("/config.typ".into(), Bytes::from_string(config_typ.clone()));
    files.insert("/common.typ".into(), Bytes::from_string(theme::COMMON));
    for (name, data) in &theme.files {
        files.insert(format!("/theme/{name}"), Bytes::new(data.clone()));
    }
    for (i, asset) in document.assets.iter().enumerate() {
        files.insert(format!("/assets/{i}.{}", asset.extension), Bytes::new(asset.data.as_ref().clone()));
    }

    for (i, d) in diagrams.iter().enumerate() {
        files.insert(format!("/diagrams/{i}.svg"), Bytes::from_string(d.drawing.svg.clone()));
        if let Some(n) = &d.narrow {
            files.insert(format!("/diagrams/{i}-narrow.svg"), Bytes::from_string(n.svg.clone()));
        }
    }

    // --- typeset --------------------------------------------------------
    let timestamp = match request.source_date_epoch {
        Some(e) => Some(from_epoch(e).ok_or_else(|| usage("SOURCE_DATE_EPOCH is out of range"))?),
        None => None,
    };
    let fonts_list: Vec<typst::text::Font> = font_files.iter().flat_map(|f| f.fonts.clone()).collect();
    // One column has nothing to even out.
    let balanced = if s.balance_columns.unwrap_or(true) { usize::from(columns) } else { 1 };
    let mut result = typeset(files.clone(), fonts_list.clone(), timestamp, &config_typ, balanced);
    // Tables that only fit across the page are moved there, and laid out again.
    let spanned: BTreeSet<usize> = result
        .output
        .as_ref()
        .map_or_else(|_| BTreeSet::new(), |d| marked(d, "masu-table-span").into_iter().flatten().collect());
    if !spanned.is_empty() {
        let main = emit_main(spanned);
        files.insert("/main.typ".into(), Bytes::from_string(main));
        result = typeset(files, fonts_list, timestamp, &config_typ, balanced);
    }
    if let Ok(typeset) = &result.output {
        let count = |label| marked(typeset, label).len();
        let wide = count("masu-wide-equation");
        if wide > 0 {
            warnings.push(
                Diagnostic::warning(
                    "equation-too-wide",
                    format!("{wide} equation(s) do not fit the line even at 70% of the text size"),
                )
                .hint("break them with `aligned` or `split`, or use fewer columns"),
            );
        }
        for mark in marked(typeset, "masu-small-diagram").into_iter().flatten() {
            let (index, hundredths) = (mark / 10_000, mark % 10_000);
            let Some(source) = diagram_sources.get(index) else { continue };
            warnings.push(
                Diagnostic::warning(
                    "diagram-text-too-small",
                    format!(
                        "labels of diagram {} print at {:.2}pt, under {MIN_LABEL_PT}pt",
                        index + 1,
                        hundredths as f64 / 100.0
                    ),
                )
                .at(&file_name, source.line)
                .hint("split the diagram, shorten its labels, draw it top-down, widen the `width` given to it, or give it a caption so it can span the columns"),
            );
        }
        let wrapped = count("masu-code-wrapped");
        if wrapped > 0 {
            warnings.push(
                Diagnostic::warning(
                    "code-line-wrapped",
                    format!(
                        "{wrapped} line(s) of code are too long for the column and run on to the next; \
                         code copied from the PDF may break there"
                    ),
                )
                .hint("shorten the lines, or use one column"),
            );
        }
        let split = count("masu-table-split");
        if split > 0 {
            warnings.push(
                Diagnostic::warning(
                    "table-cell-overflow",
                    format!("{split} table(s) have names too long for their cell; they are broken mid-word"),
                )
                .hint("shorten them, use fewer columns, or give the table a caption so that it can span"),
            );
        }
        let wide = count("masu-table-wide");
        if wide > 0 {
            warnings.push(
                Diagnostic::warning(
                    "table-too-wide",
                    format!(
                        "{wide} table(s) do not fit even at the smallest size; cells run into each other"
                    ),
                )
                .hint("split the table, drop columns, or use a landscape page"),
            );
        }
    }
    let typeset_error = |list: &[typst::diag::SourceDiagnostic]| Error {
        kind: ErrorKind::Document,
        diagnostics: list.iter().map(|d| Diagnostic::error("typesetting", typst_message(d))).collect(),
    };
    for w in &result.warnings {
        warnings.push(Diagnostic::warning("typesetting", typst_message(w)));
    }
    let paged = result.output.map_err(|e| typeset_error(&e))?;
    let pages = paged.pages().len();
    if pages > MAX_PAGES {
        return Err(Error::document(
            "resource-limit",
            format!("{pages} pages exceeds the limit of {MAX_PAGES}"),
        ));
    }
    let options = typst_pdf::PdfOptions {
        ident: Smart::Auto,
        creator: Smart::Custom(Some(format!("Masu {VERSION}"))),
        timestamp: timestamp.map(typst_pdf::Timestamp::new_utc),
        ..Default::default()
    };
    let pdf = typst_pdf::pdf(&paged, &options).map_err(|e| typeset_error(&e))?;

    let configured_output = match &project.output {
        Some(o) => {
            let p = config_dir.join(o);
            let parent = sandbox::canonical(p.parent().unwrap_or(&config_dir))?;
            let name = p.file_name().ok_or_else(|| usage("[document] output has no file name"))?;
            if !parent.starts_with(&root) {
                return Err(Error::document("path-denied", "[document] output is outside the project root"));
            }
            Some(parent.join(name))
        }
        None => None,
    };

    let mut settings = s.clone();
    for value in
        [&mut settings.bibliography, &mut settings.citation_style, &mut settings.theme].into_iter().flatten()
    {
        if Path::new(value.as_str()).is_absolute() {
            *value = rel(Path::new(value.as_str()));
        }
    }
    let mut replay = request.overrides.clone();
    anchor(&mut replay, &cwd);
    for value in
        [&mut replay.bibliography, &mut replay.citation_style, &mut replay.theme].into_iter().flatten()
    {
        if Path::new(value.as_str()).is_absolute() {
            *value =
                rel(&std::fs::canonicalize(value.as_str()).unwrap_or_else(|_| PathBuf::from(value.as_str())));
        }
    }

    let manifest = Manifest {
        schema: SCHEMA,
        masu_version: VERSION.into(),
        renderer: Renderer::current(),
        platform: Platform::current(),
        build: BuildInfo {
            source: source_path.as_deref().map(rel),
            config: config_path.as_deref().map(rel),
            font_dirs: request
                .font_dirs
                .iter()
                .filter_map(|d| std::fs::canonicalize(d).ok())
                .map(|d| PathBuf::from(rel(&d)))
                .collect(),
            overrides: replay,
            settings,
        },
        root: ".".into(),
        sources,
        assets: document.assets.iter().map(|a| FileHash::new(a.path.clone(), &a.data)).collect(),
        fonts: font_files
            .iter()
            .map(|f| FontHash { family: f.family(), origin: f.origin.clone(), sha256: f.sha256.clone() })
            .collect(),
        theme: ThemeHash { name: theme.name.clone(), sha256: theme.sha256() },
        content_sha256: crate::sha256(format!("{config_typ}\0{main}").as_bytes()),
        output: OutputHash {
            path: String::new(),
            sha256: crate::sha256(&pdf),
            bytes: pdf.len() as u64,
            pages,
        },
        reproducibility: Reproducibility {
            source_date_epoch: request.source_date_epoch,
            system_fonts: false,
            network_access: false,
        },
    };

    Ok(Output {
        pdf,
        pages,
        warnings,
        manifest,
        root,
        configured_output,
        configured_manifest: project.manifest,
        source: source_path,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SQUARE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10"><rect width="10" height="10"/></svg>"#;

    /// A second layout of a document whose image comes out smaller, and one
    /// that costs a page, are both turned down.
    #[test]
    fn a_second_layout_that_is_worse_is_not_taken() {
        for worse in [
            "#image(\"i.svg\", width: if tail-break > 0 { 10pt } else { 20pt })",
            "#image(\"i.svg\", width: 20pt)#if tail-break > 0 { pagebreak() }",
        ] {
            let main =
                format!("#import \"/config.typ\": tail-break\n#metadata(1) <masu-short-tail>\n{worse}");
            let files = BTreeMap::from([
                ("/main.typ".to_string(), Bytes::from_string(main)),
                ("/i.svg".to_string(), Bytes::from_string(SQUARE.to_string())),
            ]);
            let kept = typeset(files.clone(), Vec::new(), None, "", 1).output.expect("typesets");
            let quality = Quality::of(&kept);
            assert_eq!(quality.pages, 1);
            assert_eq!(quality.images.iter().map(|i| (i.1, i.2)).collect::<Vec<_>>(), [(20_000, 20_000)]);
        }
    }

    /// Each element is held to what it was: an equal count of misfits or an
    /// equal set of image sizes is not enough.
    #[test]
    fn quality_is_compared_element_by_element() {
        let before = || Quality {
            pages: 2,
            images: vec![(1, 10, 10), (2, 20, 20)],
            misfits: vec![("masu-table-split", "1".into()), ("masu-wide-equation", "a".into())],
            small: BTreeMap::from([(0, 700)]),
        };
        assert!(before().no_worse_than(&before()));
        let fewer =
            Quality { misfits: vec![("masu-wide-equation", "a".into())], small: BTreeMap::new(), ..before() };
        assert!(fewer.no_worse_than(&before()));
        for (what, worse) in [
            ("a page more", Quality { pages: 3, ..before() }),
            ("two images trading sizes", Quality { images: vec![(1, 20, 20), (2, 10, 10)], ..before() }),
            ("another equation", Quality { misfits: vec![("masu-wide-equation", "b".into())], ..before() }),
            ("a smaller label", Quality { small: BTreeMap::from([(0, 690)]), ..before() }),
            ("another small diagram", Quality { small: BTreeMap::from([(1, 700)]), ..before() }),
        ] {
            assert!(!worse.no_worse_than(&before()), "{what}");
        }
    }

    /// Labels at exact sizes around the least one, through the whole build.
    /// The search finds what halving from the middle finds, wherever it starts.
    #[test]
    fn the_largest_that_fits_is_found_from_any_guess() {
        for limit in [1_u32, 2, 7, 100, 842] {
            for answer in (0..limit).step_by(1 + limit as usize / 60) {
                for guess in [0, 1, answer.saturating_sub(9), answer, answer + 1, answer + 70, limit] {
                    let mut tried = 0;
                    let found = largest(limit, guess, |n| {
                        tried += 1;
                        assert!(n > 0 && n < limit, "{n} of {limit}");
                        n <= answer
                    });
                    assert_eq!(found, answer, "limit {limit}, guess {guess}");
                    assert!(tried <= 22, "{tried} tries: limit {limit}, guess {guess}");
                }
            }
        }
    }

    #[test]
    fn a_label_under_the_least_size_is_reported_and_one_at_it_is_not() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let chart = "flowchart TD\n  A[first] --> B[second]";
        let fonts = fonts::load(root, &[]).expect("bundled fonts");
        let style = diagram::Style {
            families: ["Libertinus Serif", "Noto Serif JP"],
            body_pt: 10.5,
            text_color: "#111111",
        };
        let drawn = diagram::render(chart, 0, &style, &fonts).expect("draws");
        for (size, warned) in
            [(7.40, true), (7.45, true), (7.49, true), (7.50, false), (7.51, false), (7.60, false)]
        {
            let width = drawn.drawing.width_pt * size / drawn.label_pt;
            let request = Request {
                markdown: Some(format!("```mermaid {{width={width:.4}pt}}\n{chart}\n```\n")),
                root: Some(root.to_path_buf()),
                ..Request::default()
            };
            let warnings = compile(&request).expect("builds").warnings;
            let small: Vec<_> = warnings.iter().filter(|w| w.code == "diagram-text-too-small").collect();
            assert_eq!(!small.is_empty(), warned, "{size}pt: {warnings:?}");
            if warned {
                assert!(small[0].message.contains(&format!("{size:.2}pt")), "{}", small[0].message);
            }
        }
    }
}
