// Shared layout for the built-in themes. `/config.typ` is generated per build
// and only contains validated values. `auto` there means the author said nothing
// and the theme decides.
#import "/config.typ": cfg, meta

#let japanese = cfg.lang == "ja"
#let size = cfg.font-size

#let labels = if japanese {
  (abstract: "概要", summary: "要約", keywords: "キーワード", contents: "目次", sep: "、")
} else {
  (abstract: "Abstract", summary: "Summary", keywords: "Keywords", contents: "Contents", sep: ", ")
}

// ---------------------------------------------------------------------------
// Design tokens. A theme changes any of these with `base(body, tokens: (..))`.
// Sizes and spaces are multiples of the body size.
#let default-tokens = (
  // Type scale: title, then heading levels 1, 2 and 3 and below.
  title-size: 1.75,
  heading-sizes: (1.3, 1.12, 1.0),
  // More space above a heading than below ties it to what it introduces.
  heading-above: (2.0, 1.6, 1.35),
  heading-below: (0.85, 0.7, 0.6),
  heading-font: none, // none: the body face (Japanese: always a sans face)
  section-rule: false, // a hairline over each top-level section
  // Paragraphs
  leading: 0.7,
  leading-cjk: 0.9, // Japanese needs more air between lines than Latin text
  justify: false,
  indent: false, // first-line indent instead of space between paragraphs
  // Title block
  title-align: left,
  title-rule: false,
  summary-style: "abstract", // "abstract", "summary" or "lead"
  date-style: "long", // "long" or "iso"
  // Navigation: used only when the author says nothing
  toc: false, // "auto": contents for documents long enough to need them
  header: none,
  footer: auto, // auto: a page number once there is more than one page
  table-align: left,
)

#let ink = rgb(cfg.text-color)
#let accent = rgb(cfg.accent)
#let muted = luma(92)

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

// ---------------------------------------------------------------------------
// Components called from the document.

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

// The five standard alert labels follow the document language; a title the
// author wrote is left as it is.
#let alert-labels = (Note: "注", Tip: "ヒント", Important: "重要", Warning: "警告", Caution: "注意")

// The label and the body share one left edge, also in themes that indent paragraphs.
#let admonition(title, body) = block(
  width: 100%, inset: (left: 1em, y: 0.25em), above: 1.3em, below: 1.3em,
  stroke: side-rule(accent.lighten(45%)),
  {
    set par(first-line-indent: 0pt)
    block(below: 0.7em, sticky: true, text(size: 0.92em, weight: "bold", fill: accent,
      if japanese { alert-labels.at(title, default: title) } else { title },
    ))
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

// ---------------------------------------------------------------------------
// Running header and footer.

// The top-level section a page belongs to.
#let current-section() = {
  let page = here().page()
  let all = query(heading.where(level: 1))
  let on = all.filter(h => h.location().page() == page)
  let found = if on.len() > 0 { on.first() } else {
    all.filter(h => h.location().page() < page).at(-1, default: none)
  }
  if found == none { return }
  if found.numbering != none {
    numbering(found.numbering, ..counter(heading).at(found.location()))
    h(0.6em)
  }
  found.body
}

// Text with {title}, {date}, {section}, {page} and {total}.
#let fill-template(template) = context {
  let values = (
    title: if meta.title == none { "" } else { meta.title },
    date: if meta.date == none { "" } else { meta.date },
    page: str(counter(page).get().first()),
    total: str(counter(page).final().first()),
  )
  for (index, part) in template.split("{section}").enumerate() {
    if index > 0 { current-section() }
    for (key, value) in values { part = part.replace("{" + key + "}", value) }
    part
  }
}

