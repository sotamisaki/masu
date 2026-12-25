//! Intermediate document representation: validated content, independent of both
//! the Markdown parser and the typesetting engine.

#[derive(Debug, Clone)]
pub enum Inline {
    Text(String),
    SoftBreak,
    HardBreak,
    Code(String),
    Emph(Vec<Inline>),
    Strong(Vec<Inline>),
    Strike(Vec<Inline>),
    Link { target: LinkTarget, content: Vec<Inline> },
    Image { asset: usize, alt: String, width: Option<String> },
    Math { typst: String, display: bool },
    Footnote(Vec<Block>),
    Cite { key: String, supplement: Option<String>, prose: bool },
    Ref { label: String },
}

#[derive(Debug, Clone)]
pub enum LinkTarget {
    Url(String),
    Label(String),
}

#[derive(Debug, Clone, Copy)]
pub enum Align {
    Auto,
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone)]
pub struct Item {
    pub task: Option<bool>,
    pub blocks: Vec<Block>,
}

#[derive(Debug, Clone, Copy)]
pub enum FigureSource {
    /// An image file, by index into [`Document::assets`].
    Image(usize),
    /// A diagram drawn by Masu, by index into [`Document::diagrams`].
    Diagram(usize),
}

/// The source of a Mermaid diagram and the line it starts on.
#[derive(Debug, Clone)]
pub struct Diagram {
    pub source: String,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub enum Block {
    Paragraph(Vec<Inline>),
    /// `anchor` is the GitHub-style slug that `#...` links use.
    Heading {
        level: u8,
        content: Vec<Inline>,
        anchor: String,
        label: Option<String>,
        numbered: bool,
    },
    List {
        start: Option<usize>,
        tight: bool,
        items: Vec<Item>,
    },
    Code {
        lang: Option<String>,
        text: String,
    },
    Quote(Vec<Block>),
    Alert {
        /// `note`, `tip`, `important`, `warning` or `caution`.
        kind: String,
        title: String,
        blocks: Vec<Block>,
    },
    Table {
        aligns: Vec<Align>,
        header: Vec<Vec<Inline>>,
        rows: Vec<Vec<Vec<Inline>>>,
        caption: Option<Vec<Inline>>,
        label: Option<String>,
    },
    Figure {
        source: FigureSource,
        alt: String,
        width: Option<String>,
        caption: Vec<Inline>,
        label: Option<String>,
    },
    Equation {
        typst: String,
        label: Option<String>,
        numbered: bool,
    },
    Rule,
    PageBreak,
    Bibliography,
}

/// A local file referenced by the document, already validated and loaded.
#[derive(Debug, Clone)]
pub struct Asset {
    /// Path relative to the project root.
    pub path: String,
    pub extension: String,
    pub data: std::sync::Arc<Vec<u8>>,
}

#[derive(Debug, Default, Clone)]
pub struct Document {
    pub blocks: Vec<Block>,
    pub assets: Vec<Asset>,
    pub diagrams: Vec<Diagram>,
    /// Plain text of the first level-1 heading, for PDF metadata.
    pub first_heading: Option<String>,
}
