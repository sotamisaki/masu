# Masu

**Reproducible documents, anywhere.**

Masu compiles Markdown into PDF for papers, technical reports, white papers and
specifications, in English and Japanese. It is one executable, made for people
and AI agents alike.

![Pages made by Masu: a paper with math, a title between rules, a report and a specification](docs/assets/preview.png)

> **Status: 0.1.0, not published yet.** There is no release or registry package.
> Build from source as described under [Installation](#installation).

**Contents:** [Features](#features) · [Samples](#samples) · [Installation](#installation) ·
[Quick start](#quick-start) · [Writing](#writing) · [Usage](#usage) ·
[Automation and AI agents](#automation-and-ai-agents) ·
[Reproducibility](#reproducibility) · [Limitations](#limitations) ·
[Documentation](#documentation) · [The name](#the-name)

## Features

- **Nothing else to install.** The typesetting engine, fonts and themes are
  inside the executable. No TeX, browser, system fonts or administrator rights.
- **Reproducible.** The same version, sources, fonts and settings give the same
  bytes. Every build writes a manifest that `masu verify` can check.
- **Offline.** Nothing is downloaded while a document is compiled.
- **Strict.** Unsupported syntax, unknown math commands and missing references,
  citations or glyphs are errors with a file and line, not silent omissions.
- **Made for papers.** Math, cross-references, BibTeX and CSL, footnotes,
  numbered figures and tables, multiple columns and Japanese line breaking.
- **Diagrams included.** Mermaid blocks are drawn during the build.
- **One core** behind the command line, Rust, Python, JavaScript and MCP.

### Is Masu the right tool?

Use it when you write in Markdown and want a finished PDF that anyone can
rebuild byte for byte. Choose something else if you need:

| You need | Consider |
|---|---|
| LaTeX packages, TikZ or a journal's LaTeX class | LaTeX |
| HTML, Word or EPUB output | Pandoc or Quarto |
| Code that runs while the document is built | Quarto |
| Full programmatic control of the layout | Typst |

## Samples

Each page below is drawn from the PDF beside its source, built with the current
code. The names, data and references in them are invented.

<table>
<tr>
<td width="33%" valign="top"><a href="examples/academic/english-single/paper.pdf"><img src="docs/assets/examples/academic-english-single.png" alt="First page of the Academic, English sample"></a><br>Academic, English: <a href="examples/academic/english-single/paper.pdf">PDF</a> · <a href="examples/academic/english-single/paper.md">Markdown</a></td>
<td width="33%" valign="top"><a href="examples/academic/english-double/paper.pdf"><img src="docs/assets/examples/academic-english-double.png" alt="First page of the Academic, English, two columns sample"></a><br>Academic, English, two columns: <a href="examples/academic/english-double/paper.pdf">PDF</a> · <a href="examples/academic/english-double/paper.md">Markdown</a></td>
<td width="33%" valign="top"><a href="examples/academic/japanese-single/paper.pdf"><img src="docs/assets/examples/academic-japanese-single.png" alt="First page of the Academic, Japanese sample"></a><br>Academic, Japanese: <a href="examples/academic/japanese-single/paper.pdf">PDF</a> · <a href="examples/academic/japanese-single/paper.md">Markdown</a></td>
</tr>
<tr>
<td width="33%" valign="top"><a href="examples/academic/japanese-double/paper.pdf"><img src="docs/assets/examples/academic-japanese-double.png" alt="First page of the Academic, Japanese, two columns sample"></a><br>Academic, Japanese, two columns: <a href="examples/academic/japanese-double/paper.pdf">PDF</a> · <a href="examples/academic/japanese-double/paper.md">Markdown</a></td>
<td width="33%" valign="top"><a href="examples/report/report.pdf"><img src="docs/assets/examples/report.png" alt="First page of the Report sample"></a><br>Report: <a href="examples/report/report.pdf">PDF</a> · <a href="examples/report/report.md">Markdown</a></td>
<td width="33%" valign="top"><a href="examples/minimal/essay.pdf"><img src="docs/assets/examples/minimal.png" alt="First page of the Minimal sample"></a><br>Minimal: <a href="examples/minimal/essay.pdf">PDF</a> · <a href="examples/minimal/essay.md">Markdown</a></td>
</tr>
<tr>
<td width="33%" valign="top"><a href="examples/specification/spec.pdf"><img src="docs/assets/examples/specification.png" alt="First page of the Specification sample"></a><br>Specification: <a href="examples/specification/spec.pdf">PDF</a> · <a href="examples/specification/spec.md">Markdown</a></td>
<td width="33%" valign="top"><a href="examples/features/paper.pdf"><img src="docs/assets/examples/features.png" alt="First page of the Features sample"></a><br>Features: <a href="examples/features/paper.pdf">PDF</a> · <a href="examples/features/paper.md">Markdown</a></td>
<td width="33%" valign="top"><a href="examples/diagrams/diagrams.pdf"><img src="docs/assets/examples/diagrams.png" alt="First page of the Diagrams sample"></a><br>Diagrams: <a href="examples/diagrams/diagrams.pdf">PDF</a> · <a href="examples/diagrams/diagrams.md">Markdown</a></td>
</tr>
</table>

`sh scripts/examples.sh <masu>` rebuilds the PDFs.

## Installation

Only building from source works today. You need:

- Rust 1.95 or newer (the repository pins 1.100.0 for `rustup`)
- `curl`, to fetch the pinned fonts once
- about 8 GB of free disk and several minutes for the first build

```sh
git clone https://github.com/sotamisaki/masu && cd masu
sh scripts/fetch-fonts.sh                      # checksum-verified fonts
cargo install --locked --path crates/masu-cli  # installs `masu`
masu doctor                                    # versions, fonts, self-test
```

| Platform | State |
|---|---|
| macOS arm64 | built and tested |
| macOS x86-64 | built; tested under Rosetta 2 only |
| Linux arm64 and x86-64 (static, musl) | built; tested in containers |
| Windows arm64 and x86-64 | cross-compiled, **never run** |

More in [Installation](docs/installation.md).

## Quick start

```sh
masu init mydoc                  # masu.toml, paper.md, references.bib
masu build mydoc/paper.md        # -> mydoc/paper.pdf and its manifest
masu verify mydoc/paper.pdf --rebuild
```

`init` never overwrites a file. To try another layout:

```sh
masu build mydoc/paper.md --theme report -o report.pdf
```

## Writing

A document is Markdown with optional YAML front matter:

````markdown
---
title: A Short Report
authors: [{ name: "A. Author", affiliation: "Example University" }]
date: 2026-01-15
language: en
---

# Method {#sec:method}

The build is described in @fig:flow and measured in @tbl:results.

```mermaid
flowchart LR
  A[Draft] --> B[Build] --> C([PDF])
```

Figure: From draft to PDF {#fig:flow}

| Method   | Score |
|:---------|------:|
| Baseline |  0.71 |
| Proposed |  0.84 |

Table: Example numbers. {#tbl:results}

Inline math such as $a^2 + b^2 = c^2$ and numbered equations:

$$
E = mc^2
$$ {#eq:energy}

Footnotes[^1] work too.

[^1]: Like this one.
````

| To write | Use |
|---|---|
| Cross-reference | `{#sec:x}`, `{#fig:x}`, `{#tbl:x}`, `{#eq:x}` and `@sec:x` |
| Citation | `[@key]` with `bibliography: refs.bib` |
| Figure | `![Caption](image.svg){#fig:x width=80%}` |
| Page break | `<!-- pagebreak -->` |
| Rules around the title | `title_rule: ruled` ([samples](examples/title-rules)) |

GitHub Flavored Markdown, alerts and task lists are supported. Full reference:
[Markdown syntax](docs/markdown.md). Larger samples:
[features](examples/features/paper.md) ·
[Japanese](examples/japanese/paper.md) ·
[specification](examples/specification/spec.md) ·
[diagrams](examples/diagrams/diagrams.md).
Papers of fictional research, to see the layout at length:
[English](examples/academic/english-single/paper.md),
[English in two columns](examples/academic/english-double/paper.md),
[Japanese](examples/academic/japanese-single/paper.md) and
[Japanese in two columns](examples/academic/japanese-double/paper.md).

For Japanese documents, set `language: ja` to typeset with Japanese conventions
and labels.

## Usage

| Command | Does |
|---|---|
| `masu init [dir]` | start a project |
| `masu build [file]` | write the PDF and manifest |
| `masu check [file]` | report problems without writing anything |
| `masu verify <pdf>` | check a PDF against its manifest |
| `masu themes` | list the themes |
| `masu doctor` | show versions and fonts, run a self-test |
| `masu mcp` | serve the Model Context Protocol |

Use `-` as the file to read standard input:

```sh
echo '# Hello' | masu build - -o hello.pdf
```

### Themes and settings

| Theme | For |
|---|---|
| `academic` (default) | serif paper with numbered sections and equations |
| `report` | technical report with contents and a left-aligned title |
| `minimal` | quiet sans-serif layout without numbering |
| `specification` | numbered specification with contents and running header |

Settings go in front matter, in `masu.toml`, or on the command line. The command
line wins, then front matter, then `masu.toml`, then the theme.

```toml
# masu.toml
[document]
source = "paper.md"
output = "paper.pdf"

[layout]
theme = "report"
paper = "a4"
columns = 2
```

```sh
masu build paper.md --columns 2 --set font_size=10pt --set toc=true
```

All keys: [Configuration](docs/configuration.md). Your own layout:
[Theme development](docs/themes.md).

### When a build fails

Problems are reported together, with their location and often a hint:

```text
error[unsupported-html]: raw HTML is not supported: `<div>x</div>`
  --> paper.md:5
  hint: use Markdown syntax, or put the HTML in a code block to show it literally
error[missing-reference]: no element is labelled `fig:missing`
  --> paper.md:3
```

A `missing-glyph` error means no font can draw a character (emoji are not
bundled). Add a font in a directory listed in `[build] font_dirs`; system fonts
are never used.

## Automation and AI agents

`--json` prints exactly one JSON object on standard output, and exit codes say
what went wrong:

| Code | Meaning |
|---|---|
| 0 | success |
| 1 | the document has errors |
| 2 | bad arguments, configuration or front matter |
| 3 | verification mismatch or failed self-test |
| 4 | a file could not be read or written |

```sh
masu --json check paper.md
```

- **MCP:** `claude mcp add masu -- masu mcp --root "$PWD"`, or see
  [MCP integration](docs/mcp.md) for other clients.
- **Agent Skill:** [skills/masu](skills/masu/SKILL.md) teaches an agent the
  syntax and how to react to errors. There is also a
  [portable bundle](docs/agent-skill.md) for Linux sandboxes.
- **Libraries:** [Rust](docs/rust-api.md), [Python](docs/python-api.md) and
  [JavaScript/TypeScript](docs/javascript-api.md).

## Reproducibility

```sh
masu build paper.md                  # writes paper.pdf.manifest.json
masu verify paper.pdf --rebuild      # inputs, versions and bytes
```

The manifest records the versions, settings and hashes of the sources, assets,
fonts, theme and output. Keep it next to the PDF, and commit `masu.toml` with
your sources. Identical bytes are promised only for the same Masu version; the
environments that have been compared are listed in
[Reproducibility](docs/reproducibility.md).

## Limitations

- No raw HTML, LaTeX packages or macros, or remote images.
- Graphviz and PlantUML are not rendered. Mermaid layout can differ from
  mermaid.js, and labels cannot contain math or icon packs.
- Wide diagrams and formulas are scaled down to fit and can become small,
  especially in columns.
- The executable is large, about 90–100 MB, because it carries its fonts.
- There are no CPU or memory limits. Run untrusted documents under your own;
  see the [security model](docs/security.md).

## Documentation

| | |
|---|---|
| [Quick start](docs/quickstart.md) | [Installation](docs/installation.md) |
| [CLI reference](docs/cli.md) | [Configuration](docs/configuration.md) |
| [Markdown syntax](docs/markdown.md) | [Theme development](docs/themes.md) |
| [Architecture](docs/architecture.md) | [Security model](docs/security.md) |
| [Release process](docs/release.md) | [Changelog](CHANGELOG.md) |
| [Typography decisions](docs/typography.md) | [Reproducibility](docs/reproducibility.md) |

## Contributing

Bug reports and patches are welcome; start with [CONTRIBUTING.md](CONTRIBUTING.md)
and [AGENTS.md](AGENTS.md). A small Markdown file that reproduces the problem and
the output of `masu doctor` help most. Report vulnerabilities privately, as
described in [SECURITY.md](SECURITY.md).

## The name

Masu is named after the 枡 (*masu*), a traditional Japanese measuring box used
to measure a fixed volume of rice, sake and the like accurately. The name
carries that idea over to document generation:

- **Consistency**: documents are typeset to a common standard.
- **Reproducibility**: the same input and settings give the same output.
- **Standardization**: the result should not depend on the machine it runs on.
- **Simplicity**: complex typesetting is offered as a simple tool.

Just as a 枡 measures a fixed volume, Masu turns Markdown into PDF by a fixed
standard. In a phrase: **a tool that sets documents by the same measure.**

## Acknowledgements

Masu stands on [Typst](https://github.com/typst/typst),
[comrak](https://github.com/kivikakk/comrak),
[hayagriva](https://github.com/typst/hayagriva),
[merman](https://github.com/Latias94/merman), and the Noto, Source Sans,
Libertinus, New Computer Modern and DejaVu fonts.

## License

[MIT](LICENSE) for Masu itself. The executable also contains third-party code,
fonts and citation styles under their own licenses; see
[Dependencies and licenses](docs/licenses.md).
