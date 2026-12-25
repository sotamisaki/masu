//! Parser, renderer, math, citation, cross-reference, theme, font and typography tests.

mod support;

use masu::{Request, Settings, compile};
use support::*;

#[test]
fn commonmark_and_gfm_constructs_compile() {
    let out = ok("# H1\n## H2\n\npara *em* **strong** ~~del~~ `code`  \nhard break<br>again\n\n\
        - a\n  - b\n\n3. c\n4. d\n\n- [x] done\n- [ ] todo\n- plain\n\n> quote\n\n> [!WARNING]\n> careful\n\n\
        | a | b |\n|:-|-:|\n| 1 | 2 |\n\n```python\nprint(1)\n```\n\n    indented\n\n---\n\n\
        <!-- a comment -->\n<!-- pagebreak -->\n\n[ref][r] <https://example.org> www.example.org\n\n[r]: https://example.org \"T\"\n\nnote[^1] inline^[inline note]\n\n[^1]: text\n\n    more\n");
    assert_eq!(out.pages, 2);
    assert!(out.warnings.is_empty(), "{:?}", out.warnings);
}

#[test]
fn page_breaks() {
    for marker in ["<!-- pagebreak -->", "\\pagebreak", "\\newpage"] {
        assert_eq!(ok(&format!("a\n\n{marker}\n\nb\n")).pages, 2, "{marker}");
    }
}

#[test]
fn unsupported_syntax_is_reported_not_dropped() {
    fails("<div>hi</div>\n", "unsupported-html");
    fails("a <span>b</span>\n", "unsupported-html");
    fails("<!-- c --> <script>x</script>\n", "unsupported-html");
    fails("```plantuml\n@startuml\n@enduml\n```\n", "unsupported-diagram");
    fails("text[^nope]^[a] [^x]\n\n[^x]: see[^x]\n", "recursive-footnote");
}

#[test]
fn footnote_problems_are_visible() {
    let out = ok("text[^nope]\n\n[^unused]: never shown\n");
    let codes: Vec<_> = out.warnings.iter().map(|w| w.code.as_str()).collect();
    assert!(codes.contains(&"missing-footnote"), "{codes:?}");
    assert!(codes.contains(&"unused-footnote"), "{codes:?}");
}

#[test]
fn errors_carry_line_numbers_and_are_collected() {
    let err = run("---\ntitle: t\n---\n\n$\\nope$\n\n@fig:missing\n").err().unwrap();
    let lines: Vec<_> = err.diagnostics.iter().map(|d| (d.code.as_str(), d.line)).collect();
    assert_eq!(lines, [("math", Some(5)), ("missing-reference", Some(7))]);
}

