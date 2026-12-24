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

// Rules are thin and grey so that the text stays in front.
#let hairline = 0.4pt + luma(185)
#let table-rule = 0.6pt + luma(135)
#let side-rule(paint) = (left: 0.6pt + paint)
#let code-fill = luma(249)

// Syntax colours, all dark enough to read on `code-fill` and in greyscale print.
#let code-theme = {
  let entry(scope, colour) = (
    "<dict><key>scope</key><string>" + scope + "</string><key>settings</key><dict>"
      + "<key>foreground</key><string>" + colour + "</string></dict></dict>"
  )
  bytes(
    "<?xml version=\"1.0\" encoding=\"UTF-8\"?><plist version=\"1.0\"><dict><key>settings</key><array>"
      + "<dict><key>settings</key><dict><key>foreground</key><string>#1c1c1c</string></dict></dict>"
      + entry("comment", "#565b63")
      + entry("keyword, storage", "#7d2432")
      + entry("string", "#245a30")
      + entry("constant", "#7a4100")
      + entry("entity.name, support.function, support.macro, variable.function", "#24446f")
      + entry("entity.name.type, support.type, support.class", "#4d3373")
      + "</array></dict></plist>",
  )
}
#let japanese = cfg.lang == "ja"

#let task-box(done) = {
  box(
    width: 0.72em, height: 0.72em, stroke: 0.6pt, baseline: 0.02em,
    if done { align(center + horizon, text(size: 0.65em)[✓]) },
  )
  h(0.45em)
}

#let figure-image(path, alt: none, width: auto) = image(path, alt: alt, width: width)

#let thematic-break() = block(
  width: 100%, above: 1.8em, below: 1.8em,
  align(center, line(length: 24%, stroke: hairline)),
)

// The label and the body share one left edge, also in themes that indent paragraphs.
#let admonition(title, body) = block(
  width: 100%, inset: (left: 1em, y: 0.25em), stroke: side-rule(accent.lighten(45%)),
  {
    set par(first-line-indent: 0pt)
    block(below: 0.7em, sticky: true, text(size: 0.92em, weight: "bold", fill: accent, title))
    body
  },
)

#let data-table(columns: 1, align: (), header: (), ..cells) = {
  if cfg.table-style == "grid" {
    table(columns: columns, align: align, stroke: hairline, table.header(..header.map(strong)), ..cells)
  } else {
    table(
      columns: columns, align: align, stroke: none,
      table.hline(stroke: table-rule),
      table.header(..header.map(strong), table.hline(stroke: hairline)),
      ..cells,
      table.hline(stroke: table-rule),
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
    box(a.name)
    if a.marks.len() > 0 { super(a.marks.map(str).join(",")) }
  })
  block(above: 1.3em, below: 0.75em, text(size: 1.05em, people.join(labels.sep)))
  set text(size: 0.85em, fill: muted)
  set block(spacing: 0.55em)
  for (i, affiliation) in meta.affiliations.enumerate() {
    block({ super(str(i + 1)); affiliation })
  }
  for a in meta.authors {
    let contact = ()
    if a.email != none { contact.push(link("mailto:" + a.email, a.email)) }
    if a.orcid != none { contact.push(link("https://orcid.org/" + a.orcid, "ORCID " + a.orcid)) }
    if contact.len() > 0 {
      block({ a.name; ": "; contact.join(" · ") })
    }
  }
}

#let publication-line() = {
  let parts = ()
  if meta.date != none { parts.push(meta.date) }
  if meta.doi != none { parts.push(link("https://doi.org/" + meta.doi, "doi:" + meta.doi)) }
  if parts.len() > 0 {
    block(above: 0.8em, text(size: 0.85em, fill: muted, parts.join("  ·  ")))
  }
}

#let abstract-block(inset) = {
  set align(left)
  set par(first-line-indent: 0pt, justify: cfg.justify)
  set text(size: 0.95em)
  if meta.abstract != none {
    block(width: 100%, inset: (x: inset), above: 2.2em, {
      block(below: 0.75em, sticky: true, strong(labels.abstract))
      meta.abstract
    })
  }
  if meta.keywords.len() > 0 {
    block(width: 100%, inset: (x: inset), above: 1em, {
      strong(labels.keywords)
      h(0.8em)
      meta.keywords.join(labels.sep)
    })
  }
}

#let has-title-block = meta.title != none or meta.authors.len() > 0 or meta.abstract != none

