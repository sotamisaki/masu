// Shared layout for the built-in themes. `/config.typ` is generated per build
// and only contains validated values. `auto` there means the author said nothing
// and the theme decides.
#import "/config.typ": balance, cfg, meta, tail-break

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
  subtitle-size: 1.15,
  author-size: 1.0,
  // More space above a heading than below ties it to what it introduces.
  heading-above: (2.0, 1.6, 1.35),
  heading-below: (0.85, 0.7, 0.6),
  heading-font: none, // none: the body face
  cjk-heading-font: ("Source Sans 3", "Noto Sans JP"), // headings in Japanese; none: as heading-font
  section-rule: false, // a hairline over each top-level section
  // Paragraphs
  leading: 0.7,
  leading-cjk: 0.9, // Japanese needs more air between lines than Latin text
  justify: false,
  indent: false, // first-line indent instead of space between paragraphs
  // With no space between paragraphs, equations and lists still need some.
  display-spacing: 0.95,
  // Displayed equations, where they are to differ from that; none: as it is.
  math-above: none, // also the other three below, once this one is set
  math-below: none,
  math-tall: none, // above and below an equation of several lines
  math-run: none, // between equations that follow one another
  // none: a heading keeps `heading-above` and `heading-below` whatever stands
  // next to it. Otherwise (under a level 1 heading, under a deeper one): the
  // space between two headings with nothing between them. What else follows a
  // heading then starts `heading-below` under it, not at its own distance.
  heading-stack: none,
  // Blocks
  code-size: 1.03, // of Typst's raw size, which is 0.8 of the body
  block-spacing: 1.3, // code, quotes and alerts
  figure-spacing: 1.6,
  caption-gap: 0.75,
  column-gutter: 6%,
  // Title block
  title-align: left,
  title-rule: "none", // "ruled", "top" or "bottom"; `title_rule` overrides it
  summary-style: "abstract", // "abstract", "summary" or "lead"
  summary-below: 0.7, // between the label of an abstract or summary and its text
  title-below: 1.6, // between the title block and the text
  date-style: "long", // "long" or "iso"
  // Navigation: used only when the author says nothing
  toc: false, // "auto": contents for documents long enough to need them
  header: none,
  footer: auto, // auto: a page number once there is more than one page
  table-align: left,
  references-title: auto, // the heading over the reference list
)

#let ink = rgb(cfg.text-color)
#let accent = rgb(cfg.accent)
#let muted = luma(92)

// Rules are thin and grey so that the text stays in front.
#let hairline = 0.4pt + luma(185)
#let table-rule = 0.6pt + luma(135)
// Around a title. The upper rule opens the document and is the heavier of the
// two; the lower one is as quiet as a table's. Both differ in weight and tone,
// so the order survives greyscale.
#let title-rule-top = 1.1pt + luma(75)
#let title-rule-bottom = 0.5pt + luma(135)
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
    width: 0.72em, height: 0.72em, stroke: 0.6pt + muted, baseline: 0.02em,
    if done { align(center + horizon, text(size: 0.65em)[✓]) },
  )
  h(0.45em)
}

#let figure-image(path, alt: none, width: auto) = image(path, alt: alt, width: width)

// A drawn diagram: labels print at their intended size, and the whole is
// scaled down only as far as the column or the page requires. Where that would
// bring the labels under 8.5pt, the narrower drawing is used if it helps. A width
// the author gave is kept as it is. Under 7.5pt the build says so, either way.
#let diagram-image(path, alt: none, natural: 0pt, ratio: 1, label: 9pt, key: 0, narrow: none, width: auto) = layout(size => {
  // The diagram and the size in hundredths of a point, in one number.
  let report(printed) = if printed < cfg.min-label [#metadata(key * 10000 + int(calc.round(printed.pt() * 100))) <masu-small-diagram>]
  if width != auto {
    let drawn = measure(image(path, width: width), width: size.width).width
    report(label * (drawn / natural))
    image(path, alt: alt, width: width)
  } else {
    // The height is that of the page, not of what is left of it: balancing the
    // last page takes room away, and the drawing must not shrink to nothing.
    let room = page.height - cfg.margin.top - cfg.margin.bottom
    let fitted((path, natural, ratio)) = {
      let width = calc.min(natural, size.width, room * 0.8 / ratio)
      (path: path, width: width, label: label * (width / natural))
    }
    let chosen = fitted((path, natural, ratio))
    if chosen.label < 8.5pt and narrow != none {
      let other = fitted(narrow)
      if other.label > chosen.label * 1.05 { chosen = other }
    }
    report(chosen.label)
    image(chosen.path, alt: alt, width: chosen.width)
  }
})

#let thematic-break() = block(
  width: 100%, above: 1.8em, below: 1.8em,
  align(center, line(length: 24%, stroke: hairline)),
)

// The five standard alert labels follow the document language; a title the
// author wrote is left as it is.
#let alert-labels = (Note: "注", Tip: "ヒント", Important: "重要", Warning: "警告", Caution: "注意")

// Strength follows consequence. Notes and tips may be skipped, so they stay
// quiet; important matter takes the accent; warnings and cautions carry a
// heavier rule, which also reads in greyscale.
#let severity(kind) = {
  let quiet = (rule: 0.6pt, paint: luma(175), label: muted, fill: none)
  (
    important: (rule: 1.4pt, paint: accent, label: accent, fill: none),
    warning: (rule: 2.4pt, paint: rgb("#8a5a00"), label: rgb("#7a4f00"), fill: none),
    caution: (rule: 2.4pt, paint: rgb("#8f1d1d"), label: rgb("#8f1d1d"), fill: rgb("#fbf4f3")),
  ).at(kind, default: quiet)
}