#[test]
fn every_supported_math_construct_typesets() {
    let formulas = [
        r"\alpha\beta\gamma\delta\epsilon\varepsilon\zeta\eta\theta\vartheta\iota\kappa\lambda\mu\nu\xi\pi\varpi\rho\varrho\sigma\varsigma\tau\upsilon\phi\varphi\chi\psi\omega",
        r"\Gamma\Delta\Theta\Lambda\Xi\Pi\Sigma\Upsilon\Phi\Psi\Omega",
        r"\sum_{i=1}^n \prod_i \coprod \int_0^1 \iint \iiint \oint \bigcup \bigcap \bigvee \bigwedge \bigoplus \bigotimes",
        r"a \pm \mp \times \div \cdot \ast \star \circ \bullet \cup \cap \setminus \vee \wedge \oplus \ominus \otimes \odot b",
        r"\leq \geq \neq \equiv \approx \sim \simeq \cong \propto \ll \gg \prec \succ \subset \supset \subseteq \supseteq \in \ni \notin \mid \parallel \perp \models \vdash",
        r"\to \leftarrow \leftrightarrow \Rightarrow \Leftarrow \Leftrightarrow \implies \iff \mapsto \longrightarrow \hookrightarrow \uparrow \downarrow \rightleftharpoons",
        r"\infty \partial \nabla \forall \exists \neg \emptyset \varnothing \aleph \hbar \ell \Re \Im \angle \triangle \top \bot \prime \therefore \ldots \cdots \vdots \ddots",
        r"\hat{a} \tilde{b} \bar{c} \vec{d} \overline{ef} \underline{g} \dot{h} \ddot{i} \breve{j} \check{k} \acute{l} \grave{m} \mathring{n} \widehat{op} \widetilde{qr}",
        r"\mathbb{R} \mathcal{L} \mathfrak{g} \mathrm{d} \mathbf{x} \mathit{y} \mathsf{z} \mathtt{w} \boldsymbol{\theta}",
        r"\frac{a}{b} \dfrac12 \tfrac{1}{2} \binom{n}{k} \sqrt{x} \sqrt[n]{x} \overset{?}{=} \underset{x}{y} \stackrel{a}{b} \overbrace{a+b}^{n} \underbrace{c}_{m}",
        r"\sin x \cos x \log_2 n \lim_{n\to\infty} \max_x \min \det \gcd \liminf \operatorname{rank} A \operatorname*{arg\,min}_x",
        r"\left( x \right) \left[ x \right] \left\{ x \right. \left\lfloor x \right\rfloor \left| x \right| \left\| x \right\| \left\langle x \right\rangle \bigl( \Big] \lvert x \rvert",
        r"\begin{matrix}1&2\\3&4\end{matrix}\begin{bmatrix}1\end{bmatrix}\begin{Bmatrix}1\end{Bmatrix}\begin{vmatrix}1\end{vmatrix}\begin{Vmatrix}1\end{Vmatrix}\begin{array}{cc}1&\end{array}",
        r"\begin{cases}1, & x>0 \\ 0; & x\le 0\end{cases}",
        r"\begin{gathered}a\\b\end{gathered}",
        r"f(x, y; z) = a/b : c . d [e] \{f\} \% \# \& \_ \$ 3.14 x^{2^{n}} x_{i,j} f'(x) f'' a \not\in B a \bmod n \pmod{p} \, \: \; \quad \qquad \!",
        r#"\text{if } x_1 " \alpha ~ % trailing comment"#,
        r"{}^{14}C \quad x^\alpha_\beta \quad \colon",
    ];
    let source: String = formulas.iter().map(|f| format!("$$\n{f}\n$$\n\n")).collect();
    let out = ok(&source);
    assert!(out.warnings.is_empty(), "{:?}", out.warnings);
}

#[test]
fn unsupported_math_is_an_error() {
    for f in [
        r"\foo",
        r"\begin{tikzpicture}a\end{tikzpicture}",
        "a^",
        "{a",
        "a}",
        r"\left( a",
        r"\color{red}{x}",
        "",
    ] {
        fails(&format!("$${f} $$\n"), "math");
    }
}

#[test]
fn typst_code_in_markdown_is_inert() {
    let out = ok(
        "#read(\"/etc/passwd\") #import \"@preview/x:1.0.0\" \"] ) \\<label> @ \\#eval\n\n`#panic()`\n\n```typ\n#panic()\n```\n",
    );
    assert_eq!(out.pages, 1);
}

const BIB: &str = "@book{knuth, author={Donald Knuth}, title={TeX}, year={1984}}\n";

#[test]
fn citations() {
    let with = |body: &str| {
        let dir = project(&[("paper.md", &format!("---\nbibliography: r.bib\n---\n{body}")), ("r.bib", BIB)]);
        compile(&request(dir.path()))
    };
    for body in [
        "[@knuth]",
        "[@knuth, p. 3]",
        "@knuth says",
        "日本語[@knuth]。",
        "no citation",
        "a@knuth.org @someone [email @bob]",
    ] {
        assert!(with(body).is_ok(), "{body}");
    }
    assert_eq!(codes(with("[@nope]")), ["missing-citation"]);
    assert_eq!(codes(with("[see @knuth]")), ["unsupported-citation"]);
    fails("[@knuth]\n", "missing-bibliography");
}

