# Typography decisions

Why the built-in `academic` theme is set the way it is. Looked up in December
2026; publishers change their templates, so treat the figures as a snapshot.

## What was compared

| Source | What it gives |
|---|---|
| [NeurIPS 2025 style](https://media.neurips.cc/Conferences/NeurIPS2025/Styles.zip) | one column, 5.5 × 9 in text, 10/11 pt, space between paragraphs |
| [ICML 2025 style](https://media.icml.cc/Conferences/ICML2025/Styles/icml2025.zip) | two columns, 6.75 in wide, 0.25 in gutter, 10/11 pt |
| [ICLR 2025 style](https://raw.githubusercontent.com/ICLR/Master-Template/master/iclr2025/iclr2025_conference.sty) | 5.5 × 9 in, 10/11 pt, title 17/20 pt |
| [IEEEtran](https://mirrors.ctan.org/macros/latex/contrib/IEEEtran/IEEEtran.cls) | 10 pt, 1 pc gutter |
| [acmart](https://mirrors.ctan.org/macros/latex/contrib/acmart/acmart.dtx) | 2 pc gutter (sigconf), 10 pt indent, table captions above |
| [USENIX 2019](https://www.usenix.org/sites/default/files/usenix2019_v3.sty) | two columns, 7 × 9 in text, 0.33 in gutter |
| [ACL style](https://raw.githubusercontent.com/acl-org/acl-style-files/master/acl.sty) | 0.6 cm gutter, 1 em indent |
| arXiv [1706.03762](https://arxiv.org/abs/1706.03762), [2106.09685](https://arxiv.org/abs/2106.09685) | measured: letter, 396 pt measure, 11 pt pitch, about 80 characters a line |
| arXiv [1810.04805](https://arxiv.org/abs/1810.04805) | measured: two columns of 218 pt, about 41 characters a line |
| ANLP 2024 proceedings ([example](https://www.anlp.jp/proceedings/annual_meeting/2024/pdf_dir/A1-1.pdf)) | measured: A4, two columns of 230 pt, 10 pt on a 15 pt pitch |
| [IPSJ journal style](https://www.ipsj.or.jp/journal/submit/style.html) | 9.25 pt on 12.8 pt |
| [IEICE guide](https://www.ieice.org/jpn/shiori/iss_2.html) | 24 characters × 88 lines a page |
| [jsclasses](https://raw.githubusercontent.com/texjporg/jsclasses/master/jsclasses.dtx) | 10/16 pt, 1 zw indent, gothic headings |
| [jlreq class](https://raw.githubusercontent.com/abenori/jlreq/master/jlreq.cls) | line pitch 1.7 zw |
| [W3C JLReq](https://www.w3.org/TR/jlreq/) | line gap of 0.5–1 em, about 40 characters as the longest line |
| [Typst charged-ieee](https://raw.githubusercontent.com/typst/templates/main/charged-ieee/lib.typ) | 10 pt, 12 pt gutter |

No template was copied. Conference styles are made for one paper size, one
language and authors who adjust the result by hand; Masu has to hold for any
document in either language.

## Adopted

| Decision | Before → after | Reason |
|---|---|---|
| Margins, one column (top, sides, bottom) | 25, 25, 25 → 25, 30, 27 mm | the measure falls from about 86 to about 80 characters in English and 43 to 40 in Japanese |
| Margins, two columns | 25 mm all → 23, 22, 25 mm | wider columns, as journals set them |
| Body in two columns | 10.5 → 10 pt | with the margins, 213 → 224 pt columns hold about 22 Japanese characters instead of 20 |
| Gutter | 6% (27 pt) → 8 mm (23 pt) | between the narrow gutters of IEEE and ICML and the wide one of acmart |
| Title / subtitle | 17.3 / 12.1 → 18.1 / 11.6 pt | the two were too close in weight |
| Keywords to first heading | 46 → 37 pt between baselines | the front matter no longer drifts away from the text |
| Heading levels | by `#` count → by rank among levels used | a paper written from `##` had subsection-sized sections |
| Wrapped numbered headings | under the number → under the first letter | the number stays findable |
| Title rules | 1.5 / 0.6 → 1.1 / 0.5 pt | the upper rule was heavier than anything else on the page |
| Code | 0.88 → 0.82 of the body | DejaVu Sans Mono has a large x-height and looked bigger than the text |
| Figures | 1.8 → 1.6 em around, caption gap 0.9 → 0.75 em | the caption reads as part of its figure |
| Japanese two columns | leading 0.9 → 0.8 em | short lines are found again easily |
| Title breaks | most even lines → cheapest by penalties | a line ended in "a" or "for" |
| Heading depth | rank among all levels used → place in the outline | numbers and sizes disagreed where a level was skipped |
| Affiliations and contacts | one a line → shared lines when they all fit | a tall column of short lines under the authors |
| Three columns | the two-column page → 20, 15, 22 mm and 9 pt | about 150 pt columns at 10 pt were too short a line |
| Inline code | relative only → never under 7 pt | relative sizes multiplied in notes and tables |

The title penalties are for uneven lines, a short last line, a line ending in an
article, preposition or conjunction, and a number parted from what it counts;
a line starting with a preposition earns a little. They order the candidates
and forbid none. Japanese titles keep the phrase rule.

## Space around headings and equations

The `academic` theme spaces neighbours by what they are to each other. The
engine marks a heading that follows a heading, a block that follows one and the
two sides of an equation; the theme turns a mark into space that takes the place
of what either block asks for. Sizes are multiples of the body size.

| Setting | Before → now |
|---|---|
| Above headings of levels 1, 2, 3 | 2.0, 1.6, 1.3 → 2.2, 1.7, 1.4 |
| Below them | 0.9, 0.7, 0.6 → 1.15, 0.95, 0.8 |
| A heading directly under a level 1, a deeper heading | the space above the lower one → 1.4, 1.15 |
| Above and below an equation | 0.95, or less where a paragraph led into it → 1.2 |
| Above and below an equation of several lines | the same → 1.35 |
| Between equations that follow one another | 0.95 → 0.75 |
| Lists | 0.95, unchanged |

Gaps between the letters on the four papers, medians in points:

| Gap | English, one column | English, two | Japanese, one | Japanese, two |
|---|---|---|---|---|
| Text to level 1 heading | 18.3 → 20.4 | 17.1 → 19.1 | 18.1 → 20.3 | 17.6 → 19.5 |
| Level 1 to level 2 heading | 13.0 → 10.9 | 12.4 → 10.4 | 13.6 → 11.5 | 13.0 → 11.0 |
| Level 1 heading to text | 8.8 → 11.4 | 8.4 → 10.9 | 6.9 → 9.6 | 6.7 → 9.2 |
| Level 2 heading to text | 6.7 → 9.3 | 6.4 → 8.9 | 4.9 → 7.5 | 4.6 → 7.1 |
| Text to equation | 6.4 → 10.0 | 6.7 → 9.7 | 10.6 → 11.6 | 9.3 → 11.3 |
| Equation to text | 9.2 → 11.9 | 7.6 → 11.5 | 8.7 → 11.3 | 8.3 → 10.8 |

Three settings were built from the four papers and compared with the earlier
one. The narrower left equations close to the text that introduces them. The
wider (headings 2.5 and 1.35, equations 1.45) parted equations from their
sentence and added a fifth page to the English two-column paper. The one taken
adds no page to three papers and a seventh to the Japanese one-column paper,
whose sixth was full: its last appendix now starts the next page. The type was
not tightened to take it back.

The same values serve both languages and both layouts; no difference seen on the
pages asked for separate ones. The other themes set none of these and are drawn
as before.

## One serif family

Everything the `academic` theme sets is in Libertinus Serif and Noto Serif JP:
title, headings and their numbers, text, captions, tables, notes, references and
drawn diagrams. Code stays in DejaVu Sans Mono. Title and headings are the Bold
of each family; subtitle, authors, affiliations and text are Regular. Sizes and
spacing were not changed and no rule or ground was added: with the text in the
same family, weight and size still separate the levels on the sample pages.

This reverses the earlier choice of gothic headings for Japanese, which gave a
stronger contrast, as Japanese classes such as jsclasses do. A paper set in one
mincho family was preferred. The cost is that a Japanese subheading stands out
less than it did.

- Japanese emphasis is marked with dots above the characters. Japanese has no
  italic, a change to gothic would break the page, and bold already means strong
  emphasis. The dots are drawn as one dashed line, so that the letters keep
  their spacing and extract as written.
- A font named in the project is used as before.
- A line of a drawn diagram that mixes Japanese and Latin is set whole in Noto
  Serif JP: the engine reshapes such a line in one face, and left to itself
  picks a sans.
- Text in your own SVG files is not touched. List a Japanese serif first in its
  `font-family` if it mixes scripts.
- `report`, `minimal` and `specification` keep their fonts.

## Diagrams

Labels of the academic samples, measured on the finished PDF in points:

| Sample | Before → after |
|---|---|
| English, one column | 5.7 → 9.2 |
| English, two columns | 6.3 → 8.7 |
| Japanese, one column | 5.7 → 7.1 |
| Japanese, two columns | 6.3 → 7.8 |

Mermaid gives every flowchart shape a large least width, which made charts wide
and the page shrank them. Without it, and with less padding, the same manuscript
draws narrower. A second drawing with wrapped labels is used when the first
would print under 8.5 pt. It is tried with two spacings, as closer ranks narrow
some charts and widen others.

On the academic samples the labels now print at 8.9 (English, one column), 8.7
(English, two), 8.1 (Japanese, one) and 9.0 pt (Japanese, two), from 8.9, 8.7,
7.1 and 7.8. Part of the Japanese gain is the sample itself, where one label was
shortened. Wrapping Japanese labels narrower than seven characters was tried and
dropped: it broke words in two, as in フォント解｜決. Masu does not turn a chart
that the author drew left to right.

Labels of 8 to 9 pt are the aim and 7.5 pt the least. A diagram under 7.5 pt is
reported, whether it was fitted to the page or given a `width`; a given width is
never changed. The renderer, the warning, the tests and the documentation share
that figure, less 0.005 pt for rounding: 7.49 pt is reported and 7.50 is not.

## Page breaks

- The explanation after an equation is measured at the width of the column it is
  in, so language, font, inline math and code are counted as they print. Up to
  about three and a half lines it stays with the equation; a longer one may
  break, and the equations stay with its start.
- A second layout, to move a short last section or to balance the last page, is
  taken only if it has the same pages, the same images at the same sizes, no
  equation, table or line of code that newly does not fit, and no diagram with
  smaller labels than before. Elements are compared one by one.

## Not adopted

| Idea | Why not |
|---|---|
| New fonts | Libertinus Serif and Noto Serif JP hold up well; another face would grow the executable for a small gain |
| One box per character for Japanese emphasis dots | the letters spread apart and spaces appeared in extracted text |
| Holding a sentence such as 次のとおりである。 to the listing or table after it | on the Japanese two-column sample it left 205 pt of a column empty instead of 121 |
| Splitting a short listing to fill a column | a command cut in two is harder to read than the space |
| Another monospaced face | Source Code Pro, IBM Plex Mono and Inconsolata were compared; a smaller size solved the problem without a new dependency |
| 10 pt or 11 pt body in one column | 10 pt lengthens the line in characters, 11 pt looks like a textbook |
| English leading of 0.70 em | 0.66 em already gives a 14 pt pitch, looser than the 11 pt of conference styles |
| Japanese leading of 0.85 em in one column | JLReq and jlreq point to the current, more open setting |
| Heading space below of 1.05 / 0.85 / 0.7 em and equations at 1.1 em | equations still read as part of the line above |
| Heading space of 2.5 / 1.35 em and equations at 1.45 em | a page more in English two columns, and equations parted from their sentence |
| Tighter heading space (1.8/0.75, 1.5/0.6, 1.2/0.5 em) | compared on the English and Japanese papers: no page saved, and Japanese subheadings crowd their text |
| Space between paragraphs, as NeurIPS and ICML | the indent is the older convention of journals and of Japanese text |
| Shrinking equations below 70% | they stop being readable; the build reports them instead |
| Removing spaces around references in Japanese | the manuscript is not altered; write `図@fig:x` without spaces |
| Outlining label text with a stroke | it thinned and damaged the letters in the PDF; a white ground does not |
| Turning a wide `LR` chart to `TD` | the direction is the author's |
| Moving a spanning table to the foot of its page | it is on the page that refers to it; floats at the top are the convention of journals |
| Further number alignment in tables | decimal points already line up; aligning signs, exponents and units would guess at what a cell means |
| Numbering only the last part of a broken equation | the engine prints the number on every part and offers no setting |

The `report`, `minimal` and `specification` themes keep their own scale and
margins. They receive the shared fixes only.

## Known trade-off

Things that are not split can leave a column short. Space under the columns of
the Japanese two-column sample, measured from the lowest line of the document:
9 pt under the right column of page 1, 88 pt on page 2, where the listing that
follows is not split, and 125 pt on page 4, where the last appendix does not fit.
That appendix stays whole on page 5 with its columns balanced: splitting it, or
setting the text tighter to save the page, would be worse.

A sentence that introduces a block is held to it when it ends in a colon, runs
into an equation or refers to the figure or table. One that ends in a full stop
is not.

Balancing the last page is given up where it would add a page or shrink an image
to make room.

## Checking

`scripts/layout-check.py` measures headings, spanning figures and the other
rules on the finished PDF, and `scripts/reproducibility.sh` builds every example
repeatedly. Neither replaces looking at the pages. No page has been test
printed.
