---
id: mpdf-005
title: captions-and-references
note: >
  Figures, tables, listings and equations gain captions, numbers and
  cross-references: the emitter wraps them in Typst's `figure`, the looks decide
  what a caption and a number look like, and a reference that names one stays
  true when another is inserted above it. The `:::` delimiter this spec invented
  for a multi-member figure also carries the front matter a paper opens with: the
  abstract, and the keywords it is indexed by.
status: accepted
last_updated: 2026-12-29

phases:
  - name: "Phase 1 — a captioned figure"
    reviewed: 2026-08-15
    shipped: 2026-08-17
    cut: null
    by: null
  - name: "Phase 2 — tables and listings take the same treatment"
    reviewed: 2026-08-17
    shipped: 2026-08-17
    cut: null
    by: null
  - name: "Phase 3 — labels and cross-references"
    reviewed: 2026-08-18
    shipped: 2026-08-18
    cut: null
    by: null
  - name: "Phase 4 — equations join"
    reviewed: 2026-08-18
    shipped: 2026-08-18
    cut: null
    by: null
  - name: "Phase 5 — a figure may have more than one member"
    reviewed: 2026-08-18
    shipped: 2026-08-18
    cut: null
    by: null
  - name: "Phase 6 — a listing sits where its code sits"
    reviewed: 2026-08-18
    shipped: 2026-08-18
    cut: null
    by: null
  - name: "Phase 7 — a figure number may carry its section"
    reviewed: 2026-08-23
    shipped: 2026-08-23
    cut: null
    by: null
  - name: "Phase 8 — a heading may carry its number"
    reviewed: 2026-08-31
    shipped: 2026-08-31
    cut: null
    by: null
  - name: "Phase 9 — a listing sits off the margin"
    reviewed: 2026-08-31
    shipped: 2026-08-31
    cut: null
    by: null
  - name: "Phase 10 — the abstract a paper opens with"
    reviewed: 2026-08-31
    shipped: 2026-09-01
    cut: null
    by: null
  - name: "Phase 11 — the keywords a paper is indexed by"
    reviewed: 2026-09-01
    shipped: 2026-09-01
    cut: null
    by: null
  - name: "Phase 12 — a name may stand on the line below"
    reviewed: 2026-09-01
    shipped: 2026-09-01
    cut: null
    by: null

extends: null
supersedes: null
superseded_by: null
related: [mpdf-001, mpdf-002, mpdf-004]
reference: >
  Pandoc's `implicit_figures` extension and the `pandoc-crossref` filter are the
  inspiration for the shape, not for the syntax. `implicit_figures` promotes a
  standalone image's alt text to a caption, which `mpdf-002` §1.1 refused and
  this spec does not revisit — alt text is accessibility metadata. Pandoc itself
  stays excluded permanently by `mpdf-001` §1.1. **Typst's `figure` element is
  the mechanism**, and §2 records what it supplies for free and what it does not.
---

# captions-and-references

## 1. Goal

Let a document caption the things it shows, number them, and refer to them by a
name that survives editing. **The observable is unchanged — the typeset PDF that
Typst compiles from the user's markdown — and what widens is what that PDF can
say about its own contents.**

The consumer is the same author. Today they can write this:

```markdown
![The three steps, drawn as boxes](pipeline.svg)

As the diagram above shows, the emitter sits in the middle.
```

and "the diagram above" is the only way to point at it. If a second diagram is
inserted, or the figure floats to the next column, the sentence is quietly
wrong. After this spec the author writes a caption and a name, and points at it:

```markdown
![The three steps, drawn as boxes](pipeline.svg)

: The conversion pipeline. {#fig:pipeline}

As [](#fig:pipeline) shows, the emitter sits in the middle.
```

and the PDF reads *"As Figure 1 shows…"*, with the caption set beneath the
image, both renumbered by Typst whenever anything moves.

**The caption half of that sketch is decided** — §2 fixes the `: ` line and the
`{#name}` that may ride it, and OQ-1 records why. **The reference half,
`[](#fig:pipeline)`, is not**: it is the one spelling that reinterprets a
construct `mpdf-001` shipped, and OQ-8 carries it. Phase 1 needs only the
caption, so nothing downstream of that question blocks it.

**Closed 2026-08-17, on drafting Phase 3: OQ-8 resolved it, and the sketch above
is the spelling — with one narrowing the sketch cannot show.** The *empty text*
is what makes it a reference. `[](#fig:pipeline)` becomes `#ref(<fig:pipeline>)`;
`[the diagram](#fig:pipeline)`, or any link that carries text, stays exactly the
link it is today. That is what keeps this a phase rather than a supersession,
and OQ-8 works §6.1 step 1 in full.

### 1.1 Why this is a new spec and not a phase of an existing one

The methodology's §6.1 is an ordered test, and it is worked in full rather than
stopped at the first step that lands.

- **Step 0 — does this change a decision?** Yes, three. `mpdf-002` §1.1 resolved
  "no captions and no figure numbering". `mpdf-004` §1.2 resolved "no labels, no
  cross-references", which its Phase 3 already split once. And `mpdf-001` §1.1
  parked the subject at the founding.
- **Step 1 — does it remove or contradict shipped work?** **Not as scoped, and
  this is the step that shapes the spec rather than the step that disposes of
  it.** Every one of those three resolutions names its own replacement:
  `mpdf-002` says "a later spec may adopt Typst's `figure` properly" and left the
  hook by name; `mpdf-004`'s OQ-7 says referencing "is a phase to append if the
  answer is yes"; `mpdf-001` chose Typst partly because "it has native math,
  citations, cross-references, and numbering, so later specs do not have to build
  those". Work that names its own successor is not work this removes.

  **One live hazard remains at this step and §2 is built around avoiding it.**
  `mpdf-004` Phase 3 shipped the frontmatter key `equations`, on 2026-08-15. A
  design here that replaced it would contradict shipped work, which step 1 says
  is never a phase and would force `supersedes: [{id: mpdf-004, phases: [...]}]`
  with a `cut` on a phase that shipped the day before. OQ-2 carries the choice,
  and §2's default is additive precisely so this edge stays `null`.
- **Step 2 — is the subject one an existing spec owns?** **No, and this is the
  reason the answer is a new document.** The subject spans four constructs owned
  by three specs: images by `mpdf-002`, tables and code blocks by `mpdf-001`,
  equations by `mpdf-004`. §6.1's closing rule is written for exactly this: "A
  cross-cutting feature still gets its own spec. If the work spans several
  subsystems and its unifying thread is a *goal* rather than a subject … no
  subject spec has standing to remove what another one shipped."
- **Step 3 — a named kind under a reserved framework?** No. `mpdf-002` §1.1 and
  `mpdf-001` §1.1 are non-goals lists, not §2 frameworks reserving named kinds —
  the same reading `mpdf-004` §1.1 worked and the corpus has now honoured three
  times. So **`extends` stays `null`** and `related` carries the links.
- **Step 4** is therefore the landing: a new spec, `extends: null`.

### 1.2 Non-goals

- **Not citations, and not a bibliography.** This is the boundary a reader will
  most want argued, so §2 argues it rather than asserting it. Parked by
  `mpdf-001` §1.1 and left parked here.
- **Not references to other markdown files.** `mpdf-001`'s observable is "one
  markdown file plus the images it names in, single PDF out", and a document that
  points into a second document is a project model rather than a document model.
  That is a larger subject and not this one.
- **No numbering scheme beyond one counter per kind.** Not `1.1` per section, not
  per-chapter restarts, not `A.1` appendices. Typst supports all three through
  `figure`'s own `numbering` argument, so each is a later phase or a later spec
  and none needs a new mechanism here.
- **No list of figures and no table of contents.** Typst's `outline` produces
  both from the same elements this spec starts emitting, which makes them cheap
  later and is a reason to leave them out now rather than a reason to include
  them: neither is a *reference*, and §5's scope discipline refuses the
  pre-abstraction.

  **CORRECTED 2026-12-27, on drafting `mpdf-001` Phase 22: a table of contents is now
  planned, and not here.** The bullet above is kept as it was written, and it stays this
  spec's boundary: a contents page is not a reference. It is a page three of the looks set,
  so `mpdf-001`, which owns the looks, takes it. A list of figures is still planned nowhere.

- **No caption on a construct the dialect does not carry.** Block quotes, lists
  and headings get none. Headings are already numbered by Typst if a look asks,
  and both bundled looks currently decline.
- **No change to what alt text means.** It stays `image`'s `alt:` argument and
  accessibility metadata, per `mpdf-002` §1.1. A caption is a separate,
  author-visible string, and §2 records why the two are not merged.

## 2. Design

### What Typst supplies for free, measured rather than assumed (decision, recorded)

Measured 2026-08-15 against the Typst 0.15.1 that `core/Cargo.toml` pins, through
`core/src/lib.rs:TypstWorld` and this repo's own `core/assets/template.typ`, with
`mpdf-004` Phase 3's numbering rule active. The probe source wrapped one image,
one table and one raw block in `figure` with captions, labelled all three plus a
display equation, and referenced all four:

| written | typeset |
|---|---|
| `#figure(image("dot.png"), caption: [A diagram])` | **Figure 1: A diagram** |
| `#figure(table(...), caption: [A table])` | **Table 1: A table** |
| `#figure(raw(..., lang: "rust"), caption: [Some code])` | **Listing 1: Some code** |
| `$ a^2 + b^2 = c^2 $ <eq:one>` | the equation, then **(1)** |
| `@fig:one @tab:one @lst:one @eq:one` | **Figure 1  Table 1  Listing 1  Equation 1** |

**Four independent counters, four supplements, and the kind inferred from the
body — none of it configured.** `figure` numbers by default; nothing in the probe
turned numbering on. That single fact reshapes the phase order below, because for
these three constructs a caption and a number arrive together and it is
*suppressing* the number that costs work, which is the opposite of the equation
case `mpdf-004` Phase 3 shipped.

**Two asymmetries are recorded because they are what an implementer trips on.**

*The equation reads `(1)` on the page and `Equation 1` in a reference.* The
caption-side format comes from `math.equation`'s `numbering`, which `mpdf-004`
Phase 3 put in each look; the reference-side supplement comes from `ref`. They
are two settings and a look that changes one has not changed the other. Whether
that is a defect to fix or a convention to keep is OQ-4.

*An unresolved reference is a compile error, not a silent drop.* Measured the
same day: `@nosuchthing` fails with ``label `<nosuchthing>` does not exist in the
document``. **That is the good half and the bad half at once.** Good, because the
`mpdf-001` §2 faithfulness failure — a reference that vanishes — cannot happen,
and `core` therefore needs no symbol table of its own to be *correct*. Bad,
because the message carries no line number and names a Typst label rather than
what the author typed, which is precisely the gap `mpdf-004`'s OQ-3 was resolved
to close. §2's scan rule below is the answer.

### Nothing is wrapped today, and `mpdf-002` left the hook (decision, recorded)

Measured by grep on 2026-08-15 and re-derived by round 1: **the Typst element
`figure` appears nowhere** — not in `core/src/emit.rs`, not in
`core/assets/template.typ` or `core/assets/press-release.typ`, and not in any of
the 18 shipped golden files. (The *word* occurs twice, in a comment about the
Windows path `C:\figure.png` and in `core/src/lib.rs`; the claim is about the
element.) The three constructs reach Typst bare:

- `core/src/emit.rs:image_call` writes `image(path, alt: …)` **without a leading
  `#`**, which `core/src/emit.rs:write_image` adds for the standalone form and
  omits inside a `box` for the inline one.
- `core/src/emit.rs:table_call` writes `#table(…)` — **with** the `#`, unlike
  `image_call`. Recorded because it is the asymmetry Phase 2 trips on: that inner
  `#` has to be dropped before the call can sit inside a `#figure(…)`.
- `core/src/emit.rs:step` writes `#raw(block: true, …)` for a fenced block.

**That bare standalone `#image` is a designed extension point, not an
accident.** `mpdf-002` chose it over `box(image(…))` in order to give "a later
figure treatment its hook: a bare `#image` in its own paragraph is what a future
`show` rule or `figure` wrapper can address, and a box is not." This spec is the
later figure treatment, and it spends that hook.

**Only the standalone form is wrapped.** An inline image inside a sentence stays
a `box(image(…))` and takes no caption, no number and no label — a figure is a
block that floats, and one inside a clause is not a figure.
`core/src/emit.rs:step`'s standalone test already tells the two apart, **and
neither it nor the flush that reads it changes** — an inline image is never
recorded as a splice point, so it can never take a caption. The one thing added
is the record itself, which §2's attachment subsection states exactly.

### The caption is a `: ` line, and it is what makes a figure (decision, recorded)

**A caption is a paragraph of its own, immediately after the construct, opening
`: `.** A name may ride the end of that line as `{#name}`, which Phase 3
implements and Phase 1 refuses as it refuses anything else it does not yet
accept.

```markdown
![The three steps, drawn as boxes](pipeline.svg)

: The conversion pipeline, with the *emitter* in the middle.
```

**The blank line is required, and round 2 is why.** A draft of this section put
the caption on the very next line, which reads better and is what an author
reaches for. Measured against `pulldown-cmark` 0.13.4 under
`core/src/emit.rs:options`: that form is **one paragraph**, not two — the events
are `Start(Paragraph)`, the image, `SoftBreak`, `Text(": …")`, `End(Paragraph)`.
Run through today's emitter it converts to `#box(image(…))` — the *inline* form —
followed by a literal `: The conversion pipeline…`, because
`core/src/emit.rs:step` tests standalone-ness by whether `End(TagEnd::Paragraph)`
is the next event and a `SoftBreak` is not it.

So the prettier spelling is not a syntax choice, it is a change to the
standalone test — **the one discrimination every image in the dialect flows
through**, and the blast radius this phase is scoped to avoid. The blank-line
form leaves that test untouched, which is what keeps gate (2)'s "an uncaptioned
image is byte-for-byte unchanged" provable rather than hopeful. Recorded because
the rejected spelling is the one a later reader will propose.

**WIDENED 2026-08-17, on shipping Phase 2: "the blank line is required" is one
rule about images and not one rule about the dialect.** Measured against the
built binary for the two constructs Phase 2 added, because the sentence above
was about to be carried into `rules/pipeline.md` over all three. Above a
**table** the blank line is required too, but for GFM's reason rather than this
one's: a non-blank line after the last row is one more row, so `: A caption.`
becomes a cell and no caption attaches — a different symptom from the image's,
which is a literal marker on the page. Above a **code block** it is not required
at all: a fence and an indented block each end at their own syntax, so what
follows one is a paragraph either way and the caption attaches with or without
it. **Nothing in §2 changes** — the syntax is what it was, the standalone test
is still untouched, and every gate held — and the rule file and the README carry
the per-construct wording rather than the image's. Recorded because a later
reader re-deriving the sentence above over a code block would find it false and
have no way to tell an omission from a regression.

Chosen over the two alternatives round 1 was asked to weigh. **Alt text is not
reused**: `mpdf-002` §1.1 refused it because alt is accessibility metadata, and
§1.2 keeps that. **A fenced-div wrapper** (`::: figure … :::`) is unambiguous and
generalises, and it is more syntax than the job needs — a caption is one line of
prose, and a three-line wrapper around a one-line construct reads as ceremony.

**REOPENED 2026-08-18, on drafting Phase 5: the fenced-div rejection stands for
the job it was weighed against, and that job was never the whole one.** The
sentence above prices a wrapper around *one* construct, where it is ceremony and
this spec still refuses it. What it does not price is a wrapper around *several*,
and there the marker is not merely wordier — it cannot express the thing at all.
`: ` attaches to the construct immediately above it, so no arrangement of it
says "these two images are one figure, with one number and one caption." That is
the gap Phase 5 fills, and the div returns as the carrier for it rather than as
the nicer spelling of what Phase 1 shipped.

**Three measurements shape the phase, and two of them cut against the
motivation that raised it.** Taken 2026-08-18 against the pinned 0.15.1 by
injecting probe Typst into `core/assets/template.typ` and compiling through the
CLI, then reverting — the technique earlier phases used, since a look file is
arbitrary Typst.

- **The legibility argument does not survive contact with the parser.** A div
  written the way a LaTeX environment is written — tight, no blank lines — is
  **one paragraph** joined by soft breaks: `::: figure` / `![tight](dot.png)` /
  `: A tight caption.` / `:::` emits `#box(image(…))` and a literal `: A tight
  caption.`, because the standalone test sees a `SoftBreak` where it wants
  `End(Paragraph)`. Inside a div the blank lines are still structural, so the
  environment is *more* vertical space than the marker, not less. **Legibility is
  therefore not what this phase rests on** — the capability is.

  **CORRECTED 2026-08-18, on shipping Phase 5: the emission recorded above is
  the emitter this bullet was measured against, and not the one the phase
  ships.** The tight div is now a named error — `:::` is reserved at the first
  text of a paragraph, and that paragraph's first text *is* `:::`, so it is
  refused as a delimiter that is neither an opener nor a closer rather than
  emitting `#box(image(…))` and a literal caption line. The measurement above
  is left standing because it is the argument this phase was taken on, and
  because the thing it establishes is unchanged: the tight form is one
  paragraph, so the environment buys no legibility over the marker. What the
  reservation buys instead is that the spelling an author reaches for first
  stops failing silently and starts naming its own line. Recorded because a
  later reader re-deriving the emission would find it false with no way to tell
  an omission from a regression.
- **A group needs no `kind:` argument, because Typst infers one through a
  `grid`.** A `#figure(grid(image, image), caption: …)` reads *Figure 1* and a
  `#figure(grid(table, table), caption: …)` reads *Table 1*, both with nothing
  configured, and both reference correctly. So the emitter writes no kind, the
  seam holds exactly where it held for one construct, and **a word on the opener
  is the author's convention that the dialect does not read** — Phase 3's
  "the prefix is not a kind" rule, one level up.

  **CORRECTED 2026-08-31, on drafting Phase 10: the dialect now reads exactly one
  word, and the sentence above is true of every other one.** Both states are written
  out, because the wrong one is what a later reader re-derives. `::: abstract` opens
  an abstract rather than a figure group, so the word is no longer inert — and a
  document that opened a two-image group `::: abstract` as its own convention, which
  is legal today, changes meaning. **The census says no document does**: measured
  2026-08-31 across `tests/fixtures/`, `samples/`, `tests/golden/`, `README.md`,
  `rules/` and `web/`, the only word any opener carries is `table`, twice —
  `tests/fixtures/groups.md` and `samples/showcase/sections/figures.md` — and
  `abstract` appears nowhere in the dialect's surface at all.

  **What survives is the argument, and it is narrower than the sentence.** The
  measurement this bullet rests on is that Typst infers a figure's *kind* through the
  `grid`, so the emitter never writes a `kind:` and no word ever selects one. That is
  untouched: `abstract` does not name a kind, it names **a different construct that
  shares the delimiter**. A later word wanting to select a figure kind would still be
  refused on this bullet's own reasoning.

  **The bound is one word and the phase is what holds it there.** Phase 10 reserves
  `abstract` and nothing else, so `::: table` and `::: figure` stay the author's
  convention and stay unread; every other word remains free. OQ-20 carries the
  question this obviously raises — whether `abstract` is the first of a family — and
  records why the second such word, not the first, is where it becomes real.

  **CORRECTED 2026-09-01, on drafting Phase 11: the bound is two words, and the
  paragraph above is the state Phase 10 shipped rather than the state that stands.**
  `keywords` joins `abstract`, so the dialect reads two and every other word is still
  the author's own. Both states are written out because the wrong one is what a later
  reader re-derives, and because what moved is the *number* and not the argument: no
  word selects a figure's kind, which is still inferred through the `grid`, and
  `keywords` names a third construct sharing the delimiter rather than a kind.
  **What has changed is that the family question is no longer open** — OQ-20 is
  resolved at this second word, exactly where it said it would become real, and its
  answer is that the mechanism generalises while the namespace does not. A third word
  is a phase, not a configuration.
- **Sub-numbering is not native and cannot be imported.** A `figure` nested in a
  `figure` compiles, and the counters are *shared*: the group read **Figure 1**
  while its two members read **Figure 2** and **Figure 3**, and the next plain
  figure read **Figure 4**. There is no `1a`/`1b`. Typst's ecosystem answers this
  with the `subpar` package, and `core/src/lib.rs:TypstWorld` "implements no
  package resolution, so no import can reach the network on any target" — an
  `mpdf-001` property rather than a gap. So subcaptions are look-side counters
  built twice, which is a feature and not a wrapper. OQ-12 carries them, and
  Phase 5 ships one caption over the group.

Censused 2026-08-18 across `tests/fixtures/`, `samples/`, `README.md` and
`rules/`, the same instrument §2 used before claiming `: `: **no line anywhere
begins with `:::`**, and `core/src/emit.rs:options` enables no div extension, so
the marker is an ordinary paragraph today — which a probe confirmed by printing
it verbatim onto the page.

`: ` is the marker because **it costs nothing in this dialect**. It is Pandoc's
own table-caption spelling, so it is the closest thing to a convention; GFM gives
it no meaning, since definition lists are not in GFM and `pulldown-cmark` with
`core/src/emit.rs:options` parses such a line as an ordinary paragraph. Censused
2026-08-15 across `tests/fixtures/` and `samples/`: **no line anywhere in the
corpus begins with `: `**, which is the same instrument `mpdf-001` Phase 8 used
before claiming a marker.

**A `: ` line is a caption only where a caption can attach**, which is
immediately after a standalone image (Phase 1), a table, a fenced code block
(Phase 2) or a display equation (Phase 3). Everywhere else it stays the ordinary
paragraph it is today.

**CORRECTED 2026-08-17, on drafting Phase 3: the display equation is Phase 4's,
and whether it takes a `: ` line at all is now an open question rather than an
assumption.** The sentence above reads as though an equation's name would ride a
caption line like the other three. It cannot as written: an equation has no
caption, so the line would carry a name and no text, which is the first of §2's
own two refusals. OQ-10 carries the syntax and OQ-4 records why the phase split.
The rest of the sentence stands — the marker is still one paragraph in one
position, and the three constructs it attaches to are the three Phases 1 and 2
shipped. That is what keeps the marker from being a ban: a document
that opens a paragraph with `: ` somewhere else is untouched, and the collision
window is one paragraph in one position, which the census finds empty.

**WIDENED 2026-08-18, by Phase 5's round 1: "nowhere else in the dialect" is a
rule about where a caption *attaches*, and a group is a fourth place it can.**
Inside a `:::` group the trailing `: ` line captions the **group**, and a `: `
line with a member after it is an error rather than prose — so the marker's
meaning is unchanged everywhere the census looked, and gains one position the
census found empty. No shipped document moves, which is why this is a note and
not §6.1 step 1 work.

**And the append-only claim takes its second exception, for the same reason it
took its first.** §2's correction above records `splice_caption`'s truncate as
"the one write in this file that is not an append". Closing a group is a second:
it truncates back over the members and the opener, and writes the `#figure(grid(…))`
that replaces them. The argument is unchanged and this is again what it was for
— the non-append writes are the ones that *spend* a record, and each updates the
record in the same breath. `rules/pipeline.md` carries the corrected wording.

**RESOLVED 2026-08-18, on drafting Phase 4: the equation never joins this list,
and the marker stays a rule about three constructs.** OQ-10 chose the closing
`$$` as the carrier — `$$…$$ {#eq:one}` — so a `: ` line after a display equation
is the ordinary prose Phase 3's gate (7) pinned, permanently rather than for one
phase. The two sentences above are therefore complete as they stand: the marker
attaches after a standalone image, a table and a fenced or indented code block,
and nowhere else in the dialect.

### Why an uncaptioned construct is not wrapped (decision, recorded)

**A standalone image with no caption line stays exactly the bare `#image(…)` it
is today.** Round 1 measured both halves of the alternative, and each is a
failure this project has a rule against:

- An uncaptioned `#figure(image(…))` **prints no number and still consumes the
  counter**, so a captioned figure after an uncaptioned one reads *"Figure 2"*
  with no Figure 1 anywhere on the page.
- `figure` centres its body where a bare block sits flush left — measured as a
  bounding box moving from `xMin=70.87` to `277.48`, plus `figure`'s own gap.

Wrapping unconditionally therefore silently re-lays-out and mis-numbers every
existing document that shows an image. **`mpdf-004` Phase 3 stated the property
this violates** — "no document's typeset output changes unless its author asks" —
and this spec inherits it whole.

So the caption is not decoration on a figure; **the caption is what makes it a
figure.** One rule, and three things fall out of it: no shipped golden file
changes in Phase 1 (OQ-6), `cli/tests/cli_test.rs:emit_typst_reads_no_image`
keeps passing over its uncaptioned `tests/fixtures/figure.md`, and an author who
wants a number gets one by writing the caption that a numbered figure wants
anyway.

### What a caption may contain, and what is refused (decision, recorded)

**The caption's text is walked as inline markdown, not escaped as literal text.**
`*emphasis*`, `` `code` ``, a link and a `$…$` span all work inside one, because
a caption is prose and a caption that alone in the document could not carry
markdown would be the surprise. This needs no new mechanism: the caption's
content is a run of inline events, and `core/src/emit.rs` already walks such a
run into a buffer of its own for a list item, a block quote and a table cell —
the `bufs` stack is the mechanism, and the caption is one more frame on it. (A
footnote definition is *not* a fourth example: it gets a whole separate `Walk` in
`core/src/emit.rs:collect_definitions`, which is a different mechanism and the
one OQ-7 is about.)

Two refusals, each naming the author's line, per `mpdf-004` §2's rule that the
error names what the author typed:

- **A `: ` line carrying no text.** A caption marker with no caption is a
  mistake, and emitting an empty `caption: []` would put a bare *"Figure 1:"* on
  the page.
- **A second `: ` line** immediately after the first. One construct takes one
  caption; the second line is either a mistake or a paragraph the author did not
  mean to mark, and both are better named than guessed.

  **This one does not fall out of §2's three spend conditions and needs state of
  its own**, which is recorded because an implementer will otherwise get silence
  where the gate demands an error: once a caption has spliced, the recorded
  region carries `#figure(…)` rather than the `#image(…)` it recorded, so a
  following `: ` paragraph fails the second condition and would print as prose
  rather than be refused. The walk therefore remembers that the point it just
  spent was spent, which is what turns the second line into the named error gate
  (4) pins.

**Not refused, deliberately: a `: ` line that follows nothing captionable.** It
is ordinary prose, unchanged, per the rule above. Refusing it would break a
document that never asked for a caption, which is the direction this project's
§2 rule does not run in.

**WIDENED 2026-08-31, by Phase 10's round 1, which caught this sentence going
uncorrected while its sibling one section up got a dated block.** The rule above is
about a `: ` line in the *body*, and it is unchanged there: a document that opens a
paragraph with `: ` where nothing captionable stands is untouched, as it has been
since Phase 1. **Inside `::: abstract` it is refused**, because that construct has
nowhere to put a caption and letting the line through would print a bare `: ` onto
the page inside a float — a mistyped marker reaching the reader, which is the
direction the rule *does* run in. The collision window gains one position and the
census still finds it empty.

**WIDENED again 2026-09-01, on drafting Phase 11: two positions, on one rule.** A `: `
line inside `::: keywords` is refused for the abstract's reason and one more of its
own — that block holds a single paragraph of terms, so a second paragraph is already
named whatever it opens with. The body rule is untouched for the third time, and the
census still finds the collision window empty.

**Round 1 also corrected the mechanism a draft of Phase 10 gave for that refusal.**
The draft said Phase 5's group "would silently take it as a caption".
`core/src/emit.rs:step`'s caption arm attaches on `group.is_some() || figure.live(…)`,
and Phase 10 makes the abstract a *sibling* of `Group` rather than a `Group` — so a
`: ` line inside an abstract is ordinary prose under the shipped code, and the
refusal is new code rather than a correction of group behaviour.

### Where the caption attaches, and why it is not `write_image` (decision, recorded)

Round 1 caught this and it is recorded so an implementer does not re-derive it:
**the caption arrives as a later parser event than the image, so
`core/src/emit.rs:write_image` cannot see it.** It is handed a finished call and
a `standalone` flag, and by then the caption has not been parsed.

**The caption looks back at an image already written; it does not hold the image
waiting for a caption.** That direction is the design, and it was chosen after
the other one failed three times.

**What was tried, and why it is recorded rather than deleted.** A draft extended
`Walk.pending` — the deferral `core/src/emit.rs:step` already runs, which holds a
finished image call and settles `standalone` one event late — to hold across
`Start(Paragraph)` as far as the following paragraph's first `Text`, which is the
first event that says whether a caption follows. Rounds 2, 3 and 4 each found a
different construct broken by that hold, and the third is what condemned the
approach rather than the wording:

- `core/src/emit.rs:Walk::finish` drains a held call in the **inline** form —
  `write_image(&mut self.bufs, &call, false)`, the `bool` discarded — which is
  correct today only because a call never survives to it. Held longer, a
  standalone image reaches the page as `#box(image(…))`.
- Both walk-ending sites hit that: `core/src/emit.rs:emit`, and
  `core/src/emit.rs:collect_definitions`, which takes a footnote body with
  `std::mem::replace(&mut walk, Walk::new()).finish()`.
- **`Walk.para` is a buffer offset, not a flag.** `step` computes
  `opened: *para == Some(top(bufs).len())` against the length recorded when the
  paragraph opened. A call flushed *after* that recording appends to the buffer
  and the offsets stop matching — so **the second of two consecutive standalone
  images is demoted to `#box(image(…))`**, measured against the shipped binary,
  where both are bare `#image(…)` today.

Three symptoms, one cause: the flush timing is load-bearing for machinery that
was not written against a longer hold. **So the flush timing does not change at
all.**

**The mechanism is a recorded splice point.** When
`core/src/emit.rs:write_image` writes a standalone call, the walk records where
it began in the buffer that received it. When a paragraph's first `Text` opens
`: `, the caption accumulates in a frame of its own on the `bufs` stack, and at
that paragraph's end the recorded region is rewritten from `#image(…)` to
`#figure(image(…), caption: [ … ])`. `Walk.pending` behaves exactly as it does
today, `Walk::finish` is untouched, `Walk.para` is never read at a moment its
offset has moved, and every one of the three symptoms above is unreachable
rather than fixed.

**The record is verified at use, never invalidated at a distance**, which is the
property that keeps this from becoming its own bookkeeping problem. It rests on
something true of the whole emitter rather than on care: **every write into a
`bufs` frame is an append** — no `truncate`, `insert`, `replace_range`, `drain`
or `remove` touches one anywhere in `core/src/emit.rs` — so a recorded offset
cannot shift while its frame is live. (`Walk.para` is the nearest idiom but not
an exact one: it is compared at use *and* cleared, at `Event::End(TagEnd::Paragraph)`.
What this borrows is the comparison, not the clearing.) A recorded point is spent
only when three things hold: the buffer
frame is the same depth it was written at, the recorded region still carries the
call it recorded, and **everything after that region is separator newlines and
nothing else**. Any content written in between fails the third, so no clearing
has to be scattered across the emitter's arms for a caption to refuse to attach
to the wrong thing.

**CORRECTED 2026-08-17, on shipping Phase 1: the append-only claim now has
exactly one exception, and it is the splice itself.** The paragraph above says
no `truncate` touches a `bufs` frame anywhere in `core/src/emit.rs`, which was
true when it was measured and stopped being true the moment the rewrite it
argues for was written: `core/src/emit.rs:splice_caption` truncates back to the
recorded point and appends the wrapper. **The argument is unchanged and this is
what it was for** — the one non-append write is the one that spends the record,
and it updates the record in the same breath, so every *other* write is still an
append and a live record's offset still cannot shift under it. Recorded because
a later reader re-deriving the measurement will find that `truncate` and needs
to know it is the sanctioned one rather than a hole in the design.
`rules/pipeline.md` carries the corrected wording, since that is the artifact
that tracks the code.

**The separators are the one detail an implementer will otherwise rediscover.**
By the time the caption's first `Text` arrives, `core/src/emit.rs:step`'s
paragraph arms have pushed a `'\n'` closing the image's paragraph and another
opening the caption's, for a paragraph that is about to be consumed rather than
printed. Both are unwound by the splice. Gate (1)'s byte-exact golden pins the
result either way.

### Why the caption is the author's and the format is the look's (decision, recorded)

This is `mpdf-004` Phase 3's seam, reused deliberately rather than reinvented:
**the author supplies the words and asks for the treatment; the look decides what
it looks like.** The author writes the caption text and the name; the look owns
the supplement, the type, whether the caption sits above or below, the separator,
and the numbering format. So `core/src/emit.rs` writes no `"Figure"`, no `":"`
and no `"1"` — the rule `mpdf-001` §2 set when it kept the emitter out of the
table header's boldness, applied one construct further along.

What that costs is that both bundled looks gain a `show figure` rule and a
`show figure.caption` rule of their own, and the two may disagree — which is the
point, not a defect. **The look contract does not widen for a caption** — OQ-3
resolved that in round 1: a caption needs no argument crossing the seam, only a
`show` rule over an element the emitter emits, which is how both looks already
reach `raw` and `table.cell` without an export. It may still widen in Phase 2, on
OQ-2's answer rather than on captions.

**Closed 2026-08-17, with OQ-3's own note: it does not widen.** OQ-2 resolved to
no frontmatter key, so nothing crosses in Phase 2 either, and the two bundled
looks reach a table and a listing with the rules they already carry. The sentence
above is left standing because it was true when written.

> **CORRECTED 2026-09-21, by `mpdf-012` Phase 1.** *"The look contract does not
> widen for a caption"* now has one exception, a diagram's. Whether a figure
> floats is set when it is constructed, through `placement` and `scope`, and a
> diagram's depends on its width against the page, which exists only at layout
> time inside the look. So the look builds that figure itself, and the caption
> and the name cross into its `diagram` function as arguments. The reason
> recorded above still holds for styling: the look styles a diagram's caption
> with the `show figure.caption` rule it already carries, and an image, a
> table, a code block and a group still cross nothing for their captions. See
> `specs/diagrams_mermaid_spec.md` §2.

### Where a figure sits is the look's, and a listing sits flush left (decision, recorded)

**APPENDED 2026-08-18, on drafting Phase 6.** The seam above says the look decides
what a caption looks like. It says nothing about where the *body* sits, because
until now nothing had to: `figure` centres its body, all three kinds took that,
and Phase 2 read the consequence at its gate and let it stand.

**Measured 2026-08-18 against the shipped Phase 5 binary, and the measurement is
what reopens it.** A one-line `fn` in a fenced block sits flush left uncaptioned
and **centred captioned** — the same code in two places in one document,
depending only on whether it carries a number. Multi-line is worse: the block is
centred as a unit, so its left edge lands wherever its longest line puts it,
relating to nothing. An image and a table lose nothing to centring, which is why
this is a rule about one kind and not about `figure`.

**The rule is a look's, per kind, and needs no mechanism this spec does not
have.** `show figure.where(kind: raw): set align(left)` returns the block to the
position its uncaptioned twin has, and carries the caption's own alignment with
it — one consequence rather than a second rule. Measured the same day, and two
further facts came with it. **A group of listings takes it**, because Typst
infers `raw` through the `grid` exactly as §2 measured for a Figure and a Table.
**A mixed group takes the kind of its first member**, which a draft of this
section got wrong by measuring one order and generalising: an image before a
listing reads *Figure* and stays centred, and a listing before an image reads
*Listing* and is left-aligned, image and all. Re-measured 2026-08-18 in both
orders after round 1 caught it. Nothing in this phase turns on it — the rule is
one line and no gate covers a mixed group — but it is recorded because "a mixed
group stays centred" is the sentence a later reader would otherwise carry away,
and it is false half the time.