// The label and the body share one left edge, also in themes that indent paragraphs.
#let admonition(title, body, kind: "note") = {
  let look = severity(kind)
  block(
    width: 100%, inset: (left: 1em, right: if look.fill == none { 0pt } else { 1em }, y: 0.45em),
    above: 1.3em, below: 1.3em, fill: look.fill, stroke: (left: look.rule + look.paint),
    {
      set par(first-line-indent: 0pt)
      set par(spacing: 0.5em + if cfg.line-spacing == auto { 0.7em } else { cfg.line-spacing })
      block(below: 0.7em, sticky: true, text(size: 0.92em, weight: "bold", fill: look.label,
        if japanese { alert-labels.at(title, default: title) } else { title },
      ))
      body
    },
  )
}

// A paragraph that introduces the next block stays with it and sits closer to it.
#let lead-in(indented: false, after-heading: false, body) = context {
  let (amount: indent, all: always) = par.first-line-indent
  // A heading's own space below applies, as it would to a plain paragraph.
  let above = if after-heading { 0pt } else { par.spacing }
  block(width: 100%, sticky: true, above: above, below: par.leading + 0.2em, {
    set par(first-line-indent: (amount: if indented or always { indent } else { 0pt }, all: true))
    par(body)
  })
}

// Wrapped titles and headings get lines of similar length: the narrowest
// measure that needs no extra line. Japanese ones break between phrases, taken
// to be a run of kanji or katakana with the kana and punctuation around it,
// never inside a word.
#let phrase = regex("[（「『【〔]*[\p{Han}\p{Katakana}ー々]{1,9}\p{Hiragana}{0,4}[、。，．・：）」』】〕！？]*")
#let balanced(body) = layout(size => {
  let body = if japanese { show phrase: it => box(it); body } else { body }
  let tall(width) = measure(block(width: width, body)).height
  let height = tall(size.width)
  let (low, high) = (size.width * 0.5, size.width)
  for _ in range(8) {
    let middle = (low + high) / 2
    if tall(middle) > height { low = middle } else { high = middle }
  }
  block(width: high, body)
})

// A title in Latin script is broken where it reads best, not only where the
// lines come out most even. The number of lines stays what the engine would
// use; among the ways to fill them, each is charged for uneven lines, a short
// last line, and words parted from what they belong to. Nothing is forbidden,
// only dearer. A line break the author wrote is kept.
#let weak-ends = ("a", "an", "the")
#let linking-ends = ("of", "for", "and", "or", "in", "on", "to", "with", "from", "by", "at", "as", "via", "vs.", "into", "over", "under", "between")

#let break-cost(words, from, to) = {
  let last = lower(words.at(to - 1))
  if to == words.len() { return 0 }
  let next = words.at(to)
  let cost = 0
  if weak-ends.contains(last) { cost += 0.15 }
  if linking-ends.contains(last) { cost += 0.07 }
  // A number and the unit or noun it counts.
  if last.match(regex("[0-9]$")) != none and next.match(regex("^\\p{Ll}")) != none { cost += 0.1 }
  if next.match(regex("^[-–—&+/]")) != none { cost += 0.08 }
  // A line that opens a phrase reads on from the one before.
  if linking-ends.contains(lower(next)) { cost -= 0.05 }
  if last.match(regex("[:;,.?!—]$")) != none { cost -= 0.04 }
  cost
}

#let title-lines(text, room) = {
  let words = text.split(regex("[ \t]+")).filter(w => w != "")
  let n = words.len()
  if n < 2 { return text }
  let widths = words.map(w => measure([#w]).width / 1pt)
  let space = (measure([x x]).width - measure([xx]).width) / 1pt
  let room = room / 1pt
  if widths.any(w => w > room) { return none }
  // Fewest lines, filling each in turn.
  let (lines, used) = (1, 0)
  for w in widths {
    if used > 0 and used + space + w > room { lines += 1; used = w } else { used += w + if used > 0 { space } else { 0 } }
  }
  if lines == 1 { return words.join(" ") }
  let mean = (widths.sum() + space * (n - lines)) / lines
  // best.at(i): cheapest way to set the words from i on in `k` lines.
  let best = range(n + 1).map(i => if i == n { (0, ()) } else { none })
  for k in range(1, lines + 1) {
    best = range(n + 1).map(i => {
      let found = none
      let length = -space
      for j in range(i + 1, n + 1) {
        length += space + widths.at(j - 1)
        if length > room { break }
        let rest = best.at(j)
        if rest == none { continue }
        let short = if j == n and length < mean * 0.6 { 0.2 } else { 0 }
        let cost = rest.first() + calc.pow((length - mean) / room, 2) + short + break-cost(words, i, j)
        if found == none or cost < found.first() { found = (cost, ((i, j),) + rest.last()) }
      }
      found
    })
  }
  if best.first() == none { return none }
  best.first().last().map(((i, j)) => words.slice(i, j).join(" ")).join(linebreak())
}

// A title or subtitle given as words.
#let titled(text) = {
  let han = regex("[\p{Han}\p{Hiragana}\p{Katakana}]")
  text.trim().split("\n").map(part => if part.contains(han) { balanced(part) } else {
    layout(area => {
      let set-out = title-lines(part, area.width)
      if set-out == none { balanced(part) } else { set-out }
    })
  }).join(linebreak())
}

// The words of some content, for places that hold a single line,
// and for measuring.
#let words(it) = {
  if type(it) == str { it }
  else if it.has("text") { words(it.text) }
  else if it.has("children") { it.children.map(words).join("", default: "") }
  else if it.has("body") { words(it.body) }
  else if it.func() == [ ].func() { " " }
  else if it.func() == smartquote { if it.double { "\"" } else { "'" } }
  else { "…" }
}

