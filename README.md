# Masu

**Reproducible documents, anywhere.**

Masu is a portable, reproducible document compiler for humans and AI agents.
It turns Markdown into PDF for papers, technical reports, white papers and
specifications, in English and Japanese.

- **One executable.** Typesetting engine, fonts and themes are inside. No TeX,
  browser, system fonts or administrator rights.
- **Reproducible.** The same version, sources, fonts and settings give the same
  bytes. Every build writes a manifest that `masu verify` can check.
- **Offline.** It contains no network code path for documents: nothing is
  downloaded while compiling.
- **Strict.** Unsupported syntax, unknown math commands, missing references,
  citations and glyphs are errors with a file and line, not silent omissions.
- **One core** behind the command line, Rust, Python, JavaScript and MCP.

> **Status: 0.1.0, not published yet.** No release or registry package exists at
> the time of writing. Build from source as below.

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

## Quick start

```sh
git clone https://github.com/sotamisaki/masu && cd masu
sh scripts/fetch-fonts.sh          # pinned, checksum-verified fonts (once)
cargo install --locked --path crates/masu-cli

masu init mydoc
masu build mydoc/paper.md     # -> mydoc/paper.pdf + manifest
masu verify mydoc/paper.pdf --rebuild
```

## What you can write

CommonMark and GitHub Flavored Markdown, footnotes, LaTeX-style math, front
matter, numbered figures, tables and equations with cross-references, BibTeX
citations with CSL styles, table of contents, one to three columns, headers and
footers. ```` ```mermaid ```` blocks become diagrams without a browser or any
file of your own. Graphviz, PlantUML and raw HTML are **not** rendered; they are
reported as errors. See [Markdown syntax](docs/markdown.md).

## Title rules

Any theme can set the title between rules; none does unless asked.

```yaml
---
title: A Paper
title_rule: ruled   # none (default), ruled, top or bottom
---
```

Samples of all four, with their PDFs, are in
[examples/title-rules](examples/title-rules). Details:
[Configuration](docs/configuration.md#title-rules).

## Documentation

| | |
|---|---|
| [Quick start](docs/quickstart.md) | [Installation](docs/installation.md) |
| [CLI reference](docs/cli.md) | [Configuration](docs/configuration.md) |
| [Markdown syntax](docs/markdown.md) | [Theme development](docs/themes.md) |
| [Rust API](docs/rust-api.md) | [Python API](docs/python-api.md) |
| [JavaScript API](docs/javascript-api.md) | [MCP integration](docs/mcp.md) |
| [Agent Skill and AI bundle](docs/agent-skill.md) | [Reproducibility](docs/reproducibility.md) |
| [Architecture](docs/architecture.md) | [Security model](docs/security.md) |
| [Contributing](CONTRIBUTING.md) | [Release process](docs/release.md) |
| [Dependencies and licenses](docs/licenses.md) | [Changelog](CHANGELOG.md) |

For Japanese documents, set `language: ja` to typeset with Japanese fonts and
Japanese labels. See [examples/japanese/paper.md](examples/japanese/paper.md).

## License

MIT for Masu itself. The executable also contains third-party code, fonts
and citation styles under their own licenses; see
[docs/licenses.md](docs/licenses.md).