#[test]
fn citation_styles_and_hayagriva_yaml() {
    let dir = project(&[
        ("paper.md", "---\nbibliography: r.yml\ncsl: apa\n---\n[@k]\n\n<!-- bibliography -->\n\nafter\n"),
        ("r.yml", "k:\n  type: book\n  title: T\n  author: Doe, Jane\n  date: 2000\n"),
    ]);
    compile(&request(dir.path())).unwrap();
    let dir =
        project(&[("paper.md", "---\nbibliography: r.bib\ncsl: not-a-style\n---\n[@knuth]"), ("r.bib", BIB)]);
    assert_eq!(codes(compile(&request(dir.path()))), ["typesetting"]);
    let dir = project(&[("paper.md", "---\nbibliography: r.bib\n---\nx"), ("r.bib", "@book{a, title={")]);
    assert_eq!(codes(compile(&request(dir.path()))), ["invalid-bibliography"]);
}

#[test]
fn cross_references() {
    ok(
        "# A {#sec:a}\n\n@sec:a [@eq:x] @tbl:t\n\n$$x$$ {#eq:x}\n\n| a |\n|-|\n| 1 |\n\n: caption {#tbl:t}\n\n[go](#a) [go](#b-1)\n\n# B\n\n# B\n",
    );
    ok("$$x \\label{eq:y}$$\n\n@eq:y\n");
    // A section without numbers can still be referenced.
    ok("---\nnumber_headings: false\n---\n# A {#sec:a}\n\n@sec:a\n");
    fails("@fig:none\n", "missing-reference");
    fails("[x](#none)\n", "missing-reference");
    fails("# A {#sec:a}\n\n# B {#sec:a}\n", "duplicate-label");
    fails("$$x$$ {#eq:a b}\n", "invalid-label");
}

#[test]
fn images_and_figures() {
    let dir = project(&[(
        "paper.md",
        "![Caption](img/a%20b.png){#fig:a width=40%}\n\n@fig:a inline ![](img/a%20b.png){width=1em}\n",
    )]);
    write(dir.path(), "img/a b.png", PNG);
    let out = compile(&request(dir.path())).unwrap();
    assert_eq!(out.manifest.assets.len(), 1);
    fails("![x](missing.png)\n", "missing-file");
    let dir = project(&[("paper.md", "![x](a.png){width=10vw}\n")]);
    write(dir.path(), "a.png", PNG);
    assert_eq!(codes(compile(&request(dir.path()))), ["invalid-width"]);
}

#[test]
fn every_theme_typesets_one_and_two_columns() {
    let source = "---\ntitle: T\nauthors: [A, {name: B, affiliation: X}]\nabstract: Summary *here*.\nkeywords: [k]\ndate: 2026-01-02\n---\n# H\n\n$$x$$\n\n| a |\n|-|\n| 1 |\n";
    let dir = project(&[("paper.md", source)]);
    for theme in masu::themes() {
        for columns in [1, 2] {
            let mut req = request(dir.path());
            req.overrides =
                Settings { theme: Some(theme.name.clone()), columns: Some(columns), ..Settings::default() };
            let out = compile(&req).unwrap_or_else(|e| panic!("{}: {e}", theme.name));
            assert!(out.warnings.is_empty(), "{}: {:?}", theme.name, out.warnings);
        }
    }
}

#[test]
fn themes_add_contents_to_long_documents_only_unless_told() {
    let long: String = (1..=8).map(|i| format!("# S{i}\n\ntext\n\n<!-- pagebreak -->\n\n")).collect();
    let build = |source: &str, toc: Option<bool>| {
        let dir = project(&[("paper.md", source)]);
        let mut req = request(dir.path());
        req.overrides = Settings { theme: Some("report".into()), toc, ..Settings::default() };
        compile(&req).unwrap()
    };
    assert_eq!(build(&long, None).pdf, build(&long, Some(true)).pdf);
    assert_ne!(build(&long, None).pdf, build(&long, Some(false)).pdf);
    let short = "# A\n\ntext\n";
    assert_eq!(build(short, None).pdf, build(short, Some(false)).pdf);
}