// The smallest code is set, whatever it stands in.
#let code-floor = 7pt
// A listing is set this much smaller at most to keep its lines whole.
#let code-squeeze = 0.92
#let table-size = if cfg.columns > 1 { 0.86em } else { 0.93em }

// A note in a table is lettered and stays under the table, apart from the
// numbered footnotes of the text.
#let table-mark(letter, hang: false) = if hang { box(width: 0pt, super(letter)) } else { super(letter) }

// Holding a piece in one place must neither run it off the page nor leave a
// large hole before it, so anything taller than `share` of the page may break.
#let keep-together(body, sticky: false, share: 0.4) = layout(area => {
  if measure(block(width: area.width, body)).height > area.height * share { body } else {
    block(width: 100%, breakable: false, sticky: sticky, body)
  }
})

// Equations and the paragraph that explains them. A short explanation is held
// with them in one piece. A longer one would leave a hole before the group when
// it moves on, so the equations only hold on to its first lines. How long it is
// depends on the column, the type and what it holds, so it is set and counted.
#let explained(onward: false, tall: false, equations, explanation) = layout(area => {
  let gap = [#metadata(("below", int(tall)))<masu-gap>]
  let height(body) = measure(block(width: area.width, body)).height
  let one = height(par[x])
  let pitch = height(par[x #linebreak() x]) - one
  if height(explanation) > one + 2.5 * pitch {
    block(width: 100%, sticky: true, breakable: false, equations)
    gap
    if onward { block(width: 100%, sticky: true, explanation) } else { explanation }
  } else {
    keep-together(sticky: onward, { equations; gap; explanation })
  }
})

// The pieces of a cell that a line cannot be broken inside, each set as it will
// appear, so that monospace names are measured as monospace.
#let unbreakable(it) = {
  if type(it) == str {
    it.split(regex("[\s\p{Han}\p{Hiragana}\p{Katakana}、。（）]+")).map(w => [#w])
  } else if it.func() == raw { it.text.split(regex("\s+")).map(w => raw(w)) }
  // Bold words are wider, and headers are bold.
  else if it.func() in (strong, emph) { unbreakable(it.body).map(it.func()) }
  else if it.has("text") { unbreakable(it.text) }
  else if it.has("children") { it.children.map(unbreakable).join(default: ()) }
  else if it.has("body") { unbreakable(it.body) }
  else { () }
}

// Cells of a squeezed table may also be broken inside long names: after the
// punctuation of identifiers and addresses, and, when even that is not enough,
// every few characters. Boxes side by side give the line a place to break
// without adding anything to the text.
#let pieces(token, hard) = {
  if token.clusters().len() < 10 { return (token,) }
  let parts = token.matches(regex("[^_/.?&=:#\-]*[_/.?&=:#\-]+|[^_/.?&=:#\-]+")).map(m => m.text)
  if not hard { return parts }
  parts.map(part => {
    let letters = part.clusters()
    // Words are hyphenated by the engine instead.
    if letters.len() < 10 or part.match(regex("^\p{Latin}+[.,;:]?$")) != none { return (part,) }
    range(0, letters.len(), step: 4).map(i => letters.slice(i, calc.min(i + 4, letters.len())).join())
  }).flatten()
}

#let breakable(it, hard) = {
  let split(text, make) = text.matches(regex("[!-~]+|[^!-~]+")).map(m => {
    let parts = if m.text.match(regex("^[!-~]+$")) == none { (m.text,) } else { pieces(m.text, hard) }
    if parts.len() == 1 { make(parts.first()) } else { parts.map(p => box(make(p))).join() }
  }).join()
  if type(it) == str { split(it, t => t) }
  else if it.func() == raw { if it.at("block", default: false) { it } else { split(it.text, t => raw(t)) } }
  else if it.func() in (strong, emph) { (it.func())(breakable(it.body, hard)) }
  else if it.func() == link { link(it.dest, breakable(it.body, hard)) }
  else if it.func() == text { split(it.text, t => t) }
  else if it.has("children") { it.children.map(c => breakable(c, hard)).join() }
  else { it }
}

