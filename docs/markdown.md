# Markdown syntax

CommonMark plus GitHub Flavored Markdown: headings, emphasis, lists, task lists,
tables with alignment, block quotes, links, images, fenced code with syntax
highlighting, strikethrough, autolinks, footnotes (also `^[inline]`), and alerts
(`> [!NOTE]`).

## Front matter

```yaml
---
title: A title
authors:
  - name: A. Author
    affiliation: Example University
    orcid: 0000-0000-0000-0000
abstract: One paragraph.
keywords: [one, two]
date: 2026-01-31
language: en
bibliography: references.bib
csl: apa
---
```

See [all settings](configuration.md).

## Math

`$x$` and `\(x\)` inline; `$$x$$`, `\[x\]` or a ```` ```math ```` block for
display. A paragraph containing only display math is a numbered equation;
`\nonumber` or a starred environment removes the number.

Supported: Greek letters and common symbols, operators, relations, arrows,
`\frac` family, `\binom`, `\sqrt`, accents, `\mathbb`/`\mathcal`/`\mathfrak` and
other alphabets, `\text`, `\operatorname`, `\left…\right`, `\big…`, spacing,
`\overbrace`/`\underbrace`, `\overset`/`\underset`, and the environments
`matrix`, `pmatrix`, `bmatrix`, `Bmatrix`, `vmatrix`, `Vmatrix`, `smallmatrix`,
`array` (centred columns only), `cases`, `aligned`, `align`, `split`,
`gathered`, `gather`, `equation`.

Anything else (`\newcommand`, `\color`, TikZ, `\displaystyle`, …) is a `math`
error naming the command. Masu never guesses.

## Labels and references

| Element | Define | Refer |
|---|---|---|
| Section | `## Method {#sec:method}` | `@sec:method` |
| Equation | `$$ E=mc^2 $$ {#eq:e}` or `\label{eq:e}` | `@eq:e` |
| Figure | `![Caption](fig.svg){#fig:a width=80%}` alone in a paragraph | `@fig:a` |
| Table | a paragraph `Table: Caption {#tbl:a}` after the table | `@tbl:a` |

`{.unnumbered}` removes a heading number. `[text](#heading-slug)` links work as on
GitHub.

## Citations

`[@key]`, `[@a; @b, p. 3]`, or `@key` in running text. The bibliography is placed
at the end, or at `<!-- bibliography -->`.

## Page breaks

`<!-- pagebreak -->`, or a paragraph containing only `\pagebreak` or `\newpage`.

## Images

Local PNG, JPEG, GIF, SVG and WebP, by relative path inside the project. Remote
and `data:` URLs are refused.

## Not supported

- Raw HTML (except `<br>` and the two comments above): `unsupported-html`.
- Mermaid, Graphviz, PlantUML: `unsupported-diagram`. Rendering them would need
  a browser or an external program, which would break offline reproducibility.
  Render to SVG yourself and include the image.
- Words before a citation inside the brackets (`[see @key]`):
  `unsupported-citation`. Write `see [@key]`.

## Known limitations

- In two or three columns a long display equation can run into the gutter, and
  wide tables get cramped. Masu does not detect this; look at the pages.
- `\[@key]` (escaped bracket) is still read as a citation. Use a code span to
  show citation syntax literally.