#[test]
fn an_empty_header_and_explicit_layout_settings_are_honoured() {
    for theme in masu::themes() {
        let source = format!(
            "---\ntheme: {}\nheader: \"\"\nfooter: \"{{section}} {{page}}\"\njustify: false\npage_numbers: false\nlanguage: ja\n---\n## 節\n\n本文\n\n> [!TIP]\n> a\n",
            theme.name
        );
        let out = ok(&source);
        assert!(out.warnings.is_empty(), "{}: {:?}", theme.name, out.warnings);
    }
}

#[test]
fn the_last_page_of_columns_is_balanced_unless_turned_off() {
    let text: String = "Every input is named, versioned and local. ".repeat(30);
    let build = |columns: u8, balance: Option<bool>| {
        let dir = project(&[("paper.md", &text)]);
        let mut req = request(dir.path());
        req.overrides = Settings { columns: Some(columns), balance_columns: balance, ..Settings::default() };
        compile(&req).unwrap()
    };
    assert_ne!(build(2, None).pdf, build(2, Some(false)).pdf);
    assert_eq!(build(2, None).pages, build(2, Some(false)).pages);
    assert_eq!(build(2, None).pdf, build(2, None).pdf);
    assert_eq!(build(1, None).pdf, build(1, Some(false)).pdf);
}

#[test]
fn title_rules_are_off_unless_asked_for() {
    for theme in masu::themes() {
        for body in ["---\ntitle: A title\n---\ntext\n", "# A title\n\ntext\n"] {
            let build = |rule: Option<&str>| {
                let dir = project(&[("paper.md", body)]);
                let mut req = request(dir.path());
                req.overrides = Settings {
                    theme: Some(theme.name.to_string()),
                    title_rule: rule.map(str::to_string),
                    ..Settings::default()
                };
                compile(&req).unwrap().pdf
            };
            let plain = build(None);
            assert_eq!(plain, build(Some("none")), "{}", theme.name);
            let ruled = ["ruled", "top", "bottom"].map(|r| build(Some(r)));
            assert!(ruled.iter().all(|pdf| *pdf != plain), "{}", theme.name);
            assert!(ruled[0] != ruled[1] && ruled[0] != ruled[2] && ruled[1] != ruled[2]);
            assert_eq!(ruled[0], build(Some("ruled")), "{}", theme.name);
        }
    }
}

#[test]
fn wide_formulas_tables_and_every_alert_level_compile_in_columns() {
    // Wide enough to be set smaller, not so wide that it cannot be read.
    let terms = "\\lambda_1 x_1 + ".repeat(8);
    let alerts: String = ["NOTE", "TIP", "IMPORTANT", "WARNING", "CAUTION"]
        .iter()
        .map(|kind| format!("> [!{kind}]\n> text\n\n"))
        .collect();
    let rows: String = (0..30).map(|i| format!("| {i} | a | b | 1.5 | {i}% |\n")).collect();
    let source = format!(
        "---\ncolumns: 2\n---\n\nThe sum is:\n\n$$\n{terms}0\n$$\n\n{alerts}|a|b|c|d|e|\n|-|-|-|-|-|\n{rows}\nTable: T {{#tbl:t}}\n"
    );
    let out = ok(&source);
    assert!(out.warnings.is_empty(), "{:?}", out.warnings);
}

#[test]
fn project_themes_are_loaded_from_inside_the_root_only() {
    let theme = "#import \"/common.typ\": *\n#let theme(body) = base(body)\n";
    let dir = project(&[
        ("paper.md", "---\ntheme: themes/mine\n---\nx"),
        ("themes/mine/theme.typ", theme),
        ("themes/mine/theme.toml", "paper = \"a5\"\nnot_a_key = 1\n"),
    ]);
    let out = compile(&request(dir.path())).unwrap();
    assert_eq!(out.manifest.theme.name, "themes/mine");
    assert_eq!(out.warnings.iter().map(|w| w.code.as_str()).collect::<Vec<_>>(), ["unknown-field"]);

    let outside = project(&[("theme.typ", theme)]);
    let mut req = request(dir.path());
    req.overrides.theme = Some(outside.path().to_string_lossy().into_owned());
    assert_eq!(codes(compile(&req)), ["path-denied"]);
    assert_eq!(codes(run("---\ntheme: nope\n---\nx")), ["unknown-theme"]);
}