// Column widths for a table that does not fit on one line per row: columns that
// are narrow anyway keep their content whole, and the others share the rest in
// proportion to what they hold. `ease` below 1 favours the smaller ones.
#let share-widths(natural, least, room, ease) = {
  let fixed = ()
  for _ in natural {
    let free = range(natural.len()).filter(i => not fixed.contains(i))
    if free.len() == 0 { break }
    let rest = room - fixed.map(i => natural.at(i)).sum(default: 0pt)
    let fits = free.filter(i => natural.at(i) <= rest / free.len())
    if fits.len() == 0 { break }
    fixed += fits
  }
  let free = range(natural.len()).filter(i => not fixed.contains(i))
  if free.len() == 0 { return none }
  let rest = room - fixed.map(i => natural.at(i)).sum(default: 0pt)
  let spare = rest - free.map(i => least.at(i)).sum(default: 0pt)
  if spare <= 0pt { return none }
  let weight = i => calc.pow((natural.at(i) - least.at(i)).pt(), ease)
  let total = free.map(weight).sum()
  if total == 0 { return none }
  range(natural.len()).map(i => {
    if fixed.contains(i) { natural.at(i) } else { least.at(i) + spare * (weight(i) / total) }
  })
}

// The first and last two rows of a longer table stay together, so that no
// single row is left behind at a break. A column of no width holds them.
// (A "continued" label is not possible: context in a repeated header makes the
// layout engine drop rows.)
//
// A table too wide for its place is, in turn: padded less, broken inside long
// names, set a little smaller (never under 82%, nor under 7pt), spanned over
// the columns of the page (`spannable`: the caller can do that), broken inside
// any long token, and at last reported.
#let data-table(columns: 1, align: (), header: (), notes: (), key: 0, spannable: false, ..cells) = layout(area => {
  let cells = cells.pos()
  let rows = int(cells.len() / columns)
  let booktabs = cfg.table-style != "grid"
  let outer = 0.2em
  let usual = if cfg.columns > 1 { 0.5em } else { 0.8em }
  let tight = 0.35em
  // Without vertical rules the outer padding goes, and the table shares the
  // left edge of the text.
  let inset(lead, inner) = (x, y) => if x < lead { 0pt } else {
    (
      left: if booktabs and x == lead { outer } else { inner },
      right: if booktabs and x == columns + lead - 1 { outer } else { inner },
      y: 0.45em,
    )
  }

  // What each column would take on one line, and its longest unbreakable word.
  let sized(body) = measure(text(size: table-size, number-width: "tabular", body)).width
  let padding(i, inner) = measure(text(size: table-size, {
    box(width: if booktabs and i == 0 { outer } else { inner })
    box(width: if booktabs and i == columns - 1 { outer } else { inner })
  })).width + 0.5pt
  // `step` 0 leaves the cells as they are, 1 pads them less, 2 also breaks
  // names, 3 breaks any long token and lets long words be hyphenated.
  let fit(step) = {
    let inner = if step == 0 { usual } else { tight }
    let adapt(cell) = if step < 2 { cell } else { breakable(cell, step == 3) }
    let header = header.map(adapt)
    let cells = cells.map(adapt)
    let column(i) = (strong(header.at(i)),) + range(rows).map(r => cells.at(r * columns + i))
    let natural = range(columns).map(i => calc.max(..column(i).map(sized)) + padding(i, inner))
    // Japanese may break anywhere, but not gladly inside a word: a column is
    // not narrowed below a phrase of up to eight characters (six if need be),
    // nor below four characters unless the table is squeezed.
    let narrowest(cap) = range(columns).map(i => {
      let widest = column(i).map(cell => {
        let text = words(cell)
        let japanese = text.contains(regex("[\p{Han}\p{Hiragana}\p{Katakana}]"))
        let floor = if japanese { sized(if step < 2 { [漢字漢字] } else { [漢字] }) } else { 0pt }
        if japanese and cap > 0 {
          let held = text.matches(phrase).map(m => sized([#m.text]))
          floor = calc.max(floor, calc.min(sized([漢] * cap), calc.max(0pt, ..held)))
        }
        calc.max(floor, ..unbreakable(cell).map(piece => {
          let long = step == 3 and words(piece).match(regex("^\p{Latin}{10,}[.,;:]?$")) != none
          sized(piece) * if long { 0.55 } else { 1 }
        }))
      })
      calc.min(natural.at(i), calc.max(..widest) + padding(i, inner))
    })
    let least = narrowest(8)
    for cap in (6, 0) {
      if least.sum() > area.width { least = narrowest(cap) }
    }
    (step: step, inner: inner, header: header, cells: cells, natural: natural, least: least)
  }

  // Text is never set below this share of the table's size.
  let smallest = calc.max(0.82, 7pt / measure(line(length: table-size)).width)
  let found = fit(0)
  for step in (1, 2) {
    if found.least.sum() > area.width { found = fit(step) }
  }
  let span = false
  if found.least.sum() * smallest > area.width {
    span = spannable
    found = fit(3)
  }
  let (inner, natural, least) = (found.inner, found.natural, found.least)
  // Whether any name had to be cut where nothing divides it.
  let split = found.step == 3 and (header + cells).any(c => breakable(c, true) != breakable(c, false))
  let header = found.header
  let cells = found.cells
  let impossible = least.sum() * smallest > area.width

  // Rows are only held together when they are low enough to share a page.
  let tall(r) = calc.max(..range(columns).map(i => {
    let width = calc.min(natural.at(i), area.width / columns) - padding(i, inner)
    measure(block(width: calc.max(width, 1em.to-absolute()), text(size: table-size, cells.at(r * columns + i)))).height
  }))
  let guard = rows >= 4 and (0, rows - 2).all(r => tall(r) + tall(r + 1) <= area.height * 0.4)
  let lead = if guard { 1 } else { 0 }

  let head = if guard { ([],) } else { () } + header.map(strong)
  let make(widths) = {
    let body = if not guard { cells } else {
      range(rows).map(r => {
        let holder = if r == 0 {
          (table.cell(rowspan: 2, breakable: false, []),)
        } else if r == rows - 2 {
          (table.cell(rowspan: if notes.len() > 0 { 3 } else { 2 }, breakable: false, []),)
        } else if r == 1 or r == rows - 1 { () } else { ([],) }
        holder + cells.slice(r * columns, (r + 1) * columns)
      }).flatten()
    }
    let below = if notes.len() == 0 { () } else {
      (table.cell(
        colspan: columns, align: left, stroke: none,
        // The room below keeps a note here off the page's footnotes.
        inset: (x: if booktabs { outer } else { inner }, top: 0.5em, bottom: 0.5em),
        {
          set text(size: 0.92em, fill: muted)
          set par(justify: false, first-line-indent: 0pt, hanging-indent: 0.9em, spacing: 0.5em)
          for (letter, note) in notes { par({ super(letter); h(0.3em); note }) }
        },
      ),)
    }
    let shape = (
      columns: (0pt,) * lead + widths, align: (left,) * lead + align, inset: inset(lead, inner),
      stroke: if booktabs { none } else { hairline },
    )
    table(
      ..shape,
      table.hline(stroke: table-rule),
      table.header(..head, table.hline(stroke: hairline)),
      ..body,
      table.hline(stroke: table-rule),
      ..below,
    )
  }

  // Break lines where the table comes out lowest.
  let room = area.width
  let total = natural.sum()
  let widths = (auto,) * columns
  // A table whose columns cannot be narrowed enough is set a little smaller
  // rather than running into the margin.
  let scale = if least.sum() > room { calc.max(smallest, room / least.sum()) } else { 1 }
  if least.sum() > room {
    // When nothing helps, the columns share the line and the build says so.
    widths = least.map(w => w * (room / least.sum()))
  } else if total > room {
    let height(w) = measure(block(width: room, text(size: table-size, number-width: "tabular", make(w)))).height
    // The engine's own widths share the room evenly among the wide columns.
    // Where that would cut a word, any width that does not is better.
    let even = share-widths(natural, (0pt,) * columns, room, 0)
    let cut = even != none and range(columns).any(i => even.at(i) < least.at(i))
    let best = if cut { float.inf * 1pt } else { height(widths) }
    for ease in (1.0, 0.5) {
      let candidate = share-widths(natural, least, room, ease)
      if candidate != none {
        let h = height(candidate)
        if h < best - 1pt { (widths, best) = (candidate, h) }
      }
    }
  } else if notes.len() > 0 {
    // Fixed widths, so that a long note wraps and does not widen a column.
    let grow = calc.max(1, calc.min(room, size * 18) / total)
    widths = natural.map(w => w * grow)
  }
  let result = text(size: scale * 1em, {
    if found.step == 3 { set text(hyphenate: true); make(widths) } else { make(widths) }
  })
  // Said here, where it is known, and collected after typesetting.
  if span [#metadata(key) <masu-table-span>]
  if impossible [#metadata(key) <masu-table-wide>] else if split [#metadata(key) <masu-table-split>]
  // A short table is read as one piece, if a page holds it with room to spare.
  if rows <= 12 { keep-together(result, share: 0.8) } else { result }
})

// Without a title in the metadata, a single top-level heading that opens the
// document is its title. Sections then start one level down.
#let lone-title() = meta.lone-title
#let first-level = if meta.lone-title { 2 } else { 1 }

// ---------------------------------------------------------------------------
// Running header and footer.

// Cut with an ellipsis to fit `width`. Call inside `context`.
#let fitted(text, width) = {
  if text == "" or measure(text).width <= width { return text }
  let letters = text.clusters()
  let (low, high) = (0, letters.len())
  while low + 1 < high {
    let middle = calc.quo(low + high, 2)
    if measure(letters.slice(0, middle).join() + "…").width <= width { low = middle } else { high = middle }
  }
  letters.slice(0, low).join() + "…"
}

// The top-level section a page belongs to.
#let current-section() = {
  let page = here().page()
  let all = query(heading).filter(h => h.level == first-level)
  let on = all.filter(h => h.location().page() == page)
  let found = if on.len() > 0 { on.first() } else {
    all.filter(h => h.location().page() < page).at(-1, default: none)
  }
  if found == none { return "" }
  if found.numbering != none {
    let number = numbering(found.numbering, ..counter(heading).at(found.location()))
    if number != none { return number + "  " + words(found.body) }
  }
  words(found.body)
}

// Text with {title}, {date}, {section}, {page} and {total}. A part that would
// not fit in `width` loses the end of its title or section name, not a line.
#let fill-template(template, width) = context {
  let values = (
    date: if meta.date == none { "" } else { meta.date },
    page: str(counter(page).get().first()),
    total: str(counter(page).final().first()),
  )
  let long = (
    title: if meta.title == none { "" } else { meta.title },
    section: if template.contains("{section}") { current-section() } else { "" },
  )
  let fill(text, pairs) = {
    for (key, value) in pairs { text = text.replace("{" + key + "}", value) }
    text
  }
  let fixed = fill(template, values)
  let used = long.keys().filter(key => fixed.contains("{" + key + "}"))
  if used.len() > 0 {
    let room = (width - measure(fill(fixed, long.pairs().map(((k, _)) => (k, "")).to-dict())).width) / used.len()
    for key in used { long.insert(key, fitted(long.at(key), room)) }
  }
  fill(fixed, long)
}

