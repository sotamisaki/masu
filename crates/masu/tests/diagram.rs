//! Mermaid diagrams drawn into the PDF.

mod support;

use support::*;

#[test]
fn every_common_diagram_type_is_drawn_and_repeatable() {
    let sources = [
        "flowchart LR\n A[原稿] --> B{確認} -->|はい| C[(PDF)]",
        "sequenceDiagram\n Alice->>Bob: hello\n Note over Bob: 確認",
        "classDiagram\n A <|-- B",
        "stateDiagram-v2\n [*] --> 下書き\n 下書き --> [*]",
        "erDiagram\n A ||--o{ B : has",
        "gantt\n dateFormat YYYY-MM-DD\n section s\n task :2026-01-05, 3d",
        "pie\n \"a\" : 60\n \"b\" : 40",
        "mindmap\n root\n  child",
        "timeline\n 2025 : start\n 2026 : release",
    ];
    let text: String = sources.iter().map(|s| format!("```mermaid\n{s}\n```\n\n")).collect();
    let first = ok(&text);
    assert!(first.warnings.is_empty(), "{:?}", first.warnings);
    assert_eq!(first.pdf, ok(&text).pdf);
}

#[test]
fn a_diagram_takes_a_caption_label_and_width() {
    let text = "See @fig:flow.\n\n```mermaid {width=50%}\nflowchart LR\n A --> B\n```\n\n\
        Figure: The **flow** {#fig:flow}\n";
    let out = ok(text);
    assert!(out.warnings.is_empty(), "{:?}", out.warnings);
    // Without the diagram line, `Figure:` is ordinary text and the label is unknown.
    fails("See @fig:x.\n\nFigure: none {#fig:x}\n", "missing-reference");
}

#[test]
fn what_cannot_be_drawn_is_an_error() {
    fails("```mermaid\nflowchart TD\n A -->\n```\n", "invalid-diagram");
    fails("```mermaid\nnot a diagram\n```\n", "invalid-diagram");
    fails("```mermaid\nflowchart TD\n A[\"$$x^2$$\"] --> B\n```\n", "invalid-diagram");
    fails(
        "```mermaid\nflowchart TD\n A@{ img: \"https://example.org/a.png\" }\n```\n",
        "unsupported-diagram",
    );
    fails("```mermaid\nflowchart TD\n A[\"fa:fa-car\"]\n```\n", "unsupported-diagram");
    fails("```mermaid\nflowchart TD\n A[🚀]\n```\n", "missing-glyph");
    fails("```mermaid {width=big}\nflowchart TD\n A\n```\n", "invalid-width");
    fails("```dot\ndigraph {}\n```\n", "unsupported-diagram");
    let err = run("a\n\n```mermaid\nflowchart TD\n A -->\n```\n").err().unwrap();
    assert_eq!(err.diagnostics[0].line, Some(3));
}
