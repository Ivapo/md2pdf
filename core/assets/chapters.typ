// What the looks for a document in chapters share: the page, the chapter rule, the
// running line, the front matter, the contents page, the reference list, and every rule
// about figures, code and citations. `book.typ` is one of them. This file is not a look:
// no `template` key names it, and it reaches the compiler as `math.typ` does, bound
// beside the looks in `core/src/lib.rs:TypstWorld`.
//
// A look built on it draws four things and hands them over in one dictionary:
//
//   front-page(title, authors, affiliations, date)   the title page
//   opening(label, title)     what opens a chapter, and the reference list;
//                             `label` is "Chapter 1", or `none`
//   running(label, title)     the line at the top of the other pages
//   front: (width: …, name: …)   the abstract's measure, and a function of no
//                             arguments that draws what is set over it
//
// Its `template` is `#let template(..args) = chaptered((…), ..args)`, and it
// exports the other names of the call contract by importing them from here. There are
// six, and `contents` is the one that only a look for a document in chapters has.
//
// **Nothing here is a Typst `heading`** but the headings the author wrote.
// `core` pairs headings with markdown lines by counting both, and one more
// withdraws every anchor in the document with no error.

// The number at the foot of every page but the title page.
#let folio(n) = align(center, text(size: 10pt, n))

// A title without its notes, its citations and its line breaks. The line at the top of a
// page sets a chapter's title a second time and the contents page a third, and a footnote
// or a citation set again is a note printed again and a source cited too early. Both places
// are one line, and the newline the emitter writes after a break is the space there.
#let bare(it) = {
  if type(it) != content { return it }
  let kind = it.func()
  if kind in (footnote, cite, linebreak) { return none }
  if it.has("children") { return it.children.map(bare).join() }
  if kind == emph or kind == strong or kind == strike { return kind(bare(it.body)) }
  if kind == link { return bare(it.body) }
  it
}

// Open a chapter, the contents page or the reference list at the head of a page. The
// caller has broken the page. The `metadata` is what the line at the top of the *other*
// pages reads, and it is not a heading, because `core` counts headings. In two
// columns the opening spans both.
//
// `listed` says that this is the reference list, which the contents page lists from
// this mark. Neither the words nor the missing label could say it: a chapter called
// *References* in a document without numbers leaves the same two.
#let begin(opening, label, title, listed: false) = {
  let held = {
    metadata((opens: bare(title), label: label, listed: listed))
    set text(hyphenate: false)
    set par(justify: false)
    opening(label, title)
  }
  context if page.columns == 1 { block(width: 100%, held) } else {
    place(top + center, scope: "parent", float: true, clearance: 1em, block(width: 100%, held))
  }
}

// What the top of this page says: the title of the part it belongs to, and
// nothing on the page that part opens or before the first one. Nothing either where
// the last mark's `opens` is `false`, which is the text between the contents page and
// the first chapter. `none` is not that: it is a title that is only a note, and the
// look draws its line over such a chapter without words.
#let page-head(running) = context {
  let now = here().page()
  let last = none
  for mark in query(metadata) {
    if type(mark.value) != dictionary or "opens" not in mark.value { continue }
    if mark.location().page() > now { break }
    last = mark
  }
  if last != none and last.value.opens != false and last.location().page() < now {
    running(last.value.label, last.value.opens)
  }
}

// A thematic break.
#let divider() = block(
  above: 1.4em,
  below: 1.4em,
  line(length: 100%, stroke: 0.5pt + luma(60%)),
)