// "left | center | right"; a single part is centred. Empty parts give their room
// to the others, so that a long title stays on one line.
#let running(template) = {
  let parts = template.split("|").map(p => p.trim())
  set text(size: 0.82em, fill: muted)
  set par(first-line-indent: 0pt, justify: false, leading: 0.5em)
  layout(area => {
    let width = area.width
    if parts.len() == 1 { return align(center, fill-template(parts.first(), width)) }
    let (first, last) = (parts.first(), parts.last())
    let mid = if parts.len() == 3 { parts.at(1) } else { "" }
    if mid != "" {
      grid(
        columns: (1fr, 1fr, 1fr), column-gutter: 1.5em,
        align(left, fill-template(first, width * 0.3)),
        align(center, fill-template(mid, width * 0.3)),
        align(right, fill-template(last, width * 0.3)),
      )
    } else if first == "" {
      align(right, fill-template(last, width))
    } else if last == "" {
      align(left, fill-template(first, width))
    } else {
      // The right side, usually where the reader is, takes what it needs up to
      // 60% of the line.
      context {
        let side = calc.min(measure(fill-template(last, width)).width, width * 0.6)
        grid(
          columns: (1fr, side), column-gutter: 2em,
          align(left, fill-template(first, width - side - 2em.to-absolute())),
          align(right, fill-template(last, side)),
        )
      }
    }
  })
}

