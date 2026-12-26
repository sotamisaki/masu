// A paper: trustworthy, and easy to check. Numbered sections, equations,
// figures and tables; a compact title block; the conventions of each language.
#import "/common.typ": *

#let theme(body) = {
  // Japanese has no italics. Emphasis keeps the Mincho of the text and takes a
  // dot over each character, as Japanese typesetting does; bold stays `strong`.
  // The dots are a dashed line with round ends, one dash to a character, so the
  // text itself is untouched. Only the author's emphasis is marked: titles in a
  // reference list are left alone.
  show <masu-emph>: it => {
    show regex("[\p{Han}\p{Hiragana}\p{Katakana}々ー]+"): part => overline(
      stroke: (paint: ink, thickness: 0.15em, cap: "round", dash: (array: (0pt, 1em), phase: 0.5em)),
      offset: -1.02em, extent: 0pt, evade: false, background: false, part,
    )
    it
  }
  base(body, tokens: (
    // Headings and title in the faces of the text: the fonts the author chose.
    cjk-heading-font: none,
    title-size: 1.72,
    subtitle-size: 1.1,
    author-size: 1.05,
    title-align: center,
    title-below: 0.7,
    summary-below: 0.875,
    heading-sizes: (1.24, 1.1, 1.0),
    heading-above: (2.2, 1.7, 1.4),
    heading-below: (1.15, 0.95, 0.8),
    heading-stack: (1.4, 1.15),
    math-above: 1.2,
    math-below: 1.2,
    math-tall: 1.35,
    math-run: 0.75,
    leading: 0.66,
    justify: true,
    indent: true,
    table-align: center,
    column-gutter: 8mm,
    references-title: "References",
  ))
}