// "left | center | right"; a single part is centred. Empty parts give their room
// to the others, so that a long title stays on one line.
#let running(template) = {
  let parts = template.split("|").map(p => p.trim())
  set text(size: 0.82em, fill: muted)
  set par(first-line-indent: 0pt, justify: false, leading: 0.5em)
  if parts.len() == 1 { return align(center, fill-template(parts.first())) }
  let (first, last) = (parts.first(), parts.last())
  let mid = if parts.len() == 3 { parts.at(1) } else { "" }
  if mid != "" {
    grid(
      columns: (1fr, auto, 1fr), column-gutter: 1.5em,
      align(left, fill-template(first)), align(center, fill-template(mid)), align(right, fill-template(last)),
    )
  } else if first == "" {
    align(right, fill-template(last))
  } else if last == "" {
    align(left, fill-template(first))
  } else {
    grid(
      columns: (1fr, auto), column-gutter: 2em,
      align(left, fill-template(first)), align(right, fill-template(last)),
    )
  }
}

// ---------------------------------------------------------------------------
// Title block.

// Japanese sets every heading in the sans face.
#let heading-fonts(t) = if japanese {
  ("Source Sans 3", "Noto Sans JP")
} else if t.heading-font == none { cfg.fonts } else { t.heading-font }

#let display-date(style) = {
  let parts = meta.date.split("-")
  if style == "iso" or parts.len() != 3 { return meta.date }
  let (year, month, day) = parts.map(int)
  if japanese { str(year) + "年" + str(month) + "月" + str(day) + "日" } else {
    datetime(year: year, month: month, day: day).display("[month repr:long] [day padding:none], [year]")
  }
}

#let has-title-block = meta.title != none or meta.authors.len() > 0 or meta.abstract != none

#let title-block(t) = {
  set align(t.title-align)
  set par(first-line-indent: 0pt, justify: false)
  let centred = t.title-align == center
  if meta.title != none {
    block(below: size * 0.9, {
      set par(leading: 0.5em)
      text(
        size: size * t.title-size, weight: "bold", hyphenate: false,
        font: heading-fonts(t),
        meta.title,
      )
    })
  }
  if meta.subtitle != none { block(above: size * 0.7, text(size: 1.15em, fill: muted, meta.subtitle)) }

  // Who and when, as one quiet group under the title.
  if meta.authors.len() > 0 {
    let people = meta.authors.map(a => {
      box(a.name)
      if a.marks.len() > 0 and meta.affiliations.len() > 1 { super(a.marks.map(str).join(",")) }
    })
    block(above: size * 1.3, below: size * 0.7, people.join(labels.sep))
  }
  {
    set text(size: 0.85em, fill: muted)
    set block(spacing: size * 0.5)
    for (i, affiliation) in meta.affiliations.enumerate() {
      block({ if meta.affiliations.len() > 1 { super(str(i + 1)) }; affiliation })
    }
    for a in meta.authors {
      let contact = ()
      if a.email != none { contact.push(link("mailto:" + a.email, a.email)) }
      if a.orcid != none { contact.push(link("https://orcid.org/" + a.orcid, "ORCID " + a.orcid)) }
      if contact.len() > 0 {
        block({ if meta.authors.len() > 1 { a.name; h(0.6em) }; contact.join("  ·  ") })
      }
    }
    let parts = ()
    if meta.date != none { parts.push(display-date(t.date-style)) }
    if meta.doi != none { parts.push(link("https://doi.org/" + meta.doi, "doi:" + meta.doi)) }
    if parts.len() > 0 { block(above: size * 0.8, parts.join("  ·  ")) }
  }

  // What the reader should know before reading on.
  {
    set align(left)
    let inset = if centred { 2em } else { 0em }
    set par(justify: cfg.justify == true or (cfg.justify == auto and (t.justify or japanese)))
    if meta.abstract != none {
      block(width: 100%, inset: (x: inset), above: size * 2.2, {
        if t.summary-style == "lead" {
          set text(size: 1.08em, fill: ink.lighten(15%))
          meta.abstract
        } else {
          let summary = t.summary-style == "summary"
          set text(size: if summary { 1.04em } else { 0.94em })
          block(below: size * 0.7, sticky: true, strong(if summary { labels.summary } else { labels.abstract }))
          meta.abstract
        }
      })
    }
    if meta.keywords.len() > 0 {
      block(width: 100%, inset: (x: inset), above: size, {
        set text(size: 0.88em, fill: muted)
        strong(labels.keywords)
        h(0.8em)
        meta.keywords.join(labels.sep)
      })
    }
  }

  if t.title-rule {
    block(above: size * 1.6, below: 0pt, line(length: 100%, stroke: hairline))
    v(size * 1.3)
  } else {
    v(size * 1.6)
  }
}