// ---------------------------------------------------------------------------
// Title block.

// Japanese headings have a face of their own unless the theme asks for none.
#let heading-fonts(t) = if japanese and t.cjk-heading-font != none {
  t.cjk-heading-font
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

// The rules asked for by the author, or else by the theme. A theme written for
// the earlier boolean keeps its line under the whole title block.
#let title-rule-kind(t) = if cfg.title-rule != auto { cfg.title-rule } else if type(t.title-rule) == str {
  t.title-rule
} else { "none" }

// A title between rules. The gaps are measured from the letters: the lower one
// is wider to clear descenders and the foot of Japanese characters.
#let ruled-title(t, body) = {
  let kind = title-rule-kind(t)
  if kind == "none" { return body }
  let ascent = size * t.title-size * 0.1
  let descent = size * t.title-size * 0.3
  let parts = (body,)
  if kind != "bottom" {
    parts = (line(length: 100%, stroke: title-rule-top), v(size * 1.0 + ascent)) + parts
  }
  if kind != "top" {
    parts += (v(size * 0.6 + descent), line(length: 100%, stroke: title-rule-bottom))
  }
  stack(dir: ttb, ..parts)
}

// Short entries of one kind share a line when they all fit on it, and are
// otherwise listed one below the other.
#let set-out(entries) = if entries.len() > 0 {
  layout(area => {
    let gap = 1.8em.to-absolute()
    let total = entries.map(e => measure(e).width).sum() + gap * (entries.len() - 1)
    if total <= area.width { block(entries.map(box).join(h(gap))) } else {
      for entry in entries { block(entry) }
    }
  })
}

#let title-block(t) = {
  set align(t.title-align)
  set par(first-line-indent: 0pt, justify: false)
  let centred = t.title-align == center
  let title = {
    if meta.title != none {
      block(below: size * 0.9, {
        set par(leading: 0.5em)
        set text(size: size * t.title-size, weight: "bold", hyphenate: false, font: heading-fonts(t))
        titled(meta.title)
      })
    }
    if meta.subtitle != none { block(above: size * 0.7, text(size: t.subtitle-size * 1em, fill: muted, titled(meta.subtitle))) }
  }
  let kind = title-rule-kind(t)
  if meta.title == none or kind == "none" { title } else {
    block(
      width: 100%, breakable: false, below: size * if kind == "top" { 0.9 } else { 1.5 },
      ruled-title(t, block(width: 100%, title)),
    )
  }

  // Who and when, as one quiet group under the title.
  if meta.authors.len() > 0 {
    // A name and its marks are one piece: a line never starts with a mark.
    let people = meta.authors.map(a => box({
      a.name
      if a.marks.len() > 0 and meta.affiliations.len() > 1 { super(a.marks.map(str).join(",")) }
    }))
    block(above: size * 1.3, below: size * 0.7, text(size: t.author-size * 1em, balanced(people.join(labels.sep))))
  }
  {
    set text(size: 0.85em, fill: muted)
    set block(spacing: size * 0.5)
    let several = meta.affiliations.len() > 1
    let affiliations = meta.affiliations.enumerate().map(((i, a)) => { if several { super(str(i + 1)) }; a })
    set-out(affiliations)
    let contacts = meta.authors.map(a => {
      let contact = ()
      if a.email != none { contact.push(link("mailto:" + a.email, a.email)) }
      if a.orcid != none { contact.push(link("https://orcid.org/" + a.orcid, "ORCID " + a.orcid)) }
      if contact.len() == 0 { none } else {
        { if meta.authors.len() > 1 { a.name; h(0.6em) }; contact.join("  ·  ") }
      }
    }).filter(c => c != none)
    set-out(contacts)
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
          block(below: size * t.summary-below, sticky: true, strong(if summary { labels.summary } else { labels.abstract }))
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

  if t.title-rule == true and cfg.title-rule == auto {
    block(above: size * 1.6, below: 0pt, line(length: 100%, stroke: hairline))
    v(size * 1.3)
  } else {
    v(size * t.title-below)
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

// A title takes no number.
#let heading-number(..counts) = {
  let parts = counts.pos()
  if lone-title() { parts = parts.slice(1) }
  if parts.len() > 0 { numbering("1.1", ..parts) }
}

// A last page with only a few lines on it, the end of a section begun at the
// foot of the page before: the section is named, so that the next layout can
// start it on the last page.
#let short-tail() = context {
  let all = query(heading)
  if all.len() < 2 { return }
  // Headings with nothing between them move as one, so the break goes before
  // the first of them.
  let first = all.len()
  while first > 1 {
    let between = selector(<masu-gap>).after(all.at(first - 2).location()).before(all.at(first - 1).location())
    if not query(between).any(mark => mark.value.first() == "stack") { break }
    first -= 1
  }
  let (end, start) = (here().position(), all.at(first - 1).location().position())
  let height = page.height - cfg.margin.top - cfg.margin.bottom
  let used = (end.y - cfg.margin.top) / height
  let left = (page.height - cfg.margin.bottom - start.y) / height
  // Only from the last column, so that no more than its foot is left empty.
  let last-column = cfg.columns == 1 or start.x > page.width * (1 - 1 / cfg.columns)
  if end.page == start.page + 1 and used < 0.2 and left < 0.45 and last-column [
    #metadata(first) <masu-short-tail>
  ]
}

