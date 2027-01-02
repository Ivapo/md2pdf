// The book look, selected with `template: book`: a manual, course notes, anything
// long in chapters. Flush left and heavy, with a chapter opening that takes little
// of the page. Everything it shares with the other looks for a document in chapters
// is in `chapters.typ`; what is here is what it draws for itself.

#import "chapters.typ": chaptered, divider, abstract, keywords, diagram, checklist, contents

// The title page: flush left and heavy, under a thick rule, with the date under the
// authors. The foot holds the affiliations under a thin line, and nothing without them.
#let front-page(title, authors, affiliations, date) = {
  set align(left)
  v(20%)
  if title != none {
    line(length: 100%, stroke: 3pt)
    block(above: 0.9cm, below: 1cm, {
      set par(leading: 0.4em)
      text(size: 36pt, weight: "bold", title)
    })
  }
  if authors != none { block(text(size: 15pt, authors)) }
  if date != none { block(above: 0.7cm, text(size: 11pt, date)) }
  if affiliations != none {
    v(1fr)
    line(length: 100%, stroke: 0.5pt)
    block(above: 0.5cm, text(size: 11pt, affiliations))
  }
}

// What opens a chapter: "Chapter 1" over its title, flush left at the head of
// the page, over a rule. `label` is `none` where the document numbers no heading.
#let opening(label, title) = {
  set align(left)
  if label != none {
    block(below: 0.45cm, text(size: 13pt, weight: "bold", fill: luma(35%), label))
  }
  block(above: 0pt, below: 0.5cm, {
    set par(leading: 0.4em)
    text(size: 26pt, weight: "bold", title)
  })
  line(length: 100%, stroke: 1pt)
  v(0.7cm)
}

// The line at the top of a chapter's other pages.
#let running(label, title) = {
  set align(left)
  set block(spacing: 0.45em)
  block(text(size: 9.5pt, title))
  line(length: 100%, stroke: 0.4pt)
}

#let template(..args) = chaptered((
  front-page: front-page,
  opening: opening,
  running: running,
  // The weak space parts the name from keywords written above it, and is nothing
  // at the head of the page.
  front: (width: 100%, name: () => { v(1cm, weak: true); opening(none, "Abstract") }),
), ..args)