#let contents(t) = {
  set par(first-line-indent: 0pt, justify: false)
  set outline.entry(fill: repeat(gap: 0.3em, text(fill: luma(165))[.]))
  show outline.entry: set block(above: size * 0.65)
  show outline.entry.where(level: 1): set block(above: size * 0.95)
  block(below: size * 1.1, sticky: true, text(
    font: heading-fonts(t), size: size * 1.05, weight: "bold", labels.contents,
  ))
  block(below: size * 2.2, outline(title: none, depth: cfg.toc-depth, indent: 1.4em))
}

// ---------------------------------------------------------------------------
// Heading numbers.

// Without a title in the metadata, a single top-level heading that opens the
// document is its title.
#let lone-title() = {
  if meta.title != none { return false }
  let all = query(heading)
  all.len() > 0 and all.first().level == 1 and all.filter(h => h.level == 1).len() == 1
}

// Levels the document does not use are left out: no "0.1" when it starts at
// "##", and a title takes no number.
#let heading-number(..counts) = {
  let parts = counts.pos()
  if lone-title() { parts = parts.slice(1) }
  while parts.len() > 0 and parts.first() == 0 { parts = parts.slice(1) }
  if parts.len() > 0 { numbering("1.1", ..parts) }
}

// ---------------------------------------------------------------------------
// Page, text and element rules.