**This is the first `.where(kind: …)` rule either bundled look carries**, and
that is the cost worth naming: `rules/pipeline.md` states kind-agnosticism as a
property of the looks, and Phase 6 corrects it rather than quietly falsifying it.
OQ-2 already put per-kind decisions in the look, and OQ-9 already priced one; this
is the first to be taken.

**Both looks take it, and that is not the seam collapsing.** Each still decides
for itself, and here they agree — as they already agree on `(1)` for an equation's
number and disagree on a caption's separator. The argument is about how code is
read, not about house style, so a third look that centred its listings would be
choosing something rather than inheriting it.

**WIDENED 2026-08-31, on drafting Phase 9: the claim that survives is "the position
its uncaptioned twin has", and the one that does not is this section's own
heading.** The rule above returns a captioned listing to its uncaptioned twin's
edge, and everything here names that edge as the prose's, because when it was
measured it was. Phase 9 moves *both* twins 2em off it — so the property this
section exists for is untouched, and "a listing sits flush left" stops being
literally true. **The rule itself is unchanged and is still required**, which is
measured rather than assumed: removing it while Phase 9's two rules stand puts the
captioned listing back in the centre, at column 16 against its uncaptioned twin's
column 4. Recorded because a later reader re-deriving "flush left" against the page
would find it false with no way to tell an omission from a regression.

### Why the check is on what the author wrote (decision, recorded)

`mpdf-004` §2 settled this shape once and it applies unchanged: **a construct
outside the dialect is a named error at the point the author wrote it, never a
silent drop and never a Typst identifier they have never seen.**

Two rules follow, and both exist because of the measurement above.

- **A label is scanned, not passed through.** A name must be a closed character
  set, checked in `core` with the author's line, because Typst's own failure
  names `<a-name>` with no line. The name's character set is Phase 3's to fix,
  and its spelling in a reference is OQ-8's; *that* it is checked here rather
  than left to Typst is fixed.
- **A reference to a name the document does not declare is refused by `core`,
  before Typst sees it.** This is the one place `core` does need to collect
  labels — not to make references work, which Typst does, but to make the *error*
  name the author's own line. That is a single pass over the declared names, not
  a symbol table with scoping rules, and `core/src/emit.rs:collect_definitions`
  already establishes the precedent of a pre-pass that gathers names before the
  main walk.

  **CORRECTED 2026-08-17, on drafting Phase 3: the check is not a pre-pass, and
  the sentence above named the wrong precedent.** A name is declared only on a
  caption line that *attaches*, and what decides attachment is the walk itself —
  so a pre-pass gathering names would have to re-run the walk Phase 1 built. The
  check instead collects declarations as the walk meets them and runs once the
  walk is done, which is what makes a reference above its declaration work. The
  claim this section makes is unchanged and is the one that mattered: the check
  is `core`'s, it is a single pass over declared names, and it exists so the error
  names the author's line. Phase 3's scope carries the ordering consequence.

**WIDENED 2026-08-18, on shipping Phase 3: the refusals here take an error type
of their own, and this section named none.** Every refusal in this spec until now
was an `Error::UnsupportedConstruct`, which reads *"unsupported markdown construct
'…' at line N"* and carries no room for a problem string. Phase 3's five cannot
all fit it — this section requires the character-set refusal to name what it
accepts, and "unsupported markdown construct 'name with a character outside …'"
is that requirement met by cramming. So `core/src/lib.rs:Error` gains a `Name`
variant carrying a line and a problem, on the argument `mpdf-004` added `Math`
under: **the construct is a caption or a link, both of which the dialect
supports, and what the error names is the name inside it.** Nothing about the
seam or the checks changes, and no wrapper does either — `cli`, `app` and `web`
all reach `Error` through `Display` alone.

**And one refusal falls out of two rules that had not met.** §2 refuses a `: `
line carrying no text; Phase 3 makes `{#name}` leave the caption. A line reading
`: {#fig:one}` is therefore both, and the implementation tests emptiness *after*
the group is dropped, so it is refused as a caption with no text rather than
labelling a bare *"Figure 1:"*. That is the older rule reached through the newer
syntax rather than a rule of its own; recorded because the gate did not name it
and a later reader would find the case in the tests with nothing behind it.

### Why citations are not in this spec (decision, recorded)

Raised directly during drafting, and recorded rather than left implicit, because
the two subjects look adjacent and are not.

**They share a shape and nothing else.** Both give a thing an identity and point
at it, and Typst supplies both natively — `cite` and `bibliography` beside `ref`
and `label`. That is the whole of the overlap.

The differences are structural, and each one lands somewhere different:

- **Direction.** A cross-reference points *inward*, at content the same document
  already contains and the same compile already has. A citation points *outward*,
  at a record that is not in the document at all.
- **A new channel, in three crates.** A `.bib` is a new asset kind.
  `core/src/lib.rs:Asset` carries one image file each, `core/src/lib.rs:image_paths`
  is the shopping list the CLI reads from disk, and `mpdf-003`'s watch loop
  watches the document and the files that list names. A bibliography would have to
  join all three. **Everything in this spec touches `core` alone** — the claim
  `mpdf-003` §2 makes pointed the other way, which `mpdf-004`'s phases each
  checked as a diff and this spec's phases will too.
- **A different observable.** Numbering and captions change the typography of
  content the document already has. A bibliography *adds a section* that is not in
  the markdown anywhere, which is a larger promise.
- **Scope discipline.** §5 refuses pre-abstraction before there are real
  consumers. Folding a second, larger subject into a spec that has shipped none of
  its own phases is that failure exactly.

**One thing is owed to the citation spec that does not yet exist, and it is
cheap: the addressing convention.** If this spec spells a name one way and a
citation spec spells it another, the dialect grows two ways to point at
something. So OQ-8 must choose a spelling that a citation spec could extend
rather than contradict, and OQ-5 asks whether "referencing" is a framework with two
kinds — which decides whether that later spec carries `extends: mpdf-005` or
`related` alone. That question is asked here and answered there; it is not a
reason to build the second subject now.

### Why `cli/src` and `app/src` are untouched (decision, recorded)

Neither wrapper reads the dialect. `cli/src/main.rs` and `app/src/document.rs`
both hand a markdown string and an asset list to `md2pdf_core::md_to_pdf`, so a
captioned, numbered, cross-referenced document converts through both the moment
`core` supports it. Each phase checks it as a diff, as `mpdf-004`'s three did.

**The claim is about `cli/src` and `app/src`, not about their tests**, and round
1 was right that the looser phrasing overreached. Two shipped assertions sit in
this work's blast radius even though no wrapper source changes, and both are safe
only because of the decision above: `cli/tests/cli_test.rs:emit_typst_reads_no_image`
asserts a bare `#image("dot.png"` over an *uncaptioned* fixture, and
`core/tests/golden_test.rs:the_articles_last_heading_is_not_on_the_first_page`
asserts pagination over `samples/article.md`, whose images are uncaptioned too.
Wrapping unconditionally would move both. Wrapping only what carries a caption
moves neither, and Phase 1's gate names them.

### The scheme is the author's and the mechanism is the look's, measured (decision, recorded)

§1.2 refuses "no numbering scheme beyond one counter per kind" and names the way back in
its own sentence: *"Typst supports all three through `figure`'s own `numbering` argument,
so **each is a later phase or a later spec** and none needs a new mechanism here."* Phase 7
is that phase for the first of the three, appended per §6.1 step 2 — the subject is figure
numbering, which this spec owns.

**Measured 2026-08-23 through the shipped pipeline**, over three probes, each a temporary
edit to `core/assets/template.typ` reverted after its run.

**The obvious design fails, and that is why the rules are written out below rather than
left to an implementer.** With `set heading(numbering: none)` — which both looks carry
today — `counter(heading).get().first()` is `0`, and a figure numbered off it reads
**`Table 0.1`** and **`Table 0.2`** across two sections. A `numbering` argument alone does
not reach this scheme: the section counter does not advance while its own numbering is
`none`.

**The rule set is three rules and this is all of them**, as measured:

```typst
set heading(numbering: if figures == "sectioned" { (..n) => none } else { none })
show heading.where(level: 1): it => {
  if figures == "sectioned" {
    counter(figure.where(kind: image)).update(0)
    counter(figure.where(kind: table)).update(0)
    counter(figure.where(kind: raw)).update(0)
  }
  it
}
set figure(numbering: if figures == "sectioned" {
  (..n) => numbering("1.1", counter(heading).get().first(), n.pos().first())
} else { "1" })
```

Each of the three carries a decision, and each was measured against the shape that looks
right and is not:

- **`(..n) => none` rather than `"1."` with `show heading: it => it.body`.** Both advance
  the counter and neither puts a number on the page, and the second was measured and
  **rejected**: replacing a heading with its inline body leaves both looks'
  `show heading: set block(above: …, below: …)` nothing to apply to, so a sectioned
  document's headings lose their spacing and read as ordinary paragraphs. A numbering
  function returning `none` keeps a heading a heading.
- **`heading.where(level: 1)` rather than `heading`.** An unscoped rule restarts the
  counters at a `##` as well, so two tables in one section either side of a subheading both
  read `Table 1.1`. Scoped to level 1 they read **`Table 1.1`** and **`Table 1.2`**.
- **All three kinds, not the one a probe happens to use.** This spec numbers images, tables
  and listings on counters of their own, so a reset naming only `kind: table` hands an image
  the advancing prefix with no restart. Measured over a document carrying a subheading, two
  tables and an image: **`Table 1.1`**, **`Table 1.2`**, **`Figure 1.1`**, then
  **`Table 2.1`** under the next `#`.

**The conditional is *not* `equations`' conditional, and reading it as one ships a silent
no-op.** `equations` is a ternary inside a `set` argument, and both look files carry a
comment recording why: a `set` written inside a scoped `if` block "would compile, emit a
valid PDF, and put no number on any page". **One of the three rules above is a `show`
rule**, for which that form does not exist — so its branch moves **inside the closure** and
the rule itself is installed unconditionally. The other two are `set` rules and keep the
ternary-in-argument shape the looks already use.

**Inertness is measured rather than argued, because a golden cannot see it.** The same
document compiled under the shipped look and under a look carrying all three rules with
`figures: "flat"` produced **byte-identical PDFs** — `448e98a8…`, 2026-08-23. That is
`mpdf-004` Phase 3's property held rather than bent, and §4's gate reproduces the
comparison rather than asserting it.

**The author says whether and the look says how, on `equations`' own precedent.** A
frontmatter key selects the scheme and each look implements it. The alternative — the look
deciding alone — is refused: it would mean a *third look* to get a numbering scheme, which
makes a look the unit of a numbering choice rather than of a house style, and OQ-2 already
refused a frontmatter key for the three `figure` *kinds* on the opposite ground. Kinds are
typography; a scheme is what the document is.

**The key is `figures`, taking `flat` and `sectioned`, and `flat` is the default.** It is
named for what it governs, beside `equations`, which governs the other numbered thing. What
it does *not* govern is recorded in OQ-16: a `$$…$$` under `equations: numbered` keeps
`(1)` and takes no section, because Typst numbers it through `math.equation` and the rules
above reach `figure`.

**Two of §1.2's three schemes are deliberately not here.** A per-chapter restart *without* a
prefix is the same mechanism minus one argument, so it costs nothing different and is a
value the same key can take the day someone wants it — `mpdf-007` OQ-4's shape, a question
that does not discriminate. **`A.1` appendices are a different subject**: an appendix is a
document-structure concept this dialect does not carry and markdown has no syntax for, so
it needs something invented before it needs a number. OQ-16 records both.

### The author says how deep and the look says what a number looks like, measured (decision, recorded)

§1.2 refuses a caption on a heading and, in the same sentence, records where heading
numbering lives today: *"Headings are already numbered by Typst if a look asks, and both
bundled looks currently decline."* Phase 8 moves the asking from the look to the document,
onto the seam `equations` and `figures` already sit on.

**Measured 2026-08-31 through the shipped pipeline**, on Phase 7's own method — a
temporary `headings` parameter added to `core/assets/template.typ` with a literal default,
rebuilt and reverted after each run, the PDF read with `pdftotext`.

**The rule is one rule, and it replaces the line Phase 7 wrote:**

```typst
set heading(numbering: if headings != "plain" {
  (..n) => if n.pos().len() <= int(headings) { numbering("1.1", ..n.pos()) }
} else if figures == "sectioned" { (..n) => none } else { none })
```

**It replaces rather than joins, for the reason Phase 7 recorded about its own rule 1** —
two `set heading(numbering: …)` lines and the later one wins, so a rule added *above*
Phase 7's silently no-ops back to unnumbered headings and `Table 0.1`.

Four things were measured, each against the shape that looks right:

- **The cap is the whole depth mechanism, and returning `none` above it is what makes it
  one.** At `headings: 2`, over a document of `#`, `##`, `###`, `##`, `#`: **`1 First`**,
  **`1.1 Background`**, **`Detail`** carrying no number, **`1.2 Second Background`**,
  **`2 Second`**. The `###` takes no number and the `##` after it still reads **`1.2`**, so
  a level above the cap costs the levels below it nothing — which is the property a cap
  implemented by suppressing the *element* would not have.
- **The pattern extends itself.** The same document at `headings: 3` reads
  **`1.1.1 Detail`**. `numbering("1.1", ..)` repeats its last separator for arguments
  beyond the pattern, so one pattern serves all six levels and no look carries six.
- **Phase 7's scheme survives underneath, measured together rather than argued apart.** A
  `figures: sectioned` document of three captioned tables at `headings: 2` reads
  **`Table 1.1`**, **`Table 1.2`** and **`Table 2.1`** beside **`1 First`**,
  **`1.1 Background`** and **`2 Second`**, and `[](#tab:one)` reads **`Table 1.1`**.
  Phase 7's `(..n) => none` branch is *subsumed* rather than fought: it exists only to
  advance `counter(heading)`, and a real numbering function advances it too — so the two
  keys compose without either knowing about the other.
- **Inertness is measured rather than argued, because a golden cannot see it.** Three
  fixtures compiled under the shipped look and under the probe carrying the rule with
  `headings: "plain"` produced **byte-identical PDFs**, 2026-08-31. **The three are
  specified, because a hash a second person cannot reproduce is a number the gate would
  pass on trust:** one body throughout — `# First`, `## Background`, `### Detail`,
  `## Second Background`, `# Second`, each followed by a blank line and one short line of
  prose — under three frontmatters, being `figures: sectioned`, `figures: flat`, and no
  frontmatter block at all. They carry **two** hashes and not three: `013e44a5…` for the
  sectioned one, and `ee54df7f…` for *both* the flat one and the one with no block, which
  coincide because `flat` is the resolved default — which is
  `core/tests/golden_test.rs:the_two_forms_of_the_default_compile_to_the_same_bytes`'
  property showing up in the measurement rather than a collision.
  That is `mpdf-004` Phase 3's property held rather than bent, and §4's gate reproduces the
  comparison rather than asserting it.

**The key is `headings`, taking `plain` and `1`–`6`, and `plain` is the default.**

- **`headings` rather than `sections`.** A *section* in this project is a markdown file a
  master names — `core/src/lib.rs:section_paths`, and `rules/pipeline.md`'s "a master and
  the sections it names". `sections: numbered` would read as numbering the *files*, which
  is `mpdf-008`'s subject and not this one.
- **A depth rather than a boolean, and no `numbered` beside it.** The value is the deepest
  level that carries a number. `numbered` as an eighth name would be a second spelling of
  `6`, and this schema has no synonyms. This is the one place it departs from `equations`'
  and `figures`' two-name shape, and it departs because the question is genuinely not
  binary: **Pandoc's `--number-sections` is the binary form, and the depth is exactly what
  its authors then cannot tune** — its manual documents no depth control at all. So
  `mpdf-001`'s "Pandoc is the inspiration" stops at the shape here, as this spec's own
  `reference` block already stops at it for `implicit_figures`. LaTeX's `secnumdepth` is
  the integer precedent an author will recognise, and it is the one Pandoc does not offer.
- **An integer-valued key is not new here.** `columns` takes `1` or `2` against a closed
  set; this is that shape with seven members rather than two. The value crosses to the look
  as the string it was written as, exactly as `equations` and `figures` do, and the look
  converts it — `int(headings)` — so **no numbering format string reaches the emitter** and
  the seam Phase 7 drew holds unchanged.

**What the author does not decide is what a number looks like.** `1.1` against `1.1.`
against `I.1`, and whether it sits in the margin, stay the look's, on `equations`' and
`figures`' precedent: the author says *how deep*, the look says *how*. A depth is a scheme
and a scheme is what the document is; a separator is typography, which OQ-2 already refused
a key for.

### A listing sits off the margin, and its caption goes with it, measured (decision, recorded)

**APPENDED 2026-08-31**, on the prototype logged below. Phase 6 sent a captioned listing back
to the edge its uncaptioned twin stands on, and that edge is the prose's. This phase moves
both twins 2em off it.

**The want is legibility rather than a defect, and that is said plainly because it is the
weaker warrant.** Phase 6 took a page that was wrong — the same `fn` standing in two places
in one document — and made it right. Nothing here is wrong: a block of code that begins where
the sentence above it begins is merely doing all its work with a fixed-width face and no
other mark that it is a block. A reader will ask what was broken, and the answer is nothing.

**Measured 2026-08-31 through the shipped pipeline**, on Phases 7 and 8's own method — a
temporary edit to a look file, rebuilt, compiled through the CLI and read with
`pdftotext -layout`, then reverted. The probe is gate (1)'s document: an uncaptioned block, a
captioned one, a group of two listings, a mixed group in each order, a block in a list item
and a block in a block quote.

**The columns below are one probe's grid, and what reproduces is the *relations* rather than
the absolute numbers** — recorded because Phase 8's round 1 caught this spec publishing a
number a second person could not re-derive, and the same trap is here in a different shape.
`pdftotext -layout` re-grids per document, so a probe whose prose wraps differently reports
different columns for the same page: a second measurement of the same rules read the list
item at 2 → 8 where this one reads 2 → 6. **Three relations are what the phase is keyed to,
and not one of them is a literal.** Two are equalities — the twins land on the same column,
and the caption lands on the body's column. **The third is a negative rather than an
equality**, and saying so is the point: an image-first group's listing stays *centred*, which
the bullet below records as a move from column 25 to 27. No gate is keyed to the third; gate
(1) reads it by eye and OQ-18 owns the asymmetry.

**The tool's grid also quantises**, so two blocks with identical left edges can report
adjacent columns: measured in the configuration where the first rule is installed without the
second, where the twins read **4 and 5** on one edge. That is why gate (2) says to confirm
against the rendered page when two columns differ by exactly one, and why the check is an
equality read inside one run rather than a number carried between probes.

**The rule is two rules, and the first is the one that matters:**

```typst
show raw.where(block: true): set block(inset: (left: 2em))
show figure.caption.where(kind: raw): it => pad(left: 2em, it)
```

**The inset is on `raw` and not on the `figure`, and that is the whole of why this does not
undo Phase 6.** A rule on the figure is the spelling an implementer reaches for and it was
measured and rejected: it reaches only a *captioned* listing, so the same code would stand at
two edges in one document depending on whether it carries a number — Phase 6's defect,
reintroduced by the fix for something else. On `raw.where(block: true)` both twins move by
the same 2em: the probe's uncaptioned block and its captioned neighbour went from column 0 to
column 4 together.

**Phase 6's rule is *not* subsumed and stays**, which a draft of this section assumed and the
measurement falsified. With the two rules above installed and
`show figure.where(kind: raw): set align(left)` removed, the captioned listing centres to
**column 16** while its uncaptioned twin sits at **column 4**, and a group of two listings
goes to 17 and 18. So this phase adds two rules to a look and removes none.

**The caption is a second rule with a second argument, not a consequence of the first.**
Phase 6 got the caption for free — `set align(left)` on the figure carried it. An inset on
the *body* cannot, because a caption is not a `raw` block: measured at column 0 under a block
sitting at column 4, before the second rule was added. So it is argued separately, and the
argument is that a caption names the thing above it and reads as detached from a block whose
edge it does not share. `figure.caption.where(kind: raw)` is a real selector on the pinned
0.15.1, which was not obvious from the docs and is recorded so it is not re-derived.

**Two consequences are recorded because they are what a reader will find and call bugs.**

- **The inset compounds with an enclosing indent, and that is wanted.** A code block inside a
  list item went from column 2 to column 6, and one inside a block quote from 2 to 7. The
  block sits 2em off *its own container's* edge rather than 2em off the page, which is the
  same relation it has at the top level.
- **A listing inside an image-first group is untouched by all of this.** Phase 6 measured that
  a mixed group takes its *first member's* kind — listing-first reads *Listing* and goes left,
  image-first reads *Figure* and stays centred. Under these rules the image-first group's
  listing member moved from column 25 to **column 27**: still centred, and now 2em further in.
  Nothing here fixes that and nothing here should. It is Phase 6's asymmetry, and the fix is a
  rule that places a group by what it contains rather than by its first member, which is a
  kind question no phase has wanted. OQ-18 carries it.

**The value is 2em and it is the look's**, on the seam every phase since Phase 1 has used:
the author writes the code and the look decides where it sits. There is no frontmatter key,
because OQ-2 refused one for per-kind typography and nothing here reopens that. Both bundled
looks take the same two rules and the same value, for the reason Phase 6 gave for its own
agreement — how code is read is not house style — so a third look choosing 1em or zero would
be choosing rather than inheriting.

**The two `2em`s are the same number in different units, and a third look is the one that
finds out.** The first resolves against the size in effect on the `raw` block and the second
against the size in effect on the caption. They land on one edge in both bundled looks only
because each look sizes the two the same — the article at 9pt and 9pt, the press release at
9.5pt and 9.5pt — which is a coincidence of house style rather than a property of the rules.
A look that set a caption smaller than its code would misalign the caption from the block it
names, silently and by exactly the ratio. **The contract a third look inherits is therefore
"the caption sits on the block's edge", not "both numbers are 2em"**, and the two bundled
looks satisfy it by having nothing to reconcile. Recorded rather than fixed: an absolute
length would remove the coupling and would also stop the inset scaling with the code it
offsets, which is the property that makes `em` the right unit for the first rule.

### The terms are the author's and the separator is the look's, measured (decision, recorded)

**APPENDED 2026-09-01**, on OQ-20 becoming real and per §6.1 step 2. Phase 10 reserved one word
and OQ-20 recorded that the family question "becomes real at the second word, not the first".
Phase 11 is that second word, so the question is answered here rather than deferred again.

**Keywords are metadata and not prose, and the obvious home for metadata was measured and
rejected.** A list of index terms has no sentences; it is the same kind of thing as `author`
and `affiliation`, so an eleventh frontmatter key is what a reader reaches for first. **It
cannot be placed.** Measured 2026-09-01 over `tests/fixtures/abstract.md` and
`samples/showcase/showcase.md` by probing `core/assets/template.typ` and compiling through the
CLI, then reverting — the technique every phase since Phase 5 has used:

| where the look issues the float | where it lands |
|---|---|
| inside `#let template`, before `doc` | between the title block and the abstract, **whatever the author wrote** |
| inside `#let template`, after `doc` | **page 6** of the six-page showcase, and page 1 of a one-page fixture |

**Row 1 is rejected for the reason a float has to be, and not for landing above the
abstract** — round 1 was right that the earlier wording presupposed an ordering this design
then declines to impose. A look placing the terms from its own arguments places them at a
fixed point in its own template, so their position on the page is the *look's* and cannot
follow what the author wrote: keywords written above an abstract and keywords written below
one land in the same place. That is source order and page order coming apart, which is what
`mpdf-004` Phase 3's property forbids, and it is the same defect whichever way round the
author would have preferred. Row 2 fails outright, and a one-page probe passes it, which is
why the six-page reading is the one recorded.

A frontmatter key could reach the right place only by the emitter passing it into the
abstract's own call, which couples a key to a construct and has no answer at all for a
document with keywords and no abstract. **So the terms live in the body, and the delimiter is
already there.**

**`::: keywords` holds exactly one paragraph, and its terms are separated by `;`.**

```markdown
::: keywords

typesetting; markdown; figure numbering, sectioned

:::
```

**`;` is the corpus's own separator for a list whose members may hold commas**, not a new
convention: `mpdf-001` chose it for `author` and `affiliation` because `Po, Iva` and
`Anthropic, San Francisco` each carry one. A keyword may too — *figure numbering, sectioned* —
so the same reasoning lands on the same character, and an author who has written a frontmatter
list has already met it.

**The terms cross as an array of *content*, and this is the correction round 1 forced.** The
call is

```
#keywords(([typesetting], [markdown], [figure numbering, sectioned]))
```

**A draft of this section said string literals, on `typst_authors_or_none`'s precedent, and
that is the wrong precedent and would not have compiled.** `core/src/emit.rs:typst_string`'s
own doc comment is the measurement that refutes it: a string literal "interprets only `\` and
`"`, and escaping the markup set inside one would put the backslashes into the PDF". The
region the closer reads has **already** been escaped for markup mode by
`core/src/emit.rs:escape_into` at the `Event::Text` arm, and `-` is in
`core/src/emit.rs:SPECIAL` — so measured 2026-09-01 through the shipped pipeline, the
paragraph `cross-references; C# and C++; a_b` reaches the buffer as
`cross\-references; C\# and C\+\+; a\_b`. Put in quotes those are unknown string escapes;
escaped a second time they compound to `cross\\\-references`. **A hyphenated keyword is the
common case, not an edge**, which is what makes this a defect rather than a wrinkle.

**Content is right because the buffer is already content.** `core/src/emit.rs:splice_caption`
and `core/src/emit.rs:close_group` both wrap a buffered, already-escaped region in `[…]` —
a caption is exactly this, over one item instead of several — so **no second escape runs at
all**, and the seam this rests on is the caption's rather than the frontmatter's. Three
consequences fall out: `[` and `]` are in `SPECIAL`, so a term cannot close its own bracket; a
soft break inside a term is a newline in markup, which reads as a space and which a string
literal could not have held; and **OQ-21's widening becomes a change to one refusal rather
than to this crossing**, because a term carrying emphasis is already `#emph[…]` in the buffer
by the time the closer sees it. `core/src/emit.rs:typst_array` still builds the array, its
one-element trailing comma included.

**A term is plain text, and this is a closed rule rather than a simplification.** The split
runs on `;` over the buffered region, and `;` is not in `SPECIAL`, so it is a character the
escape pass never touches. What makes the split *safe* is the plain-text rule: with markup
permitted, a `;` could stand inside `#raw("a;b")` from inline code, inside a link's URL or
inside a `$…$` span, and the split would break a term at a semicolon the author never wrote as
a separator. So text and soft breaks are what a keywords block may hold, and emphasis,
strikethrough, inline code, a link, a formula, a footnote, an image, a citation and a **hard
break** are each named at the author's own line — the hard break because
`core/src/emit.rs:step` writes it as a `\` and a newline, which would land inside a term, and
because Phase 10 *permitted* one inside an abstract, so the divergence is the author's to be
told about. OQ-21 carries the widening, and widening a refusal never moves a document that
already compiles.

**Both front-matter blocks must precede the body, and their order between themselves is the
author's.** Phase 10 required the abstract to be first because both looks lift it out of the
flow, so source order and page order would otherwise disagree. The same reasoning covers two
blocks and stops there: **floats stack in the order they are issued**, measured 2026-09-01
over `tests/fixtures/abstract.md` with a probe issuing a third float after the abstract's —
the title block, then the abstract ending at y 231.53, then the keywords line at
y 247.20–257.46, then the body heading at y 271.76, in source order with no overlap. So
keywords above an abstract typeset above it, which is the author's own order rather than a
mistake to name, and **no ordering refusal exists**. What is refused is body content above
either.

**That widens a shipped refusal, and §4's step 1 says so rather than leaving it to be
found.** Phase 10's abstract had to be the document's *first block*; under the front-matter
rule it may follow keywords. Widening a refusal breaks no document that compiles, which is why
this is a phase and not a supersession. **What moves is the prose and not the message**, which
round 2 corrected: `rules/pipeline.md`'s "It must be the document's first block" and its
user-facing twins all stop being accurate and are named in the close-out, while the refusal's
own string — `abstract that is not the document's first block` — stays true wherever it still
fires, since body content or a second abstract above one does mean it is not the first block.
**The literal does not move**, and `core/tests/golden_test.rs`' shipped rows for it do not
either.

**The mechanism generalises and the namespace does not**, which is OQ-20's answer stated as
code. Phase 10's first-block test reads "the document body holds only newlines". Phase 11
replaces it with "the document body holds only newlines *past where the front matter ends*", a
single new `Walk` field that each front-matter closer advances — so both constructs read one
test and a third would read it too. `core/src/emit.rs:RESERVED` grows from a one-element set to
a two-entry table of word to construct. **What does not generalise is the cost**: every
reserved word still buys its own look export, its own refusals and its own gate rows, so a
third is a phase and not a configuration. Two members are enough to see the shape and not
enough to justify an open namespace.

**Two traps repeat from Phase 10 and are recorded so a third look does not rediscover them**,
and both were met while probing rather than reasoned about. `place(top + center, …)` sets the
alignment its content inherits, so a keywords line centres itself unless the look says
otherwise — the same trap Phase 10 hit with the abstract's paragraphs. And **a look closure
captures the scope it is written in**: a `#let keywords` written *after* `#let template` fails
a document that reaches it with **`unknown variable: keywords`**, measured 2026-09-01, and the
message names the look's own identifier rather than anything the author wrote. In the shipped
design the *body* issues both calls, so no look-internal ordering constraint exists at all —
recorded because both probes that measured anything here had to create one, and a reader of
either would carry the constraint away with it.

### A name may stand on the line below, and newlines are what bound it (decision, recorded)

**APPENDED 2026-09-01**, on the adjacency rule being found inconsistent with the caption it
was modelled on, and per §6.1 step 2.

**An equation's `{#name}` may sit on the next line, or in the next paragraph, and what bounds
it is that everything between is newlines.** Phase 4 required the group to be the text run
*immediately* following the closing `$$`. The widened rule is
`core/src/emit.rs:Figure::live`'s, unchanged and now shared: same frame, the recorded span
still standing, and a tail of nothing but the newlines the paragraph arms push.

**The inconsistency is what makes this a defect rather than a preference, and it is in the
corpus rather than in an argument.** `samples/showcase/sections/blocks.md:62` writes a
caption's own name on a continuation line —

```markdown
: The three kinds a caption reaches, and the counter each one keeps.
  {#tab:kinds}
```

— and it names, because a caption collects its whole paragraph and `caption_name` takes the
last group in it. So the dialect already says a name may stand on the line below, *unless the
construct is an equation*. Phase 4 reached that asymmetry honestly — it recorded the
allowance as "dropped, because a label is adjacent where a caption is a paragraph away" — but
what it priced was the *mechanism*, not the rule an author has to hold.

**What the author gets today is the silent drop the dialect exists to refuse, measured
2026-09-01 through the shipped binary.** `$$x = 1$$` with `{#eq:one}` a line below emits
`{\#eq:one}` and **prints the group on the page**. Referenced, it fails — but at the
*reference's* line, `nothing declares the name 'eq:one'`, which names neither the label the
author wrote nor the line they wrote it on. Both halves are worse than a refusal, and the
second is worse than the first.

**The write becomes an insert, and this is the one detail an implementer will otherwise
rediscover.** The label is appended at the end of the buffer today, which is correct only
while the equation is the last thing in it. A paragraph away the buffer already holds
`$ x = 1 $\n\n`, and appending would put `<eq:one>` after the break, where Typst attaches it
to something else or to nothing. It is inserted at the record's own end,
`start + written.len()`. **In the adjacent case that offset *is* the end of the buffer**, so
the bytes a shipped document emits do not move — measured, and §4's gate (2) is what holds it.

**One refusal, and it is what the widening pays for.** A **paragraph whose whole text** is a
`{#…}` group, with no caption open and nothing live to name, is refused at its own line rather
than escaped onto the page. A name written too far from its equation, or above a figure that
has no caption to carry it, is a mistake in every case the dialect can express, and the shape
is reserved in two positions already.

**The paragraph is the unit, not the run, and round 1 is why.** A draft reserved the shape at
*a whole text run*, which is broader than it reads: measured 2026-09-01, `An inline $x + 1$
{#eq:inline}` hands the walk a trailing run of `" {#eq:inline}"` that trims to a bare group, so
a run-scoped refusal turns a line **Phase 4 decided stays prose** into an error beside a
visible formula. Scoping to the paragraph is `:::`'s own discipline one construct along —
`core/src/emit.rs:whole_paragraph` beside the arm's `opens`, the same pair that keeps `:::` a
delimiter in one position rather than a ban.

**Two boundaries fall out of that and are recorded rather than left to be met.** A **tight**
list item's content is bare inlines with no paragraph at all, so `- {#fig:one}` stays prose
where a loose item's and a block quote's are refused — measured. And **precedence needs no
rule**: with nothing live to name the branch never reaches `equation_name`, so `{#eq one}` and
`{#}` alone take this refusal, while the same groups under a live equation take
`core/src/emit.rs:check_name`'s own message naming the character or the emptiness. Both
readings are the useful one and neither had to be chosen.

**A caption needs no guard of its own, and both round-2 lenses caught a draft claiming one was
load-bearing.** `core/src/emit.rs:step`'s caption-marker arm sets `*para = None`
*before* it pushes the caption's buffer frame, on its own recorded reason that "a caption is not
a paragraph", and nothing inside that frame sets it again, a caption holding inline content
only. So `opens` is false for **every** run inside a caption, and the showcase's continuation
line is excluded by the paragraph rule itself rather than by anything written for it — measured
2026-09-01 by building the refusal with no caption test at all: the showcase compiles and
`{#tab:kinds}` still leaves the page. A `caption.is_none()` test is kept as defence in depth,
against a later change that gave a caption a paragraph of its own, and **the phase states that
no case fails without it** rather than claiming a discrimination it does not have.

**That also corrects what the census counts.** A group alone on a *line* is broader than a
paragraph whose whole text is a group: the corpus's one line-hit,
`samples/showcase/sections/blocks.md:62`, sits inside a caption's paragraph and is therefore
**not** an instance of the reserved shape. The corpus holds **none**, which makes the narrowing
safer than a draft claimed rather than less so.

**What is deliberately not widened is the run itself.** `$$…$$ see {#eq:one}` and
`$$…$$ {#eq:one} and more` stay the prose Phase 4 made them, and OQ-10's leading-text
measurement stands: the group must still be the whole of a run, and only *which* run has
moved. A rule that read part of a run would be the one no author can hold.

## 3. Open questions

