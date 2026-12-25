//! Layout defaults that depend on the document, and what is said when layout
//! cannot keep its promise.

mod support;

use masu::{Request, Settings, compile};
use support::*;

fn settings(markdown: &str, overrides: Settings) -> Settings {
    let dir = project(&[("paper.md", markdown)]);
    compile(&Request { overrides, ..request(dir.path()) }).unwrap().manifest.build.settings
}

#[test]
fn two_columns_have_their_own_defaults() {
    let one = settings("x", Settings::default());
    assert_eq!((one.margin.as_deref(), one.font_size.as_deref()), (Some("25mm 30mm 27mm"), Some("10.5pt")));
    let two = settings("---\ncolumns: 2\n---\nx", Settings::default());
    assert_eq!((two.margin.as_deref(), two.font_size.as_deref()), (Some("23mm 22mm 25mm"), Some("10pt")));
    // What the author says still wins.
    let own = settings("---\ncolumns: 2\nmargin: 10mm\n---\nx", Settings::default());
    assert_eq!((own.margin.as_deref(), own.font_size.as_deref()), (Some("10mm"), Some("10pt")));
    let caller = Settings { columns: Some(1), ..Settings::default() };
    assert_eq!(settings("---\ncolumns: 2\n---\nx", caller).margin.as_deref(), Some("25mm 30mm 27mm"));
}

#[test]
fn a_project_theme_may_have_two_column_defaults() {
    let dir = project(&[
        ("paper.md", "---\ntheme: mine\ncolumns: 2\n---\nx"),
        ("mine/theme.typ", "#import \"/common.typ\": *\n#let theme(body) = base(body)\n"),
        ("mine/theme.toml", "margin = \"30mm\"\n[two_columns]\nmargin = \"12mm\"\n"),
    ]);
    let out = compile(&request(dir.path())).unwrap();
    assert!(out.warnings.is_empty(), "{:?}", out.warnings);
    assert_eq!(out.manifest.build.settings.margin.as_deref(), Some("12mm"));
    write(dir.path(), "mine/theme.toml", b"two_columns = 2\n");
    assert_eq!(codes(compile(&request(dir.path()))), ["invalid-theme"]);
}

#[test]
fn an_equation_too_wide_to_read_is_reported() {
    let terms = vec!["\\alpha_{n}"; 60].join(" + ");
    let out = ok(&format!("$$\n{terms}\n$$\n"));
    let codes: Vec<_> = out.warnings.iter().map(|w| w.code.as_str()).collect();
    assert_eq!(codes, ["equation-too-wide"]);
    assert!(ok("$$\na + b\n$$\n").warnings.is_empty());
}

#[test]
fn headings_from_any_level_keep_their_structure() {
    for source in [
        "---\ntitle: T\n---\n# A {#sec:a}\n\n## B\n\n@sec:a\n",
        "---\ntitle: T\n---\n## A {#sec:a}\n\n### B\n\n@sec:a\n",
        "# T\n\n## A {#sec:a}\n\n#### B\n\n@sec:a\n",
        "## A {#sec:a}\n\n### B\n\n@sec:a\n",
        "# A {#sec:a}\n\n# B\n\n@sec:a\n",
    ] {
        for theme in ["academic", "report", "minimal", "specification"] {
            let dir = project(&[("paper.md", source)]);
            let overrides = Settings { theme: Some(theme.into()), toc: Some(true), ..Settings::default() };
            let out = compile(&Request { overrides, ..request(dir.path()) }).unwrap();
            assert!(out.warnings.is_empty(), "{theme} {source:?}: {:?}", out.warnings);
        }
    }
}