#let base(body, tokens: (:)) = {
  let t = default-tokens + tokens
  let leading = if cfg.line-spacing == auto {
    (if japanese { t.leading-cjk } else { t.leading }) * 1em
  } else { cfg.line-spacing }
  let justify = if cfg.justify == auto { t.justify or japanese } else { cfg.justify }

  // The title block already says what a running header would, so page 1 has none.
  let header-template = if cfg.header == auto { t.header } else { cfg.header }
  let header = if header-template == none { none } else {
    // A theme's own header never sits on the first page; an author's may, unless
    // the title block is there.
    context if counter(page).get().first() > 1 or (cfg.header != auto and not has-title-block) {
      running(header-template)
    }
  }
  let footer-template = if cfg.footer == auto { t.footer } else { cfg.footer }
  let page-number = align(center, text(size: 0.85em, fill: muted, context counter(page).display("1")))
  let footer = if footer-template != none and footer-template != auto {
    // A theme's own footer only counts pages: pointless on a single sheet.
    if cfg.footer == auto {
      context if counter(page).final().first() > 1 and cfg.page-numbers != false { running(footer-template) }
    } else { running(footer-template) }
  } else if footer-template == none or cfg.page-numbers == false { none } else if cfg.page-numbers == true {
    page-number
  } else {
    context if counter(page).final().first() > 1 { page-number }
  }

  set page(
    paper: cfg.paper, flipped: cfg.landscape, margin: cfg.margin, columns: cfg.columns,
    header: header, footer: footer,
  )
  set columns(gutter: 6%)
  set text(font: cfg.fonts, size: size, lang: cfg.lang, fill: ink, cjk-latin-spacing: auto)
  set par(
    leading: leading,
    justify: justify,
    spacing: if t.indent { leading } else { leading + 0.6em },
    first-line-indent: if t.indent { (amount: 1em, all: japanese) } else { 0pt },
  )

  set heading(numbering: if cfg.number-headings { heading-number } else { none })
  show heading: it => context {
    let level = calc.min(it.level, 3) - 1
    let title = it.level == 1 and lone-title()
    let scale = if title { t.title-size } else { t.heading-sizes.at(level) }
    // The page top or the title block already separates the first section.
    let opens = query(selector(heading).before(it.location())).len() == 1 and query(outline).len() == 0
    set text(font: heading-fonts(t), size: size * scale, hyphenate: false)
    set par(justify: false, first-line-indent: 0pt, leading: 0.55em)
    block(
      width: 100%, sticky: true,
      above: size * t.heading-above.at(level),
      below: size * if title { 1.3 } else { t.heading-below.at(level) },
      {
        if t.section-rule and it.level == 1 and not opens {
          block(width: 100%, below: size * 0.9, line(length: 100%, stroke: hairline))
        }
        if it.numbering != none and not title {
          counter(heading).display(it.numbering)
          h(if japanese { 1em } else { 0.75em })
        }
        it.body
      },
    )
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

  set list(indent: 0.5em, body-indent: 0.6em, marker: ([•], [–]))
  set enum(indent: 0.5em, body-indent: 0.6em)

  show raw: set text(font: cfg.mono-fonts, size: 1.1em)
  set raw(theme: code-theme)
  show raw.where(block: true): it => block(
    width: 100%, fill: code-fill, inset: (x: 1em, y: 0.9em), above: 1.3em, below: 1.3em,
    // A short listing is read as one piece.
    breakable: it.text.split("\n").len() > 14,
    { set par(justify: false, leading: 0.6em, first-line-indent: 0pt); it },
  )

  set table(inset: (x: 0.8em, y: 0.5em))
  show table: set par(justify: false, first-line-indent: 0pt, leading: if japanese { 0.7em } else { 0.55em })
  show table: set text(size: if cfg.columns > 1 { 0.86em } else { 0.93em }, number-width: "tabular")
  show table: it => align(t.table-align, it)
  show figure.where(kind: table): set align(t.table-align)
  show figure.where(kind: table): set figure.caption(position: top)
  // Short tables stay whole; long ones break and repeat their header.
  show figure.where(kind: table): it => {
    set block(breakable: it.body.func() == table and it.body.children.len() > 48)
    it
  }
  show figure: set block(above: 1.8em, below: 1.8em)
  set figure(gap: 0.9em)
  show figure.caption: it => {
    set text(size: 0.88em)
    set par(justify: false, first-line-indent: 0pt, leading: if japanese { 0.7em } else { 0.55em })
    // Centred when it fits on one line, flush left when it does not.
    block(sticky: it.position == top, align(left, {
      strong({
        it.supplement
        if not japanese [ ]
        context it.counter.display(it.numbering)
        if not japanese [.]
      })
      h(if japanese { 1em } else { 0.6em })
      it.body
    }))
  }

  set footnote.entry(separator: line(length: 20%, stroke: hairline), gap: 0.65em, clearance: 1.2em)
  show footnote.entry: set par(first-line-indent: 0pt)
  set math.equation(supplement: if japanese { "式" } else { auto })
  show quote.where(block: true): it => block(
    width: 100%, inset: (left: 1em, y: 0.25em), above: 1.3em, below: 1.3em, stroke: side-rule(luma(185)),
    { set par(first-line-indent: 0pt); it.body },
  )
  set bibliography(title: auto)
  show bibliography: set par(first-line-indent: 0pt, justify: false)
  show bibliography: set text(size: 0.92em)

  if has-title-block {
    if cfg.columns > 1 {
      place(top, float: true, scope: "parent", block(width: 100%, title-block(t)))
    } else {
      title-block(t)
    }
  }
  let toc = if cfg.toc == auto { t.toc } else { cfg.toc }
  if toc == true {
    contents(t)
  } else if toc == "auto" {
    context {
      let sections = query(heading.where(outlined: true)).filter(h => h.level <= 2).len()
      if sections >= 6 and counter(page).final().first() >= 4 { contents(t) }
    }
  }
  body
}
