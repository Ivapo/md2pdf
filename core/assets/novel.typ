// The novel look, selected with `template: novel`: light type, everything centred,
// a chapter opening set well down the page. `chapters.typ` holds what it shares with
// the other looks for a document in chapters.

#import "chapters.typ": chaptered, divider, abstract, keywords, diagram, checklist, contents, small-name

// The title page: centred, with 27% of the height empty over it, and everything together.
// The date brings the distance above it, as the authors and the affiliations do.
#let front-page(title, authors, affiliations, date) = {
  set align(center)
  v(27%)
  if title != none {
    block(below: 1.4cm, {
      set par(leading: 0.45em)
      text(size: 30pt, title)
    })
    line(length: 3cm, stroke: 0.6pt + luma(40%))
  }
  if authors != none { block(above: 1.2cm, text(size: 15pt, authors)) }
  if affiliations != none { block(above: 0.7cm, text(size: 11pt, style: "italic", affiliations)) }
  if date != none { block(above: 1.1cm, text(size: 12pt, date)) }
}

// What opens a chapter: "Chapter 1" over its title, centred. `label` is `none`
// where the document numbers no heading.
#let opening(label, title) = {
  set align(center)
  v(2.6cm)
  if label != none {
    block(below: 0.75cm, text(size: 13pt, weight: "regular", tracking: 0.08em, smallcaps(label)))
  }
  block(above: 0pt, {
    set par(leading: 0.45em)
    text(size: 25pt, weight: "regular", title)
  })
  v(1.1cm)
}

// The line at the top of a chapter's other pages.
#let running(label, title) = align(center, text(size: 10pt, style: "italic", title))

#let template(..args) = chaptered((
  front-page: front-page,
  opening: opening,
  running: running,
  front: (width: 85%, name: small-name),
), ..args)
