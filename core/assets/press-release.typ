// The press-release look, selected with `template: press-release` in the
// frontmatter. It owns all styling and layout, exactly as the article look
// does, and the parser and the emitter know nothing about either.
//
// The emitter names every argument on every call, so this file takes the same
// ten the article look takes, and exports the same six names: `template`,
// `divider`, the `abstract` and `keywords` a document that opened one of them gets,
// the `diagram` a `mermaid` fence becomes and the `checklist` a task list does. `author`
// arrives as an array of `(name, markers)` dictionaries and `affiliation` an
// array of strings, the relation between the two crossing as structure and
// every question of how it looks answered here. It sets almost no fixed text of
// its own — which is why `abstract` here is a standfirst under no label: the
// look is this file's job, and the words on the page are the author's.
// **`keywords` is the one exception, and it is one deliberately**: a bare comma
// list under a lede reads as a stray sentence rather than as index terms, so
// the label is what makes the author's own words legible instead of standing in
// for them.

// A thematic break, and the rule under the masthead below. The emitter calls
// this by name on every look, so every look exports it.
#let divider() = block(
  above: 1.2em,
  below: 1.2em,
  line(length: 100%, stroke: 0.5pt + luma(60%)),
)

// `divider` is defined above because a Typst closure captures the scope it is
// written in. The masthead calls it, so it has to exist by this line.
#let template(title: none, author: none, affiliation: none, columns: 1, date: none, equations: "plain", figures: "flat", headings: "plain", citations: "numeric", paragraphs: "spaced", doc) = {
  // A press release runs in one column by convention, and the frontmatter
  // resolves the count to 1 where the document left the key out. An author who
  // writes `columns: 2` still gets two.
  set page(paper: "a4", margin: 3cm, columns: columns)
  set text(font: "Libertinus Serif", size: 11pt, lang: "en")

  // A press release is read once and quickly. The lines are set ragged right
  // and further apart than the article's, which is what a single wide column
  // needs to stay readable.
  set par(justify: false, leading: 0.8em, spacing: 1.1em)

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
  show par: set par(first-line-indent: 1.5em, spacing: 0.8em) if paragraphs == "indented"
  // Code sets smaller, so its own gap is smaller too, and until its neighbour's closed
  // the larger of the two counted. This is the text's gap, in points. Not `set block`:
  // that would beat a heading's own space where code follows one. Known cost: two
  // blocks of code with nothing between them stand a little further apart.
  show raw.where(block: true): set par(spacing: 12.1pt) if paragraphs == "indented"
  // A note is set in its own size and leading, which Typst makes 0.85em and 0.5em, so
  // it takes both rules again in its own measure. They are the inner ones, and win.
  show footnote.entry: it => {
    show par: set par(spacing: 0.5em) if paragraphs == "indented"
    show raw.where(block: true): set par(spacing: 10.45pt) if paragraphs == "indented"
    it
  }

  // Quotation marks reach the PDF verbatim, as they do in the article look.
  set smartquote(enabled: false)

  show raw: set text(font: "Libertinus Mono", size: 9.5pt)
  show table.cell.where(y: 0): strong

  // What a heading's number says, and whether it says anything, answered here
  // as everything else is. Two keys meet on this one rule, and it is one rule
  // rather than two because the later of two set rules over one field wins: a
  // second `set heading(numbering: …)` above this one would silently no-op the
  // whole scheme.
  //
  // Under `headings` the author has named the deepest level that carries a
  // number, and this look reaches the same convention the article look reaches:
  // `1.1`, the levels joined by a full stop. `numbering("1.1", ..)` repeats its
  // last separator past the pattern, so one pattern serves all six levels, and
  // the cap is the closure returning nothing above the depth — a level past the
  // cap costs the levels below it nothing.
  //
  // Under `plain` this falls back to the rule `figures` needs: a figure's
  // section prefix is built off `counter(heading)`, which does not advance
  // while its own numbering is `none` — every figure would read `Table 0.1`. A
  // numbering function returning `none` advances it and puts nothing on the
  // page, where `show heading: it => it.body` would leave the block rule below
  // nothing to apply to and cost this look its heading spacing. The rule for a
  // heading without a number, below, is that body in a block. A real
  // numbering function advances that counter too, so the two keys compose.
  set heading(numbering: if headings != "plain" {
    (..n) => if n.pos().len() <= int(headings) { numbering("1.1", ..n.pos()) }
  } else if figures == "sectioned" { (..n) => none } else { none })
  show heading: set text(weight: "bold", size: 12pt)
  show heading: set block(above: 1.8em, below: 0.85em)

  // A heading without a number starts at the edge of the text, where Typst would
  // leave the 0.3em it sets after a number, answered as the article look answers
  // it. The numbering is asked for its answer, and where that is `none` the body is
  // set in a block, which takes its spacing from the rule above and stays with the
  // text under it by Typst's own rule for headings.
  //
  // It stands *above* the rule that restarts the counters, because the later rule
  // runs first and must hand the heading on: run first, this one would hand on a
  // block, and no section would restart its tables.
  show heading: it => {
    let number = if it.numbering != none { numbering(it.numbering, ..counter(heading).get()) }
    if number != none { it } else { block(it.body) }
  }

  // A section restarts every kind's counter. All three are named — this look
  // numbers images, tables and listings separately, so a reset naming one hands
  // the other two an advancing prefix with no restart — and it is scoped to
  // level 1, or a `##` would restart them inside their own section.
  //
  // The condition sits inside the closure and the rule is installed
  // unconditionally. That is not the shape `equations` takes below, and the
  // difference is the rule kind: a `set` carries its condition in its argument
  // because a `set` inside a scoped `if` dies with the block, and a `show` rule
  // has no such form at all.
  show heading.where(level: 1): it => {
    if figures == "sectioned" {
      counter(figure.where(kind: image)).update(0)
      counter(figure.where(kind: table)).update(0)
      counter(figure.where(kind: raw)).update(0)
    }
    it
  }

  // A press release rarely numbers a formula, but the author asks rather than
  // the look, so this file answers the same question the article look answers
  // and reaches the same convention: `(1)`. The set rule sits at the top level
  // with the condition inside the argument, because a `set` written inside a
  // scoped `if` block dies with the block and would number nothing at all.
  set math.equation(numbering: if equations == "numbered" { "(1)" } else { none })

  // A caption, answered the way this look answers everything else: for itself.
  // The author writes the words and asks for the treatment; the supplement,
  // the number, the separator and the size are decided here, and the emitter
  // writes none of them. Where the article look separates the number from the
  // words with a full stop, this one uses a dash, which is the point of the
  // seam rather than a disagreement to reconcile.
  //
  // The caption still sets beneath the figure. A press release runs one wide
  // column and a caption above the thing it names would read as a heading.
  // What a figure's number says. A press release rarely runs long enough to
  // want a section in one, but the author asks and the look answers, so this
  // file answers the same question the article look answers and reaches the
  // same convention: `1.1`, the section then the figure. `flat` is Typst's own
  // `"1"`, written out rather than inherited.
  //
  // An equation is deliberately not reached here. Typst numbers one through
  // `math.equation`, so a `$$…$$` under `equations: numbered` keeps `(1)` and
  // takes no section.
  set figure(numbering: if figures == "sectioned" {
    (..n) => numbering("1.1", counter(heading).get().first(), n.pos().first())
  } else { "1" })

  set figure.caption(position: bottom, separator: [ — ])
  show figure: set block(above: 1.2em, below: 1.2em)
  show figure.caption: set text(size: 9.5pt)

  // The space between two members of one figure, answered here as everything
  // else is. A figure with several members arrives as a `grid`, whose default
  // gutter is zero, so two images would touch. One wide column has room to
  // spare, so this look sets them further apart than the article's does — the
  // seam again, not a disagreement to reconcile.
  show figure: set grid(gutter: 1.4em)

  // Where a listing sits, decided here as everything else is. `figure` centres
  // its body; an image and a table lose nothing to that and code loses its
  // left edge, so a captioned block would stand where its uncaptioned twin
  // does not. This look reaches the same answer the article look reaches, and
  // that is not the seam collapsing: the two disagree on a caption's separator
  // because house style is a look's to pick, and they agree here because how
  // code is read is not. A look that centred its listings would be choosing
  // something rather than inheriting it.
  show figure.where(kind: raw): set align(left)

  // How far off the margin a block of code sits, answered here as everything
  // else is. Nothing above this line was wrong: this is legibility rather than
  // a defect, and a press release that carries code at all carries little of
  // it — a block wants a mark that it is one, and a fixed-width face is the
  // only one it has otherwise.
  //
  // The inset is on `raw` and not on the `figure`, which is what keeps it from
  // undoing the rule above: a figure rule reaches only a captioned listing, so
  // the same code would stand at two edges in one document depending on
  // whether it carries a number. On `raw.where(block: true)` both twins move
  // by the same 2em, an inline `raw` span is untouched, and a block inside a
  // list item or a block quote sits 2em off its own container's edge rather
  // than off the page.
  show raw.where(block: true): set block(inset: (left: 2em))

  // A listing's caption goes with its body. The rule above cannot carry it —
  // a caption is not a `raw` block — so this is a second rule with a second
  // argument rather than a consequence of the first, and the argument is that
  // a caption names the thing above it and reads as detached from a block
  // whose edge it does not share. This look reaches the same answer the
  // article look reaches, for the reason it reaches the same alignment.
  //
  // The two `2em` are the same number in different units: the first resolves
  // against the size in effect on the code, the second against the size in
  // effect on the caption. They land on one edge here only because this look
  // sizes both at 9.5pt. The contract every look inherits is "the caption
  // sits on the block's edge", not "both numbers are 2em".
  show figure.caption.where(kind: raw): it => pad(left: 2em, it)

  // The scheme the marks follow, answered as the article look answers it and
  // reaching the same style: Harvard cite-them-right under `author-date`, on
  // the precedent that every look writes `(1)` for `equations`, and `ieee` by
  // name under `numeric`, which is Typst's own default and therefore the page a
  // press release has always had. The condition sits inside the argument
  // because a `set` inside a scoped `if` dies with the block.
  set bibliography(style: if citations == "author-date" { "harvard-cite-them-right" } else { "ieee" })

  // The label above the reference list, answered here as everything else is.
  // The emitter writes `title: none` and passes the words over, because Typst's
  // own title is a real `heading`: the compiled document would carry one more
  // than the markdown wrote, and every heading anchor would be withdrawn with
  // nothing on the page to show for it. This look sets the label to its own
  // heading rhythm — larger and further from the text than the article's, which
  // is what one wide column has room for. `sticky` keeps it with the start of the
  // list, as Typst keeps a real heading with its text.
  show bibliography: it => {
    block(above: 1.8em, below: 0.85em, sticky: true, text(size: 12pt, weight: "bold", "References"))
    it
  }

  // The masthead. The dateline sits above the title, where a press release
  // carries it, and the title is set flush left rather than centred, which is
  // what separates this look from the article's on the page. A document that
  // wrote none of the four keys gets no masthead at all.
  if title != none or author != none or affiliation != none or date != none {
    block(width: 100%, {
      // Whether the markers reach the page, read off the data as the article
      // look reads it: at exactly one affiliation the schema makes them
      // optional, and a document that wrote none belongs entirely to it.
      let marked = author != none and author.any(one => one.markers.len() > 0)

      // The date is typeset exactly as the author wrote it. Nothing here
      // parses it, reformats it, or changes its case.
      if date != none {
        block(below: 0.9em, text(size: 9.5pt, weight: "bold", date))
      }
      // A headline that wraps wants its own leading. The body's is set for
      // 11pt lines and reads as a gap at 20pt.
      if title != none {
        block(below: 0.5em, {
          set par(leading: 0.35em)
          text(size: 20pt, weight: "bold", title)
        })
      }
      // The author, and the masthead's one piece of spacing. It sits on this
      // block's `above:` and deliberately not on the title block's `below:`,
      // because that value also governs the gap between a title-only
      // document's headline and its `divider` below — the fix put there would
      // move a document that carries no author at all. Two blocks are separated
      // by the larger of the first's `below:` and the second's `above:`, so
      // 1.0em here wins over the title's 0.5em and the two boxes stop
      // overlapping, which under the shipped values they did by 2.03pt.
      if author != none {
        block(above: 1.0em, text(size: 10.5pt, style: "italic", author.map(one => {
          if marked and one.markers.len() > 0 {
            [#one.name#super(one.markers.map(str).join(","))]
          } else {
            [#one.name]
          }
        }).join(", ")))
      }
      // The affiliations, directly beneath the authors and one to a line. They
      // set smaller and upright where the article look sets them italic, and
      // that is this look answering for itself rather than disagreeing: the
      // byline above them is already italic here, so italic would not tell the
      // two runs apart. The gap sits on this block's `above:`, as the byline's
      // does, and for the same reason — the block above it owns a `below:` that
      // a title-only document also depends on.
      if affiliation != none {
        block(above: 0.75em, text(size: 9pt,
          affiliation.enumerate(start: 1).map(((index, name)) => {
            if marked { [#super(str(index))#name] } else { [#name] }
          }).join(linebreak())))
      }
      divider()
    })
  }

  doc
}

// The abstract, which this look sets as a standfirst rather than as a labelled
// block. A press release has no abstract and does have a lede, and the label is
// the look's to withhold — the same call each look already makes about a
// caption's separator, one construct along. It refuses nothing: a look that
// declined to render content the author wrote would be the vanishing the
// dialect exists to prevent.
//
// It needs none of the article look's float machinery. The masthead is ordinary
// content ending in its own rule, and this look places nothing at all — so both
// front-matter blocks land where the emitter wrote them, in the author's own
// order, and a document that opens with `::: keywords` sets its terms above the
// standfirst. The gap rides this block's `above:` rather than the rule's
// `below:`, which is the convention the masthead itself follows.
#let abstract(body) = block(above: 0.4em, below: 1.4em, {
  set text(size: 12.5pt, style: "italic")
  body
})

// The terms a paper is indexed by, set in this look's own voice under the
// standfirst — the press release's keyword line, which is what a wire service
// files them as. It refuses nothing, for the reason the standfirst refuses
// nothing.
//
// **The separator between two terms is this look's and never the emitter's.**
// The terms arrive as an array of content, one element per term, so `join` is
// where the comma is decided — and a term may hold a comma of its own, which is
// why the author's separator is `;` and why this cannot be a joined string.
//
// The label is set here where the standfirst's is withheld, and the difference
// is not a change of heart: a lede is prose and reads as itself, where a bare
// list of terms under one reads as a stray sentence. It is styled text and never
// a `heading`, on the abstract's own reasoning — a heading `core` never counted
// withdraws every anchor in the document.
#let keywords(terms) = block(above: 0.4em, below: 1.4em, {
  set text(size: 10pt)
  text(weight: "bold", style: "italic", "Keywords: ")
  terms.join(", ")
})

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
  let text-w = page.width - 2 * 3cm     // this look's margin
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

// A task list, in the article's shape: the emitter writes one `#checklist(…)`
// call per list whose every item carries a marker, and names this in the import
// only for a document that has one. The box stands where the bullet was, drawn
// rather than typed because a glyph the bundled faces lack compiles into tofu,
// and a term list's hanging indent keeps a wrapped task under its own first
// line. Nothing about a release's one wide column asks for a different shape;
// the lengths are in `em`, so the box follows this look's larger text.
//
// The separator is weak so it absorbs the space the body's own opening line
// break becomes; a hard one would set the first line a space right of the rest.
#let checklist(tight: true, ..items) = {
  let side = 0.65em                       // a little under the cap height
  let gap = 0.5em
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
