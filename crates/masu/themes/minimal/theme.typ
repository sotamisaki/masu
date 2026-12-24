// Nothing but the text: a narrow measure, generous leading, no numbering and no
// furniture beyond a page number when there is more than one page.
#import "/common.typ": *

#let theme(body) = {
  show emph: it => {
    show regex("[\p{Han}\p{Hiragana}\p{Katakana}ー]+"): set text(weight: "bold", style: "normal")
    it
  }
  base(body, tokens: (
    title-size: 1.6,
    summary-style: "lead",
    heading-sizes: (1.22, 1.08, 1.0),
    heading-above: (2.1, 1.7, 1.4),
    heading-below: (0.8, 0.65, 0.55),
    leading: 0.78,
    leading-cjk: 0.95,
  ))
}