- **OQ-1** — ~~what is the syntax for a caption and for a name?~~ **RESOLVED
  (2026-08-15), in round 1 and corrected in round 2: the caption is a paragraph
  of its own, separated by a blank line, opening `: `; a name rides its end as
  `{#name}`.** Round 1's resolution said "the line immediately after the
  construct", and round 2 falsified that by running the parser — with no blank
  line the image and the caption are one paragraph joined by a `SoftBreak`, and
  the example converted to the inline form plus literal `: ` text. §2 records the
  choice, the census behind it, and the rejected spelling. Alt text stays refused as a caption source, on
  `mpdf-002` §1.1's ground; a fenced-div wrapper was weighed and is more syntax
  than one line of prose needs.

  **The question split, and only the caption half was Phase 1's.** The reference
  spelling — `[](#fig:pipeline)`, the one shape that reinterprets a construct
  `mpdf-001` shipped — is a separate call, and OQ-8 carries it against Phase 3.
  That split is what unblocks Phase 1 without pre-deciding the harder half.

- **OQ-2** — ~~does `equations: numbered` generalise, and how?~~ **RESOLVED
  (2026-08-17), after Phase 1 shipped and from a measurement against it: it does
  not generalise, and nothing generalises it. There is no frontmatter key for
  figures, tables or listings — the caption is the ask, and the look decides
  whether a kind carries a number.** The draft offered three shapes and its own
  default was sibling keys; the answer is a fourth the draft did not list, and
  **`supersedes` stays `null` for the reason the draft wanted rather than the one
  it named**.

  **The question presumed a symmetry that the Typst defaults do not have, which
  is what dissolves it.** `math.equation` defaults to `numbering: none`, so
  `equations: numbered` exists to turn numbering **on** and its default `plain`
  is the inert one. `figure` defaults to `numbering: "1"`, so a key here would
  turn numbering **off**. Sibling keys would therefore be four keys over one
  value set with *opposite* defaults — `equations: plain` against
  `figures: numbered` — which reads as a symmetry and behaves as a trap.

  **And the off case needs no key, which is the measurement.** Taken 2026-08-17
  against the shipped Phase 1 by adding one line to `core/assets/template.typ`
  and compiling `tests/fixtures/captions.md`:
  `show figure.where(kind: image): set figure(numbering: none)` returns the
  caption to bare prose — no supplement, no number, no separator — **per kind,
  with no argument crossing the seam and no key in the frontmatter.** That is
  OQ-3's resolution applied one construct further along, and it means the look
  can already express everything a key would have carried.

  **So `equations` stops being an inconsistency and becomes the odd case
  explained.** An equation has no caption, so there is no authorial act to read
  the ask from, which is exactly why `mpdf-004` Phase 3 needed a key; a figure
  has one, and writing it *is* the ask. The two answers differ because the two
  constructs differ, not because one of them is a legacy.

  **The consumer that most wants an unnumbered caption is a look, not a
  document.** A press release carrying one photograph almost certainly does not
  want *"Figure 1"* under it, and that is a fact about press releases rather than
  about any one press release — so it belongs in `core/assets/press-release.typ`,
  where this resolution puts it. Whether that look should in fact suppress is a
  look decision left to Phase 2, not settled here: Phase 1 shipped it numbering
  figures, and changing that moves a page.

  What this costs, recorded rather than waved past: an author who wants captions
  without numbers in *one* document edits a look instead of a frontmatter key.
  No such consumer exists yet, and §5's scope discipline refuses the
  pre-abstraction until one does. **If one turns up, the answer is a new
  question and a new phase, not this one reopened** — and it starts from a
  corpus where the key was never added, which is the cheaper place to start.

- **OQ-3** — ~~does the look contract widen a sixth time?~~ **RESOLVED
  (2026-08-15), in round 1, for Phase 1: no, and nothing is added to the
  contract.** A caption needs no argument crossing the seam. Both looks already
  reach `raw` and `table.cell` with `show` rules and no export —
  `core/assets/template.typ` and `core/assets/press-release.typ` each carry two —
  so `show figure` and `show figure.caption` are reached the same way.
  `mpdf-001` Phase 9's contract, moved to five by `mpdf-004` Phase 3, is
  untouched here. **It may still move in Phase 2**, where OQ-2's frontmatter
  answer could push keys across; that is Phase 2's question, not this one's.

  **Closed 2026-08-17: it does not move.** OQ-2 resolved to no frontmatter key at
  all, so there is nothing to push across, and Phase 2's own scope says the
  contract stays at five for the second phase running. The clause above is left
  standing because it was true when written; this note is what stops a
  consistency sweep reading it as live.

- **OQ-4** — ~~should a reference to an equation read `(1)` or `Equation 1`?~~
  **RESOLVED for Phase 3 (2026-08-17), by taking the subject out of it rather
  than by answering it: equations leave Phase 3 and become Phase 4. CLOSED
  (2026-08-18) in both halves on drafting Phase 4 — see the note at the end of
  this entry.**

  **The question turned out to carry two independent unresolved decisions, and a
  phase holding two is one a round cannot converge.** The first is the compile
  prerequisite the widening below found. The second the draft did not notice it
  was missing: **a name rides the end of a caption line, and an equation has no
  caption line to ride.** A bare `: {#eq:one}` is a marker with no text, which is
  §2's own first refusal, so naming an equation needs syntax Phase 1 did not
  choose — and Phase 2's rule, "no new syntax: if this phase needs any, Phase 1
  chose wrongly", applies to Phase 3 unchanged. OQ-10 carries that half.

  **The obvious shortcut is disqualified by measurement rather than by taste.**
  Wrapping the equation in a `figure` so it takes the caption machinery was
  measured 2026-08-17 against the pinned 0.15.1:
  `#figure($ y = 2 $, caption: [A wrapped equation]) <eq:two>` under
  `equations: numbered` puts **two numbers on the page** — the equation's own
  `(2)` at the margin and a `Figure 1.` caption beneath it — and `@eq:two` reads
  **"Figure 1"**, because `figure` infers no math kind from an equation body.
  Under `plain` the same source shows one number and still the wrong supplement.
  So the wrap is wrong in one setting or the other depending on a key the author
  set for an unrelated reason, and it is out before Phase 4 starts.

  Re-measured the same day, confirming Phase 2's round: a labelled `$ x = 1 $`
  with `@eq:one` fails `equations: plain` with ``cannot reference equation
  without numbering`` and compiles under `equations: numbered`, where the page
  reads `(1)` and the reference reads `Equation 1`. **So the disagreement this
  question was originally about is real and visible on one page**, and it is
  Phase 4's to settle along with the shape that makes the default compile.

  What Phase 3 takes from this is a boundary rather than an answer: it labels the
  three `figure` kinds, and a display equation stays exactly what it is today.
  **That is the third of the three shapes Phase 2's round named below**, taken
  for a reason that round did not have: the carrier is missing, not just the
  numbering.

  The original question, kept as the record — its classification and the phase it
  names are both superseded by the resolution above. §2
  measured that the page and the reference disagree today, because the format
  lives in `math.equation` and the supplement lives in `ref`. Typst's
  `set ref(supplement: none)` is one candidate and a `show ref` rule keyed to the
  element is another; both are look decisions by §2's seam, which means the
  answer may be "the two looks decide, and they may differ". Answerable from code
  during review. Blocks Phase 3.

  **WIDENED 2026-08-17, by Phase 2's round 2, and the harder half is new: under
  the default an equation reference does not read anything, because it does not
  compile.** Typst's "cannot reference X without numbering" is generic over the
  element rather than special to `figure`, and both looks set
  `math.equation(numbering: … else { none })` while `mpdf-004` Phase 3 made
  `plain` the frontmatter default — so the default path *is* the unnumbered one.
  Measured against the pinned 0.15.1 by putting a labelled `$ x = 1 $` and a
  `@ref` to it in a look and compiling twice: `equations: plain` fails with
  ``cannot reference equation without numbering``, `equations: numbered`
  compiles.

  **So Phase 3's "a reference becomes `@name` … equations included" would fail
  the compile for every document that did not opt in**, which is a correctness
  claim rather than a typographic one and is why this is recorded against OQ-4
  rather than left to be found late. It also explains why §2's measurement table
  did not catch it: that probe was run "with `mpdf-004` Phase 3's numbering rule
  active", which is the non-default. Three shapes for Phase 3 to weigh — refuse
  an equation reference in a `plain` document, with an error naming the key the
  author would have to set; number equations always and let a look hide the
  number typographically, which contradicts `mpdf-004` Phase 3's shipped default;
  or scope Phase 3's labels to the three `figure` kinds and leave equations to a
  later phase. **Not Phase 2's problem** — Phase 2 ships no reference and touches
  no look.

  **CLOSED 2026-08-18, on drafting Phase 4, in both its halves.**

  **The compile prerequisite: a reference to an equation is refused in `core`
  when the document did not set `equations: numbered`, and the error names the
  key.** That is the first of the three shapes above, taken after the second and
  third were measured out — and it is the one `mpdf-004` had already very nearly
  decided. That key exists for exactly this consumer: `mpdf-004` Phase 3 shipped
  it so that "a document that refers to its own formulas can number them", which
  the README states in those words. Requiring it is that sentence read back
  rather than a new tax.

  **What the shape costs is stated rather than waved past**: an author who wants
  to point at one equation numbers all of them. That is a real cost and it is
  bounded — the alternative was to number all of them *anyway*, which is what the
  second shape does to every document rather than to the ones that ask.

  **The seam-preserving alternative was built and measured before it was
  rejected, and it fails on a property of Typst rather than on taste.** The
  attractive shape was OQ-2's resolution applied one construct further along:
  the emitter writes only the label, and each look numbers a named equation with
  a `show math.equation` rule of its own, so nothing crosses the seam and no
  frontmatter key is consulted. Measured 2026-08-18 against the pinned 0.15.1, in
  four steps, because each one narrows the next:

  - `it.label` inside a `show math.equation` rule **fails the compile** with
    `equation does not have field "label"`.
  - `it.at("label", default: none)` **works**, and reads `<eq:a>`, `none`,
    `<eq:b>` over three equations. So a look *can* tell a named equation from an
    unnamed one.
  - A rule that re-emits the named one as
    `math.equation(block: true, numbering: "(1)", it.body)` **numbers it on the
    page**, and counts only the named ones.
  - **And the reference still fails**, with `cannot reference equation without
    numbering`. A `show` rule changes what is *drawn*; `ref` resolves against the
    element the label was attached to, whose own `numbering` is still `none`.

  **That last line is the whole finding**, and it disposes of every shape in
  which a look rescues a reference. The only mechanisms left that make `ref`
  work are the frontmatter key, which exists, and an element constructed with a
  `numbering` argument — which means either a format string in the emitter, which
  §2's seam refuses, or a sixth thing crossing the look contract, which OQ-3 has
  held shut for three phases. A look export was measured working
  (`#let equation(body) = math.equation(block: true, numbering: "(1)", body)`,
  under which the page numbers and the reference reads *Equation 1*) and is not
  taken: it buys one convenience at the price of a contract every third look
  would have to meet.

  **The typographic half, which is what this question originally asked, is
  resolved by the seam rather than by a rule.** Re-measured 2026-08-18 with the
  function form: under `equations: numbered` a labelled `$ x = 1 $` needs no
  other change at all — the page reads `(1)`, `(2)`, `(3)` and the references
  read *Equation 1* and *Equation 3*. **The disagreement is real, visible on one
  page, and it is each look's own call**, exactly as a caption's supplement and
  separator are: the page format is `math.equation`'s `numbering` and the prose
  supplement is `ref`'s, both look-side, and both bundled looks currently take
  Typst's defaults for the second. A look that wants them to agree sets `ref`'s
  `supplement`. Nothing here is `core`'s, so nothing here blocks a phase.

- **OQ-5** — ~~is "referencing" a framework with two kinds, or two subjects?~~
  **RESOLVED (2026-08-15), at convergence rather than in a round: two subjects.
  Nothing is reserved, `related` is the whole edge, and this file is not
  renamed.** Recorded as an author's call taken outside the rounds, because it
  gated `status: accepted` and no round had been asked to decide it.

  **§2's own argument for excluding citations is the evidence.** A framework
  under §2 reserves *named kinds sharing a mechanism*; these share none. The
  direction is opposite — inward at content this compile already holds, outward
  at a record the document does not contain. The channel is different, and it is
  the concrete part: a bibliography needs a new asset kind across
  `core/src/lib.rs:Asset`, `core/src/lib.rs:image_paths` and `mpdf-003`'s watch
  loop, where everything here touches `core` alone. And the observable differs —
  typography of existing content against a section the markdown never names. Two
  subjects that share a spelling convention are not one framework with two kinds;
  **a shared convention is honoured by OQ-8 choosing a spelling a citation spec
  could extend, which costs nothing and reserves nothing.**

  So a citation spec, if written, carries `related` rather than
  `extends: mpdf-005`. That is the same reading `mpdf-004` §1.1 worked against
  `mpdf-001` §1.1 and this spec's §1.1 worked against `mpdf-002` §1.1 — a
  non-goals list is not a §2 framework — now applied to this spec's own
  non-goal so it does not claim more standing than it argued for.

- **OQ-6** — ~~does a `figure` wrapper move a shipped golden file, and how
  many?~~ **RESOLVED (2026-08-15), in round 1: none, for Phase 1 — and the
  draft's guess was wrong twice over.** It called this "the second-largest golden
  movement the project would have taken"; round 1 counted, and exactly **one**
  golden carries a standalone `#image(` (`tests/golden/images.typ`) and **one** a
  `#table(` (`tests/golden/table.typ`), with `tests/golden/strikethrough.typ`
  holding only an inline `box(image(` that Phase 1 leaves alone. So the
  unconditional wrap would have moved **one** file, the smallest movement in the
  record rather than the second largest.

  **And §2's answer to B-3 takes it to zero**: no fixture carries a caption line,
  so nothing is wrapped and no shipped golden changes at all. Phase 1 can
  therefore assert "no shipped golden file changed", as `mpdf-004` Phases 1 and 2
  both did. Recorded as a measurement rather than a claim, because the number
  moves the moment a fixture gains a caption.

- **OQ-7** — ~~what does a caption or a name inside a footnote definition do?~~
  **RESOLVED (2026-08-17), by three measurements: a caption inside a definition
  already works, a name declared inside one is visible to a reference anywhere in
  the document, and a figure inside one takes its number at the *reference* site
  rather than the definition's. Nothing is refused — the hazard is not Typst's,
  it is that `core` would not see the name.**

  Measured against the shipped Phase 2 binary and the pinned 0.15.1:

  - **The emitter, already.** A definition whose next block is a standalone image
    with a `: ` line beneath it emits
    `#footnote[A note.\n\n#figure(image(…), caption: […])]<fn-1>`. Phase 1's
    splice runs inside `collect_definitions` because that walk is the same
    `core/src/emit.rs:step`, so a caption in a definition needed nothing and got
    nothing.
  - **Typst.** A `<fig:note>` written inside `#footnote[…]` resolves to a
    `@fig:note` in the body: it compiles, and it reads "Figure 2".
  - **The number.** With one figure before the note, one inside it and one after,
    the page reads Figure 1, Figure 2 — the one in the note, set at the foot of
    the column — and Figure 3. **The counter follows the reference site**, which
    is where the emitter splices the content and where the reader meets it, so
    document order is the order a reader sees.

  **So the answer is an implementation constraint, not a refusal.**
  `core/src/emit.rs:emit` skips a definition's region, so a name declared inside
  one is met only by the walk that is thrown away. A collection that ran on the
  document walk alone would find no such name and would refuse a reference Typst
  resolves perfectly well — a false error over valid input, which is worse than
  the labelless message it was built to replace. The names travel with the body
  the way `core/src/emit.rs:Definitions` already carries its images and its math
  flag, and Phase 3's gate has a case for it.

  The original question, kept as the record.
  **The draft's grounding for it was wrong and round 1 corrected it**, which
  matters because the wrong version names the wrong hazard.
  `core/src/emit.rs:collect_definitions` walks a footnote body **once** and keeps
  the translated body; the document walk then *skips* that region. What is
  discarded is the headings vector, which is why `core/src/lib.rs:anchors_from`
  withdraws every anchor when the counts disagree. So the real question is
  whether a name declared inside a spliced body is visible to a reference outside
  it, and whether a figure inside one takes a number in document order.
  Answerable from code during review. Blocks Phase 3.

- **OQ-8** — ~~how is a reference spelled?~~ **RESOLVED (2026-08-17):
  `[](#name)` — a link with *no text* whose destination is `#` followed by a name
  the document declares. It becomes `#ref(<name>)`. A link that has text is
  untouched, whatever its destination.** §6.1 step 1 is worked below and
  `supersedes` stays `null`.

  **CORRECTED 2026-08-17, by Phase 3's round 1: the Typst side is `#ref(<name>)`
  and not `@name`.** The resolution originally wrote the marker form. Measured on
  the round's finding: `[](#fig:one)s` — an ordinary plural — emits `@fig:ones`,
  which `core`'s own check passes and Typst then fails on a label the author never
  typed, and `@fig:` drops its trailing colon where `#ref(<fig:>)` does not. The
  markdown spelling this question answers is unchanged; what changed is what the
  emitter writes for it, on `mpdf-001`'s own argument for the function forms.

  **Step 1 — does it remove or contradict shipped work? No, and the empty text is
  the whole reason.** Measured 2026-08-17: `[](#fig:one)` emits today
  `#link("#fig:one")[]` — a link with no content, which compiles and **puts
  nothing on the page**. That is the shape this claims, and a shape whose shipped
  behaviour is content reaching no page is the silent drop `mpdf-001` §2 exists to
  refuse, not a behaviour a document can be relying on. Every *visible* link is
  untouched: `[some words](#fig:one)` still emits
  `#link("#fig:one")[some words]`, and `tests/golden/links.typ`'s hostile URL
  keeps its `#frag` for two independent reasons — its text is non-empty and its
  destination is absolute. Censused the same day across `tests/fixtures/`,
  `samples/` and the README: **no link in the corpus has empty text, and none has
  a `#` destination at all**; the two `[](` hits are `![](dot.png)`, an image with
  empty alt that the image arm serves.

  **The draft's own suggested scoping is rejected, and this is the part worth
  recording.** Scoping by *declaredness* — a `#` destination is a reference only
  where the document declares that name — fails twice. It returns `[](#typo)` to
  being an invisible link, which is the drop again, and it makes
  `[Introduction](#introduction)`, the ordinary markdown anchor idiom, change
  meaning in a document that happens to declare a name. Scoping by the empty text
  changes only the degenerate shape and leaves every anchor idiom exactly as it is.

  **A spelling of its own is rejected on the escape rule.** A bare `@name` in
  prose would need a scan inside `core/src/emit.rs:escape_into`'s territory —
  `@` is in `SPECIAL` and every one in body text is escaped today — and it would
  collide with every handle and address an author writes as prose. `[](…)` needs
  no scan at all: pulldown-cmark already resolves it into one `Tag::Link` with the
  destination in hand, which is the same argument `mpdf-001` used for links.

  **And it pays the debt §2 named.** A citation spec, if one is ever written,
  extends this carrier — `[](@key)`, `[](#cite:key)` — rather than inventing a
  second way to point at something.

  **Deliberately not in it: the author's own words over a reference.**
  `#link(<name>)[the pipeline diagram]` was measured working on the same day and
  would be one arm, and §5's scope discipline refuses it until a consumer asks.
  The seam this spec rests on is that the author supplies the caption's words and
  the look supplies the supplement and the number, and §1's promise is exactly
  "As [](#fig:pipeline) shows" reading "As Figure 1 shows".

- **OQ-9 — should a look ever suppress a kind's numbering, given what it costs?**
  Raised by Phase 2's round 1, which found the question live in the gate with
  nothing carrying it — §4's own failure mode, an unresolved question with no
  phase attached. OQ-2 resolved that suppression *belongs* to a look, and that
  stands. What was not known then is the price, measured 2026-08-17 against the
  pinned 0.15.1: **a figure with `numbering: none` cannot be referenced at all**,
  and Typst fails the compile with `cannot reference figure without numbering`.
  So a look that suppresses a kind breaks every Phase 3 cross-reference to that
  kind, in documents whose authors chose neither.

  That is not a reason it can never happen — it is a reason it is a decision with
  a consequence rather than a styling preference. The real want behind it is
  narrow and legitimate: a press release with one photograph does not want
  *"Figure 1"* under it, and it has nothing to cross-reference either. Three
  shapes if it is ever taken up: suppress per kind in one look and accept that
  references to that kind are a compile error there; keep numbering and let the
  look hide the supplement and number typographically, which keeps `ref` working
  and is the only one of the three that costs nothing; or a frontmatter key,
  which OQ-2 refused and which this does not reopen. **The middle one is the
  draft's default if the question is ever asked.** Design call, and one with no
  consumer yet. Blocks nothing — Phase 2 suppresses nothing and Phase 3 needs no
  answer to work.

- **OQ-10** — ~~how is an equation named, given that it has no caption line to
  carry one?~~ **RESOLVED (2026-08-18), on drafting Phase 4: the name rides the
  closing `$$`.**

  ```markdown
  $$
  a^2 + b^2 = c^2
  $$ {#eq:one}
  ```

  becomes `$ a^2 + b^2 = c^2 $ <eq:one>`, and the reference is Phase 3's
  `[](#eq:one)` unchanged.

  **The carrier was chosen by measurement rather than by taste, and the
  measurement is that it needs no mechanism at all.** Taken 2026-08-18 against
  the pinned 0.15.1 and the shipped Phase 3 binary: `$$…$$ {#eq:one}` reaches the
  walk as an `Event::DisplayMath` followed by an `Event::Text` of `" {#eq:one}"`,
  **in the same paragraph and as the very next event**. So the label is appended
  where the equation was just written — no recorded point, no truncate, no splice.
  That is strictly less machinery than Phase 1 needed for a caption, and the
  reason is structural: a caption is a *later paragraph* and a name on a fence is
  the *next event*.

  **WIDENED 2026-09-01, on drafting Phase 12: the carrier stands and the position
  does not.** `$$…$$ {#eq:one}` still names, byte for byte. What that phase adds is
  that the group may also stand a line or a paragraph below, bounded by newlines,
  because the caption this rule was measured against has always allowed exactly
  that and the asymmetry was a rule no author could hold. **Two sentences here are
  now false and are corrected rather than deleted**, since this is the reasoning a
  later reader will repeat: Phase 4 as shipped *did* record a point — `Equation`,
  with a frame depth and an offset — so "no recorded point" was already overtaken
  by the phase this question resolved into; and "no splice" goes with it, the label
  now being inserted at that record's own end rather than appended at the buffer's.
  The measurement above is untouched and still the reason the carrier is the fence.

  **The name-only `: ` line is rejected, and Phase 3 is what rejects it.** That
  shape was the draft's first candidate, and shipping Phase 3 made it expensive
  rather than merely inelegant: `: {#eq:one}` is a marker carrying a name and no
  words, which Phase 3 refuses as a caption with no text — a refusal with a test
  behind it. Carving an exception out of it for one construct would make the same
  three characters an error after an image and a declaration after an equation,
  with nothing on the page to tell an author which they had written. It would
  also reverse what Phase 3's gate (7) pinned four commits ago.

  **The `figure` wrapper stays disqualified**, on OQ-4's own measurement: it
  double-numbers under `equations: numbered` and mis-supplements the reference
  under both settings.

  Two narrowings the sketch cannot show, both of them Phase 4's scope to state.
  **The group must be the whole of the text run**, so `$$…$$ {#eq:one} and more`
  is the prose it is today — the same discipline that keeps `: ` a marker in one
  position rather than a ban. And **an inline `$…$` takes no name**, because
  Typst numbers the block form alone and a name on a thing that cannot number is
  a name that cannot be pointed at.

- **OQ-11 — should the two adjacency shapes `#ref(<name>)` still has be closed,
  and how?** Raised by Phase 3's round 2, which measured the function form rather
  than assuming it had none. `[](#fig:one)(a)` emits `#ref(<fig:one>)(a)`, which
  Typst parses as a chained call, and `[](#fig:one).Then` as a field access; both
  fail the compile with a message naming no line. **Both reasons this is a residue rather than a
  regression are measured, and neither is that one form fails louder than the
  other** — the marker's plural failed at the compile too. They are that one
  space defuses both, and that both are strictly narrower than `@name`'s, which
  swallowed any adjacent alphanumeric: `escape_into` already escapes `-`, `_` and
  `[`, and neither `(` nor `.` follows a reference in ordinary prose, since a full
  stop takes a space after it. What is left needs an adjacency prose does not
  produce. Two shapes if it is ever taken up: a terminator written
  after the call, which would have to be measured not to change the spacing on the
  page; or a refusal in `core` when the character after the link is `(` or a `.`
  followed by a letter, which names the author's line and costs the page nothing.
  Design call, and one with no consumer. **Blocks nothing** — Phase 3 pins the
  ordinary shape in gate (1a) and names these two here.

- **OQ-12 — do members take subcaptions, and where do `1a` and `1b` come from?**
  Raised by Phase 5's drafting, and priced before it was asked. §2's measurement:
  a `figure` inside a `figure` shares the outer counter, so the group reads
  *Figure 1* while its members read *Figure 2* and *Figure 3* — nonsense on the
  page — and Typst offers no sub-numbering of its own. The ecosystem's answer is
  the `subpar` package, which `core/src/lib.rs:TypstWorld` cannot reach by
  design. So this is a sub-counter and a `(a)`/`(b)` format built in **both**
  bundled looks, plus a reference that resolves to `1a`, which is a feature
  rather than the wrapper Phase 5 is. Design call. **Blocks nothing** — Phase 5
  ships one caption over the group and refuses a second `: ` line inside one,
  which is what leaves this open rather than foreclosed.

- **OQ-13** — ~~who owns the space between two members?~~ **RESOLVED
  (2026-08-18), in Phase 5's round 1 and by measurement: the look owns it, with a
  `show` rule and no argument crossing the seam — so both look files change, and
  the contract still does not.** The round measured both halves against the
  pinned 0.15.1: Typst's default grid gutter is **0**, so two images, two tables
  and two `raw` blocks all *touch*; and a look-side
  `show figure: set grid(gutter: …)` separates them, reaching a Typst element the
  way both looks already reach `raw` and `table.cell`.

  **So the contract stays at five for the fifth phase running** — OQ-3's answer
  applied one construct further along, exactly as OQ-2's was — **but "neither
  look changes" does not survive, and Phase 5's scope and gate are corrected
  rather than left conditional.** A phase whose scope and exit gate both hedge on
  an open question is not self-contained, which is what round 1 called blocking:
  the gate reads two images by eye, and it cannot be adjudicated while the
  spacing between them is undecided.

  Each look picks its own value, as each already picks its own caption separator
  — that is the seam, not a defect, and the two may disagree.

- **OQ-14 — should an uncaptioned group be a refusal or a bare `grid`?** Phase 5
  refuses it, on §2's rule that the caption is what makes a figure: an
  uncaptioned `#figure` prints no number and still consumes the counter. But a
  group differs from a bare image in the way that rule turns on — the author
  wrote `:::` and asked for *something*, where a bare image asks for nothing — so
  the alternative is a `grid` with no `figure` around it, which is side-by-side
  layout without numbering and is a real want. Not taken, because §5 refuses the
  pre-abstraction until a consumer asks, and because a refusal can become a
  layout later while a shipped layout cannot become a refusal. Design call.
  Blocks nothing.

- **OQ-15 — may a group nest, and may its members be arranged?** Phase 5 refuses
  a `:::` inside a `:::`, and writes `columns: N` over one row. Nested groups,
  unequal column widths, and a member that spans two columns are all layout, and
  layout is a subject this spec does not own — §1.2 keeps numbering schemes out
  on the same ground. **If this is taken up it is a spec of its own rather than a
  phase here**, and OQ-5's test is the one to work: a shared carrier is not a
  shared subject. Design call. Blocks nothing.
