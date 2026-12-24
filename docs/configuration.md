# Configuration reference

## Precedence

Highest first: command line or API call → front matter → `masu.toml` →
theme defaults (`theme.toml`) → built-in defaults.

`masu.toml` is the nearest one at or above the source file (never above an
explicit `--root`). Unknown fields produce an `unknown-field` warning; wrong
types are errors.

## masu.toml

```toml
[document]
source = "paper.md"
output = "paper.pdf"
title = "A title"
authors = [{ name = "A. Author", affiliation = "Example University" }]
language = "en"

[layout]
theme = "academic"
paper = "a4"
columns = 1

[bibliography]
source = "references.bib"
style = "ieee"

[build]
manifest = true
reproducible = true   # always on; `false` only warns
offline = true        # always on; `false` only warns
font_dirs = ["fonts"]
```

## Settings

All of these are accepted in front matter, in `[layout]`, with `--set`, and in
the APIs' `settings`. `[document]` accepts the document group only.

| Key | Value |
|---|---|
| `title`, `subtitle`, `abstract`, `doi` | string |
| `authors` (or `author`) | name, or list of names or `{ name, affiliation, orcid, email }` |
| `keywords` | list of strings |
| `date` | `YYYY-MM-DD`; also becomes the PDF creation date |
| `language` | e.g. `en`, `ja` |
| `theme` | `academic`, `report`, `minimal`, `specification`, or a directory |
| `paper` | e.g. `a4`, `a5`, `us-letter` |
| `landscape` | boolean |
| `margin` | one to four lengths, CSS order: `"20mm 18mm"` |
| `columns` | 1–3 |
| `balance_columns` | boolean, default `true`: even out the columns of the last page |
| `font`, `cjk_font`, `mono_font` | family name of a bundled or `font_dirs` font |
| `font_size` | length, e.g. `10.5pt` |
| `line_spacing` | length, e.g. `0.7em` |
| `justify`, `toc`, `number_headings`, `number_equations`, `page_numbers` | boolean |
| `toc_depth` | integer |
| `header`, `footer` | `"left \| center \| right"` with `{title}`, `{date}`, `{section}`, `{page}`, `{total}`; `""` turns the theme's own off |
| `table_style` | `booktabs` or `grid` |
| `accent_color`, `text_color` | `#rrggbb` |
| `bibliography` | `.bib` or Hayagriva `.yml` file |
| `citation_style` (or `csl`) | built-in CSL name or `.csl` file |

Some settings have no single default. When you leave them out, the theme decides
from the language and the length of the document; when you set them, your value
is used.

| Key | Left out |
|---|---|
| `toc` | `report` and `specification` add contents from four pages and six headings of levels 1–2 |
| `justify` | on for `academic` and for Japanese |
| `line_spacing` | per theme, wider for Japanese |
| `page_numbers` | shown once there is more than one page |
| `header`, `footer` | per theme; a theme's header never appears on the first page |

`{section}` is the number and title of the first top-level section starting on
the page, or else of the one continuing onto it.

Paths in settings are relative to the file that states them and must stay inside
the project root.

## Fonts

Built in: Noto Serif JP and Noto Sans JP (regular and bold), Source Sans 3,
Libertinus Serif, New Computer Modern, DejaVu Sans Mono. System fonts are never
used. Add others with `[build] font_dirs`. A character that no selected font can
draw stops the build with `missing-glyph`; emoji are not bundled.
