---
name: masu
description: Compile Markdown into reproducible, publication-quality PDF (papers, technical reports, white papers, specifications, Japanese and English) with math, citations, cross-references and verifiable builds, fully offline. Use when asked to produce, typeset, check or verify a PDF from Markdown.
---

# Masu

`masu` is one executable that turns Markdown into PDF. It needs no network,
browser, TeX, administrator rights or system fonts.

## Get it

Use the first that applies:

1. `masu --version` already works.
2. A portable bundle was provided: unpack it, then `sh setup.sh` (prints the path
   of a verified executable).
3. With a package index available: `pip install masu` or `npm install masu`.
4. From a source checkout: `sh scripts/fetch-fonts.sh && cargo install --locked --path crates/masu-cli`.

Do not claim a method works before you have run it. `masu doctor` runs a
self-test.

## Workflow

```sh
masu init mydoc                      # masu.toml, paper.md, references.bib
masu check mydoc/paper.md --json     # validate; writes nothing
masu build mydoc/paper.md -o paper.pdf --theme academic
masu verify paper.pdf --rebuild      # bytes match the manifest and a fresh build
```

Run `check` first, fix every error, then `build`, then look at the pages if you
can render them: exit code 0 does not prove the layout is good.

Never invent citations, data or results to silence a diagnostic, and do not
rewrite the author's text without telling them.

## Markdown that works

CommonMark and GitHub Flavored Markdown (tables, task lists, strikethrough,
autolinks, footnotes, `> [!NOTE]` alerts), plus:

| Need | Write |
|---|---|
| Metadata | YAML front matter: `title`, `authors` (`name`, `affiliation`, `orcid`, `email`), `abstract`, `keywords`, `date` (YYYY-MM-DD), `doi`, `language` |
| Math | `$x$`, `\(x\)`, `$$x$$`, `\[x\]`, or a ```` ```math ```` block |
| Labels | `# Title {#sec:a}`, `$$x$$ {#eq:a}`, `![Caption](f.svg){#fig:a width=80%}` |
| Table caption | a line `Table: Caption {#tbl:a}` after the table, separated by a blank line |
| References | `@sec:a`, `@eq:a`, `@fig:a`, `@tbl:a` |
| Citations | `[@key]`, `[@a; @b, p. 3]`, `@key`; set `bibliography: refs.bib` (BibTeX or Hayagriva YAML) and optionally `csl: apa` or a `.csl` file |
| Page break | `<!-- pagebreak -->` |
| Bibliography position | `<!-- bibliography -->` (default: at the end) |

A ```` ```mermaid ```` block is drawn during the build; do not pre-render it to
SVG. Caption it with a following `Figure: Caption {#fig:a}` line.

Not supported, and reported as errors: raw HTML, remote images, Graphviz and
PlantUML, math or icons inside Mermaid labels, LaTeX packages and macros
(`\newcommand`, TikZ, `\color`).

## Layout

Themes: `academic` (default), `report`, `minimal`, `specification`, or a
directory containing `theme.typ`. Any setting can be given on the command line:

```sh
masu build paper.md --set paper=a5 --set columns=2 --set margin="20mm 18mm" \
  --set font_size=10pt --set toc=true --set header="{title} | | {date}"
```

Precedence: command line, front matter, `masu.toml`, theme defaults.

## When something fails

Use `--json`; each diagnostic has `code`, `message`, `file`, `line`, `hint`.
Exit codes: 1 document, 2 arguments or configuration, 3 verification mismatch,
4 files.

| Code | Action |
|---|---|
| `missing-reference`, `duplicate-label`, `invalid-label` | fix the label or the reference |
| `missing-citation`, `missing-bibliography` | ask the author for the source; add it to the `.bib` |
| `math` | rewrite with supported LaTeX; the message names the command |
| `unsupported-html`, `unsupported-diagram` | use Markdown, or include a rendered image |
| `remote-image` | save the image into the project (ask before downloading) |
| `path-denied` | move the file inside the project, or set `--root` |
| `missing-glyph` | add a font to `[build] font_dirs` (emoji are not bundled) |

## Reproducibility

The same Masu version, sources, fonts and settings give the same bytes.
No current time is embedded; set `SOURCE_DATE_EPOCH` to record a timestamp.
Keep `<output>.pdf.manifest.json` with the PDF and use `verify --rebuild`.
Do not promise identical output across versions, or on platforms nobody has
measured.

## MCP

`masu mcp --root <project>` serves `validate_document`, `build_document`,
`list_themes`, `verify_document` and `get_environment` over stdio.