// The contents page: its name as the reference list draws its own, then one line for
// each heading down to `depth`, then one for the reference list.
//
// **The lines are Typst's `outline` without its title**, because that title is a real
// heading and would withdraw every anchor. It is a `page` call of its own, so that it is
// one column in every document, and it keeps the page number and the line at the top.
#let contents-page(opening, depth) = {
  // A title and its page number. A chapter's is parted from it by nothing, and never by
  // less than 0.8em; a deeper one's by dots. The word joiner takes the title's last word
  // down with a number that no longer fits, so that no number stands on a line alone.
  let row(title, level, number) = {
    title
    if level == 1 {
      h(0.8em)
      h(1fr)
    } else {
      h(0.4em)
      sym.wj
      box(width: 1fr, repeat(gap: 0.35em, "."))
      h(0.4em)
    }
    sym.wj
    number
  }
  page(columns: 1, {
    begin(opening, none, "Contents")
    show outline.entry: it => {
      let (rule, place) = (it.element.numbering, it.element.location())
      // Asked for its answer first: a heading below the numbered depth has a numbering
      // that answers nothing, and Typst would leave the gap for one.
      let number = if rule != none { numbering(rule, ..counter(heading).at(place)) }
      link(place, it.indented(
        if number != none { number },
        row(bare(it.body()), it.level, it.page()),
      ))
    }
    show outline.entry.where(level: 1): set block(above: 1.3em)
    show outline.entry.where(level: 1): set text(weight: "bold")
    outline(title: none, depth: depth, indent: auto)
    // The reference list is no heading, so `outline` cannot list it. Its opening's own
    // mark says where it is.
    context for mark in query(metadata) {
      if type(mark.value) != dictionary or not mark.value.at("listed", default: false) { continue }
      let place = mark.location()
      set text(weight: "bold")
      link(place, block(above: 1.3em, width: 100%, row(mark.value.opens, 1, str(place.page()))))
    }
  })
  // **After the page and not in it**: the line at the top of the text that follows would
  // say *Contents*, and in it this would silence the page's own later pages.
  metadata((opens: false))
}

