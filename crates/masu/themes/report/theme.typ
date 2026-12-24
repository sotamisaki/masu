// A report: read to decide. The summary comes first and stands out, sections
// are easy to find again, and every page says which document it belongs to.
#import "/common.typ": *

#let theme(body) = {
  show emph: it => {
    show regex("[\p{Han}\p{Hiragana}\p{Katakana}ー]+"): set text(font: "Noto Sans JP", style: "normal")
    it
  }
  base(body, tokens: (
    title-size: 2.1,
    title-rule: true,
    summary-style: "summary",
    heading-font: ("Source Sans 3", "Noto Sans JP"),
    heading-sizes: (1.45, 1.18, 1.03),
    heading-above: (2.4, 1.7, 1.35),
    heading-below: (0.9, 0.7, 0.6),
    leading: 0.72,
    toc: "auto",
    header: " | | {title}",
  ))
}
