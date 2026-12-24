#import "/common.typ": *

#let theme(body) = {
  show emph: it => {
    show regex("[\p{Han}\p{Hiragana}\p{Katakana}ー]+"): set text(weight: "bold", style: "normal")
    it
  }
  show heading.where(level: 1): set text(size: 1.3em)
  show heading.where(level: 2): set text(size: 1.12em)
  base(body, title: () => title-block(alignment: left, title-size: 1.75em, rule: true))
}