#let chaptered(look, title: none, author: none, affiliation: none, columns: 1, date: none, equations: "plain", figures: "flat", headings: "plain", citations: "numeric", paragraphs: "spaced", doc) = {
  set page(
    paper: "a4",
    margin: 3.5cm,
    columns: columns,
    header: page-head(look.running),
    footer: context folio(counter(page).display("1")),
  )
  set text(font: "Libertinus Serif", size: 11pt, lang: "en")
  set par(justify: true, leading: 0.7em, spacing: 1.15em)

  // What parts two paragraphs. `spaced` is the gap above, and nothing here acts on
  // it. Under `indented` a paragraph that follows a paragraph is set in instead, and
  // stands one line of this look under the last.
  //
  // **A `show` rule and not a `set`, which is the whole of it.** Typst also takes the
  // gap around a list, a block of code, a table and an equation, between the items of
  // a loose list and between two references from the paragraph setting around them,
  // and a plain `set par` would close all of those. This reaches the paragraph alone.
  // A quote has a gap of its own, which neither form moves. The condition stands
  // behind the rule, because a rule inside an `if` block ends with the block.
  show par: set par(first-line-indent: 1.5em, spacing: 0.7em) if paragraphs == "indented"
  // Code sets smaller, so its own gap is smaller too, and until its neighbour's closed
  // the larger of the two counted. This is the text's gap, in points. Not `set block`:
  // that would beat a heading's own space where code follows one. Known cost: two
  // blocks of code with nothing between them stand a little further apart.
  show raw.where(block: true): set par(spacing: 12.65pt) if paragraphs == "indented"

  set smartquote(enabled: false)
  // In `em`, so that code in a chapter's title grows with it. Typst's own rule
  // sets code at 0.8em and this one multiplies it: 9.5pt in the body's 11pt.
  show raw: set text(font: "Libertinus Mono", size: 1.08em)
  show table.cell.where(y: 0): strong

  set heading(numbering: if headings != "plain" {
    (..n) => if n.pos().len() <= int(headings) { numbering("1.1", ..n.pos()) }
  } else if figures == "sectioned" { (..n) => none } else { none })
  show heading: set text(weight: "bold", size: 11pt, hyphenate: false)
  show heading.where(level: 2): set text(size: 14pt)
  show heading.where(level: 3): set text(size: 12pt)
  show heading: set block(above: 1.7em, below: 0.9em)

  // A chapter restarts every kind's counter, as a section does in the other looks.
  let restart() = if figures == "sectioned" {
    counter(figure.where(kind: image)).update(0)
    counter(figure.where(kind: table)).update(0)
    counter(figure.where(kind: raw)).update(0)
  }
  // Every heading but a chapter's. The look draws the number itself, because
  // Typst sets a gap after a number even where the numbering answers nothing,
  // and a heading past the depth would stand a little off the margin.
  let numbered(level) = headings != "plain" and level <= int(headings)
  let drawn(it) = block(sticky: true, {
    if numbered(it.level) { counter(heading).display(); h(0.6em) }
    it.body
  })
  show heading: drawn
  show heading.where(level: 1): it => {
    pagebreak(weak: true)
    restart()
    begin(
      look.opening,
      if numbered(1) { [Chapter #counter(heading).display()] },
      it.body,
    )
  }

  // A `#` inside a quote, a list or a note is no chapter: Typst breaks no page
  // inside a container, so it stands where it was written.
  let within(it) = {
    show heading.where(level: 1): it => {
      restart()
      set text(size: 14pt)
      drawn(it)
    }
    it
  }
  show quote: within
  show list: within
  show enum: within
  show terms: within
  show footnote.entry: within

  // A note is set in its own size and leading, which Typst makes 0.85em and 0.5em, so
  // it takes both rules again in its own measure. They are the inner ones, and win.
  show footnote.entry: it => {
    show par: set par(spacing: 0.5em) if paragraphs == "indented"
    show raw.where(block: true): set par(spacing: 10.75pt) if paragraphs == "indented"
    it
  }

  set math.equation(numbering: if equations == "numbered" { "(1)" } else { none })

  set figure(numbering: if figures == "sectioned" {
    (..n) => numbering("1.1", counter(heading).get().first(), n.pos().first())
  } else { "1" })
  set figure.caption(position: bottom, separator: [. ])
  show figure: set block(above: 1.6em, below: 1.6em)
  show figure.caption: set text(size: 9.5pt)
  show figure: set grid(gutter: 1.2em)
  show figure.where(kind: raw): set align(left)
  show raw.where(block: true): set block(inset: (left: 2em))
  show figure.caption.where(kind: raw): it => pad(left: 2em, it)

  set bibliography(style: if citations == "author-date" { "harvard-cite-them-right" } else { "ieee" })
  show bibliography: it => {
    pagebreak(weak: true)
    begin(look.opening, none, "References", listed: true)
    it
  }

  // The title page. It is a page of its own by its own `page` call, which is what
  // takes the number and the line at the top off it, and it is still page 1.
  if title != none or author != none or affiliation != none or date != none {
    let marked = author != none and author.any(one => one.markers.len() > 0)
    page(columns: 1, header: none, footer: none, {
      set par(justify: false)
      set text(hyphenate: false)
      (look.front-page)(
        title,
        if author != none {
          author.map(one => {
            if marked and one.markers.len() > 0 {
              [#one.name#super(one.markers.map(str).join(","))]
            } else { [#one.name] }
          }).join(", ")
        },
        if affiliation != none {
          affiliation.enumerate(start: 1).map(((index, name)) => {
            if marked { [#super(str(index))#name] } else { [#name] }
          }).join(linebreak())
        },
        date,
      )
    })
  }

  // The abstract and the keywords share a page, and neither can see whether the
  // other follows it. So each only hands its words over, and they are taken out of
  // the document here and set together, in the author's order. Nothing floats: a
  // float cannot run on to a second page, and an abstract may.
  let parts = if doc.has("children") { doc.children } else { (doc,) }
  let holds(part, key) = {
    part.func() == metadata and type(part.value) == dictionary and key in part.value
  }
  let front = parts.filter(part => holds(part, "front"))
  if front.len() > 0 {
    page(columns: 1, align(center, block(width: look.front.width, align(left, {
      for (index, part) in front.enumerate() {
        let (front: kind, words) = part.value
        if index > 0 { v(0.6em) }
        if kind == "abstract" {
          (look.front.name)()
          words
        } else {
          // A block, so that the words are not one more paragraph of the abstract.
          block({
            text(weight: "bold", style: "italic", "Keywords: ")
            words
          })
        }
        parbreak()
      }
    }))))
  }
  // The contents page is asked for on the line under the `#show`, and stands here.
  for part in parts.filter(part => holds(part, "contents")) {
    contents-page(look.opening, part.value.contents)
  }
  parts.filter(part => not (holds(part, "front") or holds(part, "contents"))).join()
}

// What the emitter calls for the two front-matter blocks and for the contents page.
// `chaptered` sets all three.
#let abstract(body) = metadata((front: "abstract", words: body))
#let keywords(terms) = metadata((front: "keywords", words: terms.join(", ")))
#let contents(depth: 2) = metadata((contents: depth))

// The abstract's name as `novel` and `thesis` set it: small, centred, a little down
// the page. It is styled text and not a heading. `book` sets its own.
#let small-name() = {
  v(1.5cm)
  block(width: 100%, below: 1.2em, align(center, text(size: 14pt, weight: "bold", "Abstract")))
}

// A diagram a `mermaid` fence drew, sized so its labels set at this look's
// caption size. The emitter writes `#diagram(bytes("<svg …>"), 993.2, 16, alt:
// "flowchart")` — the SVG inline, its width in px as its `viewBox` gives it,
// and the size its labels were drawn at — and names this in the import only for
// a document that has one. The rule, decided here because it needs the page:
//
// 1. Labels set at the caption size, 9.5pt. A diagram is never enlarged.
// 2. Wider than the column at that size, it stays in the column while shrinking
//    it to fit keeps its labels at 8pt or more.
// 3. Otherwise a captioned diagram floats across the page, in more than one
//    column. An uncaptioned one never floats: a float leaves the text that
//    mentions it, and only a caption gives a reader the number to find it by.
// 4. Wider than the page, it shrinks to the page.
//
// **The caption and the name cross into this call, and nowhere else does one.**
// Whether a figure floats is set when it is built, through `placement` and
// `scope`, and that needs the diagram's width against the page, which exists
// only here at layout time — so this builds the figure, and a `#figure(…)`
// written around the call would have decided both first. The name is attached
// inside, because a label written after a `context` lands on the context rather
// than on the figure. `kind: image` numbers a diagram with the images.
//
// The two literals track this file's own rules — the caption's `set text`
// and the page's `margin` above — and the suite holds both to the rule.
// `0.04 * text-w` is Typst's default column gutter, which this look does not
// set.
#let diagram(svg, px-width, label-px, alt: none, caption: none, name: none) = context {
  let label-size = 9.5pt                    // this look's caption size
  let floor = 8pt
  let text-w = page.width - 2 * 3.5cm     // this look's margin
  let cols = page.columns
  let col-w = (text-w - (cols - 1) * 0.04 * text-w) / cols
  let want = px-width * label-size / label-px
  let in-col = calc.min(want, col-w)
  let wide = caption != none and cols > 1 and label-size * (in-col / want) < floor
  let img = image(svg, format: "svg", alt: alt,
    width: if wide { calc.min(want, text-w) } else { in-col })
  if caption == none { img } else {
    let f = figure(img, kind: image, caption: caption,
      placement: if wide { auto } else { none },
      scope: if wide { "parent" } else { "column" })
    if name == none { f } else { [#f#name] }
  }
}

// A task list. The emitter writes `#checklist(tight: …, (checked: …, body: […]),
// …)` for a bullet list whose every item carries a marker, and names this in
// the import only for a document that has one.
//
// **The box stands where the bullet was**, which is why the whole list crosses
// as one call: Typst's `list` sets its marker per list, never per item. A term
// list gives both halves of that — the box as the term, and a hanging indent
// equal to the box and its gap, so a wrapped task hangs under its own first line
// rather than under the box.
//
// **The box is drawn, not typed.** `U+2610`/`U+2611` exist only if a bundled face
// carries them, and a missing glyph compiles silently into tofu. Every length is
// in `em`, so the box follows the text it sits in — a footnote's included.
//
// The separator is weak so it absorbs the space the body's own opening line
// break becomes; a hard one would set the first line a space right of the rest.
#let checklist(tight: true, ..items) = {
  let side = 0.65em                       // a little under the cap height
  let gap = 0.45em
  let mark(checked) = box(width: side, height: side, stroke: 0.5pt + luma(25%),
    if checked {
      place(curve(
        stroke: 0.9pt + luma(10%),
        curve.move((0.14 * side, 0.52 * side)),
        curve.line((0.4 * side, 0.8 * side)),
        curve.line((0.88 * side, 0.16 * side)),
      ))
    })
  terms(tight: tight, separator: h(gap, weak: true), hanging-indent: side + gap,
    ..items.pos().map(item => terms.item(mark(item.checked), item.body)))
}
