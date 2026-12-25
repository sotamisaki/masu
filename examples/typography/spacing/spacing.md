---
title: "Vertical rhythm"
authors: [{ name: "Example Author", affiliation: "Example University" }]
abstract: |
  Every pair of neighbouring elements that the engine spaces apart, in one
  document, for inspection. The content is illustrative.
keywords: [spacing, rhythm]
---

# First section

## A heading directly under a heading

A paragraph after a heading. It is followed by a second paragraph.

A second paragraph, which introduces a list:

- an item of the list;
- another item:
    1. a nested item;
    2. and one more.
- a last item.

A paragraph after the list, then an equation.

$$
a^2 + b^2 = c^2
$$

$$
e^{i\pi} + 1 = 0
$$

where the two equations form a run. A paragraph before a figure, see @fig:box.

![A plain box with a short caption.](box.svg){#fig:box}

| Key | Value |
|:--|--:|
| alpha | 1 |
| beta | 2 |

Table: A table directly after a figure. {#tbl:first}

| Key | Value |
|:--|--:|
| gamma | 3 |
| delta | 4 |

Table: A table directly after a table, with a caption long enough that it has to
run over more than one line and is therefore set flush left. {#tbl:second}

A paragraph after a captioned table.

> A quotation of one paragraph.
>
> And a second paragraph within the same quotation.

> [!IMPORTANT]
> A note with two paragraphs.
>
> The second one.

A paragraph after a note.

```text
a listing followed directly by a heading
```

## Heading after a listing

Text with a footnote.[^one]

[^one]: A footnote of one line.
