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

### And a third level under it

#### Fourth, fifth and sixth levels

##### Set at the size of the third

###### And told apart by tone

A paragraph after six headings in a row.

## A heading that is long enough to be broken onto a second line, so that the space around a wrapped heading can be seen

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

- a list directly under a heading;
- and its second item.

## 見出しの直後の表

| Key | Value |
|:--|--:|
| epsilon | 5 |

## A figure under a heading: 図と見出し

![The same box again.](box.svg){#fig:again width=90pt}

## Quotation under a heading

> A quotation that opens a section, with 日本語の語句 set among the English.

## Note under a heading

> [!NOTE]
> A note that opens a section.

## Code under a heading

```text
a listing that opens a section
```

Text with a footnote.[^one]

[^one]: A footnote of one line.
