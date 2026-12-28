// The thesis look, selected with `template: thesis`: the title between two rules,
// chapters opened flush right, the chapter's number and title at the top of every
// other page. `chapters.typ` holds what it shares with the other looks for a
// document in chapters.

#import "chapters.typ": chaptered, divider, abstract, keywords, diagram, checklist, contents, small-name

// The title page: the title between two rules, everything centred on the page.
#let front-page(title, authors, affiliations, date) = {
  set align(center)
  v(1fr)
  if title != none {
    line(length: 100%, stroke: 0.8pt)
    block(above: 0.9cm, below: 0.9cm, {
      set par(leading: 0.45em)
      text(size: 27pt, weight: "bold", title)
    })
    line(length: 100%, stroke: 0.8pt)
  }
  if authors != none { block(above: 1.3cm, text(size: 14pt, authors)) }
  if affiliations != none { block(above: 0.6cm, text(size: 11pt, style: "italic", affiliations)) }
  if date != none { block(above: 1.1cm, text(size: 12pt, date)) }
  v(1.6fr)
}

// What opens a chapter: "Chapter 1" over its title, flush right and set down the
// page, over a rule. `label` is `none` where the document numbers no heading.
#let opening(label, title) = {
  set align(right)
  v(1.6cm)
  if label != none {
    block(below: 0.6cm, text(size: 17pt, weight: "regular", style: "italic", label))
  }
  block(above: 0pt, below: 0.6cm, {
    set par(leading: 0.4em)
    text(size: 27pt, weight: "bold", title)
  })
  line(length: 100%, stroke: 0.5pt)
  v(1cm)
}

// The line at the top of a chapter's other pages: the number on the left, the
// title on the right, over a rule.
#let running(label, title) = {
  set block(spacing: 0.45em)
  block(width: 100%, text(size: 10pt, {
    if label != none { label }
    h(1fr)
    text(style: "italic", title)
  }))
  line(length: 100%, stroke: 0.4pt)
}

#let template(..args) = chaptered((
  front-page: front-page,
  opening: opening,
  running: running,
  front: (width: 85%, name: small-name),
), ..args)
