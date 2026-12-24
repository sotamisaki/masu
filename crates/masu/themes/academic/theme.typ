#import "/common.typ": *

#let theme(body) = {
  // Japanese has no italics: emphasise in the sans face instead.
  show emph: it => {
    show regex("[\p{Han}\p{Hiragana}\p{Katakana}ー]+"): set text(font: "Noto Sans JP", style: "normal")
    it
  }
  set par(first-line-indent: (amount: 1em, all: false))
  show heading.where(level: 1): set text(size: 1.2em)
  show heading.where(level: 2): set text(size: 1.08em)
  show heading.where(level: 3): set text(size: 1em)
  base(body)
}
