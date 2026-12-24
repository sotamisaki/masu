#import "/common.typ": *

#let theme(body) = {
  show heading.where(level: 1): set text(size: 1.35em)
  show heading.where(level: 2): set text(size: 1.15em)
  show emph: it => {
    show regex("[\p{Han}\p{Hiragana}\p{Katakana}ー]+"): set text(font: "Noto Sans JP", style: "normal")
    it
  }
  base(
    body,
    title: () => title-block(alignment: left, title-size: 2em, rule: true),
    heading-font: ("Source Sans 3", "Noto Sans JP"),
  )
}
