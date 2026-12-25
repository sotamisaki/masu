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

`title_rule` (`none`, `ruled`, `top`, `bottom`) sets the title between rules in
any theme.

```` ```mermaid ```` blocks are drawn in-process by merman, with the document's
fonts. The minimum Rust version is 1.95.
