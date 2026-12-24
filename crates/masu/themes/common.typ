// Shared layout for the built-in themes. `/config.typ` is generated per build
// and only contains validated values.
#import "/config.typ": cfg, meta

#let labels = if cfg.lang == "ja" {
  (abstract: "概要", keywords: "キーワード", contents: "目次", sep: "、")
} else {
  (abstract: "Abstract", keywords: "Keywords", contents: "Contents", sep: ", ")
}

#let accent = rgb(cfg.accent)
#let muted = luma(90)

#let task-box(done) = {
  box(
    width: 0.72em, height: 0.72em, stroke: 0.6pt, baseline: 0.02em,
    if done { align(center + horizon, text(size: 0.65em)[✓]) },
  )
  h(0.45em)
}

#let figure-image(path, alt: none, width: auto) = image(path, alt: alt, width: width)

#let thematic-break() = block(width: 100%, align(center, line(length: 30%, stroke: 0.5pt + luma(160))))

#let admonition(title, body) = block(
  width: 100%, inset: (left: 1em, y: 0.2em), stroke: (left: 2pt + accent),
  { strong(title); parbreak(); body },
)

#let data-table(columns: 1, align: (), header: (), ..cells) = {
  let rule = 0.8pt + black
  if cfg.table-style == "grid" {
    table(columns: columns, align: align, stroke: 0.5pt + luma(150), table.header(..header.map(strong)), ..cells)
  } else {
    table(
      columns: columns, align: align, stroke: none,
      table.hline(stroke: rule),
      table.header(..header.map(strong), table.hline(stroke: 0.5pt + black)),
      ..cells,
      table.hline(stroke: rule),
    )
  }
}

#let fill-template(template) = context {
  let out = template
    .replace("{title}", if meta.title == none { "" } else { meta.title })
    .replace("{date}", if meta.date == none { "" } else { meta.date })
    .replace("{page}", str(counter(page).get().first()))
    .replace("{total}", str(counter(page).final().first()))
  out
}

// "left | center | right"; a single part is centred.
#let running(template) = {
  let parts = template.split("|").map(p => p.trim())
  set text(size: 0.85em, fill: muted)
  if parts.len() == 1 {
    align(center, fill-template(parts.at(0)))
  } else {
    let left-part = parts.at(0)
    let mid = if parts.len() == 3 { parts.at(1) } else { "" }
    let right-part = parts.last()
    grid(
      columns: (1fr, auto, 1fr), column-gutter: 1em,
      align(left, fill-template(left-part)),
      align(center, fill-template(mid)),
      align(right, fill-template(right-part)),
    )
  }
}

#let author-block() = {
  if meta.authors.len() == 0 { return }
  let people = meta.authors.map(a => {
    a.name
    if a.marks.len() > 0 { super(a.marks.map(str).join(",")) }
  })
  block(people.join(labels.sep))
  set text(size: 0.85em, fill: muted)
  for (i, affiliation) in meta.affiliations.enumerate() {
    block(spacing: 0.5em, { super(str(i + 1)); affiliation })
  }
  for a in meta.authors {
    let contact = ()
    if a.email != none { contact.push(link("mailto:" + a.email, a.email)) }
    if a.orcid != none { contact.push(link("https://orcid.org/" + a.orcid, "ORCID " + a.orcid)) }
    if contact.len() > 0 {
      block(spacing: 0.5em, { a.name; ": "; contact.join(" · ") })
    }
  }
}

#let publication-line() = {
  let parts = ()
  if meta.date != none { parts.push(meta.date) }
  if meta.doi != none { parts.push(link("https://doi.org/" + meta.doi, "doi:" + meta.doi)) }
  if parts.len() > 0 {
    block(text(size: 0.85em, fill: muted, parts.join(" · ")))
  }
}

#let abstract-block() = {
  if meta.abstract != none {
    block(width: 100%, inset: (x: 1.5em), above: 1.6em, {
      set align(left)
      set par(first-line-indent: 0pt)
      block(below: 0.8em, strong(labels.abstract))
      meta.abstract
    })
  }
  if meta.keywords.len() > 0 {
    block(width: 100%, inset: (x: 1.5em), {
      set align(left)
      strong(labels.keywords + ": ")
      meta.keywords.join(labels.sep)
    })
  }
}

#let has-title-block = meta.title != none or meta.authors.len() > 0 or meta.abstract != none

#let title-block(alignment: center, title-size: 1.7em) = {
  set align(alignment)
  set par(first-line-indent: 0pt, justify: false)
  if meta.title != none {
    block(below: 1em, text(size: title-size, weight: "bold", hyphenate: false, meta.title))
  }
  if meta.subtitle != none { block(text(size: 1.15em, meta.subtitle)) }
  author-block()
  publication-line()
  abstract-block()
  v(1.2em)
}

// Page, text and element rules common to every theme.
#let base(body, title: title-block, heading-font: none) = {
  let footer = if cfg.footer != none { running(cfg.footer) } else if cfg.page-numbers {
    align(center, context counter(page).display("1"))
  } else { none }
  set page(
    paper: cfg.paper, flipped: cfg.landscape, margin: cfg.margin, columns: cfg.columns,
    header: if cfg.header != none { running(cfg.header) } else { none },
    footer: footer,
  )
  set columns(gutter: 6%)
  set text(
    font: cfg.fonts, size: cfg.font-size, lang: cfg.lang, fill: rgb(cfg.text-color),
    cjk-latin-spacing: auto,
  )
  set par(leading: cfg.line-spacing, justify: cfg.justify, spacing: cfg.line-spacing + 0.55em)
  set heading(numbering: if cfg.number-headings { "1.1" } else { none })
  show heading: it => {
    set text(font: if heading-font == none { cfg.fonts } else { heading-font }, hyphenate: false)
    set par(justify: false)
    set block(above: 1.6em, below: 0.9em)
    it
  }
  // A section without a number is referred to by its title.
  show ref: it => {
    let el = it.element
    if el != none and el.func() == heading and el.numbering == none { link(it.target, el.body) } else { it }
  }
  show link: it => if type(it.dest) == str { text(fill: accent, it) } else { it }
  show raw: set text(font: cfg.mono-fonts, size: 1.1em)
  show raw.where(block: true): it => block(
    width: 100%, fill: luma(246), inset: 0.8em,
    { set par(justify: false, leading: 0.55em); it },
  )
  set table(inset: (x: 0.6em, y: 0.45em))
  show table: set par(justify: false)
  show table: set text(size: if cfg.columns > 1 { 0.88em } else { 1em })
  show figure.where(kind: table): set figure.caption(position: top)
  show figure.where(kind: table): set block(breakable: true)
  show figure: set block(above: 1.3em, below: 1.3em)
  show figure.caption: set text(size: 0.9em)
  set footnote.entry(separator: line(length: 25%, stroke: 0.5pt))
  set math.equation(supplement: if cfg.lang == "ja" { "式" } else { auto })
  show quote.where(block: true): it => block(inset: (left: 1em, y: 0.2em), stroke: (left: 1.5pt + luma(170)), it.body)
  set bibliography(title: auto)

  if has-title-block {
    if cfg.columns > 1 {
      place(top, float: true, scope: "parent", block(width: 100%, title()))
    } else {
      title()
    }
  }
  if cfg.toc {
    block(below: 1.5em, outline(title: labels.contents, depth: cfg.toc-depth, indent: auto))
  }
  body
}
