// A specification: precise, and built for looking things up. Numbered sections
// set off by space, contents, and a header that says which section a page is in.
#import "/common.typ": *

#let theme(body) = {
  show emph: it => {
    show regex("[\p{Han}\p{Hiragana}\p{Katakana}ー]+"): set text(weight: "bold", style: "normal")
    it
  }
  base(body, tokens: (
    title-size: 1.75,
    date-style: "iso",
    heading-sizes: (1.3, 1.12, 1.0),
    heading-above: (2.7, 1.9, 1.5),
    heading-below: (0.8, 0.65, 0.55),
    leading: 0.66,
    leading-cjk: 0.82,
    toc: "auto",
    header: "{title} | | {section}",
    footer: "{page} / {total}",
  ))
}