// `rule` closes a left-aligned title block with one hairline.
#let title-block(alignment: center, title-size: 1.75em, rule: false) = {
  set align(alignment)
  set par(first-line-indent: 0pt, justify: false)
  if meta.title != none {
    block(below: 0.9em, {
      set par(leading: 0.5em)
      text(size: title-size, weight: "bold", hyphenate: false, meta.title)
    })
  }
  if meta.subtitle != none { block(above: 0.8em, text(size: 1.15em, fill: muted, meta.subtitle)) }
  author-block()
  publication-line()
  abstract-block(if alignment == center { 2em } else { 0pt })
  if rule {
    block(above: 1.5em, below: 0pt, line(length: 100%, stroke: hairline))
    v(0.6em)
  } else {
    v(1.4em)
  }
}

// Page, text and element rules common to every theme.
#let base(body, title: title-block, heading-font: none) = {
  let footer = if cfg.footer != none { running(cfg.footer) } else if cfg.page-numbers {
    align(center, context counter(page).display("1"))
  } else { none }
  // The title block already says what a running header would, so page 1 has none.
  let header = if cfg.header == none { none } else {
    context if not has-title-block or counter(page).get().first() > 1 { running(cfg.header) }
  }
  set page(
    paper: cfg.paper, flipped: cfg.landscape, margin: cfg.margin, columns: cfg.columns,
    header: header,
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
    set par(justify: false, first-line-indent: 0pt)
    block(above: if it.level == 1 { 1.9em } else { 1.5em }, below: 0.9em, sticky: true, {
      if it.numbering != none {
        counter(heading).display(it.numbering)
        h(0.8em)
      }
      it.body
    })
  }
  // A section without a number is referred to by its title. Japanese puts the
  // number where the language does: "1.1節", "式(1)", "図1".
  show ref: it => {
    let el = it.element
    if el == none { return it }
    let number(c) = numbering(el.numbering, ..c.at(el.location()))
    if el.func() == heading {
      if el.numbering == none { link(it.target, el.body) }
      else if japanese { link(it.target, number(counter(heading)) + "節") }
      else { it }
    } else if japanese and el.func() == figure {
      link(it.target, { el.supplement; number(el.counter) })
    } else if japanese and el.func() == math.equation and el.numbering != none {
      link(it.target, { "式"; number(counter(math.equation)) })
    } else { it }
  }
  show link: it => if type(it.dest) == str { text(fill: accent, it) } else { it }
  show raw: set text(font: cfg.mono-fonts, size: 1.1em)
  set raw(theme: code-theme)
  show raw.where(block: true): it => block(
    width: 100%, fill: code-fill, inset: (x: 1em, y: 0.9em), above: 1.2em, below: 1.2em,
    { set par(justify: false, leading: 0.6em); it },
  )
  set list(indent: 0.5em, body-indent: 0.6em, marker: ([•], [–]))
  set enum(indent: 0.5em, body-indent: 0.6em)
  set table(inset: (x: 0.8em, y: 0.5em))
  show table: set par(justify: false)
  show table: set text(size: if cfg.columns > 1 { 0.88em } else { 1em })
  show figure.where(kind: table): set figure.caption(position: top)
  show figure.where(kind: table): set block(breakable: true)
  show figure: set block(above: 1.6em, below: 1.6em)
  set figure(gap: 0.9em)
  show figure.caption: it => {
    set text(size: 0.9em)
    set par(justify: false)
    strong({
      it.supplement
      if not japanese [ ]
      context it.counter.display(it.numbering)
      if not japanese [.]
    })
    h(if japanese { 1em } else { 0.6em })
    it.body
  }
  set footnote.entry(separator: line(length: 20%, stroke: hairline), gap: 0.65em)
  set math.equation(supplement: if cfg.lang == "ja" { "式" } else { auto })
  show quote.where(block: true): it => block(
    width: 100%, inset: (left: 1em, y: 0.25em), stroke: side-rule(luma(185)),
    { set par(first-line-indent: 0pt); it.body },
  )
  set bibliography(title: auto)

  if has-title-block {
    if cfg.columns > 1 {
      place(top, float: true, scope: "parent", block(width: 100%, title()))
    } else {
      title()
    }
  }
  if cfg.toc {
    show outline.entry: set block(above: 0.7em)
    show outline.entry.where(level: 1): set block(above: 0.95em)
    block(below: 1.1em, sticky: true, text(
      font: if heading-font == none { cfg.fonts } else { heading-font },
      size: 1.1em, weight: "bold", labels.contents,
    ))
    block(below: 2em, outline(title: none, depth: cfg.toc-depth, indent: 1.4em))
  }
  body
}
