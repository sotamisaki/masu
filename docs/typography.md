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
draws narrower. A second, narrower drawing with wrapped labels is used when the
first would print under 8 pt. The Japanese samples stay below the 8.5 to 9 pt
aimed at: their chart is a long `LR` chain, and turning it would change what the
author wrote.

## Not adopted

| Idea | Why not |
|---|---|
| New fonts | Libertinus Serif and Noto Serif JP hold up well; another face would grow the executable for a small gain |
| Mincho bold for Japanese headings | Noto Serif JP Bold stands out too little from the text; the sans headings of Japanese classes read better |
| Another monospaced face | Source Code Pro, IBM Plex Mono and Inconsolata were compared; a smaller size solved the problem without a new dependency |
| 10 pt or 11 pt body in one column | 10 pt lengthens the line in characters, 11 pt looks like a textbook |
| English leading of 0.70 em | 0.66 em already gives a 14 pt pitch, looser than the 11 pt of conference styles |
| Japanese leading of 0.85 em in one column | JLReq and jlreq point to the current, more open setting |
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

A heading, the line introducing an equation, the equation and the first lines
explaining it move together. In two columns this can leave a column short, as on
the first page of the Japanese two-column sample, where about 190 pt are needed
and 120 pt are free. Parting them would be worse.

Balancing the last page is given up where it would add a page or shrink an image
to make room.

## Checking

`scripts/layout-check.py` measures headings, spanning figures and the other
rules on the finished PDF, and `scripts/reproducibility.sh` builds every example
repeatedly. Neither replaces looking at the pages. No page has been test
printed.
