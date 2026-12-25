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

A key written twice is an error. See [all settings](configuration.md).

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

A heading stands one step below the nearest heading of a higher level before
it, whatever the number of `#`: after `## Introduction`, a `####` heading is
numbered 1.1 and set like any other subsection. Contents, bookmarks and
references follow the same outline.

Without `title` in the front matter, a `#` heading is the title only when it
opens the document and is the only one.

## Titles

A title or subtitle in Latin script is broken between phrases where it can be:
lines of similar length, no short last line, and no article or preposition left
at the end of one. To choose the breaks yourself, write the title as a YAML
block with one line per line.

## Citations

`[@key]`, `[@a; @b, p. 3]`, or `@key` in running text. The bibliography is placed
at the end, or at `<!-- bibliography -->`.

## Page breaks

`<!-- pagebreak -->`, or a paragraph containing only `\pagebreak` or `\newpage`.

## Tables, alerts and page breaks

- A column of numbers without an alignment marker is aligned right, on the
  decimal point. `:--`, `:-:` and `--:` are always honoured.
- Tables of up to 12 rows are not split, unless they are taller than 80% of
  the page. Longer ones keep at least two rows together at each end, when those
  rows are low enough to share a page, and repeat the header.
- A single word left on the last line of a table cell is avoided where another
  line break allows it.
- A table that does not fit on one line per row breaks its lines where it comes
  out lowest. One that still does not fit is, in turn: padded less; broken
  after the punctuation of addresses and identifiers; set smaller, down to 82%
  and never under 7 pt; spanned over the page's columns, if it has a caption;
  and broken inside any long word or name (`table-cell-overflow` when a name
  had to be cut). What remains too wide is warned of as `table-too-wide`.
- A footnote referenced from a table cell becomes a lettered note under that
  table, once per distinct text. On a table that runs over pages the notes
  follow the last row. Footnotes in the text and in captions stay at the foot
  of the page.
- In columns, a captioned table of at most 25 rows spans the page if it has five
  or more columns, or does not fit in one.
- Alerts grow stronger with consequence: `NOTE` and `TIP` are quiet,
  `IMPORTANT` takes the accent, `WARNING` and `CAUTION` have a heavier rule.
- A short paragraph ending in a colon before a list, quotation, code or table,
  one that refers to the figure or table right after it, and one running into a
  display equation, stays with what follows.
- A display equation stays with the short paragraph that explains it, one
  starting with "where", "with", "here", "in which", "ここで" or "ただし", or with
  "Where" or "Here" when it also has an inline formula. Up to four equations in
  a row stay together with that paragraph, unless the group is taller than 40%
  of the page. Before a long explanation the equations hold on to its first
  lines only, so that no large hole is left.
- An equation of more than 20 lines may break between them. The PDF engine
  prints its number on each part.
- A reference list shorter than 35% of the page is kept whole, and an entry is
  never cut in two. A short last section left alone on the last page, apart from
  its heading, moves over together with it.
- A code listing of up to 14 lines and 1,200 bytes is not split.
- A line of code too long for the column by up to 8% makes that listing a
  little smaller instead. A longer one runs on, indented and marked with a drawn
  hook, and is warned of as `code-line-wrapped`. The hook is not text, so it is
  not copied; the line break a viewer adds there is, and some viewers also join
  a word broken after a hyphen. A line of more than a dozen rows, as in
  minified text, is wrapped without hooks so that it can cross a page.
- `<!-- pagebreak -->` always wins over these rules.

## Images

Local PNG, JPEG, GIF, SVG and WebP, by relative path inside the project. Remote
and `data:` URLs are refused.

Text in an SVG uses the first family it names that is available. For Japanese
text, name the Japanese face first (`font-family="Noto Serif JP, Libertinus
Serif"`): a line that mixes scripts, set in a Latin face, falls back to a face
of the engine's choosing, which may be sans. The image itself is never changed.

## Mermaid diagrams

A ```` ```mermaid ```` block is drawn when the document is built. No SVG file,
browser or network is involved, and the same source gives the same PDF.

````markdown
```mermaid {width=80%}
flowchart TD
  A[Draft] --> B([PDF])
```

Figure: How a build runs {#fig:flow}
````

- The `Figure:` line, separated by a blank line, numbers the diagram so that
  `@fig:flow` can refer to it. It is optional, and so is `width`.
- Labels use the document's fonts and are printed a little smaller than the body
  text. A diagram that is wider than the column, or taller than most of the
  page, is scaled down, and its labels with it. A flowchart is first redrawn
  with labels wrapped narrower, and a captioned one may span the columns. Labels
  that still print under 7.5 pt, also at a `width` you gave, are warned of as
  `diagram-text-too-small`, with the size and the line; 8 to 9 pt reads well, and
  `TD` often reads better than a long `LR` chart.
- A label on a line has a white ground, so that the line does not run through
  it. This applies to diagrams Masu draws, not to your own SVG files.
- Diagrams are greyscale. An `%%{init}%%` directive or a `style` line in the
  diagram changes that for one diagram.
- Rendering is by [merman](https://github.com/Latias94/merman) 0.13.1, a Rust
  implementation of Mermaid. Layout can differ in detail from mermaid.js, so
  look at the result.
- These are errors, not silent omissions: invalid syntax (`invalid-diagram`),
  math or a character no font can draw, and images, icon packs or `fa:` icons
  (`unsupported-diagram`). HTML in a label other than `<br>` is printed as
  written. `click` actions are ignored with a warning.
- Diagrams are not available in the abstract.

## Not supported

- Raw HTML (except `<br>` and the two comments above): `unsupported-html`.
- Graphviz (`dot`) and PlantUML: `unsupported-diagram`. Write the diagram in
  Mermaid, or draw an SVG with its own tool and include the image.
- Words before a citation inside the brackets (`[see @key]`):
  `unsupported-citation`. Write `see [@key]`.

## Known limitations

- A display equation wider than its column is set smaller, down to 70%; beyond
  that it still runs into the margin and the build warns `equation-too-wide`.
  Break long formulas yourself, with `aligned` or `split`.
- A table that continues onto another page repeats its header but is not marked
  "continued": the layout engine drops rows when a repeated header depends on
  the page.
- Japanese titles and headings break between approximate phrases, not by
  morphological analysis.
- `\[@key]` (escaped bracket) is still read as a citation. Use a code span to
  show citation syntax literally.