- **OQ-16 — does a numbered equation take the section too, and do the other two schemes
  ever land?** *(design call)* Phase 7 settles the key — `figures`, taking `flat` and
  `sectioned` — and leaves two things it forces. **The equation**: a `$$…$$` under
  `equations: numbered` keeps `(1)` and takes no section prefix, because Typst numbers it
  through `math.equation` while Phase 7's rules reach `figure`. That is defensible — an
  equation is not a figure and this spec numbered them separately from Phase 4 — and it is
  also the first place the two keys visibly disagree, which a reader will notice before a
  maintainer does. **The other two schemes**: a per-chapter restart without a prefix is the
  same mechanism minus an argument, so it does not discriminate until something costs
  different (`mpdf-007` OQ-4's shape); `A.1` appendices need an appendix, which this
  dialect does not carry and markdown has no syntax for, so that one is a larger subject
  and probably not this spec's. **Blocks nothing** — Phase 7 ships one scheme under one
  settled key.

- **OQ-17 — does a heading ever opt *out*, and what else might want a depth?**
  *(design call)* Phase 8 settles the key — `headings`, taking `plain` and `1`–`6` — and
  leaves three things it forces. **The opt-out**: Pandoc's `unnumbered` class exempts one
  heading, the appendix or the preface that should carry no number while its neighbours do,
  and this dialect has no syntax for one. `ENABLE_HEADING_ATTRIBUTES` is not among the six
  extensions `core/src/emit.rs:parser` enables, and `core/src/emit.rs` matches
  `Tag::Heading { level, .. }` and discards the id and the classes — so adopting it widens
  the dialect from its stated twenty-four things rather than adding a value to a key. That
  makes it a later phase and not a value this one could have taken. **`A.1` appendices**
  stay exactly where OQ-16 left them: an appendix is a document-structure concept this
  dialect does not carry and markdown has no syntax for, so it needs something invented
  before it needs a number, and the opt-out above is the smaller half of the same want.
  **The showcase** is the third thing it forces and the one with a date on it:
  `samples/showcase/` is "one document that uses every construct in the dialect" and will
  carry **eight of the nine** keys the day Phase 8 lands. The gap is **four claims and
  not the two the close-out rewords**: `samples/showcase/showcase.md` itself carries the
  heading "## The frontmatter, all eight keys" and the sentence "carries every key there
  is, and all eight are optional", and that is the document a reader is pointed at rather
  than a README about it. It stays as it is because adding the ninth key shifts
  its ten-line frontmatter and moves the heading lines
  `app/src/preview.rs:the_anchors_are_the_headings_of_whichever_file_the_pane_holds` pins
  at `[12, 27, 54]`. Restoring it is a line-literal edit in a file this spec does not
  touch, so it travels with whatever next edits that test rather than with this phase.
  **Blocks nothing** — Phase 8 ships one depth under one settled key.

  **The showcase third closed 2026-08-31, the same day and not with a later edit to that
  test.** It was taken as a follow-up rather than folded into the phase, so gate (6) held
  over the phase's own diff and the test moved in a commit that says so. The showcase sets
  `headings: 2`, the master's three headings move to `[13, 28, 60]`, and
  `app/src/preview.rs`'s pin and its doc comment move with them. **A fifth stale claim
  turned up that this entry had not counted**, and it is the one that misinformed rather
  than miscounted: `samples/showcase/sections/text.md` told the reader "Neither bundled
  look numbers them, and under `figures: sectioned` they still do not — the number goes on
  the figure, not on the heading." That is the document that teaches the dialect denying a
  key the dialect now has. The depth is `2` rather than `6` because that section already
  sets all six levels, so the cap is *shown* there — the four below the depth carry no
  number and the `##` after them still counts on, which is the half of the key a boolean
  could not have expressed. **The opt-out and `A.1` appendices are untouched and stay
  open.**

- **OQ-18 — should a mixed group place its listing, and does the inset ever stop being the
  look's?** *(design call)* Phase 9 settles the two rules and the value, and leaves two things
  it forces. **The mixed group**: a group whose first member is an image reads *Figure* and
  stays centred, so its listing member is centred and, under Phase 9, 2em further in —
  measured at column 27 against 25 before. Phase 6 measured the asymmetry and recorded it;
  Phase 9 inherits it unchanged and makes it one notch more visible. Fixing it means placing a
  group by what it *contains* rather than by its first member, which is a kind question this
  spec has never had to answer and which no phase has wanted — and a group mixing code with a
  diagram is a shape nothing in the corpus contains. **The value**: 2em is the look's, on
  OQ-2's ground, and both bundled looks agree. A third look wanting 1em is the look choosing,
  which costs nothing; an *author* wanting it is OQ-2 reopened, and that should be reopened
  deliberately rather than by adding a key to settle one document. **Blocks nothing** — Phase
  9 ships two rules under one value.

- **OQ-19 — may an abstract hold anything but paragraphs?** *(design call)* Phase 10 refuses
  every block inside `::: abstract` that is not a paragraph, on §2's escape-and-reject ground
  and because a small refusal set is what a first phase can gate. The refusal is the part that
  might be wrong rather than the permission: a structured abstract — *Background.* *Methods.*
  *Results.* — is written with bold run-in text inside a paragraph and already works, but an
  abstract carrying a **list**, a **display equation** or a **citation** is a real document in
  some venues, and each is a construct the dialect already emits. Nothing in Phase 10 turns on
  the answer, because widening a refusal never moves a document that already compiles. The
  three are not equivalent and a later phase should not treat them as one: a list needs
  nothing, an equation drags `equations: numbered` into a block that is not a section, and a
  citation reaches `check_citations` from a position no reference list is guaranteed to
  follow.

  **CORRECTED 2026-08-31 by round 1, which found this question's own risk argument
  inverted.** Of the three, **only the list is a block**. A display equation arrives as
  `Event::DisplayMath` and a citation as inline text, both *inside* a paragraph, so Phase 10's
  refusal — a block that is not a paragraph — **already permits both**. They are not deferred
  and refused; they are shipped and allowed, and a numbered equation inside an abstract
  consumes `math.equation`'s counter from inside a float with nothing gating it. That is a
  live question about Phase 10 rather than a later one, and it is answered there rather than
  here: the phase now refuses a display equation and a citation inside an abstract by name,
  which is what makes this question about *widening* again. **What is left open is the list,
  and it blocks nothing** — widening a refusal never moves a document that already compiles.

- **OQ-20 — ~~is `abstract` the first of a family, and where does that become a real
  question?~~ RESOLVED (2026-09-01), on drafting Phase 11 and at exactly the word this
  question named: yes, it is a family of *front-matter blocks*, and the answer is that the
  mechanism generalises while the namespace does not.** Phase 11 reserves `keywords`, so
  `core/src/emit.rs:RESERVED` becomes a two-entry table of word to construct and Phase 10's
  first-block test becomes a front-matter-position test that both constructs read and a third
  would read too. **What is deliberately not built is an open namespace**: every reserved word
  still buys its own look export, its own refusals and its own gate rows, so a third word is a
  phase and not a configuration. Two members are enough to see the shape and not enough to
  justify designing for a third. §2 records the design and OQ-22 carries the part of the
  family this shape genuinely cannot express.

  **The question was right about where it would become real, and wrong about nothing**, which
  is recorded because the corpus's open questions are more often overtaken than answered on
  their own terms. The original text follows.

  **~~is `abstract` the first of a family, and where does that become a real question?~~**
  *(design call)* `::: keywords` and `::: acknowledgements` are the same mechanism with a
  different word and a different look rule, and a reader of Phase 10 will see the framework
  before the phase does. It is deliberately not designed here, on §5's scope discipline and on
  §1.2's own refusal of the pre-abstraction: **a reserved namespace with one member is a
  guess about the second.** What Phase 10 does instead is make the cost of being wrong
  small — it reserves exactly one word, and `core/src/emit.rs:group_marker` gains a lookup
  against a one-element set rather than a branch, so a second word is a second entry rather
  than a second mechanism. **The question becomes real at the second word, not the first**,
  which is the shape `mpdf-001`'s OQ-14 took for its warning channel and for the same reason:
  the first construct is the cheapest place to notice that a framework might be wanted, and
  the worst place to design one. **Blocks nothing.**

- **OQ-21 — may a keyword carry inline markup?** *(design call)* Phase 11 refuses everything
  but text and soft breaks inside `::: keywords`, and §2 records why the split on `;` is only
  safe under that rule: with markup permitted, a `;` could stand inside `#raw("a;b")` from
  inline code, inside a link's URL or inside a `$…$` span, and the split would break a term at
  a separator the author never wrote. **What the refusal does *not* rest on any more is the
  crossing**, and round 1 is why: the terms cross as an array of *content* built over the
  region the walk already escaped, so a term carrying emphasis is already `#emph[…]` by the
  time the closer sees it and needs nothing done to it. **So the way in is narrower than a
  draft of this question thought** — not a new mechanism, but a split that respects nesting:
  breaking on `;` only at the top level of the run, which is where an inline construct's own
  events are already nested inside it. A species name in italics and a formula in a chemistry
  keyword are both real. **Blocks nothing**: widening a refusal never moves a document that
  already compiles.

  **The hard break is the one member of the refused set that may want to stay refused**, and it
  is separated here because the reasons differ. Phase 10 *permits* one inside an abstract, and
  `core/src/emit.rs:step` writes it as a `\` and a newline — which inside a term is a line
  break in the middle of an index term, a thing no venue asks for. Emphasis is a widening
  someone will want; this is likelier a permanent refusal, and a later phase should not sweep
  the two together.

- **OQ-22 — does the front-matter framework admit a block that belongs at the *end*?** *(design
  call)* OQ-20's own examples were `::: keywords` and `::: acknowledgements`, and only the
  first is front matter. Acknowledgements sit after the body and before the reference list, so
  the position rule Phase 11 generalises — "everything above it is front matter" — cannot
  express them at all, and neither can a float placed at the top of a page. What they want is
  the shape `core/src/emit.rs:check_citations` already has for the bibliography: a block the
  emitter writes *after* the walk, at a position the look decides. **So the third word is not
  the second word again**, and the family this spec now has is narrower than OQ-20's list
  implied — which is the argument for having refused to design the namespace on one member,
  and would have been the argument for refusing on two. **Blocks nothing**, and it is the
  question a third word has to answer before it is drafted rather than after.

- **OQ-23 — may a *figure's* name stand on a line of its own, the way an equation's now
  may?** *(design call)* Phase 12 widens the equation's position and leaves the figure's
  where Phase 3 put it: a figure's name rides the end of its caption line, or of any line in
  that caption's paragraph, and nowhere else. So `: A caption.` followed by a blank line and
  `{#fig:one}` is not a name — and under Phase 12 it stops being prose and becomes the new
  refusal, which is an improvement and not an answer. The asymmetry is now the reverse of the
  one Phase 12 removed, and it is smaller: a caption is a paragraph and its name may stand on
  any line of it, so the shape an author reaches for already works. **Blocks nothing** —
  widening a refusal never moves a document that compiles, and the refusal is what makes the
  question visible rather than silent.

- **OQ-24 — should a `: ` line standing after a display equation be named rather than
  printed?** *(design call)* `$$x = 1$$` followed by a blank line and `: A caption.` reaches
  the page as the literal prose `: A caption.` today, and Phase 12 does not change it — though
  **the reason moves and round 1 caught that it does**: before the widening the record was dead
  by then, and after it the record is *live* and the run stays prose only because
  `core/src/emit.rs:equation_name` finds no group in `: A caption.` at all. The marker itself
  still attaches over a group or a live `Figure` record and a display equation is neither. That is the same silent
  drop Phase 12 refuses one shape along, and it is left open rather than swept in because the
  answer is not obviously "refuse it": §2 decided that a caption is what *makes* a figure,
  and an equation is not a figure, so a caption line there might reasonably become a
  captioned equation instead. **Blocks nothing**, and it wants deciding before a third
  construct learns the marker.

## 4. Implementation phases

Strictly sequential; each is one plan-mode pass. All three produce the
observable. **The order follows §2's measurement** — a caption and a number
arrive together for these constructs, so they are not split into separate phases
the way a reader coming from `mpdf-004` Phase 3 would expect.

**A fourth was appended 2026-08-17**, on drafting Phase 3 and per §6.1 step 2:
the equation left Phase 3 for one of its own, because it needs a naming syntax
the caption line cannot carry and a numbering answer the shipped default fails.
All four produce the observable, and the sentence above still describes the
three that carry a caption.

**A fifth was appended 2026-08-18**, on §2's reopened fenced-div decision and
per §6.1 step 2. It is the first here whose observable is a *shape* rather than a
treatment: the four above changed how existing content was typeset, and this one
puts an arrangement on the page that no markdown in the dialect could ask for.

**A sixth was appended 2026-08-18**, after Phase 5 shipped, on §2's alignment
decision and per §6.1 step 2. It is the first here that changes **no markdown at
all**: the five above each widened what a document could say, and this one leaves
the dialect exactly where it stood and moves a look. It is also the first to
reverse something a shipped gate read and accepted, which its own step-1 argument
and Phase 2's dated note between them account for.

**A seventh was appended 2026-08-23**, after this spec had read `done` for five days
and on §2's scheme decision, per §6.1 step 2. It is the first here to reopen a **§1.2
non-goal** rather than to extend a decision — that section refused every numbering scheme
beyond one counter per kind, and named "a later phase or a later spec" as the way back in
the same sentence. It is also the first to move the **look contract**, which has stood at
five parameters since Phase 1.

**An eighth was appended 2026-08-31**, after Phase 7 shipped and on §2's depth decision,
per §6.1 step 2. It is the first here to put a number on a **heading**: the seven above
number figures, tables and listings, every one of them something the emitter wraps in
`figure`, and this one changes an element the emitter has only ever written as `=` markup
and never wrapped. **The equation is not in that list on purpose** — the emitter writes a
display span as `$ … $` and wraps none, which is why OQ-16 records that `equations` and
`figures` do not meet on the page. It is the second to move the **look contract**, which Phase 7 took from
five to six and this takes to seven, and the first whose key takes a **depth** rather than
one of two names.

**A ninth was appended 2026-08-31**, after Phase 8 shipped and on §2's inset decision, per
§6.1 step 2. It is the **second here to change no markdown at all** and the second to move
only a look — Phase 6 was the first, and this one moves the very edge Phase 6 chose.
**It is also the first in this spec whose want is legibility rather than a defect**, which
§2 states plainly rather than dressing up: Phase 6 took a wrong page and made it right, and
this takes a right page and makes it easier to read. That is a weaker warrant than any phase
before it has run on, and round 0 is the place to test it.

**A tenth and an eleventh were appended 2026-08-31 and 2026-09-01**, both on §2's `:::`
decisions and per §6.1 step 2. **Neither is about a caption or a reference**, which is the
tension both state rather than bury: this spec is named *captions-and-references* and it owns
the `:::` delimiter, so an amendment to that delimiter's own dispatch is a phase here while a
feature merely *carried on* it is OQ-15's case and takes its own spec. The tenth's note went
unwritten when it was appended; it is named here rather than back-dated, since this section is
a record of when each phase joined and not a place to reconstruct one. The eleventh is the
first here to **answer an open question at the moment that question said it would become
real** — OQ-20 named the second reserved word as the place, and this is it.

### Phase 1 — a captioned figure
*Produces the observable: yes — a PDF with a captioned, numbered figure under an
image, which is what a document that shows something needs in order to talk
about it.*

- **Scope:** One construct only — the standalone image — so that §2's caption
  syntax is tested by a real consumer before three more constructs are committed
  to it.

  In `core/src/emit.rs`, a paragraph opening `: ` immediately after a standalone
  image becomes that image's caption, and the pair is rewritten
  `#figure(image(…), caption: [ … ])`. **The attachment is a splice at a point
  recorded when `core/src/emit.rs:write_image` wrote the standalone call**, per
  §2 — not a longer hold on `Walk.pending`, which rounds 2 to 4 measured breaking
  three separate constructs.

  **Nothing about the existing flush changes**: `Walk.pending` is settled one
  event late exactly as today, `core/src/emit.rs:step`'s standalone test is
  untouched, `core/src/emit.rs:Walk::finish` is untouched, and `Walk.para` is
  never read at a moment its offset has moved. The record is verified where it is
  spent — same frame depth, same recorded call, only separators after it — rather
  than invalidated from the emitter's other arms.

  **An image with no caption line is written exactly as it is today**, per §2's
  uncaptioned decision. The inline form is untouched. Nothing else in the dialect
  gains a caption in this phase: a `: ` line after a table, a fenced block or a
  display span is ordinary prose until Phases 2 and 3, and a `: ` line after
  anything else is ordinary prose permanently.

  The caption's content is walked as inline markdown into a buffer of its own on
  the `bufs` stack. **`{#name}` is not implemented here**; a caption line ending
  in one is refused as this phase refuses any caption it cannot yet write, naming
  the line — Phase 3 is where it becomes a Typst label, and shipping a name that
  silently did nothing is the drop `mpdf-001` §2 refuses.

  Both bundled looks gain a `show figure` rule and a `show figure.caption` rule.
  No look argument is added, per OQ-3. **Neither `core/src/frontmatter.rs` nor
  `core/src/emit.rs:header` changes**, so the look contract stays at
  `mpdf-004` Phase 3's five.
- **Exit gate:** (1) A new fixture carrying a captioned standalone image matches
  its golden file and compiles to a PDF with the `%PDF` magic bytes. **Its caption
  carries `*emphasis*` and a `` `code` `` span**, and the golden shows them as
  Typst markup rather than escaped text — the case that pins §2's "walked as
  inline markdown" against the cheaper implementation that writes the caption as a
  string literal, which would pass a gate whose caption was plain prose.

  (2) **An uncaptioned standalone image is byte-for-byte unchanged.**
  `tests/golden/images.typ` gains no `figure`, and
  `cli/tests/cli_test.rs:emit_typst_reads_no_image` still passes over its
  uncaptioned `tests/fixtures/figure.md`. **This is the case that holds §2's
  central decision**: an implementer who wraps unconditionally passes (1) and
  fails only here, and round 1 measured what that costs — an uncaptioned `figure`
  consumes the counter, so the next captioned one reads "Figure 2" with no Figure
  1 on the page, and the body is centred where a bare block sits flush left.

  (3) An inline image inside a sentence is unchanged: its golden still shows
  `box(image(`, and it takes no caption from a `: ` paragraph beneath it. **The
  same case pins the blank line**: an image with `: …` on the *very next line* is
  one paragraph joined by a `SoftBreak`, so it stays the inline form and the `: `
  reaches the page as text — the measured behaviour §2 records, asserted so that
  an implementer who "fixes" it by widening the standalone test fails here.

  (3a) **The three shapes that broke the rejected design keep the standalone
  form**, each an uncaptioned image and so each unchanged from today. They are
  named individually because §2 records that each was measured breaking, and
  because a future implementer who reaches back for the deferral fails here
  rather than shipping:

  - **two consecutive standalone image paragraphs** — both bare `#image(…)`,
    which an `awk` sweep confirms no fixture or sample carries today, so no other
    case reaches the shape;
  - **a standalone image as a footnote definition's last block** — the shape
    `core/src/emit.rs:collect_definitions` ends a walk on, and one
    `tests/fixtures/footnotes.md` does not have, since its definition ends with a
    list;
  - **a standalone image as the document's last block** — already covered from
    the other side by gates (2) and (7), since `tests/golden/images.typ` ends
    with one, and included here so the three sit together.

  **These go in the new fixture and its new golden, not into
  `tests/fixtures/footnotes.md` or `tests/fixtures/images.md`** — editing either
  would move a shipped golden and fail gate (7), which is the same reason
  `mpdf-004` Phase 2 wrote a fixture of its own rather than extending `math.md`.

  (4) **Both refusals, each naming its line**: a `: ` line with no text after it,
  and a second `: ` line beneath the first. And the case that stops the rule being
  a ban — **a `: ` paragraph that follows nothing captionable reaches the page as
  ordinary prose**, unchanged and with no error. An implementer who refuses `: `
  everywhere passes the first half and fails the second.

  (5) A caption line ending in `{#name}` is refused with its line, per the scope.

  (6) **Both looks carry the two rules**, asserted over their sources by a test
  of its own walking `core/tests/golden_test.rs:BUNDLED_TEMPLATES`, with two
  needles per look: `show figure` and `figure.caption`. **Not** by extending
  `every_bundled_template_meets_the_call_contract`, which is named for the
  five-argument contract that OQ-3 resolved does *not* widen here — hanging a
  caption assertion off it would leave a test whose name stopped describing it.
  The caption's *position* — above or below — is deliberately not a needle,
  because it is each look's own call, per §2's seam.

  (7) `cargo test --workspace` passes with **no shipped golden file changed** —
  the property OQ-6 measured, which holds only because uncaptioned constructs are
  not wrapped — and `cli/src` and `app/src` untouched, checked as a diff.
  `core/tests/golden_test.rs:the_articles_last_heading_is_not_on_the_first_page`
  passes unchanged, since `samples/article.md`'s images carry no captions.

  (8) **Read by eye, one PDF per look — two documents.** A golden pins emitter
  output and cannot see a caption's type, its position, or the word "Figure",
  all of which live inside the look. `mpdf-001` Phase 9 read two PDFs for exactly
  this reason and `mpdf-004` Phase 3 reached for it again. Each document is read
  for three things: the caption sets beneath the image, it reads "Figure 1", and
  the emphasis in the caption is italic — which is (1)'s claim seen where it is
  visible rather than in the source.

### Phase 2 — tables and listings take the same treatment
*Produces the observable: yes — a PDF whose tables and code blocks carry the same
captions and their own counters.*

- **Scope:** `core/src/emit.rs:step`'s `Event::End(TagEnd::Table)` and
  `Event::End(TagEnd::CodeBlock)` arms take Phase 1's wrapper. **The arms, not
  `core/src/emit.rs:table_call`** — that is a pure formatter returning a string
  and can record neither a buffer offset nor a frame depth, so whether it keeps
  its `#` is an implementer's choice and the record and the splice land in the
  arm either way. No new syntax: if this phase needs any, Phase 1 chose wrongly.

  **No frontmatter key lands here, and that is OQ-2's resolution rather than an
  omission.** This is the phase that first has more than one counter, and it
  switches none of them: the caption is the ask, and each look decides per kind
  with a `show figure.where(kind: …)` rule. So `core/src/frontmatter.rs` is
  untouched, `core/src/emit.rs:header` is untouched, and the look contract stays
  at `mpdf-004` Phase 3's five for the second phase running — the widening OQ-3
  left open for this phase does not happen.

  **Neither look file changes, and both keep all three kinds numbered.** Round 1
  was right that the draft left this unmade while gate (8) demanded it, so it is
  made here rather than delegated: `core/assets/template.typ` and
  `core/assets/press-release.typ` are untouched by this phase, and their
  kind-agnostic `show figure` and `figure.caption` rules cover a table and a
  listing the moment the emitter emits one.

  **Measured 2026-08-17, and the measurement is what decides it rather than
  taste:** a figure whose numbering a look has suppressed **cannot be referenced
  at all** — Typst fails the compile with `cannot reference figure without
  numbering`, confirmed against the pinned 0.15.1 by putting a suppressed,
  labelled figure and a `@ref` to it in a look and isolating the cause to the
  suppression alone. So a look that suppressed a kind would make **every Phase 3
  cross-reference to that kind fail to compile**, in a document whose author
  chose neither the look's suppression nor the failure. OQ-2 is unchanged as a
  mechanism — the look is still where suppression belongs — but exercising it
  costs something that lands two phases away, so nothing is suppressed until
  there is a reason bigger than that cost. A press release that wants an
  unnumbered photograph is a real want and it is now a question with a price,
  which is what OQ-9 carries.

  Two asymmetries follow that Phase 1 did not have to face, and an implementer
  trips on both. `table_call` writes `#table(` **with** the `#` where
  `image_call` omits it, so the inner `#` has to go before the call can sit
  inside a `#figure(…)`. And **the separators are owned differently**: for a
  standalone image the leading `'\n'` comes from the `Event::Start(Tag::Paragraph)`
  arm, so the recorded `start` lands after it on its own, where for these two the
  *same arm* pushes the `'\n'` and then the call — so the record must start after
  that newline, or `core/src/emit.rs:splice_caption`'s truncate eats the block
  separator and glues `#figure(` onto the line above.

  **The code-block arm is one arm.** `core/src/emit.rs:step` handles fenced and
  indented blocks in the same `Event::End(TagEnd::CodeBlock)`, differing only in
  whether a `lang` argument is written, and both reach Typst as `raw(block:
  true, …)`. So both take a caption. §2's list says "a fenced code block", and
  this is that sentence read against the code rather than narrowed: splitting
  them would make a `: ` line a caption after one kind of block and prose after
  another, with nothing on the page to tell an author which they had written.
- **Exit gate:** eight cases, and the shape is Phase 1's because the mechanism
  is Phase 1's. What is new is that there are now three recordable constructs
  where there was one, and three counters where there was one.

  (1) **A new fixture carrying a captioned table and a captioned code block**
  matches its golden and compiles to a PDF with the `%PDF` magic bytes. The
  golden shows `#figure(table(` and `#figure(raw(` — **with no inner `#`**. That
  is the first of the scope's two asymmetries, and the sharper of them to
  diagnose; it fails the *compile* rather than a comparison, since a `#` inside a
  code context is a syntax error, so the case exists to make that failure legible
  rather than to discover it. One of the two captions carries `*emphasis*`, which
  holds Phase 1's "walked as inline markdown" over the constructs it did not
  cover.

  (2) **An uncaptioned table and an uncaptioned code block are byte-for-byte
  unchanged**, which is Phase 1's central decision applied to two more
  constructs: the caption is what makes a figure. Measured 2026-08-17, the blast
  radius is **one golden each** — `tests/golden/table.typ` carries the only
  `#table(` in the corpus and `tests/golden/blocks.typ` the only
  `#raw(block: true`. Neither gains a `figure`.

  (3) **The three kinds number independently.** **The same fixture as (1)**,
  which therefore carries a captioned image as well as the table and the block —
  one document rather than three, because the property is that the counters do
  not share, and only one document can show that. It reads *"Figure 1"*,
  *"Table 1"* and *"Listing 1"* — not 1, 2 and 3. **This is the case the phase
  exists for and the one no golden can see**: the emitter writes no supplement
  and no counter, so the source is identical whether Typst keeps one counter or
  three. It is read by eye, with (8).

  (4) **Phase 1's three refusals hold over both new constructs**, each naming its
  line: a `: ` line with no text, a second `: ` line, and a caption ending
  `{#name}`, after a table and after a code block. They run through the code
  Phase 1 shipped, so this is a regression net rather than new behaviour — and it
  is cheap, which is the argument for having it rather than assuming it.

  (5) **A caption reaches the construct above it and no other.** A table, then a
  code block, then a caption: the caption attaches to the code block and the
  table stays bare. **New in this phase**, because Phase 1 had one recordable
  construct and could not express the case. It pins that the record is the last
  one written rather than the last one of its kind.

  (6) **The look contract does not widen, asserted as a diff.**
  `core/src/frontmatter.rs` and `core/src/emit.rs:header` are untouched and
  `every_bundled_template_meets_the_call_contract` is unchanged at five
  arguments. **This is OQ-2's resolution held as a test rather than as prose** —
  the phase that was drafted to add frontmatter keys adds none, and an
  implementer who reaches for one fails here.

  (7) `cargo test --workspace` passes with **no shipped golden file changed** —
  `tests/golden/captions.typ` included, which is why the new cases go in a
  fixture of their own rather than into Phase 1's — and `cli/src`, `app/src` and
  both look files untouched, checked as a diff.
  `core/tests/golden_test.rs:the_articles_last_heading_is_not_on_the_first_page`
  passes unchanged: `samples/article.md` carries a table, a fenced block **and an
  indented one**, all three captionable after this phase and all three
  uncaptioned, so none is wrapped and its pagination cannot move.
  `samples/press-release.md` carries a table on the same terms — **checked by
  hand rather than by that test**, because no Rust test compiles that sample, so
  naming it here protects nothing on its own.

  (8) **Read by eye, one PDF per look — two documents**: the new fixture in the
  article look, and a scratch copy carrying `template: press-release`, which is
  how Phase 1 read its two. Three things on each, and the second and third are
  new rather than inherited:

  - **the three supplements and the three counters each at 1** — case (3) seen
    where it is visible, and true of *both* documents, since neither look
    suppresses a kind;
  - **the wrapped code block is centred**, where every uncaptioned code block in
    the corpus sits flush left. §2 measured that `figure` centres its body for an
    image and it applies unchanged to a `raw` block, so this is new behaviour
    rather than a regression — gate (2) protects every uncaptioned block — but it
    is the most visible thing this phase does to a page and it would otherwise
    ship unremarked;

    **CORRECTED 2026-08-18, on drafting Phase 6: this read the page correctly and
    accepted the wrong thing, and Phase 6 reverses it.** A captioned listing is
    set flush left in both bundled looks from that phase on, so the sentence above
    is true of the looks Phase 2 shipped and false of the ones that stand. What it
    got right is why it is quoted rather than deleted — it is the only place in
    the spec that noticed the move at all, and noticing it unremarked is what made
    the reversal cheap. Recorded here because a later reader re-deriving this
    would find it false with no way to tell an omission from a regression.
  - **the caption reads under the block it names**, not under the one after it,
    and each block keeps the space around it that an uncaptioned one has. Round 2
    was right that this is *not* the separator asymmetry seen from the page —
    that bug glues `#figure(` to the line above, and `figure` being a block
    element, Typst breaks it out anyway, so its symptom is spacing at most.
    Gate (1)'s golden and gate (5) net both byte-exactly; this read is here
    because a page is where a reader would notice either, not because it is the
    only instrument that can.

### Phase 3 — labels and cross-references
*Produces the observable: yes — a PDF whose "as Figure 1 shows" is still true
after a figure is inserted above it, which is the whole reason to number
anything.*

- **Scope:** **Narrowed 2026-08-17, on drafting: the three `figure` kinds, not
  four.** The draft said "all four kinds, equations included", and OQ-4's
  resolution takes the equation out — naming one needs a syntax that does not
  exist and referencing one fails the compile under the shipped default, which
  are two unresolved decisions, and a phase that holds two is one a round cannot
  converge. Phase 4 carries it.

  **A caption line's trailing `{#name}` becomes a Typst label on the figure that
  caption makes**: `#figure(…, caption: [ … ]) <name>`, written into the markup
  buffer the call already sits in. **`Figure.written` takes the label with it**,
  or Phase 1's second-caption refusal silently stops firing:
  `core/src/emit.rs:Figure::live` compares the recorded region against `written`,
  so a label appended without updating it fails the content check and a following
  `: ` paragraph prints as prose where the dialect names an error. The gate has a
  case, because Phase 2's refusal cases carry no name and would all still pass. Phase 1 refuses that group with "caption with
  a name" and `core/src/emit.rs:splice_caption` is where the refusal lives, so it
  is where the implementation replaces it — the name is already parsed out of
  what the author typed, because the markup escape has turned its `#` into `\#`
  by then.

  **The name is a closed character set with a position rule, checked in `core`**:
  every character an ASCII letter, a digit, `-`, `_`, `:` or `.`; **the first
  character not `:` and not `.`**; non-empty; and not `fn-` followed by digits.
  The set is closed rather than "whatever Typst accepts" because §2 requires the
  error to name what it accepts, and each of the three clauses is a measurement
  rather than a preference:

  - `fig:one`, `fig-two`, `fig_three`, `fig.four` and `fig5` are all labels, and
    all five round-trip. Measured 2026-08-17.
  - **A name opening with `:` or `.` is not a label at all.** Measured the same
    day, and it is the reason the position rule exists: Typst's markup enters a
    label only where the character after `<` continues an identifier, so
    `#figure(…) <:foo>` **typesets the literal text `<:foo>` on the page** and
    raises nothing. That is the silent drop §2 and `mpdf-001` §2 exist to refuse,
    reached through a name the dialect would otherwise have accepted, so `core`
    refuses it with the author's line.
  - **`fn-N` is a namespace the emitter already owns.**
    `core/src/emit.rs:step`'s `Event::FootnoteReference` arm writes `]<fn-1>`,
    and those names are generated rather than declared, so the duplicate check
    below would never see the collision — Typst would, with
    ``label `<fn-1>` occurs multiple times in the document`` and no line. One
    reserved prefix is cheaper than teaching the check about a second namespace.

  **The prefix is otherwise the author's convention and the dialect neither
  requires nor reads it:** the kind comes from the body Typst was handed, so
  `{#pipeline}` on an image is a figure and so is `{#tab:pipeline}` on one.

  **The `{#name}` group leaves the caption**, which is not a substring removal
  of what stands in the buffer: `core/src/emit.rs:escape_into` has turned
  `{#fig-two}` into `{\#fig\-two}` by then, since `#`, `-` and `_` are all in
  `SPECIAL`. The name is read from `Caption.text`, which is the unescaped copy
  Phase 1 keeps for exactly this test, and the *caption* is the buffer content
  with the group's own span dropped and the space before it trimmed.

  > **CORRECTED 2026-12-29.** The paragraph above takes for granted that the buffer ends with
  > the group when `Caption.text` does. That copy holds the text alone, so it is false where
  > markup holds the name, `: **A caption {#fig:a}**`, where markup or a line break is inside it,
  > and where a note, a formula, inline code, an image or a reference follows it. Each made the
  > converter panic. Each is a name error now, at the caption's line: `'{#fig:a}' must be the last
  > thing in its caption, on one line and outside bold, italics and links`. **Decided by the
  > author: the name is not accepted there**, since a name has one place and nothing is guessed.
  > `: **A caption** {#fig:a}` names as it did, and a group in inline code, or before a citation
  > or more words, stays the text it was. `rules/pipeline.md` is what tracks the code.

  **A reference is `[](#name)`, per OQ-8, and becomes `#ref(<name>)` — the
  function form, not Typst's `@name` marker.** That is `mpdf-001`'s own argument
  for `#emph[…]` over `_…_`, applied one construct further along: the markup form
  is boundary-sensitive where the function form is **very nearly not** — OQ-11
  records the two shapes that survive it, both loud and both narrower than the one
  they replace. Measured 2026-08-17, and both halves are why this is the spelling
  rather than a preference:

  - `[](#fig:one)s` — an ordinary plural after a reference — emits `@fig:ones`
    under the marker form, which `core`'s own check passes, since `fig:one` is
    declared, and which Typst then fails on a label the author never typed, with
    no line. Measured with a stand-in name: `@figAs` fails with
    ``label `<figAs>` does not exist in the document``, and the plural above names
    `<fig:ones>` the same way.
  - `@fig:` silently drops its trailing colon and references `fig`, where
    `#ref(<fig:>)` resolves to `fig:`. Every shape that is a label at all was
    measured round-tripping through `#ref(<…>)` and landing on the right figure,
    `fig:`, `fig.` and `fig..one` included.

  **The link arm cannot decide this at `Event::Start(Tag::Link)`**, and the
  reason is the one Phase 1 recorded for the image: the emptiness of a link's
  text is a later event. The Start arm writes `#link(…)[` today, so a reference
  opens a frame on the `bufs` stack the way a table cell already does, and
  `Event::End(TagEnd::Link)` pops it and writes either the reference or the link
  the emitter writes now. **The Start arm's two existing refusals still run
  first and are untouched**, so `[](#name "a title")` is a link with a title, as
  it is today. And **empty means empty**: `[ ](#name)`, with a space, is a link
  with text and stays the `#link(…)[ ]` it is today, because the discriminator has
  to be statable and `is_empty()` is, where "text that renders to nothing" is not.

  **Two whole-document checks, and they run at different times for a reason.** A
  repeated name is refused where the second one stands, because that is
  backward-looking and the walk already knows. A reference to an undeclared name
  is refused **after the walk**, because a reference may precede its declaration
  and no pre-pass is needed to emit correctly — the emitter can always write
  `#ref(<name>)`, since Typst is what resolves it, and `core`'s check exists only
  to name the author's line instead of Typst's labelless message. **Where several
  references are undeclared, the one on the earliest line is the error**, which is
  stated because the obvious container is a set and "the first" out of one varies
  between runs — the same determinism this project holds everywhere else.

  **The cost is recorded rather than waved past, and it falsifies a sentence two
  other artifacts state without qualification.** `rules/pipeline.md` says the
  first error in document order is the one reported, and `mpdf-001` §4's Phase 7
  states it in full — "every error, in either pass's territory, surfaces at its
  document position, the first one in document order is the one reported". A
  check that needs the whole document cannot honour that: the walk aborts at the
  first construct error, so a document carrying a bad reference on line 3 and a
  raw HTML block on line 5 reports the HTML. **That is the whole of the
  exception** — every other error keeps its position — and the phase's
  reconciliation owes two artifacts: `rules/pipeline.md`, which tracks the code
  and is corrected outright, and `mpdf-001` §4's Phase 7, whose sentence takes a
  dated note where it stands, per §6.1's rule for shipped prose that a later
  phase makes misleading. A
  declaration pre-pass would keep the ordering and is refused for its price: a
  name is declared only on a caption line that *attaches*, so finding one means
  re-running the walk that decides attachment, which is the mechanism Phase 1
  built and this would duplicate.

  **A name declared inside a footnote definition is a declared name**, per OQ-7.
  `core/src/emit.rs:emit` skips a definition's region, so those names are met only
  by `core/src/emit.rs:collect_definitions`, and they travel with the body the way
  `core/src/emit.rs:Definitions` already carries its images and its math flag. A
  reference written inside a definition travels the same way.

  **Neither look changes and the look contract stays at five for the third phase
  running.** `ref` supplies its own supplement, and both looks already reach
  `figure` and `figure.caption` with `show` rules of their own. Neither
  `core/src/frontmatter.rs` nor `core/src/emit.rs:header` changes, and nothing
  about `equations` is touched.
- **Exit gate:** nine cases.

  (1) **A new fixture carrying a named image, a named table and a named listing,
  and a reference to each**, matches its golden and compiles to a PDF with the
  `%PDF` magic bytes. The golden shows `<fig:pipeline>` immediately after the
  `#figure(…)` call it names, `#ref(<fig:pipeline>)` where the reference stands,
  and **no `#link(` for that reference at all**. It also carries the named
  figure's caption **as an exact string** — `caption: [The conversion pipeline.]`
  under a fixture line reading `: The conversion pipeline. {#fig:pipeline}` —
  because the group leaves the caption text and an implementation that leaves it
  there passes every other case here, the golden it writes itself included. The
  assertion is positive rather than a "no `{` anywhere" sweep: this same fixture
  carries a named listing, and a `raw` string routinely holds a brace.

  (1a) **A reference in the shape ordinary prose puts it in**: one ending a
  sentence, so the emitted `#ref(<fig:pipeline>)` is followed by a full stop and a
  space. It compiles. This is the common case OQ-11's two survivors sit either
  side of, and it costs one fixture sentence to pin.

  (2) **The property the phase exists for, and the one no golden can see: a
  reference that stays true across an insertion.** Two documents differing only by
  a captioned figure inserted above the referenced one; the same source line reads
  *"Figure 1"* in one and *"Figure 2"* in the other. The emitted Typst for that
  line is **byte-identical in both**, which is the point rather than a limitation
  — the number is Typst's — and is why this is read by eye with (9).

  (3) **Five refusals, each naming the author's line**: a reference to a name the
  document does not declare; a name declared twice, refused where the second
  stands; a name carrying a character outside the set, the error listing the set;
  **a name opening with `:` or `.`**, which is the position rule and the case that
  would otherwise typeset `<:foo>` on the page and raise nothing at all; and a
  name matching the reserved `fn-N`. Each is `core`'s rather than Typst's for a
  measured reason — on 2026-08-17 an undeclared reference failed with ``label
  `<nosuchthing>` does not exist in the document``, a repeated one with ``label
  `<dup>` occurs multiple times in the document``, and the reserved collision with
  that same message: all naming a Typst label the author never typed, none
  carrying a line. **Where two references are undeclared, the error names the
  earlier line**, which is asserted rather than assumed because the obvious
  container is a set.

  (3a) **Phase 1's second-caption refusal still fires when the first caption
  carried a name.** Phase 2's cases for it carry none, so an implementation that
  appends the label without carrying it into `core/src/emit.rs:Figure`'s `written`
  passes `cargo test --workspace` and prints the second `: ` paragraph as prose
  where the dialect names an error.

  (4) **The prefix is not a kind.** `{#pipeline}` on an image and
  `{#tab:pipeline}` on an image both work, and both produce a figure. This is the
  case that stops an implementer inventing a prefix rule the dialect does not
  have, and it costs one fixture paragraph.

  (5) **Every shipped link shape is unchanged**, asserted over the shipped
  golden: `tests/golden/links.typ` does not move and
  `core/tests/golden_test.rs:the_links_golden_carries_each_form` passes unchanged.
  And the two cases that hold OQ-8's scoping, both in a document that declares
  `fig:pipeline`: **`[some words](#fig:pipeline)` is still
  `#link("#fig:pipeline")[some words]`**, and **`[ ](#fig:pipeline)`, whose text
  is one space, is still a link too** — empty means empty. An implementer who
  reinterprets every `#` destination passes (1) and fails on the first; one who
  reaches for `trim()` fails on the second.

  (6) **A name declared inside a footnote definition is visible to a reference
  outside it** — OQ-7's measurement held as a test. An implementation that
  collects names on the document walk alone passes every case above and refuses
  this one, because that walk skips the region.

  (7) **No equation is named and none is referenced.** A `: ` line after a display
  equation is the ordinary paragraph it is today, and the `equations` key is
  untouched. **This is what keeps the phase off OQ-4's compile failure**: an
  implementer who extends labels to equations makes every document that did not
  write `equations: numbered` fail to compile, which is a correctness regression
  rather than a typographic one.

  (8) `cargo test --workspace` passes with **no shipped golden file changed**, and
  `cli/src`, `app/src`, `core/src/frontmatter.rs`, `core/src/emit.rs:header` and
  both look files untouched, checked as a diff.
  `core/tests/golden_test.rs:every_bundled_template_meets_the_call_contract` is
  unchanged at five arguments.

  (9) **Read by eye, one PDF per look, plus (2)'s pair.** Each reference reads its
  supplement and its number — *Figure 1*, *Table 1*, *Listing 1* — in running
  prose rather than as a bare number or a gap, and (2)'s pair shows the same
  source line reading 1 in one document and 2 in the other.

### Phase 4 — equations join
*Produces the observable: yes — a PDF whose "as equation (1) shows" is still true
after an equation is inserted above it, which is the same promise Phase 3 made
for the three `figure` kinds and the one construct it could not keep it for.*

**Drafted 2026-08-18, on OQ-10 and OQ-4 being taken.** Both were design calls
rather than code questions, which is why this phase sat deferred through three
shipped ones; both are now closed, and each closed with a measurement behind it.

- **Scope:** the display equation becomes a fourth declaring construct. **Phase
  3's name rules and its reference are reused unchanged; two of its structures
  are extended, and the scope says which** — round 1 was right that a blanket
  "nothing changes" reads as a do-not-touch instruction over the two things this
  phase must in fact widen.

  Reused as they stand: the reference spelling `[](#name)`, both link arms,
  `core/src/emit.rs:splice_caption`, and the four name clauses — the character
  set, the position rule, the non-empty test and the reserved `fn-` prefix —
  which today live inside `core/src/emit.rs:caption_name`. **That symbol is named
  here because it is the one an implementer must reach for and its contract is
  not this phase's**: it finds a group at the *end* of a string, where this phase
  needs one that is the *whole* of a text run. So its four clauses move to a
  checker of their own that both callers share, and `caption_name` keeps the
  finding rule it has. A phase that reuses `caption_name` whole passes every gate
  case below except (5) and ships a rule the dialect does not have.

  Extended, and only these two: `core/src/emit.rs:Names` records beside each
  declared name whether an equation declared it, which the replay loop in
  `core/src/emit.rs:step`'s `Event::FootnoteReference` arm carries with the rest;
  and `core/src/emit.rs:check_references` gains that second refusal and the
  frontmatter it reads to decide.

  **A name rides the closing `$$`**, per OQ-10: `$$…$$ {#eq:one}` becomes
  `$ … $ <eq:one>`. Measured 2026-08-18 and re-derived by round 1: the parser
  delivers an `Event::DisplayMath` and then an `Event::Text` of `" {#eq:one}"` —
  **adjacent, in one paragraph, and with a leading space**. So the run is
  trimmed at both ends and the group must be all that remains: `{#eq:one}`,
  ` {#eq:one}` and `$$…$${#eq:one}` all name, while **`$$…$$ see {#eq:one}` and
  `$$…$$ {#eq:one} and more` are both the prose they are today**. Round 1 caught
  the leading-text half and measured that a `caption_name`-shaped rule would
  label it, which is why (5) now carries both sides.

  **The Text arm writes the label, looking back at a point the display arm
  recorded.** Round 1 was right that the display arm cannot do it — it cannot see
  the next event, which is the trap §2 records at length for `write_image`. It is
  right for the same reason the caption looks back rather than being held forward,
  **and the remedy is not the `pending` slot**: rounds 2 to 4 of Phase 1 each
  measured a different construct broken by holding a call across an event, and
  nothing here needs a hold, because the equation is already written when the
  name arrives. The display arm records the frame depth and the offset it wrote
  at; the Text arm spends that record only where it is live — same frame, and the
  recorded span still standing at the very end of it — so nothing is invalidated
  at a distance and no clearing is scattered through the emitter. That is
  `core/src/emit.rs:Figure::live`'s argument with the trailing-separator
  allowance dropped, because a label is adjacent where a caption is a paragraph
  away.

  **An inline `$…$` takes no name**, because Typst numbers the block form alone
  and a name on a thing that cannot number can never be pointed at — the inline
  arm is untouched, exactly as the inline image is.

  **And a display span inside a caption takes none either — which needs a guard
  of its own, and round 2 is why this says so.** A caption's own name rides the
  end of its line, so `: See $$x = 1$$ {#fig:one}` is a line where two constructs
  could claim one group. Measured against the shipped Phase 3 binary, that line
  emits `#figure(image(…), caption: [See $ x = 1 $]) <fig:one>` today: **the name
  is the figure's**, and `#ref(<fig:one>)` resolves to the figure.

  **A draft of this section claimed the liveness test refused it for free. It
  does not, and the error is recorded rather than deleted because it is the
  reasoning a later reader will repeat.** The caption's marker arm pushes a
  `bufs` frame *before* anything later in that paragraph is written, so a display
  span inside a caption records at that deeper frame and is spent at that same
  deeper frame — the depth check passes — and nothing stands between the span and
  the adjacent text, so the content check passes too. Both conditions hold, the
  label is spent on the equation, and the figure loses the name it has today
  while the run never reaches `Caption.text`. That is a silent reassignment of a
  shipped meaning, which is what §2 exists to refuse. It is unlike Phase 3's
  link-frame argument, which holds only because the `Figure` record is made one
  frame *shallower* than where a marker can fire.

  **So the display arm records nothing while a caption is open**, which is
  `caption.is_some()` and is exactly the sentence "a caption's own name rides the
  end of its line" written as a condition. Nothing else needs excluding: a
  display span inside a list item, a block quote or a table cell has no competing
  name, and one inside a footnote definition travels with its body the way Phase
  3's names already do. Gate (5a) is the case, because nothing else would catch
  it.

  **A reference to an equation is refused where the document did not set
  `equations: numbered`**, per OQ-4, naming the line and naming the key. This is
  the phase's one genuinely new refusal and the one it exists to get right:
  under the shipped default both looks answer the key with
  `set math.equation(numbering: … else { none })` — round 1 confirmed both are
  `set` rules, which is why OQ-4's `show`-rule alternative cannot rescue `ref` —
  and Typst then fails the whole compile with `cannot reference equation without
  numbering`, a message naming neither line nor key.

  **Naming is not refused there, only referencing.** Measured 2026-08-18: a
  labelled, unnumbered equation compiles perfectly well as long as nothing points
  at it. Refusing the name would break a document that names an equation before
  it points at one, which is the direction §2's rule does not run in.

  **Both after-the-walk refusals are one pass and the earliest line wins.** A
  document may hold an undeclared reference on one line and an equation reference
  in a `plain` document on another, and which is reported is a choice rather than
  an accident — so it is made here, on Phase 3's own ground: the container is a
  `Vec` and `min_by_key` over both classes together is what keeps two runs over
  one document agreeing.

  **Neither look changes and the look contract stays at five for the fourth phase
  running.** `core/src/frontmatter.rs` is untouched — `equations` is read, not
  extended — and so is `core/src/emit.rs:header`. `cli/src` and `app/src` are
  untouched, as they have been throughout, and each phase checks it as a diff.

  **Reconciliation is named here because one of the three artifacts is not
  free.** `rules/pipeline.md`'s "No equation takes a name or a reference" and
  `README.md`'s "Equations take no name yet" are both corrected outright. But
  `samples/article.md` says in its own prose that there is no way to label a
  formula and refer to it by name, and that sample is **pinned by
  `core/tests/golden_test.rs:the_articles_last_heading_is_not_on_the_first_page`**
  — so correcting it edits a document whose pagination a test asserts, and the
  correction has to be re-run against that test rather than assumed. Round 1
  found this; it is recorded so the phase does not discover it at the gate.
- **Exit gate:** ten cases. Most are Phase 3's shape over a fourth construct and
  are cheap; the two that carry this phase are (2) and (3), and (5a) is the one
  a round had to find.

  (1) **A new fixture carrying `equations: numbered`, a named equation and a
  reference to it**, matching its golden and compiling to a PDF with the `%PDF`
  magic bytes. The golden shows `$ … $ <eq:one>` — **the label immediately after
  the closing `$`, with the name group gone from the page** — and
  `#ref(<eq:one>)` where the reference stands.

  (2) **A document with `equations: plain` and an equation reference in it is
  refused, naming the line and naming the key.** **This is the case the phase
  exists for**, and the one a phase built against `equations: numbered` alone
  would ship broken: it is the *default* path, so the failure it prevents is what
  every author who did not read the frontmatter documentation would hit first.
  Measured 2026-08-18 as `cannot reference equation without numbering`, carrying
  no line and no key.

  (3) **A name on an equation in a `plain` document is not refused**, and its
  golden shows the label. The pair (2) and (3) is what pins that the refusal is
  on the reference and not on the name; an implementer who refuses both passes
  (2) and fails here.

  (4) **An unnamed display equation is byte-for-byte unchanged.** **Three shipped
  goldens carry one and all three are named, because round 1 measured that the
  draft's count of two was wrong and that the missing one was the load-bearing
  one**: `tests/golden/display_math.typ`, `tests/golden/numbered_equations.typ`
  and `tests/golden/cross_references.typ`, which Phase 3 shipped four commits
  before this was drafted. That third file is **the only shipped golden where a
  display equation stands next to a `: ` marker paragraph** — the exact
  interaction this phase touches — so it is the one gate (6) rests on rather than
  a file outside the radius. `samples/article.md` carries two more display
  equations and no golden; it is protected instead by
  `the_articles_last_heading_is_not_on_the_first_page`, which passes unchanged
  because neither carries a name.

  (5) **The group must be the whole run, on both sides, and an inline span takes
  no name.** `$$…$$ {#eq:one} and more` **and `$$…$$ see {#eq:one}`** both reach
  the page as the prose they are today, with their markers intact, and
  `$x$ {#eq:one}` does the same. **The leading-text case is the one that matters
  and it is new in round 1**: the trailing one is refused by any rule shaped like
  `core/src/emit.rs:caption_name`, so an implementer who reuses that symbol whole
  passes it and fails only here — measured, since `$$…$$ see {#eq:lead}` emits
  prose today and would take a label under that reuse.

  (5a) **A caption line holding a display span keeps its own name.**
  `: See $$x = 1$$ {#fig:one}` beneath an image still names the *figure*, and
  `[](#fig:one)` still resolves to it — byte-for-byte what Phase 3 shipped.
  **This is the case round 2 found and the one no other case covers**: an
  implementer who takes the liveness test as sufficient passes (1) through (9)
  and ships a silent reassignment of a name that means something else today.

  (6) **A `: ` line after a display equation is still ordinary prose**, which is
  Phase 3's gate (7) held rather than reversed — and the case that fails for an
  implementer who reached for the caption line as the carrier after all. It is
  already shipped in `tests/fixtures/cross_references.md`, so this case is that
  golden not moving, which is (4)'s third file read from the other side.

  (7) **Phase 3's name rules hold over the fourth construct**, each naming the
  author's line: a character outside the set, a name opening with `:` or `.`, the
  reserved `fn-N`, a name declared twice — once across an equation and a figure,
  since the two share one namespace and a document has one set of names.

  (8) `cargo test --workspace` passes with **no shipped golden file changed**,
  and `cli/src`, `app/src`, `core/src/frontmatter.rs`, `core/src/emit.rs:header`
  and both look files untouched, checked as a diff.
  `core/tests/golden_test.rs:every_bundled_template_meets_the_call_contract` is
  unchanged at five arguments.

  (9) **Read by eye, one PDF per look — two documents.** The page reads `(1)` and
  the reference reads *Equation 1*, which is the asymmetry OQ-4 originally asked
  about, seen where it is visible and left to the looks by §2's seam. And the
  property the phase exists for, on a pair as Phase 3 read its own: two documents
  differing only by an equation inserted above the referenced one, where the same
  source line reads *Equation 1* in one and *Equation 2* in the other.

  **WIDENED 2026-08-18, on shipping: (5) and (5a) state a literal and not a
  method, and the obvious method makes both pass for the wrong reason.** Each
  case names bytes that stand in a golden file, and a needle over a golden holds
  only what that file says — while the file is written by the very implementation
  the case exists to catch. Measured: under a `caption_name` reuse the golden's
  own needle still passed and only the fixture's equality test failed, which names
  no shape; under the missing caption guard, (5a)'s needle passed outright. **So
  both cases emit their own document and assert the emitted bytes**, and both were
  run against their wrong implementation to check they fail it by name. The gate
  is unchanged in what it demands; what is recorded is the instrument, because the
  cheaper one satisfies the words and not the sentence after them.

### Phase 5 — a figure may have more than one member
*Produces the observable: yes — a PDF with two figures side by side under one
caption and one number, which the dialect cannot express today at all. This is
the first phase of this spec whose observable is a shape rather than a
treatment: Phases 1 to 4 changed how existing content was typeset, and this one
puts an arrangement on the page that no markdown in the dialect could ask for.*

**Drafted 2026-08-18**, on §2's reopened fenced-div decision and the three
measurements recorded there.

- **Scope: a group, its caption, and nothing about layout.**

  **A paragraph whose whole text is `:::`, optionally followed by a word, opens a
  group; a paragraph whose whole text is `:::` closes it.** The word is the
  author's convention and **the dialect does not read it**, per §2's measurement
  that Typst infers the kind through a `grid` — so `::: table` around two images
  is a *Figure*, exactly as Phase 3's `{#tab:pipeline}` on an image is. That is
  one rule the corpus already has, applied one level up, rather than a second
  kind system.

  **`:::` at the start of a paragraph is therefore reserved, and this marker is
  the first in the dialect that is.** Round 1 was right that the `: ` analogy
  does not carry and that a draft of this phase tried to have both: `: ` fires
  only *after* a captionable construct, so it has an inert position the corpus
  can be pinned on, and Phase 1 gate (4) pins it. A group can begin anywhere, so
  `:::` has no such position — the first one met opens a group, a group the
  document never closes is an error, and there is consequently **no such thing as
  a lone `:::` paragraph reaching the page as prose.** A draft said there was,
  and its gate demanded it; the two could not both hold and an implementer would
  have had to guess which won.

  **What licenses reserving it is the census and nothing else** — no line in
  `tests/fixtures/`, `samples/`, `README.md` or `rules/` begins with `:::` — and
  what bounds the cost is that the reservation is **positional in one exact
  sense: it reaches a `:::` that is the first text of its paragraph, and nothing
  else.** A `:::` later in a paragraph, a `:::` inside a sentence, and a `:::`
  inside a fenced or indented code block are all untouched, which is where a
  document that *documents this syntax* puts one — this repository's own README
  included. Gate (7) is those cases rather than the impossible one.

  **Stating the position that precisely is round 2's catch, and it decides the
  one shape §2 says an author reaches for.** A div written tight —
  `:::` / `![alt](x.png)` / `:::` with no blank lines — is **one paragraph**, so
  a looser carve-out phrased as "a `:::` among other text in a paragraph" would
  have called it untouched while the refusal below called it an error, and an
  implementer would have had to guess. Its first text *is* `:::`, so the
  reservation reaches it, and **the tight div becomes a named error** rather than
  the `#box(image(…))` plus literal caption line §2's REOPENED bullet records it
  emitting today. That is the strongest thing the reservation buys: the spelling
  an author reaches for first stops failing silently and starts naming its own
  line.

  **A paragraph that begins `:::` and is neither a valid opener nor a valid
  closer is an error naming its line** — `::::`, `::: two words`, `:::x`. Left as
  prose they would print a mistyped delimiter onto the page and silently drop the
  group the author meant, which is the drop §2 exists to refuse; and a reserved
  position that is reserved for some spellings and not others is a rule no author
  can hold.

  **The backslash escape does not reach this, and that is recorded rather than
  fixed.** Round 3 measured it against the marker that already behaves this way:
  `\: A caption.` beneath an image emits exactly what the unescaped line emits,
  because pulldown-cmark folds the escape into the same text run. So `\:::` at
  the start of a paragraph arrives with first text `:::` and is refused, and an
  author escaping the marker to mean it literally is told so on their own line.
  That is the safe direction — a named error rather than a silent drop — and the
  code-block hatch gate (7) rests on is untouched, which is where a document that
  documents this syntax puts one.

  **The members are the captionable constructs the group holds** — a standalone
  image, a table, a fenced or indented code block, which are Phases 1 and 2's
  three. **The mechanism is the one those phases shipped**:
  `core/src/emit.rs:Figure` already records each construct's bare call in `body`,
  so a group collects a `body` each time a record is *made* while it is open, and
  needs no second notion of what a member is. At the closer the group writes

  ```
  #figure(grid(columns: N, <body>, <body>, …), caption: [ … ]) <name>
  ```

  where `N` is how many members the author wrote. **`columns` is structural and
  the gutter is not** — the emitter writes the first and never the second, and
  OQ-13 resolved who owns the space between two members: the look does, with a
  `show` rule and nothing crossing the seam.

  **One caption, in trailing position, and `{#name}` rides it as it always has.**
  The `: ` line must be the last block before the closer; a `: ` line anywhere
  else inside a group is refused naming its line. That is not tidiness — it is
  what keeps OQ-12 open, because a `: ` line after a *member* is exactly the
  spelling a subcaption will want, and a phase that let it through as prose would
  have to take it back later.

  **Nothing about a single construct changes.** A captioned image outside a group
  is the `: ` marker and the splice Phase 1 shipped, byte for byte, and the
  reference spelling is Phase 3's `[](#name)` unchanged, because a group is a
  figure and a figure is what `#ref` already resolves. **No new syntax for the name and none
  for the reference**: if this phase needs either, §2's carrier was chosen
  wrongly.

  **Seven refusals, each naming the author's line**, per §2's rule that a
  construct outside the dialect is named where it was written: a group with no
  caption line (OQ-14 records the alternative and why it is not taken); **a group
  with no member**; a second `: ` line inside a group; a `:::` inside a group; a
  group the document never closes; a paragraph that begins `:::` and is neither a
  valid opener nor a valid closer; and a block inside a group that is not one of
  the three captionable constructs. The last is the one an implementer will want
  to soften into pass-through prose, and it is a refusal because a paragraph
  sitting between two images inside a `grid` is content reaching a cell, which is
  the silent re-layout §2 exists to refuse.

  **The empty group is round 1's catch and it is recorded because it is the one
  that reaches Typst.** `:::` / `: A caption.` / `:::` satisfies every other rule
  here — it closes, it has one caption, no second marker, no nesting, no
  uncaptionable block — and emits `grid(columns: 0)`, which the round measured
  failing the compile with `number must be positive`, naming no line and no
  construct the author would recognise. That is the labelless failure §2's
  check-what-the-author-wrote decision exists to prevent, reached from markdown
  every other rule accepts.

  **An opener and its closer sit in the same buffer frame — the same frame, not
  merely the same depth.** A `:::` paragraph inside a list item or a block quote
  opens a group, and a group not closed in the frame it opened is the
  unclosed-group refusal rather than a closer reaching across. **Round 3 measured
  why the distinction has to be written down**: `core/src/emit.rs:Figure::live`
  is the model for this check and it tests `bufs.len() == self.depth`, so
  `- :::` / image / `- :::` puts the opener in the first item's frame and the
  closer in the second's, **both at depth 2** — a depth-only implementation
  accepts the pair and truncates a frame it never opened. `Figure` is safe from
  that only because its content check catches the rest, and a group has no
  equivalent, so the frame itself is what a group's record must be keyed to.

  **The unclosed check runs where a walk ends, which is both walks.**
  `core/src/emit.rs:emit` runs `check_references` after its loop and
  `core/src/emit.rs:collect_definitions` ends a definition's region at
  `Event::End(TagEnd::FootnoteDefinition)` through `core/src/emit.rs:Walk::finish`
  — so a group left open in a footnote definition is reachable, per OQ-7's
  finding that a caption inside one already works, and the refusal has to fire in
  both places rather than only after the document walk.

  **The closer suppresses a shipped path rather than extending one, and round 1
  measured what happens if it does not.** Today `:::` / image / image /
  `: A caption. {#fig:pair}` / `:::` already emits both `:::` lines verbatim and
  splices the caption onto the **second image** — the delimiters are ordinary
  paragraphs and the member is the last recorded construct. So the group must
  hold its caption past `Event::End(TagEnd::Paragraph)` instead of letting it
  reach `core/src/emit.rs:splice_caption`, and must remove from the buffer both
  the delimiter paragraphs and the member calls already written into it. That
  removal is the second non-append write in the file, which §2 now records.

  **Reconciliation is named here because one of its three artifacts is a
  decision statement rather than a description.** `rules/pipeline.md` and
  `README.md` are corrected outright, as every phase here has corrected them. But
  §2's own REOPENED bullet records the tight div emitting `#box(image(…))` plus a
  literal caption line, which is true of the emitter this phase is argued from
  and false of the one it ships — so it takes a dated clause pointing here, on
  the same ground §2's WIDENED note of 2026-08-17 took one: a later reader
  re-deriving the measurement would find it false with no way to tell an omission
  from a regression.

  **Both looks gain exactly one rule and the contract still stays at five**, per
  OQ-13's resolution: Typst's default grid gutter is `0`, so two members would
  touch, and each look separates them with a `show figure: set grid(gutter: …)`
  of its own — a `show` rule over an element the emitter emits, which is how both
  already reach `raw` and `table.cell`. Each picks its own value, as each already
  picks its own caption separator. `core/src/frontmatter.rs` and
  `core/src/emit.rs:header` are untouched, so nothing crosses the seam, and
  `cli/src` and `app/src` are untouched, checked as a diff as every phase here
  has.

- **Exit gate:** nine cases. The two that carry the phase are (2) and (3); (5) is
  the one that keeps a later phase possible, and (6) and (7) are the two the
  rounds rewrote twice over — one for a refusal that reached Typst, one for a
  case that could not have passed, and both again for the tight div they had
  landed on opposite sides of.

  (1) **A new fixture carrying a group of two images with one caption and one
  name, and a reference to it**, matches its golden and compiles to a PDF with
  the `%PDF` magic bytes. The golden shows a single
  `#figure(grid(columns: 2, image(…), image(…)), caption: [ … ]) <fig:…>` — **one
  `#figure` and no `kind:` argument** — and `#ref(<fig:…>)` where the reference
  stands. The absence of `kind:` is asserted, because writing one is the cheap
  implementation that passes every other case and puts the emitter back in the
  business of naming a kind.

  (2) **Read by eye, one PDF per look — two documents: two images on one line,
  under one caption, carrying one number.** **This is the case the phase exists
  for and the one no golden can see**: the emitter's source is a `grid` either
  way, and whether the two images actually sit side by side, whether the caption
  spans both, and whether the counter advanced once or twice are all invisible
  until a page is drawn. Both looks are read, since neither has met a `grid`
  before.

  (3) **The kind comes from the body and the opener's word is not read.** A group
  of two tables reads *Table 1*; a group of two images opened `::: table` still
  reads *Figure 1*; and a document holding both plus a single captioned image
  shows the counters running independently. §2 measured the first two, and this
  is that measurement held as a test rather than as prose.

  (4) **A group's number is one number.** A captioned image, then a group of two,
  then a captioned image: the page reads *Figure 1*, *Figure 2*, *Figure 3* —
  not 1, 2, 4 — which is what pins that the members did not each take a count.
  Read by eye with (2), because no golden can see a counter.

  (5) **A `: ` line with a member after it, inside a group, is refused naming its
  line** — the group's own caption is the last block before the closer, so the
  case is a marker that is *not* last, which is what distinguishes it from (1).
  **This is the case that costs nothing now and keeps OQ-12 open**: it is the
  exact spelling a subcaption will want, so a phase that let it reach the page as
  prose would ship a meaning it would later have to take back — which §6.1 step 1
  says is never a phase.

  (6) **The other six refusals, each naming the author's line**: a group with no
  caption; **a group with no member**, which is the one that otherwise reaches
  Typst as `grid(columns: 0)` and fails the compile with `number must be
  positive`, naming nothing; a `:::` inside a group; a group the document never
  closes, asserted **in the document body, inside a footnote definition, and
  opened inside a list item and left to close outside it, and opened in one list
  item and closed in the next** — the first two because the two walks end
  separately, the third because a closer that reached across frames would
  truncate a frame it did not open, and **the fourth because it is the one a
  depth-only check accepts**: round 3 measured both delimiters landing at depth 2
  in different frames, so the other three placements all pass under an
  implementation that compares depths and this one does not; a paragraph beginning
  `:::` that is neither a valid opener nor a valid closer — `::::`,
  `::: two words`, **and the tight div**, whose one paragraph begins `:::` and
  is no valid opener; and a paragraph of prose between two members.

  (7) **The reservation reaches the first text of a paragraph and nothing else,
  and these are the positions it does not reach.** A `:::` inside a sentence, a
  `:::` standing later in a paragraph whose first text is something else, and a
  `:::` inside a **fenced or indented** code block all reach the page unchanged
  and raise nothing — both block kinds, since `core/src/emit.rs:step` serves them
  from one arm, which is the argument Phase 2's scope made about captions. The
  code-block case is the load-bearing one: it is where a document that documents
  this syntax puts a `:::`, and this repository's own README will.

  **This gate replaces a case a draft of this phase could not have passed** — it
  demanded a lone `:::` paragraph reach the page as prose, which the opener rule
  makes impossible, since the first one met opens a group and an unclosed group
  is (6)'s error. **And the tight div is on the other side of it**: `:::` /
  image / `:::` with no blank lines is one paragraph whose first text is `:::`,
  so it is (6)'s error and not this case, which is the pair round 2 found a draft
  assigning both ways at once.

  (8) **Everything shipped is unchanged, and the two looks change by exactly one
  rule each.** A captioned image, table and code block outside a group are
  byte-for-byte what Phases 1 and 2 emit; `cargo test --workspace` passes with
  **no shipped golden file changed**; and `cli/src`, `app/src`,
  `core/src/frontmatter.rs` and `core/src/emit.rs:header` are untouched, checked
  as a diff. `core/tests/golden_test.rs:every_bundled_template_meets_the_call_contract`
  is unchanged at five arguments, which is OQ-13's resolution held as a test: the
  looks move and the contract does not. **Both looks carry the new rule**,
  asserted over their sources by a needle test walking
  `core/tests/golden_test.rs:BUNDLED_TEMPLATES`, the instrument Phase 1 gate (6)
  used. **The needle is `set grid(gutter:` and not `show figure`** — round 2
  measured that both looks already carry `show figure: set block(…)`, so a test
  keyed to the looser phrase passes today, before the rule exists. **A test of
  its own, not an extension of
  `core/tests/golden_test.rs:every_bundled_template_styles_a_caption`**, whose
  name would stop describing it — the same argument Phase 1 gate (6) made when it
  refused to hang a caption assertion off the call-contract test. The gutter
  *value* is deliberately not a needle, because it is each look's own call.

  (9) **`samples/article.md` does not move.**
  `core/tests/golden_test.rs:the_articles_last_heading_is_not_on_the_first_page`
  passes unchanged, since the sample carries no `:::` and nothing in it is a
  group.

### Phase 6 — a listing sits where its code sits
*Produces the observable: yes — a PDF whose captioned code block stands where its
uncaptioned twin stands, which is the position code has to be read in. It is the
smallest observable this spec has produced and the only one that takes something
off the page rather than putting something on it.*

**Drafted 2026-08-18**, on §2's alignment decision above, and appended per §6.1
step 2. **Step 1 is worked rather than assumed, because this phase reverses
something a shipped gate accepted.** It removes no phase and un-builds no
capability: a captioned code block is still `#figure(raw(…), caption: […])` and
still a numbered *Listing*, the emitter is untouched, and what moves is a look —
which §2's seam has assigned to the look since Phase 1, which OQ-2 confirmed for
per-kind decisions, and which OQ-9 already priced one instance of. A change no
look could ever make would make the seam a fiction.

  **One inherited property is bent, and round 1 was right that it should be named
  beside the argument rather than left for a reader to find.** §2 inherits
  `mpdf-004` Phase 3's "no document's typeset output changes unless its author
  asks" whole, and this phase moves the page of every already-written document
  that captions a listing, without its author asking. Three things bound it and
  none of them is a denial.

  **The first bound is narrower than a draft of this paragraph claimed, and round
  2 is why.** That draft said the property was written against the emitter. It was
  not: `mpdf-004` Phase 3 states it as "no document's typeset output changes unless
  its author asks, **because the default name is the one that numbers nothing**",
  and that phase changed `core/assets/template.typ` and
  `core/assets/press-release.typ` too. So a look *has* moved under this property
  before — and kept it by having a key to condition on, which made its new rule
  inert until an author set `equations: numbered`. **This phase has no such key,
  and cannot get one**: OQ-2 refused a frontmatter key for the three `figure`
  kinds, and OQ-9 priced the look-side per-kind alternative. That is the real
  bound — not that looks are exempt, but that the one mechanism which kept the
  property is unavailable here by two decisions this spec already took.

  The blast radius is exactly "documents that caption a listing",
  measured at gate (6) as no sample and no golden. And what moves is a *defect* —
  the same code standing in two places in one document — so the author who did not
  ask for the move did not ask for the centring either. **What step 1 owes on top
  of this is the dated note on Phase 2's gate (8), written above**, since that
  prose becomes misleading.

- **Scope: one rule per look, and nothing else anywhere.**

  `core/assets/template.typ` and `core/assets/press-release.typ` each gain

  ```
  show figure.where(kind: raw): set align(left)
  ```

  **Nothing in `core/src` changes at all** — not `core/src/emit.rs`, not
  `core/src/frontmatter.rs`, not `core/src/emit.rs:header`. **The emitter writes
  no *page* alignment for any block and does not start here**, which is the claim
  the seam needs; it does write `align:` inside a `table` call, from the GFM
  delimiter row, and round 1 was right that the looser phrasing overreached —
  that argument is the author's column alignment travelling structurally, not the
  emitter deciding where a block sits. This phase is the seam being used rather
  than widened, and the look contract stays at five for the sixth phase running.

  **An image and a table keep Typst's centring**, which is what a figure and a
  table want and what nothing on the page argues with. The rule is scoped to one
  kind because the argument is about one kind.

  **The caption follows the body**, left-aligned by the same rule. That is a
  consequence recorded rather than a second rule, and it is what a left-aligned
  block wants under it.

  **A group of listings takes the rule**, because Typst infers `raw` through a
  `grid` of `raw` blocks — so Phase 5's shape is covered with nothing added for
  it. **A mixed group takes its first member's kind**, per §2's re-measurement, so
  a listing-first one is left-aligned and an image-first one is not. This phase
  does not chase that: no gate covers a mixed group, and both outcomes are a
  `grid` doing what its first member asks.

  **This is the first `.where(kind: …)` rule in either look**, and
  `rules/pipeline.md` says so three times over, which round 1 counted where the
  draft named one. All three are claims rather than citations, so all three are
  corrected outright: "not one `.where(kind: …)` among them"; "A look may still
  decide per kind … **Neither bundled look does**"; and the uncaptioned-wrap
  argument's "`figure` centres its body where a bare block sits flush left",
  which after this phase is false for `raw` in both bundled looks — that one is
  **qualified rather than dropped**, since the counter half of the argument
  carries it on its own and is why an uncaptioned block is still not wrapped.
  `README.md`'s `## Styling` close takes a clause on the same ground it took one
  for the gutter. `samples/` needs nothing — neither carries a captioned code
  block, measured.
- **Exit gate:** six cases, and the first is the phase. Most of it is a diff being
  empty, which is the strongest thing a look-only phase can assert.

  (1) **Read by eye, one PDF per look — two documents, and the gate names them
  because round 1 was right that a by-eye read a second person cannot reproduce
  is not a gate.** No shipped fixture carries the pair this needs:
  `tests/fixtures/captioned_blocks.md` has a multi-line captioned listing and no
  uncaptioned twin. So the read is over a **scratch document** carrying an
  uncaptioned listing and *the same code* captioned beneath it, multi-line so the
  left edge is visible, rendered once in the default look and once in a copy
  carrying `template: press-release` — which is how Phase 2 gate (8) and Phase 5
  gate (2) each read their two. Both blocks stand at the prose's left edge, and
  the captioned one reads *Listing 1* under it. **This is the case the phase
  exists for and the one no golden can see**: the emitter's bytes are identical
  before and after, so a golden cannot tell the two apart at all.

  (2) **An image and a table are still centred**, in both looks. The same scratch
  document carries one of each, since it costs two blocks and holds the rule to
  the one kind it is scoped to: an implementer who drops the `.where(kind: raw)`
  and left-aligns `figure` passes (1) and fails here.

  (3) **A group of two listings is left-aligned and a group of two images is
  centred**, read over **`tests/fixtures/groups.md`**, which Phase 5 shipped
  carrying both — so this case needs no new **content**, though reading the second
  look still wants the `template: press-release` copy gate (1) describes. It is
  §2's grid measurement held on a page, and what shows the rule reaching Phase 5's
  shape with nothing added for it.

  (4) **Both looks carry the rule**, asserted over their sources by a needle test
  of its own walking `core/tests/golden_test.rs:BUNDLED_TEMPLATES`, with the
  needle `figure.where(kind: raw)`. **A test of its own**, not an extension of
  `core/tests/golden_test.rs:every_bundled_template_separates_a_figures_members`
  or of `every_bundled_template_styles_a_caption` — each is named for what it
  asserts, which is the argument Phase 1 gate (6) and Phase 5 gate (8) both made.

  (5) `cargo test --workspace` passes with **no shipped golden file changed and
  `core/src` untouched entirely**, checked as a diff, alongside `cli/src` and
  `app/src` as every phase here has. **That is the whole claim of the phase**: an
  alignment that reached any of those files would be the emitter deciding
  typography, which §2 refuses.

  (6) `core/tests/golden_test.rs:the_articles_last_heading_is_not_on_the_first_page`
  passes unchanged. Measured 2026-08-18: no document under `samples/` carries a
  captioned code block, so no sample's pagination can move — which is what makes
  this phase's blast radius exactly "documents that caption a listing".

### Phase 7 — a figure number may carry its section
*Produces the observable: yes — a PDF whose first section holds **Table 1.1** and
**Figure 1.1** and whose second holds **Table 2.1**, over headings that carry no number of
their own. It is the first numbering this spec has put on a page that Typst's default does
not already give.*

**Drafted 2026-08-23**, on §2's scheme decision above, and appended per §6.1 step 2. The
ordered test lands on step 2 and the steps above it are worked rather than skipped. **Step
0 — a decision, not only code:** §1.2 refuses this today, so admitting it reverses a stated
non-goal. **Step 1 — does it remove or contradict shipped work? No, and the default is the
whole reason.** One counter per kind stays exactly what a document gets when it asks for
nothing — measured byte-identical in §2 — nothing is renumbered and no phase is un-built.
The subject is figure numbering, which this spec has owned since Phase 1, and its rollup is
`done` rather than `abandoned` — so a phase, not a spec.

- **Scope: one frontmatter key, one parameter per look, three rules, and the assertions
  they move.**

  `core/src/frontmatter.rs` gains the **eighth key**, `figures`, taking `flat` (the
  default) and `sectioned` and refusing a third by name with its line, exactly as
  `equations` does. **The spelling is settled in §2 rather than left to OQ-16**, since the
  gate below is phrased in it.

  `core/assets/template.typ` and `core/assets/press-release.typ` each take it as a **sixth
  parameter** and carry §2's three rules **verbatim**. **Rule 1 replaces each look's
  existing `set heading(numbering: none)` rather than joining it** — added after it rule 1
  wins, added before it the old line wins and the whole scheme no-ops silently back to
  `Table 0.1`. The branch sits inside the closure for
  the one `show` rule and the ternary in the argument for the two `set` rules, which §2
  records is not `equations`' shape and why taking it for one ships a silent no-op.
  **The look contract moves from five to six**, which is worth naming rather than
  discovering: `rules/pipeline.md` says the contract "stays at five" in three places, and
  `core/src/emit.rs:header` names every parameter on every call, so a look missing the
  sixth fails the compile with an error naming neither the document nor the key.

  `core/src/emit.rs:header` passes it through. **No numbering format string reaches the
  emitter** — every one of them is in a look — which is the claim the seam needs and what
  gate (5) checks.

  **Three sets of assertions move with the sixth argument, and each is named here rather
  than met in the gate:**
  - **Every shipped golden changes on its `template.with` line** — all **26**, measured
    2026-08-23, each gaining a sixth argument. That is this spec's largest golden movement,
    on `mpdf-004` Phase 3's precedent: that phase added the fifth argument, moved the 17
    then in the tree, and argued why it is acceptable — a golden pins what a document
    compiles to, and a document carrying a sixth parameter genuinely compiles to that.
  - **`core/tests/golden_test.rs:absent_frontmatter_gets_every_default` carries the call
    line as a literal** and breaks on the sixth argument. `mpdf-004` Phase 3 budgeted for
    this same assertion as "the eighteenth" of the assertions it moved, being the 17
    goldens plus this one. The arithmetic here is 26 plus this one; the ordinal is not
    restated, because the count that matters is the 26 above and this assertion beside
    them.
  - **The new fixture takes a golden of its own**, making the tree **27**. It is a fixture
    like any other and the count above is the count *before* it.

  **`cli/src` and `app/src` are untouched**, on this spec's own standing argument.
- **Exit gate:** six cases. Two exist because other phases already paid for the lesson, and
  one is a comparison rather than an assertion because §2 measured that a golden cannot see
  this phase at all.

  (1) **The phase itself, read by eye, one PDF per look.** The fixture is specified, because
  gate (2) and the §2 holes both need more than "two sections": **two `#` sections; two
  captioned tables in the first with a `##` subheading *between them*, one of the two named
  `{#tab:one}`; a captioned image in the first; one captioned table in the second; and a
  `[](#tab:one)` in prose.** **The `##` sits between the tables deliberately** — with both
  tables ahead of it the document reads `Table 1.1` and `Table 1.2` under an *unscoped*
  `show heading:` too, so the level-1 decision §2 measured would go unchecked by the very
  fixture widened for it. Under `figures: sectioned` both looks show **Table 1.1**,
  **Table 1.2**, **Figure 1.1**, **Table 2.1** — which is the §2 measurement reproduced —
  and **no heading carries a number**, which separates this phase from one that merely
  switched heading numbering on. **The headings still read as headings**, with the block
  spacing both looks set, which is what rejects the `it.body` shape §2 measured and
  refused.

  (2) **A cross-reference reads the new number.** `[](#tab:one)` becomes `#ref(<tab:one>)`,
  and §1's whole promise is that it reads what the caption reads. Under this key it must say
  **"Table 1.1"** and not "Table 1", read on the same fixture — which is why (1) specifies
  the name and the link rather than leaving (2) unreproducible.

  (3) **The heading anchors survive, asserted and not hoped.** This case exists because
  `mpdf-007` Phase 1 met its twin: `core/src/lib.rs:anchors_from` returns an **empty**
  vector when the walk's heading count and the compiled document's disagree, and it does so
  silently, taking `mpdf-003` Phase 6's scroll sync and `web/src/lib.rs:anchors` with it.
  This phase installs a `show heading.where(level: 1):` rule, and whether a `show` rule
  changes what `introspector.query(HeadingElem)` returns is invisible until a pane stops
  scrolling. So: the fixture with `figures: sectioned` returns a **non-empty** `anchors`
  from `core/src/lib.rs:md_to_pdf_with_anchors`, of length **3** — its two `#` and its one
  `##`.

  (4) **Both looks carry the parameter *and act on it*** — a needle pair per look over
  `core/tests/golden_test.rs:BUNDLED_TEMPLATES`, on the precedent `rules/pipeline.md`
  records for `equations`: "the parameter alone is satisfied by a look that takes it and
  ignores it". **The needles are named**: `figures` for the parameter and
  `counter(figure.where(kind:` for the rule, the second chosen because it is the one line
  no look can carry while ignoring the key.

  (5) **Inertness, as a byte comparison a second person can reproduce — not as an
  in-suite assertion, which cannot fail.** A test comparing "no key" against
  `figures: flat` proves nothing: `core/src/emit.rs:header` writes the *resolved* default
  on every call, so both emit identical Typst and therefore identical PDFs whatever the
  looks contain, and a sibling of
  `core/tests/golden_test.rs:the_two_forms_of_the_default_compile_to_the_same_bytes` would
  catch only a wrong default in `frontmatter.rs`. So the check is the one §2 ran: **compile
  the fixture on the tree before this phase, compile it again after with no `figures` key,
  and compare the PDF bytes.** They must be equal. An implementer who writes the three
  rules unconditionally passes (1) and fails here, which is the discrimination the
  in-suite form cannot make. **Both compiles are of the document with *no* `figures` key**,
  which is the only form the pre-phase tree can read at all — `figures: sectioned` is an
  unknown key there and `core/src/frontmatter.rs` refuses it by name, so the fixture as
  gate (1) defines it cannot be the input to the first compile. `mpdf-001` Phase 9 hit this
  wall first and recorded the answer, quoted by `mpdf-004` Phase 3 when it hit the same one
  — *"a golden pins emitter output and cannot pin a look, so the observable needs an
  artifact of its own"*.

  (6) **`figures: nonsense` is refused by name with its frontmatter line**, as `equations`
  is, and `cargo test --workspace` passes with the 26 goldens re-blessed on their
  `template.with` line **and nowhere else** — a change reaching any other line is the
  emitter having started to write numbering, which §2 refuses.
- **Close-out:** `rules/pipeline.md` — the frontmatter schema's eighth key, the look
  contract at **six** rather than five (three sentences say five), and the numbering
  section. `README.md` — `## Frontmatter` gains the key and its "A key outside the seven"
  sentence becomes eight; **`## Styling` states the contract in prose** — "let `template`
  take `title`, `author`, `columns`, `date` and `equations` … `md2pdf` names all five on
  every call" — so that is three edits there, not a clause. One push.

### Phase 8 — a heading may carry its number
*Produces the observable: yes — a PDF whose headings read **1 First**, **1.1 Background**
and **2 Second**, with a `###` between them carrying no number under a depth of `2`. It is
the first number this project has put on a heading; §1.2 records that both bundled looks
decline one today.*

**Drafted 2026-08-31**, on §2's depth decision above, and appended per §6.1 step 2. The
ordered test lands on step 2 and the steps above it are worked rather than skipped. **Step
0 — a decision, not only code:** §1.2 says heading numbering happens "if a look asks, and
both bundled looks currently decline", so this phase moves the asking to the document and
reverses a stated position rather than only adding code. **Step 1 — does it remove or
contradict shipped work? No, and the default is the whole reason.** `plain` is what a
document gets when it asks for nothing, measured byte-identical in §2 across all three
shapes, so Phase 7's `Table 1.1` and every unnumbered heading before it stand. The subject
is numbering the author selects and the look formats, which this spec has owned since
Phase 4 and widened in Phase 7, and its rollup is `done` rather than `abandoned` — so a
phase, not a spec.

- **Scope: one frontmatter key, one parameter per look, one rule, and the assertions it
  moves.**

  `core/src/frontmatter.rs` gains the **ninth key**, `headings`, taking `plain` — the
  default — and `1` through `6`, refusing anything else by name with its line. It takes
  `Equations`' and `Figures`' shape exactly — `ALL`, `name()`, `from_name`, `names()` —
  with **seven members rather than two**, so the refusal reads `key 'headings' takes plain
  or 1 or 2 or 3 or 4 or 5 or 6, not 'numbered'`. **`numbered` is deliberately not a
  name**, per §2; that error is what an author who guesses it meets, and it lists the way
  through.

  `core/assets/template.typ` and `core/assets/press-release.typ` each take it as a
  **seventh parameter** and carry §2's one rule **verbatim**, *replacing* the
  `set heading(numbering: …)` line Phase 7 wrote rather than joining it. **Both looks, not
  one** — §2's probe ran in `template.typ` alone, and a rule in one look with a parameter
  in both is precisely the silent half-ship gate (4) exists to catch.
  **The look contract moves from six to seven**, which is worth naming rather than
  discovering: `rules/pipeline.md` says six in three places, `README.md`'s `## Styling`
  states it in prose, and `core/src/emit.rs:header` names every parameter on every call, so
  a look missing the seventh fails the compile with an error naming neither the document
  nor the key.

  `core/src/emit.rs:header` passes it through. **No numbering format string reaches the
  emitter** — the `"1.1"` pattern and the cap comparison are both inside the look — which
  is the seam Phase 7 drew and gate (5) re-checks.

  **Three sets of assertions move with the seventh argument, and each is named here rather
  than met in the gate:**
  - **Every shipped golden changes on its `template.with` line** — all **28**, counted
    2026-08-31, each gaining a seventh argument. Phase 7 moved 26 on the sixth and argued
    why on `mpdf-004` Phase 3's precedent: a golden pins what a document compiles to, and a
    document carrying a seventh parameter genuinely compiles to that.
  - **`core/tests/golden_test.rs:absent_frontmatter_gets_every_default` carries the call
    line as a literal** and breaks on the seventh argument, as it broke on the fifth and
    again on the sixth. The ordinal is not restated; the count that matters is the 28 above
    and this assertion beside them.
  - **`core/tests/golden_test.rs:every_bundled_template_meets_the_call_contract` gains two
    needles**, on the precedent `rules/pipeline.md` records for `equations` and Phase 7
    followed for `figures`: "the parameter alone is satisfied by a look that takes it and
    ignores it". **The needles are named**: `headings` for the parameter and
    `int(headings)` for the rule, the second chosen because it is the one fragment no look
    can carry while ignoring the key. **`n.pos().len() <=` is deliberately not the
    needle**: a look that hardcoded its own depth carries it and never reads the key, so
    it checks the rule's shape where `int(headings)` checks that the key reaches it.

  **The new fixture takes a golden of its own**, making the tree **29**. It is a fixture
  like any other and the 28 above is the count *before* it.

  **`cli/src` and `app/src` are untouched**, on this spec's own standing argument.
- **Exit gate:** six cases. Two exist because other phases already paid for the lesson, and
  one is a comparison rather than an assertion because §2 measured that a golden cannot see
  this phase at all.

  (1) **The phase itself, read by eye, one PDF per look.** The fixture is specified,
  because gates (2) and (3) both need more than "two headings": **two `#` sections; under
  the first a `##`, then a `###`, then a second `##`; a captioned table under the first
  `#` named `{#tab:one}`, one under its first `##`, one under the second `#`;
  `figures: sectioned`; and a `[](#tab:one)` in prose.** Under `headings: 2` both looks
  show **`1 First`**, **`1.1 Background`**, **`Detail`** with no number,
  **`1.2 Second Background`** and **`2 Second`** — which is §2's measurement reproduced.
  **The `###` sits between the two `##` deliberately**: with it, the cap is checked *and*
  the level below it is checked to still advance, and a cap that silently stopped numbering
  everything after the first heading above it would pass a fixture that ended at the `###`.

  (2) **The two keys compose, on the one document.** The same fixture keeps Phase 7's
  numbers exactly — **`Table 1.1`**, **`Table 1.2`**, **`Table 2.1`** — and the reference
  `[](#tab:one)` reads **`Table 1.1`** and not `Table 1`. §2 measured that a real numbering
  function advances `counter(heading)` as Phase 7's `(..n) => none` did; a phase that got
  this wrong puts **`Table 0.1`** back on the page, which is the exact failure §2 opens
  with.

  (3) **The heading anchors survive, asserted and not hoped.** Phase 7 carries this case
  for the same reason and it is not inherited by having passed once:
  `core/src/lib.rs:anchors_from` returns an **empty** vector when the walk's heading count
  and the compiled document's disagree, and it does so silently, taking `mpdf-003` Phase 6's
  scroll sync and `web/src/lib.rs:anchors` with it. This phase changes what every heading
  *renders as*. So: the fixture under `headings: 2` returns a **non-empty** `anchors` from
  `core/src/lib.rs:md_to_pdf_with_anchors`, of length **5** — its two `#`, its two `##` and
  its one `###`.

  (4) **Both looks carry the parameter *and act on it*** — the needle pair named in the
  scope above, over `core/tests/golden_test.rs:BUNDLED_TEMPLATES`.

  (5) **Inertness, as a byte comparison a second person can reproduce — not as an in-suite
  assertion, which cannot fail.** `core/src/emit.rs:header` writes the *resolved* default
  on every call, so "no key" and `headings: plain` emit identical Typst and therefore
  identical PDFs whatever the looks contain. So the check is the one §2 ran: **compile §2's
  three fixtures on the tree before this phase, compile them again after with no `headings`
  key, and compare the PDF bytes.** They must be equal, and §2 records the **two** hashes those
  three fixtures were equal at — two and not three, because `flat` is the resolved
  default and the no-frontmatter document compiles to the flat one's bytes. An implementer who writes the rule unconditionally passes (1) and fails
  here, which is the discrimination the in-suite form cannot make. **All three compiles are
  of documents with no `headings` key**, which is the only form the pre-phase tree can read
  at all — `headings: 2` is an unknown key there and `core/src/frontmatter.rs` refuses it by
  name, so the fixture as (1) defines it cannot be the input to the first compile.
  `mpdf-001` Phase 9 hit this wall first and recorded the answer, quoted by `mpdf-004`
  Phase 3 and again by Phase 7 — *"a golden pins emitter output and cannot pin a look, so
  the observable needs an artifact of its own"*.

  (6) **`headings: numbered` and `headings: 7` are each refused by name with the
  frontmatter line**, listing the seven accepted values — the first because §2 predicts it
  is the commonest wrong guess and the second because it is the boundary — and
  `cargo test --workspace` passes with the 28 goldens re-blessed on their `template.with`
  line **and nowhere else**. A change reaching any other line is the emitter having started
  to write numbering, which §2 refuses.
- **Close-out:** `rules/pipeline.md` — the frontmatter schema's **ninth** key; the look
  contract at **seven** rather than six, which three sentences state (732, 812, 858); line
  732's "**Seven** of them reach the look" becomes eight in the same sentence that carries
  the six; **line 754 argues against this phase in as many words** — "a per-chapter figure
  restart without a prefix is `figures`' third name, **not a ninth key**" — which the tree
  now falsifies, so it is corrected rather than left standing; the numbering section; and
  **`max_lines` moves**, the file sitting at 955 of 960 before a ninth key, a seventh
  parameter and a `headings` passage are added to it.

  `README.md` — `## Frontmatter`'s "eight keys" becomes nine and its block gains the key;
  **the `figures` paragraph's "The headings themselves stay unnumbered" is made false by
  this phase** and is the line a reader catches first; "A key outside the eight" becomes
  nine and its name-set list gains `headings`; and **`## Styling` carries two sentences
  that move, not one** — the contract prose "`md2pdf` names all six on every call", and
  "what `equations` and `figures` are: the two questions a look cannot answer on its own",
  which becomes three.

  `web/index.html` — line 416's "**Seven** frontmatter keys decide the look" becomes
  eight, on `mpdf-007` Phase 4's precedent, which added line 477's "An eighth frontmatter
  key names a bibliography" in the phase that added that key. `rules/web-demo.md` covers
  that list, and `core/tests/page_examples_test.rs` compiles the page's examples while
  asserting nothing about the count — so nothing catches this but the close-out.

  **`samples/showcase/` is deliberately not changed, and that is a call rather than an
  omission.** `README.md`'s "under all eight frontmatter keys" and
  `samples/showcase/README.md`'s "all eight frontmatter keys" are **reworded to eight of
  the nine**, and the ninth key is *not* added to the showcase: adding it shifts the
  master's ten-line frontmatter by one line and breaks
  `app/src/preview.rs:the_anchors_are_the_headings_of_whichever_file_the_pane_holds`,
  which pins the master's own headings at `[12, 27, 54]` — a `cargo test --workspace`
  failure that gate (6) forbids, in the one file this phase says it does not touch. OQ-17
  carries the showcase forward. One push.

### Phase 9 — a listing sits off the margin
*Produces the observable: yes — a PDF whose block code stands 2em off the edge the prose
stands on, captioned and uncaptioned alike, with a listing's caption on the code's edge
rather than the page's.*

**Drafted 2026-08-31**, on §2's inset decision above, and appended per §6.1 step 2. The
ordered test lands on step 2 and the steps above it are worked rather than skipped.

- **Step 0 — a decision, not only code?** Yes. Phase 6 resolved that a captioned listing
  "returns to the position its uncaptioned twin holds", and both `rules/pipeline.md` and
  `README.md` state that position as the left edge. This moves it.
- **Step 1 — does it remove or contradict shipped work? No, and the measurement is what says
  so rather than the intent.** Phase 6's rule stays and is still load-bearing: §2 records that
  removing it while this phase's rules stand puts a captioned listing back in the centre at
  column 16 while its uncaptioned twin sits at column 4. What this phase moves is the *shared*
  edge, which leaves Phase 6's property — the two twins agree — exactly as Phase 6 left it,
  and §2 carries the dated note on the section whose heading stops being literally true.
  **The `mpdf-004` Phase 3 property Phase 6 bent is bent again, in the same direction and for
  a weaker reason**, and Phase 6's three bounds are inherited rather than re-argued — with one
  honestly widened: the blast radius here is every document that contains a block of code, not
  only one that captions it, which is why gate (5) measures the sample this spec has always
  measured.
- **Step 2 — the subject.** Where a listing sits, which this spec has owned since Phase 6, and
  whose rollup is `done` rather than `abandoned`. So a phase, not a spec.

- **Scope: two rules per look, and nothing else.**

  `core/assets/template.typ` and `core/assets/press-release.typ` each gain

  ```typst
  show raw.where(block: true): set block(inset: (left: 2em))
  show figure.caption.where(kind: raw): it => pad(left: 2em, it)
  ```

  and each **keeps** `show figure.where(kind: raw): set align(left)`. **The inset is on `raw`
  and not on the figure**, per §2: a figure rule reaches only a captioned listing and
  reintroduces the defect Phase 6 removed.

  **No `core/src` file changes, no golden moves, and the look contract stays at seven.** Both
  rules reach Typst elements the emitter already emits, the way both looks already reach
  `raw`, `table.cell` and `figure.caption` — the mechanism OQ-3 settled in Phase 1 and every
  look-only phase since has used. `cli/src` and `app/src` are untouched.

  **One shipped test is repaired rather than only added to**, and gate (3) carries the
  argument: `core/tests/golden_test.rs:every_bundled_template_places_a_listing`'s needle has
  been satisfiable by Phase 7's counter reset since Phase 7 shipped, so it no longer pins the
  rule this phase's step-1 argument depends on.

  **`samples/showcase/sections/figures.md` is in scope**, and it is the one document in the
  corpus that states the edge in its own prose: "both bundled looks send a captioned listing
  back to the left edge that its uncaptioned twin stands on". The twin half stays true and the
  edge half does not.

- **Exit gate:** five cases. Two of them exist only because §2 measured a wrong implementation
  that passes the other three.

  (1) **The phase itself, read by eye, one PDF per look**, over a document carrying every
  shape a listing takes: an uncaptioned block, a captioned one, a group of two listings, a
  mixed group in each order, a block in a list item and a block in a block quote. Both looks
  put block code 2em off the prose, with a listing's caption on the code's edge.

  (2) **The twin property, as the equality Phase 6 was written for.** In that same document,
  in one `pdftotext -layout` run, and in both looks, the uncaptioned block and the captioned
  listing sit on the **same** left edge. **Read within one run and one document**, per §2:
  the tool re-grids per document, so a column from one probe means nothing against a column
  from another, and where the two differ by exactly one, confirm against the rendered page
  rather than the grid — §2 records the configuration where identical edges reported as 4 and
  5. **Confirming against the page is gate (1)'s by-eye read on that same PDF**, not a second
  instrument. **This is the case an implementer who insets the figure fails**, and it is the only case
  that fails them: both figure-level spellings were measured moving the captioned listing
  while leaving its uncaptioned twin at the margin, and every other case here accepts them.

  (3) **Phase 6's rule is still there and still doing work — and the test that was supposed
  to say so cannot, which this phase repairs.**
  `core/tests/golden_test.rs:every_bundled_template_places_a_listing` asserts the needle
  `figure.where(kind: raw)`, and its own doc comment calls that "the first `.where(kind: …)`
  rule either look carries". **That stopped being true at Phase 7**, whose counter reset
  writes `counter(figure.where(kind: raw)).update(0)` into both looks — so the phrase now
  occurs **twice** in each file and the test passes with Phase 6's `set align(left)` deleted
  outright. It does not pin the rule at all. So this phase narrows the needle to
  **`figure.where(kind: raw): set align(left)`**, the whole rule rather than its selector,
  and corrects the doc comment's "first" claim. **That is a repair to shipped work and is in
  scope deliberately**: the gate leans on this assertion, an assertion that cannot fail is
  not one, and the alternative — a gate citing a test it has just been shown does not hold —
  is worse than the one-string edit. The alignment's *direction* stays off the needle for the
  reason Phase 6 gave; what is added is that the rule is a `show` rule at all. Even repaired
  the test is a needle over source, so it would pass a look carrying the rule and an inset
  that defeated it — which is what (1) and (2) are for.

  (4) **Both looks carry both new rules**, by needles over
  `core/tests/golden_test.rs:BUNDLED_TEMPLATES`. **The needles are `raw.where(block: true)`
  and `figure.caption.where(kind: raw)`**, and **the 2em is deliberately not a needle** — the
  value is each look's own call, on the precedent this file already records for an equation's
  format, a group's gutter and a caption's separator. **A test of its own rather than an
  extension of `every_bundled_template_places_a_listing`**, whose name is about where a
  listing is *aligned*; hanging an inset off it would leave a test whose name had stopped
  describing it, which is the argument Phase 1 gate (6) and Phase 5 gate (8) each made.

  (5) **`cargo test --workspace` passes with no golden re-blessed and no `core/src` file
  touched** — `git diff --stat` naming the two `.typ` files, the new test, and the close-out's
  prose, and nothing else. A golden that moved would be the emitter having started to write an
  inset, which §2's seam refuses. **The one shipped assertion in the blast radius is named:**
  `core/tests/golden_test.rs:the_articles_last_heading_is_not_on_the_first_page` pins
  pagination over `samples/article.md`, which carries a fenced block *and* an indented one,
  and an inset changes the width both set in. Measured 2026-08-31 with both rules installed in
  both looks: the whole workspace suite passes, this case included.

- **Close-out:** `rules/pipeline.md` — **six claims and not the three a draft of this line
  counted**, on the standard Phase 6 set when it counted its own three explicitly. The
  listing sentence, "both looks send one back to the left edge, caption and all", which
  becomes an edge 2em off the prose's; the needle list, which gains two and has one narrowed;
  the count of rules each look carries over a `figure`; **the uncaptioned-wrap argument**,
  which says "`figure` centres its body where a bare block sits flush left" — Phase 6
  qualified that clause rather than dropping it, and a bare block is no longer flush left
  either; **"Both bundled looks do so exactly once, over a listing's alignment"**, which
  becomes twice; and **"The fifth is the only `.where(kind: …)` *rule* in either look"**,
  which `show figure.caption.where(kind: raw)` makes false and which is named here rather
  than left to the rule-count clause it shares a paragraph with.
  `README.md` — `## Styling`'s "the left edge a captioned code block sits on".
  `samples/showcase/sections/figures.md` — the prose the scope names.

  **And one free line in the file the phase is already editing**, folded at convergence from
  round 3's courtesy note. `core/tests/golden_test.rs:BUNDLED_TEMPLATES`' doc comment says
  "**Four** tests read these"; five do today and six will after gate (4). It is pre-existing
  staleness this phase does not create, and it is corrected because the implementer is in
  that header anyway. **The same sentence carries a second hazard worth fixing with it**: it
  names "the three **Phase 9** cases", meaning `mpdf-001`'s Phase 9, in a file this spec's
  own Phase 9 is editing. The spec id goes in.
  **`samples/showcase/` moves on the page and that is the point**, and nothing pins its
  pagination. One push.

  **WIDENED 2026-08-31, on shipping: the six `rules/pipeline.md` claims were all six, and
  two files outside that list state the edge as well.** The count above is confirmed rather
  than corrected — every one of the six was found and moved. What the close-out did not
  name is `web/index.html`, whose captioned-listing row reads "set to the left edge" about
  a PDF `rules/web-demo.md` records as *the PDF the CLI writes*, so these two rules move
  what that sentence describes; and
  `core/tests/golden_test.rs:an_uncaptioned_table_and_code_block_are_not_wrapped`'s doc
  comment, which carries the uncaptioned-wrap argument's "a bare block sits flush left" in
  the one file this phase was already editing — Phase 6 qualified that clause in
  `rules/pipeline.md` and left this copy alone. Both are qualified rather than dropped, on
  Phase 6's own ground: the counter half of the argument carries the decision by itself.
  The sibling comment on `an_uncaptioned_standalone_image_is_not_wrapped` is about an
  *image* and stays true as written. Recorded because the close-out's list is the thing a
  later phase re-derives, and a list that was short once is worth saying so.

  **The showcase's pagination was measured rather than assumed**, since the close-out
  asserts nothing pins it: `samples/showcase/showcase.md` compiles to **6 pages** before and
  after, and `samples/article.md` to **3** — which also leaves
  `tests/gates/mpdf-009-phase5.js`'s hand-run `k.length === 6` standing, a check outside
  `cargo test` that no gate here would have caught.

### Phase 10 — the abstract a paper opens with

*Produces the observable: yes — a PDF whose first page carries an abstract set across the
full page width above two columns of body, which the dialect cannot express today at all.
Like Phase 5's, the observable is a shape rather than a treatment: no markdown in this
dialect can currently ask for a block that is not a section, not a figure, and not body.*

**Drafted 2026-08-31**, on §2's corrected fenced-div bullet and one measurement taken for it,
and appended per §6.1 step 2. The ordered test lands on step 2 and the steps above it are
worked rather than skipped.

- **Step 0 — a decision, not only code?** Yes. §2's Phase 5 bullet decided that **the dialect
  does not read the word on an opener**. This reads one. That is a decision changing, not a
  bug being fixed.
- **Step 1 — does it remove or contradict shipped work?** **It narrows a shipped rule, and
  nothing built is un-built** — the distinction `mpdf-001` Phase 12 drew for exactly this
  shape, one document over, the same week. Every figure group in the corpus keeps working:
  `::: table`, `::: figure` and every other word stay the author's convention and stay unread,
  and the census finds no document using `::: abstract` for anything. **The prose is the part
  that is now actively misleading, and it is corrected in place** rather than in a sibling
  file the reader never reaches — §6.1's third sub-case, and §2 carries two dated blocks: the
  opener-word decision, and the `: `-line decision this phase also narrows.

  **The precedent is not quite symmetric, and round 1 was right to say so.** `mpdf-001` Phase
  12 narrowed a **refusal**, which cannot break a document that compiles today; this narrows a
  **permission**, which can. Nothing but a repo-local census stands between this phase and a
  document that opened a two-image group `::: abstract`, and a census speaks only for this
  repository. That is a real difference in kind and it is what the census is load-bearing for —
  it is not a weaker version of Phase 12's argument, it is a different one that happens to
  land the same way.
- **Step 2 — the subject.** **The `:::` delimiter, which this spec invented in Phase 5 and
  which no other spec has standing over.** The tension is worth stating because a reader will
  feel it: this spec is named *captions-and-references*, and an abstract has neither. What
  decides it is that the phase's whole substance is an amendment to a Phase 5 rule — the word
  on an opener — and splitting the amendment from the phase would put two documents on one
  construct, which is the sprawl §6.1 opens by forbidding. `mpdf-001` was weighed and loses:
  it owns the frontmatter schema and the title block, and this phase adds no key and changes
  no template argument.

  **OQ-15 says "a shared carrier is not a shared subject", and round 1 was right that a draft
  of this bullet argued past it.** That question records that a `:::` *feature* taken up later
  "is a spec of its own rather than a phase here", and it is not overruled: the line it draws
  is between a feature **carried on** the delimiter — OQ-15's arrangement and nesting, which
  add a capability to groups — and an amendment to **the delimiter's own dispatch**, which is
  what this phase is. Phase 10 changes which construct a paragraph opens; it adds nothing to
  what a group can do. A later `::: columns` that laid out its members would be OQ-15's case
  and would take its own spec.
- **Step 3 is not reached.** OQ-20 records why the abstract is not designed as one kind under
  a reserved front-matter framework: a namespace with one member is a guess about the second.

- **Scope: one reserved word, one buffered block, one exported function per look.**

  **`::: abstract` opens an abstract and a bare `:::` closes it**, on Phase 5's delimiter and
  its whole-paragraph rule unchanged. **Two things it does not inherit unchanged**, corrected
  here because a draft's summary promised the reuse plan the refusals then abandoned:
  `core/src/emit.rs:Walk::unclosed` gains a second literal rather than reusing its first
  (refusal 8), and the frame rule gains a condition `escaped_frame` does not carry
  (refusal 3). `core/src/emit.rs:group_marker`
  stops discarding the word and returns it, and the opener arm in the walk dispatches on a
  **one-element set** of reserved words rather than on a branch, so OQ-20's second word is a
  second entry rather than a second mechanism.

  **The abstract is not a figure and takes none of a figure's machinery.** No caption, no
  `{#name}`, no number, no `#ref`, no counter — so nothing in Phases 1–4 or 7 sees it, and
  `figures: sectioned` cannot be perturbed by it. `core/src/emit.rs:close_group` gains a
  sibling rather than a branch: the abstract's closer truncates back to the opener's `start`
  exactly as a group's does and writes `#abstract[…]` over the prose the walk already emitted
  between the two delimiters. `Group.start` is recorded *after* `Start(Tag::Paragraph)` pushed
  its `'\n'`, so the span the closer wraps opens and closes with separator newlines — §2 called
  that "the one detail an implementer will otherwise rediscover" for `splice_caption`, and this
  sibling inherits it. **That reuse is the reason this is small** — the buffered
  content is already translated body, so emphasis, inline code and a hard break inside an
  abstract cost nothing and are not separately specified.

  **The abstract must be the first block of the document, and body content above it is an
  error naming its line.** This is the rule that keeps the float honest. Both looks want to
  lift the block out of the column grid, so source order and page order would otherwise
  disagree — an abstract written at the end appearing at the top is the silent re-layout §2
  refuses. Requiring it first makes the two orders the same and costs an author nothing,
  since an abstract written anywhere else is a mistake in every venue.

  **In a multi-file document "first" is first in the joined stream**, `mpdf-008` having
  joined before the walk begins, so an abstract may live in its own section file and the
  refusal names that file and its line like every other. **Measured 2026-08-31**: a `:::`
  group opened *and* closed wholly inside a named section file compiles today, so the
  delimiter needs nothing from this phase to survive the join.

  **The import is conditional, and that is what keeps every shipped golden still.**
  `core/src/emit.rs:header` writes `#import "<look>": template, divider` today and would
  write `template, divider, abstract` only for a document that has one — the shape the math
  prelude already takes in that same function, and for the identical stated reason: it is
  what keeps the prelude out of every golden that names no formula. **The shape is shared and
  the spelling is not**, which round 1 asked be said: the prelude is a *separate* conditional
  `#import` line, where this is a conditionally widened name list on the look's own import.
  What carries over is the `bool` reaching `header` from the walk, which round 1 confirmed is
  available at the call site — `header(&walk.front, walk.math)` runs after the walk. **So no shipped golden
  file moves**, and the phase avoids `mpdf-001` Phase 3's thirty-file import sweep entirely.

  **The call contract stays at eight arguments.** The abstract crosses as an exported
  *function* beside `divider`, not as a ninth parameter — `mpdf-001` Phase 11 recorded that
  changing the shape a look is called with is the expensive kind of change, and this needs
  none of it. `core/tests/golden_test.rs:every_bundled_template_meets_the_call_contract` is a
  needle list run over both bundled looks, and it already carries `#let divider(` beside
  `#let template(` and the eight argument names — read 2026-08-31 rather than recalled — so
  what it gains is **one needle**, `#let abstract(`, and nothing about its shape changes.

  **Both looks render it and neither refuses it**, because a look refusing content the author
  wrote is the vanishing §2 forbids, and because a document that changes `template` must not
  stop compiling. Each answers the typography for itself, which is the rule already governing
  affiliations. **The article look**: `place(top + center, scope: "parent", float: true)`,
  a centred bold label reading `Abstract`, the body set smaller and narrower than the page.
  **The press release**: a standfirst under the masthead rule — no label, since a press
  release has no abstract and does have a lede, and the label is the look's to withhold.

  **The label is styled text and never a `heading` element, and this is the phase's sharpest
  trap rather than a style note.** `core/src/lib.rs:anchors_from` returns an **empty vector**
  on any mismatch between the headings the walk counted and the headings the compiled document
  carries — silently, by design — so a look spelling the label `heading(level: 1)` typesets one
  heading `core` never saw and **withdraws every anchor in the document**, taking the desktop
  pane's scroll sync with it and leaving nothing on the page to show for it. It would also take
  a section number under `headings: N` and restart every counter under `figures: sectioned`,
  which is the same defect this phase refuses a heading-shaped abstract to avoid, re-entered
  through the look. **`core/assets/template.typ` already records this trap and already chose
  styled text for it** — the `show bibliography` rule's "References" label, which sits *inside*
  `#let template`, where `#let abstract` goes beside the file's `#let divider` export. Round 2 corrected a draft that put the two three lines apart
  and would have sent an implementer to the wrong end of the file. Round 1 built the wrong look and measured
  exactly this: `1 Abstract`, `2 Introduction`, `Table 2.1`, and no anchors. Both looks
  therefore set the label with `text()`, and gate (5) is what sees it.

  **The label is the look's and the author writes none**, so nothing an author typed can fail
  to reach the page. That is the whole reason the block carries no heading: a `# Summary` the
  look re-titled to *Abstract* would be the silent flattening the dialect exists to refuse,
  and a `# Summary` the look kept would be a section — numbered by `headings`, and restarting
  every counter under `figures: sectioned`. **Measured 2026-08-31 through the shipped
  pipeline**: a document whose first heading is the abstract sets `1 Abstract`, `2
  Introduction`, and its first table reads **Table 2.1** where the author's first table should
  read 1.1. Suppressing that needs three exceptions in two look files, which is one rule in
  two places. A delimiter is not a heading and none of it arises.

  **The two floats stack rather than collide, measured rather than assumed**, by injecting a
  probe into `core/assets/template.typ` and compiling through the CLI, then reverting — the
  technique §2's own bullets used. On `tests/fixtures/authors.md`, two columns: the title
  block occupies y **66.60–153.22** — round 1 corrected a draft that read 142, which is the
  *top* of the date line rather than the bottom of the block — the abstract y **164.30–251.38**,
  and the body heading begins at y **261.70**, in source order with no overlap.

  **Round 1 re-measured this at the shape that ships and it holds there too**, which the
  draft's own probe had not tested: the numbers above are from `#abstract[…]` issued from the
  document body after the show line, not from a float injected into the look's own body. The
  two differ in where the call stands, and only the shipped shape settles the question. The probe block measures **362.8pt** wide against a body
  column's **217.7pt**, so a parent-scoped float genuinely spans — the first being 80% of this
  look's **453.54pt** text width and the second that width less the gutter, halved, so both are
  derivable rather than literals a second person has to take on trust. **The single-column case is
  deliberately not claimed** — the measurement was taken on a two-column article, and gate (6)
  reads it rather than this paragraph asserting it.

  **The bare `:::` dispatch becomes three-state, and that is stated because round 1 found the
  draft silent on it.** Today `(false, Marker::Bare)` *opens* a group — `Marker`'s own doc
  comment says so. With an abstract open and the group slot empty, a bare `:::` must **close
  the abstract**, so the arm reads the abstract slot before it falls through to opening a
  group. Neither `group_marker` returning the word nor the reserved-word set says this.

  **Eight refusals, each naming the author's line**, per §2's rule. Round 1 raised the count
  from six: two were missing and one was under-specified.

  1. **A second `::: abstract` in one document.**
  2. **An abstract that is not the first block.** The two overlap — once the first abstract
     closes, its `#abstract[…]` stands in the buffer, so a second opener fails the first-block
     test too — so **(1) is tested before (2)**, or gate (3)'s two rows collapse to one string.
     **(3) is tested before (2) for the same reason**, since a `- ::: abstract` after body prose
     satisfies both; the order across the three is (1), then (3), then (2). **The ordering is
     for message quality and the gate does not rest on it** — round 3's correction: (2) and (3)
     may well share one `construct` string, at which point the order is unobservable, and what
     discriminates the rows is that a wrong implementation fails them **by compiling**.
  3. **An abstract opened in a frame or a walk of its own** — inside a list item, inside a
     block quote, or **inside a footnote definition**. The title is deliberately not "anywhere
     but the first block", which would read as a superset of (2) rather than the disjoint case
     it is. The test is **three conditions
     and not two**: no content emitted, `bufs.len() == 1`, **and `Mode::Document`**.

     The first two are round 1's catch — a list item or a quote opens a *fresh* buffer frame, so
     `top(bufs)` is empty and a content-only test reads it as first, on the frame reasoning
     Phase 5 already applies through `core/src/emit.rs:escaped_frame`. **The third is round 2's,
     and it is the round-1 fix defeating itself**: `core/src/emit.rs:collect_definitions` runs
     every footnote definition through a **fresh `Walk::new()`**, so inside one `top(bufs)` is
     empty *and* `bufs.len() == 1`, and the two-condition test written to close the frame hole
     admits the definition hole. An abstract there would emit `#abstract[…]` inside
     `#footnote[…]`, which the look then hoists to the top of the page — precisely the
     source-order/page-order divergence this refusal exists to prevent. Two of the three round-1
     lenses found it independently, and neither the eight refusals nor gate (3)'s rows covered
     it as written.

     **The condition costs no plumbing**, which is why it is a clause rather than a phase of its
     own: `step` is already handed `Mode::Definition` at `core/src/emit.rs:collect_definitions`'
     call site and already matches on it for the footnote-reference refusal.

     **Refusing beats propagating, and the alternative is named because it is the one an
     implementer will reach for.** A definition's content really can carry a construct the
     header must know about — `walk.math` is lifted onto `Body` and ORed back at the reference
     arm, `*math |= body.math`, which is how the prelude survives a formula written only in a
     footnote. An abstract flag could ride the same path. It should not: an abstract inside a
     footnote is nonsense in every venue, and the propagation would make a document's *import
     line* depend on whether a footnote was referenced. Left unrefused **and** unpropagated it
     is worse than either — `#abstract[…]` reaching the compile with no `abstract` in the import
     list, which fails on a Typst identifier the author never wrote, the labelless failure §2
     forbids.
  4. **A block inside an abstract that is not a paragraph** — and **a standalone image is
     refused with them, though it *is* a paragraph at the event level.** Round 1's catch, and
     the one that would otherwise have contradicted this phase's own "takes none of a figure's
     machinery": `core/src/emit.rs:step`'s `standalone` test sees `Start(Paragraph)`, image,
     `End(Paragraph)`, so an image inside an abstract would set a live `Figure`, and a `: `
     line after it would splice a `#figure(image(…), caption: […])` **inside the float**. The
     refusal names the image rather than the paragraph rule catching it by accident.
  5. **A display equation or a citation inside an abstract.** Both are *inline* events inside a
     paragraph, so (4) does not reach them — round 1's catch, and OQ-19 carries the corrected
     reasoning. A numbered equation would otherwise consume `math.equation`'s counter from
     inside a float, and a citation would reach `core/src/emit.rs:check_citations` from a
     position no reference list is guaranteed to follow.
  6. **An empty abstract**, which would otherwise set a label over nothing.
  7. **A `: ` line inside an abstract**, which this construct has nowhere to put. §2's dated
     note carries why this is new code rather than a correction of group behaviour.
  8. **An abstract never closed.** **`core/src/emit.rs:Walk::unclosed` gains a second literal
     rather than reusing its first**, which reads *"figure group the document never closes"* and
     would tell an author who wrote `::: abstract` about a figure group. All three lenses raised
     this, and it is the same §2 rule that moves the message below — a refusal that names a
     construct the author did not write is the defect, wherever it sits.
     `core/src/emit.rs:escaped_frame` carries the same literal for the frame case and moves with
     it.

  **A ninth message moves rather than being added**, and it covers **three** pairings rather
  than the two a draft named: the `(true, Marker::Word)` arm reads *"figure group inside a
  figure group"*, which is wrong for an `::: abstract` inside a group, for a `::: table` inside
  an abstract, and for an `::: abstract` inside an abstract — the third being round 1's catch,
  and it belongs to this message rather than to refusal (1), since what the author nested is
  what the sentence has to name.

  **`core/src/frontmatter.rs` is untouched, and so are `cli/src` and `app/src`.** No key, no
  schema change, no CLI flag.

- **Exit gate:** eight cases. **Round 1 rewrote the fixture and two of them**, because the
  fixture as drafted could not reach the failure the scope had itself measured, and one case
  was falsified by a correct build.

  **The fixture is written out rather than described**, on `mpdf-001` Phase 10's rule that a
  second person reproduces a probe rather than inventing it. `tests/fixtures/abstract.md`
  carries `title: A Paper With An Abstract`, `author: Iva Po`, **`figures: sectioned`** and
  **`headings: 2`**, then a `::: abstract` block of **two** paragraphs — two rather than one,
  because a single paragraph cannot show that the block collects more than the first — then one
  `#` heading, one short paragraph, and **one captioned table**.

  **The two numbering keys and the table are not decoration, and a draft of this phase omitted
  them.** They are what make gate (5) able to see the defect the scope measured: with
  no `figures: sectioned` and no table in the document, a look spelling the label as a
  `heading` passes every case here while setting `Table 2.1` and withdrawing every anchor.

  **Both abstract paragraphs run long enough to fill the float's measure** — at least three
  typeset lines each at 9pt across 362.8pt. Round 1's catch: two paragraphs of ordinary short
  sentences produce no line box wider than a body column at all, so a correct build fails gate
  (6). This is the property `mpdf-001` Phase 10 specified for its own fixture ("a title long
  enough to wrap in the press-release look at 20pt") and the draft of this one did not.

  (1) **The fixture matches a checked-in golden and compiles.** `tests/golden/abstract.typ`
  pins the emitted `#abstract[…]` and the widened import line, and `md_to_pdf` returns bytes
  starting `%PDF`. The golden is the right instrument here where `mpdf-001` Phase 12's was
  not: this phase changes the whole shape of a document's source, not one argument of one call.

  (2) **No shipped golden file moves.** All thirty existing goldens are byte-identical, which
  is what says the import stayed conditional. This is the case that fails an implementation
  widening the import unconditionally, and it is cheap — the suite already reads every one.

  (3) **Every refusal fires and names its line**, as one table over `Error::UnsupportedConstruct`
  asserting `location` and `construct` — **on `core/tests/golden_test.rs`' shape and not
  `messages_test.rs`'**, which round 1 corrected: the latter asserts whole `Display` sentences,
  and destructuring `location` and `construct` is what the existing group-refusal assertions in
  the former do. **Fourteen rows**: the eight refusals, plus two more for refusal 3, plus one
  more for refusal 2, plus the three pairings the ninth message covers. Round 3 caught this
  sentence carrying two totals and neither of them right — the third round running in which a
  count in this phase moved without its sentence following, which is why the arithmetic is
  spelled out rather than summarised.

  **Refusal 3 takes three rows** — a list item, a block quote and a **footnote definition** —
  and the reason is not that its three conditions fail independently, which round 3 corrected:
  the first two rows both fail `bufs.len() == 1` and only the third exercises `Mode::Document`.
  The rows are right because **a test carrying only the first two conditions passes the third
  row by compiling**, which is the strongest discrimination available and does not depend on
  what literal the implementer chose.

  **The footnote row's definition must be cited.** `core/src/emit.rs:Notes::enter` refuses an
  uncited definition with its own message *before* it reaches the stored error, so a row whose
  `[^1]` is never referenced asserts the wrong string. It is the one detail a second person
  writing that row will hit, and it is recorded rather than left to be rediscovered.

  **The not-first-block row is asserted twice** — once with a paragraph above the abstract, once
  with a `#` heading above it. **Round 1 falsified the reason a draft gave** and the row stays
  anyway: the draft said an emitted-text check would pass one and fail the other, but `step`'s
  heading arm pushes its `'\n'`, `=`s and space at `Start`, so a text check catches both. The
  rows are kept because they are free and because the *frame* row (refusal 3) is the one that
  actually discriminates, not because the two body rows differ.

  (4) **The abstract reaches the page in both looks**, one `pdftotext` run per look over the
  fixture, the press-release copy made by the `template: press-release` substitution Phase 9
  of `mpdf-001` spelled out. Each dump carries both paragraphs' text above the body heading,
  and the article's carries the label `Abstract` where the press release's does not.

  (5) **The abstract acquires no number and withdraws no anchor**, which is the case the
  scope's own measurement demanded and a draft of this gate did not carry. Over
  `tests/fixtures/abstract.md`: the captioned table reads **`Table 1.1`** and not `Table 2.1`,
  its `#` heading reads **`1`** and not `2`, and `core/src/lib.rs:anchors_from` returns a
  **non-empty** list. **This is the case that fails a look spelling the label as a `heading`**,
  which round 1 built and measured failing all three at once — and which every other case here
  passes, gate (4) included, since the string `Abstract` is on the page either way.

  (6) **The article's abstract spans wider than a column, and the single-column case is read
  rather than assumed.** One `pdftotext -bbox` run over the two-column default: **the widest
  abstract line box exceeds the widest body line box** — 362.8pt against 217.7pt. **Round 1
  falsified the draft's "the abstract's line boxes are wider than a body line's"**: on a
  correct build a five-line abstract measures 362.83, 362.83, 71.29, 362.83 and 205.37, so two
  of five are narrower and the universal reading fails a correct implementation. Widest against
  widest is the assertion, and the fixture's long paragraphs are what keep it meaningful. A
  second run over the same fixture carrying `columns: 1` asserts only that it compiles and that
  both paragraphs reach the page, since with one column there is nothing to span.

  (7) **An abstract in its own file works.** A multi-file document at
  `tests/fixtures/abstract_sections.md`, whose master carries the frontmatter and names
  `sections/abstract.md` first and `sections/intro.md` second and carries no body of its own,
  compiling to a PDF whose dump carries the abstract above the body. This is the case the whole
  design was asked for, the one no single-file fixture can state, and the one that fails a
  first-block test written against the master rather than against the joined stream.

  (8) **`cargo test --workspace` passes and `spec-lint` exits zero with no error**, the second
  because `cargo test` does not run it and this phase's close-out raises a rule's line cap.
  **The one warning it prints is inherited and is named here so an implementer does not chase
  it**: `rules/desktop-geometry.md` carries `RULE_SOURCES_WITHOUT_GENERATED`, pre-existing and
  untouched.

  **One shipped assertion moves and is named rather than discovered**, as this spec's phases
  each name theirs: the group-refusal row in `core/tests/golden_test.rs` expecting
  *"figure group inside a figure group"* for a `::: table` nested in a group changes with the
  ninth message. Gate (8) catches it, but the blast-radius list is what an implementer reads
  first.

- **Close-out.**

  **`rules/pipeline.md` owes a cap raise, and this phase says so rather than discovering it.**
  The file sits at **1080/1080 body lines against `max_lines: 1080`** — zero headroom,
  measured 2026-08-31 — where `mpdf-001` Phase 12 could record that none was owed. A new
  construct with eight refusals cannot land in zero lines, so the cap moves and the raise is
  part of the diff rather than a surprise at the gate.

  The passages, **five and not the four a draft named** — round 1 found the fifth: the dialect
  list of what the markdown may contain, and its count sentence at "Twenty-four things are
  supported"; the `:::` section, whose "the word on the opener is the author's convention and
  the dialect does not read it" is the same sentence §2 corrects and here is simply made true;
  the group-refusal count; the looks section, which gains what each does with an abstract; and
  **"Every look exports `template` and `divider`"**, which is the export *contract* rather than
  typography and which a third look must now also satisfy.

  **A sixth passage, from round 2**: the Math section's "**the block is written wherever the
  span sits**, and a paragraph holding one is split by it", which refusal 5 makes false inside
  an abstract. It is qualified rather than dropped — the sentence is still true of the
  mechanism it describes everywhere else in the dialect.

  **One count is deliberately left where it stands**, named because round 3 asked for the call
  either way: `rules/pipeline.md`'s "Two caption shapes are errors" does **not** move to three
  for refusal 7. A `: ` line inside an abstract is an `UnsupportedConstruct` about the
  *abstract*, documented in the `:::` section's own paragraph, not a third shape of caption —
  the same judgement that correctly leaves the citation channel's "Four things the channel
  refuses" alone.

  **`rules/web-demo.md` is a rules file and tracks the code**, so its "Twenty-three constructs
  are supported" moves. It is named because the out-of-scope argument below is about the demo
  *page* and does not reach a rule.

  `README.md`, **three sites and one correction to this list itself**. "What the markdown may
  contain". **"A word after the opener is yours, and `md2pdf` does not read it"** in
  `## Figures with more than one member` — the user-facing twin of the §2 sentence this phase
  corrects, which round 1 found missing from a draft of this close-out and which the phase
  makes flatly false. And that section's **"Eight things are errors"**, which the ninth message
  splits. **A draft named "the constructs table", which does not exist** — the file's only
  tables are two inside fenced examples and the looks table — so that pointer sent an
  implementer looking for nothing.

  **And a section of its own, which round 2 was right that a closed list of three corrections
  did not provide.** Phase 5 gave the group `## Figures with more than one member` with its own
  syntax example and its own "Eight things are errors" sentence; a construct with a syntax and
  eight refusals gets the same treatment, or the phase ships no user-facing documentation of
  its whole subject. **And "Try it" gains a fourth entry**, since it walks a reader through the
  showcase, `article.md` and `press-release.md` and would otherwise point at no sample carrying
  the construct this phase adds.

  **A sample, and deliberately not the showcase.** `samples/showcase/showcase.md` is the
  natural home and carries a trap that costs more than it is worth here:
  `app/src/preview.rs:the_anchors_are_the_headings_of_whichever_file_the_pane_holds` pins
  `[14, 29, 68]`, so any line added above the last of those puts `app/src` in a diff this
  phase says it does not touch. A new `samples/abstract.md` avoids it entirely, and the
  showcase can take one in a later pass that is willing to move the pin.

  **That skip does not dispose of the claims the skip makes false, and round 1 was right that
  a draft of this close-out left them standing.** Four user-facing documents assert the
  showcase uses *every* construct in the dialect — `README.md`'s bold "**`samples/showcase/` is
  one document that uses every construct in the dialect**", `samples/article.md`'s "uses every
  construct the dialect carries besides", `samples/showcase/README.md`'s "**every construct
  md2pdf supports**", and `samples/showcase/showcase.md`'s own copy of that sentence. All four
  go false the moment the dialect gains a construct the showcase does not carry. **Three are
  reworded to claim what stays true** — every construct *this document was written for*, or
  the plain "nearly every" — and the fourth, the showcase's own line at 16, sits **above the
  pinned line 68**, so its rewording must be line-count-neutral exactly as `mpdf-001` Phase 12's
  was. This is the corpus's recurring defect, and OQ-17 hit the same shape.

  **Four code sites state the old rule or the old contract, all in files the phase is already
  editing** — round 1 found them and a draft named none. `core/src/emit.rs:group_marker`'s doc
  comment says "The word after an opener is the author's convention and **the dialect does not
  read it**", which is false the moment the function stops discarding it. Both
  `core/assets/template.typ` and `core/assets/press-release.typ` state the third-look contract,
  and **they state it in different words** — round 2's catch, and the same trap this close-out
  fixed for "the constructs table": the literal "That is the contract a third look has to meet"
  exists **only** in `core/assets/template.typ`'s header comment, while `press-release.typ` says
  "the same eight the article look takes" and "every look exports it". Both need editing, since a third
  look must now also export `abstract`; an implementer grepping the quote would find only one. **`core/src/emit.rs:Marker`'s own doc comment is a fifth**, found in round 3 and
  quoted by this phase's own scope: it says `:::` is "the closer, and the opener where no group
  is open" and `::: word` is "an opener, and only ever an opener", both of which the three-state
  dispatch makes incomplete. And `core/tests/golden_test.rs`' group-refusal row carries
  the literal the ninth message moves, which gate (8)'s own blast-radius note names.

  **Two counts and one pagination assertion sit outside the files this phase edits, and are
  named rather than left for the gate.** `core/tests/messages_test.rs`' module doc says "Forty-
  three assertions in `golden_test.rs` … destructure the fields", and gate (3) adds thirteen
  more; the count already reads drifted and this phase pushes it further.
  `core/tests/golden_test.rs:the_articles_last_heading_is_not_on_the_first_page` reads
  `samples/article.md`, which this phase's "every construct" rewording edits — **Phase 5's own
  gate named that assertion for *not* touching the sample**, and this phase does touch it. The
  hand-run `tests/gates/mpdf-009-phase5.js` checks `k.length === 6` over the showcase, which
  Phase 9 named when it moved that file and which the line-count-neutral rewording must leave
  standing.

  **`web/index.html` is named as out of scope, and the gap it leaves is logged rather than
  waved through.** The demo page says what the dialect adds to markdown, and `mpdf-006`
  requires every claim on it to be a snippet the workspace suite compiles — so an abstract row
  is real work under another spec's gate, not a sentence this close-out can drop in. **What
  that argument does not reach is the page's count sentence**, "Twenty-three constructs are
  supported and twelve are shown here", which round 1 was right to separate: it is already one
  behind `rules/pipeline.md` and this phase puts it two behind. It is left for `mpdf-006` **as
  a logged gap with its line named**, per §6's "or the gap logged", rather than half-fixed here
  without the snippet that spec's gate requires.

  **`CLAUDE.md` and the status artifact: none needed**, the answer §3's reconciliation step
  asks for rather than an omission. The stanza's observable sentence is untouched — the PDF is
  still the PDF — and this repository keeps no status artifact.

  `specs/INDEX.md` and `rules/INDEX.md` regenerated, never hand-edited — this spec's rollup
  goes `done` → `partial` as the phase is appended and back to `done` when it lands. One push.

### Phase 11 — the keywords a paper is indexed by

*Produces the observable: yes — a PDF whose first page carries, under the abstract and above
the body, the terms the paper is indexed by, set the way its look sets a list of terms. Like
Phase 10's the observable is a shape rather than a treatment: no markdown in this dialect can
currently ask for a list of terms that is neither a bullet list nor body.*

**Drafted 2026-09-01**, on §2's separator decision and per §6.1 step 2. The ordered test lands
on step 2 and the steps above it are worked rather than skipped.

- **Step 0 — a decision, not only code?** Yes, and it is a decision this spec asked itself to
  make. OQ-20 recorded that the family question "becomes real at the second word, not the
  first"; this is the second word, so the phase both reserves it and answers the question. It
  also takes a design call the answer does not settle — that the **look** owns the separator
  between two terms — which §2 records and gate (5) reads.
- **Step 1 — does it remove or contradict shipped work?** **It narrows one shipped permission
  and widens one shipped refusal, and nothing built is un-built.**

  **The narrowing** is Phase 10's shape one word over, with the same load-bearing census.
  Measured 2026-09-01: `::: keywords` is a **legal figure-group opener today**, so
  `::: keywords` over two images with a caption compiles and reads *Figure 1*, and this phase
  changes what that document means. The narrower phrasing is the only true one — `::: keywords`
  over a *paragraph* is already `uncaptionable`'s refusal — and **the census says no document
  does either**: the string `keyword` appears nowhere in `tests/fixtures/`, `tests/golden/`,
  `samples/`, `README.md`, `rules/`, `web/index.html` or `core/assets/`, in any case.

  **The widening is the abstract's own first-block rule**, and round 1 was right that a draft
  of this step did not name it. §2's front-matter rule lets an abstract follow keywords, where
  today it must be the document's first block — so a document that errors today will compile.
  **That direction is the safe one** and is the argument OQ-19 and OQ-21 both run on: widening
  a refusal never moves a document that already compiles. What it does move is two statements
  of the old rule, and the close-out names both.

  **The precedent is Phase 10's and this is now a second instance rather than a first**, which
  is worth saying because a pattern of narrowing permissions on repo-local censuses is the
  thing that would eventually catch someone out. Nothing but the census stands between this
  phase and a document that opened a group `::: keywords`, and a census speaks only for this
  repository. Two such narrowings is where the corpus should start counting; OQ-20's resolution
  is what stops there being a third by configuration rather than by decision.
- **Step 2 — the subject.** **The `:::` delimiter's own dispatch**, which this spec invented in
  Phase 5 and which Phase 10 established is a phase here rather than a spec of its own. The
  distinction OQ-15 draws holds unchanged: this adds nothing to what a group can do and changes
  which construct a paragraph opens. `mpdf-001` was weighed and loses for the reason it lost at
  Phase 10, and harder — §2 measures that its frontmatter *cannot* carry this, so the key that
  would have made it `mpdf-001`'s subject is refused on evidence rather than on ownership.
- **Step 3 is not reached.** OQ-20 is resolved rather than deferred, and its answer is that the
  reserved words are a table and not a framework a later spec `extends`. So **`extends` stays
  `null`.**

- **Scope: one reserved word, one buffered paragraph split on `;`, one exported function per
  look.**

  **`::: keywords` opens the block and a bare `:::` closes it**, on Phase 5's delimiter and
  Phase 10's dispatch. **What is reused and what is edited is stated exactly, because a draft
  of this scope said "nothing about the marker or the dispatch is rewritten" and all three
  round-1 lenses read the code and found that false.** `core/src/emit.rs:group_marker` is
  untouched — it already returns the word. `core/src/emit.rs:RESERVED` becomes a two-entry
  table of word to construct, and the `:::` arm of `core/src/emit.rs:step` **gains a
  dimension**: its tuple carries a third open-slot state, a bare `:::` must close keywords, the
  five new nesting pairings become arms, and the local that names what is being opened becomes
  a lookup against the table rather than the hardcoded `"abstract"` it is today.
  `core/src/emit.rs:Marker`'s doc comment, which says a bare `:::` "closes whichever of the two
  is open", moves with it. **That is spending Phase 10's seam rather than reshaping it** — no
  construct's behaviour changes and no shipped message moves — and the distinction is what the
  earlier wording collapsed.

  **The block holds exactly one paragraph, of text and soft breaks only.** §2 records why the
  plain-text rule is closed rather than convenient, and names the hard break among what it
  refuses. OQ-21 carries the widening.

  **The terms cross as an array of content**, `#keywords(([a], [b], [c]))`, built with
  `core/src/emit.rs:typst_array` over the buffered region the walk already escaped — the
  caption's own mechanism, over several items instead of one. §2 carries the measurement that
  refuted the string-literal draft, and the rule an implementer needs is one sentence: **no
  escape runs in this phase at all.** `core/src/emit.rs:escape_into` has already run at the
  `Event::Text` arm, and running it again, or wrapping the result in quotes, is the defect
  gate (1) and gate (4) are built to catch.

  **The closer is `close_abstract`'s sibling and not its branch.** It truncates back to the
  opener's `start` and writes the call over the region, on the arithmetic §2 recorded for the
  abstract and `close_group` before it. What differs is only what it does with the region: the
  abstract wraps it, and this one reads it, splits it and discards it.

  **Where the two new guards sit is load-bearing and is stated, because a draft left it to be
  discovered at the gate.** The single-paragraph guard and the plain-text guard both run
  **below** the `:::` dispatch in `core/src/emit.rs:step`. Above it, a `::: table` written
  inside a keywords block would be refused as non-text rather than as
  `figure group inside keywords`, and five of gate (3)'s rows would assert the wrong string.
  **The second-paragraph half of that hazard is covered twice over and round 2 said so**: if
  refusal 5 counts `Start(Tag::Paragraph)`, which is the natural implementation, it fires
  regardless of where the guard sits — so gate (3)'s rule that a nesting row's opener stands
  first in the block is what actually makes those rows reachable, and this placement rule is
  what makes the *plain-text* guard correct. Both instructions are right under either
  implementation; only the reason overlaps.

  **The position rule is generalised rather than copied**, which is OQ-20's answer as code.
  Phase 10's first-block test asks whether the document body holds only newlines; a new `Walk`
  field records where the front matter ends, each front-matter closer advances it, and the test
  becomes whether the body holds only newlines *past* it. Phase 10's own refusal is then this
  same test with the field still at zero, so **every shipped refusal row and
  `tests/golden/abstract.typ` stand unchanged** — what changes is that an abstract may now
  follow keywords, which is step 1's widening and not a behaviour any existing case reads.

  **The import gains a fourth name, per construct rather than per phase.**
  `core/src/emit.rs:header` writes `template, divider`, adds `abstract` for a document that
  opened one, and adds `keywords` for a document that opened one — **two independent flags and
  not one**, which gate (2) reads in both directions.

  **Both looks render the terms and neither refuses them**, on Phase 10's rule that a look
  declining content the author wrote is the vanishing §2 forbids. Each answers the typography
  for itself. **The article look**: a parent-scoped float stacking after the abstract's, at the
  same 80% measure, a bold `Keywords` run-in, terms joined with a comma. **The press release**:
  the terms under the standfirst, in its own voice, with the label its own call.

  **The label is styled text and never a `heading`**, for the reason Phase 10 measured rather
  than a second time on trust: `core/src/lib.rs:anchors_from` returns an empty vector on any
  mismatch between the headings the walk counted and the headings the compiled document
  carries. Gate (6) is what sees it.

  **Two traps §2 records are the look author's, not the emitter's**: the alignment a
  parent-scoped float's content inherits, and the closure scope a `#let` is written in. The
  shipped design issues both calls from the body, so no look-internal ordering constraint
  exists; a look that grows one has this to find.

  **Nine refusals, each naming the author's line**, mirroring the abstract's so that a reader
  of one reads the other. **Round 1 raised the count from eight**: the `: ` line had no row of
  its own and was not caught by the rule the draft claimed caught it.

  1. **A second `::: keywords` in one document.**
  2. **Keywords with body content above them.** Tested after (1) and after (3), on Phase 10's
     own ordering argument.
  3. **Keywords opened in a frame or a walk of its own** — inside a list item, a block quote,
     or a footnote definition. **Three conditions and not two**, exactly as Phase 10's is:
     `core/src/emit.rs:collect_definitions` runs every footnote definition through a fresh
     `Walk::new()`, where the body is empty *and* `bufs.len() == 1`, so `Mode::Document` is
     read too.
  4. **A block inside keywords that is not a paragraph**, which reuses the abstract's guard.
  5. **A second paragraph inside keywords.** The abstract collects every paragraph and this
     block holds one. **The site is the closer, and round 2 measured why the two event-level
     placements both fail**: counting `Start(Tag::Paragraph)` counts the closing `:::`
     paragraph and counting `End` counts the opener's, so a well-formed
     `::: keywords` / term / `:::` is refused as a second paragraph either way. At the closer
     the region can be tested for a blank line, which is where refusal 7 already looks — **on
     the region *trimmed* of its separator newlines**, since by then it ends in two of them,
     from the term paragraph's own end and the closer's start, and a raw test would refuse
     every well-formed block. `core/src/emit.rs:close_abstract` already trims before its
     emptiness check, and §2 calls this arithmetic "the one detail an implementer will
     otherwise rediscover", which is why the clause is here rather than left to gate (1).
     **That also settles the ordering question two lenses raised from opposite sides**: tested
     at the closer, this refusal cannot fire on a nested opener at all, so gate (3)'s five
     nesting rows are reachable whatever else moves.
  6. **Anything but text and soft breaks inside keywords.** Nine named spellings — emphasis,
     strikethrough, inline code, a link, a formula, a footnote, an image, a citation and a hard
     break — and **each takes a gate row of its own**, on the shipped abstract table's
     precedent: its image, display equation and citation each earned a message rather than
     sharing one, which is why that table is sixteen rows and not the fourteen its own phase
     counted. A single message covering nine constructs is the implementation this refusal
     exists to fail. **The names cannot come from `core/src/emit.rs:describe`, and round 2
     named it because an implementer will reach for it**: that function answers
     `"markdown construct"` for an emphasis and `"supported construct"` for inline code, a
     formula and a hard break, so it would collapse seven of the nine — and its doc comment
     makes a load-bearing claim that a construct the walk *handles* is deliberately absent from
     it. The nine names are this guard's own mapping, mechanical but a larger diff than "no
     mechanism" suggests.
  7. **An empty keywords block, and an empty term.** `a;;b`, a leading `;` and a trailing `;`
     are each a term with no text. **The empty block is the one that would otherwise reach
     Typst**, and what it reaches it with was measured rather than assumed: `#keywords(())`
     **compiles**, because an empty array's `join` is `none`, and prints **the look's label
     with nothing after it**. That is not a silent drop — it is Phase 1's bare *"Figure 1:"*
     one construct along, the same refusal for the same reason, and it is why this one is in
     `core` rather than left to a look that has no way to tell an empty list from a list it
     should decline.
  8. **A `: ` line inside keywords.** **Round 1's catch, traced rather than argued**: a draft
     claimed refusal 5 caught it, and it does not. `::: keywords` / `: A caption.` / `:::` puts
     the marker in the block's *only* paragraph, where `caption_marker` matches but `attaches`
     is false — no group is open and no `Figure` is live — so the line falls through to
     `escape_into` and the closer emits it as a term. The abstract has a dedicated guard for
     exactly this and keywords needs the same one; the cheapest correct implementation extends
     that guard to both constructs rather than writing a second.
  9. **Keywords never closed.** `core/src/emit.rs:never_closed` already composes the sentence
     from a construct name, so this is a third **value** for its `what` parameter and not a
     third literal — the payoff for Phase 10 having refused to reuse its first.
     `core/src/emit.rs:escaped_frame` needs nothing: refusal 3 pins a keywords block to the top
     level, so there is no frame under it to pop, which is the argument that helper's own doc
     comment already makes about the abstract.

  **The nesting message gains five pairings and no mechanism**, which is the other payoff:
  `core/src/emit.rs:nested` already composes `{inner} inside {outer}`, so `keywords inside an
  abstract`, `abstract inside keywords`, `keywords inside keywords`, `keywords inside a figure
  group` and `figure group inside keywords` are five gate rows against one unchanged function.

  **`core/src/frontmatter.rs` is untouched, and so are `cli/src` and `app/src`** — except the
  one pin the close-out names. No key, no schema change, no CLI flag.

- **Exit gate:** eight cases.

  **The fixtures are written out rather than described**, on `mpdf-001` Phase 10's rule that a
  second person reproduces a probe rather than inventing it. **Four documents, and round 1
  named three of them as missing.**

  `tests/fixtures/keywords.md` carries `title: A Paper With Keywords`, `author: Iva Po`,
  **`figures: sectioned`** and **`headings: 2`**, then a `::: abstract` block of two
  paragraphs, then a `::: keywords` block of **four** terms — four rather than two, because two
  cannot show that a separator stands *between* terms rather than after each — then one `#`
  heading, one short paragraph and one captioned table. **Three of the four terms are chosen
  against a named failure, and this is round 1's blocking catch**: one carries a **comma**
  (`figure numbering, sectioned`), which is what makes `;` the separator rather than a
  preference; one carries a **hyphen** (`cross-references`); and one carries a **`#`**
  (`C# and C++`). The last two are the only characters here in `core/src/emit.rs:SPECIAL`, and
  without them **every gate case passes a build whose escape is wrong** — a comma is not
  escaped, so the draft's fixture could not reach the phase's single most delicate operation.

  `tests/fixtures/keywords_alone.md` carries keywords and **no abstract**.
  `tests/fixtures/keywords_first.md` carries keywords **above** an abstract.
  `tests/fixtures/keywords_sections.md` is a master naming `sections/keywords.md` first and
  `sections/intro.md` second and carrying no body of its own, on
  `tests/fixtures/abstract_sections.md`'s own shape.

  (1) **The fixture matches a checked-in golden, and the golden is where the escape is
  pinned.** `tests/golden/keywords.typ` pins the import line at **four names** and the call as
  **four array elements of content**. **The exact bytes are written out, because a draft of
  this gate got them wrong in the direction that matters and re-measuring caught it**: the
  walk escapes `-` as well as `#`, both being in `SPECIAL`, so the golden reads

  ```
  #keywords(([cross\-references], [C\# and C\+\+], [figure numbering, sectioned], [markdown]))
  ```

  — **one backslash each, inside brackets, unquoted**, which is the region exactly as the walk
  left it. Two neighbours are what this discriminates against and neither is subtle:
  `("cross\-references", …)` is the string-literal draft, where those escapes are not string
  escapes at all; and `[cross\\\-references]` is the second `escape_into` pass. `md_to_pdf`
  returns bytes starting `%PDF`. **A second golden, `tests/golden/keywords_alone.typ`, pins a
  three-name import** — `template, divider, keywords` — which is gate (2)'s other direction.

  (2) **No shipped golden file moves, and the two flags are independent in both directions.**
  All **thirty-one** existing goldens are byte-identical — `tests/golden/abstract.typ` among
  them, which is the one that fails an implementation importing `keywords` for every document
  that has an abstract. `tests/golden/keywords_alone.typ` is the reverse: a document with
  keywords and no abstract must not import `abstract`, which moves no shipped golden and so
  needs a golden of its own. Round 1 found the reverse direction ungated.

  (3) **Every refusal fires and names its line**, as one table over
  `Error::UnsupportedConstruct` asserting `location` and `construct`, on
  `core/tests/golden_test.rs`' shape. **Twenty-eight rows**, and the arithmetic is spelled out
  because this is the fourth phase running in which a count here moved without its sentence
  following: the nine refusals, plus two more for refusal 3, plus one more for refusal 2, plus
  three more for refusal 7's leading, embedded and trailing empty term, plus **eight** more for
  refusal 6's nine named spellings, plus the five pairings the nesting message covers.
  **The footnote row's definition must be cited**, or `core/src/emit.rs:Notes::enter` refuses
  the uncited definition first and the row asserts the wrong string — Phase 10's measurement,
  reused rather than rediscovered. **Each nesting row's nested opener stands first in the
  block**, since a nested opener written after a term is a second paragraph and refusal 5 would
  claim it.

  (4) **The terms reach the page in both looks, unescaped.** One `pdftotext` run per look over
  the fixture, the press-release copy made by the `template: press-release` substitution. Each
  dump carries all four terms in the author's order above the body heading, the comma-carrying
  term unbroken, and **`cross-references` and `C# and C++` reading with no backslash on the
  page** — the same defect as gate (1)'s, read where a reader would meet it rather than in the
  source. This is the half of the pair that a golden cannot see: a golden pins the bytes the
  emitter wrote, and whether those bytes *typeset* as the author's own characters is a question
  only the page answers.

  (5) **The separator is `core`'s to not write, and each look's to choose.** Two checks, and
  round 1 rewrote both, then round 2 corrected how the first is expressed. `md_to_typst` over
  the fixture carries the four terms as **four bracket groups delimited by `], [`** — and the
  check is that structure and **not a scan for separator characters**, because the array's own
  syntax *is* a comma and a space and one of this fixture's terms contains a comma. That is the
  property, and it fails an emitter that joined the terms itself into one element. And each look's **own keywords
  definition** carries a `join(`, over `core/tests/golden_test.rs:BUNDLED_TEMPLATES`, which is
  where the separator is applied. **The needle is scoped to the slice beginning at
  `#let keywords(` and not to the whole file, and round 2 is why: both looks already carry
  `join(` three times each for the author block**, so a whole-file needle passes today, on an
  unmodified tree, with no keywords code in either look — and would still pass a look that
  wrote `terms.at(0) + ", " + terms.at(1)`, which is the exact defect it exists to catch. **The two looks are deliberately not required to differ**, which is
  round 1's finding rejected in one direction and accepted in the other: a draft asserted their
  `pdftotext` dumps disagree, and Phase 6 and Phase 9 both recorded that two looks agreeing is
  not the seam collapsing — so a gate that forces disagreement would make house style a
  correctness property. The separator *values* stay off the needle list for the reason `(1)`
  against `1.` does.

  (6) **Keywords acquire no number and withdraw no anchor.** Over `tests/fixtures/keywords.md`:
  `core/src/lib.rs:anchors_from` returns a **non-empty** list, which is a `cargo test`; and the
  captioned table reads **`Table 1.1`** and not `Table 2.1` with its `#` heading reading **`1`**
  and not `2`, which is **read by eye once with `pdftotext`**, no Rust suite here shelling out
  to it. The split is named because round 1 found the draft silent on it, and it is Phase 10's
  own split over the second construct.

  (7) **The position rule holds in the three shapes one fixture cannot state**, each with the
  document named above. `keywords_alone.md` compiles and stacks under the title block;
  `keywords_first.md` compiles and typesets in the author's order, which is the case that fails
  an implementation that ordered the two constructs for the author; and
  `keywords_sections.md` works, `mpdf-008` having joined before the walk begins, which is the
  case that fails a front-matter test written against the master rather than the joined stream.

  **Nothing here gates the spacing, and that is a judgement rather than an omission.** Round 2
  observed that an implementer could reintroduce the "glued to the text" defect the article
  look's own comment records and still pass all eight cases. Delegating typography to the look
  is this spec's rule from Phase 1 onward and no phase here has ever gated a gap; what made the
  observation worth recording is that a *stale rationale* turns a free choice into a trap, which
  is why that comment is corrected in the close-out rather than a gate added here.

  (8) **`cargo test --workspace` passes and `spec-lint` exits zero with no error.** **The one
  warning it prints is inherited and is named so an implementer does not chase it**:
  `rules/desktop-geometry.md` carries `RULE_SOURCES_WITHOUT_GENERATED`, pre-existing and
  untouched. **A rule file over its `max_lines` is a *warning*, not an error**, which round 2
  corrected — `spec-lint` records that "setting a cap does not require rewriting a rule to fit
  it". The two raises are still owed on the numbers, and the reason is those numbers rather
  than this gate: an unraised cap would show up here as a **second** warning, against the one
  this gate names.

  **Three shipped assertions move and are named rather than discovered.**
  `core/tests/golden_test.rs:every_bundled_template_meets_the_call_contract` gains one needle,
  `#let keywords(`. `core/tests/golden_test.rs:the_dialect_reads_its_reserved_words_and_leaves_the_rest_alone`
  keeps passing — it probes `::: table` — but its **name and doc comment assert a narrowing that
  no longer holds**, so both move. *(The citation is written at the name the test carries after
  this phase, since a citation is a pointer rather than a claim and `spec-lint` resolves it; it
  shipped reading `…one_word…` where it now reads `…its_reserved_words…`.)* And
  `app/src/preview.rs:the_anchors_are_the_headings_of_whichever_file_the_pane_holds` pins
  `[24, 39, 78]` over `samples/showcase/showcase.md`; the close-out adds lines **above the
  first** of them, so **all three move**, and so does that test's doc comment, which names the
  frontmatter and the abstract block the pinned lines sit below.

- **Close-out.**

  **Two rule files owe a cap raise**, both named here rather than discovered at gate (8), where
  an overflow is an error. `rules/pipeline.md` stands at **1132 of `max_lines: 1145`** and
  `rules/web-demo.md` at **243 of 245**, measured 2026-09-01.

  **`rules/pipeline.md`, eleven passages.** The dialect list and its count, twenty-five to
  twenty-six; the `:::` section, whose **"The dialect reads exactly one word on an opener"** is
  **made false** by this phase and corrected — a draft of this close-out said "made true",
  carrying Phase 10's own wording over to a sentence Phase 10 had written; the reserved-word
  table and the front-matter position rule; **"Nine group shapes are errors"**, which the fifth
  nesting pairing takes to ten and to three messages; **"Eight abstract shapes are errors"**,
  which keywords-inside-an-abstract takes to nine; **"It must be the document's first block"**,
  which step 1's widening makes inaccurate; the export contract, three names to four; and the
  looks paragraph. `covers:` gains the construct.

  **Three more in that file, all found by round 2, all in the section this phase is already
  rewriting, and one of them already stale before this phase.** *"The dispatch is therefore
  three-state"* is the rules-file twin of the code comment named below — the same sentence one
  file over, and nothing in `cargo test` or `spec-lint` reads either. *"Not one of this file's
  two truncates is an append"* is the stale one: there are **four** in `core/src/emit.rs`
  today — `splice_caption`, `take_member`, `close_group` and `close_abstract` — so the count has
  been wrong since Phase 5, and a keywords closer makes five. *"The second and third non-append
  writes in the file"* moves with it. **A count that was already wrong before the phase touching
  it is the defect this corpus keeps rediscovering**, and correcting it here costs less than
  logging it.

  **`rules/web-demo.md`, two passages**: the construct count, and the "the page's own lede is
  two behind" paragraph, which goes to three. `web/index.html` stays a **logged gap with its
  line named**, on Phase 10's argument unchanged — an abstract row and now a keywords row are
  real work under `mpdf-006`'s own gate. **That the gap has widened twice is itself worth the
  line**: a logged gap that keeps growing is a phase of `mpdf-006` waiting to be drafted, not a
  note to re-write a third time.

  **`README.md`, eight sites and a section of its own.** The dialect list. **Both** opener-word
  sentences — the group section's "`md2pdf` reads one word after the opener" and the abstract
  section's "the one word `md2pdf` reads after the opener" — where a draft named one. **Both**
  error-count sentences, "Nine things are errors" in the group section and "Eight things are
  errors" in the abstract section. The abstract section's **"It has to be the document's first
  block, and there may be only one"**, which step 1's widening makes wrong. The third-look
  contract in both the `## Styling` prose and its export list. **"`samples/abstract.md` is one
  construct on its own"** in "Try it", which the sample's own edit makes two — round 2's catch,
  at a site Phase 10's close-out had named for the same file. And a
  `## The keywords a paper is indexed by` section, on Phase 10's argument that a construct with
  a syntax and nine refusals gets one or the phase ships no user-facing documentation of its
  own subject.

  **Eight code sites state the old rule or the old contract, where a draft named none** — and
  Phase 10 named five, which is the omission round 1 measured against. In
  `core/src/emit.rs`: `RESERVED`'s "**One entry, and the shape is the point** … `abstract` is
  the only word the dialect reads"; `group_marker`'s "the dialect reads exactly **one** of
  them"; `Marker`'s "closes whichever of **the two** is open"; `nested`'s "one message over
  **four** pairings"; `Walk::unclosed`'s "**Only one of the two** can be open at a time"; and
  the `:::` arm's inline "**The dispatch is three-state**". And the third-look contract in
  **both** look headers, which state it in **different words** — `core/assets/template.typ`
  "exports `divider` and `abstract` beside `template`" against
  `core/assets/press-release.typ` "the same three names" — the trap Phase 10 recorded and this
  phase re-enters, since an implementer grepping either quote finds one file.

  **Three claims inside the two look files, and one of them voids a rationale tuned two commits
  ago.** Round 2 found all three and a draft of this close-out named none, having treated the
  looks as gaining code rather than as carrying prose. `core/assets/template.typ` says **"The
  two floats stack in source order, the title block first"** — three floats now — and,
  load-bearingly, records the reason for its `clearance: 2em` as **"the abstract is the boundary
  between the front matter and the body, so that gap is the larger of the two"**. A keywords
  float stacking under the abstract makes that clearance an *internal* front-matter gap, so the
  measured argument for the value stops describing what the value does. **The number is not
  necessarily wrong and the reason certainly is**, so this phase corrects the reason rather than
  re-tuning the number: which gap should be largest is a look's own call, and no gate here reads
  it. `core/assets/press-release.typ` says the emitter's `#abstract[…]` is **"the first thing in
  the body, so the standfirst lands under that rule by standing where it stands"** — false under
  `keywords_first.md`, and that look uses no float machinery at all, so source order is the only
  thing placing either block.

  **Every user-facing statement of the abstract's old position rule**, which step 1's widening
  makes wrong and which a draft of this close-out left standing: `samples/abstract.md`'s
  "before anything else in the document" and its "**First, and once.**" section, and
  `samples/showcase/showcase.md`'s "the only construct in the dialect that has to come first".

  **`samples/showcase/sections/figures.md`'s opener-word sentence** — "md2pdf reads one word
  after the opener, `abstract`, and every other one is yours". **This is the same file, the
  same sentence and the same class of omission Phase 10's close-out missed**, found then by a
  later pass and now by round 1; naming it here is the cheapest place the corpus has to stop
  the pattern repeating a third time.

  **Both samples gain keywords, and the showcase's history is stated correctly** — a draft said
  Phase 10 skipped the showcase and that skipping twice would falsify the claims twice, which
  round 1 falsified: Phase 10's close-out named a later pass, that pass ran, the showcase
  carries `::: abstract` and the pin already moved to the `[24, 39, 78]` this phase cites. So
  the claims stand unqualified today and skipping once would falsify them once. There are
  **five** of them, not four — `samples/showcase/showcase.md` carries a second inside the
  abstract itself. `samples/abstract.md` gains keywords under its abstract, where a reader who
  came from "Try it" will look. `samples/showcase/showcase.md` gains them too, **the pin moves
  with them**, and **the page count is measured rather than assumed**: the showcase must still
  compile to 6 pages with its last section on the sixth, or
  `tests/gates/mpdf-009-phase5.js`'s `k.length === 6` and `tests/gates/mpdf-010-phase2.js`'s
  reasoning about a heading on the sixth page both break. Neither is inside `cargo test`.
  `samples/showcase/README.md`'s file table names what the master carries and gains keywords
  beside the abstract.

  **`rules/desktop-panes.md` owes a re-measurement, and this is the second phase running to
  owe it.** That file states the showcase PDF's text-item count and the coordinates its
  cross-page destinations land at, and **nothing in `cargo test` reads any of them**, so a
  phase that edits the showcase falsifies them silently. Phase 10's close-out found two of the
  three already stale by four phases. The instrument is recorded so it is not re-invented: the
  numbers are read through the vendored `app/dist/pdfjs/`, served with the PDF to a browser,
  which is the engine that produced them.

  **`core/tests/messages_test.rs`' count moves**, and the instrument beside it —
  `grep -c "Err(Error::"` over `core/tests/golden_test.rs` — is what makes that a measurement
  rather than a guess.

  **`CLAUDE.md` and the status artifact: none needed.** The stanza's observable sentence is
  untouched — the PDF is still the PDF — and this repository keeps no status artifact.

  `specs/INDEX.md` and `rules/INDEX.md` regenerated, never hand-edited — this spec's rollup
  goes `done` → `partial` as the phase is appended and back to `done` when it lands. One push.

### Phase 12 — a name may stand on the line below

*Produces the observable: yes — a PDF in which an equation the author named on the line below
carries its number and the sentence pointing at it reads "Equation 1", where today that PDF
carries the literal text `{#eq:one}` and the reference fails. The observable changes for a
document that compiles today, which is why step 1 is worked at length.*

**Drafted 2026-09-01**, on §2's appended placement decision and per §6.1 step 2. The ordered
test lands on step 2 and the steps above it are worked rather than skipped.

- **Step 0 — a decision, not only code?** Yes, and it is one this spec made twice. OQ-10 chose
  the carrier and Phase 4's scope fixed the position — *"adjacent, in one paragraph"* — and
  `core/src/emit.rs:Equation`'s own doc comment records the same argument in its own words.
  Reversing the position while keeping the carrier is a decision changing, not a bug being
  fixed.
- **Step 1 — does it remove or contradict shipped work?** **It contradicts a shipped gate
  assertion, and that is the finding this step exists to surface.**
  `core/tests/golden_test.rs:a_group_that_is_not_the_whole_run_names_nothing` carries four
  rows, and its fourth — added by `19b61da`, *"test(mpdf-005): the Phase 4 exit gate"* — is
  `"# H\n\n$$\nz = 6\n$$\n{#eq:nextline}\n"` asserting the emitted prose
  `$ z = 6 $\n{\\#eq:nextline}`, labelled *"a group a soft break away, which is no longer
  adjacent"*. **That row is a positive assertion of the behaviour this phase reverses**, so it
  inverts rather than survives.

  **Nothing built is un-built, and the distinction is the one Phase 10 drew.** Every shipped
  spelling still names, byte for byte: `$$…$$ {#eq:one}`, ` {#eq:one}` and `$$…$${#eq:one}`
  are untouched, and the two not-whole-run shapes stay prose. What changes is the set of
  *additional* places a group may stand. So this is a phase and not a `## 0.` closing note —
  Phase 4 is not removed, its gate row is widened, and §6.1's third sub-case is what carries
  the prose: OQ-10 takes a dated `WIDENED` note in place, original kept.

  **It narrows a permission, and the census finds nothing at all — which round 2 corrected in
  the safe direction.** A paragraph whose whole text is a `{#…}` group, which prints as prose
  today, becomes a label or an error. A draft counted groups alone on a *line* and found one,
  `samples/showcase/sections/blocks.md:62`. That is a broader net than the rule: the hit sits
  inside a **caption's** paragraph, so it is not a paragraph whose whole text is a group and the
  rule never reaches it. Measured 2026-09-01 over `tests/`, `samples/`, `web/` and `README.md`,
  **no document in the corpus carries the reserved shape**, and the one line-hit is excluded by
  the paragraph rule itself rather than by a guard written for it — §2 carries that measurement.
  So the narrowing touches nothing that ships, which is a stronger footing than the three phases
  before it had rather than a weaker one, and is recorded as such rather than borrowed from them.
- **Step 2 — the subject.** **The `{#name}` grammar and the display equation's record**, both
  of which this spec shipped: Phase 3 invented the group and Phase 4 gave it to equations.
  `mpdf-004` was weighed and loses — it owns the LaTeX subset a formula may hold, and this
  changes no formula, no `math.typ` name and no conversion. **It also goes nowhere false**,
  which round 1 asked be recorded rather than left to a reader to check: that spec states the
  carrier twice, in a dated `CORRECTED` note and an OQ resolution, and both stay true because
  the carrier does not move. `mpdf-001` owns no part of it.
- **Step 3 is not reached.** No framework is reserved and none is extended.

- **Scope: one liveness rule shared, one append made an insert, one record retired, one
  refusal.**

  **`core/src/emit.rs:Equation::live` adopts `core/src/emit.rs:Figure::live`'s tail test**, and
  the two collapse into one helper both call. Today the equation's is
  `bufs[depth - 1].get(start..) == Some(written)` — an exact tail — where the figure's accepts a
  tail of nothing but `\n`. **After this phase the two bodies are identical, and leaving them
  as two would be the drift this corpus keeps finding**: each struct keeps its own doc comment,
  because each records its own argument, and both call the one function.

  **That single change is what admits both spellings.** `Event::SoftBreak`,
  `Start(Tag::Paragraph)` and `End(Tag::Paragraph)` each push one `'\n'` — **three pushers and
  not the two a draft named** — so a name a line below leaves a tail of one newline and a name
  a paragraph below leaves two, both all-newline, and **two blank lines name as well as one**,
  measured. Anything else between — prose, a heading, a rule, an image — fails the tail and
  leaves the record dead, which is the bound and needs no arithmetic of its own.

  **The label's write becomes an insert, and this is the half a draft will miss.**
  `top(bufs).push_str(&format!(" <{name}>"))` appends at the end of the buffer, which is the
  right place only while the equation is the last thing in it. A paragraph away the buffer
  already holds `$ x = 1 $\n\n`, and appending puts the label after the break, where Typst
  attaches it to something else or to nothing. It is inserted at the record's own end,
  `start + written.len()`. **In the adjacent case that offset is the end of the buffer** — the
  shipped exact-tail test *means* `buf.len() == start + written.len()` — so the bytes a shipped
  document emits do not move, and gate (2) is what holds it.

  **The insert weakens an invariant two artifacts state, and the phase says which one it
  relies on instead.** `core/src/emit.rs:Figure`'s struct doc rests the whole verify-where-spent
  design on *"every write into a `bufs` frame is an append. The splice below is the one
  exception"*, and `rules/pipeline.md` carries its twin. This is a second exception, and what
  replaces the invariant is narrower and still sufficient: **the insert point is the end of a
  *live* record, so by liveness nothing but newlines follows it in that frame.** Every other
  offset that could be read afterwards was checked rather than assumed — `Group.start` is the
  one that could lie past it, and the record retirement below is what removes it;
  `Walk.para` does go stale in the paragraph-apart spelling, and is harmless because it is only
  ever compared for equality against `top(bufs).len()` (`core/src/emit.rs:step`, the `opens`
  test and the image arm's `opened`), which the insert and the append grow alike.

  **A `:::` opener retires the equation record, symmetric with `*figure`, and round 1 found
  this.** Both opener arms already read *"the opener is a block boundary, so a record standing
  before it is retired"* and clear `*figure`; neither touches `*equation`, which is cleared in
  exactly one place today. The opener **writes nothing into the frame**, so under the widened
  tail test `$$…$$` / blank / `::: figure` / blank / `{#eq:one}` leaves the record *live*, the
  label is inserted before `Group.start`, and that offset is left pointing into the middle of
  the label. **The behaviour is not a regression and the phase says so**: measured both ways,
  the author gets `block inside a figure group that is not an image, a table or a code block`
  from **the shipped emitter and from an un-retired build alike**, because the group's own
  paragraph-end check fires either way — which is the comparison that matters, and not one
  against the phase as scoped. What the
  retirement buys is the *right* message — `name group with nothing to name`, measured — and a
  record that cannot outlive the block boundary it was written before.

  **One refusal, scoped to the paragraph and not to the run.** A **paragraph whose whole text**
  is a `{#…}` group, with no caption open and no live equation record, is
  `name group with nothing to name` at its own line. Today it is escaped onto the page, and a
  reference to it fails at the *reference's* line naming neither the label nor where it was
  written — measured, both halves.

  **The run was the draft's unit and it was too broad, which is round 1's blocking catch.**
  `An inline $x + 1$ {#eq:inline}` hands the walk a trailing run of `" {#eq:inline}"` that trims
  to a bare group, so a run-scoped refusal turns a line **Phase 4 decided stays prose** into an
  error — and this phase's own gate asserted that line stays prose, so the draft contradicted
  itself. The paragraph is the unit, tested with `core/src/emit.rs:whole_paragraph` beside the
  arm's own `opens`: the pair that already keeps `:::` a delimiter in one position. §2 records
  the two boundaries that fall out — a **tight** list item has no paragraph and stays prose
  where a loose one and a block quote are refused, and precedence against
  `core/src/emit.rs:check_name` needs no rule — both measured.

  **A caption is excluded by the paragraph rule and not by a guard, and both round-2 lenses
  caught a draft claiming otherwise.** The caption-marker arm sets `*para = None` before pushing
  its frame — "a caption is not a paragraph", its own words — so `opens` is false for every run
  inside one, and `samples/showcase/sections/blocks.md:62` is safe with no caption test at all:
  measured by building the refusal without one, the showcase compiles and `{#tab:kinds}` still
  leaves the page. `caption.is_none()` is kept as **defence in depth** against a later change
  that gave a caption a paragraph of its own, and **no gate case fails without it** — stated here
  rather than left as a claim a case cannot support.

  **What is deliberately not touched.** `core/src/emit.rs:equation_name` keeps its whole-run
  rule and its trim, so `$$…$$ see {#eq:one}` and `$$…$$ {#eq:one} and more` stay prose;
  `core/src/emit.rs:caption_name` keeps taking the last group on a line; `check_name` is
  unchanged; the guard on the display arm that stops a span inside a caption stealing the
  caption's name — written `*equation = caption.is_none().then_some(…)`, which is the form to
  grep for — is unchanged; `core/src/frontmatter.rs`, both looks, `cli/src` and `app/src` are
  untouched. No key, no schema change, no CLI flag, no look export.

- **Exit gate:** six cases.

  **The fixture is written out rather than described**, on `mpdf-001` Phase 10's rule, and it
  is a **new** fixture rather than an addition to a shipped one, on the convention every phase
  of this spec has kept. `tests/fixtures/equation_names_apart.md` carries
  `title: Names a line below`, `equations: numbered`, one `#` heading, and **three named
  equations**: one named a **soft break** below its fence, one named a **paragraph** below, and
  one named **adjacently** — the third not for coverage but because the golden must show the
  adjacent and the apart forms emitting the same shape. Each is referenced with `[](#…)`, so a
  label that failed to attach fails the compile rather than passing quietly. **A fourth equation
  carries the one spelling where the two units visibly disagree**, which round 2 asked be pinned:
  its name stands a paragraph below and is followed by a soft break and more prose, so the
  *naming* branch still spends it — naming is run-scoped, the refusal is paragraph-scoped, and
  the fixture is where that asymmetry is visible rather than only asserted.

  (1) **The fixture matches a checked-in golden, and the golden is where the insert is
  pinned.** `tests/golden/equation_names_apart.typ` shows each label **immediately after its
  own closing `$`** — `$ x = 1 $ <eq:soft>` — with the group's own separator newlines standing
  *after* it and **not unwound**: the consumed paragraph leaves `\n\n\n\n`, the **soft break** leaves
  `\n\n\n` — one from the break itself, two from the paragraph's own end and the next one's
  start — and the adjacent form leaves `\n\n`. **All three counts are given** because a second
  person writes the golden by hand, and because `core/src/emit.rs:splice_caption` unwinds exactly
  this for a caption, so a reader will ask why this does not. **The wrong build this
  discriminates against is named**: an append writes `$ x = 1 $\n\n <eq:soft>`, a label after a
  paragraph break, and it is the implementation a draft reaches for because it is what ships.
  `md_to_pdf` returns bytes starting `%PDF`.

  (2) **One shipped golden moves, in one prose line, and the other thirty-two do not.**
  `tests/golden/plain_equation_names.typ` line 7 carries its fixture's sentence *"A name is the
  whole of what follows the closing fence"*, which the close-out corrects. **This case is
  mostly the shipped suite doing its job and the phase says so rather than implying a new
  test**: **thirty-one** `*_matches_its_golden_file` assertions — measured with
  `grep -c '_matches_its_golden_file'` against **thirty-three** golden files, the other two held
  byte-identical by differently-named tests — already hold every other golden byte-identical,
  and `a_name_on_an_equation_in_a_plain_document_is_not_refused` carries that file's whole-file
  `assert_eq!` (needling one of its three markup lines; the other two are needled by
  `a_group_that_is_not_the_whole_run_names_nothing`), so the prose edit is mechanically forced to
  re-bless the golden. What is *new* is one assertion that the moved file's
  markup lines — `$ E = m c ^(2 ) $ <eq:energy>`, `$ w = 4 $ {\\#eq:trailing} and more` and
  `$ y = 5 $ see {\\#eq:leading}` — are unchanged across the prose edit. **That is what says the
  insert is the append in the adjacent case**, and a wrong build fails it at thirty-two files
  at once.

  (3) **The refusal fires and names its line**, as rows over `Error::UnsupportedConstruct`
  asserting `location` and `construct`, on `core/tests/golden_test.rs`' shape. **Six rows**: a
  group after prose that killed the record, a group after a heading, a group with nothing above
  it at all, a group under an **uncaptioned image** — which has a record of its own kind and
  still nothing to name — a group alone in a **loose** list item, and a group after a `:::`
  **opener**, which is the record-retirement row and the one that reads
  `name group with nothing to name` where today it reads a figure group's message.

  **Row six's document is written out, because the obvious spelling of it passes a build that
  never implements the retirement** — round 2's catch, and the sharpest one this gate took. It is
  `$$x = 1$$` / blank / `::: figure` / blank / `{#eq:one}`: **the equation before the opener is
  what makes the row a test at all.** Without it there is no record for the opener to retire, and
  a bare `::: figure` / `{#eq:one}` errors today *and* under every build, so the row passes green
  with the scope item unbuilt. With it, a build lacking the retirement keeps the record live,
  writes the label across `Group.start` and yields the figure-group message, which is what the
  row asserts against. **This row is the only case anywhere in the phase that reaches the
  retirement** — gate (1)'s fixture carries no `:::` at all — so an under-specified version of it
  ships a stated scope item unverified. **All six were run against the shipped
  binary and every one changes behaviour rather than pinning it** — five print the group today,
  and the sixth takes the figure group's own message, which is that row's whole point.

  **A tight list item is deliberately not a row**, and the reason is the rule rather than an
  omission: `- {#fig:one}` is bare inlines with no paragraph for the refusal to be the whole
  of, so it stays prose — measured, against the loose item and the block quote that do refuse.

  (4) **The two not-whole-run shapes are still prose**, which is Phase 4's gate (5) held rather
  than reversed: `$$…$$ {#eq:trailing} and more` and `$$…$$ see {#eq:leading}` reach the page
  with their markers intact. **The inline row is stated separately and precisely, because a
  draft of this case got it wrong**: `An inline $x + 1$ {#eq:inline} here.` stays prose because
  its group is not the whole of a run, and `An inline $x + 1$ {#eq:inline}` — the group ending
  the paragraph — stays prose because the run does not *open* its paragraph. Both are measured,
  and the second is the one a run-scoped refusal breaks.

  **And the fourth row of `core/tests/golden_test.rs:a_group_that_is_not_the_whole_run_names_nothing`
  inverts** — the soft-break document now emits `$ z = 6 $ <eq:nextline>` — which is the
  assertion step 1 names and the one place this phase's blast radius touches a shipped
  assertion.

  (5) **A caption's name on a continuation line still names, and the showcase is the case.**
  `samples/showcase/sections/blocks.md`'s `: The three kinds…` / `  {#tab:kinds}` compiles, its
  table reads **`Table 3.1`**, and the group does not reach the page — read once with
  `pdftotext`. **This is a regression case and not a discriminating one, which round 2 corrected
  a draft about**: it was claimed to fail a refusal written without `caption.is_none()`, and it
  does not, because `opens` already excludes a caption. It earns its place as the case that fails
  a refusal scoped to the *run* **and carrying no caption test** — one that kept the test would
  leave this case green, which is a narrower claim than a draft made. What catches run-scoping in
  every variant is gate (4)'s `An inline $x + 1$ {#eq:inline}` row. The discriminating weight sits
  in (1), (3) and (4), and this case is regression.

  (6) **`cargo test --workspace` passes and `spec-lint` exits zero with no error.** **The one
  warning it prints is inherited and is named so an implementer does not chase it**:
  `rules/desktop-geometry.md` carries `RULE_SOURCES_WITHOUT_GENERATED`, pre-existing and
  untouched.

  **One shipped assertion moves, and one shipped count beside it.** The assertion is gate (4)'s
  inverted row. The count is `core/tests/messages_test.rs`' **forty-seven**, which is **module
  prose rather than an assertion** — nothing fails if it is skipped, which is the argument for
  naming it here rather than against — and the new table adds **one** `Err(Error::` site in
  `golden_test.rs`' usual one-loop-one-`match` shape, so the word becomes *forty-eight*. The
  instrument beside it, `grep -c "Err(Error::"`, is what an implementer should run rather than
  do the arithmetic.

  **One shipped assertion deliberately does not move**, named because a draft will expect it
  to: `core/tests/golden_test.rs:each_equation_name_refusal_names_the_authors_line` bakes the
  adjacent form into the shared prefix its six rows are built on, and every one of them still
  fires at the line it fires at today.

- **Close-out.**

  **`rules/pipeline.md` owes no cap raise**, and the sentence says so rather than arguing with
  itself as a draft's did: it stands at **1188 of `max_lines: 1215`**, measured 2026-09-01,
  against an edit of roughly ten lines. Twenty-seven lines of headroom is the argument that no
  raise is owed, and loosening a bound for nothing is what §8 exists to prevent.

  **`rules/pipeline.md`, five passages that change and one that is checked and does not.** The equation-name paragraph, whose *"Its liveness test
  is `Figure::live`'s with the trailing-separator allowance dropped, since a label is adjacent
  where a caption is a paragraph away — a soft break between the fence and the group is enough
  to leave it prose"* is **made flatly false** and is the sentence this phase exists to correct.
  The same paragraph's *"It needs no splice"*, which the insert makes wrong. The caption-name
  paragraph, which cites `Figure::live` and now shares it. **The append invariant** — *"every
  write into a `bufs` frame that is not one of this file's five truncates is an append"* — which
  round 1 found and which gains the insert as its second exception; it is the sentence whose own
  parenthetical records that this count already drifted through four phases. **The `covers:` line is the one that does not move** — it reads *"the name a
  caption or a display equation declares"*, which stays true, and it is named so an implementer
  confirms it rather than assuming it. And a refusal
  for the new message — **not** folded into the file's *"Two caption shapes are errors"*, on the
  same judgement that kept a `: ` line inside an abstract out of that count: this is an
  `UnsupportedConstruct` about a **name group**, not a third shape of caption.

  **`README.md`, four sites, named by their own words because the headings proved the unreliable
  half.** *"**A display equation is named on its closing fence**"* and *"The group has to be the
  whole of what follows the closing `$$`"*, both in
  `## Naming a figure or an equation, and pointing at it`. *"Put `{#eq:name}` after the closing
  `$$`"*, in **`## What the markdown may contain`**. And **"Five things are errors"**, in the
  **naming** section — not, as a draft had it, in the one above — which the new refusal takes to
  six.

  **The heading on the third of those was corrected twice and is back where it started**, which
  is recorded because it is the cheapest available warning about attributing by section: round 1
  read it as `## Background`, and round 2 found that `## Background` is sample text *inside* the
  fenced example that opens under "What the markdown may contain" and closes below it. Each
  quoted string above greps to exactly one line, which is the attribution that survives.

  **One fixture carries prose that states the old rule, and it moves its golden.**
  `tests/fixtures/plain_equation_names.md`'s *"A name is the whole of what follows the closing
  fence"* is misleading and is corrected, which re-blesses
  `tests/golden/plain_equation_names.typ` in that one line — gate (2) is written around exactly
  that.

  **Three sentences are incomplete rather than false, and all three are left standing under one
  rule** — round 1 was right that a draft gave two of them opposite calls. A name still *does*
  ride the closing fence, so `tests/fixtures/equation_names.md`'s *"A name rides the closing
  fence"*, `samples/article.md`'s *"a name after the closing fence makes it something a sentence
  can point at"* and `samples/showcase/sections/mathematics.md`'s *"A display equation is named
  on its closing fence"* all stay true. The rule is that the **reference** documentation is
  corrected and illustrative prose that stays true is not, and the README is where a reader
  looking for the position goes.

  **Leaving the showcase alone is a decision and not a silence, and it is what round 1's second
  blocker asked for.** Editing `samples/showcase/sections/mathematics.md` would put this phase
  on a document whose measured numbers nothing in `cargo test` reads:
  `rules/desktop-panes.md` records **1140 text items across six pages**, re-measured by Phase 11
  through the vendored `app/dist/pdfjs/`, and its own sentence says *"it is a phase that edits
  the showcase that moves it"*; `tests/gates/mpdf-009-phase5.js` asserts the showcase is six
  pages, by hand. Phase 10 named both for a showcase rewording. **This phase declines the edit
  instead**, on the incomplete-not-false rule above, so neither obligation is incurred — and
  both are named here so an implementer who edits the showcase anyway knows what they owe.
  `samples/article.md` is left standing on the same rule, which also spares
  `core/tests/golden_test.rs:the_articles_last_heading_is_not_on_the_first_page` a pagination
  re-read.

  **Eight code sites state the old rule or the old invariant, one of them in the suite.** The
  count reached four, then seven, then six, then this; the enumeration below is what an
  implementer follows and it is the half that stayed right.
  `core/src/emit.rs:Equation`'s doc comment, whose *"the trailing-separator allowance dropped"*
  and *"a `SoftBreak`'s newline between them is enough to leave the group the prose it is"* are
  both reversed; `Equation::live`'s own *"still the last thing in its own frame"*;
  `Figure::live`'s, which now documents a rule two records share; `equation_name`'s, which stays
  right about the run and should say which run; **`Figure`'s struct doc**, whose *"every write
  into a `bufs` frame is an append. The splice below is the one exception"* gains a second one;
  **the inline comment at the label write**, whose *"a run after a dead record is the prose it
  has always been and raises nothing"* is falsified twice over and sits on the lines the
  implementer edits; and **`Declaration`'s `line` field**, documented as *"the line the caption
  or the closing `$$` sits on"*, which the group's own line replaces.

  **The eighth is an inline comment inside a test, and the three rounds it took to place it are
  the finding.** `core/tests/golden_test.rs:a_marker_line_after_a_display_equation_is_still_prose`
  explains its inline case with *"there is no figure above it to record, and the group is a
  paragraph away from the equation rather than adjacent to it."* The second clause is the
  distinction this phase abolishes, so **the comment is owed an edit and the assertion is not** —
  re-traced: the record is live there after the widening, and `: A line. {#eq:one}` stays prose
  because `core/src/emit.rs:equation_name` finds a group that is not the whole of its run.

  **A line-based grep cannot see that sentence, and a draft of this close-out deleted the item on
  one.** The phrase wraps across two comment lines — `…is a paragraph` / `// away from the
  equation…` — so `grep -rn "paragraph away"` returns nothing from that file and appears to prove
  the sentence absent. Round 2 read it that way and the item was struck; round 3 found the
  comment by reading the function. **The instrument is named here because it will be reached for
  again**: a phrase that may wrap needs a one-line prefix or a multiline scan, and the same wrap
  is why `grep -cF` returns zero for two of the sentences this close-out quotes — *"The group has
  to be the whole of what follows the closing `$$`"* in `README.md` and *"the trailing-separator
  allowance dropped"* in `rules/pipeline.md` — both of which are at the sites named, measured.
  **So a quoted sentence here locates a site; it is not itself a search string.**

  **`web/index.html`: none needed, and the reason a draft gave was not true of the page.** The
  page carries **no equation-naming example and no `{#eq:` anywhere** — its `name-and-reference`
  example is a *caption* name over a table — so no claim on it goes stale, the dialect gains no
  construct, and `rules/web-demo.md`'s count of twelve does not move. This is a *narrower*
  answer than Phases 10 and 11's logged gap, and it is stated so a reader does not assume the
  gap widened again.

  **`CLAUDE.md` and the status artifact: none needed.** The stanza's observable sentence is
  untouched — the PDF is still the PDF — and this repository keeps no status artifact.

  `specs/INDEX.md` and `rules/INDEX.md` regenerated, never hand-edited — this spec's rollup
  goes `done` → `partial` as the phase is appended and back to `done` when it lands. One push.

<!--
The review record is a sibling file, not a section: it lives at
specs/reviews/mpdf-005.md, append-only, one heading per round. See §7 of the
methodology.
-->
