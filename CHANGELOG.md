# Changelog

## 0.1.0 (unreleased)

First version: Markdown to reproducible PDF with four themes, math,
cross-references, citations, build manifests and verification; CLI, Rust,
Python and JavaScript APIs, MCP server and Agent Skill.

The built-in themes share a set of design tokens and adapt to the document:
contents only for long documents, page numbers only past one page, Japanese
typography for Japanese text. The last page of a multi-column document is
balanced, lead-in paragraphs stay with what they introduce, numeric table columns
align, and alerts are weighted by severity. Table columns are sized to reduce
wrapping, notes in a table are lettered and kept under it, and equations stay
with the text that explains them. Nothing held in one piece may run off the
page: tall tables, listings and derivations break instead.

The `academic` theme is set like a paper: wider side margins in one column,
its own margins and 10 pt text in two, a heading hierarchy that starts at the
highest level used, hanging numbers on wrapped headings, "References" over the
reference list, and space around displays and lists. In every theme, table
columns do not split short Japanese phrases where there is room, wide captioned
diagrams span both columns, and an equation too wide to be shrunk is reported
(`equation-too-wide`). The reasons are in [docs/typography.md](docs/typography.md).

English titles break between phrases, heading depth follows the outline rather
than the count of `#`, only an opening heading can become the title, short
affiliations share a line, and three columns have their own defaults.

The `academic` theme is set in one serif family in English and Japanese, headings
included, and marks Japanese emphasis with dots. A front matter key written
twice is an error.

Diagram labels print near the size of the text, on grounds that hide the line
under them; those under 7.5 pt are reported (`diagram-text-too-small`). Lines of
code too long for their column are marked and reported (`code-line-wrapped`). Endings
and short reference lists stay whole, a long explanation may break after its
equation, and an equation of many lines breaks across pages. A table
that is too wide is fitted step by step or reported (`table-cell-overflow`,
`table-too-wide`) instead of running off the page.

In `academic`, headings that follow one another are set closer than a heading
after text, text starts further under its heading, and equations have more room
than lists. A heading is no longer left at the foot of a page when the short
last section under it is moved on. The condition of a LaTeX `cases` row is set
apart from its value.

`title_rule` (`none`, `ruled`, `top`, `bottom`) sets the title between rules in
any theme.

```` ```mermaid ```` blocks are drawn in-process by merman, with the document's
fonts. The minimum Rust version is 1.95.

A `v*` tag publishes to GitHub Releases, npm and PyPI, with checksums,
provenance and attestations; see [docs/release.md](docs/release.md).

Balancing the last page of a multi-column document takes fewer passes, and
release packaging, the layout checks and the reproducibility check run their
work side by side.
