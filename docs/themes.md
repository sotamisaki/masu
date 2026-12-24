# Theme development

A theme is a directory containing:

- `theme.typ`, exporting `theme(body)`;
- optionally `theme.toml` with default [settings](configuration.md).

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
a `title` is set as its title. In Japanese, headings use a sans face, lines are
more open, and alert labels and dates are written in Japanese.

In every theme, headers stay on one line (a long title or section name is cut
with an ellipsis), wrapped titles and headings get lines of similar length, and
sections are separated by space rather than rules.

## Design tokens

Sizes, spacing and behaviour are tokens with shared defaults. Override any of
them; sizes and spaces are multiples of the body size.

```typst
#let theme(body) = base(body, tokens: (
  heading-sizes: (1.4, 1.2, 1.0),
  section-rule: true, // off in the built-in themes
  toc: "auto",
))
```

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
