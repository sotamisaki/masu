// A paper: trustworthy, and easy to check. Numbered sections, equations,
// figures and tables; a compact title block; the conventions of each language.
#import "/common.typ": *

#let theme(body) = {
  // Japanese has no italics: emphasise in the sans face instead.
  show emph: it => {
    show regex("[\p{Han}\p{Hiragana}\p{Katakana}ー]+"): set text(font: "Noto Sans JP", style: "normal")
    it
  }
  base(body, tokens: (
    title-size: 1.72,
    subtitle-size: 1.1,
    author-size: 1.05,
    title-align: center,
    title-below: 0.7,
    heading-sizes: (1.24, 1.1, 1.0),
    heading-above: (2.0, 1.6, 1.3),
    heading-below: (0.9, 0.7, 0.6),
    leading: 0.66,
    justify: true,
    indent: true,
    table-align: center,
    column-gutter: 8mm,
    references-title: "References",
  ))
}
