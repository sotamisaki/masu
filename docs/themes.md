# Theme development

A theme is a directory containing:

- `theme.typ`, exporting `theme(body)`;
- optionally `theme.toml` with default [settings](configuration.md). A
  `[two_columns]` table in it holds the defaults that apply, over the others,
  in two columns, and `[three_columns]` those for three. A theme without
  `[three_columns]` uses `[two_columns]` for both:

  ```toml
  margin = "25mm 30mm 27mm"
  font_size = "10.5pt"

  [two_columns]
  margin = "23mm 22mm 25mm"
  font_size = "10pt"
  ```

```typst
#import "/common.typ": *

#let theme(body) = {
  show heading.where(level: 1): set text(size: 1.3em)
  base(body)
}
```

`common.typ` is Masu's shared layout (title block, abstract, headers,
tables, references); `base(body)` applies it with the resolved settings, which
are also available from `/config.typ`. Both are internal to Masu 0.x and
may change between versions.

## Built-in themes

| Theme | Made for | What it does |
|---|---|---|
| `academic` | trust and checking | centred title, numbered sections, first-line indent, justified, centred tables |
| `report` | understanding and deciding | prominent summary, large sans headings, contents for long documents, title on every later page |
| `minimal` | reading | narrow measure, generous leading, no numbering, abstract set as a lead |
| `specification` | precision and lookup | numbered sections, contents, current section in the header, ISO dates, page of total |

All four share these rules: heading levels the document does not use are left
out of the numbers, and a single top-level heading that opens a document without
a `title` is set as its title. The highest heading level the text uses is set
as the first level, so a paper written from `##` looks the same as one written
from `#`, and a skipped level leaves no hole in the numbers. A wrapped numbered heading lines up under its first letter. In Japanese, headings use a sans face, lines are
more open, and alert labels and dates are written in Japanese.

In every theme, headers stay on one line (a long title or section name is cut
with an ellipsis), wrapped titles and headings get lines of similar length, and
sections are separated by space rather than rules.

## Lines

Lines only show structure, and their weight says which kind:

| Role | Weight and grey | Used for |
|------|-----------------|----------|
| Structure | 0.6 pt, mid grey | top and bottom of a table |
| Division | 0.4 pt, light grey | under a table header, grid lines, footnotes |
| Severity | 0.6 to 2.4 pt | alerts, heavier with consequence |
| Title | 1.1 pt dark above, 0.5 pt mid below | only with [`title_rule`](configuration.md#title-rules) |

The differences are in weight and lightness, so they survive monochrome print.

Images are placed as they are: Masu does not restyle a figure. For figures that
sit well with the built-in themes, at their printed size use frames around
0.6 pt in grey (`#8c8c8c`), connectors a step darker (`#555555`) with small
filled arrowheads, and labels in near-black at about the size of the body text.
`examples/features/figure.svg` is drawn this way.

## Design tokens

Sizes, spacing and behaviour are tokens with shared defaults. Override any of
them; sizes and spaces are multiples of the body size. `title-rule` takes the
same values as the [`title_rule`](configuration.md#title-rules) setting, which
overrides it; `true`, its earlier form, still draws a line under the whole
title block.

```typst
#let theme(body) = base(body, tokens: (
  heading-sizes: (1.4, 1.2, 1.0),
  section-rule: true, // off in the built-in themes
  toc: "auto",
))
```

A few tokens act on neighbours. Unset, as they are by default, nothing changes:

- `heading-stack: (under a level 1, under a deeper one)`: the space between two
  headings with nothing between them. Once set, a list, listing, table, figure
  or equation right under a heading also starts `heading-below` under it.
- `math-above`, `math-below`, `math-tall`, `math-run`: the space above and below
  an equation, both sides of one set on several lines, and between equations
  that follow one another. Set all four; without `math-above`, equations take
  `display-spacing` as lists do.

The full list with defaults is `default-tokens` in
[`common.typ`](../crates/masu/themes/common.typ).

```sh
masu build paper.md --theme ./themes/mine
```

The directory must be inside the project root, holds at most 64 files and
16 MiB, and subdirectories are ignored. Themes cannot load Typst packages or
reach the network, but a theme is code that controls what the page says: review
themes you did not write. The theme's hash is recorded in the manifest.

The built-in themes are in
[`crates/masu/themes`](../crates/masu/themes); copy one to start.
