// A specification: precise, and built for looking things up. Ruled and numbered
// sections, contents, and a header that says which section a page is in.
#import "/common.typ": *

#let theme(body) = {
  show emph: it => {
    show regex("[\p{Han}\p{Hiragana}\p{Katakana}ー]+"): set text(weight: "bold", style: "normal")
    it
  }
  base(body, tokens: (
    title-size: 1.75,
    title-rule: true,
    date-style: "iso",
    section-rule: true,
    heading-sizes: (1.3, 1.12, 1.0),
    heading-above: (2.3, 1.7, 1.4),
    heading-below: (0.8, 0.65, 0.55),
    leading: 0.66,
    leading-cjk: 0.82,
    toc: "auto",
    header: "{title} | | {section}",
    footer: "{page} / {total}",
  ))
}