// Written before every heading. The break has to come ahead of the heading
// itself, or its bookmark and page number would point where it used to be.
#let before-heading() = context {
  if tail-break > 0 and query(selector(heading).before(here())).len() + 1 == tail-break {
    colbreak(weak: true)
  }
}

// ---------------------------------------------------------------------------
// Page, text and element rules.

#let base(body, tokens: (:)) = {
  let t = default-tokens + tokens
  let leading = if cfg.line-spacing == auto {
    // Short Japanese lines are found again easily and can sit closer.
    (if japanese { t.leading-cjk - if cfg.columns > 1 { 0.1 } else { 0 } } else { t.leading }) * 1em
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
  set columns(gutter: t.column-gutter)
  set text(font: cfg.fonts, size: size, lang: cfg.lang, fill: ink, cjk-latin-spacing: auto)
  set text(region: "JP") if japanese
  set par(
    leading: leading,
    justify: justify,
    spacing: if t.indent { leading } else { leading + 0.6em },
    first-line-indent: if t.indent { (amount: 1em, all: japanese) } else { 0pt },
  )

  set heading(numbering: if cfg.number-headings { heading-number } else { none })
  // A short last section that would be cut across the last break is moved
  // whole; see `short-tail` below.
  show heading: it => context {
    // Levels arrive as places in the outline: a paper written from "##" has
    // its sections at the first.
    let rank = calc.max(it.level - first-level, 0)
    let level = calc.min(rank, 2)
    // Deeper levels keep the size of the third and recede in tone.
    let tone = if rank > 2 { muted } else { ink }
    let title = it.level == 1 and lone-title()
    let scale = if title { t.title-size } else { t.heading-sizes.at(level) }
    // The page top or the title block already separates the first section.
    let opens = query(selector(heading).before(it.location())).len() == 1 and query(outline).len() == 0
    set text(font: heading-fonts(t), size: size * scale, hyphenate: false, fill: tone)
    set par(justify: false, first-line-indent: 0pt, leading: 0.55em)
    block(
      width: 100%, sticky: true,
      above: size * t.heading-above.at(level),
      below: size * if title { 1.3 } else { t.heading-below.at(level) },
      {
        if t.section-rule and rank == 0 and not opens {
          block(width: 100%, below: size * 0.9, line(length: 100%, stroke: hairline))
        }
        // Further lines start under the first letter, not under the number.
        // Measured in a context of its own, where the heading's type applies.
        let words = if title and it.body.has("text") { titled(it.body.text) } else if it.numbering == none or title { balanced(it.body) } else {
          context {
            let number = counter(heading).display(it.numbering)
            let gap = if japanese { 1em } else { 0.75em }
            let hang = measure(number).width + gap.to-absolute()
            balanced(par(hanging-indent: hang, { number; h(gap); it.body }))
          }
        }
        // A lone top-level heading is the title, and is ruled like one.
        if title { ruled-title(t, words) } else { words }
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

  show raw: set text(font: cfg.mono-fonts, size: t.code-size * 1em)
  // Sizes multiply: code in a note in a table would end up unreadably small.
  show raw.where(block: false): it => context {
    if text.size < code-floor { set text(size: code-floor / 0.8); it } else { it }
  }
  set raw(theme: code-theme)
  show raw.where(block: true): it => block(
    width: 100%, fill: code-fill, inset: (x: 1em, y: 0.9em), above: size * t.block-spacing, below: size * t.block-spacing,
    // A short listing is read as one piece. Long lines wrap, so the length counts too.
    breakable: it.text.split("\n").len() > 14 or it.text.len() > 1200,
    layout(area => context {
      set par(justify: false, leading: 0.6em, first-line-indent: 0pt)
      let widest = it.lines.fold(0pt, (w, line) => calc.max(w, measure(line.body).width))
      // A line a little too long is set a little smaller rather than broken.
      if widest <= area.width { it }
      else if widest * code-squeeze <= area.width {
        set text(size: 1em * (area.width / widest))
        it
      } else {
        // Otherwise the line runs on: indented, with a drawn hook, which is
        // not text and so is not copied along with the code.
        show raw.line: line => context {
          if measure(line.body).width <= area.width { return line }
          let part(body) = block(width: area.width, par(hanging-indent: 2em, body))
          let one = measure(part[x]).height
          let pitch = measure(part[x \ x]).height - one
          let more = int(calc.round((measure(part(line.body)).height - one) / pitch))
          // A box cannot break across pages: a line this long, as in minified
          // text, is left to wrap as it would, without hooks.
          if more > 12 { return [#line#metadata(none) <masu-code-wrapped>] }
          box(width: area.width, {
            for k in range(1, more + 1) {
              place(top + left, dx: 0.5em, dy: k * pitch, curve(
                stroke: 0.6pt + luma(130),
                curve.move((0pt, 0pt)), curve.line((0pt, 0.45em)), curve.line((0.8em, 0.45em)),
              ))
            }
            par(hanging-indent: 2em, line.body)
          })
          [#metadata(none) <masu-code-wrapped>]
        }
        it
      }
    }),
  )

  show table: set par(justify: false, first-line-indent: 0pt, leading: if japanese { 0.7em } else { 0.55em })
  show table: set text(size: table-size, number-width: "tabular")
  // Breaks lines in cells by looking at the whole cell, not line by line.
  show table: set par(linebreaks: "optimized")
  // A single word left on the last line of a cell costs more than in prose.
  show table: set text(costs: (runt: 1000%))
  show table: it => align(t.table-align, it)
  show figure.where(kind: table): set align(t.table-align)
  show figure.where(kind: table): set figure.caption(position: top)
  // Long tables break and repeat their header; `data-table` holds short ones.
  show figure.where(kind: table): set block(breakable: true)
  show figure: set block(above: size * t.figure-spacing, below: size * t.figure-spacing)
  set figure(gap: size * t.caption-gap)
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

  // Themes without space between paragraphs still set displays and lists
  // apart; lists inside a list stay as close as its lines.
  let display = if t.indent { size * t.display-spacing } else { auto }
  show math.equation.where(block: true): set block(spacing: display)
  show math.equation.where(block: true): set block(above: size * t.math-above) if t.math-above != none
  show math.equation.where(block: true): set block(below: size * t.math-below) if t.math-above != none
  // Weak space of its own takes the place of what either neighbour asks for.
  show <masu-gap>: it => {
    let (kind, value) = it.value
    let amount = if kind == "stack" or kind == "under" {
      if t.heading-stack == none { return it }
      let level = calc.clamp(value - first-level, 0, 2)
      if kind == "under" { t.heading-below.at(level) } else {
        t.heading-stack.at(calc.clamp(value - first-level - 1, 0, 1))
      }
    } else {
      if t.math-above == none { return it }
      if kind == "run" { t.math-run } else if value == 1 { t.math-tall } else if kind == "above" {
        t.math-above
      } else { t.math-below }
    }
    v(size * amount, weak: true)
  }
  show selector.or(list, enum): it => {
    show list: set block(spacing: leading)
    show enum: set block(spacing: leading)
    it
  }
  show list: set block(spacing: display)
  show enum: set block(spacing: display)
  set footnote.entry(separator: line(length: 20%, stroke: hairline), gap: 0.65em, clearance: 1.2em)
  show footnote.entry: set par(first-line-indent: 0pt)
  set math.equation(supplement: if japanese { "式" } else { auto })
  // A formula wider than its column is set smaller, down to 70%, rather than
  // running into the margin.
  show math.equation.where(block: true): it => layout(area => {
    let room = area.width - if it.numbering == none { 0pt } else { size * 3 }
    let wide = measure(math.equation(block: false, math.display(it.body))).width
    if wide <= room { return it }
    // Below 70% it would not be read, so it is reported instead.
    if room / wide < 0.7 [#metadata(repr(it.body)) <masu-wide-equation>]
    { set text(size: size * calc.max(room / wide, 0.7)); it }
  })
  show quote.where(block: true): it => block(
    width: 100%, inset: (left: 1em, y: 0.25em), above: size * t.block-spacing, below: size * t.block-spacing, stroke: side-rule(luma(185)),
    // Paragraphs are told apart by space, there being no indent here.
    { set par(first-line-indent: 0pt, spacing: leading + 0.5em); it.body },
  )
  set bibliography(title: if japanese { auto } else { t.references-title })
  show bibliography: set par(first-line-indent: 0pt, justify: false)
  show bibliography: set text(size: 0.92em)
  // An entry is not cut in two, and a short list is read as one piece.
  show bibliography: it => {
    set grid.cell(breakable: false)
    // The space over its heading is lost inside a block, so it is given outside.
    block(width: 100%, above: size * t.heading-above.first(), keep-together(it, share: 0.35))
  }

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
      let sections = query(heading.where(outlined: true)).filter(h => h.level <= first-level + 1).len()
      if sections >= 6 and counter(page).final().first() >= 4 { contents(t) }
    }
  }
  body
  short-tail()
  // Sized by the engine to even out the columns of the last page.
  if balance > 0pt {
    place(bottom, float: true, scope: "parent", block(width: 100%, height: balance))
  }
}