#[test]
fn a_theme_cannot_read_files_or_packages() {
    for line in
        ["#let x = read(\"/../secret\")", "#let x = read(\"/etc/passwd\")", "#import \"@preview/cetz:0.3.0\""]
    {
        let theme = format!("#import \"/common.typ\": *\n{line}\n#let theme(body) = base(body)\n");
        let dir = project(&[("paper.md", "x"), ("t/theme.typ", &theme)]);
        let mut req = request(dir.path());
        req.overrides.theme = Some(dir.path().join("t").to_string_lossy().into_owned());
        assert_eq!(codes(compile(&req)), ["typesetting"], "{line}");
    }
}

#[test]
fn characters_without_a_glyph_are_refused() {
    fails("rocket 🚀\n", "missing-glyph");
    fails("---\ntitle: \"🚀\"\n---\nx\n", "missing-glyph");
    ok("日本語、English, Ελληνικά, Кириллица, ∑ → café\n");
}

#[test]
fn unknown_fonts_are_errors() {
    fails("---\nfont: No Such Font\n---\nx\n", "invalid-setting");
}

#[test]
fn project_fonts_are_loaded_and_recorded() {
    let dir = project(&[("paper.md", "x")]);
    let asset = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/fonts/SourceSans3-Regular.otf");
    write(dir.path(), "fonts/a.otf", &std::fs::read(asset).unwrap());
    let req = Request { font_dirs: vec![dir.path().join("fonts")], ..request(dir.path()) };
    let out = compile(&req).unwrap();
    assert!(out.manifest.fonts.iter().any(|f| f.origin == "fonts/a.otf"));
}

#[test]
fn invalid_settings_are_usage_errors() {
    for fm in [
        "columns: 9",
        "margin: 5 miles",
        "font_size: big",
        "accent_color: red",
        "language: \"\\\"x\"",
        "table_style: fancy",
        "title_rule: double",
        "toc_depth: 0",
        "paper: a99",
    ] {
        assert!(run(&format!("---\n{fm}\n---\nx\n")).is_err(), "{fm}");
    }
}

/// What `scripts/reproducibility.sh` relies on: the theme a document declares
/// is the theme the manifest records, however the line is written.
#[test]
fn the_declared_theme_is_read_however_it_is_written() {
    for (front, theme) in [
        ("theme: report", "report"),
        ("theme: 'report'", "report"),
        ("theme: \"report\"", "report"),
        ("theme: report # the default is academic", "report"),
        ("title: 'theme: minimal'", "academic"),
        ("subtitle: |\n  theme: minimal\ntheme: report", "report"),
        ("title: T", "academic"),
        ("", "academic"),
    ] {
        for markdown in [
            format!("---\n{front}\n---\n\nx\n"),
            format!("\u{feff}---\n{front}\n---\n\nx\n"),
            format!("---\r\n{}\r\n---\r\n\r\nx\r\n", front.replace('\n', "\r\n")),
        ] {
            assert_eq!(ok(&markdown).manifest.theme.name, theme, "{markdown:?}");
        }
    }
    assert_eq!(ok("x\n").manifest.theme.name, "academic");
    assert_eq!(ok("---\n---\n\nx\n").manifest.theme.name, "academic");
}

#[test]
fn front_matter_that_cannot_be_read_is_an_error() {
    for front in ["theme: [", "theme: report\ntheme: minimal", "- theme: report", "meta:\n  theme: report: x"]
    {
        fails(&format!("---\n{front}\n---\n\nx\n"), "invalid-front-matter");
    }
}

#[test]
fn a_theme_nested_under_another_key_is_not_the_theme() {
    let out = ok("---\nmeta:\n  theme: report\n---\n\nx\n");
    assert_eq!(out.manifest.theme.name, "academic");
    assert!(!out.warnings.is_empty(), "the unknown key is reported");
}
