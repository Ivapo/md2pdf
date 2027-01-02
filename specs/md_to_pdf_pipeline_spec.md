---
id: mpdf-001
title: md-to-pdf-pipeline
note: >
  The core .md → .pdf pipeline: pulldown-cmark parses, a hand-written emitter maps
  events to Typst markup, and embedded Typst compiles the PDF, behind a CLI.
status: accepted
last_updated: 2027-01-01

phases:
  - name: "Phase 1 — end-to-end pipeline behind a CLI"
    reviewed: 2026-08-08
    shipped: 2026-08-08
    cut: null
    by: null
  - name: "Phase 2 — frontmatter and column layout"
    reviewed: 2026-08-08
    shipped: 2026-08-08
    cut: null
    by: null
  - name: "Phase 3 — inline constructs"
    reviewed: 2026-08-08
    shipped: 2026-08-08
    cut: null
    by: null
  - name: "Phase 4 — block constructs"
    reviewed: 2026-08-08
    shipped: 2026-08-08
    cut: null
    by: null
  - name: "Phase 5 — links"
    reviewed: 2026-08-08
    shipped: 2026-08-08
    cut: null
    by: null
  - name: "Phase 6 — tables"
    reviewed: 2026-08-09
    shipped: 2026-08-09
    cut: null
    by: null
  - name: "Phase 7 — footnotes"
    reviewed: 2026-08-09
    shipped: 2026-08-09
    cut: null
    by: null
  - name: "Phase 8 — the constructs the reject arm names but never sees"
    reviewed: 2026-08-10
    shipped: 2026-08-10
    cut: null
    by: null
  - name: "Phase 9 — the look the frontmatter chooses"
    reviewed: 2026-08-10
    shipped: 2026-08-10
    cut: null
    by: null
  - name: "Phase 10 — the title block gets its air back"
    reviewed: 2026-08-31
    shipped: 2026-08-31
    cut: null
    by: null
  - name: "Phase 11 — several authors, and the affiliation each belongs to"
    reviewed: 2026-08-31
    shipped: 2026-08-31
    cut: null
    by: null
  - name: "Phase 12 — a marker with nothing to point at"
    reviewed: 2026-08-31
    shipped: 2026-08-31
    cut: null
    by: null
  - name: "Phase 13 — the binary carries its own licences"
    reviewed: 2026-09-02
    shipped: 2026-09-02
    cut: null
    by: null
  - name: "Phase 14 — `--licenses` says what the binary carries, and `--licenses=full` prints it"
    reviewed: 2026-09-04
    shipped: 2026-09-04
    cut: null
    by: null
  - name: "Phase 15 — a task list, the box drawn by the look"
    reviewed: 2026-09-25
    shipped: 2026-09-25
    cut: null
    by: null
  - name: "Phase 16 — the footnote arm the reject path never sees"
    reviewed: 2026-09-25
    shipped: 2026-09-25
    cut: null
    by: null
  - name: "Phase 17 — an article is one column until it asks for two"
    reviewed: 2026-09-25
    shipped: 2026-09-25
    cut: null
    by: null
  - name: "Phase 18 — the page's rows, re-mirrored"
    reviewed: 2026-09-25
    shipped: 2026-09-25
    cut: null
    by: null
  - name: "Phase 19 — the book look, and the file the chapter looks share"
    reviewed: 2026-12-27
    shipped: 2026-12-27
    cut: null
    by: null
  - name: "Phase 20 — novel and thesis"
    reviewed: 2026-12-27
    shipped: 2026-12-27
    cut: null
    by: null
  - name: "Phase 21 — how paragraphs are set apart"
    reviewed: 2026-12-27
    shipped: 2026-12-28
    cut: null
    by: null
  - name: "Phase 22 — the contents page"
    reviewed: 2026-12-28
    shipped: 2026-12-28
    cut: null
    by: null
  - name: "Phase 23 — text straight after bold, code, a link and the like"
    reviewed: 2026-12-28
    shipped: 2026-12-28
    cut: null
    by: null
  - name: "Phase 24 — a note or a line break inside a heading"
    reviewed: 2026-12-31
    shipped: 2027-01-02
    cut: null
    by: null
  - name: "Phase 25 — the date, the reference list's name and a heading without a number"
    reviewed: 2026-12-31
    shipped: 2027-01-02
    cut: null
    by: null
  - name: "Phase 26 — the text of every note prints"
    reviewed: 2027-01-01
    shipped: null
    cut: null
    by: null
  - name: "Phase 27 — a number that begins bold text"
    reviewed: 2027-01-01
    shipped: null
    cut: null
    by: null

extends: null
supersedes: null
superseded_by: null
related: [mpdf-002]
reference: >
  Pandoc's md → pdf pipeline is the inspiration. Embedding Pandoc is out of scope:
  it is heavy to embed, it has no lightweight WASM build, and its GPL license
  raises linking questions.
---

# md → pdf pipeline

## 1. Goal

Convert one markdown file into one typeset PDF, fully on the local machine. **The
observable this project produces is the typeset PDF that Typst compiles from the
user's markdown — "Single file in, single PDF out."** The consumer is an author who
writes markdown and wants an article-look PDF without a server, a SaaS, or a LaTeX
toolchain.

The end state for this spec is a CLI:

```console
$ md2pdf paper.md -o paper.pdf
$ md2pdf paper.md --emit-typst        # print the generated Typst source; do not compile
```

over an input like:

```markdown
---
title: A Minimal Example
author: Iva Po
columns: 1        # optional; the default is 2
---

# Introduction

Body text in an article look.
```

> **CORRECTED 2026-09-25, by Phase 17.** The example above is kept as it was written. Its
> comment, "the default is 2", no longer holds: a document that leaves `columns` out gets
> `1`, and two columns is the author's `columns: 2`.

The engine is UI-independent. A Tauri desktop app later becomes a second thin
wrapper around the same core crate. It is not a rewrite.

### 1.1 Non-goals

- **No servers, no VPS, no SaaS. Ever.** All work happens on the local machine.
- **No Pandoc.** See `reference` above. This holds permanently, not only for this spec.
- **Not full Pandoc-markdown and not raw Typst syntax.** The input dialect is a
  minimal CommonMark subset that this spec defines.
- Out of scope for this spec, parked for later specs: LaTeX math via `mitex`,
  citations and bibliography, multi-file manifests, a raw-Typst escape hatch,
  git-based collaboration, an agentic authoring flow, the Tauri UI, a WASM browser
  build, and desktop packaging.

## 2. Design

A Cargo workspace with two crates:

- **`core`** — a library crate. It parses markdown, emits Typst markup, and calls
  the Typst compiler in-process.
- **`cli`** — a thin binary. It wraps `core` behind `md2pdf input.md -o output.pdf`.

The pipeline inside `core` is three steps: `pulldown-cmark` parses the markdown
into an event stream; a hand-written emitter walks that stream and maps each event
to Typst markup; the embedded Typst compiler turns the Typst source into a PDF.

Typst is built around a `World` trait. The embedding crate supplies file bytes,
fonts, and the current time; the compiler itself never touches the filesystem or
the network. `core` therefore keeps all OS access out: its API takes a markdown
string and returns Typst source or PDF bytes, and the `cli` crate does the file
I/O. That split is what lets the same `core` compile natively for Tauri and to
`wasm32` for a possible browser build — one codebase, two targets, no rewrite.

`core` depends on two Typst crates: `typst` for the compiler and `typst-pdf`
for the PDF export, versions pinned at implementation. Its `World`
implementation supplies the Typst standard library, the font book, the main
source, the bytes of `template.typ`, the bundled fonts, and the current date.

### Why Typst, not LaTeX or Pandoc (decision, recorded)

Typst is fast, and it embeds as a Rust crate — native for a Tauri build, WASM for a
possible browser build. It has native math, citations, cross-references, and
numbering, so later specs do not have to build those. Pandoc is excluded for weight
and for its GPL license; LaTeX is excluded because it cannot embed.

### Why our own dialect via pulldown-cmark (decision, recorded)

Real CommonMark parsing already exists in `pulldown-cmark`. This project writes
only the emitter and a small number of preprocessing passes. That is a scoped,
tractable project, not a Pandoc reimplementation.

### Why a CLI before the Tauri UI (decision, recorded)

A CLI is faster to iterate on — there is no webview reload cycle — and easier to
test, because golden-file tests run against a function call. The `--emit-typst`
flag exists from the start so the emitter output can be inspected directly while
layout and frontmatter bugs are shaken out.

### Why a separate `template.typ` owns all styling (decision, recorded)

A Typst template is a function. The generated document applies it once, with
`#show: template.with(title: ..., ...)`, and everything below that line becomes
the function's document argument. `template.typ` owns all styling and layout: the
page setup, the title block, the column toggle, and the heading style. The
emitter only ever produces two things: the template call with the frontmatter
mapped to arguments, and the translated body content. A new look later — an
IEEE-style template, for example — is a new `.typ` file and a frontmatter
selector, with no change to the parser or the emitter. We write our own minimal
template rather than import a public one: public templates are fixed-format for
one venue, and we need our own column toggle driven by our own frontmatter
schema. The template reaches the compiler as bytes in the `World`'s virtual
filesystem — a local file, not a package import.

### Why the running app never fetches from the network (decision, recorded)

An `#import "@preview/pkg:x.y.z"` line triggers Typst's package resolution: a
local-cache check first, then a network fetch on a cache miss. The fetch, when
it happens, is performed by the embedder's package-resolution glue inside its
`World` — never by the compiler itself. This spec's scope uses no such import,
so no network is involved on any target, and our minimal `World` implements no
package resolution at all. When a later spec depends on a Typst Universe
package — `mitex` included — we vendor it as a bundled asset, fetched once at
build time. The running app stays fully offline and behaves identically on the
native and WASM targets.

> **CORRECTED 2026-09-21, by `mpdf-002` Phase 4.** "Fully offline" has one exception:
> `md2pdf --fetch` downloads the images a document names by an `http` or `https` URL.
> The flag is off by default, so every run without it is as offline as before. The
> decision this section records is unchanged: the `World` resolves no packages, fonts
> are bundled, and `core` fetches nothing on any target. `mpdf-002` §2's "Why a URL is a
> name, and the caller fetches it" records why the fetch is the caller's.

### Why fonts are bundled, not discovered (decision, recorded)

The `World` receives fonts as in-memory bytes on every target, and a browser
sandbox has no OS font access at all. So `core` embeds its fonts at compile
time: the files live in `core/assets/fonts/`, and the default family is
Libertinus Serif (OFL license). `template.typ` names that family explicitly. No
target discovers fonts from the OS. The PDF therefore compiles identically on
every machine, which is what makes the Phase 1 exit gate reproducible.

### Why the emitter escapes and rejects, never guesses (decision, recorded)

Two rules keep the dialect honest. First, the emitter escapes every character
that Typst markup mode interprets in a text run — including `#`, `$`, `*`,
`_`, `` ` ``, `@`, `<`, `>`, `[`, `]`, `\`, and a line-leading `=`, `-`, or
`+` — so body text reaches the PDF verbatim: `$5` stays five dollars and never
opens math mode. Second, a construct outside the dialect — a list, emphasis, a
code block, a link — is an error: the CLI exits non-zero and names the first
unsupported construct and its line. Silently dropping or flattening content
would ship a PDF that lies about its source; a named error is the honest
failure, and support arrives construct by construct in later phases or specs.

> **CORRECTED 2026-12-28, by Phase 23.** The list above is what Typst interprets in *markup*.
> Straight after a call the emitter wrote, such as `#strong[…]`, Typst is still reading code, and
> there it also reads a `;`, a `(` and a `.` before a letter. Phase 23 has the emitter escape those
> three in that one place. The decision this section records is unchanged.

### The title block's spacing is too small, measured (decision, recorded)

**APPENDED 2026-08-31**, and **substantially corrected the same day by Phase 10's review
round 1, which falsified the mechanism a draft of this section asserted.** Both states are
written out, because the wrong one is the one a later reader will re-derive.

§2's styling decision above gives `template.typ` the title block, and both bundled looks
have written a spacing value into it since Phase 9. **The value is too small and the lines
overlap** — a defect rather than a taste question, which is said first because everything
else here follows from it.

**Measured 2026-08-31 through the shipped pipeline**, on `mpdf-005` Phases 7–9's own method:
a probe carrying `title`, `author` and `date`, compiled through the CLI and read with
`pdftotext -bbox`, which reports each line's own box rather than the grid `-layout` invents.
Boxes in points, article look:

| line | box top | box bottom | separation from the line above |
|---|---|---|---|
| title, 17pt | 66.63 | 86.01 | |
| author, 11pt | 83.24 | 95.78 | **−2.78** |
| date, 10pt | 94.71 | 106.11 | **−1.07** |

**The boxes overlap**, which is why the author rides up into the title's descenders. The
press-release masthead has the same defect by its own route — its title is a
`block(below: 0.5em)` and its author the block beneath — and measures **−2.03**.

**The cause is not what a draft of this section claimed, and the correction is the whole
reason this phase is a number per look rather than a rewrite.** That draft said the
`v(0.4em, weak: true)` was *discarded* at a paragraph boundary, and prescribed a structural
change — drop the `linebreak()`s, add `set par(spacing: 0pt)`, give each gap an explicit
non-weak `v()`. Round 1 falsified the safety net that claim implied, and re-measuring to
answer it falsified the claim itself. Under the **shipped** shape, varying only the value:

| `v(…, weak: true)` | 0pt | 2pt | 0.4em (= 4pt, shipped) |
|---|---|---|---|
| author box top | 79.24 | 81.24 | 83.24 |

**Weak spacing applies in full, linearly, slope exactly 1, with no threshold and no
collapse.** And the prescribed structure measures **identically at the same values** —
79.24 at `v(0pt)` and 81.24 at `v(2pt)` — so it buys nothing at all. Six points across the
two shapes fit one line, and the round's own independent readings (`0.8em` → +1.22,
`2em` → +16.00 of movement) sit on it.

**So the value is the bug, and the arithmetic says exactly how small it is.** `0.4em`
resolves against the block's **10pt body** and not against the 17pt title — the trap the
shipped value was already in, and `mpdf-005` Phase 9's coupling in a second place — so the
look asks for 4pt where the runs need **6.78pt** to clear zero between title and author and
**5.07pt** between author and date. Those two thresholds are the linear fit above read at
zero, and round 1 derived the second independently as "≈0.51em".

**What the rejected "obvious fix" actually measured, recorded because the draft read it
backwards.** Dropping the `linebreak()`s and making the spacing non-weak measured **+17.62**
and **+12.13**, and the draft took that as the fix overshooting its value. It is not
overshoot: without the `linebreak()`s each run becomes its own paragraph, so Typst's default
paragraph spacing lands *on top of* the value written. That is an argument for **keeping**
the `linebreak()`s, which is what the phase now does. **The sign is accounted for and the
exact size is not**: measured against the structural shape at the same 4pt value the
difference is **+20.4pt** where `par.spacing` defaults to 1.2em = 12pt, so something beyond
the default is in the sum. Recorded rather than chased, because the shape is rejected on the
equivalence measurement above and nothing turns on the remainder.

**Neither look needs a different *shape*, and the two need different *sites*** — measured
rather than assumed, and OQ-12's answer, resolved in review rather than deferred to build.

- **The article look's three runs share one `v` inside a `for` loop**, so one value cannot
  serve two joins that want different amounts. The fix splits the value by index and raises
  both: measured at `1.8em` and `0.9em` the separations become **+11.22** and **+3.93**.
- **The press release's masthead is three sibling blocks**, and the spacing goes on the
  **author block's `above:`** rather than the title block's `below:`. That is not a style
  preference: the title's `below:` also governs the gap between a *title-only* document's
  headline and its `divider`, which the gate forbids moving, and round 1 measured that route
  failing at `1.4em` for exactly that reason. Measured on the author block instead,
  `above: 1.0em` takes the **−2.03** to **+3.47** and leaves a title-only press release
  byte-identical.

**A wrapping headline's internal leading is not this defect and is not touched, and this
is true of both looks rather than only the obvious one.** The press-release look sets
`par(leading: 0.35em)` for a title that wraps, deliberately, and Phase 9 recorded why: two
lines of one headline measure **−2.90** apart. **The article look does the same thing
without a special rule** — a wrapped title measures **−1.92** between its own two lines,
under the shipped look and under the fix alike. Both are negative separations that are
correct, and together they are why the gate below is scoped to the joins *between* the three
keys rather than to every consecutive pair of boxes: the scoping is load-bearing in both
looks, not just where a leading was set by hand.

**The values are the look's**, on the seam every phase since Phase 2 has used, and there is
no frontmatter key: the author says what the title block says and the look says how far
apart it says it. The two bundled looks are free to disagree, and here they must, because
one is a centred float over two columns and the other a flush-left masthead over one.

**`mpdf-004` Phase 3's property is bent, and the bound is named rather than argued away.**
"No document's typeset output changes unless its author asks" cannot hold: every document
that carries a title block moves, and there is no key to condition the fix on — the same
bound `mpdf-005` Phase 6 recorded, reached from the same direction. What moves is a defect,
and an author who did not ask for the fix did not ask for the overlap either.

### Several authors, and the affiliation each of them belongs to (decision, recorded)

**APPENDED 2026-08-31.** `author` has been one free string since Phase 2 and OQ-3 fixed the
schema around it. A document with two authors has had nowhere to put the second.

**The constraint is the parser and it is a deliberate one.**
`core/src/frontmatter.rs:parse` refuses an indented line outright — *"nested keys are not
supported"* — so a YAML list is not available without reopening a decision the schema rests
on. A list is therefore a separator inside one line, and the whole design follows from that.

**`author` takes the list; there is no `authors` key.** `mpdf-005` Phase 8 wrote the rule
down while refusing `numbered` beside `6`: **this schema has no synonyms**. `author` and
`authors` would be exactly that, with the added trap that a document writing the wrong one
gets silence rather than an error. A one-name document is a one-element list, and its page
does not move.

**The separator is `;`.** A comma is what an author reaches for and it is refused:
`author: Po, Iva` is an ordinary way to write one person's name, and a comma-split turns
that person into two silently — the failure this project's §2 rule exists to prevent.
BibTeX's ` and ` was weighed and is the better-known convention; it fails the same way for
a rarer name, and it reads as prose where a list is meant, so a reader who has never seen
this dialect has to be told it is a list. A semicolon tells them.

**The marker rides the name, because nothing else in a flat schema carries the relation.**

```
author: Iva Po^1; Someone Else^2; A Third Person^1,2
affiliation: Anthropic, San Francisco; MIT, Cambridge
```

An affiliation is a *relation* between two lists, not a third string, and one line per key
leaves the marker as the only place to put it. `^1` is chosen over `(1)` because it says on
the page what it means in the source, and because a parenthesis inside a name is commoner
than a caret. `affiliation` is singular for the reason `author` is: one key, several
values, no synonyms.

**What crosses the seam is structure and not typography**, which is the whole of why this
does not widen into a paper template. `core` hands the look a list of names each with its
markers, and a list of affiliations; the look decides that a marker is a superscript
number, that affiliations set smaller and italic, one to a line, and that the authors run
on one line separated by commas. **Measured 2026-08-31**, in a probe with the two lists as
literal defaults on `core/assets/template.typ`: `super()` renders both the single and the
multiple marker — `A Third Person` reading `¹˒²` — with no package, no import, and nothing
added to `core/src/lib.rs:TypstWorld`.

**The call contract changes an argument's type, and that is the real cost of this phase.**
`author` has crossed as a string since Phase 2 and would cross as an array. `mpdf-005`
Phase 8 added a *seventh argument*, which is additive and costs a third look one parameter;
this changes one that exists, so a third look written against the shipped contract breaks.
The mitigation is honest rather than clever: **no third look exists**, the contract is
stated in exactly two places — `rules/pipeline.md` and `README.md` — and the alternative is
worse. That alternative is `core` joining the names back into one string, which puts
"comma or one per line" in the emitter and hands a look a rendered decision it is supposed
to make; that is the seam collapsing, and every phase since Phase 2 has held it.

**Three refusals, each naming the author's own line**, on `mpdf-004` §2's rule that the
error names what the author typed:

- **A marker naming an affiliation the document does not carry.** `^3` under two
  affiliations is a mistake with a silent failure mode — a superscript pointing at nothing —
  and Typst cannot catch it, because by then it is a number in a list.
- **An `affiliation` key with no marker anywhere.** The relation is unstated and no rendering
  of it is a guess worth making.
- **A marker that is not a number**, which is a typo in the one position where a typo would
  otherwise reach the page as text.

**Not refused, deliberately: an author with no marker in a document that has affiliations.**
A paper with three authors from one lab and a fourth from none is a real document, and
refusing it would break something nobody asked to have broken.

**CORRECTED 2026-08-31 by Phase 11's review round 1, which falsified three claims above.
Both states are written out, because the wrong one is what a later reader re-derives.**

**The refusals are four, not three; one of them is scoped rather than absolute; and the
line each names is not the one the sentence above promises.** "Three refusals, each naming
the author's **own** line" is wrong in that last respect as well: refusal 2's fault is in
`affiliation`, so that is the line it names. Phase 11's scope assigns all four.

- **The one-affiliation case relaxes refusal 2 rather than triggering it.** As written above,
  "an `affiliation` key with no marker anywhere" is refused — which makes the commonest real
  paper unwritable. One lab and three authors leaves the author two bad options: write `^1`
  on every name, which is the noise OQ-11 names, or write no marker and be refused. So
  **with exactly one affiliation the markers are optional**: a document that writes none is
  valid and every author belongs to that affiliation. Refusal 2 applies from **two**
  affiliations up, where the relation really is unstated. This is OQ-11's resolution and it
  is a *third* answer, neither of the two that question enumerated.
- **A fourth refusal: an empty name in the list.** `author: Iva Po;` splits to a second,
  empty element, which none of the three above covers and which reaches the look as a
  dangling separator. That is the silent flattening §2's escape-and-reject decision exists
  to forbid, so it is an error naming the line.

**The grammar is specified here rather than left to one clause**, because round 1 worked
real inputs through it and found four places two implementers would diverge:

- **Every element is trimmed**, on both lists and on each marker. `author: A^1; B^2` and
  `A^1;B^2` are the same document, and `^1, 2` and `^1,2` are the same markers — a trim is
  not a guess, and the spaced form is what an author actually types.
- **The name splits from its markers at the *first* `^`.** `A^B^1` is therefore refused by
  refusal 3 naming `B^1`, rather than guessed into a name `A^B`. A `^` inside a name is
  rarer than a typo in the marker, and §2 refuses rather than guesses.
- **A marker is a non-empty run of ASCII digits** after trimming, and indexes `affiliation`
  in written order, from 1.

**`author` crosses as `none` and never as `()` when the document wrote no author**, because
both looks guard the whole block on `if title != none or author != none or date != none` and
an empty array is not `none` — a keyless document would grow a title block. And **a
one-element Typst array needs its trailing comma**: `("Iva Po")` is a parenthesized string,
not an array, so `header` writes `("Iva Po",)`. Both are traps the emitter must be written
against, and neither was stated.

**"The contract is stated in exactly two places" is false**, and it is the mitigation's
load-bearing sentence. It is stated in four prose sites — `rules/pipeline.md` twice,
`README.md`, and both `core/assets/*.typ` header comments — and asserted mechanically by
`core/tests/golden_test.rs:every_bundled_template_meets_the_call_contract`. The mitigation's
substance survives, because **no third look exists** and that was always the real argument;
the count does not, and the undercount is what generated the close-out's missed sites. **The
honest count is five locations across four files** — round 2 caught this correction making
the same class of error it was written to fix.

**CORRECTED 2026-08-31 by Phase 12, after the shipped refusal was read by its first user as
saying an affiliation is always required.** Both states are written out, because the wrong
one is what a later reader re-derives.

**Refusal 1 above is stated absolutely and should not be.** "A marker naming an affiliation
the document does not carry" refuses `author: Iva Po^1` in a document with **no
`affiliation` key at all** — a state an author reaches by commenting the key out while
drafting, which is an ordinary move, and by writing the markers before the key. It stopped
the build over markers that state nothing.

**What the first user read it as is a fact about this bullet and not about the message**,
and round 1 caught a draft of this block blaming the wrong one. The shipped sentence had
already been reworded the same day to name both exits — *"add that key, or drop the
markers"* — and it still produced the reading "so an affiliation is always required",
because the bullet above is what the schema actually says and the bullet is absolute. A
message cannot talk an author out of a rule.

**The refusal now begins at one affiliation. With none, every marker is dropped and the
document compiles.** The case is not that dropping is harmless — it is which failure each
answer leaves *visible*.

- **The failure refusal 1 was written against is invisible**: `^3` among two real
  affiliations sets a superscript that points at nothing, in a byline where the other
  superscripts point at something, and no reader scans a byline for that. **That case is
  untouched from one affiliation up, `^0` with it.** At zero, `^0` is cleared like every
  other marker — round 1 caught a draft of this bullet claiming `^0` was untouched
  everywhere, which the scope below contradicts and the scope is right.
- **The failure a drop permits is self-evident**: an author who writes markers meaning to
  add the affiliations later, and forgets, gets a PDF with **no affiliation block anywhere**.
  That is not a defect a reader has to hunt for; it is the whole feature missing from the
  page. The cost is real and it is accepted, because it announces itself.

**This bends §2's escape-and-reject decision, and round 1 falsified the bound a draft of
this block named.** That draft said a marker "is not content: it is one end of a
**relation**, and at zero affiliations the relation has no other end." **The relation
argument proves too much, and this dialect already ships the counter-example.** A citation
key in a document with no `bibliography` is one end of a relation whose other end does not
exist, and `core/src/emit.rs:check_citations` **refuses** it rather than dropping it — for
the flattening reason. A separator that licenses dropping the marker licenses dropping the
citation, and nothing in this project wants that.

**The separator that actually holds is what the drop leaves on the page.** Dropping a
marker removes no glyph a reader could misread: `Iva Po^1` sets as `Iva Po`, which is a
name, correctly typeset, and nothing on the page is wrong. A citation is refused because its fallback puts
**wrong glyphs** in front of a reader — the escaped `\[\@smith2020\]` sitting in the
sentence — which is the thing the refusal prevents rather than something it causes. Round 2
caught a draft of this paragraph stating that mechanism backwards, as a hole in the sentence
and as brackets reaching the page. **§2's rule is about what a silent drop puts in front of a
reader, and here it puts nothing.** A later phase reaching for this
precedent has to answer that question and not the relation one.

**It is OQ-11's answer taken one step down in one respect and reversed in another, and both
halves are written out.** OQ-11 made the marker optional at exactly one affiliation, because
there the relation is redundant; at zero it does not exist, so a schema that lets an author
omit a marker where it says nothing and refuses one where it says nothing is answering the
same question two ways. **But OQ-11 also said a marker written anyway "is honoured and
reaches the page, because the author wrote it", and at zero this phase does not honour it** —
it cannot, there being nothing to point at. The continuity carries the optional half and
breaks the honouring half, and round 1 caught a draft claiming only the first.

**`core` clears the markers rather than the look ignoring them, and that is load-bearing.**
What crosses the seam is the truth about the document: a document with no affiliations has
authors with no markers, so `--emit-typst` shows `markers: ()` and neither look changes by a
character. A look asked to ignore markers when `affiliation` is `none` would be a second
place the rule lives, and the two would drift.

**Still four refusals in this document's telling, and now two of them are scoped rather than
one.** Refusal 2 begins at two affiliations, per OQ-11; refusal 1 begins at one. Refusals 3
and 4 — a marker that is not a number, and an empty element in either list — are
unconditional, because both are faults in what the author *typed* rather than in a relation
that may not exist. Both fire inside the line loop, before either scoped one can run.

**The shipped code carries a fifth that this document has never counted, and round 1 found
it.** `author: ^1` is an entry that is not empty and has no name, and
`core/src/frontmatter.rs` raises *"key 'author' has an entry with no name before its '^'"*
for it. That is a real refusal with a test of its own, landed by Phase 11 and covered by
neither its refusal 4 nor its count. It is recorded here rather than renumbered: the tally
has been wrong since Phase 11 shipped, this phase does not touch that arm, and a
renumbering would make every earlier sentence in this section read against a list it never
described.

## 3. Open questions

- **OQ-1** — ~~Which Typst crates does `core` need (compiler, PDF export), and
  what does a minimal `World` implementation look like in code?~~ **RESOLVED
  (2026-08-08):** `core` uses the `typst` crate for the compiler and `typst-pdf`
  for the PDF export. The minimal `World` supplies the standard library, the
  font book, the main source, the bytes of `template.typ`, the bundled fonts,
  and the current date. Landed in §2.
- **OQ-2** — ~~Where do fonts come from for the native CLI — bundled with the
  tool, or discovered on the system?~~ **RESOLVED (2026-08-08):** fonts are
  bundled and embedded at compile time on every target; the default family is
  Libertinus Serif; no OS font discovery anywhere. Landed in §2, "Why fonts are
  bundled, not discovered".
- **OQ-3** — ~~What is the exact frontmatter schema — the key names for `title`,
  `author`, and the column toggle, and the behavior on unknown keys?~~
  **RESOLVED (2026-08-08):** the schema is `title` (string, optional), `author`
  (string, optional), `columns` (`1` or `2`, default `2`). Absent frontmatter is
  valid, and every default applies. An unknown key, or an invalid `columns`
  value, is an error that names the key. Landed in Phase 2's scope; the §1
  example is settled, not provisional.

  > **CORRECTED 2026-09-25, by Phase 17.** The resolution above, and its "default `2`",
  > is kept as it was written. The article's default is now one column: a document that
  > leaves `columns` out gets `1` under either look, and two columns is the author's
  > `columns: 2`. The per-look resolution stays.

- **OQ-4** — ~~How does code content reach Typst verbatim — always the
  `#raw(...)` function form, or backtick fences with delimiter counting when
  the content itself contains backticks? One mechanism should serve both
  inline code and code blocks. Design call; blocks Phase 3's hostile gate
  case and Phase 4's fenced-block case.~~ **RESOLVED (2026-08-08):** the
  function form, always — `#raw("…")` inline, `#raw(block: true, lang: …)`
  for Phase 4's blocks. The content travels as a Typst string literal
  through `typst_string`; Phase 4 extends that escape with a newline as
  `\n`, which inline code never needs because CommonMark folds its line
  endings to spaces. No delimiter counting anywhere: one mechanism,
  deterministic for any content, reusing the escape that already exists.
  Landed in Phase 3's and Phase 4's scope.
- **OQ-5** — ~~How do tight and loose markdown lists map to Typst list
  spacing, and does the template own that look through `show` rules on
  `list` and `enum`? Design call; blocks Phase 4.~~ **RESOLVED
  (2026-08-08):** structurally, through Typst's own markup, which draws
  the same distinction markdown does: items that directly follow each
  other make a tight list, spaced by paragraph leading, and items
  separated by a blank line make a loose one, spaced by paragraph
  spacing. The emitter writes adjacent items for a tight markdown list
  and blank-line-separated items for a loose one — pulldown-cmark
  signals looseness by wrapping item content in paragraph events — and
  owns nothing about the look. Typst derives `tight` from exactly that
  adjacency and does not let a `set` rule override it, so tightness is
  not a template matter; every other list property (marker, indent, the
  spacing distances) remains one, and Phase 4 adds no such rule because
  the defaults already render the two forms distinguishably, which the
  gate pins. Landed in Phase 4's scope.
- **OQ-6** — ~~Does the header row of a table get a look of its own, and
  does `template.typ` own it through a `show` rule? Typst's default table
  sets the header row in the same body type as every other row:
  `table.header` carries the distinction semantically — it repeats the
  row across page breaks and tags it for assistive technology — but
  draws nothing differently. Markdown's pipe-table syntax draws the
  header distinction in the source, so a header row that renders
  indistinguishably from the body arguably flattens it — the worry OQ-5
  resolved for tight and loose lists, except there the Typst defaults
  already rendered the two forms distinguishably, and here they do not.
  Design call; blocks Phase 6's gate case (2).~~ **RESOLVED
  (2026-08-08):** yes, and the template owns it. `template.typ` gains
  `show table.cell.where(y: 0): strong`, so the header row is set in
  strong type; a GFM table has exactly one header row and it is always
  the first, so row 0 is the header by construction, and the bundled
  Bold and BoldItalic faces carry the result. The emitter owns nothing
  about the look, per §2's styling decision. Where OQ-5 found the
  defaults already rendering markdown's distinction, here they do not,
  so a rule is the honest floor — without it the PDF flattens a
  distinction the source draws. Because golden files pin emitter output
  only, gate case (2) pins the rule in `template.typ` itself. Landed in
  Phase 6's scope.
- **OQ-7** — ~~where does Typst place a footnote whose reference sits inside a
  table cell, and where does it place one in the two-column layout — the
  bottom of the column that holds the reference, or the bottom of the page?
  The two-column answer decides whether `template.typ` needs a rule of its
  own, which OQ-5 and OQ-6 are the two precedents for. Answerable from code
  (`typst-layout` 0.15.1's flush and footnote-placement path) during review.
  Blocks Phase 7's gate case (1) in its look claim only; a misplaced footnote
  would still compile.~~ **RESOLVED (2026-08-09), in review round 1:** the
  bottom of the column that holds the reference. `typst-layout` 0.15.1's
  composer keeps its footnote insertions per column, an entry too tall for
  its column spills into the next, and a reference inside a table cell is
  found by the composer's recursive frame search and placed by the same
  rule. That is the standard two-column article convention, so the phase's
  no-template-rule claim stands on OQ-5's precedent, and gate case (1)'s
  by-eye read confirms the answer rather than supplying it.

- **OQ-8** — ~~does the dialect refuse both math forms, and what does refusing
  them cost prose that converts correctly today? `Options::ENABLE_MATH` is what
  makes math reach the walk at all, and §1.1 parks LaTeX math via `mitex` for a
  later spec, so this phase's answer is a named error rather than support. The
  cost is the open part. pulldown-cmark 0.13.4 opens a math span at a `$` whose
  next byte is not ASCII whitespace and closes one at a `$` whose previous byte
  is not — the flanking test in its `firstpass.rs` scanner — so `it costs $5 or
  $10` stays text while `the range $5–$10` becomes math, and under a reject arm
  that second document stops converting where today it converts and prints
  exactly what its author wrote. Three answers are open: refuse both forms and
  accept the cost; refuse the display form only, which no prose produces by
  accident, and leave the inline form flattened with the gap still named; or
  leave the option off, which keeps `describe` claiming a rejection it cannot
  perform. Answerable from code for the mechanism, a design call for the cost.
  Blocks Phase 8's math half and its gate case (2).~~ **RESOLVED
  (2026-08-10), in review round 1: refuse both forms.** Each alternative
  preserves a flattening lie — the display-only answer keeps `$x$` printing
  literally while `describe` claims math is refused, and leaving the option
  off keeps all three unreachable arms and forfeits the property the phase
  exists to establish. §2's escape-and-reject decision names the error as
  the honest failure, and support is parked for `mitex` by §1.1, so the
  named error is the whole answer. The cost is accepted because it is
  bounded and has a one-character exit, both probe-verified against
  pulldown-cmark 0.13.4: `\$` suppresses the span and the dollar reaches
  the page as itself, the flanking rule already keeps `it costs $5 or $10`
  as text, and the corpus census finds no file that trips the rule. A
  document refused here gets an error naming math and its line, and the
  README's close-out documents the `\$` escape beside it. Landed in Phase
  8's scope.

- **OQ-9** — ~~does the press-release look carry a dateline, and where does that
  date come from? `core/src/lib.rs:TypstWorld::today` returns `None`
  deliberately: reading an OS clock would give `core` the OS access it exists
  to avoid, and it would make one document compile to two different PDFs on
  two machines, which is what the golden-file gate rests on. Its own comment
  records that no template needed a date. A press release conventionally
  carries one. Three answers are open: a fifth frontmatter key, `date`, an
  optional string the author writes, which leaves the reproducibility decision
  whole and costs one more key; the look omits the dateline, which ships a
  press-release template that a press release cannot use; or `today` starts
  answering, which contradicts a recorded decision and makes every golden
  compile-dependent on the day it ran. Design call, with the mechanism
  answerable from code. Blocks Phase 9's second template and its gate case
  (2).~~ **RESOLVED (2026-08-10), in review round 1: a fifth key, `date` —
  an optional free string, typeset verbatim.** The author writes the
  dateline; no clock is read anywhere, `today` stays `None`, and the
  reproducibility decision stands whole. The round added the fact that
  sharpens the clock option's rejection: `today` touches only the compile,
  never the emitted source, so its break would ship silently — byte-stable
  goldens over a PDF that differs by machine. Omitting the dateline ships a
  press-release look a press release cannot use. The key rides the existing
  `Frontmatter` → `header` → template-argument path; every bundled template
  accepts `date` and renders it when present — the article look beneath its
  author line, the press-release look as its dateline — because a key the
  author wrote that reaches no page is the vanishing §2 refuses. `header`
  names it on every call like the other three, which changes the second line
  of every shipped golden; Phase 3's import-line sweep is the precedent, and
  gate case (1) pins this one. Landed in Phase 9's scope.

- **OQ-10** — ~~may a template carry its own default for `columns`, and what
  would that cost? A press release is single-column by convention, and under
  Phase 9 as scoped its author must write `columns: 1` or get two columns,
  because `core/src/emit.rs:header` names every argument on every call and the
  template's own default therefore never applies. Letting the template decide
  means omitting the argument when the frontmatter left it out, which changes
  the second line of all twelve checked-in golden files and drops the property
  that `--emit-typst` shows the layout a document actually gets. Design call,
  and the blast radius is already counted. Blocks Phase 9's gate case (1),
  whose "no shipped golden file changes" claim is false under one answer.~~
  **RESOLVED (2026-08-10), in review round 1: no — a template carries no
  default that ever applies; the schema's `columns` default becomes
  per-template instead.** The schema is the shipped default's home, per
  `core/src/frontmatter.rs:Frontmatter::default`'s own comment, and the
  schema it stays — never the template, though within the file the
  convention's site is the parse-time resolution rather than the struct:
  an absent `columns` resolves at parse time to the selected look's
  convention — `2` for `article`, `1` for `press-release` — so `header`
  still names the argument on every call and `--emit-typst` keeps showing
  the layout a document actually gets. The Typst-side alternative — omit the
  argument and let the template's own default apply — would change the call
  line of the shipped goldens *and* drop that property, buying nothing the
  parse-time answer does not give. The round corrected the census: thirteen
  shipped goldens, not twelve, `strikethrough.typ` having landed the same
  day this phase was appended; `single_column.md` alone names `columns`
  explicitly. A press-release author therefore writes nothing and gets a
  single column, which is the point of choosing a look. Landed in Phase 9's
  scope.

  > **CORRECTED 2026-09-25, by Phase 17.** The resolution's "`2` for `article`" is kept
  > as it was written. The article's default is now one column: a document that leaves
  > `columns` out gets `1` under either look, and two columns is the author's
  > `columns: 2`. The per-look resolution stays.

- **OQ-11** — ~~with exactly one affiliation, does the marker appear at all? Most
  published templates drop it: one affiliation over any number of authors needs no
  relation, and a lone `¹` on every name is noise that says nothing. Against that, a
  document that gains a second affiliation would then see every marker appear at once,
  which is a page moving for a reason its author did not write. Two places could answer
  it and they are not equivalent — the **look**, which would make it typography and let
  the two bundled looks disagree, or the **schema**, which would make it a fact about the
  document and refuse a marker the single-affiliation case does not need. Design call.
  Blocks nothing in Phase 10; blocks Phase 11's gate case for the one-affiliation
  document, which cannot state what it reads.~~ **RESOLVED (2026-08-31), in Phase 11's
  review round 1: the schema answers, and it answers by making the marker optional rather
  than by refusing it — a third answer, neither of the two enumerated above.** With
  exactly one affiliation a document may write no marker at all, and every author belongs
  to that affiliation; a marker written anyway is honoured and reaches the page, because
  the author wrote it. The question presupposed that the schema's only move was a refusal,
  and the round found that reading makes the commonest real paper — one lab, several
  authors — unwritable: §2's refusal 2 would reject the unmarked form, leaving only the
  lone `¹` this question calls noise. The **look** answer was rejected for a reason the
  question did not carry: a look suppressing a marker decides a *fact* about the document
  (this relation is redundant) rather than a typographic one, and the two bundled looks
  disagreeing would mean one document reading as two. **The question's own worry — that a
  second affiliation would make every marker appear at once — does not arise under these
  rules, and round 2 caught a draft of this resolution accepting a consequence its rules do
  not produce.** A document with one affiliation and no markers that gains a second is
  *refused* by refusal 2, not silently re-rendered: the build stops and names the line until
  the author writes the markers the new relation needs. The page cannot move behind the
  author's back, which is a stronger answer than the one the question was willing to settle
  for. Landed in §2's correction and in Phase 11's scope, which carries the
  one-affiliation gate case this question said it blocked.
- **OQ-12** — ~~do the two looks need the *same* structural fix for the spacing, or only
  the same property? The article look's title block is a centred run inside one `align`;
  the press release's is three sibling `block`s in a masthead, and the measured **−2.03**
  has a different cause. One fix may not serve both, and a phase that assumes it does would
  ship a look whose numbers landed by luck. Measurement, and Phase 10's scope carries it.~~
  **RESOLVED (2026-08-31), in Phase 10's review round 1: neither look needs a *structural*
  fix, and the two need different *sites*.** The question presupposed a structural change
  the round measured to be a no-op — weak spacing applies linearly with no collapse, so the
  shipped shape and the prescribed one are identical at equal values. What is left is a
  value per join, and the sites differ: the article's three runs share one `v` in a `for`
  loop, so the value splits by index; the press release's spacing goes on the **author
  block's `above:`**, because the title block's `below:` also governs a title-only
  document's gap to its `divider`, and moving it fails the phase's own byte-identity case.
  Landed in Phase 10's scope, with §2 carrying both measurements.
- **OQ-13** — does the affiliation list belong to the title block alone, or does a later
  spec want it anywhere else? A footer, a running header and a first-page footnote are all
  places published documents put one, and `mpdf-003`'s desktop app has a footer design
  parked. Nothing in Phase 11 turns on the answer — the data crosses the seam either way
  and a second site is a `show` rule over content the look already has — but it decides
  whether the key is named for the title block or for the document, and a key named for
  the wrong one is a rename later. Design call, and cheap to hold: the name chosen in
  Phase 11 is `affiliation`, which is neutral between the two.

- **OQ-14** — does `core` need a warning channel at all? Phase 12 drops a marker that points
  at nothing and says so nowhere, because the alternative on offer was an error and the
  author had already been stopped by one. A third answer exists — warn on stderr and
  continue — and it was weighed and not taken, for a reason that is about the crate rather
  than about markers: `core`'s API returns a `Result` and has no second channel, so a warning
  would be a new return shape on `md_to_typst` and `md_to_pdf`, threaded through `cli`, the
  desktop app and the WASM build, for one message. Phase 1 shipped a stderr warning for a
  stripped frontmatter block and Phase 2 removed it, so the precedent runs both ways.
  **Nothing in Phase 12 turns on the answer** — a warning is additive to a document that
  already compiles — but a second construct wanting one would make this a real question, and
  the first is the cheapest place to notice that. Design call, cheap to hold.
- **OQ-15** — what keeps `THIRD-PARTY-LICENSES.md` current? *(design call, raised by Phase
  13 and deliberately not answered by it)* The file is generated by
  `tools/third-party-licenses.py` from the resolve graph, and Phase 13 compiles it into the
  binary — so the binary cannot drift from the repository, and nothing yet stops the
  repository drifting from `Cargo.lock`. **Regenerating it needs the registry sources
  unpacked**, because the licence texts are read out of the crates themselves rather than
  copied into the tool, and a CI runner that has only fetched crates does not have them.
  Three answers are open. Split the check in two, and assert in CI only the half that is
  cheap — the crate *list* against `cargo metadata`, which needs no sources — leaving the
  texts to a deliberate local run. Run the generator in `test.yml` behind a `cargo fetch`
  and whatever unpacks the sources, paying the time on every push. Or accept the drift as
  bounded and say so: the generator walks the resolve rather than an enabled feature set,
  so it over-lists by eight crates today, and a stale file that over-lists is wrong in the
  direction that costs a reader nothing. **Nothing in Phase 13 turns on the answer** —
  every clause of its gate reads the committed file, whatever that file says — and the
  question becomes real the first time a dependency is added or removed. Named here so
  that phase meets it as a recorded question rather than a discovery.
- **OQ-16** — ~~how does an author ask for a contents page? Three answers were weighed.
  Always there in a chapter look: no key, nothing to learn, but a novel often has none,
  short course notes need none, an author who wants it gone has no way to say so, and the
  depth would be fixed too. A key on every document, as an argument: it fits the rule so
  far, that the author decides whether and the look decides how, but it moves every golden
  file and asks two looks about a page they do not have. A key that crosses only when
  asked, which was recommended: the same rule, no golden moves, and it reads like
  `headings: 2`. The default was open as much as the key. Design call, raised by Phase
  22.~~ **RESOLVED (2026-12-27), by the author, before Phase 22's review: a key that
  crosses only when asked.** `contents: 2` names the deepest level the page lists. `none`
  is the default in every look, so a document that says nothing never gets a page it did
  not ask for. `article` and `press-release` refuse any depth, with the error Phase 22
  gives, and could be given the page later without a new key.
- **OQ-17** — how is a footnote inside a heading set without breaking the heading?
  *(defect in shipped work, found while drafting Phase 19, measured 2026-12-27 on the
  shipped engine under both `article` and `press-release`)* The smallest document that
  shows it:

  ```markdown
  # One[^n] two

  [^n]: Note.
  ```

  The heading comes out as *One¹* alone, and *two* falls out of it into a body paragraph
  of its own. There is no error. The source is `= One#footnote[Note.]<fn-1> two`: Typst
  ends a heading at a label, and the emitter writes one after a footnote's first
  reference. So a note at the *end* of a heading is safe only while it is cited once, and
  a second reference to a note already cited is safe too, since it writes no label. In
  both, the heading keeps its anchor. *(Corrected 2026-12-27: this first called a note at
  the end of a heading safe without the condition.)*

  **One more case for the footnote phase** (2026-12-27): a note first cited at the end of
  a heading, and cited again.

  ```markdown
  # One[^n]

  Text[^n].

  [^n]: Note.
  ```

  It fails to compile in every look, with *"referenced element should be a footnote"*: the
  label written after the first reference lands on the heading.

  A second defect sits beside it: **a `#` inside a footnote's definition costs the
  document every anchor it has.** `text[^n]` with `[^n]: # Inside` compiles, sets
  *Inside* as a heading in the note, and returns no anchor for any heading. Typst counts
  that heading and the emitter does not: a definition hands back its images, names and
  citations, but not its headings, and `core/src/lib.rs:anchors_from` answers an empty
  list when the two counts differ.

  Both are in every look and older than Phases 19 to 22, which neither fix nor worsen
  them. **Decided by the author on 2026-12-27: the footnote inside a heading gets a phase
  of its own, after the release those four go out in.** Open is how it is fixed, and
  whether the second defect goes with it.

  **RESOLVED (2026-12-31), in Phase 24**, which takes both defects: the words of such a heading
  go inside a content block, and a heading in a note is left out where the anchors are paired.
- **OQ-18** — how does bold or slanted text that begins with a number and a full stop stay in
  its line? *(defect in shipped work, found in Phase 24's review, measured 2026-12-31 on 0.5.0)*
  `**1. One** two` prints *1. One*, and *two* on a line of its own; `Text *3. x* end.` takes three
  lines. There is no error. The source is `#strong[1. One] two`: a content block begins a line to
  Typst, and a number and a full stop there begin a numbered list. The escape rule looks at the
  line in the buffer, and that begins with `#strong[`. It is in every look, in bold, slanted and
  struck text, in a heading, in the text and wherever else those can stand. A link's text is right,
  because it has a buffer of its own. In a chapter's title it does more: `# **1. One[^n]** two`
  prints the note a second time on the contents page, because `bare` does not look inside a list. Answerable from the code; it needs a phase, and blocks
  none. Phase 24 does not touch it. **RESOLVED (2026-12-31), in Phase 27:** a `[` the emitter wrote
  begins a line for the escape rule, as a newline does. A keyword was one more place. A link's text is
  right only without a space before the number, and so is a caption: the rule passes over spaces.

## 4. Implementation phases

Strictly sequential; each is one plan-mode pass. Each states the observable it
produces and carries a checkable exit gate.

### Phase 1 — end-to-end pipeline behind a CLI
*Produces the observable: yes — a PDF compiled from one markdown file.*

- **Scope:** Create the Cargo workspace with the `core` and `cli` crates. In
  `core` (`core/src/lib.rs`, `core/src/emit.rs`): parse markdown with
  `pulldown-cmark`; walk the event stream and emit Typst markup for section
  headings and paragraph text only. Markdown heading levels 1–6 map to Typst
  headings of the same level. Escape text runs and reject out-of-dialect
  constructs, per the dialect decision in §2. Strip and ignore a leading
  frontmatter block, with a warning on stderr — Phase 2 parses it. Compile the
  Typst source to a PDF in-process via the `typst` and `typst-pdf` crates, with
  the bundled fonts (§2). Ship a minimal `template.typ`
  (`core/assets/template.typ`) that owns the page setup and the heading style;
  supply it to the compiler as bytes in the `World`'s virtual filesystem. The
  emitter output applies it with `#show: template.with()` and then adds the
  translated body, per the styling decision in §2. Expose two functions:
  `md_to_typst(md: &str) -> Result<String>` and
  `md_to_pdf(md: &str) -> Result<Vec<u8>>`. In `cli` (`cli/src/main.rs`):
  `md2pdf input.md [-o output.pdf]` — `-o` defaults to the input path with its
  extension replaced by `.pdf`; errors go to stderr with exit code 1. The
  `--emit-typst` flag prints the generated Typst source instead of compiling.
  That output targets the `World`'s virtual filesystem; it serves inspection,
  not a standalone external `typst compile`.
- **Exit gate:** Golden-file tests, three cases. (1) A fixture with headings
  and paragraphs produces Typst source that matches a checked-in golden file;
  the CLI run on it writes a PDF that starts with the `%PDF` magic bytes and is
  non-empty; the `--emit-typst` output equals the golden file. (2) A hostile
  fixture whose body text contains `#`, `$`, `*`, `_`, a backtick, `@`, `<`,
  `>`, `[`, `]`, `\`, and a line-leading `=` compiles the same way, and its
  golden file shows every one of them escaped. (3) A fixture with a bullet list
  — an unsupported construct — makes the CLI exit non-zero with a message that
  names the construct and its line.
- **Close-out:** Seed `rules/pipeline.md` with all five frontmatter keys the
  methodology's §8.1 requires, with `sources: [core/src/lib.rs,
  core/src/emit.rs, core/assets/template.typ, cli/src/main.rs]`. One push.

### Phase 2 — frontmatter and column layout
*Produces the observable: yes — a PDF whose layout the frontmatter controls.*

- **Scope:** Parse the YAML frontmatter block in `core/src/frontmatter.rs`,
  with the schema OQ-3 resolved: `title` (string, optional), `author` (string,
  optional), `columns` (`1` or `2`, default `2`). Absent frontmatter is valid,
  and every default applies. When `title` and `author` are absent, the template
  omits the title block. An unknown key, or a `columns` value other than `1` or
  `2`, is an error that names the key. The emitter maps the frontmatter to
  arguments of the template call — `#show: template.with(title: ...,
  author: ..., columns: ...)` — and gains no styling logic of its own. Extend
  `template.typ` to own the title block and the column toggle: a **two-column
  layout by default**, single-column when `columns: 1`. This phase removes
  Phase 1's strip-and-warn behavior.
- **Exit gate:** Golden-file tests, four cases. (1) A fixture whose frontmatter
  has `title` and `author` but no `columns` key produces Typst source that
  matches its golden file — the two-column default — and compiles to a PDF that
  starts with the `%PDF` magic bytes. (2) A fixture with `columns: 1` does the
  same for the single-column layout. (3) The generated Typst source contains
  the title and the author. (4) A fixture with an unknown frontmatter key makes
  the CLI exit non-zero with a message that names the key.

  > **CORRECTED 2026-09-25, by Phase 17.** This phase's "two-column layout by default",
  > and gate (1)'s "the two-column default", are kept as they were written. The
  > article's default is now one column: a document that leaves `columns` out gets `1`
  > under either look, and two columns is the author's `columns: 2`. The per-look
  > resolution stays.

- **Close-out:** Add `core/src/frontmatter.rs` to `rules/pipeline.md`'s
  `sources`, then update the rule against them. One push.

### Phase 3 — inline constructs
*Produces the observable: yes — a PDF from prose that Phase 2 rejects.*

The aim of Phases 3–5 together: **an ordinary markdown article converts
unmodified.** The dialect is the bottleneck — real prose contains emphasis
and inline code, and today one pair of backticks is a fatal error.

- **Scope:** In `core/src/emit.rs`: map five constructs that today reach the
  reject arm. Emphasis wraps its translated content in `#emph[…]` and strong
  emphasis in `#strong[…]` — the function forms, not Typst's `_…_`/`*…*`
  markup, because Typst's delimiters are word-boundary sensitive and
  CommonMark permits intraword emphasis: through `_…_`, `foo*bar*baz` would
  render literal underscores and `*foo*bar` would fail to compile with an
  unnamed error, each breaking the §2 faithfulness decision in its own way.
  Inline code becomes `#raw("…")` per OQ-4's resolution, its content a Typst
  string literal through `typst_string` — never the markup escape — so it
  reaches the PDF verbatim. A hard line break becomes Typst's `\` line
  break, a `\` followed by a newline — a `\` followed directly by text is an
  escape sequence instead. A thematic break becomes a call to `divider`, a
  column-width horizontal rule, which `template.typ` exports beside
  `template`; the emitter names it and owns nothing about its look, per the
  styling decision in §2. The header's import line becomes
  `#import "template.typ": template, divider` on every document, so all four
  checked-in golden files change on that line. The escape rule for plain
  text runs is unchanged: the emitter writes the calls itself, and body text
  inside and around them stays escaped.
- **Exit gate:** Golden-file tests, three cases, plus the full existing
  golden suite, which the import-line change touches. (1) A fixture with
  emphasis, strong emphasis, inline code, a hard break, and a thematic break
  produces Typst source matching its golden file and compiles to a PDF with
  the `%PDF` magic bytes. (2) A hostile fixture whose inline code contains a
  backtick, a `#`, a `$`, and a `\` shows in its golden file the `#raw`
  string literal with only the `\` string-escaped — the markup escape never
  applied. (3) A bullet list still exits non-zero naming the construct —
  rejection survives the widening.
- **Close-out:** Update `rules/pipeline.md`'s dialect section and the
  README's "What the markdown may contain" against the code. One push.

### Phase 4 — block constructs
*Produces the observable: yes — a PDF from documents with lists, code
blocks, and quotes.*

- **Scope:** In `core/src/emit.rs`: bullet lists become `- ` items and
  ordered lists `N. ` items, keeping a non-`1` start number and nesting by
  indentation; a tight list's items sit on adjacent lines and a loose
  list's items are separated by a blank line, per OQ-5's resolution.
  Fenced and indented code blocks become block-level raw content, encoded
  per OQ-4's mechanism, with one trailing newline stripped from the
  block's content when present: pulldown-cmark reports the final line's
  terminator as part of the content, and a string literal that kept it
  would typeset a phantom empty line after every code block. A fence's
  language tag — the first word of its info string — is carried through
  for Typst's highlighting; an indented block, or an empty info string,
  yields no `lang` argument. Block quotes become Typst's `quote`, block
  form; as with lists under OQ-5, Phase 4 adds no quote rule to the
  template — the default look stands, and any future styling is a
  `template.typ` rule per §2's styling decision. List items, not lists
  alone, stop being errors. The Phase 1 fixture
  `tests/fixtures/unsupported_list.md` is deleted, and every test keyed
  to a list rejection — the two on that fixture, and the inline list in
  `line_numbers_survive_a_frontmatter_block` — moves to a construct this
  spec still excludes: a table. The parser gains `Options::ENABLE_TABLES`
  for exactly that rejection: without it, pulldown-cmark reads a pipe
  table as paragraph text, so the pipes would reach the PDF as prose and
  the reject arm would never see the construct it is meant to name.

  > **CORRECTED 2026-09-21, by `mpdf-012` Phase 1.** *"Fenced and indented
  > code blocks become block-level raw content"* is no longer true of one tag:
  > a fence tagged exactly `mermaid` becomes a diagram, drawn to SVG in
  > process and sized by the look's `diagram` function. Every other tag, the
  > case-varied ` ```Mermaid ` among them, and every indented block are still
  > raw content with the language carried through, so Mermaid source can still
  > be shown as a listing. See `specs/diagrams_mermaid_spec.md`;
  > `rules/pipeline.md` is what tracks the code.
- **Exit gate:** Golden-file tests, three cases, plus the full existing
  suite, which the option change and the test migration touch — no
  shipped golden file changes, because no existing fixture contains a
  pipe table. (1) A fixture with a nested bullet list, an ordered list
  starting at 3, a loose item holding two paragraphs, a fenced code block
  with a language tag, an indented code block, and a block quote matches
  its golden file and compiles to a PDF with the `%PDF` magic bytes.
  (2) A tight list
  and a loose list of the same items produce Typst source that differs
  exactly in the blank lines between the loose items — Typst derives
  `tight` from that adjacency, per OQ-5 — pinned by the golden file, and
  both compile. (3) A fixture with a table makes the CLI exit non-zero
  naming the construct and its line.
- **Close-out:** Update `rules/pipeline.md`'s dialect section and the README
  against the code. One push.

### Phase 5 — links
*Produces the observable: yes — a PDF whose links resolve.*

- **Scope:** In `core/src/emit.rs`: inline links, reference links (already
  resolved by `pulldown-cmark` — the full, collapsed and shortcut forms
  all arrive as the same `Tag::Link`, so there is no `link_type`
  distinction to draw), and autolinks become `#link("url")[…]`, the URL
  through the string-literal escape that `typst_string` already
  implements, the link text translated as normal inline content. An email
  autolink's destination arrives as the bare address, so the emitter
  prepends `mailto:`. Two link shapes are errors that name the construct
  and its line, per the §2 escape-and-reject decision: an empty
  destination — `[text]()` is legal CommonMark, and `#link("")` fails
  Typst's compile with an error naming neither construct nor line, the
  first input-dependent break of the guarantee that generated source
  always compiles — and a non-empty link title, which neither Typst's
  `link` nor the PDF can carry, and which dropping silently would
  flatten. Images stay errors: they need file access, and the `World`
  holds exactly two files by design — a later spec's subject, not a
  construct.

  > **CORRECTED 2026-12-29.** *"Two link shapes are errors"* is three. An address in angle
  > brackets inside a link, `[<https://a.example>](https://b.example)`, made the converter panic,
  > because the walk has room for one open link. It is an error now, `link inside a link`, at the
  > line of the inner address. Inside a citation, `[@key <https://a.example>]`, it is
  > `link inside a citation`, since the author wrote no link around it. A nested link is not
  > written to the PDF: a reader could not tell which address a click opens. §2's decision to
  > refuse by name and line is unchanged. `rules/pipeline.md` is what tracks the code.
- **Exit gate:** Golden-file tests, three cases; no shipped golden file
  changes, because `link` is a standard-library name and the import line
  is untouched. (1) A fixture with an inline link, a reference link, an
  autolink, and an email autolink matches its golden file — every URL in
  a string literal, the `mailto:` prefix present, the link text escaped —
  and compiles to a PDF with the `%PDF` magic bytes. At least one URL is
  hostile, carrying a `#` and a `"`, so the golden shows the string
  escape doing the work the markup escape must not. (2) An image makes
  the CLI exit non-zero naming the construct and its line. (3) A link
  with an empty destination, and a link with a title, are each an error
  naming the construct and its line.
- **Close-out:** Update `rules/pipeline.md`'s dialect section, the README
  and `samples/article.md` against the code; the sample gains a real link
  and an email autolink, which is what keeps the corpus check from
  passing vacuously — the README holds no link construct outside code
  fences, so on its own it would demonstrate nothing about this phase. The
  corpus check closes the ladder: the repository's own README and the
  sample both convert without error, or the gap is named in the review
  record. One push.

### Phase 6 — tables
*Produces the observable: yes — a PDF from documents with pipe tables.*

Appended 2026-08-08, after Phase 5 shipped, per the methodology's §6.1: the
dialect is this spec's subject, and a construct migrating from the reject
set to the supported set is the same widening Phases 3–5 performed.

- **Scope:** In `core/src/emit.rs`: GFM pipe tables become Typst's `table`.
  `Tag::Table(alignments)` opens a frame beside `ListFrame`; the column
  count is the alignment vector's length, and every row arrives with
  exactly that many cells — pulldown-cmark pads a short row with empty
  cells and drops excess ones, following GFM, so the emitter never counts
  cells itself. The call is `#table(columns: N, align: (…),
  table.header([…], …), […], …)`: an integer `columns` yields N auto-sized
  columns; the header row travels as `table.header`, which is what repeats
  it across page breaks and carries the accessibility tagging; each cell
  is a content block whose content is translated as normal inline content
  — a GFM cell holds inline content only, so emphasis, code and links
  inside cells arrive through the arms that already exist, each cell opens
  a buffer on the existing stack, and the markup escape on cell text is
  what keeps a `]` in a cell from closing its block. Alignments map
  `None → auto`, `Left → left`, `Center → center`, `Right → right`; when
  every column is `None`, the `align` argument is omitted. Per OQ-6's
  resolution, `template.typ` gains `show table.cell.where(y: 0): strong`,
  the header row in strong type — the emitter owns nothing about the
  look, per §2's styling decision. The rejection moves: `describe` drops
  its table arms, and the four tests keyed to a table rejection resolve
  in two ways. The two on `tests/fixtures/unsupported_table.md` are
  deleted — Phase 5's image tests already assert the same shape at both
  levels — and that fixture with them. The inline pipe tables in
  `line_numbers_survive_a_frontmatter_block` and
  `a_frontmatter_error_wins_over_a_later_construct_error` become images,
  which keeps the second testing frontmatter precedence over a construct
  error rather than passing vacuously once a table stops being one.
  `Options::ENABLE_TABLES` stays on, now serving support rather than
  rejection, and the comment above it — which says tables are outside
  the dialect — is rewritten to say so.
- **Exit gate:** Golden-file tests, three cases, plus the full existing
  suite, which the `describe` change and the test migration touch; no
  shipped golden file changes, because `table` and `table.header` are
  standard-library names and the import line is untouched. (1) A fixture
  whose table carries a default, a left, a center and a right column,
  emphasis, inline code and a link inside body cells — the inline code
  stays out of the header row, because `show raw` names Libertinus Mono,
  only its regular face is bundled, and Typst synthesizes no bold, so
  `strong` could not carry a code span there — an escaped pipe in a
  cell, and one body row a cell short matches its golden file — the
  short row padded with an empty cell — and compiles to a PDF with the
  `%PDF` magic bytes. (2) The golden shows the header row inside
  `table.header(…)`, and the header rule is pinned where it lives: a
  test reads `core/assets/template.typ` and asserts the `show` rule on
  row 0 is present — golden files pin emitter output only, so the
  template's side of OQ-6 needs its own artifact — and case (1)'s
  compile exercises the rule. (3) An image still makes the CLI exit
  non-zero naming the construct and its line — rejection survives the
  widening, through the migrated tests.
- **Close-out:** Update `rules/pipeline.md`'s dialect section, the README
  and `samples/article.md` against the code; the sample gains a real
  table, which is what keeps the corpus check from passing vacuously —
  neither corpus file holds a pipe table today. The corpus check repeats:
  the repository's own README and the sample both convert without error,
  or the gap is named in the review record. One push.

### Phase 7 — footnotes
*Produces the observable: yes — a PDF whose footnotes sit at the foot of the
page, from documents that today print their bracket syntax as prose.*

Appended 2026-08-09, after Phase 6 shipped and after `mpdf-002` shipped, per
the methodology's §6.1: the dialect is this spec's subject, and a construct
migrating from the reject set to the supported set is the same widening
Phases 3–6 performed. Footnotes are not citations; §1.1 parks citations and
a bibliography for a later spec, and this phase does not touch them.

The motivation is sharper than the earlier widenings, because a footnote is
not rejected today — it is flattened. `Options::ENABLE_FOOTNOTES` is not set,
so `[^1]` never reaches the reject arm and `core/src/emit.rs:describe`'s
footnote arms are unreachable. The parser reads the reference and the
definition as ordinary text, the escape rule escapes the brackets, and the
PDF prints `[^1]` and `[^1]: The source.` as prose. That is the §2
faithfulness failure the escape-and-reject decision exists to prevent, and it
is a shipped bug against a shipped decision rather than a missing feature.
Strikethrough and math flatten the same way and stay out of scope here; the
close-out names that gap.

- **Scope:** In `core/src/emit.rs`: set `Options::ENABLE_FOOTNOTES`, and map
  the two events it produces. The parser resolves a reference against its
  definition across the whole document before the walk begins — verified
  against pulldown-cmark 0.13.4 at drafting — with three consequences the
  design leans on: a definition may sit before or after the references to it;
  a reference with no definition produces no event at all and stays literal
  text, exactly as an unresolved reference link does; and the match runs
  under Unicode case folding — the parser keys its label map by `UniCase` —
  while the events carry each label's original spelling, so `[^A]` cites a
  definition written `[^a]:`. Every `Event::FootnoteReference` that arrives
  therefore has a definition somewhere in the document, no error shape is
  needed for a dangling reference, and everything below that touches a label
  — the map, citedness, the generated names — runs over the parser's own
  folded equivalence, through the `unicase` crate the parser itself uses,
  already in the tree as its dependency. Keying by the raw spelling would
  miss on valid input and misreport a cased pair as uncited.

  A definition that arrives after its reference is what the mechanism must
  answer, because Typst's `footnote` takes its content at the reference site.
  The emitter therefore walks the event stream **twice**. Pass 1 enters only
  the `Tag::FootnoteDefinition` regions, translates each one through the arms
  that already exist, and collects the set of folded labels the document
  references; it stores results and never raises — each region lands in the
  map as its content string or as the first error its translation produced.
  Pass 2 emits the document: the frontmatter parses where it always has, a
  body construct errors where it stands, and when the walk reaches a
  definition's region it surfaces that definition's stored error — or the
  uncited-definition error below — before skipping it. So every error, in
  either pass's territory, surfaces at its document position, the first one
  in document order is the one reported, and the shipped precedence — a
  frontmatter error wins over a later construct error — holds unchanged. A
  definition's content opens a buffer on the existing stack, as a list item
  and a table cell already do, so block content inside a definition — a
  second paragraph, a list, a code block — arrives through the arms that
  serve it everywhere else.

  **CORRECTED 2026-08-18, by `mpdf-005` Phase 3: "the first one in document
  order is the one reported" now has exactly one exception, and the sentence
  above states it without qualification.** A cross-reference to a name the
  document does not declare is checked *after* the walk, because a reference may
  precede its declaration and a pre-pass that found declarations would have to
  re-run the walk that decides them. The walk still aborts at the first construct
  error, so a document carrying a bad reference on line 3 and a raw HTML block on
  line 5 reports the HTML. **That is the whole of it** — every other error, in
  either pass's territory, still surfaces at its document position, and the
  frontmatter precedence is untouched. The original is kept because the claim it
  makes about *this* phase's two passes is unchanged and still true;
  `rules/pipeline.md` carries the corrected wording, since that is the artifact
  that tracks the code.

  **WIDENED 2026-08-18, by `mpdf-005` Phase 4: the exception is still one check
  and it now refuses two things.** That same after-the-walk pass also refuses a
  reference to a *display equation* in a document that did not set
  `equations: numbered`, because Typst fails the whole compile on one and its
  message names neither line nor key. The exception the note above records is
  unchanged in kind — one check, run late, over references — and the earliest
  line is the error across both classes together. Recorded because the note
  enumerates its one class by name, and a later reader meeting the second in the
  code would have no way to tell an omission from a regression.

  The first reference to a label emits `#footnote[…]<fn-N>` and every later
  reference to that same label emits `#footnote(<fn-N>)`, which is Typst's
  own documented form for pointing at a footnote that already exists; `N`
  counts folded labels by first use. The user's own label text never reaches
  the output: a markdown label may hold any characters and a Typst label may
  not, and generating the name removes the escaping question rather than
  answering it. No collision is possible, because the dialect has no syntax
  for a Typst label and the markup escape covers `<` and `>` in body text.
  The emitter writes no numbers at all — Typst numbers footnotes in
  placement order, which is the order GFM numbers them in.

  Three shapes are errors that name the construct and the line, per §2's
  escape-and-reject decision. A **definition that no reference cites** would
  reach no page, and content that vanishes is the failure that decision
  exists to prevent; GFM drops it, and this dialect does not drop. The error
  names the definition's own line. A **second definition for a label already
  defined** — under the fold, so `[^A]:` repeats `[^a]:` — is refused the
  way the frontmatter refuses a repeated key: the parser resolves every
  reference to one body, the map would keep one and lose the rest, and a
  choice between bodies is a guess the dialect does not make. The error
  names the second definition's line. A **footnote reference inside a
  footnote definition** is refused for now: the probe confirms an inner
  definition arrives as a sibling at the top level rather than nested, so
  resolving one would mean a recursive substitution with a cycle check, for
  a construct real articles do not carry. Rejecting it keeps pass 1 free of
  recursion and makes a cycle unreachable.

  > **CORRECTED 2026-12-29.** *"Three shapes are errors"* is four, and *"an inner definition
  > arrives as a sibling at the top level rather than nested"* holds only for one indented
  > straight under another. A definition in a quote or a list inside another definition arrives
  > nested. Pass 1 refused it and recorded nothing for its label, so a reference to it above the
  > notes made the converter panic. It is recorded now, with the outer definition's error, and
  > the rule of this phase holds: the first error in document order. That is `footnote definition
  > inside a footnote definition` at the inner definition's line, unless the outer one is cited
  > nowhere or holds an earlier fault. `rules/pipeline.md` is what tracks the code.

  `describe` changes shape the way Phase 6 changed it: the two
  footnote-definition arms drop, because pass 1 and pass 2 handle the
  construct. The `FootnoteReference` arm stays, because one place still
  rejects it — an image's alt text, whose capture flattens to a plain
  string, and a footnote cannot render inside one.

  > **CORRECTED 2026-09-25, by Phase 16.** The paragraph above is kept as it was
  > written. Its premise was never measured, and it is false: pulldown-cmark 0.13.4
  > never delivers a `FootnoteReference` inside an `Image`. A `[^1]` inside `![…]`
  > claims its own `]` first, and the image never forms, so the arm it kept
  > refused nothing. Phase 16 retires it.

  `image_paths`' list gains a definition's images at the point of that
  definition's first reference, not at the position the definition is
  written, so the list still runs in the order a reader meets the images.
  Every definition is cited, because an uncited one is an error, so no asset
  is ever demanded for content that will not render.

  `template.typ` gains no rule, on OQ-5's precedent rather than OQ-6's: the
  Typst default already sets a footnote apart, with a superscript marker, a
  separator, and the note at the foot. OQ-7's resolution confirms the claim
  for the two-column layout — the note lands at the foot of the column that
  holds its reference.

- **Exit gate:** Golden-file tests, three cases, plus the full existing
  suite, which the option change touches; no shipped golden file changes,
  because `footnote` is a standard-library name, the import line is
  untouched, and no checked-in fixture holds a `[^` run — verified at
  drafting. (1) A fixture carrying a definition that follows its reference, a
  definition that precedes one, a single label referenced twice — the second
  reference spelled in a different case, which pins the fold — and a
  definition holding emphasis, inline code, a second paragraph and a list
  matches its golden file — the first use `#footnote[…]<fn-1>`, the repeat
  `#footnote(<fn-1>)`, no user label text anywhere in the output, and no
  definition left in the body — and compiles to a PDF with the `%PDF` magic
  bytes. The PDF is read by eye once, confirming OQ-7's code-resolved answer
  on the page. (2) Each error shape names its construct and its line: a
  definition no reference cites, a second definition for a label already
  defined — its two spellings differing in case, pinning the fold on the
  error path too — and a footnote reference inside a definition. A
  frontmatter error still wins over a definition error later in the
  document, pinning the pass-2 error order. (3) A raw HTML block still exits
  non-zero naming the construct and its line at both levels — rejection
  survives the widening.
- **Close-out:** Update `rules/pipeline.md`'s dialect section, the README and
  `samples/article.md` against the code; the sample gains a real footnote,
  which is what keeps the corpus check from passing vacuously — no corpus
  file carries one today. Two claims are corrected rather than extended, in
  the rule and in the README both: "everything else is an error" is not true
  of strikethrough and math, which flatten to escaped text the way footnotes
  do today, and the rule's own list names them as errors. Naming that gap is
  this phase's obligation; closing it is not, and it wants a phase of its own
  or a plain bug fix, since the decision it implements is already shipped.
  Two ordering statements move with the `image_paths` change: the doc
  comment on `core/src/lib.rs:image_paths` says document order and becomes
  reader order — a definition's images at its first reference — and the
  rule's shopping-list line, which claims no order today, gains the same
  statement. The corpus check repeats: the
  repository's own README and the sample both convert without error, or the
  gap is named in the review record. One push.

### Phase 8 — the constructs the reject arm names but never sees
*Produces the observable: yes — a PDF whose struck text is struck, from
documents that today print their tildes as prose.*

Appended 2026-08-10, after Phase 7 shipped, per the methodology's §6.1: the
dialect is this spec's subject, and this phase closes the gap Phase 7's
close-out was obliged to name rather than opening a subject of its own.

The motivation is Phase 7's, and the criterion is sharper than "what is
missing". `core/src/emit.rs:describe` names six constructs it can reject, and
three of them can never arrive: strikethrough, a task list marker and math each
need a parser option, and none of those three options is set. So `~~struck~~`,
`- [ ] a` and `$x$` reach the walk as ordinary text, the escape rule escapes
their markers, and the PDF prints them as prose while the code claims it
refuses them. That is one shipped instance of the §2 faithfulness failure per
unreachable arm. When this phase ships, every arm in `describe` is reachable,
which is the property that keeps that function honest — and the property a
later reader can check in one sitting.

- **Scope:** In `core/src/emit.rs`: set `Options::ENABLE_STRIKETHROUGH`,
  `Options::ENABLE_TASKLISTS` and `Options::ENABLE_MATH` in `options`, the one
  builder both walks read, since a difference between them would be a
  difference in what the document means.

  Strikethrough joins the dialect. `Tag::Strikethrough` wraps its translated
  content in `#strike[…]`, and Phase 3's delimiter argument does not arise
  here: Typst has no markup form for a strike, so the function form is the only
  form there is. The parser accepts a delimiter run of one tilde as well as
  two — verified against pulldown-cmark 0.13.4's `firstpass.rs`, whose
  `is_valid_seq` admits both — so `~struck~` is strikethrough under this
  dialect, not prose, and the close-out's documentation says so. Inside an
  image's alt text, strikethrough joins `AltCapture`'s wrapper arm beside
  emphasis, strong and link: the wrapper contributes nothing and its inner
  text arrives, which is CommonMark's plain-text reading of alt. That
  disposition is what lets `describe` drop its two strikethrough arms
  honestly — unlike Phase 6's table arms, a strikethrough can occur inside
  alt content, so dropping the arms without the capture change would turn an
  in-dialect construct into a generic "markdown construct" error there.

  A task list marker becomes an error that names the construct and its line.
  Typst has no checkbox element, and a marker drawn as a character would be a
  look decision, which §2 gives to `template.typ` rather than to the emitter.
  Support is a later phase or a later spec; the named error is the honest floor
  meanwhile, and it is strictly better than the brackets the PDF prints today.
  `Event::TaskListMarker` keeps its `describe` arm, which the option makes
  reachable.

  Math becomes an error, both forms, per OQ-8's resolution: `InlineMath` and
  `DisplayMath` fall to the reject arm that already exists, which names the
  construct through their `describe` arm and the line through the event's
  range. No new mechanism is needed. The accepted cost and its `\$` exit are
  recorded in OQ-8; the README documents the escape at close-out.

  > **CORRECTED 2026-08-14, by `mpdf-004` Phase 1.** The paragraph above and
  > OQ-8's resolution are the record of what was decided in August 2026, and
  > they are kept. Half of it is no longer true of the code: **the inline form
  > `$x$` is in the dialect now**, scanned against a closed list of LaTeX
  > commands and converted by `mitex`, and only `$$x$$` still falls to the
  > reject arm. That is what keeps `describe`'s math arm reachable until
  > `mpdf-004` Phase 2 takes the display form too. The `\$` escape is
  > untouched and still the way to keep a dollar as prose. See
  > `specs/math_spec.md`; `rules/pipeline.md` is what tracks the code.
  >
  > **CORRECTED 2026-08-15, by `mpdf-004` Phase 2.** The other half has gone
  > too: **`$$x$$` is in the dialect now**, set as Typst's block equation, and
  > `describe` no longer names math at all. This phase's property — every arm
  > `describe` names is reachable — is restored by that arm being dropped
  > rather than kept alive, which is the half of this phase's own precedent
  > that applied. A second stamp rather than a moved one, because the first
  > records when the inline half stopped being true.

- **Exit gate:** Golden-file tests, three cases, plus the full existing suite,
  which the option change touches — no shipped golden file changes, because
  the corpus census finds no `~~` pair, no pairable `$` and no task-list
  bracket outside code contexts in any fixture. `tests/fixtures/hostile.md`
  carries a lone unpaired `~`, and its golden plus the escape-loop test in
  `core/tests/golden_test.rs` are what pin that an unpaired tilde still
  reaches the page as itself; `samples/article.md`'s "a ~ tilde" line has no
  golden and rides the corpus check, which proves it converts, not how.
  (1) A fixture with strikethrough alone, strikethrough spelled with one
  tilde, strikethrough nested inside emphasis, strikethrough around a link,
  and a strikethrough inside an image's alt text matches its golden file,
  shows the `#strike[…]` form and the alt flattened to its inner text, and
  compiles to a PDF with the `%PDF` magic bytes. The same fixture pins what
  stays text beside it: a `~~` inside inline code, which the string escape
  carries verbatim, and a `\$…\$` pair, whose backslash escapes keep it
  prose under `ENABLE_MATH`. (2) Inline math, display math and a task list
  marker each make the CLI exit non-zero naming the construct and its line —
  math through the existing reject arm per OQ-8's resolution, the marker
  through its own `describe` arm. (3) A raw HTML block still exits non-zero
  naming the construct and its line at both levels — rejection survives the
  widening.
- **Close-out:** Update `rules/pipeline.md`'s dialect section, the README and
  `samples/article.md` against the code. This phase deletes prose where the
  others added it: the gap paragraph Phase 7 was obliged to write — in the
  rule, in the README and in the sample, three artifacts saying the same thing
  — goes away, because nothing flattens any more, and the README's "Almost
  every other construct is an error" returns to the sentence it corrected. The
  README's documentation of strikethrough names the one-tilde form, and its
  math error gains the `\$` escape beside it, so the author refused a math
  span is told the one-character way out. The sample gains a struck phrase,
  which is what keeps the corpus check from passing vacuously; no corpus file
  carries one today. The sample's own "a ~ tilde" line survives unchanged —
  flanked by whitespace on both sides, that tilde can neither open nor close
  a run — which the corpus check now exercises under the new options. The corpus check repeats: the repository's
  own README and the sample both convert without error, or the gap is named
  in the review record. One push.

### Phase 9 — the look the frontmatter chooses
*Produces the observable: yes — a PDF in a second look, from markdown that
changes one frontmatter line and nothing else.*

Appended 2026-08-10, after Phase 8 shipped, per the methodology's §6.1: the
subject is the frontmatter schema and the styling decision, and this spec owns
both. §2's styling decision already reserved the mechanism — "a new look later
— an IEEE-style template, for example — is a new `.typ` file and a frontmatter
selector, with no change to the parser or the emitter" — so this phase builds
what that sentence promised rather than deciding anything new about where
styling lives.

Every phase from 3 to 8 widened the dialect. This one widens nothing in the
dialect: the same markdown converts, and the frontmatter says what it looks
like.

- **Scope:** In `core/src/frontmatter.rs`: two new keys. `template` takes a
  name from a fixed set of two — `article`, the default, which is the shipped
  look and keeps the filename `template.typ`, and `press-release`, which names
  `press-release.typ` — so every document written before this phase converts
  unchanged and the key stays optional like the rest. A name outside the set
  is an error that names the key and lists the accepted names, the way
  `columns` refuses a value outside `1` and `2`. `date`, per OQ-9's
  resolution, is an optional free string, typeset verbatim — no parsing, no
  formatting, no clock; `core/src/lib.rs:TypstWorld::today` stays `None` —
  its no-clock argument stands, and its "no template uses a date" sentence is
  retouched in the same pass, since every template now typesets an
  author-written one. Per OQ-10's resolution, an absent `columns` now
  resolves at parse time to the selected look's convention — `2` for
  `article`, `1` for `press-release` — so the schema, never the template,
  stays the home of every default, and `Frontmatter::default`'s own comment
  moves with the convention; an explicit `columns` wins over it either way.

  > **CORRECTED 2026-09-25, by Phase 17.** The paragraph above, with its "`2` for
  > `article`", is kept as it was written. The article's default is now one column: a
  > document that leaves `columns` out gets `1` under either look, and two columns is
  > the author's `columns: 2`. The per-look resolution stays.

  In `core/assets/`: `template.typ` keeps its filename and becomes the
  `article` look — renaming it would rewrite the import line in all thirteen
  checked-in golden files for no gain — and gains a date line beneath the
  author when `date` is present. `press-release.typ` joins it: single-column
  by convention, a dateline where press releases carry one, and the same
  `divider`. Every template exports `template` and `divider`, and its
  `template` accepts `title`, `author`, `columns` and `date`, because
  `core/src/emit.rs:header` names all four arguments on every call; a
  template missing one would fail the compile with an error naming neither
  the document nor the key. That contract is what a third look has to meet,
  and it is stated here rather than discovered later.

  In `core/src/emit.rs:header`: the import line names the selected file rather
  than a fixed one, so `#import "press-release.typ": template, divider` is what
  a press release gets. A fixed name would make two documents in two looks emit
  byte-identical source, and `--emit-typst` exists to show what a document
  compiles to; source that cannot say which look it takes is the flattening §2
  refuses. The call gains `date`, named on every call like the other three
  arguments, so all thirteen shipped golden files change on exactly their
  second line, gaining `date: none` — the deliberate one-line sweep Phase 3
  performed on the import line, and the gate pins it the same way. The import
  line of every shipped golden is untouched, because the default look keeps
  its filename.

  In `core/src/lib.rs`: `TypstWorld` binds **every** bundled template, not only
  the selected one, so `core/src/emit.rs:emit` keeps its return type and
  `md_to_pdf` keeps its signature. The alternative — plumbing the selected name
  out of the walk so the world binds one file — buys a smaller virtual
  filesystem and nothing else: the templates are compile-time constants either
  way, the dialect has no syntax for a raw Typst import, and only the emitter
  ever writes one. `TypstWorld::lookup` gains a table where it has two branches
  today, and the struct's doc comment stops saying two source files.

- **Exit gate:** Golden-file tests, four cases, plus the full existing suite,
  which the `header` and `Frontmatter` changes touch. Every shipped golden
  changes on exactly its second line, gaining `date: none` and nothing else —
  the equality tests over all thirteen regenerated goldens are what pin the
  sweep, as they pinned Phase 3's. (1) A fixture whose frontmatter carries no
  `template` key matches its golden — the `article` default, the import line
  unchanged, `date: none` named — and compiles to a PDF with the `%PDF` magic
  bytes; a second fixture with a `date` and no `template` key shows the date
  in a string literal on the call and its compiled PDF is read by eye once,
  confirming the article look renders the line. (2) A fixture with
  `template: press-release`, a `date`, and no `columns` key matches its own
  golden — the import line naming `press-release.typ`, `columns: 1` from the
  per-template convention, the date in a string literal — and compiles to a
  PDF with the `%PDF` magic bytes. That PDF is read by eye once, confirming
  the second look differs from the first on the page and carries its dateline
  — a golden pins emitter output and cannot pin a look, so the observable
  needs an artifact of its own, as OQ-6's header rule did in Phase 6. (3) A
  fixture whose `template` value sits outside the set makes the CLI exit
  non-zero with a message that names the key and lists the accepted names.
  (4) A test reads each bundled template's source and asserts it exports both
  `template` and `divider` and names all four arguments — the textual
  assertion Phase 6's template test already models, because no golden pins
  the file's side of the contract.
- **Close-out:** Update `rules/pipeline.md`'s frontmatter section, its template
  section and its world section against the code — the world stops holding two
  source files, and the frontmatter grows to five keys. The README's
  frontmatter documentation gains both new keys, the list of looks, and the
  per-template `columns` convention. `samples/`
  gains a second document in the press-release look rather than converting the
  existing one, which would lose the coverage the article sample carries. The
  corpus check repeats over both samples and the README: all three convert
  without error, or the gap is named in the review record. One push.

### Phase 10 — the title block gets its air back
*Produces the observable: yes — a PDF whose author and date stand clear of the title
instead of overlapping it, in both bundled looks.*

**Drafted 2026-08-31**, on §2's spacing measurement above, and appended per §6.1 step 2.
The ordered test lands on step 2 and the steps above it are worked rather than skipped.

- **Step 0 — a decision, not only code?** Yes. §2's styling decision gives the look the
  title block, and both looks have carried a spacing value since Phase 9. What changes is
  the value each look asks for — which is a look's own decision, taken here because the one
  it has been asking for lands the three lines on top of one another.
- **Step 1 — does it remove or contradict shipped work? No, and the measurement is what
  says so.** No phase is removed and no capability un-built: the same three keys reach the
  same block in the same order. What moves is where the lines sit. **`mpdf-004` Phase 3's
  property is bent** — every document carrying a title block moves — and §2 carries the
  bound: there is no key to condition the fix on, which is `mpdf-005` Phase 6's bound
  reached from the same direction, and what moves is a defect rather than a preference.
- **Step 2 — the subject.** The title block, which §2 assigns to the look and this spec has
  owned since Phase 2. So a phase, not a spec.

- **Scope: a value per join in the two look files, and deliberately not a rewrite.**

  `core/assets/template.typ`'s title block **keeps its `linebreak()`s and keeps
  `weak: true`**, and changes what it asks for: one `v(0.4em, …)` shared by both joins
  becomes a value chosen per join — `1.8em` between title and author and `0.9em` between
  author and date, measured at **+11.22** and **+3.93**. **The structural rewrite a draft of
  this phase prescribed is not in scope and would be a no-op**, per §2: the two shapes
  measure identically at equal values, and dropping the `linebreak()`s adds Typst's
  paragraph spacing on top of whatever the look asks for.

  `core/assets/press-release.typ` puts `above: 1.0em` on the **author block**, measured at
  **+3.47**. **Not on the title block's `below:`** — that value also governs a title-only
  document's gap to its `divider`, which gate (3) forbids moving, and round 1 measured that
  route failing at `1.4em` for exactly that reason. This is OQ-12's resolution rather than
  an open question the implementer inherits.

  **Every number above is a look's own call and none is a contract.** They are recorded so a
  second person can reproduce the gate, not so a third look must match them; the thresholds
  that matter — 6.78pt, 5.07pt, and zero for the press release — are in §2.

  **No `core/src` file changes and no golden moves.** A golden pins emitter output, and the
  emitter writes no spacing — the seam §2 drew in Phase 2 and every look-only phase since
  has used. `cli/src` and `app/src` are untouched. **The look call contract is unchanged at
  seven**: nothing new crosses it, because a `v()` is a look talking to itself.

- **Exit gate:** five cases, and the first is the phase. **The probe is named**, because
  round 1 was right that a by-eye read and a measurement over two different scratch
  documents are two verdicts rather than one.

  **The probe**, used by cases (1) and (2), and written out so a second person reproduces it
  rather than invents it: a document whose frontmatter carries `title`, `author` and `date`
  and nothing else, whose title is long enough to wrap in the press-release look at 20pt,
  followed by one `#` heading and one short paragraph. It is rendered twice — once in the
  default look and once in a copy carrying `template: press-release` — the two-PDF read
  Phase 9 gate case (2) established and every look-only phase since has used.

  (1) **Read by eye, one PDF per look.** The author stands clear of the title and the date
  clear of the author, in both looks, and the press release's wrapping headline still sets
  tight against itself.

  (2) **The overlap is gone, as arithmetic rather than a reading.** In one `pdftotext -bbox`
  run per look over that same probe, **each join between two of the three keys is separated
  by a positive number**. That is title→author and author→date in the article look, and
  date→title and title→author in the press release, whose masthead puts its date first —
  **four joins, not three**, which round 2 caught the enumeration dropping. §2 measured
  **−2.78**, **−1.07** and **−2.03** today and **+11.22**, **+3.93** and **+3.47** under the
  values the scope names; the press release's date→title join is **+2.58** and is not
  touched by this phase, since the fix sits on the author block below it.

  **The pairs are the joins between keys and not every consecutive pair of boxes**, which
  round 1 caught and which is the difference between a gate a correct fix passes and one it
  cannot. A press-release headline that wraps sets its own two lines **−2.90** apart under
  `par(leading: 0.35em)`, deliberately and since Phase 9; a gate reading every consecutive
  pair would fail a correct fix and invite an implementer to undo that leading.

  **This case catches a value raised on one join and not the other, and it is honest that it
  catches nothing subtler.** §2 killed the discriminator a draft of this gate claimed — that
  a value raised without a structural change "still collapses to nothing" — by measuring the
  two shapes identical. The fix is a number, so the gate is the measurement.

  (3) **A document that carries only `title` is byte-identical, in both looks**, compared as
  a PDF hash against the same document built from `HEAD`. **The document is named for the
  reason the probe above is** — round 2 caught this case publishing two hashes a second
  person could not reproduce: frontmatter carrying `title` and nothing else, then one `#`
  heading and one short paragraph, rendered in each look. **This is the case that bounds the
  press-release fix and the reason its spacing sits on the author block**: the title block's
  own `below:` governs a title-only document's gap to its `divider`, and round 1 measured
  that route moving the hash at `1.4em`. Measured under the scope's values, both looks
  unchanged: `54d9134121…` for the article and `ceeb79ea11…` for the press release, before
  and after.

  (4) **`cargo test --workspace` passes with no golden re-blessed and no `core/src` file
  touched** — `git diff --stat` naming the two `.typ` files and the close-out's prose, and
  nothing else. **The three shipped geometric assertions in the blast radius are named**, the
  last on round 1's catch: `core/tests/golden_test.rs:the_articles_last_heading_is_not_on_the_first_page`,
  which pins pagination over `samples/article.md`;
  `core/tests/long_document_test.rs:the_fixtures_are_the_lengths_phase_5_measures_against`,
  which pins `tests/fixtures/long.md` at exactly 71 pages **and a cross-reference on page 64
  at fraction 0.620 ± 0.01**, over a document carrying all three keys — the tightest such
  assertion in the suite and the one a reader would most want named; and the showcase's six
  pages, pinned by the hand-run `tests/gates/mpdf-009-phase5.js` rather than by the suite, so
  it is measured and reported even though no gate here can fail on it.

  (5) **Nothing in the suite pins this fix afterwards, and that is stated rather than
  papered over.** Every look-only phase before this one left a `BUNDLED_TEMPLATES` needle;
  this one leaves none, because what it changes is a **value**, and a value is not a needle
  in this corpus — the same rule that keeps a caption's separator, a group's gutter and a
  listing's inset length off the needle lists. The regression round 1 feared, an edit
  restoring `linebreak()` and weak spacing, is now known to be **harmless**: §2 measures the
  two shapes identical. The regression that would matter is someone lowering the value, which
  no needle can see and which case (2) catches only while it is run. **The gate case is
  therefore to record this in `rules/pipeline.md`** — that the title block's spacing is
  unpinned and why — so the next person to touch it is told rather than left to find out.

- **Close-out: one line owed and nothing corrected, with the census here rather than left
  to the implementer to repeat.** `rules/pipeline.md`'s template section states the block's
  *mechanism* — the article's `place(scope: "parent", float: true)`, the date beneath the
  author, the press release's dateline above a flush-left title over a `divider` — and the
  README's look table says the same in a row each, as does `web/index.html`'s "A centred
  title block". **Not one of them states a distance**, which is what this phase changes, so
  every sentence in all three survives the fix verbatim. **What is owed is the line gate (5)
  names**: `rules/pipeline.md` gains the note that the title block's spacing is a value no
  needle pins, so the next person to touch it is told rather than left to find out.
  **That file has two lines of headroom** — 1008 body lines against its own
  `max_lines: 1010`, which `.spec-lint.yaml` enforces — so the note plus its blank line
  lands it at exactly the cap. **The close-out raises `max_lines` to 1020 rather than
  trimming**, and the reason is that a rule sitting at exactly its cap is one the next phase
  cannot touch without an unrelated edit; `mpdf-005` Phase 9 already trimmed this file twice
  to stay under it.
  `samples/` moves on the page and that is the point; no sample's prose describes its own
  title block, and `samples/*.pdf` is gitignored so no committed artifact goes stale.
  **Neither index moves** — the rollup stays `partial` while Phase 11 is unshipped — so the
  spec's `shipped` date is the rest of the paperwork. One push.

### Phase 11 — several authors, and the affiliation each belongs to
*Produces the observable: yes — a PDF whose title block carries three authors on one line
with superscript markers, and the two affiliations those markers point at beneath them.*

**Drafted 2026-08-31**, on §2's authors decision above, and appended per §6.1 step 2.

- **Step 0 — a decision, not only code?** Yes, two. OQ-3 fixed the frontmatter schema with
  `author` as one free string, and §2's styling decision fixed what the look does with it.
- **Step 1 — does it remove or contradict shipped work?** **No shipped document's page
  moves, one shipped *contract* does, and every shipped golden's call line moves — which is
  the honest answer rather than the comfortable one.** A document writing `author: Iva Po`
  is a one-element list and compiles to the same page. But `author` crosses the seam as an
  array where it crossed as a string **and** `affiliation` is added beside it, so the look
  contract Phase 9 stated both changes an argument's type and gains one. §2 carries the
  argument and the mitigation: no third look exists, and the alternative collapses the seam.
  **All twenty-nine shipped goldens are re-blessed**, not seven — `core/src/emit.rs:header`
  is one unconditional `format!` that names every argument on every call, so an eighth
  argument lands on the second line of every one of them, exactly as OQ-9's `date` moved all
  thirteen and `mpdf-005` Phase 8's seventh argument moved twenty-eight. **Round 1 caught a
  draft of this step claiming seven**, which is the count of goldens whose `author` value
  *also* changes; the gate now names both counts so a wrong one is visible.

- **Step 2 — the subject.** The frontmatter schema and the title block, which Phase 9 says
  in its own words this spec owns both of. So a phase, not a spec.

- **Scope: the schema, the call, and both looks.**

  `core/src/frontmatter.rs` — `author` becomes a list of names each carrying its markers and
  a new `affiliation` key takes a list, both under **the grammar §2's correction
  specifies**: split on `;`, every element trimmed, the name splitting from its markers at
  the **first** `^`, markers split on `,` and each trimmed, a marker a non-empty run of
  ASCII digits indexing `affiliation` in written order from 1. **Four refusals**: a marker
  naming an affiliation the document does not carry; an `affiliation` key with no marker
  anywhere **and two or more affiliations**, since OQ-11 makes the marker optional at exactly
  one; a marker that is not a number; and **an empty element in *either* list**, which round
  2 widened from the author list alone — `affiliation: MIT;` leaves a blank second
  affiliation that `^2` would then point at without tripping the first refusal. **An author
  with no marker in a document that has affiliations is not refused**, per §2.

  **Which line each refusal names is assigned here, by this phase** — §2 says only that a
  refusal names a line, and round 2 caught a draft crediting it with more and then
  contradicting itself two paragraphs later. **Each refusal names the line of the key the
  author would have to edit**: refusals 1, 3 and 4 name the `author` line when the fault is
  in `author` and the `affiliation` line when it is in `affiliation`; refusal 2 names the
  `affiliation` line, since that is the key whose relation is unstated.

  Refusals 1 and 2 are **cross-key checks that can only run after the line loop**, because
  `affiliation` may sit below `author` — the shape `columns` and `template` already use. So
  `Frontmatter` gains line-carrying state for **both** keys, the way `bibliography` already
  keeps a `Location` — round 2 caught a draft provisioning it for `author` alone.

  `core/src/emit.rs:header` writes both as Typst arrays, **with the trailing comma a
  one-element array needs and `none` rather than `()` for an absent author** — both traps
  §2's correction records. **`core/src/lib.rs:Error` needs no new variant**: all four
  refusals are `Frontmatter { location, problem }`, which every other schema refusal uses.

  `core/assets/template.typ` and `core/assets/press-release.typ` each render the two lists
  for themselves: the marker as a superscript, the authors on one line, and **the
  affiliations directly beneath the authors — in both looks**, each look picking its own
  size, separator and emphasis. **Round 2 caught a draft of this line saying "between the
  authors and the date", which is unsatisfiable in the press release**: that masthead runs
  date, title, author, `divider`, so its date is above the headline and there is no position
  between the two. "Beneath the authors" is the one instruction true of both. **Measured in §2 to need no package**, and round 1 reproduced that measurement
  independently. Each look also picks the join spacing for the run it adds — Phase 10 tuned
  that block and `rules/pipeline.md` records that no needle pins its values.

  **An absent `affiliation` crosses as `none`**, the same byte every other optional key
  reaches through `core/src/emit.rs:typst_string_or_none` — though not through that function,
  which renders a string literal from an `Option<&str>`; a list-valued key needs an
  array-or-`none` helper beside it. Stated because it is a byte in all twenty-nine re-blessed
  goldens.

  **`core/src/sections.rs` and `core/src/bibliography.rs` are untouched**, and so are
  `cli/src` and `app/src` — neither wrapper reads the schema, verified by round 1 as a grep
  rather than assumed. **The one thing that could break `app/src` is the sample sweep**, and
  the close-out disposes of it.

- **Exit gate:** eight cases. **Round 1 rewrote four of them**, because two contradicted
  each other, one asserted a count a correct build cannot produce, and nothing checked in
  pinned the phase's own output.

  **The fixture is named and checked in**, which every construct- or key-adding phase in
  this spec has shipped and a draft of this phase omitted: `tests/fixtures/authors.md`
  carries `title`, `author`, `affiliation` and `date` — the full list gate (2) needs, since
  the press release's first join is its dateline — with three authors and two affiliations,
  the third author in both, **one name containing a comma** — which is what pins §2's sharpest call, that a comma is not a
  separator and `Po, Iva` stays one person — and a marker written `^1, 2` with the space, so
  the trim is pinned where an author would actually type it.

  (1) **`tests/fixtures/authors.md` matches `tests/golden/authors.typ`** and compiles to a
  PDF with the `%PDF` magic bytes. The golden shows both Typst arrays, the trailing comma
  where one is needed, the comma'd name intact as one element, and `^1, 2` reduced to two
  markers. **This is the case a draft of this phase had no artifact for at all.**

  (2) **Read by eye, one PDF per look**, over that same fixture: the markers point at the
  right affiliations, the multiple marker reads as one superscript, and — because this phase
  inserts a run into the block Phase 10 tuned — **every join in the block is separated by a
  positive number**, in one `pdftotext -bbox` run per look, the method Phase 10's gate case
  (2) established. **Each look has its own join list and they are enumerated separately**,
  which is the enumeration failure Phase 10's round 2 caught and round 2 caught again here:
  the article's are title→authors, authors→affiliations and affiliations→date; the press
  release's are date→title, title→authors and authors→affiliations, its masthead putting the
  date first. Three each, and as in Phase 10 they are the joins **between** keys — a wrapping
  headline sets its own lines tighter, deliberately, in both looks.

  (3) **The one-affiliation document, which OQ-11 said this gate could not state.** Two
  authors and one `affiliation`, **written with no marker**, is valid, compiles, and puts no
  marker on the page; the same document with `^1` on both names is also valid and does print
  them. Two fixtures or one fixture and one inline document, in both looks.

  (4) **Every refusal names its own line**, as four tests — the fourth covering **both**
  shapes of the empty element, in `author` and in `affiliation` —
  over `Error::Frontmatter`, asserting `location.line` and `problem` — the shape
  `core/src/frontmatter.rs:errors_name_the_key_and_the_line` already uses, which asserts
  both. **Round 1 recorded that this file's tests assert the problem alone and round 2
  falsified it**; some do, that one does not, and the correction is kept visible because a
  false claim about the code is what a later reader would re-derive.

  (5) **A one-name document's compiled PDF is byte-identical against `HEAD`, and its
  `--emit-typst` changes on the call line alone.** This replaces a draft case claiming the
  emitted source was byte-identical too, which **a correct implementation cannot satisfy**:
  `tests/golden/frontmatter.typ` is a one-name document and is one of the seven whose
  `author` value changes. §2's survivable wording is "a one-name document is a one-element
  list, and *its page* does not move", and that is what this case reads. The document is
  named: `tests/fixtures/frontmatter.md` for the article look and a copy of it carrying
  `template: press-release` for the other, the two-PDF form Phase 10's gate case (3) used.

  (6) **All twenty-nine goldens are re-blessed, and the two counts are both named.** Each
  changes on its `template.with` line alone; **the seven carrying a non-`none` author change
  in two ways** — the array form and the new argument — **and the other twenty-two in one**,
  the new argument only. Checked as a diff naming the files, the way Phase 9 and `mpdf-005`
  Phase 8 checked theirs.

  (7) **Both looks carry the contract, by two needles rather than one**, per the doctrine
  `rules/pipeline.md` records — "the parameter alone is satisfied by a look that takes it
  and ignores it". So `affiliation` the parameter, and the `super()` call that renders a
  marker. `every_bundled_template_meets_the_call_contract` gains `affiliation` beside the
  seven it names today.

  (8) **`cargo test --workspace` passes**, and **the three shipped assertions over the
  `template.with` line are named in the radius** rather than discovered:
  `core/tests/golden_test.rs:the_generated_source_carries_the_title_and_the_author`,
  `:absent_frontmatter_gets_every_default` — the only literal copy of the whole call line
  outside the goldens — and `:a_key_repeated_across_two_frontmatter_blocks_names_its_own_line`.
  **`spec-lint` runs too**, which `cargo test` does not: the close-out edits a rule with five
  lines of headroom.

- **Close-out**, named line by line because this phase's prose radius is wider than its code
  radius, and **round 1 found six sites a draft of it missed**.

  `rules/pipeline.md`: the frontmatter section's key count, **and the second count in the
  same passage** — "Eight of them reach the look: `core/src/emit.rs:header` always names all
  seven arguments and the selected file" — which is the line `mpdf-005`'s round caught
  carrying two counts; the template section's call-contract argument list; and the sentence
  **"The date sets beneath the author"**, which stops being the whole order once an
  affiliation sits between them. **The sentence is quoted rather than cited by line number**,
  per §5: a line number is not a citation, and a draft of this close-out carried one.
  **The file has five lines of headroom against `max_lines: 1020`** and this phase adds a
  key, a five-clause grammar, four refusals with the line each names, an eighth argument and
  the affiliation run in both looks. So the close-out **raises the cap to 1070** rather than
  trimming — the number is named because round 2 caught "raises the cap" being uncheckable,
  and it is calibrated on `mpdf-005` Phase 8, which needed 960 → 1010 for one key plus one
  parameter. The rule's `covers` line gains a clause for the new key, on that same
  precedent; frontmatter lines are free against `max_lines`.

  `README.md`: the frontmatter documentation, the key count, the `## Styling` contract
  sentence — "`md2pdf` names all seven on every call" — and the look table's `article` row,
  "the date under the author", for the ordering reason above.

  **Three code sites state a count or the order and are in the radius**:
  `core/src/frontmatter.rs`'s module doc comment ("the schema is nine keys"), both
  `core/assets/*.typ` header comments (the article's "That is the contract a third look has
  to meet" and the press release's "the same seven the article look takes"), and
  `core/assets/template.typ`'s "The date sits under the author, set smaller." **A fifth
  states the contract count and round 3 found it**: `core/tests/golden_test.rs`'s doc comment
  on `every_bundled_template_meets_the_call_contract` — "`header` names all seven arguments
  on every call" — three lines above the code gate (7) already edits, which also makes §2's
  corrected tally one short.

  `web/index.html`: the page states the schema, so it gains the key — **and carries an
  ordinal, "A ninth frontmatter key names a bibliography"**, which a close-out stopping at
  the key list would leave stale. `rules/web-demo.md` records that the page's examples are
  compiled, so a new key with no example is a choice the close-out names — **and if it names
  the example, three more things move**: `core/tests/page_examples_test.rs`'s
  `EXPECTED: usize = 12`, that file's `the_page_carries_twelve_examples` in its *name*, and
  `rules/web-demo.md`'s "three groups and twelve examples". Round 2 found all three, and they
  retire an assumption the corpus was carrying — that this test asserts nothing about the
  count. **That file carries "twelve" on eight lines and only one is the sentence above**, so
  the arm that adds an example sweeps the word rather than the line. `rules/web-demo.md`'s
  "the eight frontmatter keys that decide the look" moves with the page's own heading either
  way.

  **`samples/` is the widest stale surface and the close-out makes an explicit call rather
  than sweeping blindly.** `samples/article.md` already carries five claims falsified by the
  *ninth* key — "four of the eight keys", "all eight are optional", "names all eight at
  once", "A key outside those eight", "The three keys this file leaves out" — a
  pre-existing miss this phase inherits and **corrects, since it is editing the same
  sentences** — **including its "A date key joins them there, set beneath the author line"**,
  the ordering sentence's last instance, which round 2 found four lines above the counts and
  in the same paragraph. `README.md`'s "under all nine frontmatter keys",
  `samples/showcase/README.md`'s "all nine frontmatter keys", and
  `samples/showcase/showcase.md`'s heading "The frontmatter, all nine keys", its "every key
  there is, and all nine are optional" and its "`title`, `author` and `date` become the block
  at the top of the first page" — the last a content claim rather than a count, which the
  others do not cover. Adding the tenth key to the showcase would shift its frontmatter by a
  line and break
  `app/src/preview.rs:the_anchors_are_the_headings_of_whichever_file_the_pane_holds`, which
  pins `[13, 28, 60]` — **colliding with this phase's own "`app/src` untouched"**. Those are
  heading *line numbers*, so the real constraint is **no line added or removed above line 60
  of `showcase.md`**, which round 2 sharpened from "its frontmatter is not extended" and
  which the prose corrections above must respect. So the showcase's *prose* is corrected
  within that bound and its frontmatter is not extended; the two-author
  document gate case (1) needs is a **new sample**, which is also what keeps the corpus
  check from passing vacuously. That trap is the one `mpdf-005` Phase 8 hit and made a call
  on; this phase inherits it and makes the same one.

  **`specs/INDEX.md` and `rules/INDEX.md` regenerated**, never hand-edited — the spec's
  rollup goes `partial` → `done` as the last unshipped phase lands. One push.

### Phase 12 — a marker with nothing to point at
*Produces the observable: yes — a PDF from a document that today does not compile at all,
its byline setting the names their author wrote without the markers that point nowhere.*

**Drafted 2026-08-31**, on §2's correction above, and appended per §6.1 step 2. The ordered
test lands on step 2 and the steps above it are worked rather than skipped.

- **Step 0 — a decision, not only code?** Yes. Refusal 1's scope is a schema decision, taken
  in Phase 11 and stated absolutely there. What changes is where it begins.
- **Step 1 — does it remove or contradict shipped work?** **It narrows a shipped refusal,
  and the distinction from removal is that nothing built is un-built.** Phase 11 stands whole:
  every marker that pointed at a real affiliation still does, and three of the four refusals
  are untouched. **The prose is a different matter and is corrected in place**, per §6.1's
  third sub-case: §2's absolute statement of refusal 1 is actively misleading now, so it
  carries a dated correction beside it rather than a note in a sibling file the reader never
  reaches. **The precedent is this phase's own predecessor** — Phase 11 relaxed refusal 2 at
  one affiliation by exactly this pair of moves, a phase plus a `CORRECTED` block in §2.
- **Step 2 — the subject.** The frontmatter schema, which this spec has owned since Phase 2
  and OQ-3. So a phase, not a spec.

- **Scope: one condition and one clearing pass, in one function.**

  The cross-key check that `core/src/frontmatter.rs` runs after its line loop gains a zero
  arm. Where the document carries **no** affiliation, every author's `markers` is emptied
  and the block is valid; where it carries one or more, refusal 1 is exactly what it is
  today, `^0` included. The function now resolves as well as refuses, so it takes
  `&mut Frontmatter` and **is renamed from `check_affiliations` to `resolve_affiliations`**.

  **The new name is given rather than left to the implementer, because a rename moves a
  `file:symbol` citation and gate (5) runs `spec-lint`, which errors on a symbol that is not
  there.** Round 1 caught this: `rules/pipeline.md` cites the old name, the close-out below
  now names that citation, and this phase's own scope deliberately cites the *file* rather
  than the symbol so that nothing in an append-only document goes stale the moment the
  rename lands.

  **The message added the same day is deleted with the case it named** — the arm whose
  literal is `key 'author' marks a name '^{marker}' and the document names no
  'affiliation'; add that key, or drop the markers`, quoted as the source spells it because
  round 1 caught a draft quoting a rendered instance that greps to nothing. The two rows
  keyed to it in `core/src/frontmatter.rs:every_affiliation_refusal_names_its_own_line` —
  the ones matching `names no 'affiliation'` and `drop the markers` — go with it. The
  marker-past-the-end message stays, since there the fix is a number.

  **No `.typ` file changes and no golden moves.** `core` clears the markers, so what the
  looks receive is a document with no markers and no affiliations, which is a shape both
  already render — the seam §2's correction argues for. No shipped golden carries a marker
  without an affiliation, so none moves; the call contract stays at eight.

  **`core/src/emit.rs` is untouched**, and so are `cli/src` and `app/src`.

- **Exit gate:** five cases. **Round 1 rewrote all five**, because one named an input a
  correct build cannot refuse, one enumerated a diff a correct build cannot produce, one read
  a property out of a dump that does not carry it, and two were underspecified against this
  spec's own precedents — round 2 caught a draft of this sentence claiming three.

  **The fixture is written out rather than described**, on Phase 10's rule that a second
  person reproduces a probe rather than inventing it. `tests/fixtures/orphan_markers.md`
  carries `title: Two Authors, No Lab` and `author: Iva Po^1; Someone Else^2`, no
  `affiliation` line and no other key, then one `#` heading and one short paragraph.
  **No name in it carries a digit of its own**, which is what makes gate (2) readable.

  (1) **The document compiles, where today it exits non-zero.** Its `--emit-typst` shows
  `markers: ()` on **every** author and `affiliation: none`, and its compile starts with the
  `%PDF` magic bytes. **The assertion is checked in, and the file it lands in is named:
  `core/tests/golden_test.rs`**, beside `ONE_AFFILIATION_MD` and on the shape
  `one_affiliation_carries_its_markers_or_leaves_them_out` already uses — an `include_str!`
  constant and an inline assertion over `md_to_typst`, not a golden file, since a golden
  would pin the whole document where what this phase changes is one argument. Round 1 caught
  that the phase named no file and that gate (5) then forbade the only one that works.

  (2) **The byline carries the names and nothing else, in both looks.** One `pdftotext` run
  per look over that fixture — the second look a copy of the fixture carrying
  `template: press-release`, the substitution Phase 11 gate (5) spelled out and this one
  inherits. **The assertion is mechanical: the byline line reads exactly
  `Iva Po, Someone Else`, with no digit anywhere on it.** A superscript reaches a
  `pdftotext` dump as a bare ASCII digit glued to the name it rides — today's
  `tests/fixtures/authors.md` dumps its **article** byline as
  `Po, Iva1, Someone Else2, A Third Person1,2`, and its press-release byline the same but for
  a space before the last marker — measured, not explained, since the gate does not rest on
  why — so "no digit" is the readable form of "no superscript" in both, and it is readable only because the
  fixture's names carry none. **Phase 10 and Phase 11's `-bbox` arithmetic is deliberately
  not inherited**: a box dump reports where a run sits, not whether it is a superscript.
  What is inherited from Phase 9 gate (2) is the two-PDF shape and nothing else.

  **This case is what catches a clearing pass that empties only the first author**, since
  both looks set `super()` per author with no guard on `affiliation`, so a surviving `^2`
  would reach the byline as a digit.

  (3) **Every refusal that survives still fires and names its line**, as one test over
  `Error::Frontmatter` asserting `location.line` and `problem`, on
  `core/src/frontmatter.rs:errors_name_the_key_and_the_line`'s shape. **The boundary this
  phase moves is at zero and not at one**, which a draft of this case had wrong: `^1` under
  one affiliation is valid today and stays valid, and
  `core/src/frontmatter.rs:one_affiliation_makes_the_marker_optional` already asserts it. The
  rows are: `^2` under **one** affiliation, which is refusal 1 at the new boundary and the
  case that fails an implementation narrowing to `count <= 1`; `^3` under two; `^0` under
  two; a marker that is not a number, asserted under an affiliation **and** under none; an
  empty element in the **author** list under no affiliation, and one in the `affiliation`
  list — which cannot be asserted "under none", since an empty element there presupposes the
  key, and round 2 caught a draft claiming otherwise; **an entry with no name before its
  `^`**, which §2 records as the fifth refusal this document had never counted and which is
  enumerated here rather than left out, since omitting it right after promoting it would read
  as an oversight; and refusal 2 at two affiliations with no marker anywhere. All of these
  but refusals 1 and 2 fire in the line loop before any relation is known, and none may
  become conditional.

  (4) **A document that carries an affiliation does not move.** `tests/fixtures/authors.md`
  compiles to a PDF byte-identical against `HEAD`, in both looks, compared as a hash — the
  form Phase 10 gate case (3) and Phase 11 gate case (5) both used, with the press-release
  copy made the way gate (2) above makes its own. **The hashes are published, because Phase
  10's round 2 caught a case a second person could not reproduce**, and **the digest is named
  because round 2 caught that publishing one without it is the same defect**: under `shasum`
  with no flags, which is **SHA-1**, `98103556cc…` for the article and `57a161d3e9…` for the
  press release, measured 2026-08-31 on the shipped build, before and after. A second person
  reaching for `shasum -a 256` gets a different pair and would read a match as a failure.

  (5) **`cargo test --workspace` passes and `spec-lint` exits zero with no error**, the
  second because `cargo test` does not run it and this phase renames a cited symbol. **The
  one warning it prints is inherited and is named here so an implementer does not chase it**:
  `rules/desktop-geometry.md` carries `RULE_SOURCES_WITHOUT_GENERATED`, pre-existing and
  untouched by this phase. **The diff names
  `core/src/frontmatter.rs`, `core/tests/golden_test.rs`, `tests/fixtures/orphan_markers.md`,
  the close-out's prose, this spec and the two regenerated indices — and nothing else**; in
  particular no `.typ` file and no golden, which is what says the clearing happened in `core`
  rather than in a look. Round 1 caught the earlier enumeration excluding the test file gate
  (1) needs, the spec itself and the indices the close-out's own last paragraph regenerates.

  **The shipped assertion in the blast radius is named rather than discovered**, as Phase 10
  gate (4) and Phase 11 gate (8) each named theirs:
  `core/tests/golden_test.rs:one_affiliation_carries_its_markers_or_leaves_them_out`, which
  is the one test that fails an implementation over-narrowing refusal 1 to `count <= 1`.

- **Close-out**, named line by line, since this phase's prose radius is again wider than its
  code radius. **Round 1 found eight sites a draft of it missed**, four of them inside the
  one file the phase edits — the same undercount Phase 11's close-out recorded, recurring.

  `rules/pipeline.md`, three passages: the refusals paragraph, whose first sentence states
  refusal 1 absolutely **and which carries the one `check_affiliations` citation outside this
  file that the rename moves**; the site is named without its path deliberately, because a
  `file:symbol` citation of a symbol this phase deletes would fail gate (5)'s own `spec-lint`
  clause in an append-only document — round 2 caught a draft of this line doing exactly that,
  four paragraphs after the scope explained why it must not; the sentence **"With exactly one affiliation the markers are
  optional"**, now the middle of a three-way answer rather than the whole of it; and the
  looks paragraph beginning **"Whether a marker reaches the page is the look's, read off the
  data rather than off a key"**, which after this phase is incomplete in the direction §2
  calls load-bearing — at zero affiliations the suppression is `core` clearing the data, not
  the look reading it. The file has **eleven lines of headroom against `max_lines: 1080`**,
  re-derived by all three round-1 lenses, and this phase adds one scoped condition to each of
  three passages, so **no cap change is owed** — stated because the two phases before this
  one both owed one.

  `README.md`, two sentences in one paragraph: the refusal list — "So is a marker pointing at
  an affiliation you did not write" — and **"With exactly **one** affiliation you may leave
  the markers out and every author belongs to it"** one line above it, which frames the whole
  as a two-step ladder this phase makes three.

  `samples/authors.md`: its "What you may leave out" section and its own copy of the refusal
  list. **This sample is the close-out's real work**, because it is the file that answers the
  question this phase came from.

  **`samples/showcase/showcase.md` carries the same sentence and is named with its trap.**
  Its "With exactly one affiliation you may leave the markers out and every author belongs to
  it" is the third instance. **The correction must be line-count-neutral above line 68**:
  `app/src/preview.rs:the_anchors_are_the_headings_of_whichever_file_the_pane_holds` pins
  `[14, 29, 68]`, and a line added above the last of those collides with this phase's own
  "`app/src` untouched" and with gate (5)'s file set. Phase 11's close-out named this trap at
  line 60; the showcase has since grown and the bound moved with it.

  **Four code sites state the refusal absolutely or describe what becomes of a marker, all in
  `core/src/frontmatter.rs`**, where a draft named one: the comment above the marker check;
  the renamed function's own doc comment, which says it is "the two refusals that read both
  list keys at once" and is now two refusals and a clearing pass; **`fn author`'s doc
  comment, which is the one that becomes false rather than merely stale** — it says a
  saturated digit run is refused as "the marker naming an affiliation the document does not
  carry", which at zero affiliations it no longer is, and it names the pre-rename symbol; and
  `Author`'s own doc comment, whose "empty where the author wrote none — which the schema
  permits at exactly one affiliation" now enumerates one of two ways `markers` comes to be
  empty. A fifth sits in the test module, on
  `every_affiliation_refusal_names_its_own_line`, stating the four refusals absolutely.

  `core/tests/golden_test.rs`: the doc comment on
  `one_affiliation_carries_its_markers_or_leaves_them_out`, which opens with the same
  one-affiliation sentence. The file is in the diff for gate (1) regardless.

  **`web/index.html` states no refusal about markers** and does not move — checked by two
  round-1 lenses rather than assumed. **`core/assets/*.typ` are untouched**, which a draft
  argued from the false premise that they state nothing about refusals.
  `core/assets/template.typ` uses the word twice — about a `show` rule and about the
  title-block guard — `core/assets/press-release.typ` not at all, and neither instance is
  about markers; round 2 corrected the attribution to both files. **Their `marked` comments
  are a knowing carry-forward**: each says the markers are optional "at exactly one
  affiliation", which after this phase enumerates one of two ways `markers` comes to be
  empty — the same class as `Author`'s doc comment above. They stay, because gate (5)'s "no
  `.typ` file touched" is what says the clearing happened in `core` rather than in a look,
  and that is worth more than the sentence.

  **`specs/INDEX.md` and `rules/INDEX.md` regenerated**, never hand-edited — the spec's
  rollup goes `done` → `partial` as this phase is appended and back to `done` when it lands.
  One push.

### Phase 13 — the binary carries its own licences

*Produces the observable: **no**, and the gate is that it does not move.* This phase adds
a flag that prints text and touches no path a PDF travels; **gate (6)** is the PDF not
moving, which is what a phase in this position owes. (That read "gate (4)" until round 2:
the round-1 fold renumbered five cases to seven and this one reference did not travel with
them — the phase's own §3 discharge pointing at the wrong clause.)

**The argument for producing none, stated at the strength the facts actually support.** A
draft of this line said the alternative was "an observable someone may not lawfully
redistribute", and round 1's scope lens measured that claim too strong: `.github/workflows/`
holds `test.yml` and nothing else, and **this repository distributes no compiled binary at
all** — no release workflow, no bottle, no bundle. Both documented install paths build on
the reader's own machine, and since the licence fix of 2026-09-02 both leave `LICENSE` and
`THIRD-PARTY-LICENSES.md` on disk beside the source. **So everyone who produces a binary
today already holds the text**, and the consumer this phase serves is the third party who
receives a *hand-copied* one — real, conventional to serve, and currently hypothetical for
this project. That is the honest scope of the benefit and it is written here rather than
inflated, per §5. **What is not hypothetical is the `core` half**: `include_str!` cannot
reach `core/assets/fonts/` from a published `md2pdf-cli` archive, so the CLI's own
requirement forces a public const in `core` whatever anyone downstream ever does with it.

**Drafted 2026-09-02**, after `mpdf-011` Phase 3 published the crates and a licence audit
found the gap. Appended per §6.1 step 2; the steps above it are worked rather than skipped.

- **Step 0 — a decision, or only the code?** A decision. What the CLI's surface is, and
  whether the binary discharges an attribution obligation on its own or delegates it to a
  README. **The repository half was code and shipped as one** — `LICENSE` and
  `THIRD-PARTY-LICENSES.md` now travel in both packages — and no spec was owed for it,
  because a declared `license = "MIT"` shipping without the MIT text is a defect and not a
  decision. What is left over is the part a fix could not settle: a flag.
- **Step 1 — does it remove or contradict shipped work?** No. Phase 1 set the CLI at
  `md2pdf input.md [-o output.pdf]` and introduced `--emit-typst`; a third optional flag
  extends it again. **One shipped statement does narrow**, and it is a grammar rather than
  a claim: `input` stops being unconditionally required. That is not a contradiction to
  correct in place, because no prose in this spec states the requirement as a decision — it
  states the command's shape, which gains an alternative.
- **Step 2 — is its subject one an existing spec owns?** **Yes, and this one.** The CLI
  contract has been this spec's since Phase 1, and `rules/pipeline.md`'s `covers:` ends with
  it. The rollup is `done` rather than `abandoned`, so a phase is the mechanism. **The one
  rival a reader would name is disposed of rather than left implicit**: `mpdf-011` shipped
  the licence *artifacts*, but its subject is the split and the publication, its rollup is
  `done`, and its §1.2 pushes distribution away outright — *"Not signing, packaging or
  distribution."*
- **Step 3 is not reached.**

- **Scope: one export in `core`, one flag in `cli`, and no third place.**

  **`core/src/lib.rs` gains a public const carrying the two font licences**, beside the
  `include_bytes!` block that already embeds the faces they cover. The name is given here
  rather than left to the implementer because it is **public API of a published crate**, so
  choosing it is a decision and not an implementer's call, and the close-out below names the
  `rules/pipeline.md` sentence that must cite it.

      pub const FONT_LICENSES: &[(&str, &str)]

  Two entries, `("OFL.txt", …)` and `("GUST-FONT-LICENSE.txt", …)`, each `include_str!` of
  the file already sitting in `core/assets/fonts/`. **It belongs to `core` because the CLI
  cannot reach those files**: a published `md2pdf-cli` archive holds **nothing of `core`'s**
  — its own sources, tests, manifests, README and the two root licence files, and no
  `assets/` — so `include_str!("../../core/assets/…")` resolves in a checkout and fails on
  the registry. That the fonts are `core`'s makes it
  *right*; that the CLI cannot see them makes it *forced*. **An earlier draft justified the
  width by pointing at `mpdf-003` OQ-8 and round 1 read that OQ**: it asks what it takes to
  run the app on another machine — toolchain, fonts, signing — and says nothing about licence
  text, so the citation is withdrawn rather than repaired. Any embedder still gets the
  const; that is a consequence, not the reason.

  **`cli/src/main.rs:Args` gains `--licenses`**, and `cli/src/main.rs:run` gains an arm that
  prints and returns before it reads a file, on `--emit-typst`'s exact shape.

  **`input` becomes `Option<PathBuf>` *and* carries `#[arg(required_unless_present =
  "licenses")]`. Both, not either.** A draft of this bullet prescribed the attribute alone
  and forbade the `Option`, and **all three round-1 lenses independently built that shape
  against this workspace's clap 4.6.6 and measured it failing**: the derive infers
  `required(true)` from a non-`Option` field, which collides with the attribute, so a
  **debug** build — the one `cargo test` runs — panics on every invocation with *"Argument
  input: `required` conflicts with `required_unless*`"*, exit 101, and a **release** build
  lets `required` win and refuses `--licenses` with exit 2. Adding `required = false` does
  not rescue it, because `clap_derive` generates `ok_or_else(… MissingRequiredArgument …)`
  for any non-`Option` field and the absent value still errors.

  **The rejected rationale is recorded rather than quietly replaced**, because it was wrong
  in its shape and not only in its answer: it framed the two as alternatives trading clap's
  own bare-invocation message against a message this phase would have to author. They are
  complements. `Option` is what lets the field hold "absent"; `required_unless_present` is
  what keeps clap enforcing the requirement and printing its own message when the flag is
  missing — measured, bare `md2pdf` still exits 2 on clap's own text. **So the "acquire no
  message" goal survives intact and attaches to the attribute**, and nothing about it ever
  argued against the `Option`.

  **What it prints, pinned exactly, because gate (2) calls itself a byte comparison.**
  Four parts, joined by `"\n\n"`:

  1. `include_str!` of `cli/LICENSE`;
  2. and 3. one part per `FONT_LICENSES` entry, each rendered `"{filename}\n{text}"`;
  4. `include_str!` of `cli/THIRD-PARTY-LICENSES.md`.

  A draft left this as "under its filename" while the gate said "the four files
  concatenated", which round 1 caught from two lenses as two different byte streams — and
  the trap is specific: the implementer writes both the arm and the test, so the gate would
  have pinned whatever was guessed rather than what was decided.

  **Both `cli/` sources are the symlinks the licence fix of 2026-09-02 put there** —
  `db69839`, a code-only fix commit and **not** `mpdf-011` Phase 3's close-out, which a draft
  misattributed and which its own step 0 above already contradicts. Cargo resolves a symlink
  into the archive as an ordinary file, at 1264 and 37041 bytes.

  **Where to see that, because two rounds were spent on the provenance.** In
  `md2pdf-core-0.1.1.crate`, which sits in the local registry cache, or in
  `md2pdf-cli-0.1.1.crate` fetched from `static.crates.io`; both were published after the
  symlinks landed. **The trap is `target/package/md2pdf-cli-0.1.0.crate`**, which does hold
  both files and is where the original measurement came from — it is a *local repackage*
  carrying the version number of a published archive that holds neither, since 0.1.0 went
  out before the fix. A draft cited `0.1.0` and round 1 called it wrong; round 2 found the
  correction naming a `0.1.1` archive not present on the machine. Both were pointing at the
  same true mechanism through an artifact that could not be opened, so the route is written
  out rather than the version number simply being edited again.

  **Nothing is generated at run time and nothing is read from disk**, so there is no path on
  which the flag can fail. Four `include_str!`s make the text a compile-time constant.

  **`core/src/emit.rs`, the three `.typ` files and every golden are untouched.**

- **Exit gate:** seven cases. **Round 1 added two of them** — one for the `core` half, which
  no clause read, and one for the phase's own title claim.

  (1) **The flag runs without a document and the document runs without the flag.**
  `md2pdf --licenses` exits 0 with no positional argument; `md2pdf --licenses extra.md`
  exits 0 and ignores it, as `--emit-typst` ignores `-o`; a bare `md2pdf` still exits
  non-zero from clap's own message; and `cli/tests/cli_test.rs:emit_typst_prints_the_golden_file`
  and `cli/tests/cli_test.rs:the_o_flag_writes_a_pdf` both still pass. **The `extra.md`
  clause depends on that path not existing** — no such file is in the tree today, and
  against one that exists the clause proves only that parsing succeeded rather than that the
  arm returned before reading. Named so a later implementer does not helpfully create it.

  (2) **What it prints is what the repository holds, byte for byte.** One test asserts
  stdout equals the four parts assembled as the scope pins them, each read from disk by the
  test rather than compiled in — so a reordering, a truncation, a dropped section or a
  missing filename line fails.

  (3) **The text a reader needs is actually in it**, which case (2) cannot say, since two
  wrong files assembled correctly pass it. Five literals must appear in stdout:
  `MIT License`, `SIL OPEN FONT LICENSE`, `Apache License`, `` | `typst` | 0.15.1 |
  Apache-2.0 | `` and **`of the GUST Font License`**. The fifth was added in round 1: the
  other four discriminate three of the four files, and the maths font's licence — the second
  of `FONT_LICENSES`' two entries — was named by no clause, so a list with both entries
  pointing at `OFL.txt` and a test mirroring it passed everything. Verified unique: one hit
  in `core/assets/fonts/GUST-FONT-LICENSE.txt`, zero in the other three.

  (4) **`core` carries the const, and the CLI reads it *through* the const.** Two
  instruments, because round 2 found the first does not reach the second half of that
  sentence. A test in `core` asserts `FONT_LICENSES` has exactly two entries keyed
  `"OFL.txt"` and `"GUST-FONT-LICENSE.txt"`, each non-empty. **And `cargo package -p
  md2pdf-cli` succeeds**, which builds the CLI from its own archive and so fails any
  `include_str!` reaching into `core/assets/` — a path that resolves in a checkout and does
  not exist on the registry.

  **Round 1's gate lens found that cases (1)–(3) and (5)–(7) read only `cli`**, so an
  implementation putting all four `include_str!`s in `cli/src/main.rs` — the one shape the
  scope forbids — passed the whole gate unchanged. **Round 2 then found the residue**: the
  `core` test alone admits an implementation that writes the const *and* separately reaches
  into `core/assets/` from `cli`, which passes in a checkout and breaks for every consumer.
  The packaging run is what closes it, and it closes case (5)'s stated limit in the same
  stroke.

  (5) **The binary carries the text away from the repository.** `target/release/md2pdf`
  copied to a scratch directory outside the tree, run there as `--licenses` with the working
  directory elsewhere, produces the same stdout as case (2). Round 1 added this: every other
  clause runs inside the workspace, so an implementation reading `cli/LICENSE` at run time
  passed them all while breaking the sentence this phase is named for. **Its limit, named
  rather than left to be found:** it catches a *cwd-relative* read, which is the realistic
  wrong shape, and not a `concat!(env!("CARGO_MANIFEST_DIR"), …)` one, since the repository
  still exists on the machine. Case (4)'s packaging run is what reaches that.

  **CORRECTED 2026-09-04, by Phase 14's review round 1.** The packaging run does not reach
  it. `cargo package` builds and never runs, and `LICENSE` and `THIRD-PARTY-LICENSES.md` are
  inside the archive it builds from, so a run-time read anchored on `CARGO_MANIFEST_DIR`
  compiles and finds its file; what the run reaches is a compile-time `include_str!` of a file
  the archive lacks, which is the failure case (4) was written for. No shipped clause catches
  the run-time shape; it is unrealistic for four `include_str!`s, and Phase 14's (5) names the
  limit as it stands. The sentence above is kept because it is what was thought at the time,
  and so is its twin two paragraphs up, in case (4)'s *"Round 2 then found the residue"*
  paragraph — *"it closes case (5)'s stated limit in the same stroke"* — which this note
  corrects as well.

  (6) **The page does not move.** `target/release/md2pdf` over `samples/showcase/showcase.md`,
  hashed with `shasum -a 256` before this phase's commit and after, identical, **`-o` into a
  scratch path** since `cli/src/main.rs:default_output` writes beside its input. One document
  is enough here, unlike `mpdf-011` Phase 2's three, because this phase adds a branch that
  returns before the pipeline is entered rather than editing anything inside it.

  (7) **`cargo test --workspace` passes and `spec-lint` exits zero with no error** — run as
  `/Users/ivapo/dev/main/spec-driven-dev/bin/spec-lint .`, the path given because the tool is
  on no `PATH` here and Phase 12's gate inherited the same omission. Its warnings are the
  four kinds `mpdf-011` Phase 2's gate 5 names and are inherited; today it reads 0 errors and
  62 warnings, every one `CIT_UNRESOLVED_PATH`.

  **This phase cites `core/src/lib.rs` and `cli/src/main.rs` as files wherever it means
  something it creates**, never as `file:symbol` — and the const's name is given in a code
  block above rather than in a citation for exactly that reason. A draft of this clause did
  cite the symbol and argued that the resulting `CIT_SYMBOL_ABSENT` was "correct rather than
  a finding" before the code landed. **That argument is wrong and the draft was measured
  failing**: this document is append-only and accepted, so the error would stand in the
  corpus from the moment the phase is written until the moment it ships, failing this same
  clause for every *other* phase in the meantime and failing `/review-spec`'s own run on the
  round that is supposed to judge it. Phase 12 wrote the rule from the other direction, for a
  symbol it deletes; it holds identically for one not yet created.

  **What this gate deliberately does not assert: that `THIRD-PARTY-LICENSES.md` is current.**
  It is generated by `tools/third-party-licenses.py` from the resolve graph, and regenerating
  it needs the registry sources unpacked on the machine — which a CI runner that has only
  fetched crates does not have. So the committed file could in principle lag a dependency
  change, and no clause here would see it. **Named rather than papered over**, and the honest
  bound is that it is a superset by construction: the generator walks the resolve rather than
  an enabled feature set, so it over-lists today by **eight crate names, or nine name-version
  pairs** — round 1 re-derived both and the two figures differ because `vello_common` appears
  at two versions, of which `cargo tree -e normal` reaches one. A file that over-lists is the
  safe direction for the failure this phase is about. **OQ-15 holds the three answers that
  would actually close it**, and this phase takes none of them, because every clause above
  reads the committed file whatever that file says.

- **Close-out.** **Three passages in `rules/pipeline.md`, not two** — round 1 found the third
  and it is the one that goes *false* rather than merely incomplete:

  1. `## The CLI`'s command-grammar line `md2pdf input.md [-o output.pdf] [--emit-typst]`,
     which gains the flag and the condition on `input`.
  2. `## The CLI`'s licence-artifacts paragraph, which after this phase names a fourth reader
     of the same four files.
  3. **The API paragraph's fourth sentence — `core/src/emit.rs:IMAGE_EXTENSIONS` "is the
     crate's one non-function export" — which `pub const FONT_LICENSES` makes untrue.**
     (Quoted verbatim, so the target is unambiguous; a draft called it the paragraph's
     opening sentence, which opens on `md_to_typst` instead.) This
     is the site that must carry the citation of the new const in `core/src/lib.rs` that
     the scope's naming argument promises — **written here as a file and a name rather than
     as a `file:symbol` citation, for the reason the gate gives two screens up**, and a
     draft of this list named neither the sentence nor any home for it. The fold that added
     this paragraph spelled it as a citation and `spec-lint` reported `CIT_SYMBOL_ABSENT`
     on the spot: *"a fix can introduce a blocker"* — `loops/review-spec.md`, in the section
     implementing §7.3 — caught by the phase's own rule inside the pass that wrote it. `rules/` is the artifact that must track the code, so following
     that draft would have shipped it asserting something false. **`core/src/lib.rs`'s own
     doc comment survives untouched**: it says `IMAGE_EXTENSIONS` is "the crate's first
     re-export", and `FONT_LICENSES` is not a re-export.

  **`rules/pipeline.md` is at 1259 of `max_lines: 1265`** — six lines of headroom,
  re-derived three ways in round 1 after one lens read 1260; `spec-lint` prints `1259/1265`
  and that is authoritative. Three passages against six lines is tight, so **re-derive it
  rather than trusting this number, and move the cap with the edit** rather than shaving the
  prose, as the two phases before this one did.

  `README.md`, two sites: `## Licence`, one sentence — it names the shipped files and after
  this phase the binary can print them, which is the half a reader holding only a binary
  needs told; and **`## Use`**, which shows the three invocations and would silently become
  incomplete.

  **`CLAUDE.md`: none needed** — it carries the workflow stanza and the observable sentence,
  and this phase moves neither. **Status artifact: none needed** — `.spec-lint.yaml` has
  `status_artifacts: {}`, so none exists. Both stated because §3's reconciliation step asks
  for them by name and a draft was silent on both.

  **`core/src/lib.rs`'s module doc is deliberately not touched.** It describes the pipeline,
  and `FONT_LICENSES` is beside the pipeline rather than in it — the same call `mpdf-011`
  Phase 2 made when it left the four `app/` doc comments standing.

  **`specs/INDEX.md` and `rules/INDEX.md` regenerated**, never hand-edited — this spec's
  rollup goes `done` → `partial` as this phase is appended and back to `done` when it lands.
  One push.

### Phase 14 — `--licenses` says what the binary carries, and `--licenses=full` prints it

*Produces the observable: **no**, and the gate is that it does not move.* This phase changes
what one flag prints and touches no path a PDF travels; **gate (6)** is the PDF not moving, on
Phase 13's argument: a branch that returns before the pipeline is entered.

**What a reader gets today, measured on the shipped binary.** `md2pdf --licenses` prints
**982 lines**: the MIT text, the two font licences under their filenames, and
`THIRD-PARTY-LICENSES.md` whole — a table of 334 crates and the text of every licence among
them. The facts a reader holding the binary would actually be surprised by — that the Typst
compiler is compiled in under Apache-2.0, and that six font faces travel under two licences of
their own — are in there, one row of a table that begins after 160 lines of licence text and
one filename line in the middle of it. Two sibling tools on this machine print the other
shape: `dbiew --licenses` is 32 lines and `oko --licenses` is 19. Each is a *provenance
notice* — the program's own licence with its copyright line and a URL; then every bundled
thing that is not the author's work, under `Project` / `Bundled` / `Licence`; then the crate
graph in one paragraph; then *"This records provenance and is not legal advice."* oko's
source records the reason in its own doc comment: a dependency dump *"would bury the one fact
that is genuinely surprising"*.

**What is kept, and why this is not the siblings' shape exactly.** Phase 13 put the *texts*
in the binary for a consumer its round 1 measured and named: the third party handed a
hand-copied executable with the repository nowhere near them. The siblings point at their
repositories for the texts, and their reasoning — `cargo install` builds from source, so the
reader has the files on disk — is the one Phase 13 heard and set aside. The licences in
question ask for their text, or their notice, to accompany a redistribution; that is not a
legal opinion, it is the premise Phase 13 stands on. **So this phase changes what the bare
flag prints and does not change where the texts live.** They stay compiled in, behind
`--licenses=full`, and the notice's last paragraph names that form.

**Drafted 2026-09-04.** Appended per §6.1 step 2; the steps above it are worked rather than
skipped.

- **Step 0 — a decision, or only the code?** A decision: what the CLI's one no-document
  invocation prints, and that the texts move behind a second form of the same flag. Phase 13
  recorded the opposite answer for the bare flag, so this is not a fix to it.
- **Step 1 — does it remove or contradict shipped work?** It changes what Phase 13's flag
  prints when given no value, and three of Phase 13's seven gate cases — (2), (3) and (5) —
  stop being true of the bare flag as written. **Nothing Phase 13 built is removed**:
  `core/src/lib.rs:FONT_LICENSES`, the four `include_str!`s in `cli/src/main.rs:licenses`
  and the byte-for-byte stream all stay, reachable at `--licenses=full`, and the three cases
  move with them re-pointed rather than weakened. That is the move Phase 2 made on Phase 1's
  stderr warning, in this spec, as a phase. It is not a `## 0.` cut, because the phase being
  changed is not being unbuilt. **And it earns no `CORRECTED` note, on §6.1's own rule for
  shipped phases** — *"Old phases stay as they shipped even where the code has since moved —
  they are the record of what was decided then"*. Phase 2's removal of Phase 1's warning without
  one is a supporting precedent rather than the ground: Phase 1's own text already said *"Phase
  2 parses it"*, where Phase 13 announced no successor, so the rule carries the argument alone.
  Phase 13's *"What it prints, pinned exactly"* is a decision statement, and it stays true as a
  statement about what shipped that day; the reader who reaches it reaches this phase one
  heading later, and §2, where a note would otherwise go, never states the flag's output at
  all. **The dated note this phase's review added beside Phase 13's gate (5) is the other case,
  not a contradiction**: that sentence claimed something about what the gate proves which was
  false on the day it shipped — a claim, corrected in place — where the flag's output was a
  decision true of its day and superseded here.
- **Step 2 — is its subject one an existing spec owns?** **Yes, and this one.** The CLI
  contract has been this spec's since Phase 1, Phase 13 put the flag in it, and the rollup is
  `done` rather than `abandoned`.
- **Step 3 is not reached.**

- **Scope: one flag gains a value, one const, and no third place.**

  **`cli/src/main.rs:Args`'s `licenses` field becomes an optional value with two forms.**
  Written out because clap's derive is where Phase 13's round 1 found three lenses measuring a
  prescribed shape failing, and this one was **measured before it was written, against this
  workspace's clap 4.6.6, in a debug build**:

      #[derive(Copy, Clone, Debug, PartialEq, Eq, ValueEnum)]
      enum Licenses { Notice, Full }

      /// Print what this binary carries and under what terms, then exit;
      /// --licenses=full prints the full licence texts instead.
      #[arg(long = "licenses", value_enum, num_args = 0..=1,
            require_equals = true, default_missing_value = "notice")]
      licenses: Option<Licenses>,

  | invocation | parses as | exit |
  |---|---|---|
  | `md2pdf --licenses` | `Some(Notice)`, no input | 0 |
  | `md2pdf --licenses=full` | `Some(Full)`, no input | 0 |
  | `md2pdf --licenses=notice` | `Some(Notice)`, no input | 0 |
  | `md2pdf --licenses extra.md` | `Some(Notice)`, input `extra.md` | 0 |
  | `md2pdf --licenses full` | `Some(Notice)`, input `full` | 0 |
  | `md2pdf --licenses=bogus` | clap: *invalid value 'bogus' for '--licenses[=<LICENSES>]'*, *[possible values: notice, full]* | 2 |
  | `md2pdf` | clap: *the following required arguments were not provided: <INPUT>* | 2 |
  | `md2pdf --help` | one line for the flag: `--licenses[=<LICENSES>]`, the doc comment's text less its final period, then `[possible values: notice, full]` | 0 |

  **`require_equals` is the load-bearing attribute, and Phase 13's gate (1) is why.** Without
  it clap takes the next bare token as the value, so `--licenses extra.md` — which that gate
  pins as *exit 0, positional ignored* — becomes exit 2 on an invalid value. With it, the
  fourth row above is what it was, and `input`'s `required_unless_present = "licenses"` needs
  no change: it names the field and tests presence, which every form above has. **The fifth
  row is the cost, named**: `--licenses full` with a space prints the notice and ignores
  `full`, exactly as `--licenses extra.md` ignores `extra.md`. It is accepted because refusing
  a positional beside the flag would reverse a Phase 13 decision this phase has no new reason
  to touch, and because the notice writes the form with the equals sign, so a reader who
  follows it types the right thing.

  **The doc comment is the flag's `--help` text, and it is pinned in the snippet above**
  because the field's current sentence — *"Print every licence this binary carries and exit:
  this program's own, the bundled fonts' and every compiled-in crate's"* — goes false for the
  bare flag. Measured: clap 4.6.6 renders the comment — less its final period, which the
  derive strips — and the value list on one line at any terminal width, `cli/Cargo.toml`
  enabling `derive` and not `wrap_help`, and `Cargo.lock` carrying no `terminal_size` for
  any crate to turn it on. No gate reads
  `--help`; it is pinned so the implementer is not left choosing between an undescribed flag
  and prose of their own.

  **The rejected shape is a second flag** — `--license-texts` beside `--licenses`, two
  booleans, no grammar to explain. It costs a second name to choose, document and keep, for a
  distinction `--help` already renders on one line in the value form, and it would leave two
  arms in `cli/src/main.rs:run` where one arm matching on the enum does.

  **The notice is a `const NOTICE: &str` in `cli/src/main.rs`, hand-written prose, as oko's
  is.** `cli/src/main.rs:licenses` keeps its name and its four parts and serves the full form.
  The arm in `cli/src/main.rs:run` keeps its position — before any file is named — and
  matches on the value. **The notice's text, pinned here because gates (3) and (4) read facts
  out of it:**

      md2pdf — its own source is MIT.

          Copyright (c) 2026 ivapo
          https://github.com/Ivapo/md2pdf/blob/main/LICENSE

      This binary is statically linked, so it carries work that is not md2pdf's and
      is not covered by that licence:

          Typst 0.15.1
          Project   https://github.com/typst/typst
          Bundled   as crates compiled in — typst, typst-pdf and their siblings
          Licence   Apache-2.0

          mitex 0.2.4
          Project   https://github.com/mitex-rs/mitex
          Bundled   as a crate compiled in; it translates LaTeX math into Typst's
          Licence   Apache-2.0

          Libertinus Serif and Libertinus Mono
          Project   https://github.com/alerque/libertinus
          Bundled   five faces, the body and code fonts of every page
          Licence   SIL Open Font License 1.1

          NewCMMath-Regular
          Project   New Computer Modern — https://ctan.org/pkg/newcomputermodern
          Bundled   one face, the math font
          Licence   GUST Font License

      Everything else is a Rust crate compiled from source. THIRD-PARTY-LICENSES.md
      names the 334 crates the resolve reaches, each under one or more of MIT,
      Apache-2.0 (once with the LLVM-exception), BSD-2-Clause, BSD-3-Clause, Zlib,
      Unicode-3.0, 0BSD, CC0-1.0, BSL-1.0 and the Unlicense. None is copyleft, so
      what they ask for is attribution, which is this notice. The full texts — the
      MIT terms, both font licences and that list — are compiled into this binary
      too:

          md2pdf --licenses=full

      This records provenance and is not legal advice.

  > **CORRECTED 2026-09-21, by `mpdf-012` Phase 1.** The notice pinned above is
  > the record of what shipped in September 2026, and it is kept. Its
  > *"None is copyleft"* is no longer true: merman, which `mpdf-012` compiles in
  > to draw diagrams, brings `cssparser`, `cssparser-macros`, `dtoa-short` and
  > `selectors` under MPL-2.0 through Cloudflare's `lol_html`. The notice now
  > names merman in the mitex shape, counts 365 crates, lists MPL-2.0 among the
  > terms, and names those four crates as copyleft per file, compiled in
  > unmodified, with their source on crates.io. It is 46 lines, inside the cap
  > this phase set. `cli/src/main.rs:NOTICE` is what tracks the code.

  **Every fact in it has a source, and the gate reads the ones it can.** The copyright line is
  `LICENSE`'s third line. Typst's and mitex's versions are their rows in
  `THIRD-PARTY-LICENSES.md`'s table; `334` is that table's row count and the eleven licence
  terms are the set its licence column names — both of which the generated file states in
  bold above its table, *"334 crates, 23 distinct licence expressions, 11 distinct terms"*,
  and gate (3) derives both from the rows rather than trusting the sentence. Five OFL faces
  and one GUST face are `core/assets/fonts/`'s six `.otf` files, by name prefix. **The five
  URLs are the one kind of fact no clause can read**; all five answered 200 on 2026-09-04, and
  the implementer opens them again before the plan closes. mitex's is the `repository` its own
  manifest declares, by `cargo metadata` — a draft filed mitex under Typst's project line, and
  a lens caught it, which is why it is a block of its own: it is not Typst's work.

  **What `--licenses=full` prints is Phase 13's stream, byte for byte** — four parts joined
  by `"\n\n"`, in Phase 13's order, unchanged; `cli/tests/cli_test.rs:expected_licences` is
  not edited.

  **`core/src/emit.rs`, the three `.typ` files and every golden are untouched, and so is
  `core/src/lib.rs`'s code**: `core/src/lib.rs:FONT_LICENSES` keeps its one reader. **One
  sentence of its doc comment moves** — *"`md2pdf --licenses` is the first such caller"*
  becomes `--licenses=full` — because a doc comment that names its caller wrongly is the drift
  `rules/` exists to refuse, one file over. It costs the first commit one edit in a third file
  and no release of its own: `5cf8948`, the `line_of` fix, already owes `core` a `0.1.3`, and a
  doc line rides it. The alternative — leave it and say so — was one lens's advice against
  another's, and is not taken because a sentence known to be false is not cheaper than a
  one-line edit.

- **Exit gate:** seven cases.

  (1) **The bare flag prints the notice and the grammar around it holds.** `md2pdf --licenses`
  exits 0; stdout is at most 50 lines, its first line is `md2pdf — its own source is MIT.`, its
  last is `This records provenance and is not legal advice.`, and it does not contain
  `SIL OPEN FONT LICENSE` — the swap detector case (2) leans on, asserted here because this is
  the test that holds the bare flag's stdout; `md2pdf --licenses extra.md` and
  `md2pdf --licenses full` exit 0 with stdout byte-identical to the bare flag's — `extra.md`
  still does not exist in the tree, for Phase 13's reason; `md2pdf --licenses=bogus` exits 2 and stderr names
  both values; a bare `md2pdf` still exits non-zero on clap's own message.
  `cli/tests/cli_test.rs:licences_run_without_a_document_and_a_document_runs_without_them` is
  extended rather than replaced.

  (2) **The full form is Phase 13's stream.**
  `cli/tests/cli_test.rs:licences_print_the_four_files_byte_for_byte` and
  `cli/tests/cli_test.rs:licences_carry_the_text_a_reader_needs` invoke `--licenses=full` and
  change in no other way — `expected_licences` and the five literals stand. **And the notice
  is not the stream**: case (1) asserts the bare flag's stdout does not contain
  `SIL OPEN FONT LICENSE`, so two arms swapped fail both cases.

  (3) **The notice's crate facts are the table's, derived and not copied.** One test reads
  `cli/THIRD-PARTY-LICENSES.md` off disk through `cli/tests/cli_test.rs:licence_file`, takes
  every line beginning `` | ` `` as a row, and from the rows derives: the `typst` row's
  version, the `mitex` row's version, the row count, and the set of licence terms — each
  licence cell split on ` OR `, ` AND `, ` WITH ` and `/`, every piece trimmed of whitespace
  and parentheses, so `(MIT OR Apache-2.0) AND Unicode-3.0` yields three. **Trimmed is
  load-bearing**: `fnv`'s cell is `Apache-2.0 / MIT`, spaces about the slash, and untrimmed it
  yields two extra terms that pass the substring assertions by accident — a lens counted
  thirteen where the prose says eleven. It asserts the bare flag's stdout contains
  `Typst {version}`, `mitex {version}`, `the {count} crates`, and every derived term as a
  substring. **It also asserts no derived term contains `GPL`, `MPL`, `EUPL`, `CDDL`, `EPL`
  or `OSL` — contains, so a future `LGPL-2.1` or `MPL-2.0` is caught; case-sensitively; and
  on the terms rather than the rows.** Measured: a
  case-insensitive grep over the rows hits four crate *names*, `simplecss`, `thiserror-impl`,
  `unic-langid-impl` and `unic-langid-macros-impl`, and none of them is a licence. That is
  what keeps *"None is copyleft"* a claim the suite checks rather than one the author
  remembers to update.

  > **CORRECTED 2026-09-21, by `mpdf-012` Phase 1.** The copyleft clause of
  > this case was rewritten, not deleted, when MPL-2.0 entered the tree. It is
  > now `cli/tests/cli_test.rs:copyleft_findings`, called on the real table
  > and notice: a term containing `GPL`, `MPL`, `EUPL`, `CDDL`, `EPL` or `OSL`
  > that is not exactly `MPL-2.0` still fails, `contains` and case-sensitive
  > over the terms as above; an MPL-2.0 crate the notice does not name as a
  > whole word fails; and a notice still carrying *"None is copyleft"* fails. A
  > second test hands the function each of the three, so the check is
  > falsified in the suite rather than once by hand.

  (4) **The notice's font facts are the directory's, derived the same way.** The same test
  lists `core/assets/fonts/*.otf` — `../core/assets/fonts/` from `CARGO_MANIFEST_DIR`, which
  is `cli/`, the path `expected_licences` already reads — counts the names beginning
  `Libertinus` and the names beginning `NewCMMath`, and asserts stdout contains each count
  *as the notice spells it*: a table from `one` to `six`, `{word} faces` for many and
  `one face` for one, so the prose is derived from the count rather than copied beside it,
  which is case (3)'s standard and closes the gap a lens named — a count edited to six with
  `five faces` left standing would otherwise pass. It also asserts `NewCMMath-Regular`,
  `SIL Open Font License 1.1` and `GUST Font License`.

  (5) **Both forms travel away from the repository.** `target/release/md2pdf` copied to a
  scratch directory outside the tree, run there with the working directory elsewhere, as
  `--licenses` and as `--licenses=full`, produces the same two stdouts as inside it. Phase
  13's clause, doubled. **Its limit, stated correctly this time**: a run-time read anchored on
  `CARGO_MANIFEST_DIR` passes this case, and passes case (7) too — `cargo package` builds and
  never runs, and `LICENSE` and `THIRD-PARTY-LICENSES.md` are both inside the archive it
  builds from, so such a read compiles and finds its file. Phase 13 wrote that its packaging
  run reaches that shape; it reaches a compile-time `include_str!` of a file the archive
  lacks, which is a different failure, and Phase 13's (5) now carries a dated note saying so.
  The shape is unrealistic for a hand-written `const` and four `include_str!`s, and is named
  rather than given a clause.

  (6) **The page does not move.** `target/release/md2pdf` over `samples/showcase/showcase.md`,
  `-o` into a scratch path, hashed with `shasum -a 256` before this phase's commit and after,
  identical.

  (7) **`cargo test --workspace` passes; `spec-lint` exits zero with no error; `cargo package
  -p md2pdf-cli` succeeds.** The last because the arm changes shape and the const is new, and
  Phase 13's gate (4) is what proves no `include_str!` in `cli/` reaches outside its own
  archive.
  `spec-lint`, run as `/Users/ivapo/dev/main/spec-driven-dev/bin/spec-lint .`, today reads 0
  errors and 62 warnings, every one `CIT_UNRESOLVED_PATH` and inherited.

  **What this gate deliberately does not assert**, as Phase 13's did not: that
  `THIRD-PARTY-LICENSES.md` is current against `Cargo.lock`. Case (3) checks the *notice*
  against the committed file, which is a different pair from OQ-15's — that question is the
  file against `cargo metadata` — so the file's own currency stays OQ-15's, and this phase
  takes none of its three answers.

- **Close-out.** **Two passages in `rules/pipeline.md`, both in `## The CLI`.** The grammar
  paragraph, whose sentence *"`--licenses` prints this program's MIT text, the two font
  licences each under its filename, and `THIRD-PARTY-LICENSES.md`, joined by blank lines"*
  goes false and becomes the two forms; and the licence-artifacts paragraph, whose closing
  *"`--licenses` prints them"* goes false the same way. The API paragraph's
  `core/src/lib.rs:FONT_LICENSES` sentence stays true — the const keeps its reader — and is
  not touched. **`rules/pipeline.md` is at 1279 of `max_lines: 1280`** as `spec-lint` prints
  it today; two passages that each grow, against one line of headroom, so **the cap moves to
  1300 with the edit**, as Phase 13 and the two before it did, rather than the prose being
  shaved.

  `README.md`, two sites: **`## Use`**, whose four-line invocation block carries a comment on
  its `--licenses` line — *"prints every licence the binary carries"* — that goes false and
  becomes the notice's, and gains a fifth line for `--licenses=full`; and whose `--licenses`
  paragraph says *"prints this program's own terms, the two font licences and the full
  third-party list"* — the full form's job now, and the notice's to name; and **`## Licence`**,
  whose first paragraph says the same in its second sentence.

  **`CLAUDE.md`: none needed** — the workflow stanza and the observable sentence do not move.
  **Status artifact: none needed** — `.spec-lint.yaml` has `status_artifacts: {}`.

  **Commit plan: two commits, one push**, on Phase 13's own shape — `b51d874` then `94c4a34`.
  First, `feat(mpdf-001)`: `cli/src/main.rs`, `cli/tests/cli_test.rs` and the one doc
  sentence in `core/src/lib.rs`, nothing else.
  Second, `spec(mpdf-001)`: this phase's `shipped` date, the two `rules/pipeline.md` passages
  and the cap, the two README sites, and both indexes regenerated by `spec-lint
  --write-index`, never by hand. The rollup goes `done` → `partial` as this phase is appended
  and back to `done` when the second commit lands.

### Phase 15 — a task list, the box drawn by the look

*Produces the observable: yes — a PDF from a document that today does not compile at all,
each task item set under a box its look draws, empty or ticked as the source wrote it.*

**Drafted 2026-09-25**, and appended per §6.1 step 2. Phase 8 made a task list marker a named
error and said in its own scope that *"support is a later phase or a later spec; the named
error is the honest floor meanwhile"*. This is that phase.

- **Step 0 — a decision, not only code?** Yes. What the dialect accepts is a decision this
  spec owns, and so is the call contract the looks meet, which this phase widens by one
  export.
- **Step 1 — does it remove or contradict shipped work?** **It lifts a refusal Phase 8 named as
  provisional, and nothing built is un-built.** Phase 8's reason for refusing still holds and
  is what shapes this phase: Typst has no checkbox element, and a drawn marker is a look
  decision that §2 gives to the template and not to the emitter. So the emitter names the
  construct and the look draws it, as `divider` already does. No shipped prose is actively
  misleading. Phase 8 says *"later"*, and this is later, so no `CORRECTED` note is owed.
- **Step 2 — the subject.** The dialect and the looks' contract, which this spec has owned
  since Phase 1 and Phase 9. So a phase, not a spec.

- **Scope: the marker replaces the bullet, and the whole list crosses as one call.**

  **Why one call per list and not one per item.** Wrapping the marker in something like
  `- #task(checked: true) body` would be the smallest diff, but it sets a box *beside* a
  bullet. GitHub hides the bullet of a task item, and Pandoc's LaTeX writer puts the box
  where the bullet was (`\item[$\square$]`). Typst's `list` cannot do either one item at a
  time: `marker` is set per list and chosen by depth, and `list.item` takes no marker. What
  can put a box where the bullet was is a function that sees the whole list. So a task list
  crosses as a single call and the look lays it out. The look's own choice decides both the
  box and the hanging indent under it. `terms`, with the box as the term, is one shape that
  gives both, and it is named here as evidence that the call can be met, not as a
  requirement.

  **What crosses.** In `core/src/emit.rs`, a bullet list whose *every* item carries a marker
  is written as

  ```typst
  #checklist(tight: true, (checked: false, body: [an unchecked task]), (checked: true, body: [a checked task]))
  ```

  `tight` is `ListFrame`'s `loose`, negated, so the look can decide the spacing the plain list
  arm already expresses through its separator. `checked` is the `bool`
  `Event::TaskListMarker` carries. `body` is the item's translated content in a `[…]` block,
  laid out as the block-quote arm lays out its own: `[\n`, the content through
  `prefixed("  ", …)`, then `\n]`. The golden pins those bytes. **No new escaping is
  involved**: characters are escaped in the text arm, as they already are for every item,
  and the markup escape is what keeps a `]` in a body from closing its block. The item arm
  already calls `escaped_frame`, which is the group-frame check and not an escape, and that
  call stays where it is. A nested list inside a task item therefore arrives already
  rendered in its body, and a checklist nested inside a plain item is ordinary item content.
  Both directions of nesting are free.

  **The marker is recorded, not written.** `ListFrame` gains one `Vec<Option<bool>>`, parallel
  to `items`. The marker arm writes the innermost open list's current slot, and
  `End(TagEnd::Item)` pushes `None` when no marker arrived. **The marker arrives right after
  `Start(Item)` in a tight item, and inside the item's `Paragraph`, before its text, in a
  loose one.** That ordering was measured against pulldown-cmark 0.13.4 in round 1, and the
  gate's loose fixture is what fails if a later parser moves it. **`End(TagEnd::Item)`
  stops prefixing an item whose slot is `Some`**: it stores the trimmed content unprefixed,
  since the `- ` it writes today would land inside the body. `End(TagEnd::List)` then picks
  one of three arms: every slot `None` is today's arm, byte for byte; every slot `Some`
  writes `#checklist(…)`; anything else is the refusal below.

  **Two new refusals, built where they stand**, on the caption and link refusals' pattern
  rather than through `describe`:

  - **`task list marker in an ordered list`**, at the marker's line. The number and the box
    both claim the one place in front of the item. Choosing between them is exactly the
    guess §2's *"escapes and rejects, never guesses"* forbids, and GFM does not settle it:
    GitHub keeps both.
  - **`list mixing task items and plain items`**, at the line of the **first item whose
    kind differs from the list's first item**. The box replaces the bullet, so a mixed list
    would ask the look to set one list two ways. The fix is one keystroke either way, and
    the message's location points at it.

  **`describe` loses its `TaskListMarker` arm into the "supported construct" group**, since
  the walk now handles the event. The property Phase 8 established still holds: every arm
  `describe` still names is reachable. After this phase, `describe` names raw HTML and a
  footnote reference and nothing else, and its doc comment already says the right thing.

  > **CORRECTED 2026-09-25, by Phase 16.** The paragraph above is kept as it was written.
  > Its claim that every name `describe` keeps is reachable is false for the footnote
  > reference: pulldown-cmark 0.13.4 never delivers one inside an image, so no caller can
  > hand it to `describe`. Phase 16 retires that name.

  **The import is conditional**, on the `has_diagram` shape in `core/src/emit.rs:header`:
  the header grows a `has_checklist` flag, and `checklist` joins the import list only on a
  document that wrote one. This is what keeps every shipped golden file byte-identical, as
  the comment above that list already argues.

  **The flag also crosses back from a footnote definition, which is where the `has_diagram`
  shape alone would break.** Definitions are walked separately, in
  `core/src/emit.rs:collect_definitions`, and a list inside one is supported today. A diagram
  needs no path back because it is refused inside a definition. A checklist is not refused
  there, so a flag set only by the main walk would leave `#checklist(` on the page with no
  import, and Typst's unknown-variable error names neither the construct nor the line. **The
  flag takes `math`'s path**: `Body` gains a `checklist: bool` beside `math`, and the
  footnote-reference arm ORs it in exactly where it does `*math |= body.math`. An uncited
  definition sets nothing, which is right, since an uncited definition is never written.
  Refusing a checklist inside a footnote was the alternative, and it is set aside because a
  plain list is accepted there. Accepting one kind of list and refusing the other would be
  a line in the dialect drawn by the implementation.

  **Both looks export `checklist`**, in `core/assets/template.typ` and
  `core/assets/press-release.typ`. The contract goes **from five exports to six, and the
  call stays at nine**. **The box is drawn rather than typed as a glyph**, e.g. a stroked
  `box` a little under the cap height, with a tick path when `checked`. This is the one
  look choice the spec does make, and it follows from §2's bundled fonts: `U+2610`/`U+2611`
  exist only if a bundled face carries them, and a missing glyph compiles silently into
  tofu. Size, stroke, tick shape and indent are each look's own. The press release takes
  the same shape as the article unless its implementer finds a reason not to, and records
  that reason in a comment.

  **Untouched:** `core/src/frontmatter.rs`, `core/src/sections.rs`, the math and diagram
  modules and `cli/src`. The lists that `:::` groups and the front-matter blocks already
  refuse are refused before the marker is seen, so neither guard moves.

- **Exit gate:** seven cases.

  **The fixture is written out**, on Phase 10's rule that a second person reproduces a probe
  rather than inventing it. `tests/fixtures/task_list.md` holds, in order, **with a one-line
  paragraph between each list and the next, and a blank line either side of that
  paragraph**, so no two lists merge and no paragraph is lazily continued into the item
  above it:

  - a `# Task list` heading;
  - a tight checklist `- [ ] an unchecked task` / `- [x] a checked task`;
  - a loose checklist of two items, one `[X]` (capital, which GFM also accepts);
  - a bullet list whose second item nests a two-item checklist;
  - a checklist whose first item nests a plain two-item bullet list;
  - a one-item checklist whose body carries `#`, `]` and `*emph*`, for the escape;
  - a one-item checklist whose body is **one sentence of at least sixty words**, so that it
    wraps at least twice in the article's two-column measure and in the press release's
    wider one. This is the item gate (3)'s hanging-indent clause is read off.

  **The footnote case is a fixture of its own**, `tests/fixtures/task_list_footnote.md`: a
  `# Footnote` heading, a paragraph carrying `[^1]`, and the definition
  `[^1]: - [ ] a task in a footnote`. **No checklist stands outside the definition**, and
  that is the point. Round 2 caught that inside the main fixture the case passed for the
  wrong reason, because the six checklists in the main walk import `checklist` whether or
  not the flag crosses back.

  The existing `tests/fixtures/unsupported_task_list.md` is **renamed** to
  `tests/fixtures/mixed_task_list.md`, and a plain third item `- a plain item` is appended
  **on a line of its own**. The file ends today with no newline after `- [x] a checked task`,
  so one is written first. It is now the mixed refusal's fixture, and **the line it pins
  moves from 3 to 5**: the task items stand on lines 3–4 and the plain item on 5.

  (1) **The golden.** `tests/golden/task_list.typ` is the fixture's `md_to_typst` output,
  asserted in `core/tests/golden_test.rs` beside `LIST_SPACING_MD`, on its shape. It shows
  `checklist` in the import line and exactly **six** `#checklist(` calls, with
  `tight: false` on the loose one only. **Beside it, the footnote fixture gets an inline
  assertion rather than a golden**, on the shape Phase 12 gate (1) used. Its `md_to_typst`
  import line names `checklist`, its one `#checklist(` stands inside `#footnote[`, and its
  `md_to_pdf` starts with `%PDF`. This is the case that fails an implementation whose flag
  does not cross back from a definition, and it fails there twice: the import lacks the
  name, and the compile stops on an unknown variable.

  (2) **It compiles in both looks, and the brackets are gone.** `md_to_pdf` over the fixture
  starts with `%PDF`, once as written and once with `template: press-release` in a
  frontmatter block, the substitution Phase 11 gate (5) spelled out. A `pdftotext` dump of
  each carries every task body's text **and no `[ ]`, `[x]` or `[X]` anywhere**. That is
  the mechanical form of "the marker did not reach the page as text".

  (3) **The box is seen, once.** One `pdftoppm -r 150` page image per look is attached to
  the review record. Unchecked and checked are distinguishable at a glance, a wrapped task
  body hangs under its own first line rather than under the box, and no item shows a bullet
  beside a box. **This is the gate's one non-mechanical clause, and it is non-mechanical on
  purpose.** A drawn box is vector content that `pdftotext` cannot see, and asserting its
  path operators would pin a look choice this phase leaves to the look.

  (4) **Both refusals fire and name their line**, as rows of
  `core/tests/golden_test.rs:each_refused_construct_names_itself_and_its_line`. That test
  keeps its name and loses its only row. **It asserts `line == 3` for every row today, so
  each row gains its own expected line**, as a fourth tuple element. The mixed fixture
  refuses with `list mixing task items and plain items` at line 5, and an inline ordered
  case (`1. [ ] a`) refuses with `task list marker in an ordered list` at line 1. The test's
  doc comment, which narrates math leaving and *"the marker is what is left here"*, is
  rewritten. `cli/tests/cli_test.rs:math_and_a_task_list_marker_exit_non_zero_and_name_themselves`
  has its task row moved to the renamed fixture, the new construct name and `line 5`. It
  asserts `line 3` for both rows today, so it too gains a per-row line: the math row keeps
  3. **Its name stays**: the fixture still carries a marker, and the test exits non-zero on it.

  (5) **The contract grows by one needle, and a second one says the look reads the flag.**
  `core/tests/golden_test.rs:every_bundled_template_meets_the_call_contract` gains
  `#let checklist(` among the export needles, in the `#let X(` form its five neighbours
  take, so that a comment cannot satisfy it. A second needle, `checked`, rests on the
  argument the `affiliation` pair makes: a look that takes the item and ignores whether it
  is ticked satisfies the first needle alone. **`checked` is knowingly weaker than
  `super(`**. It names a field the look reads, not a call that renders it, and no call is
  common to every way of drawing a tick. Round 1 raised this and it was accepted as a
  stated limit. The rules paragraph's count, *"the export list is five
  and the call is nine"*, becomes six and nine.

  (6) **The front door's refused row becomes an accepted one.**
  `core/tests/examples_test.rs` checks the claims the dialect's public page made. Among
  them, `tests/fixtures/examples/error/task-list.md` is `REFUSALS`' row pinning
  `unsupported markdown construct 'task list marker' at line 1`. This phase makes that claim
  false, so **the fixture moves to `tests/fixtures/examples/ok/task-list.md` with its bytes
  unchanged**, and `REFUSALS` loses the row. The array type goes from `[_; 3]` to
  `[_; 2]`. `the_fixtures_are_the_pages_twelve_rows_and_its_two_assets` asserts ten
  accepted rows and two refusals, and its messages and doc comment say so. The row count
  stays twelve, so the test's name and the file's "twelve claims" survive. The module
  comment's *"a task list is refused"* is the one example of a public promise that
  becomes false, and it is replaced with one that is still true. **"Frozen" meant the page's
  bytes, not the page's verdicts.** The file tests a promise as a reader meets it, and a
  promise the engine no longer keeps is not one a test should keep asserting. Moving the
  row is the honest edit, and the bytes are untouched.

  (7) **Nothing else shipped moves, and the corpus stays clean.** `cargo test --workspace`
  passes with **no shipped golden edited**. That is the conditional import's whole
  argument, and the diff is where it shows. `spec-lint` exits with zero errors. The diff
  names `core/src/emit.rs`, the two looks, `core/tests/golden_test.rs`,
  `core/tests/examples_test.rs`, `cli/tests/cli_test.rs`, the two new fixtures and the golden, the
  renamed fixture, the moved example, the close-out's prose, this spec and the two
  regenerated indices, and nothing else.

- **Close-out.**

  `rules/pipeline.md`, four passages. **The dialect paragraph**: *"Twenty-seven things are
  supported"* becomes twenty-eight, and task lists join the list beside bullet lists.
  **A sentence under it** says a task list crosses as one `checklist` call and why, and
  names the two refusals. **The rejection paragraph at "Everything else is an error"**
  drops *"and a task list marker"*. **The paragraph after it**, which argues `describe`'s
  reachability *through* the marker, is rewritten around the two arms that remain. **The
  templates paragraph**: the export list and its count, the conditional import's
  enumeration, and the needle sentence. **The file is at 1405 of `max_lines: 1405`** as
  `spec-lint` prints it today, so **the cap moves with the edit**, as Phases 13 and 14 moved
  it. The new number is the measured count after the edit, plus nothing.

  **`core/src/emit.rs`, two comments**, in a file the phase already edits: the one in
  `options` saying *"only the task list marker still names itself as an error"*, which
  becomes false; and `describe`'s, which is checked and left as it is if it still reads
  true.

  `README.md`, two sites. *"A task list item, `- [ ] a`, is an error for now."* becomes a
  sentence saying task lists are supported, that the box replaces the bullet, and naming
  both refusals. **The examples paragraph near the top** (lines 31–34 as round 2 measured
  them) also changes: it says the page shows *"the three refusals"* and that
  `examples_test.rs` *"compiles the nine it accepts and holds the three it refuses"*. The
  second becomes ten and two with gate (6). The first describes Letur's live page, which
  keeps its three refusals until Letur takes the version, so it is reworded to stop counting
  rather than to count what the page does not yet show.

  **Samples: none needed.** `samples/showcase/showcase.md` is where a reader would look, but
  its anchors test pins heading lines. Adding a section there is a separate edit with its
  own trap (Phase 12's close-out), and a demo is not what this phase owes.

  **`CLAUDE.md`: none needed.** The observable sentence does not move. **Status artifact:
  none needed**, since `.spec-lint.yaml` has `status_artifacts: {}`. **Letur: none in this
  repository, and one debt named there.** The looks ship inside `core`, so Letur gains task
  lists by depending on the version that carries them. Publishing that version is not this
  phase. **Letur's `web/index.html` lists a task list among its refusals** (at `:556` and
  `:569` as round 1 measured it), and `mpdf-011`'s gate quotes that sentence. So Letur's page
  claim goes false the day Letur takes the version. That edit belongs to Letur's
  repository, at its bump, and this phase's report says so rather than leaving it to be
  discovered.

  **Commit plan: two commits, one push.** First, `feat(mpdf-001)`: the code, the looks, the
  fixtures, the golden and both test files. Second, `spec(mpdf-001)`: this phase's `shipped`
  date, the `rules/pipeline.md` passages and cap, the two README sites, and both indexes
  regenerated by `spec-lint --write-index`. The rollup goes `done` → `partial` as this phase
  is appended, and back to `done` when the second commit lands.


### Phase 16 — the footnote arm the reject path never sees

*Produces the observable: no. No input compiles differently, and none is refused
differently, before or after this phase. That is the point of it: the phase corrects what
the code and the rules claim about the reject path, and changes nothing the reader of a
PDF can see. It is argued for below rather than folded silently into a commit, because the
claim it corrects is Phase 8's stated property and Phase 7's stated decision.*

**Drafted 2026-09-25**, from a probe run while Phase 15 closed out.

- **Step 0 — a decision, not only code?** Genuinely unclear, so the cheapest spec action the
  test allows. The code change is one arm. But Phase 7 *decided* to keep that arm, for a
  reason written into this spec, and Phase 8 set the property the arm now breaks: *"every
  arm in `describe` is reachable … the property a later reader can check in one sitting"*.
  A commit alone would leave both statements standing.
- **Step 1 — does it remove or contradict shipped work?** It contradicts one shipped
  *premise*, not shipped behaviour. Phase 7's paragraph is actively misleading, so it gets
  a dated `CORRECTED` note in place, beside the text, and the original is kept. Nothing
  built is un-built: every input that compiles today compiles to the same bytes, and every
  refusal keeps its message.
- **Step 2 — the subject.** The dialect's reject path, which this spec has owned since
  Phase 1. So a phase.

**The evidence.** `core/src/emit.rs:describe` has two callers. The main walk's reject arm
never passes it a `FootnoteReference`, because the walk handles every one. The alt-text
capture's reject arm is the other caller, and it would pass one only if the parser
delivered a `FootnoteReference` between `Start(Tag::Image)` and `End(TagEnd::Image)`.
Twenty-five spellings were probed against pulldown-cmark 0.13.4 with this file's own
`options()`, each followed by a blank line and `[^1]: n`. **Each produced at least one
`FootnoteReference`, none of them inside an `Image`, and none formed an image at all.** The
`[^1]` claims its own closing bracket, and the `![` above it is left with no bracket to
close. The list, written out on Phase 10's rule that a second person reproduces a probe
rather than inventing it, as Rust string literals:

```text
"![a [^1] b](x.png)"            "![see[^1]](x.png)"             "![a[^1]](x.png)"
"![a [^1]b](x.png)"             "![[^1]](x.png)"                "![a[^1] ](x.png)"
"![ [^1] ](x.png)"              "![a[^1]][r]\n\n[r]: x.png"     "![a [^1]][r]\n\n[r]: x.png"
"![a[^1]]\n\n[a[^1]]: x.png"    "![a [^1]][]\n\n[a [^1]]: x.png" "![a [^1]]: x.png"
"![a *[^1]*](x.png)"            "![a `x` [^1]](x.png)"          "![a [^1][] b](x.png)"
"![a [b [^1] c](y) d](x.png)"   "![a ![b[^1]](y.png) c](x.png)" "![a\n[^1]](x.png)"
"![a [^1]](<x.png>)"            "![a [^1]] (x.png)"             "![a [^1]](x.png \"t\")"
"![a [^1]](x.png)[^1]"          "- ![a [^1]](x.png)"            "> ![a[^1]](x.png)"
"| h |\n|---|\n| ![a[^1]](x.png) |"
```

A twenty-sixth, `"![a\\[^1]](x.png)"`, was dropped from the list because its escaped bracket
leaves no reference at all, so it tests nothing. A reference *inside* inline code, as in
`` ![`[^1]`](x.png) ``, does form an image, but the `[^1]` is code text there and no
reference arrives, which is why no spelling of that shape is listed. Round 1's reviewer
ran forty-five spellings of their own, adversarial ones included, and none nested a
reference either.

- **Scope.** In `core/src/emit.rs`:

  - `describe` loses its `Event::FootnoteReference(_)` arm into the "supported construct"
    group, beside `TaskListMarker`. After this phase it names raw HTML — `raw HTML block`
    and `raw HTML` — and nothing else. Its doc comment, *"Every arm below is reachable"*,
    becomes true again **read as the rules read it, by construct name**, and is left as
    written. The name `raw HTML block` sits on both a `Start` and an `End` arm, and only
    the `Start` one can fire, since the walk stops there. That was true before this phase
    and is not what the property counts. Both raw HTML names stay reachable:
    `raw HTML` inside alt text is already pinned by
    `core/tests/golden_test.rs:an_out_of_dialect_construct_inside_alt_text_is_still_an_error`.
  - **The parse is pinned, not assumed.** A unit test in `emit.rs`'s `tests` module walks
    `parser(md)` for each of the twenty-five spellings above, each followed by
    `\n\n[^1]: n\n`. It asserts two things per spelling: that at least one
    `FootnoteReference` arrives, so no row passes by testing nothing, and that none arrives
    while an `Image` is open. It asserts **nesting**, not that
    no image forms: a later pulldown-cmark that forms an image *and* keeps the reference as
    text would be harmless, and failing on it would be noise. If an upgrade ever nests one,
    this test fails and names the spelling. It fails before the alt capture meets the event
    and would refuse it as `supported construct`, the nonsense message the alt-capture
    comment already warns about.

  **Untouched:** every other arm of the walk, both looks, every fixture and golden file,
  `cli/src`. The alt capture's own reject arm stays as it is. It still refuses raw HTML,
  and it is the path the pinned test guards.

- **Exit gate:** four cases.

  (1) **The pin.** The new unit test carries the twenty-five spellings listed above,
  verbatim, and passes. It fails on a parser that nests a reference, and it also fails on a
  row that yields no reference. Both assertions are on the event sequence, not on the
  emitted markup.

  (2) **Nothing moves.** `cargo test --workspace` passes with no fixture and no golden file
  edited, and `an_out_of_dialect_construct_inside_alt_text_is_still_an_error` still passes
  unedited. That is what shows the one remaining alt-text refusal survived the change.

  (3) **The claim is checkable in one sitting again.** The string literals in `describe`'s
  body are exactly `raw HTML block`, `raw HTML`, `markdown construct` and
  `supported construct`, and `FootnoteReference` appears in it only in the "supported
  construct" group. `grep -n '"footnote reference' core/src/emit.rs`, with the opening
  quote only, finds one line: the in-place refusal
  `"footnote reference inside a footnote definition"`. Today it finds that line and
  `describe`'s arm.

  (4) **The corpus stays clean.** `spec-lint` exits with zero errors. **The diff read is the
  build's**, from the commit that lands this phase's reviewed text to the phase's push. It
  names `core/src/emit.rs`, this spec (the `shipped` date alone), `rules/pipeline.md` and
  the two regenerated indices, and nothing else. The phase text, both `CORRECTED` notes and
  the review record land before that, in the review-round commit.

- **Close-out.**

  `rules/pipeline.md`, one passage: the paragraph after *"Everything else is an error"* says
  that two arms remain, *"raw HTML and a footnote reference"*. It becomes one arm, raw
  HTML, with one sentence on why a footnote reference cannot reach the alt capture, and the
  name of the test that pins it. The cap moves to the measured count if the edit changes it.

  **README: none needed.** It never names `describe` or the footnote arm, and no refusal a
  user can meet changes. **Samples, `CLAUDE.md`, status artifact: none**, for the reasons
  Phase 15 gave. **Letur: none.** Letur's page lists no footnote refusal, and no behaviour
  changes.

  **Commit plan: two commits, one push**, after the review-round commit that lands this
  phase's text, both `CORRECTED` notes and the review record. First, `refactor(mpdf-001)`:
  the arm and the pinned test. Second, `spec(mpdf-001)`: this phase's `shipped` date, the
  rules passage, and both indexes regenerated.


### Phase 17 — an article is one column until it asks for two

*Produces the observable: yes — every document that leaves `columns` out, under the
`article` look, typesets in one column instead of two.*

**Drafted 2026-09-25**, at the author's request: a document that says nothing about layout
should arrive in one column, and two columns become a choice a paper makes by writing
`columns: 2`. The `article` look stays the default look, and nothing else about it changes.

- **Step 0 — a decision, not only code?** Yes. A shipped default is a decision this spec
  owns. OQ-3 set `columns` to default `2`, Phase 2 built it, and OQ-10 / Phase 9 made it
  the article's convention.
- **Step 1 — does it remove or contradict shipped work?** It contradicts a shipped decision
  of this spec's own, and removes no phase. **No phase is cut.** Phase 2's schema, Phase
  9's per-look resolution and every construct they carry stay built, and only the
  article's number moves. So the five statements that name `2` as the article's default
  each get a dated `CORRECTED` note in place, beside the text, with the original kept:
  §1's example, OQ-3's resolution, Phase 2's scope and gate, OQ-10's resolution, and
  Phase 9's scope. The change itself is argued here as a phase, on Phase 16's precedent
  for a note and a phase together. §6.1 step 1 reads "never a phase" for work that
  contradicts shipped work. The precedent applies because nothing is cut here: a shipped
  default moves, and the construct that carries it stays.
- **Step 2 — the subject.** The frontmatter schema and the looks' contract, which this spec
  owns. So a phase.

- **Scope: one number, and what states it.**

  **The code.** In `core/src/frontmatter.rs`, `Template::columns` returns `1` for
  `Template::Article`. Three comments in that file say the old default and are rewritten:
  `Template::columns`' doc comment, *"An article runs in two columns and a press release in
  one"*; `Frontmatter::default`'s, *"The article look, in the two columns its convention
  gives"*; and the comment above the resolution in `parse`, *"so a press release is
  single-column without saying so"*, which is no longer what tells the looks apart.

  Two unit tests in that file's `tests` module change. In
  `the_look_gives_the_column_count_the_document_left_out`, the first assertion,
  `parse("template: article\n", 2)`, expects `1`. Its second, for `press-release`, stays.
  `an_explicit_column_count_wins_over_the_convention` today holds only
  `template: press-release` with `columns: 2`, in both key orders. It **gains the same two
  blocks for `template: article`**, `"template: article\ncolumns: 2\n"` and
  `"columns: 2\ntemplate: article\n"`, each expecting `2`.

  **The per-look resolution stays, knowingly unobservable for now.** Both looks now give
  `1`, so `columns.unwrap_or(out.template.columns())` in `core/src/frontmatter.rs:parse`
  gives the same answer whichever look is read. The mechanism is kept anyway. It is Phase
  9's decision and costs one match. A look added later with a different convention would
  need it back, and deleting it is a separate decision this phase does not take. The limit
  is stated rather than hidden: until two looks differ, no test can tell a resolution that
  reads `template` from one that ignores it.

  **The look's own fallback follows the schema.** `core/assets/template.typ`'s signature
  default `columns: 2` becomes `columns: 1`. It applies only to a hand-written call, since
  `core/src/emit.rs:header` names every argument on every real call, per OQ-10. A
  hand-written call and a real one then agree about the default.

  **The golden files: thirty-three move, by one token each.** Measured on 2026-09-25, by
  regenerating every `tests/golden/*.typ` from its same-named fixture with the article
  default at `1`. 33 of the 36 files change. Each changes only the `columns: 2,` in its
  `#show: template.with(…)` line, to `columns: 1,`. The three that do not move are the
  ones whose fixture names `columns` or selects `press-release`. Each golden is
  regenerated with `md2pdf --emit-typst`, run from `tests/fixtures/`, and never
  hand-edited. The inline header in
  `core/tests/golden_test.rs:absent_frontmatter_gets_every_default` moves by the same token.
  Every other test that failed during the measurement compares against a golden file and
  passes once the goldens move.

  **The diagram tests keep their four configurations, in two tables.** Two tables read the
  empty row `""` as article-at-two-columns, and both change the same way: `""` becomes
  `"columns: 2\n"`, and `"columns: 1\n"` becomes `""`. So the four configurations stay
  article-two, article-one, press-one and press-two. The first is the `LOOKS` table in
  `core/src/lib.rs`'s tests, a four-tuple table that also carries each configuration's
  size, margin and column count. Only the strings are relabelled, and each row's numbers
  stay: the article row with `2.0` columns now reads `"columns: 2\n"`, and the one with
  `1.0` reads `""`. The second is
  `core/tests/golden_test.rs:DIAGRAM_LOOKS`, a table of strings alone, read by
  `the_diagrams_fixture_compiles_to_a_pdf_in_every_look_and_column_count` and
  `each_familys_fixture_compiles_to_a_pdf_in_every_look_and_column_count`. Its doc
  comment, *"each look, at one column and at two"*, stays true only because the swap is
  made. Left alone, both of its rows would be article-one and the table would silently
  cover three configurations. The default now
  stands for article-one, and is still compiled and measured at layout time. The two tests
  that read the table, `diagrams_are_sized_by_the_looks_rule_in_all_four_configurations`
  and `the_narrow_families_take_the_column_and_er_the_tolerance`, keep their names and
  their assertions. Only which row stands for which configuration moves. The comments that
  say *"from `article`'s literals at two columns"* describe the bands, which are properties
  of the diagrams, and stay true.

  **What now exercises the article at two columns**, stated because it narrows. No golden
  fixture does, since every one that left `columns` out moves to one column. The article
  at two columns is held by the two `columns: 2` rows above, by the new inline case in gate
  (1), and by `samples/article.md`, which names `columns: 2` and is compiled by the anchors
  tests. Phase 15's `the_task_list_fixture_compiles_to_a_pdf_in_both_looks` now compiles
  the article at one column. The sixty-word item was sized to wrap in the article's
  two-column measure, and in one column it still wraps at least once. The item's reason
  for existing, a wrapped task hanging under its first line, still holds. The doc comment's
  record of a page image read on 2026-09-25 stays as written, since that is when it was
  read.

  **Five sites in three samples say the old default.** Each is reworded **in place, on the
  same number of lines**, so no heading moves and no anchor the tests pin moves:
  - `samples/showcase/showcase.md:51`, *"title block, two columns, no numbers on anything"*,
    becomes *"title block, one column, no numbers on anything"*;
  - `samples/showcase/showcase.md:67–70`, *"the count your look brings, which is 2 for an
    article. This file says 1, which is why you are reading one wide column rather than
    two narrow ones."*, says that both looks bring 1, and that this file names it anyway;
  - `samples/article.md:31`, *"2 for an article, 1 for a press release"*, and `:33`,
    *"arrives with no title block and two columns"*, say one column for both;
  - `samples/press-release.md:32`, the table row `| article | 2 |` under *"Look |
    Columns"*, becomes `| article | 1 |`.

  The sweep that found them is gate (4)'s own pattern. Every sample already names
  `columns` or selects `press-release`, so no sample's layout moves. Only the prose moves.
  The pattern's other hits stay true and are left as they are: a sentence conditional on
  two columns (*"In two columns, …"*), the diagram bands' comments in `lib.rs`, and
  README sentences about `samples/abstract.md`, which names `columns: 2` itself.

  **Untouched:** `core/src/emit.rs`, `core/src/sections.rs`, the math and diagram modules,
  `core/assets/press-release.typ`, `cli/src`, and every fixture's markdown.

- **Exit gate:** five cases.

  (1) **The default is one column, and two is still a key away.** In
  `core/src/frontmatter.rs`'s tests, `the_look_gives_the_column_count_the_document_left_out`
  asserts `1` under `article` and under `press-release`, and
  `an_explicit_column_count_wins_over_the_convention` asserts `2` for `columns: 2` under
  both looks, in either key order: four blocks, two of them new. In
  `core/tests/golden_test.rs`, a new inline case asserts that `md_to_typst` of
  `---\ncolumns: 2\n---\n\n# H\n` carries `columns: 2,` in its show line, and that the same
  document without the key carries `columns: 1,`.

  (2) **The goldens move by one token and nothing else.** From the review-round commit to
  the phase's push, the diff under `tests/golden/` touches exactly 33 files. In each, the
  one changed line differs from its predecessor only by `columns: 2,` → `columns: 1,`.
  `git diff -U0 <review-round commit> HEAD -- tests/golden` shows 33 removed and 33 added
  content lines, not counting the `---`/`+++` file headers, and every pair differs by that
  token alone. No fixture under `tests/fixtures/` changes.

  (3) **It holds at layout time, not only in the markup.** The diagram tests pass with
  both tables as reassigned above, and each table lists four distinct configurations. Their `""` row compiles the default and measures every
  diagram against the one-column rule, so a default that reached the header but not the
  page fails there.

  (4) **The prose is true and the anchors hold.** The sweep
  `grep -rnE "2 for an article|\| *article *\| *2|two columns|two narrow|default is 2|two-column|runs in two" samples README.md core/src core/assets cli/src`
  returns, after the build, only the hits named above as staying true: `samples/showcase/sections/figures.md:104`,
  the five band comments in `core/src/lib.rs`, and `README.md`'s two sentences at `:73` and
  `:87`. Before the build it also returns the five sample sites and the two doc comments.
  Each edited sample keeps its line count. `core/tests/golden_test.rs:the_articles_last_heading_is_not_on_the_first_page`
  and the rest of the suite pass: `cargo test --workspace`.

  (5) **The corpus stays clean.** `spec-lint` exits with zero errors. The build's diff, from
  the review-round commit to the push, names `core/src/frontmatter.rs`,
  `core/assets/template.typ`, `core/src/lib.rs`, `core/tests/golden_test.rs`, the 33
  goldens, the three samples, `rules/pipeline.md`, `README.md`, this spec (the `shipped`
  date alone) and the two regenerated indices, and nothing else.

- **Close-out.**

  `rules/pipeline.md`, two passages. The frontmatter paragraph's
  `Frontmatter::default` gives *"… two columns …"* becomes one column. The resolution
  paragraph, *"An absent `columns` takes the selected look's convention — `2` for
  `article`, `1` for `press-release`"*, says `1` for both, and keeps one sentence on why the
  resolution stays. The cap moves to the measured count if the edit changes it.

  `README.md`, the `template` table: the `article` row's *"Columns without a `columns`
  key"* becomes `1`. The sentence under it, *"so a press release is a single column without
  saying so"*, is reworded, since that is no longer what tells the looks apart. Any other
  README sentence that states the article default is found with `grep -n "column"` and
  corrected in the same pass. Sentences about `samples/article.md` stay, since that sample
  names `columns: 2` itself.

  **`CLAUDE.md`: none needed.** The observable sentence does not move. **Status artifact:
  none**, as before. **Letur: none in this repository, and a debt named there.** Letur
  gains the default by taking the version. Its `tests/fixtures/samples/` holds copies of
  `samples/article.md` and `samples/showcase/showcase.md` that carry the old prose, and its
  own specs mention "one or two columns". Those belong to Letur's bump, in the same change
  as Phase 15's task-list debt.

  **Versioning, stated because it decides the release.** This changes the output of every
  existing document that leaves `columns` out, without the author writing anything. It
  ships in the same minor release as Phase 15, not in a patch, so a caller on `0.3` never
  receives it silently.

  **Commit plan: two commits, one push**, after the review-round commit that lands this
  phase's text, its five `CORRECTED` notes and the review record. First,
  `feat(mpdf-001)`: `frontmatter.rs`, `template.typ`, `lib.rs`'s table, `golden_test.rs`,
  the 33 goldens and the three samples. Second, `spec(mpdf-001)`: this phase's `shipped`
  date, the rules passages and cap, the README, and both indexes regenerated.


### Phase 18 — the page's rows, re-mirrored

*Produces the observable: no. No document compiles or is refused differently. The phase
restores what `core/tests/examples_test.rs` claims to check, the public page's twelve rows
as a reader meets them, and corrects one quoted sentence in `mpdf-011`. It is argued for
because Phase 15's gate (6) chose the shape this phase reverses, and reversing a recorded
choice silently is what §6.1 exists to prevent.*

**Drafted 2026-09-25**, after Letur took `md2pdf-core` 0.4.0 under its own `mpdf-006` Phase 5
(Letur commits `946c060`, `e5e6301`, `50a73dd`). Letur did not keep the page's task list
row and move it to the accepted examples, the shape Phase 15 gate (6) gave this repository's
copy. It **replaced** the row with a refused one, so the page still shows twelve rows, nine
accepted and three refused. The engine's copy now disagrees with the page in both
directions: it carries an accepted row the page no longer shows, and lacks a refused row
the page does show.

- **Step 0 — a decision, not only code?** Yes, a small one. Phase 15 gate (6) decided that
  the frozen row moves to `ok/` "with its bytes unchanged". What stays true is the file's
  own purpose, that the fixtures are the page's rows. That purpose now asks for the
  opposite move, and a reversed decision is recorded, not made silently.
- **Step 1 — does it remove or contradict shipped work?** It reverses one fixture move of
  Phase 15's, and no phase is cut. Phase 15's text is not misleading: it described the page
  as it stood when it shipped, and the change is Letur's. So it gets no `CORRECTED` note.
  `mpdf-011`'s gate (2), at `specs/repository_split_spec.md` in its Phase 2 gate, quotes
  `unsupported markdown construct 'task list marker' at line 1` as one of the page's three
  refusal sentences. That sentence is now false twice over, since the page no longer
  carries it and the engine no longer prints it. It gets a dated `CORRECTED` note in
  place, which lands in this phase's review-round commit.
- **Step 2 — the subject.** The dialect's public claims, which `examples_test.rs` holds for
  this spec. So a phase.

- **Scope.**

  **The fixtures follow the page.** The page's rows, read off Letur's `web/index.html`
  `data-example`/`data-expect` attributes at `50a73dd`, are:
  - accepted (nine): `caption-table`, `caption-listing`, `caption-image`, `figure-group`,
    `name-and-reference`, `display-math`, `frontmatter`, `footnote`, `citation`;
  - refused (three): `raw-html`, `ordered-task-list`, `math-refusal`.

  So:
  - `tests/fixtures/examples/ok/task-list.md` is **deleted**. It is not moved to a new name.
    The task list the page stopped showing is exercised by Phase 15's own
    `tests/fixtures/task_list.md` and its golden, so nothing about task lists loses a test.
  - `tests/fixtures/examples/error/ordered-task-list.md` is **added**, holding the page's
    `<script>` content exactly: the 42 bytes `1. [ ] a numbered task\n2. [x] and a second`,
    **with no trailing newline**, the shape every frozen row already has.
  - In `core/tests/examples_test.rs`, `REFUSALS` goes back to `[(&str, &str); 3]`, in name
    order, as `rows` sorts them:
    `("math-refusal", …)`, then
    `("ordered-task-list", "unsupported markdown construct 'task list marker in an ordered list' at line 1")`,
    then `("raw-html", …)`. The other two sentences are unchanged.
  - `the_fixtures_are_the_pages_twelve_rows_and_its_two_assets` asserts **9** accepted and
    **3** refused again. Its doc comment's summary line, *"twelve rows, ten of them
    accepted"*, says nine. Phase 15's paragraph about moving the row is replaced by one
    saying the page replaced it, re-mirrored here in Phase 18. Its messages say nine and
    three.
  - Two provenance claims in the file stay true by saying when the page changed. The
    module comment says the fixtures were *"taken out of it at the split and frozen
    there"*, and `REFUSALS`' doc comment says each sentence was transcribed *"at the
    split"*. Each gains *"or, for the ordered task list, from Letur's page at `50a73dd`"*,
    or words to that effect.
  - The module comment's list of example promises, *"a caption makes a figure, a `[@key]`
    cites, raw HTML is refused"*, stays true and is left as it is.

  **Phase 15's "frozen meant the page's bytes, not its verdicts"** still holds: every file
  kept here is byte-identical to its page row. What moved is which rows the page carries.

  **Untouched:** every source file, both looks, every golden, `cli/`, the samples and the
  two assets `pipeline.svg` and `refs.yml`.

- **Exit gate:** four cases.

  (1) **The directories are the page's rows.** `ls tests/fixtures/examples/ok` lists the
  nine accepted names above, each with `.md`, and `ls tests/fixtures/examples/error` lists
  the three refused ones. `wc -c tests/fixtures/examples/error/ordered-task-list.md` reads
  `42`, and `tail -c 1` of it is `d`, not a newline.

  (2) **Every row behaves as the page says.** `cargo test -p md2pdf-core --test
  examples_test` passes: the nine compile, the three refuse with their sentences, the
  names match `REFUSALS` in order, and the two assets keep their byte lengths.

  (3) **Nothing else moves.** `cargo test --workspace` passes with no golden edited.

  (4) **The corpus stays clean.** `spec-lint` exits with zero errors. The build's diff, from
  the review-round commit to the push, names `core/tests/examples_test.rs`, the deleted
  `ok/task-list.md`, the added `error/ordered-task-list.md`, `rules/pipeline.md` if its
  sentence below needs it, `README.md`, this spec (the `shipped` date alone) and the
  regenerated indices, and nothing else.

- **Close-out.**

  `README.md`'s examples paragraph says `examples_test.rs` *"compiles the ten it accepts and
  holds the two it refuses"*. It goes back to nine and three. The page paragraph above it
  already stopped counting, in Phase 15, and stays that way.

  `rules/pipeline.md`: `grep -n "examples_test\|task-list" rules/pipeline.md` decides it. A
  sentence that counts the rows or names the moved fixture is corrected, and otherwise
  none is needed.

  **Letur: none.** This follows Letur. Letur's report noted that its own page test became
  the only check of the middle row against the compiler, and this phase is what makes the
  engine check it again.

  **Commit plan: two commits, one push**, after the review-round commit that lands this
  phase's text, `mpdf-011`'s `CORRECTED` note and the review record. First,
  `test(mpdf-001)`: the two fixture changes and `examples_test.rs`. Second,
  `spec(mpdf-001)`: this phase's `shipped` date, the README, any rules sentence, and the
  indices regenerated.


### Phase 19 — the book look, and the file the chapter looks share

*Produces the observable: yes — `template: book` typesets a document as a book: a title
page, every `#` on a new page under a chapter opening, the chapter's title at the top of
its other pages.*

**Drafted 2026-12-27**, at the author's request, for anything long in chapters: a book, a
thesis, a manual, course notes. Three designs were prototyped over one text, a master with
three chapters, and shown as PDFs. **The author chose all three, as three looks**: the
*manual* design is `book`, the *classic* is `novel`, the *thesis* is `thesis`. No key is
added for that, because `template` already picks a look. This phase builds `book` and
everything the three share. Phase 20 adds the other two, Phase 21 the `paragraphs` key,
Phase 22 the contents page. **All four go out in one release.**

- **Step 0 — a decision, not only code?** Yes. A look is a public name, and what opens a
  chapter, what counts as a page and where the front matter goes are decisions.
- **Step 1 — does it remove or contradict shipped work?** No. The two shipped looks do not
  move, and the gate proves it.
- **Step 2 — the subject.** The looks and their contract, which §2 and Phase 9 own. So a
  phase.

**Decided by the author**

- *"Chapter 1"* stands above a chapter's title when the document says `headings: 1` or
  deeper. Under `plain` there is no number, as in every look.
- **Known cost, recorded and not solved: a preface written as a `#` heading is numbered as
  a chapter.** The dialect has no way to say that a heading takes no number.
- The abstract and keywords page of `book` is flush left at the full text width. `novel`
  and `thesis` set it narrower, under a small centred name.
- Not wanted: an index, example boxes, left and right pages that differ, a cover image.

**What the look does**

| Part | Rule |
| --- | --- |
| Title page | From `title`, `author`, `affiliation` and `date`. With none of the four there is none. |
| Abstract, keywords | One page together, after the title page, in the author's order. |
| Text before the first `#` | Pages of its own, with nothing at the top. |
| `#` | A new page and a chapter opening. In two columns the opening spans both. |
| Top of a page | The chapter's title, except on the page the chapter opens. |
| Foot of a page | The page number, on every page but the title page. The title page is page 1, so a printed number is the PDF reader's. |
| Reference list | A new page, with *References* at the top of its later pages. |
| Page | A4, 3.5cm margins, 11pt, captions at 9.5pt, the bundled fonts, one column unless `columns: 2`. |

**The values.** They are the ones on the pages the author chose from, so a builder copies
them and does not pick others. Where a value is not listed, it is the article's.

| Shared, in `chapters.typ` | |
| --- | --- |
| Text | 11pt, leading 0.7em, paragraph spacing 1.15em, which is 12.65pt |
| `##`, `###`, deeper | 14pt, 12pt, 11pt, bold, never hyphenated, 1.7em above and 0.9em below, 0.6em after a number |
| Code | Libertinus Mono at `1.08em`, which multiplies Typst's own 0.8em: 9.5pt in the text, and larger in a chapter's title |
| Figures | 1.6em above and below, 1.2em between the members of a group |
| Thematic break | the article's line, 1.4em above and below |
| Page number | centred, 10pt |
| Abstract and keywords | Both in the text's own 11pt, where the article sets them at 9pt, and 0.6em apart. *Keywords:* is in bold italics, the terms after it upright and joined by commas |

| Drawn by `book` | |
| --- | --- |
| Title page | Flush left. The first fifth of the text's height is empty. Then a 3pt line across the page; the title in 36pt bold, leading 0.4em, 0.9cm under the line and 1cm above what follows; the authors in 15pt. At the foot, a 0.5pt line across the page, then the affiliations, one to a line, and the date, each in 11pt, upright where the article's affiliations are italic, and 0.5cm below what is above it. The line above the title is there only with a title, and the one at the foot only with an affiliation or a date. The affiliation markers follow the article's rule. |
| Chapter opening | Flush left at the top of the page. *Chapter 1* in 13pt bold, `luma(35%)`; 0.45cm; the title in 26pt bold, leading 0.4em; 0.5cm *(0.66cm under a chapter's title; corrected below the table)*; a 1pt line across the page; 0.7cm. |
| Line at the top | The title at the left in 9.5pt, and under it, at 0.45em of the text's 11pt, a 0.4pt line across the page. |
| Abstract | Its name is the chapter opening with no label. With keywords above it, 1cm more than the 0.6em stands between them. |

> **CORRECTED 2026-12-31, by Phase 25.** The row *Title page* is kept as it was written. The
> date no longer stands at the foot: it is 0.7cm under the authors, and the line at the foot is
> there only with an affiliation.

> **CORRECTED 2026-12-27, after the build.** The row *Chapter opening* puts 0.5cm between
> the title and the line. Under a chapter's title the page has 0.66cm, and 0.5cm holds
> under *Abstract* and *References*. The page is right. A chapter's opening is drawn inside
> the heading, so the block spacing that `show heading` sets reaches the rule under the
> title too.
>
> *(Note, 2026-12-27.)* The 0.7cm at the end of the same row is not the distance on the page
> either, because the space after an opening is added to it. Measured from the line to the
> top of the capitals below: under a chapter's title 1.05cm at one column and 1.09cm at two;
> under *References* 1.15cm and 1.09cm; under *Abstract*, whose page always has one column,
> 1.15cm. The page is right, and `book.typ` does not change.

No title page, opening or heading is hyphenated, and no title page or opening is
justified. In two columns the opening is a float over both, with 1em of clearance.

- **Scope: the shared file, and how it reaches the compiler.**

  **`core/assets/chapters.typ` holds everything the three looks share**: the page setup,
  the chapter rule, the line at the top, the front matter, the reference list, and every
  rule about figures, code, headings, equations and citations. It is not a look. A look on
  it is a file that draws four things and hands them over in one dictionary:
  `front-page(title, authors, affiliations, date)`, `opening(label, title)`,
  `running(label, title)`, and `front: (width: …, name: …)`, the abstract's width and a
  function of no arguments that draws what is set over it. `label` is *Chapter 1*, or
  `none` where there is no number, and the reference list opens with `none`. These names
  are fixed here, because Phase 20 adds two looks and changes nothing in this file. *(Note,
  2026-12-27: Phase 20 adds one definition to it, `small-name`, the small centred* Abstract
  *that both its looks draw. The names above stay.)* A look's
  `template` is `#let template(..args) = chaptered((…), ..args)`, and it exports the other
  five names by importing them from `chapters.typ`. So a later fix is made once.

  **It reaches the compiler as `math.typ` does.** `core/src/lib.rs:TypstWorld` gains a
  `chapters` source beside `prelude`, bound for every document from `include_str!`, and
  `core/src/lib.rs:TypstWorld::lookup` answers its id. It is not a variant of
  `core/src/frontmatter.rs:Template`, so no `template` key can select it. The emitter never
  names it: only the look files import it. It lies inside the `core` crate, so
  `cargo package` carries it with no manifest change.

  **`Template` gains `Book`**: the name `book`, the file `book.typ`, one column. The error
  for an unknown name lists it with no further edit.

  **No Typst `heading` comes from the look.** The title, *Chapter 1*, the line at the top,
  *Abstract* and *References* are styled text. `core/src/lib.rs:anchors_from` answers an
  empty list when the counts differ, with no error, and a caller that follows the caret
  through it stops. What the line at the top reads is a `metadata` mark each opening
  leaves, not a heading.

  **The chapter rule** is `show heading.where(level: 1)`: a weak page break, the three
  counter resets `figures: sectioned` needs, then the opening. The resets sit
  inside it and not in a rule of their own, so that no reordering of two rules can drop
  them. The look draws every heading's number itself, because Typst leaves a gap
  after a number even where the numbering answers nothing, and a heading below the
  numbered depth would stand off the margin.

  **A `#` inside a quote, a list or a footnote breaks no page.** Typst forbids a page
  break inside a container, and the rule above alone makes such a document fail with
  *"pagebreaks are not allowed inside of containers"*, where the article compiles it. So
  a second rule, scoped to `quote`, `list`, `enum`, `terms` and `footnote.entry`, sets it
  where it was written, at the size of a `##`. It is still a level-1 heading: it takes a
  number, restarts the sectioned counters and keeps its anchor, as it does under the
  article. **Known cost: the chapter after it is numbered one higher.** It gets no line at
  the top. In a footnote it still costs the document all its anchors, which is what every
  look does today and this phase does not change.

  **The front matter is taken out of the document, not floated.** The article lifts its
  abstract with a float. In the prototype a float cost text: a float cannot run on to a
  second page, and in two columns a long abstract ran off the paper. So `abstract` and
  `keywords` return a `metadata` value, and `chaptered` picks both out of the document's
  children and sets them on one page of one column. A long abstract runs on.

  **A title set a second time drops its footnotes and citations**, by a function that
  walks the title. Otherwise a note would print twice, and a source cited in a title
  would take its number early.

  **The diagram rule and the task list** are carried in `chapters.typ` with this look's own
  literals, 9.5pt and 3.5cm.

- **Scope: the tables and the tests.**

  - `core/src/lib.rs`'s `LOOKS` gains `book` at one and at two columns, `9.5, 3.5`.
    `diagrams_are_sized_by_the_looks_rule_in_all_four_configurations` is renamed, since
    there are six. Its expected floats hold for `book` as they stand: #2, #3, #4 and #6 at
    two columns.
    **`the_narrow_families_take_the_column_and_er_the_tolerance` does not hold as it
    stands.** It asserts that nothing floats anywhere. `book`'s column at two is 190.5pt
    against `press-release`'s 204.1pt, the ER diagram's labels would fall under 8pt in it,
    and it floats. The literal outcome gains that case and its doc comment says so.
  - `core/tests/golden_test.rs`: `BUNDLED_TEMPLATES` gains `book.typ` **read together with
    `chapters.typ`**, by `concat!`, because the needles look for rules that live in the
    shared file. `DIAGRAM_LOOKS` gains the two `book` rows. These tests gain
    `book`, by name:
    - **Five that count anchors**, each at one and at two columns:
      `a_bibliography_withdraws_no_heading_anchor`, which loops over two looks today, and
      `an_abstract_withdraws_no_heading_anchor`, `keywords_withdraw_no_heading_anchor`,
      `sectioned_numbering_withdraws_no_heading_anchor` and
      `numbered_headings_withdraw_no_heading_anchor`, which compile the article alone and
      become loops over `book` as well.
    - **Five that compile a fixture under two looks named by hand**:
      `the_task_list_fixture_compiles_to_a_pdf_in_both_looks`, renamed to say every look,
      `each_citation_fixture_compiles_to_a_pdf`,
      `the_sectioned_figures_fixture_compiles_to_a_pdf`,
      `the_numbered_headings_fixture_compiles_to_a_pdf` and
      `one_affiliation_carries_its_markers_or_leaves_them_out`.
    - **Five that name the looks or their defaults**, which would pass without it:
      `a_template_name_outside_the_set_is_an_error_that_lists_the_names`, here;
      `a_template_name_outside_the_set_exits_non_zero_and_lists_the_names`, in
      `cli/tests/cli_test.rs`; and in `core/src/frontmatter.rs` `both_look_names_parse`,
      renamed, `the_look_gives_the_column_count_the_document_left_out` and
      `a_look_outside_the_set_lists_the_names_it_accepts`.

    **The needle test is weaker for a look on `chapters.typ`**: it finds
    `#let checklist(` in the shared file whether or not `book.typ` passes it on. A new
    test therefore compiles one document that uses all six exports, under every look.
  - `core/src/page_tests.rs`, new: a `#[cfg(test)]` module that compiles a document and
    reads the lines of each page off the frames, with their positions and type sizes. It sits
    in `src` because the public API returns only bytes. The gate below is written against it.
  - `samples/book/`, new: a master, three chapters, two SVG figures and a `.bib` file, in
    neutral prose with invented sources. It carries a figure, a table, a listing, a
    numbered equation, a footnote, citations and an abstract.

  **Untouched:** `template.typ`, `press-release.typ`, every golden, and every line of code
  in `core/src/emit.rs`, where only comments change.

- **Predictions**, each measured in the prototype on 2026-12-27.

  1. No golden file moves: the emitter is not touched. In the
     prototype the whole suite passed with none edited.
  2. The article and the press release come out byte for byte the same, and one refusal
     changes, the one that lists the look names. Measured the way gate (7) says, over its 84
     files and 160 runs: 135 PDFs, all identical, and 25 refusals, of which that one changed.
     The drafting session had measured 132 of those runs, 119 PDFs among them, with the same
     result.
  3. Under `book` with a title page, `# One`, `## Sub`, `# Two`, `# Three` give anchors on
     pages 2, 2, 3 and 4, and 1, 1, 2 and 3 without one: the page *after* the break,
     because Typst moves a heading's start past the break its own rule makes.
  4. One file and a master with sections give the same PDF, byte for byte.

- **Exit gate:** eight cases. The first six run over `book` at one and at two columns.

  (1) **Anchors.** Prediction 3 holds under `headings: plain` and `2`.
  `a_bibliography_withdraws_no_heading_anchor` and its siblings for the abstract, the
  keywords, sectioned figures and numbered headings pass with `book` among their looks.

  (2) **Head and foot.** In a document with a title page, text before the first `#`, two
  chapters and a reference list, each longer than two pages, under `headings: 1`:
  - every page but the first ends with its own page number, and no line of the first page
    is `1`;
  - **a page a chapter or the reference list opens has nothing in the top margin**, no
    title of its own and none of the chapter before, and a chapter's first line is
    *Chapter 1* or *Chapter 2*;
  - every other page of a chapter has its title in the line at its top;
  - the pages before the first chapter carry nothing in the top margin;
  - the later pages of the reference list say *References*, not the last chapter's title.

  The first chapter's title ends with a citation and then a footnote, and the line at the
  top carries neither. The note stands at the *end* because of OQ-17. Under `plain`, no
  line of the same document begins with *Chapter*.

  (3) **Front matter.** The abstract and keywords, in either order, either alone, or
  neither, with and without a title page: they share one page, **the one the author wrote
  first stands higher**, and what follows starts the next. **That page has the same lines
  at the same places at one column and at two**, which is what shows it is set in one. An
  abstract longer than a page loses nothing: its last words are on its last page, above
  the page number, and the chapter opens on the next.

  **Both are still there in a master with a section and a bibliography.** `chaptered`
  finds the two only among the document's own children, so an emitter that one day wrapped
  the text for some documents would lose them with no error. Today it wraps none.

  (4) **Sectioned figures.** Under `plain` and `1`, a chapter with a captioned table,
  listing and diagram, **a `##`, and the same three again**, then a second chapter with
  the three: they read 1.1, 1.2 and 2.1, once each, for all three kinds. The `##` is what
  a reset at the wrong level would show at.

  (5) **A `#` where no page can break.** In a quote, a list, a numbered list and a list in
  a quote, under `headings: 1`: the document compiles, all three anchors are there on
  pages 1, 1 and 2, the inner heading's own words are set at 14pt behind its number 2, and
  the next chapter is *Chapter 3*. With enough text after it to fill another page, that
  page has the enclosing chapter's title at its top and not the inner heading's. In a
  footnote and in a task item it compiles.

  (6) **One document, two ways.** A book in one file and the same book as a master with
  two sections give identical bytes. This guards the joining of the files and not the
  look: both sides reach the look as one source, so no fault in a look can fail it.

  (7) **The old looks do not move.** No golden is edited, and `git diff` names neither
  `template.typ` nor `press-release.typ`. Then the build before this phase and the build
  after it each run over **one copy of the text as it stood before**:
  - **The files** are every `.md` under `tests/fixtures/` and `samples/`, subfolders
    included: 84. Each runs as written, and the 76 with no `template` key run again with
    `template: press-release` added at the top of the frontmatter, or in a block of its own
    where the file has none: 160 runs.
  - **The helper** is a small program over the library's public functions, built in both
    trees and committed in neither. The command line will not do: some fixtures get their
    images from test code. It reads what `section_paths`, `image_paths` and
    `bibliography_path` name, beside the document first, then by file name anywhere under
    `tests/` and then `samples/`, taking the first in path order. For an image found nowhere it
    supplies one fixed small SVG, which today is `fig#2.png` of `images.md` alone. For
    anything else it records the error.
  - **The comparison.** A PDF compares by its bytes and a refusal by its message. All 160
    agree but one: `tests/fixtures/unknown_template.md`, whose message now lists `book`.
  - **Which build is which.** The two use **separate target directories**. Before the
    comparison, the old one must refuse `template: book` **and the new one must accept
    it**. In the prototype a shared directory linked both to one library, and the
    comparison passed by comparing it with itself.

  (8) **By eye, once**: `samples/book/book.md`, and the same with `columns: 2` and with
  `headings: plain`. Every page is looked at for three things: the title page, an opening
  and the line at the top are as the table of values says; nothing overlaps, is cut or
  stands outside the margins; and at two columns the title page is one column and an
  opening spans both.

- **Close-out.**

  `README.md`, "Styling". Three look files ship, and `chapters.typ` beside them. **The
  contract for a new look is corrected and split in two.** It leaves out `checklist`,
  which every look has had to export since Phase 15. It becomes: *a look exports
  `template`, `divider`, `abstract`, `keywords`, `diagram` and `checklist`, and its
  `template` takes the nine arguments; a look for a document in chapters imports all but
  `template` from `chapters.typ`, and draws a title page, a chapter opening and a running
  line.* The `template` table gains a `book` row, the frontmatter example and the sample
  error list the third name, and the tour of the samples at the top gains `samples/book/`.

  `rules/pipeline.md`: `core/assets/book.typ` and `core/assets/chapters.typ` join
  `sources`; "The templates" says three, describes the shared file and the dictionary, and
  loses its "both looks"; the world section counts one more source. `max_lines` moves to
  the measured count: the file is at its cap today.

  **Every sentence that counts or lists the looks** is found by one sweep and read:
  `grep -rn -i "both\|two looks\|two ship\|\(either\|neither\|second\|third\|other\) look\|press-release" README.md rules/pipeline.md samples core/src core/tests cli/src cli/tests`.
  One that is no longer true is corrected, and one about the two old looks alone stays.
  Among them are the README's caption sizes by look and *"Two ship"*, the `template` and
  `columns` sentences of the rules, and `article.md`, `press-release.md`, `abstract.md`,
  `diagrams.md` and `showcase/` under `samples/`. Case (7) reads the old text, so these
  edits do not disturb it. The comments inside the two old look files wait for Phase 21,
  which edits those files anyway.

  **Letur: none in this repository, and a debt named there.** It gains the look by taking
  the version. Its own list of look names is its to extend.

  **Commit plan: three commits, one push.** `feat(mpdf-001)`: `chapters.typ`, `book.typ`,
  `frontmatter.rs`, `lib.rs`, the tests. `docs(mpdf-001)`: the sample, the README.
  `spec(mpdf-001)`: the `shipped` date, the rules, the indices.


### Phase 20 — novel and thesis

*Produces the observable: yes — `template: novel` and `template: thesis` typeset the same
document as Phase 19's in two more designs.*

**Drafted 2026-12-27.** The author's other two choices. §6.1 answers as it did for Phase
19. It is a phase of its own because it proves the shared file: two looks are added, and
**`chapters.typ` gains one definition and changes in nothing else**. The definition is the
small centred *Abstract* name that both draw, so that it is written once. *(Changed
2026-12-27, by the author: the draft had nothing in `chapters.typ` change.)*

**What the two looks do** is Phase 19's table, *What the look does*, unchanged: only the
drawing differs. What `book` draws is in Phase 19 and is not repeated here.

**The values.** They are the ones on the pages the author chose, so a builder copies them
and does not pick others. What is not listed is the shared file's. A distance runs from the
baseline or the line above to the top of the capitals below. Type is black, upright and
regular where nothing else is said.

| | `novel` | `thesis` |
| --- | --- | --- |
| Title page | Centred and light. The first 27% of the text's height is empty. The title in 30pt, leading 0.45em; 1.4cm; a line 3cm long, 0.6pt, `luma(40%)`; 1.2cm; the authors in 15pt; 0.7cm; the affiliations in 11pt italic, one to a line. The date in 12pt at the foot of the text. | Centred, everything together, the free height split 1 above to 1.6 below. A 0.8pt line across the page; 0.9cm; the title in 27pt bold, leading 0.45em; 0.9cm; a second such line; 1.3cm; the authors in 14pt; 0.6cm; the affiliations in 11pt italic, one to a line; 1.1cm; the date in 12pt. |
| Chapter opening | Centred, 2.6cm under the top of the text. *Chapter 1* in 13pt small capitals, tracking 0.08em; 0.75cm; the title in 25pt, leading 0.45em; 1.1cm **and the space after an opening**. | Flush right, 1.6cm under the top of the text. *Chapter 1* in 17pt italic; 0.6cm; the title in 27pt bold, leading 0.4em; **0.66cm under a chapter's title, 0.6cm under *References***; a 0.5pt line across the page; 1cm **and the space after an opening**. |
| Line at the top | The title alone, centred, 10pt italic. No number and no rule. | In 10pt, *Chapter 1* at the left and the title in italics at the right; under them, at 0.45em of the text's 11pt, a 0.4pt line across the page. Where there is no number the title stands alone at the right. |
| Abstract and keywords | 85% of the text's width, centred on the page, the words set as the shared file sets them. The name is `small-name`. | as `novel` |

> **CORRECTED 2026-12-31, by Phase 25.** `novel`'s *Title page* is kept as it was written, and so
> are the three rows `D` 742.68 in case (2) below. The date no longer stands at the foot of the
> text: it is 1.1cm under the affiliations, as in `thesis`, and brings that distance itself.

On a title page the lines around or under the title are there only with a title. Each of the
authors, the affiliations and `thesis`'s date brings the distance above it, so an absent
part takes its own away, and without a title the first part there loses its distance too and
begins where the empty space ends. The affiliation markers follow the article's rule.

**Known cost: a long title in the line at the top of `thesis`.** Beside *Chapter 1* there is
room for about 85 characters. A longer title goes on to a second line, which begins at the
left margin. The pages the author chose have no such title, and it is left as it is drawn.

**`small-name`** is the one definition `core/assets/chapters.typ` gains, a function of no
arguments that a look hands over as `front`'s `name`: 1.5cm, which adds to the 0.6em under
keywords written first; *Abstract* in 14pt bold, centred; 1.2em of the text's 11pt, which
is 13.2pt. It is styled text and not a heading. Both looks import it beside the other names.

**Two distances come from the shared file, and a builder should expect them on the page.**
An opening is drawn inside its heading, where `show heading: set block(above: 1.7em, below:
0.9em)` holds, and between two blocks the larger distance counts.

- *Over the line of `thesis`*: the look writes 0.6cm, and 1.7em of 11pt, 18.7pt or 0.66cm,
  wins. *References* is drawn outside a heading, so its 0.6cm stands. It is `book`'s 0.5cm
  over again.
- *The space after an opening* is added to what the look writes last: 9.9pt under a chapter
  and 12.65pt under *References* at one column, and at two columns the float's clearance,
  11pt, under both. So the text begins 1.45cm under a `novel` title and not 1.1cm.

- **Scope: the looks.** `core/assets/novel.typ` and `core/assets/thesis.typ`, each a title
  page, a chapter opening, a running line, its abstract's `front`, and one line of
  `template`. `small-name` in `core/assets/chapters.typ`. `core/src/frontmatter.rs:Template`
  gains `Novel` and `Thesis`: the names `novel` and `thesis`, the files `novel.typ` and
  `thesis.typ`, one column. `core/src/lib.rs:template_source` gains both files. The error for
  an unknown name lists them with no further edit.

- **Scope: the tests.**

  - `LOOKS`, `DIAGRAM_LOOKS` and `BUNDLED_TEMPLATES` gain their rows: `9.5, 3.5` at one and
    two columns, the same as `book`, since page and caption size are the shared file's.
    `BUNDLED_TEMPLATES` reads each new look together with `chapters.typ`, as it does `book`.
  - **All fifteen tests Phase 19 named gain both looks.** Eight of them take `book` from
    the helper `in_book` *(since this phase `core/tests/golden_test.rs:in_chapter_looks`)*: the five that count anchors, and the citation, the
    sectioned-figures and the numbered-headings fixtures. The helper is renamed and gives
    the three chapter looks at one and two columns, and the eight loop over what it gives.
    They are worth it here: an opening, a running line or a name drawn as a `heading` would
    be the look file's own fault, and it costs the document its anchors. The task list and
    the one-affiliation tests gain two rows each. The five that name the looks gain two
    names each, `every_look_name_parses` and `the_look_gives_the_column_count_the_document_left_out`
    among them, and one of the five is in `cli/tests/cli_test.rs`.
  - `core/src/page_tests.rs:CHAPTER_LOOKS` grows from two rows to six. Three tests there
    change with it, as gate (1) says: `the_head_and_the_foot_of_every_page`,
    `a_chapter_heading_inside_a_container_breaks_no_page` and
    `the_front_matter_takes_one_page`. One is new, gate (2).

  **Untouched:** `book.typ`, `emit.rs`, the two old looks, every golden, and everything in
  `chapters.typ` but that one definition.

- **Predictions**, each measured on 2026-12-27 in the prototype, set on `aed3d15`,
  the commit this phase starts from.

  1. Phase 19's four hold for all three looks, prediction 3's page numbers among them.
  2. `samples/book/` runs to 14 pages in both looks at one column, as in `book`, and to 12
     at two. A document need not fill the same pages in all three: under `headings: plain`
     it is 13 in `book` and 14 in the other two.
  3. The before-and-after comparison gives 136 PDFs and 31 refusals, and one of the 167
     lines differs.

- **Exit gate:** five cases.

  (1) **Phase 19's cases (1) to (6) pass over the six rows**, with three tests corrected.

  *The line at the top.* The tests compare it whole, the runs on one baseline joined with no
  space. Under `headings: 1` it reads `One` in `book` and `novel`, and `Chapter 1One` in
  `thesis`; the second chapter's reads `Two`, or `Chapter 2Two`. Under *References* it is
  `References` in all three. Phase 19's case (2) and its case (5) both ask it, each in a test
  of its own. In case (5) it also shows that the number is the enclosing chapter's 1 and not
  the inner heading's 2.

  *The front matter's page.* `the_front_matter_takes_one_page` compares its first two rows
  alone, so with six it would still pass on a `thesis` whose abstract is set in a column.
  Each look's page is compared with its own at two columns, `novel`'s with `thesis`'s, which
  must be equal, and `novel`'s with `book`'s, which must not wherever there is front matter.

  (2) **The drawing**, read off the frames. Without this case a `novel.typ` that is a copy
  of `book.typ` passes nearly everything a machine reads. Three documents, each at one column
  and at two, all with `headings: 1`, an abstract that says `Summary.`, one chapter that
  opens with a paragraph `Body.` and runs on to a second page, and one cited source:

  - *short*: `title: T`, `author: A`, `affiliation: B`, `date: D`, and the chapter `# One`;
  - *long*: `title: A Rather Long Title about Measuring Rain in the Valley`,
    `author: A^1; E^2`, `affiliation: B; C`, `date: D`, and the chapter `# A Rather Long
    Chapter Title about Measuring Rain in the Valley over Many Wet Years`;
  - *untitled*: the short one without its `title`, for its title page alone.

  Each of these is on its page to 0.1pt. For type that is the baseline, in pt from the top of
  the page, and then the left and right edge; for a rule its height and its two ends. *Full*
  is 99.21 to 496.06 and *centred* the same distance from both. **The type's size, weight,
  slope and colour and a rule's thickness and colour are asserted too**, as the values give
  them.

  | Page | What, in the short one | `novel` | `thesis` |
  | --- | --- | --- | --- |
  | 1 | rule over the title | none | 278.36, full |
  | 1 | `T` | 292.69, centred | 321.29, centred |
  | 1 | rule under the title | 332.37, centred, 85.04 long | 346.80, full |
  | 1 | `A` | 376.26, centred | 392.86, centred |
  | 1 | `B` | 403.20, centred | 416.96, centred |
  | 1 | `D` | 742.68, centred | 456.04, centred |
  | 2 | `Abstract` | 150.76, centred | 150.76, centred |
  | 2 | `Summary.` | 171.20, from 128.98 | 171.20, from 128.98 |
  | 3 | `Chapter 1` | 181.47, 264.19 to 331.09 | 155.53, 430.29 to 496.06 |
  | 3 | `One` | 219.18, centred | 189.95, to 496.06 |
  | 3 | rule under the title | none | 208.65, full |
  | 3 | `Body.` | 267.50; 268.60 at two columns | 254.14; 255.24 at two columns |
  | 4 | the line at the top | `One` 69.45, centred | `Chapter 1` 64.50, from 99.21; `One` 64.50, to 496.06 |
  | 4 | rule at the top | none | 69.45, full |
  | last | `References` | 189.36, centred | 161.98, to 496.06 |
  | last | rule under it | none | 178.99, full |

  | Page | What, in the long one | `novel` | `thesis` |
  | --- | --- | --- | --- |
  | 1 | rule over the title | none | 261.30, full |
  | 1 | the title's two lines | 292.69 and 325.93, centred | 304.23 and 333.79, centred |
  | 1 | rule under the title | 365.61, centred | 359.30, full |
  | 1 | the authors | 409.50, centred | 405.36, centred |
  | 1 | the two affiliations | 436.44 and 451.23, centred | 429.47 and 444.26, centred |
  | 1 | `D` | 742.68, centred | 483.34, centred |
  | 3 | the title's three lines | 219.18, 246.88 and 274.58, centred | 189.95, 218.17 and 246.38, to 496.06 |
  | 3 | rule under the title | none | 265.08, full |
  | 3 | `Body.` | 322.90; 324.00 at two columns | 310.57; 311.67 at two columns |

  | Page | What, in the untitled one | `novel` | `thesis` |
  | --- | --- | --- | --- |
  | 1 | any rule | none | none |
  | 1 | `A` | 282.82, centred | 328.07, centred |
  | 1 | `B` | 309.76, centred | 352.17, centred |
  | 1 | `D` | 742.68, centred | 391.25, centred |

  *None* means that no rule is drawn there. The two edges of `Chapter 1` in `novel` are what
  tells small capitals and their tracking from plain letters, and the long document is what
  tells the leading of a title. The untitled one tells a distance that goes when the title
  does from one that stays.

  (3) The two diagram tests pass over ten configurations. The ER diagram floats in the
  three chapter looks at two columns, and nowhere else.

  (4) **The old looks do not move.** Phase 19's case (7), the build at `aed3d15`
  against the build after this phase, over the text as it stands there: 88 files, the 79 with no `template` key run a second time under `press-release`, 167 runs.
  All agree but `tests/fixtures/unknown_template.md`, whose message now lists `novel` and
  `thesis`. `samples/book/book.md` is one of the 88 and is the proof for `book`. The old
  build must refuse `template: novel` and `template: thesis`, and the new one must accept
  both. `git diff` names none of the files listed as untouched, and in `chapters.typ` it
  shows one added definition and its comment, and no line removed.

  (5) **By eye, once**: `samples/book/book.md` under `novel` and under `thesis`, each as
  written, with `columns: 2` and with `headings: plain`, six PDFs. Every page is looked at
  for Phase 19's three things: the title page, an opening and the line at the top are as the
  values say; nothing overlaps, is cut or stands outside the margins; and at two columns the
  title page is one column and an opening spans both.

- **Close-out.**

  `README.md`: the `template` table gains two rows, and one sentence says which look suits
  what. The paragraph under it about *Chapter 1*, the abstract and the reference list is
  true of all three looks and says so.

  `rules/pipeline.md`: both files join `sources`; "The templates" says five and describes
  what each of the two draws, and `small-name` with the shared file. `max_lines` moves to
  the measured count: the file is at its cap today.

  **Every sentence that counts or lists the looks** is found by one sweep and read:
  `grep -rn -i "book\|third\|three \(ship\|such\|looks\)\|six configurations" README.md rules/pipeline.md samples core/src core/tests cli/src cli/tests`.
  One that is no longer true is corrected, and one about `book` alone stays. Among them are,
  in the README, *"the third look"* in the tour of the samples, the caption sizes by look,
  what `book` does with the abstract and with the keywords, the frontmatter example, the
  sample error and *"Three ship"*; in the rules, the ER diagram that floats *"in `book`"*,
  the `template` key and the sentences on what `book` does with a caption, a reference list
  and an affiliation; under `samples/`, `article.md`, `press-release.md`, `abstract.md` and
  `showcase/`, its `README.md` included; and in the tests *"six configurations"*. Case (4)
  reads the old text, so these edits do not disturb it.

  **Letur:** as Phase 19. **Commit plan: two commits, one push**: `feat(mpdf-001)` with the
  README and the samples, then `spec(mpdf-001)`.


### Phase 21 — how paragraphs are set apart

*Produces the observable: yes — `paragraphs: indented` sets the first line of a paragraph
in and closes the gap above it, in every look.*

**Drafted 2026-12-27**, at the author's request, for all five looks. Rewritten the same day
against the built Phases 19 and 20, before its review.

- **Step 0.** Yes: a new key and its default. **Step 1.** It contradicts nothing. The
  default is what every look does today. **Step 2.** The frontmatter schema, which this
  spec owns. So a phase.

**Decided.** `paragraphs` takes `spaced`, the default in every look, or `indented`. The
author decided on 2026-12-27 that the three names are final: each says what the reader
sees, and none of them names a Typst parameter. Under `indented`, the first paragraph after a
heading is not set in, as in printed books.

- **Scope: the key.** `core/src/frontmatter.rs` gains `Paragraphs`, on `Equations`' shape,
  and `core/src/emit.rs:header` a tenth argument, `paragraphs: "spaced"`, after `citations`.

  **It is an argument and not a line of its own**, so it moves every golden file, by
  exactly that text at the end of the `#show` line. The alternative, naming it only when
  the author asked, moves none. It is refused because every argument is named on every
  call for a reason `header` records: a look that lacks one fails on every document, not
  on the first one that asks.

- **Scope: the looks.** Three rules in each of `template.typ`, `press-release.typ` and
  `chapters.typ`, all conditional on `indented`, so that under `spaced` nothing is set at
  all. `book.typ`, `novel.typ` and `thesis.typ` do not change: their `template` passes every
  argument on. The condition stands behind the rule, `show par: set par(…) if paragraphs ==
  "indented"`, because a rule inside an `if` block ends with the block.

  | | article | press release | `chapters.typ` |
  | --- | --- | --- | --- |
  | (a) `show par: set par(first-line-indent: 1.5em, spacing: …)` | 0.65em | 0.8em | 0.7em |
  | (b) `show raw.where(block: true): set par(spacing: …)` | 12pt | 12.1pt | 12.65pt |
  | (c) in `show footnote.entry`, rule (a) with `spacing` alone | 0.5em | 0.5em | 0.5em |
  | (c) in the same, rule (b) | 10.8pt | 10.45pt | 10.75pt |

  **(a) is a `show` rule and not a `set`, and that is the whole of the design.** Its spacing
  is the look's own leading, so the lines of a page run on evenly. Typst also takes the gap
  around a list, a block of code, a table and an equation, between the items of a loose list,
  and between two references, from the paragraph setting around them. A plain
  `set par(spacing: …)` closes all of those, which is not what the author asked for. The
  prototype tried it first, with the gaps given back one by one, and still moved the
  reference list and the code. A `show par: set` reaches the paragraph alone.
  A quote has a gap of its own, which neither form moves.

  **(b) is there because code sets smaller.** A block's gap is measured in its own type
  size, so between code and a paragraph the larger of two gaps counts, and until now that
  was the paragraph's. With the paragraph's closed, 1.2pt would be missing under the
  article. The value is the *outer* paragraph setting and not `set block`, because a
  block's own spacing would beat a heading's where code follows one directly.

  **(c) is there because a note is set in its own size and its own leading**, which Typst
  makes 0.85em and 0.5em. Without it a second paragraph in a note stands 1.27pt to 2.8pt too
  low, and code in a note is moved 1.2pt to 1.9pt off its neighbours, because (b) is in
  points. *The prototype has no such rule.* Both stand inside one
  `show footnote.entry: it => { …; it }`, so that they are the inner ones and win. In
  `chapters.typ` that is a rule of its own beside `show footnote.entry: within`, and not a
  part of `within`, which serves quotes and lists too.

  **Known cost: two blocks of code with nothing between them stand further apart**, by 1.2pt
  under the article, 1.65pt under the press release and 1.72pt in the chapter looks. In a
  note it is nothing in the first two and 1.46pt in the chapter looks. Today code's own
  smaller gap counts between them, and no rule on code can see that its neighbour is code too.

  **What is set in**: a paragraph that follows a paragraph. What follows a heading, a title
  block, a list, a quote, code, a table, an equation, an image, a figure or a rule begins at
  the margin, and so do the first words of a document and the words that go on after a
  display equation inside a paragraph. That is Typst's own rule, taken as it is. **It holds
  inside a quote, an abstract, a list item, a task and a note too**, each at its own size.

  **A diagram that floats is not between the two paragraphs around it.** A wide captioned
  diagram in two columns leaves the text for the top or the foot of the page, so the
  paragraph after it stands under the one before it, and is set in. Where the same diagram
  stays in the column, the paragraph after it begins at the margin.

- **Predictions.** The second and the third were measured on 2026-12-27 on a copy of
  `16e4816`, the code this phase starts from, with the three rules above. The first was
  measured in the prototype and counted again in the files; the suite was not run on the copy.

  1. **Every golden file moves, by one argument on one line**: all 36. Two tests that quote
     the end of the `#show` line move with them: `absent_frontmatter_gets_every_default` and
     `author_date_fixture_matches_its_golden_file`.
  2. A document that does not write the key compiles to the same bytes in every look.
  3. Under `indented` only three things change: the indent, the space between two
     paragraphs, and the known cost above.

- **Exit gate:** seven cases. Cases (2) to (4) are `core/src/page_tests.rs` over all five
  looks at one and two columns, each document compiled under both values. Positions agree
  to 0.02pt.

  (1) **The goldens.** Every golden changes on its `#show` line alone, and removing
  `, paragraphs: "spaced"` from that line gives the old file back.

  (2) **One short document for each block, and every mark on its page compared.** The
  document is a paragraph that wraps, `Ptwo.`, the block, `Pafter.` and `Plast.`, with no
  heading and no title. It must fit in one column of one page, and the test fails where it
  does not, so **no pair is ever skipped**. The blocks:

  - a `##`, a `###`, a rule, a quote, a table, an equation, a block of code, an image, a
    diagram; a captioned table, listing, image and diagram, and a group;
  - a bullet list, a numbered list and a task list, each tight and loose;
  - a `##` and then code, code and then a `##`, code and then a list, and code twice;
  - a quote, a loose bullet item, a loose numbered item and a loose task, each holding two
    paragraphs, and each of the quote, the bullet item and the task again with code between
    the two;
  - a paragraph with a display equation in its middle.

  Under `spaced` every paragraph of the text stands at the margin. Under `indented` the page
  is the same page but for this: a paragraph that follows a paragraph starts 1.5em further
  in, and it and everything below it stand higher by the gap that closed, which leaves it
  exactly one line under the last, by the pitch of the wrapped paragraph. The page number of
  a chapter look stays where it is. `Pafter.` moves in only after the paragraph with the
  equation. Code twice stands apart by the known cost and no more.

  **The list marks, the task boxes, the images and the lines of a table are among the marks
  compared.** `core/src/page_tests.rs:collect_marks` cannot read them today: it passes over an
  image and panics on a shape that is not a level line. A new kind of mark is told apart from
  a rule, because `novel_and_thesis_are_drawn_to_the_values` counts every mark without words as
  one.

  (3) **Notes, abstracts and a floating diagram**, where the page moves in more than one place.
  - A note: a paragraph that wraps, `Ntwo.`, code, `Nthree.`, `Nfour.`, a loose list of two
    items, and `Nfive.` at the end. `Ntwo.` and `Nfour.` are set in by 1.5em of the note's
    type and stand one of the note's own lines under the one before. The code, the list and its two items keep
    their distances, and what follows the code or the list begins at the note's margin. The
    list is what a plain `set par` inside the note shows at.
  - An abstract of three paragraphs, the first of which wraps. The second and third are set
    in by 1.5em of the abstract's type and stand one of its lines apart. The first paragraph
    of the text begins at the margin.
  - The diagram of `tests/fixtures/diagrams_er.md` between two paragraphs. In the three
    chapter looks at two columns it floats and the paragraph after it is set in, one line
    under the one before; in the other seven that paragraph begins at the margin.

  (4) **What a look sets for itself does not move.** Four documents in which no paragraph
  follows a paragraph, so the two values must give **the same marks at the same places on
  every page**. All have a title, two authors with markers, two affiliations, a date and
  `headings: 1`, and all but the last cite a source. This is where the title page, the openings,
  the line at the top and the reference list are held, in `book` too.
  - An abstract of one paragraph, then keywords, then `# One` with **one paragraph longer
    than a page**, and `# Two`. In the chapter looks it has five pages or more, so a page has
    a line at its top.
  - Keywords, then the abstract, then a paragraph before `# One`.
  - `citations: author-date`, then `# One` with one paragraph that cites three sources.
  - The title block and one paragraph, and nothing else.

  (5) **The old documents do not move.** Phase 19's case (7), the build at `16e4816` against
  the build after this phase, over the text as it stands there: 88 files, the 79 with no
  `template` key run a second time under `press-release`, 167 runs, 136 PDFs and 31 refusals.
  **Six more runs**: `samples/book/book.md` with its `template` and `columns` replaced by each
  of `book`, `novel` and `thesis` at one and at two columns. All 173 agree. The old build must
  refuse `paragraphs: indented` with *unknown key*, and the new one must accept it. Here it is
  the only proof: both old look files and `chapters.typ` change. `git diff` names none of
  `book.typ`, `novel.typ` and `thesis.typ`.

  (6) **The key.** A value outside the two is an error that names the key, its line and both
  values. `every_bundled_template_meets_the_call_contract` gains `paragraphs == "indented"`
  and `first-line-indent`; the bare word `paragraphs` is in comments already and proves
  nothing.

  (7) **By eye, once**: `samples/book/book.md` with `paragraphs: indented` under each of the
  five looks, and `samples/showcase/showcase.md` with it, six PDFs, each beside the same
  document without the key. Every page is looked at for three things: a paragraph that
  follows one is set in with no gap above it; nothing else has closed up; and nothing
  overlaps, is cut or stands outside the margins.

- **Close-out.**

  `README.md`: the key joins the frontmatter example and gets a paragraph beside
  `equations`; the contract's list of arguments gains it, and so does the list of keys whose
  value is checked against a set; *"the four questions a look cannot answer"* become five and
  name it. `rules/pipeline.md`: the schema, the call's ten arguments, the pair of needles, the
  three rules and the blocks that keep their gap. `max_lines` moves to the measured count:
  the file is at its cap today. `samples/showcase/`, which says it carries every key, gains
  the key at its default.

  **Every sentence that counts the keys or the arguments, or speaks of two looks**, is found
  by one sweep and read:
  `grep -rn -i "\beleven\b\|\bnine\b\|seven keys\|ten reach\|third look\|both looks\|other bundled look\|same five names" README.md rules/pipeline.md samples core/src core/tests core/assets cli/src cli/tests`.
  Most of what it finds counts something else and stays. These change:

  - in `README.md`, *"all eleven frontmatter keys"*, *"takes eleven keys"*, *"outside the
    eleven"*, *"names all nine"* and *"takes the nine arguments"*;
  - in `samples/article.md` *eleven* four times, *"The seven keys this file leaves out"*,
    which become eight and are listed there, and the sentence on a name outside a set, which
    gains the key and still says *"a template name outside the two"*, false since Phase
    19; in `samples/showcase/`, the heading and the sentence of `showcase.md` and the table of its `README.md`;
  - in `rules/pipeline.md`, *"Eleven keys"*, *"Ten reach the look"*, and *nine* four times;
  - in `core/src/`, the two counts in the module comment of `frontmatter.rs` and *"accepts
    all nine"* over `header`; in `core/tests/golden_test.rs`, *"names all nine arguments"*,
    the history of the count under it, and a paragraph for the new pair of needles;
  - in `template.typ` and `press-release.typ`, the list of arguments at the top, the list of
    exports there, which leaves out `checklist` in both, *"the same nine"* and *"the same five
    names"*, which are six since Phase 15, and the comments Phase 19 left to this phase: *"a third look"*, *"both looks"* and *"the other bundled look"*.

  Case (5) reads the old text, so these edits do not disturb it. **Letur:** a debt named
  there: its copies of the samples and any list of keys it shows. **Commit plan: two
  commits, one push**: `feat(mpdf-001)` with the goldens, the README and the samples, then
  `spec(mpdf-001)`.


### Phase 22 — the contents page

*Produces the observable: yes — a document in chapters gets a page that lists its
chapters and sections with their page numbers, and the reference list with its own.*

**Drafted 2026-12-27**, at the author's request, for `book`, `novel` and `thesis`. Rewritten
2026-12-28 against the built Phases 19 to 21, before its review.

- **Step 0.** Yes: whether and how a document gets one. **Step 1.** `mpdf-005` §1.2 leaves
  a table of contents out. That is that spec's own boundary, not shipped work, and its
  reason stands: a contents page is not a reference. The sentence would now mislead a
  reader about the project, so it gets a dated note that points here. **Step 2.** A page a
  look sets, asked for in the frontmatter: this spec's subject twice over.

**Decided by the author**

- **The key**, on 2026-12-27, in OQ-16's resolution: `contents: 2`, the deepest level listed,
  `1` to `6`, or `none`, the default in every look. `article` and `press-release` refuse any
  depth.
- The reference list is on the page, though it is not a Typst heading and does not become one.
- A `#` inside a quote or a list is a chapter here too, as it is for the numbers.
- The page is the one in the samples of 2026-12-27: its values are below.

**Why a call of its own and not an argument (decision, recorded).** `header` names every
argument on every call, and Phase 21's key followed that and moved every golden. This one
crosses as **a function call the emitter writes only when asked**, and moves none. The
argument in Phase 21 does not apply to it: `contents` exists in three looks and not in five,
so naming it on every call would ask the other two about something they do not have. That is
also why it is not one phase with Phase 21: the two prove different things.

- **Scope: the key.** `core/src/frontmatter.rs` gains `Contents`, on `Headings`' shape, with
  `None` in place of `Plain`, and `Template` a function that says whether a look is for a
  document in chapters. **Under `article` and `press-release` any depth is an error**, at the
  key's own line: *"key 'contents' needs template book or novel or thesis, not 'article'"*. An
  accepted key that reaches no page would be a silent omission, which §2 refuses. The check
  waits until the block is read, as `columns` does, because `template` may stand below. A value
  outside the set is refused at once, as for every such key, under any look. `contents: none`
  is accepted everywhere and writes nothing.

- **Scope: what the emitter writes.** `core/src/emit.rs:header` writes `#contents(depth: 2)`,
  with the author's own number, on a line of its own **directly under the `#show`**, and puts
  `contents` **last in the import list**, after `checklist`. For `none` it writes neither.

- **Scope: the page**, in `core/assets/chapters.typ`. `book.typ`, `novel.typ` and
  `thesis.typ` gain the name in their import from it and nothing else.

  - **How it is reached.** `contents(depth: 2)` returns a `metadata` value, as `abstract` and
    `keywords` do, and `chaptered` takes it out of the document's own children the same way.
    It is set after the page of the abstract and the keywords and before everything else, in
    a `page` call of its own with one column, and may run on to a second page. It passes that
    call nothing but the columns: unlike the title page, it keeps the page number at its foot.
  - **Its name** is `begin(look.opening, none, "Contents")`, called **outside a heading, as the
    reference list calls it**. So *Contents* stands where *References* stands on its page, with
    the distances of *References* and not a chapter's: 0.5cm and not 0.66cm over the line in
    `book`, 0.6cm and not 0.66cm in `thesis`. Its mark puts *Contents* at the top of the
    page's later pages.
  - **The lines** are Typst's `outline` with `title: none` and `indent: auto`, because its own
    title is a real heading and would withdraw every anchor. A `show outline.entry` rule draws each.
  - **The reference list is listed last, as a chapter without a number.** `outline` cannot list
    it, so the page writes that line itself, from the mark the list's opening leaves, with that
    mark's page. **The mark says that it is the list**: `begin` gains a named argument, `listed:
    false`, which goes into the mark beside `opens` and `label`, and `show bibliography` alone
    passes `true`. The page reads that and never the words or the missing label, because a
    chapter called *References* in a document without numbers leaves the same two.
  - **Nothing at the top of the text before the first `#`.** The line at the top reads the last
    mark before the page, which would be the one *Contents* leaves. So **after** the `page` call
    stands a second mark, `metadata((opens: false))`, and `page-head` draws nothing where the
    last mark's `opens` is `false`. Inside the `page` call the mark would silence the page's own
    later pages. It is `false` and not `none`: a title that is only a footnote has
    `none` there today, and `book` and `thesis` draw their thin line over such a chapter's pages.
  - **Titles go through `bare`**, as in the line at the top: footnotes and citations are
    dropped and a link in a title is its words. Code, a formula, a struck word, an italic or a
    bold one and an image stand as they stand in the heading, an image at its own size.
    **Known cost: a cross-reference in a title keeps its own link**, on its own words, over the
    line's.

**The values.** They are the ones on the pages the author chose from. Distances in `em` are of
the text's 11pt.

| | A chapter, and *References* | A section, and every deeper level |
| --- | --- | --- |
| Type | bold | regular |
| Space above | 1.3em, 21.39pt from baseline to baseline | the leading, 0.7em, 14.94pt |
| Number | as in the heading, without *Chapter*; 0.5em after it | the same |
| Begins | at the margin | its number under the words of the level above; without a number, its words there |
| Indent where the level above has no number | none | 1.2em a level |
| Between the words and the page number | nothing, **and never less than 0.8em** | dots, 0.35em apart, 0.4em from the words and from the number |
| Page number | at the right margin | the same |

The numbers of one level are as wide as the widest, so with ten chapters or more every
chapter's words begin further in. That, the 1.2em and the 0.5em are Typst's own, by `indent: auto`.

- **A heading below the numbered depth has no number and no gap for one.** So the rule asks the
  heading's numbering for its answer first and hands `outline` no number where it is empty.
  `figures: sectioned` under `headings: plain` gives every heading a numbering that answers
  nothing, and that page is the page without the key `figures`, mark for mark.
- **A title longer than a line runs on under its own first word**, and its page number stands
  at the right of its last line. **The number never stands on a line alone and never touches the
  title**: the last word goes down with it. `sym.wj` before the dots and before the number
  does the first, and the 0.8em before a chapter's `h(1fr)` the second. *(One title escapes: a
  hard break inside a heading ends the heading today, in every look, and leaves its number a
  line too low here. That defect is older than this phase, which does not touch it.)* *The prototype has
  neither*: a chapter's title that just filled its line stood 0.12pt from its number.
- **Every line is a link over its whole width**, to the heading or to the list. *In the prototype
  the line of the reference list was one on its words and its number only.*

**What is listed**

- Every heading down to the depth, one in a quote, a list, a numbered list or a task included.
- **One in a footnote is listed too**, since Typst counts it and it has a number. It still costs
  the document every anchor, with the page or without it: that is OQ-17, and this phase does
  not change it.
- Not the title, the abstract, the keywords or the text before the first `#`.
- **A document with no heading that deep still gets the page**, because the author asked for it:
  its name, and *References* under it where there is a list. A document with `##` alone has
  its sections listed at their usual indent.

- **Predictions**, measured on 2026-12-28 on a copy of `a47aa04` with the rules above.

  1. No golden moves, and every document without the key compiles to the same bytes in all
     five looks.
  2. A contents page adds no anchor and moves each one by the pages it takes.
  3. The reference list's line stands as far under the last chapter's as one chapter's
     does under another's, 21.39pt.
  4. The contents page of `samples/book/book.md` in the three looks, in `book` at two columns
     and in `book` with `headings: plain` is the page of the samples, pixel for pixel.

- **Exit gate:** nine cases. (1) to (5) are `core/src/page_tests.rs`, over the three looks at one
  and two columns. A place agrees to 0.1pt, and in case (5) to 0.02pt.

  (1) **Every line, drawn to the values.** `# Ones [@k1][^n]`, `## Subs`, `### Deeps`, `# Twos`
  and a reference list, with `contents: 3`, under `headings` at `plain`, `1`, `2` and `3`,
  each with `figures` at `flat` and at `sectioned`. *Contents* and the first line stand here:

  | | `book` | `novel` | `thesis` |
  | --- | --- | --- | --- |
  | *Contents*, baseline | 115.98 | 189.36 | 161.98 |
  | the line under it | 130.16 | none | 178.99 |
  | *Ones*, baseline | 171.39 | 241.94 | 228.73 |

  Below it *Subs* and *Deeps* are 14.94 lower each, *Twos* and *References* 21.39 each, in every
  look. Across the page, the number and then the words begin at:

  | `headings` | *Ones*, *Twos* | *Subs* | *Deeps* |
  | --- | --- | --- | --- |
  | `plain` | 99.21 | 112.41 | 125.61 |
  | `1` | 99.21, 110.37 | 110.37 | 123.57 |
  | `2` | 99.21, 110.37 | 110.37, 128.52 | 128.52 |
  | `3` | 99.21, 110.37 | 110.37, 128.52 | 128.52, 154.20 |

  *References* begins at 99.21 with no number. Each page number ends at 496.06. The two chapters
  and *References* are bold and have no dots; the other two are neither, and their dots begin
  4.4pt after the words, end 4.4pt before the number and leave 3.85pt to 4pt between two. **Each line lies
  inside one link, from 99.21 to 496.06, that leads to the page the line prints**, and there are
  five links.

  (2) **What it lists**, by title and page. The document of (1) at `1`, `2` and `none`, the last
  with no such page. A chapter `# References` with a reference list, two lines, and without
  one, one line. No heading and a list; `##` alone at `1`, nothing, and at `2`, its line. A `#` in
  a quote, a list, a numbered list, a task and a footnote.

  (3) **Where it stands, and what it leaves alone.** With and without a title page, with and without an
  abstract: the page comes after them. Then text before the first `#`, of two pages or more, with
  **nothing in the top margin, no type and no rule**, and a chapter of two pages or more, which has its line there.
  There are as many anchors as headings, each one page further than under `none`, and every page
  after the contents holds the same marks at the same places as under `none`, but for its number.
  **A chapter whose title is only a footnote keeps the thin line over its later pages** in `book`
  and `thesis`, asserted in `a_title_that_is_only_a_note_or_a_citation_compiles`, which reads words
  alone today: it is what fails where `page-head` is silent for `none` as well.

  (4) **Long ones.** Fifty chapters at depth 1 under `headings: 1`: two pages, *Contents* at the top of
  the second and not of the first, 1 and 2 at their feet, every number the page its anchor names. **Every
  title begins at 116.02**, the first nine as well, because the widest number has two digits. Then thirty-nine chapters and as many
  sections, each with a title one letter longer than the last, from less than a line to more
  than one, under `headings: 2`: no page number stands on a line alone, each ends at 496.06, none is
  nearer than 8.8pt to its title, and a second line begins under the first. Then titles with
  code, italics, a citation, a footnote, a formula, a link and an image, after a paragraph that cites another
  source and another note: the words are listed, the code at 9.5pt and not bold, the italics
  italic, the image, an SVG of 40 by 30, at the 30pt by 22.5pt it has in the heading; the two marks are not there;
  there are as many links as lines, and the pages after it are those under `none`.

  (5) **The same page under both values of `paragraphs`**, by `both_ways` and `same_pages`: the
  document of (1), the fifty chapters and one long title at each level, under `headings` at
  `plain` and `2`.

  (6) **The key.** The error above for both old looks, with `template` above the key and below it,
  whole and at the key's line. `none` gives the source a document without the key gives, under all
  five looks. A value outside the set lists the seven names. Each depth from 1 to 6, under the three
  looks, reaches the source as its own number, and a document with a heading at every level lists that many lines.

  (7) **What the emitter writes, and who defines it.** A document with every import, a formula and
  `contents: 3`: its first line ends `diagram, checklist, contents`, and `#contents(depth: 3)` is the
  line under the `#show`. No golden is edited.
  `core/tests/golden_test.rs:every_bundled_template_meets_the_call_contract` asks every look for every name, so this one gets
  **a check of its own beside that list**: `#let contents(` is in the source of `book.typ`, `novel.typ`
  and `thesis.typ`, each read with `chapters.typ`, and **is not** in the two others.
  `core/src/page_tests.rs:every_look_exports_every_name`, which compiles, asks the three for a contents page as well: it is
  what fails where a look does not pass the name on.

  (8) **The rest does not move.** Phase 19's case (7), the build at `8be4838` against the build
  after this phase, in two target directories, over the text at `a47aa04`, from before
  `samples/book/book.md` gains the key: 88 files, the 79 with no
  `template` key run a second time under `press-release`, 167 runs, 136 PDFs and 31 refusals. **Six more runs**, as in Phase 21: `samples/book/book.md` in each of
  the three looks at one and two columns. All agree. The old build must refuse `contents: 2`
  under `book` with *unknown key*, and the new one must accept it. `git diff` names neither
  `template.typ` nor `press-release.typ`.

  (9) **By eye, once**: `samples/book/book.md` with `contents: 2` in the three looks, each at one
  column, at two and with `headings: plain`, nine PDFs. Every page is looked at for three things:
  the contents page is as the values say, and is one column at two; its numbers are the pages; and nothing
  overlaps, is cut or stands outside the margins.

- **Close-out.**

  `README.md`: the key in the frontmatter example, commented out there because the example is an
  article, and a paragraph beside `headings`; the paragraph on what the three looks share; the tour's sentence on
  `samples/book/`; the keys whose value is checked against a set. **The contract**: a look for a
  document in chapters imports `contents` too, the seventh name, and a look without it is named in
  `frontmatter.rs` as one that refuses the key. `samples/book/book.md` gains `contents: 2`.
  **`samples/showcase/`, an article, cannot carry the key**, so *every key* becomes *every
  key an article takes*, twelve of thirteen. `rules/pipeline.md`: the schema, the call, the seventh name and which looks have it, the
  mark's new field `listed` and its new value `opens: false`, the page. `max_lines` moves to the measured count: the file is
  at its cap today. `mpdf-005`'s note is in place already.

  **Every sentence that counts the keys or the names** is found by one sweep and read:
  `grep -rn -i "\btwelve\b\|eleven reach\|six keys\|other five names\|six names\|list is six\|the sixth\|four exported names\|of the five existed\|two front-matter blocks" README.md rules/pipeline.md samples core/src core/tests core/assets`.
  Most of what it finds counts something else and stays. These change:

  - in `README.md`, *"under all twelve frontmatter keys"*, *"takes twelve keys"*, *"outside the
    twelve"*, and *"`checklist` is the sixth"*, which gains the seventh;
  - in `samples/article.md`, *twelve* four times: *"names all twelve at once"* is no longer
    true of the showcase, and *"The eight keys this file leaves out"* become nine;
  - in `samples/showcase/`, the heading and the first sentence under it in `showcase.md`, and the table of its `README.md`;
  - in `README.md` and not found by the sweep, *"An argument is added only where the author has
    something to ask for"*: this is a question of the author's that crosses as a call, because two
    looks have no page to give;
  - in `rules/pipeline.md` and not found by it either, *"`headings` is the one key whose set is not two
    names"*, *"A title set a second time"*, and the `covers` text;
  - in `rules/pipeline.md`, *"Twelve keys"*, *"Eleven reach the look"*, *"any of the six keys"*, *"the
    other five names"* and *"The export list is six"*;
  - in `core/src/`, the two counts in the module comment of `frontmatter.rs`, *"any of the five
    existed"* over `Frontmatter::default`, the comment over `header`, and the phases named at the top of `page_tests.rs`;
  - in `core/tests/golden_test.rs`, *"imports two of the four exported names"* over the contract
    test, behind since Phase 15, and a paragraph for the new check;
  - in `core/assets/chapters.typ`, *"the other five names"*, *"the two front-matter blocks"*, the
    list of what the file shares at its top, and the comments over `begin`, `bare` and `page-head`.

  Case (8) reads the old text, so these edits do not disturb it. **Letur:** as Phase 21.
  **Commit plan: two commits, one push**: `feat(mpdf-001)` with the README and the samples, then
  `spec(mpdf-001)`.


### Phase 23 — text straight after bold, code, a link and the like

*Produces the observable: yes — `**two**; three` keeps its semicolon in the PDF, and
`**two**(note)` and `**two**.md` become PDFs at all.*

**Drafted 2026-12-28**, at the author's request, as the last phase before the 0.5.0 release.

- **Step 0.** Yes, a small one: the escape rule gets a second rule that depends on position, and
  how it tells a call from text is a decision. **Step 1.** It contradicts nothing. §2 promises
  that body text reaches the PDF verbatim, and here it does not. **Step 2.** §2 and Phase 3 of
  this spec own the escape rule. So a phase.

**The fault.** Phase 3 writes bold as `#strong[two]` and left the escape rule for the text
around it unchanged. But Typst goes on reading a call past its last bracket, and there it reads
three things that are plain text everywhere else. Measured on `30399dd`:

| Straight after a call | What Typst takes it for | What the author gets |
| --- | --- | --- |
| `;`, also as `\;` or `&#59;` | the end of the call | **the `;` is lost, with no error** |
| `(`, also as `\(` or `&#40;` | more arguments | no PDF: *"expected function, found content"* |
| `.` and a letter | a field of the call | no PDF: *"strong does not have field "md""* |
| the same, where the call has such a field or method | that field | **a wrong page, with no error** |

The last row is the worst. `**two**.body` prints *two*, `[two](url).dest` prints the URL,
`[](#fig:a).target` prints nothing, `**two**.func()` prints *strong* and `**two**.fields()`
prints *(body: [two])*. A keyword is no exception: `**two**.if` fails as `.md` does.

**Which calls.** Bold, slanted, struck, code; a link, `<url>` and `<a@b.example>`; an image
inside a line; a citation in each of its forms; a cross-reference; and a note cited a second
time. The first time is right, because the label the emitter writes there ends the call. The
fault is in every place text can stand: headings, cells, lists, quotes, notes, captions, link
text, the abstract.

**The rule.** Text stands *straight after a call* when the event before it ended one. There, and
nowhere else:

- a `;` or a `(` that comes first gets a `\` before it;
- a `.` that comes first gets one **where the next character can begin a Typst name**, by
  Typst's own test, `typst::syntax::is_id_start`, and is not `_`, which reaches the source as
  `\_` and is right today. The next character is looked for past the end of the piece.

**Why one `\` and not a `;` after every call (decision, recorded).** Ending each call with a `;`
of its own is the simpler rule: no position, no looking ahead. It was built into the prototype
and every page of case (1) is right. It does not split a group of citations either: `[@a];[@b]`
reaches Typst with that very `;` between two calls today, and prints as one group. It is refused
for what it moves: most of the 36 golden files, 25 of them, and any other fault of this phase
would hide in that. With the `\` none moves, so the old goldens prove that nothing else did. **A
third way** was looked at, joining the parser's text pieces before the walk with its own
`TextMergeWithOffset`. It makes looking ahead trivial, and changes what the tests for `:::`,
`: ` and `{#name}` see, which are written against the pieces.

**How a call is told from text (decision, recorded).** By the event and **never by the bytes in
the buffer**. A `]` can be told, because the author's own is always `\]`. A `)` cannot:
`#raw("x")` and the author's `"x")` end alike. So the walk carries what the last event left:
nothing, a call, or a call and one full stop with the piece cut there.

- **Scope: the state**, on `core/src/emit.rs:Walk`. `core/src/emit.rs:step` sets it anew in one
  place, for every event that gets there: below its two early returns and the image that waits,
  and above the dispatch, because the citation arm returns early. What the last event left is
  taken out first, and the text arm is handed that. These leave a call: the end of an emphasis, a
  strong emphasis, a strikethrough or a link; a code span; and a footnote reference whose label
  has a number already. A citation and a cross-reference are links to the parser, so the link's
  end covers them. **Everything else clears it**: a formula, a line break, the start of any
  construct, a first footnote reference.
- **Scope: an image is a call one event late.** Its call is not written at its own end. It waits
  in `Walk.pending`, and the next event writes it, at the top of `step`, as the standalone form or
  the inline one. When that block writes the inline form, what the last event left becomes *a
  call*, **for the event in hand and not for the one after it**: a text sees the call, and any
  other event sets the state as it always does. The standalone form leaves nothing.
- **Scope: the two early returns leave the state alone**: a note definition being skipped, and the
  alt text of an image. No old state gets through either. Each begins with an event that does
  reach the state and clears it, the start of the definition and the start of the image, and
  nothing up to its end writes a call.
- **Scope: the text arm.** Only the last branch of the `Event::Text` arm asks, the one that
  writes prose. The other caller of `core/src/emit.rs:escape_into` there, the caption marker,
  opens its paragraph, so no call can stand before it. `escape_into` itself does not change.
- **Scope: the full stop at the end of a piece.** In `**two**.&eacute;t` the full stop and the
  *é* are two events. The full stop is written as it is, and when the next event is text that
  begins with such a letter, the `\` is put in before it. It is the last byte of the buffer
  then, so no offset the walk holds points past it. This is the file's second insert, beside the
  label of an equation. The parser sends no empty piece of text; one would leave the state as it is.

**What the rule sees at the start of a buffer.** List items, quotes, cells, captions and link
text have buffers of their own, and each begins after an event that clears the state. A note's
text has a walk of its own, which `core/src/emit.rs:collect_definitions` makes new, so there the
state starts as *nothing*. So `**two**[(note)](url)` writes `[(note)]` as today. After a link
closes, the state is *a call* again, for the text in the buffer around it. Both walks go through
`step`, so a note's text needs nothing extra.

**`{#name}` in a caption.** `core/src/emit.rs:caption_words` escapes the group a second time,
alone, and expects the bytes that stand in the buffer. That stays exact with two positional
rules: the group begins with `{`, which is none of the three and no letter, so what stands
before it never changes a byte inside it.

**Keywords.** Nothing changes. Every call is refused inside them, so no text there stands after
one, and the `;` between two terms is never escaped.

- **Known costs.**
  - **An author who worked around the fault sees the workaround.** `**two**;;` prints one `;`
    today and two after this phase, and `**two**;(note)`, which prints *two(note)* today, gains
    the `;`.
  - `[@a];[@b]` prints as one group today, *[1], [2]*, because the `;` is lost. It becomes
    *[1];[2]*, as written.

- **Predictions**, measured on 2026-12-28 on a copy of `30399dd` with the rule above, about 65
  lines in `emit.rs`.

  1. No golden moves: `core/tests/golden_test.rs` passes as it is, 237 tests.
  2. Of the 173 runs of case (6), **170 agree and three change, each by one `;` and nothing
     else**: `samples/showcase/showcase.md`, at `` `2`; leave it out ``, and
     `samples/showcase/README.md`, at `` `--fetch`; none here does ``, as written and under
     `press-release`. No other word on their pages changes, and no line breaks elsewhere.
  3. Everything in case (2) keeps its bytes.

- **Exit gate:** six cases. (1) to (5) are `core/src/page_tests.rs`. **Wherever a case says
  *reads*, the words are taken from the compiled page, the whole line, and the source is
  compared as well.**

  (1) **Every call with every one of the three.** The calls: `**two**`, `*two*`, `~~two~~`,
  `` `two` ``, `[two](https://a.example)`, `<https://a.example>`, `<a@b.example>`,
  `![x](a.svg)`, `[@k1]`, `[+@k1]`, `[-@k1]`, `[@k1; @k2]`, `[](#fig:a)`, `[^n]` cited before,
  `***two***`, and three more links: `[two](#fig:a)`, `[two][r]` and `[![x](a.svg)](u)`. And the
  image once more **where it opens its paragraph**, with nothing before it: there the walk holds it
  as one that may still stand alone, and the text after it is what makes it inline. After each:
  - `;`, `\;`, `&#59;`;
  - `(note)`, `()`, `\(note)`, `&#40;note)`, the first two not after a citation or a note, where
    markdown reads a link;
  - `.md`, `\.md`, `&#46;md`, `.&#109;d`, `.&eacute;t`, `.中`, `.℘`, `.if`, `.body`, `.text`,
    `.dest`, `.target`.

  That is 351 documents. `One **two**; end.` reads *One two; end.*, and so for each. A failure
  names every pair that is wrong and not the first.

  (2) **What is right today, byte for byte.** The source is the literal one that stands in the
  test, taken from the build before this phase.
  - After each call of (1): nothing; `.`; a full stop and a space, a line break, `.5`, `.5a`,
    `..`, `..a`, `..&eacute;t`, `, a.&eacute;t`, `._x`, `.)`, `."q"`, a combining accent, bold,
    code, a link; `[(note)](u)` and `[.md](u)`, but not after a citation or a note; the three
    after a space, at the start of the next source line, after a hard break, and `(` after a
    no-break space; `,(note)`, `);`, `\](note)`, `,;`, `:.md`; and each of
    `[ : , ! " ' - -- ~ { $ = + / // * _ \ @ # % & < ? | ^`, a backtick, a digit and a letter.
  - The three, written plainly, with a `\` and as an entity, after what is no call: a formula, a
    bare URL, `@k1` in prose, a note cited for the first time (but not the plain `(note)`, which
    markdown reads as a link there), and text that ends in `]` or `)`,
    **with the bracket in the same piece and in one of its own**: `two\]`, `two&#93;`, `two)`,
    `two&#41;`, `two\\\]`, `"two&#34;)`.

  (3) **Every place, and the start of every buffer.** `**two**` with `;`, `(note)`, `.body` and
  `.&eacute;t` in a heading, a head cell, a cell, a bullet, a numbered, a loose and a task item,
  a quote, a note, the caption of an image, of a table and of a group, a caption with a name,
  link text, the abstract, and inside slanted, bold and struck text, in bold with `*two*`. Each
  reads as written.

  Then `;`, `(note)`, `.body` and `.&eacute;t` **alone at the start** of each place that begins
  anew, right after a call that ended the place before it. The places: a head cell and a cell after
  a cell that ends in `**c**`, and the first cell of a row after such a row, once under the head
  and once in the body; an item after such an item, tight, loose, numbered and task, and an item
  nested under one; a quote after such a paragraph; a note whose reference stands after `**c**`; the caption of a table whose last cell
  ends in it; and link text, slanted and struck text straight after it. That is 60 documents.
  **No `\` is written.** The source alone is compared here: a `\` too many changes no word on a
  page, so the page could not fail. A heading and the abstract are not in the list: they have no
  buffer of their own, and a paragraph before them has ended.

  (4) **The seams.**
  - A caption that ends in `**two**{#fig.b}`, `**two**. {#fig:b}`, `**two**.{#fig:b}`,
    `**two**; {#fig:b}`, `**two**(note){#fig:b}`, `**two**.md{#fig:b}` and
    `**two**.&eacute;{#fig:b}`: the name is the label, a reference to it compiles, and the
    caption keeps its words.
  - `[x **two**.](u)word`, `**two**.*word*`, `**two**.![x](a.svg)word`, `**two**.$x$word` and
    `**two**.[^a]word`, the note cited for the first time: no `\`.
    `**two**.&eacute;.word; (a)`: one, before the first full stop.
  - `` `a](b);c.d` `` prints what is between the backticks.
  - `alpha; beta (note); .md; (x)` in keywords is four terms with no `\`, and `**two**; beta`
    there is still refused as *emphasis inside keywords*.
  - `[@k1];[@k2]` reads *[1];[2]*.

  (5) **A title, in all five looks.** `` # A **two**; `b`; end `` and the same with `(note)`,
  `.body` and `.&eacute;t`: in the heading, and in the three chapter looks also on the contents
  page and in the line at the top of a later page.

  (6) **The rest does not move.** No golden is edited. Then Phase 19's case (7) and the six runs
  of Phase 21: the build at `30399dd` against the build after this phase, in two target
  directories, over the text at `30399dd`: 88 files, 173 runs, 142 PDFs and 31 refusals. All
  agree but the three of prediction 2, whose words are the old ones with one `;` more. The old
  build must fail on `**two**(note)` and the new one must accept it. `git diff` names no file
  under `core/assets/`, and neither `frontmatter.rs` nor `lib.rs`: **the frontmatter keys and
  the public API are unchanged.**

  **The wrong fixes, and the case that catches each.** All were built into the prototype and
  run, and each failed there:

  | The wrong fix | Caught by |
  | --- | --- |
  | Leaves out one call: bold, slanted, struck, code, a link, the image, the citation, the cross-reference or the second note | (1), at that call. For the struck word, the link, the image, the cross-reference and the note it is the only case that does |
  | Leaves out one of the three | (1), (3), (4), (5) |
  | Looks for the letter in the same piece only | (1), at `.&eacute;t` and `&#46;md` |
  | Takes a letter to be ASCII, or whatever Rust calls alphabetic | (1), at `.中`; at `.℘` alone |
  | Takes `_` for a letter | (2), at `._x` |
  | Escapes every full stop after a call | (2), and eight goldens |
  | Escapes whatever comes first after a call | (2), and (4) at `**two**{#fig.b}` |
  | Reads the last byte of the buffer for a call | (2), at `two&#93;` and `two&#41;` |
  | Counts a first note, or a formula, as a call | (2) |
  | Lets a formula or a first note leave the state as it was | (4), at `**two**.$x$word` and `**two**.[^a]word`, and nothing else |
  | Counts the image only where it does not open its paragraph | (1), at the image that opens one, and nothing else |
  | Lets an image's call last one event too long | (2), at a line break after the image |
  | Takes any full stop at the end of a piece for one straight after a call | (2), at `..&eacute;t` and `, a.&eacute;t` |
  | Keeps the state across an event that should clear it | (3), at the start of a cell and of an item; (4), at `[x **two**.](u)word` |
  | Escapes `;` and `(` everywhere | (2), (4) at the keywords, and the goldens |
  | Replaces `];` and `](` in the finished source | (4), at `` `a](b);c.d` `` |
  | Works in the document's walk and not in a note's | (3), at the note |
  | Puts a space or an invisible character between | (1): the line read is not the line written |
  | Ends every call with a `;` | (2), and the goldens |

- **Close-out.** `README.md`: under the list of characters that are escaped, one sentence that a
  `;`, a `(` and a `.` before a letter are too, straight after bold, code, a link and the like.
  No sample changes.

  `rules/pipeline.md`: "The escape rule" gains the second positional rule, the state and the
  calls that set it. **The file is at its cap of 1532 today, so `max_lines` moves to the
  measured count.** These sentences stop being true:
  - *"One rule depends on position"*, under "The escape rule": two do;
  - *"exact, because the escape's one positional rule looks back no further than the last
    newline and the group opens with `{`"*, on a caption's name;
  - *"`;` is not in `SPECIAL`, so the separator is a character the escape pass never touches"*,
    on keywords: it touches one after a call, and no call stands there;
  - *"is an append, one insert excepted since Phase 12"* and *"The insert is the equation
    label's"*, on a figure's record: two inserts.

  In `core/src/emit.rs` the comments that say the same: over `escape_into`, *"One rule depends
  on position"*, which stays true of that function and needs the other rule named beside it; in
  `caption_words`, *"`escape_into`'s one positional rule"*; over `Keywords`, *"a character the
  escape pass never touches"*; and over `Figure`, *"one insert, the label an equation's name
  writes"*. In `core/src/page_tests.rs`, the two sentences at its top, which speak of the
  chapter looks and of Phases 19 to 22.

  **Letur:** nothing to change there. It takes the fix with the release. **Commit plan: two
  commits, one push**: `fix(mpdf-001)` with the README, then `spec(mpdf-001)`.

- **Not in this phase**: a footnote in a heading (OQ-17), a hard line break in a heading, and an
  article's *References* alone at the foot of a page. A later phase takes those.

### Phase 24 — a note or a line break inside a heading

*Produces the observable: yes — `# One[^n] two` is one heading in the PDF, and a document whose
note is first cited in a heading and cited again becomes a PDF at all.*

**Drafted 2026-12-31**, at the author's request, after 0.5.0. It answers OQ-17.

- **Step 0.** Yes, small ones: what a line break in a heading becomes, and which headings give
  an anchor. **Step 1.** It contradicts nothing: §2 promises that text reaches the PDF as
  written, and here it does not. **Step 2.** Headings, notes and the escape rule are this
  spec's. The caption's break is `mpdf-005`'s construct, and comes along because it is the same
  fault, a line break Typst reads otherwise than the author, and one line of code.

**The faults**, each in every look, measured on `66e80f4`:

| The author writes | What comes out |
| --- | --- |
| `# One[^n] two`, `# [^n]One`, `# One[^n][^m]` | the heading ends after the first note, and the rest is a paragraph |
| `# One[^n]` and `[^n]` again below; `# One[^n] two[^n]` | no PDF: *"referenced element should be a footnote"* |
| `Title`, a line break, `second`, `===` or `---` | the heading is *Title*, and *second* is a paragraph |
| `text[^n]` with `[^n]: # Inside` | the page is right, and the document has no anchor |
| `: A caption\` and `{#fig:x}` on the next line | no PDF: *"unclosed delimiter"* |

The first three are one fault. A Typst heading written with `=` ends at a line's end and at a
label, and the emitter writes a label after a note's first reference. The label then lands on
the heading, which is the second row.

**Decided by the author, 2026-12-31**

- The heading is whole, with each number where it was written and one number for one note.
- A plain line break is a space. A hard one gives a heading of two lines, and a space on the
  contents page and in the line at the top of a page. Neither place carries a note's number.
- A `#` in a note prints as it does today, and the document keeps its anchors.
- A hard break with nothing after it but a caption's name is dropped.
- A note's text stays in the PDF's own bookmark, as a known cost.
- `# Title[^n] $$x$$` with `{#eq:one}` under it may become an error.

**The rule.** The words of a heading that holds a line break or a note's first reference are
written inside a content block: `= #[One#footnote[Note.]<fn-1> two]`. Nothing in a content block
ends the heading around it. Every other heading is written as today.

**A number that begins the heading.** Straight after `= `, `1. One` is text to Typst. A content
block begins a line, and there it is an item of a numbered list: the heading would hold a list,
its bookmark would lose the *1.*, and `bare` would pass it by with its note inside. So where the
block goes in and the heading's words begin with digits and a full stop, **that full stop gets a
`\`**, as at the start of any other line: `= #[1\. One#footnote[Note.]<fn-1>]`. The other
characters that mean something at the start of a line are escaped everywhere already.

**Why the whole heading and not the label alone (decision, recorded).** A block around the note
and its label, `#[#footnote[Note.]<fn-1>]`, was the first idea and it works. It is refused for
two reasons. It ends in a `]`, so it is one more call that Phase 23's rule has to know, and it
does nothing for a line break. Here the note keeps its bytes, its label still ends the call, and
the block's own `]` has only the line's end after it. So **Phase 23's rule does not change**,
and one rule answers three rows.

**Why headings only (decision, recorded).** Nowhere else does a label or a line break end
anything. Writing it everywhere moves goldens, five for the note alone and more for the heading,
to say what they say today.

- **Scope: the heading**, in `core/src/emit.rs`. `Walk` gains `heading`: where the open
  heading's words begin in its buffer, and whether it holds one of the two. The start arm sets
  it, a soft break, a hard break and a note's first reference mark it, and the end arm takes it
  and puts `#[` in at that place and `]` at the end. A break or a note inside bold or link text
  marks it too, which changes the source and not the page. A heading in a note's text goes
  through the same arms. The `\` of a number that begins the heading goes in with the `#[`, and
  at no other time. This is the file's third insert. The one record it can move is an
  equation in the same heading, and that record is dead: a `]` stands after it now.
- **Scope: a title set again**, in `core/assets/chapters.typ:bare`. A line break is dropped, as
  a note is. The newline after it is the space.
- **Scope: the caption**, in `core/src/emit.rs:caption_words`. Once the name is off, a hard
  break at the end is one `\` with nothing after it. The author's own `\` is written as two. So
  **an odd run of `\` at the end loses its last one, with the white space before it, until the
  run is even or gone**: two hard breaks in a row leave two runs of one. An even run stays. One
  place serves an image, a table, a listing, a diagram and a group.
- **Scope: the anchors**, in `core/src/lib.rs:render`. **A compiled heading that stands inside a
  note is left out of the pairing**: its place in the generated source lies inside a call of
  `footnote`. The walk counts no such heading, so the two counts agree again, and what is left
  is in the walk's order. A heading in a note gets no anchor of its own. The count check in
  `anchors_from` stays.

**Why not count the note's headings instead (decision, recorded).** It was built first. How
often a note's heading is typeset is not the walk's to know. A note in a table's head is set
again on every page the table runs over: four headings for one. And until Phase 26 a note in
an article's abstract, or under a diagram that floats over two columns, is not set at all: such
a document has its anchors today and lost them.

**A `#` inside a note, in the three book looks**, is no chapter and opens no page: it stands in
the note at 14pt with the next number, the chapter after it is numbered one higher, and the
contents page lists it. All of that stays.

**The PDF's own bookmarks** are Typst's, from the heading's plain text.
- *A line break* is a space: *Title second line*, plain or hard. It is one because the newline
  after the break is still there; `#linebreak()` alone would give *Titlesecond line*.
- *A note's text runs into the title*: `# One[^n] two` gives *OneNote. two*. **Known cost,
  accepted, and not a new one**: a note at a heading's end gives *OneNote.* today. A second
  reference adds nothing.

- **Known costs.**
  - **A break inside bold or link text in a heading** stands on two lines of the contents page
    and of the line at the top today. It becomes a space there, as decided. The heading itself
    does not move.
  - `# Title[^n] $$x$$` with `{#eq:one}` under it compiles today, because the equation fell out
    of the heading. It becomes the error *"name group with nothing to name"*, at the group's
    line. Accepted. An equation named from inside a heading does not compile today either.
  - A caption that is a break and a name and no words becomes *"caption with no text"* at its
    line, where it was a Typst error.
  - A PDF with a note cited once at a heading's end keeps its page and changes its bytes: the
    heading loses the label `fn-1`, a named place in the file that nothing pointed at.

- **Predictions**, measured on 2026-12-31 on a copy of `66e80f4` with the rule above: about 50
  lines in `emit.rs`, 20 in `lib.rs`, one in `chapters.typ`.

  1. No golden moves. In the whole suite one test fails, and it is the one that holds the old
     decision: `a_heading_inside_a_footnote_definition_withdraws_the_anchors` in `golden_test.rs`.
     *(Built 2027-01-02: it is `a_heading_inside_a_footnote_definition_keeps_the_anchors` now.)*
  2. Of the 173 runs of case (6) **none changes, in the source or in the PDF**.
  3. A `#` heading of two lines, *Title* and *second line*, the first thing in a document with
     `headings: 2` and no title, has its baselines, in pt from the top of the page: `article` 79.90
     and 98.03, `press-release` 92.78 and 110.12, `book` 137.12 and 164.29, `novel` 219.18 and
     246.88, `thesis` 189.95 and 218.17. In `article` and
     `press-release` the second line begins under the first word and not under the number, at `##`
     too. In the chapter looks a `#` is set as its look sets one, flush left, centred or flush
     right, and the second line of a `##` begins at the edge of the text, under the number, as a
     long title's does today.

- **Exit gate:** six cases. (1) to (5) are in `core/src/page_tests.rs`, **in all five looks,
  with the words and their places read from the compiled page** and the source compared as well.
  Every document has `headings: 2`. In the chapter looks it has `contents: 3` and a chapter
  longer than a page, and *reads* means the heading, the contents page and the line at the top.

  (1) **A note in a heading.** `# One[^n] two`, `# [^n]One two`, `# One[^n][^m]`, `# One[^n]` cited
  again in the text, `# One[^n] two[^n] three`, `# 1. One[^n] two` and `# 2026. One[^n]` cited again
  in the text, the same with `**bold**` and code around them (the bold after the number and not
  around it, OQ-18), and in a list and in a quote. The heading is one line with each number where it
  was written, a note cited twice has one number, and the note's text stands once at the foot. The
  two other places read *One two*, with no number, and *1. One two* where the author typed the *1.*,
  on one line, with a `\` before that full stop in the source. And straight after the note, first
  cited and cited before: `\(two)`, `;` and `.md`, as written, with a `\` in the source after the
  second reference only.

  All of (1) is at one column. At two, the text of a note in a chapter's title is Phase 26's.

  (2) **A line break in a heading.** `===` and `---`, plain and hard, the hard one as `\` and as
  two spaces; three lines; a note on each side of the break; a digit and a `(` first on the
  second line; `2026\. Title` on the first; an image before the break. Plain is one line. Hard is
  two lines, and the second begins where the second line of a long title of that level does:
  prediction 3 has both levels, and its baselines hold for the document it names. The other two
  places read *Title second line*, on one line.

  (3) **A caption's break.** `\` and two spaces before `{#name}`, on an image, a table, a listing, a
  diagram and a group: it compiles, the caption reads without the break, and a reference reads its
  number. The same with two hard breaks in a row before the name. `\\` before the name prints one
  `\`, with the name on the same line and on the next.

  (4) **Anchors**, each heading's line and page, at one column and at two. `# Inside` in a note
  cited: in the text; from a heading; twice; in a table's head that is set again on four pages; in
  the abstract; under a diagram that floats over two columns. The same in a note whose heading
  stands in a list and in a quote, `[^n]: - # Inside` and `[^n]: > # Inside`. Then a note of over a
  page with the heading in it, two such notes, and one whose heading has a break. **Each anchor
  names a heading of the text and its own page**, and none names the note's line. In the chapter
  looks the note's heading keeps its place, its number and its line on the contents page, and opens
  no page.

  (5) **What is right today, byte for byte in the source**, against the literal from the build
  before this phase: a note cited in the text and then in a heading; a break in the middle of a
  caption; a caption that ends in `\` with no name; notes in captions, cells and lists; a plain
  heading, `# 1. One`, a `#` heading that ends in `\`. And on the page alone, since the source gains
  the block: a note inside bold in a heading, a note once at a heading's end, a break inside bold in
  a heading. **The bookmarks**, by the heading's plain text, which is what Typst writes after the
  heading's own number: *OneNote. two*, *Title second line* and, for `# 1. One[^n] two`, *1.
  OneNote. two*.

  (6) **The rest does not move.** Phase 23's case (6) again, over the text at `66e80f4`, the build
  there against the build after this phase, in two target directories: 88 files, 173 runs, 142 PDFs
  and 31 refusals, all equal. The old build must fail on case (1)'s second citation and the new one
  must accept it. **The public API and the frontmatter keys are unchanged**: `git diff` does not
  name `frontmatter.rs`, and no `pub` line of `lib.rs` changes.

  No document in it has a note or a break in a heading, so it says that nothing else moved, and
  the other five hold the change.

  **The wrong fixes, and the case that catches each.** All but the last were built into the
  prototype and run, and each failed there.

  | The wrong fix | Caught by |
  | --- | --- |
  | The block around the note alone | (2); and (1), at `\(two)`, `;` and `.md` |
  | The block, and no `\` for a number that begins the heading | (1), at `# 1. One[^n] two`: the source, and the note set again in the two other places; (2), at `2026\. Title`; (5), at the bookmark |
  | That `\` where no block goes in | (5), at `# 1. One` |
  | One `\` off a caption's end and no more | (3), at two hard breaks |
  | A note's heading known only where it stands directly in the note | (4), in a list and in a quote |
  | The block in every place, or around every heading | (5), and the goldens |
  | The block for a note and not for a break | (2) |
  | A heading that ends in its only note left as today | (1), at the note cited again below; (4), at the note cited from a heading |
  | A plain break written as a hard one | (2), bold text included |
  | A hard break written as a space | (2), and a break inside bold |
  | A hard break written as `#linebreak()` | (5), at the bookmark *Titlesecond line*; (2), at the `(` |
  | `bare` left as it is | (2), on the contents page and in the line at the top |
  | Every `\` at a caption's end dropped, or always one | (3), at `\\` before the name |
  | The compiled headings cut to the walk's count | (4): a line paired with a wrong page |
  | The note's headings counted and paired in the source's order | (4), at the abstract and the floating diagram |
  | A note's heading given an anchor of its own | (4) |

- **Close-out.** `README.md`: under "Footnotes", that a note may stand in a heading and that the
  contents page leaves its number out. Nothing there becomes false. No sample changes. The
  failing test is turned round and renamed: it holds that the anchors stay.

  `rules/pipeline.md` is at its cap of 1576, so **`max_lines` moves to the measured count**.
  These sentences stop being true or whole:
  - *"A footnote reference is `#footnote[…]<fn-N>` at its first use"*: a heading that holds one
    is a block;
  - *"A hard break is a `\` before a newline"*: the same;
  - *"A `.` is escaped when every character before it on the output line is a digit"*, under "The
    escape rule": and in a heading that is a block, where the line begins with the block;
  - *"two inserts excepted"*, with *"One insert is … The other is"*: three;
  - *"the group is stripped from the buffer as its own escaped form"*: and a hard break before
    it;
  - *"goes through `bare`, which drops its footnotes and citations"*: and line breaks;
  - under "The heading anchors", *"the Nth markdown heading is the Nth compiled one"* and *"The
    mismatch is real rather than defensive"*, with the reason after it: a heading in a note is
    left out first, and the count is a guard again.

  The comments that say the same. In `emit.rs`: over `escape_into`, *"One rule depends on
  position"*; over `Walk.headings`, *"`md_to_pdf_with_anchors`
  guards that mismatch by count"*; over `Figure`, *"two inserts"*; in `caption_words`. In
  `lib.rs`: over `Anchor`, over `Rendered.anchors` and over `anchors_from`, *"The counts can
  genuinely differ"*; and over `the_zip_pairs_by_ordinal_and_withdraws_on_a_mismatch`, which
  names the renamed test. In `chapters.typ`, over `bare`. In `golden_test.rs`, over the turned
  test. In `page_tests.rs`, *"Phases 19 to 23"*.

  **Letur:** nothing to change. It takes the fix with the release. **Commit plan: two commits,
  one push**: `fix(mpdf-001)` with the README, then `spec(mpdf-001)`.

- **Not in this phase.** Three notes print their number and **their text is on no page, with no
  error**: one in an `article`'s abstract, one under a diagram that floats over two columns, in
  every look, and one in a chapter's title at two columns. All are older than this phase. **They
  are Phase 26, in the same release.** An equation named inside a heading, and pointed at, is
  no PDF today. This phase does not set out to mend that: one shape compiles after it in
  `article` and `press-release`, and the rest still fail. **And bold or slanted text that begins
  with a number and a full stop**: `**1. One** two` is a list item to Typst, in a heading and in
  the text alike, and *two* falls to a line of its own. It is the fault of the number that begins
  a block, in calls this phase does not touch, and it is older than this phase. OQ-18.

### Phase 25 — the date, the reference list's name and a heading without a number

*Produces the observable: yes — three places on the page move, each in two looks.*

**Drafted 2026-12-31**, at the author's request, for the same release as Phase 24 and after it.

- **Step 0.** Yes: where the date stands is a decision, and Phases 19 and 20 took it otherwise.
  **Step 1.** It contradicts a value of those two and removes no phase, so each of the two
  tables gets a dated `CORRECTED` note, on Phase 17's precedent. **Step 2.** The looks are this
  spec's. The reference list's name is `mpdf-007`'s, and comes along as one word in two files.

**The faults**, measured on `66e80f4`:

| Look | What is wrong |
| --- | --- |
| `book`, `novel` | the date stands alone at the foot of the title page's text, at 742.68 |
| `article`, `press-release` | *References* can stand alone at the foot of a page or a column, with its list on the next |
| `article`, `press-release` | a heading without a number, in a document where headings are counted, starts right of the text |

The third is 3.6pt at level 2 and 3.0pt at level 3 in `article`, and 3.6pt at both in
`press-release`, under `headings: 1`. The cause is Typst's: a numbering that answers nothing
still gets the 0.3em that separate it from the title. **So it is in one more place than the
request named**: under `figures: sectioned` with `headings: plain` every heading is shifted, a
`#` too, by 4.2pt in `article` and 3.6pt in `press-release`. One rule answers both.

**Decided by the author, 2026-12-31**

- **The date stands under the authors**, 0.7cm under in `book`, and 1.1cm in `novel`, after the
  affiliations, as in `thesis`. In `book` the affiliations stay at the foot under their thin
  line, and without one there is no line there.
- ***References* stays with the start of its list.**
- **A heading without a number starts at the text's edge**, under `figures: sectioned` too.

- **Scope: `core/assets/book.typ:front-page`.** The date, in its 11pt, is a block 0.7cm under
  what is above it, straight after the authors. The free height, the line and the affiliations
  come after it, all three only with an affiliation.
- **Scope: `core/assets/novel.typ:front-page`.** The free height goes. The date, in its 12pt, is
  a block 1.1cm under what is above it.
- **Scope: `core/assets/template.typ` and `core/assets/press-release.typ`.** The block that
  holds *References* gets `sticky: true`, which is what Typst's own headings have. And one new
  rule on headings: it asks the numbering for its answer, and where that is empty sets
  `block(it.body)`, which takes the spacing `show heading: set block(…)` gives. It stands
  **above** the rule that restarts the figure counters, because the later rule runs first and
  must hand the heading on. Written out, because `it.numbering` is `none` in a plain document, and
  because `counter(heading).display()` answers content and never `none`:

  ```typst
  show heading: it => {
    let number = if it.numbering != none { numbering(it.numbering, ..counter(heading).get()) }
    if number != none { it } else { block(it.body) }
  }
  ```

  The block says nothing of its space or its stickiness, because the looks' `show heading: set
  block(…)` gives the first and Typst's own the second.
- **Unchanged:** `thesis.typ`, `chapters.typ`, and all of `core/src` but its tests.

**What each title page gives.** Baselines in pt from the top; the thick line, 227.91, and
`book`'s title, 276.64, and `novel`'s title, 292.69, and line, 332.37, are where they were. *T*
is the title, *A* the authors, *B* one affiliation, *D* the date.

| Written | `book`: A | D | thin line, B | `novel`: A | B | D |
| --- | --- | --- | --- | --- | --- | --- |
| T A B D | 314.85 | 341.93 | 721.27, 742.68 | 376.26 | 403.20 | 442.27 |
| T A D | 314.85 | 341.93 | none | 376.26 | | 415.34 |
| T B D | | 312.22 | 721.27, 742.68 | | 359.31 | 398.39 |
| T D | | 312.22 | none | | | 371.45 |
| A B D | 237.78 | 264.86 | 721.27, 742.68 | 282.82 | 309.76 | 348.83 |
| A D | 237.78 | 264.86 | none | 282.82 | | 321.90 |
| B D | | 235.14 | 721.27, 742.68 | | 280.04 | 319.12 |
| D | | 235.14 | none | | | 280.84 |

Without a date `novel` does not change at all, and neither does `book`: with an affiliation the
line stands at 721.27 today, and without one there is none. With no authors the date stands 1cm
under `book`'s title and not 0.7, because the title's own distance is the larger.

- **Known costs.**
  - A page that ends in *References* today is one line shorter, and the name moves to the next page.
  - A title without a number is 3.0pt to 4.2pt wider than it was, so one that just failed to fit a
    line can fit it, and what follows moves up by that line. No document in the repository does.

- **Predictions**, measured on 2026-12-31 on a copy of `66e80f4` with Phase 24 and the rules
  above.

  1. **No golden and no fixture is edited**, and no `.typ` source the emitter writes changes. In
     the whole suite one test fails beside Phase 24's:
     `page_tests.rs:novel_and_thesis_are_drawn_to_the_values`, at the three rows `D` 742.68 of
     `drawn_by_novel`.
  2. Of the 173 runs of Phase 23's case (6), 161 are equal and **twelve change, each only as
     said here**:

     | Document | Look | What moves |
     | --- | --- | --- |
     | `samples/book/book.md`, five runs | `book`, as written and at one and two columns; `novel`, at one and two | the date alone in `novel`, 742.68 to 442.27. In `book` the date, 742.68 to 341.93, the affiliation, 721.27 to 742.68, and the thin line, 699.85 to 721.27 |
     | `samples/showcase/showcase.md` | `article` | its four headings of level 3 to 6, 3.0pt to the left |
     | `tests/fixtures/multi_file.md`, two runs | `article`, `press-release` | every heading, 4.2pt and 3.6pt |
     | `tests/fixtures/numbered_headings.md`, two runs | the same | its one `###`, 3.0pt and 3.6pt |
     | `tests/fixtures/sectioned_figures.md`, two runs | the same | every heading, 4.2pt and 3.6pt at `#`, 3.6pt at `##` |

     No line breaks elsewhere, no baseline moves but those named, and no document changes its
     page count.
  3. No document in the repository has its *References* alone at a foot today, so the second
     fault moves none.

- **Exit gate:** five cases. (1) to (4) are in `core/src/page_tests.rs`, read from the compiled
  page.

  **Where a case says *as today*, the values are literals in the test**, taken from the build after
  Phase 24. A comparison of two builds is a script's, and stands in case (5).

  **What it costs.** `cargo test` compiles Typst without optimising it, and there a document of these
  cases takes 0.04 to 0.11 seconds. The library's own tests take 54 seconds there today, and 63 with
  about 750 documents of this phase and Phase 24 beside them, on eight cores. That holds only while
  the documents are spread over several `#[test]` functions, one for each case at least: in a single
  one they run one after another, for about 55 seconds. Every *N* of case (5) would add 84 seconds
  of work on every run, which is why a script has it.

  (1) **The title page.** The eight rows of the table with a date and the seven combinations
  without one, in `book`, `novel` and `thesis`: each line's baseline and left edge to 0.1pt, its
  size and slope, and each rule. `thesis` and everything without a date as at `66e80f4`. And
  Phase 20's *long* document: `D` at 417.17 in `book`, whose thin line stands at 706.33, at
  490.31 in `novel` and at 483.34 in `thesis`. `drawn_by_novel` gets 442.27, 490.31 and 348.83.

  (2) **The reference list's name.** *N* lines, *Line 0*, *Line 1* and so on, in one paragraph with
  a hard break after each, the last followed by ` [@k0] [@k1].`, no title, and the two entries of
  `page_tests.rs:library`. **The name stands on the page and in the column named here, and below it
  in that column stands a line of an entry**, told by the entry's words, because a note at the foot
  is a line too. The first *N* of each pair is the last that has room, the second the first that has
  none:

  | Look, columns | *N*, and where the name stands |
  | --- | --- |
  | `article`, one | 20 and 51 on page 1; 52 on page 2 |
  | `article`, two | 50 in the first column, 51 in the second; 104 there, 105 on page 2 |
  | `press-release`, one | 20 and 39 on page 1; 40 on page 2 |
  | `press-release`, two | 38 and 39; 80 and 81; 122 and 123: each pair in one column and the next |

  Each under `numeric` and `author-date`, `spaced` and `indented`: 64 documents. The build before
  leaves the name alone at 28 of them, the second of each pair. And at one column a list of 70
  entries, all cited in one paragraph, begins on page 1, as today, in both looks and both schemes.

  (3) **The heading's edge.** Levels 1 to 6 under `headings: plain`, `1`, `2` and `3`, each with
  `figures: flat` and `sectioned`: a heading without a number starts at the text's edge, 70.87 in
  `article` and 85.04 in `press-release`, and one with a number is where it is today, number and
  words. In the three chapter looks every heading is as today, `##` and deeper at 99.21. A heading
  in a list and in a quote starts at that place's edge. A title of two lines has both at the edge,
  and with a number both where they are today, the second under the first word. No baseline moves. A
  heading at the foot of a page still goes with its text: the lines of case (2) without the
  citations, then `## Beta` and a line, under `headings: 1`, at *N* = 51 and 52 in `article` and 40
  in `press-release`. `figures: sectioned` **under `headings: plain`** still restarts: *Table 1.1*,
  *Table 1.2*, *Table 2.1*. Under `headings: 1` it would whatever the order of the rules. Each
  heading keeps its anchor and its bookmark.

  (4) **Phase 24's headings without a number.** The documents of its cases (1) and (2) in `article`
  and `press-release`, with `headings: plain` and `figures: sectioned` in place of `headings: 2`:
  every heading starts at its place's edge, a second line too, and all else those cases ask holds.
  The `---` ones once more under `headings: 1`. A `#` under `headings: 1` has a number and would not
  reach the rule.

  (5) **The rest does not move.** The build after Phase 24 against the build after this phase, in
  two target directories, by a script that the build session runs once and that does not stay. Over
  Phase 23's 173 runs, the twelve of prediction 2 change as said, and no other. And over case (2)'s
  document at **every** *N* from 20 to 65 at one column and to 125 at two, 1,216 documents, **48
  change and the others are the old page, mark for mark**: *N* = 52 and 40 at one column, 51, 52,
  105 and 106, and 39, 40, 81, 82, 123 and 124 at two, in `article` and in `press-release`.
  `git diff` names four files under `core/assets/` and no file of `core/src` but `page_tests.rs`:
  **the frontmatter keys and the public API are unchanged.** The author looks at the title page of
  `samples/book/book.md` in `book` and in `novel`.

  **The wrong fixes, and the case that catches each.** All were built into the prototype and
  run.

  | The wrong fix | Caught by |
  | --- | --- |
  | 1.1cm in `book` and 0.7cm in `novel` | (1), at every row but `D`, and `B D` in `book`, where nothing the distance counts from stands above the date |
  | The date before the affiliations in `novel` | (1), at `T A B D` and three more |
  | The thin line kept for a date alone in `book` | (1), at `T A D` and three more |
  | `book`'s affiliations moved up with the date | (1), at every row with an affiliation |
  | `sticky` in one of the two looks | (2), in the other, at the second *N* of each pair |
  | A column break before the list, always | (2), at 20 and at the first *N* of each pair |
  | The name and the whole list in one block that cannot break, or the list sticky as well | (2), at the first *N* of each pair and at the long list |
  | The gap taken back with `h(-0.3em)` | (3), at a numbered heading |
  | `set heading(hanging-indent: 0pt)` in place of the rule | (3), at the second line of a title with a number |
  | The new rule for `##` and deeper alone | (3), at `#` under `plain` with `sectioned` |
  | The new rule only where `headings` is not `plain` | (3), at `sectioned` with `plain` |
  | The new rule below the one that restarts the counters | (3), under `plain`: *Table 2.3* for *Table 2.1* |
  | `it.body` with no block | (3): the heading loses its spacing |
  | The block not sticky | (3), at the three *N* of the heading at the foot |

- **Close-out.** `README.md`: nothing. Its row for `book` says *"a title page"* and names no
  place for the date, and no line of it speaks of the other two. No golden and no sample is
  edited.

  `rules/pipeline.md` is at its cap, so **`max_lines` moves to the measured count**. These
  sentences stop being true:
  - *"the affiliations and the date at the foot"*, of `book`, and *"the date at the foot"*, of
    `novel`;
  - *"`figures` is answered by three rules per look"* stays, and gains the new one beside it:
    *"`show heading: it => it.body` reaches the same page and is refused"* is the same body
    without its block;
  - *"Under `plain` the rule is exactly the line `figures` wrote"* stays true of the numbering,
    and the place of the heading is now the new rule's;
  - *"All seven `show` rules"* and *"An eighth rule, `show bibliography:`"*: one more in two
    looks, and that eighth rule is now sticky there.

  The comments: over `front-page` in `book.typ`, *"the rest at the foot"*, and in `novel.typ`,
  *"the date at the foot"*; at the rules for headings and for the reference list in
  `template.typ` and `press-release.typ`; and *"Phases 19 to 23"* in `page_tests.rs`, if Phase
  24 has not moved it already.

  **Letur:** nothing to change. It takes the looks with the release. **Commit plan: two commits,
  one push**: `fix(mpdf-001)`, then `spec(mpdf-001)`. **The release follows Phase 27**, for
  the four phases.

- **Not in this phase**: the lost notes of Phase 24's last paragraph. They are Phase 26.

### Phase 26 — the text of every note prints

*Produces the observable: yes — text the author wrote, and that is on no page today, is in the
PDF.*

**Drafted 2026-12-31**, at the author's request, for the same release as Phases 24 and 25 and
after them. An earlier draft of the same day set a diagram's note under the diagram; the author
refused it, because a page then had two places for notes.

- **Step 0.** Yes, one: where a wide diagram stands. **Step 1.** It narrows one rule of
  `mpdf-012`, `placement: auto`, and removes no phase, so that rule has a dated `CORRECTED` note.
  **Step 2.** Notes and the looks are this spec's.

**The fault.** The number prints, the text does not, and there is no error. Measured on
`66e80f4`, a note in every place that can hold one, in five looks, at one and two columns, 21 of
250 documents:

| The note stands in | Look | Columns |
| --- | --- | --- |
| the abstract | `article` | one and two |
| the caption of a wide diagram, which floats over both columns | all five | two |
| a chapter's title | `book`, `novel`, `thesis` | two |

Where the lost text declares a name that is pointed at, there is no PDF. **Every other place is
right.** And a wide diagram, with or without a note, can land at the foot of the page, and there it
stands *under* the notes of the text: in `article` its caption at 763pt and a note at 717pt.

**The cause is Typst's**: `place(scope: "parent", float: true)`, typst#5765, open in 0.15.1. Typst
sets the note at the foot of the column, starts the page again to make room for the float, and
forgets the column's notes.

**Decided by the author, 2026-12-31 and 2027-01-01**

- A page has one place for notes, its foot; at two columns, the foot of each column. Nothing
  stands under the notes.
- **Every wide diagram stands at the head of a page**, with or without a note, and never at the
  foot.
- A diagram's note stands in the ordinary list, in order with the notes of the text, on the page
  of the diagram. Where the two would part, both go to the next page, and the text fills the page
  they left.
- **The numbers follow the pages**, and on one page the source: page 1 has 1 and 2, and the note of
  the diagram that went to page 2 is 3.
- A diagram almost as high as the page, with a note, stays in its column, shrunk.
- The notes of an abstract and of a chapter's title stand at the foot of the first column. An
  abstract that fills its page may have its note's text on the next.

**The rule.** The float holds *references*, `#footnote(<fn-1>)`, which Typst sets rightly there.
The notes themselves stand straight after it, in a float of no size in the column, and Typst sets
them as it sets any other note.

**Where the two would part.** What is set at the head of a page takes room from the notes at its
foot. So the look reads where the last layout pass set each wide diagram, and on what page **the
text** of each note beside a float began. The place of the note in the column does not tell that:
Typst can leave it there and take its text to the next page. **A wide diagram waits for the next
page if a note of its own, or a note of any float before it, began on a later page than the
diagram stands on**, and its notes wait behind it. The second half holds for a diagram without a
note too: it must not push out the note of the diagram, or of the chapter's title, above it. The
text does not wait: it fills the page the diagram left, and no column ends early.

**Why that settles (decision, recorded).** A diagram begins to wait only on what a pass saw, and
never stops. So the diagrams that wait only grow in number. One that waits is set at the head of an
empty page with its notes straight after it, and no other that waits fits beside it. One that does
not wait can still land there, and if it takes the room of a note, it begins to wait in its turn.
The numbers move nothing but by the width of a digit. **Where it might not:** Typst makes five
passes, and a chain of four or more diagrams, each of which begins to wait only because the one
before it did, can need a sixth. Then a note's text is one page late. It is not lost. None was met:
522 documents of 24 diagrams, as high as sixteen more rows, and 20 of 60, all settled, and no note
of a diagram was parted from it. So did 2,000 of two diagrams, of which 47 part in the first
prototype, where a diagram looked at its own first note alone.

**The numbers.** Typst counts notes in the order of the source. A wide diagram that goes to a later
page, because it waits **or because it does not fit**, takes its note past others, and page 1 would
have 1 and 3. So the look gives the number: that of the source, less one for each diagram's note
that comes before it there and stands on a later page. A diagram's own note adds one for each note
that comes after it and stands on an earlier page. Typst asks for the number at the place of the note
itself, so a note cited again, and the number at the foot, have the same one.

**Why the diagrams' notes alone are looked up (decision, recorded).** No other note changes its
place against the rest. To ask every note for the page of every other is right too, and with 300
notes it takes 0.33s where this takes 0.13s. A document with no such diagram has an empty list to
read, and its PDF is the same byte for byte.

**Why no blank and no height (decision, recorded).** An earlier trial left a blank of the note's
height, and 12pt more, at the foot of the column. It is refused. The 12pt had no reason that holds:
what is lost at a column's foot is as high as the thing that did not fit there, a line or a
figure. The height was measured outside the note's place, where a `#` in the note is no PDF in the
chapter looks. And it parts the two under a diagram higher than half a page. Waiting measures no
note.

- **Scope: a new file, `core/assets/notes.typ`**, about 90 lines, that `template.typ`,
  `press-release.typ` and `chapters.typ` import. It is no look, and `core/src/lib.rs` binds it
  beside `chapters.typ`. It holds six functions:
  - `notes-in(it)`: the notes whose text is in some content;
  - `referring(it)`: the same content with a reference in the place of each;
  - `beside(notes)`: `place(top, float: true, clearance: 0pt, …)`, each note under `show footnote:
    none` **in a place of its own**, since in one a short note can pass a longer one before it that
    waits for room. Each is written again with its label and with a `metadata` as the **first thing
    in its text**, which says on what page the text began;
  - `over-both(held, notes, page-room)`: the diagram, `place(top, scope: "parent", float: true)`,
    then `beside`. A `metadata` in the diagram says where it stood and whether it waited, and one
    stands before each of its notes, for the numbers. What tells one diagram from another is
    `here()`: the number of a figure starts again in each chapter under `figures: sectioned`, and a
    counter of its own would cost one of the five passes;
  - `follows-note()`: whether a note beside a float stands before this place. Only there does a
    diagram without a note go through `over-both`;
  - `by-page(n)`: the number of a note, from its number in the source.

  **To wait is to fit nowhere but at the head of an empty page**, and it takes three things. `v(2 *
  page-room)` before the diagram and `v(-2 * page-room)` after it, so that it does not fit here. A
  height of a page less 1pt, the rest taken off its clearance, so that it fits neither the next
  column nor a page where another stands. And, before every such diagram, a float over both columns
  with a clearance of 0.001pt: Typst sets a float that does not fit when its column is exactly as
  high as a page. **All three rest on how Typst 0.15.1 places a float**, since it has no way to say
  *not before the next page*. Case (3) fails when any one of them stops working, and the page then
  has the note a page late, as without the waiting, and loses nothing.
- **Scope: `set footnote(numbering: by-page)`** in the three files, beside the page's own rules.
- **Scope: `diagram` in the three files.** A wide one has `placement: top`. One with a note in its
  caption goes through `over-both`, and so does one without a note where `follows-note()`. **If what
  is left of the page beside one with a note is under 8em, it stays in its column**, shrunk, and its
  note is an ordinary one. The height of the page's text comes from the same margin as `text-w`,
  written once. Under 2em, one without a note keeps the plain float: it has the page to itself, and
  the height it would wait with does not fit one. *Why 8em:* the diagram's own distance, the line
  over the notes with its space, and a note of three lines need more than 5em and no more than 6. At
  5em a note of two or three lines begins a page late in the chapter looks, at 3em one of one line
  in `article`; at 6em none does. The 2em more are room to spare. A note higher than that begins
  beside its diagram and runs on to the next column and page, as any long note does.
- **Scope: `core/assets/chapters.typ:begin`.** At two columns, the title in the float through
  `referring`, and `beside` after it.
- **Scope: `core/assets/template.typ`.** `abstract` with a note answers one `metadata` that holds
  its float and its notes. The end of `template` sets the float, the keywords if they follow, then
  `beside`. **It looks at the document's own children and inside none of them**, as `chaptered`
  does. The notes come after the keywords because a long note before a later float is set twice.
- **No shape is refused.** `referring` knows a run of text, bold, slanted and struck text, and
  stops with an `assert` at anything else. Nothing reaches it: a caption and a title are one
  paragraph or one line, an abstract holds paragraphs alone and refuses the rest with the line, and
  markdown makes no link of text that holds a note.
- **Unchanged:** `core/src/emit.rs`, `book.typ`, `novel.typ`, `thesis.typ`, every other rule on
  notes, and every float without a note but for `top` and, for a wide diagram, the waiting. A
  diagram whose note is first cited in the text has none of its own, and is one of those.

- **Known costs.**
  - A diagram that waits is on the page after its place in the text, as any float may be. Where its
    note is cited again on the page it left, the number there is the later one. Two that wait stand
    at the head of two pages, where now and then one page had held both: 1 of 156 documents made to
    find it.
  - A note longer than the room beside its diagram runs on, and the next note of the same diagram
    begins after its end. Where the first alone fills the page, that is a page later.
  - An abstract that leaves no room for a note: 52 to 54 lines under a title and an author, and one
    that is itself longer than a page. Its note keeps the number 1, which is that of its mark, and
    stands on the next page, after a 2.
  - A `#` inside one of these notes prints now, so it is in the bookmarks, and in the chapter looks
    it takes a number and a line on the contents page, as Phase 24 says of every other.

- **Predictions**, measured on 2026-12-31 on a copy of `66e80f4` with Phases 24 and 25 and the rule
  as first drafted. With the rule as its review left it, 2 was run again on 2027-01-01 and holds.

  1. **No golden and no fixture is edited**, and no source the emitter writes changes. The whole
     suite, run on the prototype of Phases 24 to 27, fails in two tests and no other:
     `a_heading_inside_a_footnote_definition_withdraws_the_anchors`, which Phase 24 turns round, and
     `novel_and_thesis_are_drawn_to_the_values`, whose rows Phase 25 moves.
  2. **Of the 173 runs of Phase 23's case (6) none changes**, byte for byte. All their diagrams
     stand in documents of one column. So the rule on the head of the page is held by the
     repository's six documents with diagrams **at two columns in each look**, 30 runs. Twelve
     change, no page count does, and every other page is the old one:

     | Document | Look | The top of the wide diagram, in pt |
     | --- | --- | --- |
     | `samples/diagrams.md` | `press-release` | page 2: 391.9 to 85.0 |
     | | `novel` | page 5: 377.8 to 231.5; page 8: 396.8 to 231.5 |
     | | `thesis` | page 5: 377.8 to 220.0; page 8: 396.8 to 220.0 |
     | `samples/showcase/showcase.md` | `article` | page 4: 660.9 to 70.9 |
     | | `press-release` | page 5: 651.9 to 85.0 |
     | | `novel`, `thesis` | page 10: 643.8 to 99.2 |
     | `tests/fixtures/diagrams.md` | `article` | page 1: 739.5 to 385.1 |
     | | `press-release` | page 1: 481.3 to 201.8; 725.6 to 446.1 |
     | | `book` | page 2: 514.9 to 282.3 |
     | | `novel` | page 2: 456.5 to 289.9; 514.9 to 348.4 |
     | | `thesis` | page 2: 514.9 to 336.8 |

     The head of a page is under what else floats there: a title, a chapter's opening, an earlier
     diagram. The text on those pages moves by what the diagram gave up or took.
  3. Baselines in pt from the top, at two columns, for notes of one line. *Before* and *after* are
     notes of the text on the same page and in the same column:

     | The note of | Before | It | After |
     | --- | --- | --- | --- |
     | an abstract, `article`, one column too | | 760.43 | 771.02 |
     | a chapter's title, the chapter looks | | 731.02 | 742.68 |
     | a wide diagram, `article` | 749.84 | 760.43 | 771.02 |
     | a wide diagram, `press-release` | 733.55 | 745.20 | 756.85 |
     | a wide diagram, the chapter looks | 719.37 | 731.02 | 742.68 |
  4. **The numbers.** `D(a, 0)` with a paragraph `First[^n8].` before the *a* lines has 1 and 2 at
     the foot of page 1 and 3 at the foot of page 2, all three in the last line of their list:
     771.02 in `article`, 756.85 in `press-release`, 742.68 in the chapter looks. That is so where
     the diagram waits, *a* = 94, 74, 68, 59 and 60 in `article`, `press-release`, `book`, `novel`
     and `thesis`, and where it does not fit, *a* = 98, 76, 70, 61 and 63. The bookmarks, the
     anchors and the contents page do not change, since none of them has a note's number.
  5. **Time**, a release build, the best of five: 31 pages with 300 notes 0.375s before and 0.372s
     after, with a note in the abstract too 0.388s and 0.400s; nine pages with ten wide diagrams
     0.197s and 0.196s, each with a note 0.209s and 0.223s. The numbers alone, without them and
     with them, with 300 notes of the text: 31 pages and no wide diagram with a note, 0.21s and
     0.21s; 16 pages and one, 0.12s and 0.13s; 17 pages and ten, 0.21s and 0.24s.

- **Exit gate:** six cases. (1) to (5) are in `core/src/page_tests.rs`, **in all five looks where
  no look is named, read from the compiled page**: each note's words, once and whole, its number,
  its page and its place, the same number and page at its mark, the numbers in the order of the
  pages and on one page of the source, and every list running upwards.

  **The wide diagram** is `flowchart LR` with six boxes in a row, *Read the long input*, *Parse the
  long input*, *Walk over the events*, *Emit the source text*, *Compile the document*, *Write the
  file out*; *higher by r* adds r lines `A --> X0[Step number 0] --> F` and so on. **The document
  D(a, r)** has two columns, no title, `# One`, a paragraph of *a* lines *Body words.* with a hard
  break after each but the last, the diagram with the caption `: Cap[^n1] {#fig:d}`, a paragraph
  `After[^n9].` and one of 30 more such lines. The text of `[^nk]` is *Note k.*, and with *n* words
  *w1*, *w2* to *wn* come after it.

  (1) **Every place**, one and two columns: the first table, and the whole list of what is right
  today, held mark for mark: the text, `##` and deeper, bold, lists, tasks, quotes, a table's head
  and cells, the captions of a table, an image, a listing, a group and a diagram in its column. And
  prediction 3.

  (2) **The shapes of a note**, in the abstract, a chapter's title and a wide diagram: two in one
  float, with and without a word between; inside bold, slanted and struck text; 300 words; two
  paragraphs, `spaced` and `indented`; code, a formula, an image and a citation; a named equation
  and a named table that the text points at; `# Inside`; cited again in the text; **first cited in
  the text and then in the float**, which an abstract cannot have and a title has from the second
  chapter on. Keywords over and under the abstract, with a note of 1,500 words
  too.

  (3) **The two never part.** Every note's text begins on the page of its mark, and a diagram's is
  that of the diagram. **No warning from Typst in any, and every diagram is on the page named
  here**, so that none waits without need. In all five looks where none is named:
  - `D(a, 0)`, with a note of one line and one of 60 words: *a* = 97 and 98 in `article`, 76 and 77
    in `press-release`, 70 and 71 in `book`, 61 and 62 in `novel`, 63 and 64 in `thesis`. The
    diagram is on page 2, and on page 1 only at the first of the pair in `press-release`, `book` and
    `novel` with the note of one line. **At the second of each pair, with the note of one line, page
    1 is, to 0.1pt, page 1 of the same document without the diagram and its note**: the text fills
    the page.
  - The same at the second of each pair, **with nothing after the diagram, and with `# Two` and
    `After[^n9].`** in place of what follows it: the last thing in the document and in a chapter.
    Page 2.
  - `D(a, 16)` in `article`, *a* = 30, 41 and 52: a diagram of more than half a page. Page 2.
  - In `article`, with an **SVG** of 200 by 220 user units, 150pt by 165pt on the page, with the
    caption `: Image words.` after the *a* lines and *b* lines after it: *a* = 36, *b* = 35, 40 and
    45, *r* = 0; and *a* = 18, *b* = 16 to 19, *r* = 9. Page 2.
  - **At the limit**: `D(5, 24)` in `article` and, with a note of 20 words, `D(5, 23)` in `article`
    and the three chapter looks. Each stays in its column.
  - **A note that runs on**: `D(a, 0)` with one of 60 words, *a* = 95, 74, 68, 59 and 61 in the
    order of the looks above. The diagram stays on page 1.
  - **Two notes in one diagram**, the same with `: Cap[^n1] and[^n2] {#fig:d}`, the first of 60
    words: all three on page 2.
  - **The list in order**: `D(a, 0)` with that caption, and straight under it a second diagram, *r*
    = 0, without a note. *a* = 45 in `article` with 40 words in the first note, and with 30 words
    *a* = 33 in `book`, 28 in `novel` and 29 in `thesis`. All on page 1, 1 over 2 over 3.
  - **Two diagrams**: `D(40, 14)`, then nine lines and a diagram higher by 8, before `After`. The
    second once with a note and once without. Pages 2 and 3.
  - **A chapter's title with a note**, `# One[^n1]`, and straight under it a diagram without one,
    higher by 21 and 22 in `book` and by 19 in `novel` and `thesis`. Page 2.
  - **Chapters that count their figures**: `book`, `figures: sectioned`, the two diagrams of `D(40,
    14)` and nine lines as above, the second without a note, then `# Two`, a diagram, nine lines, a
    diagram, both *r* = 0 and without a note, and `After`. Pages 2, 3, 4 and 4.
  - **Three diagrams**, *r* = 0, each with a note, after *a* lines, the first of each pair, and nine
    lines after each. All on page 2 in `article` and `thesis`, on 1, 2 and 2 in the others. Nothing
    follows the last nine lines.
  - **Twenty-four**, each with a note: for *k* from 0 to 23, `2 + (5k mod 13)` lines and a diagram
    higher by `4 · (4k mod 5)`. The first and the last stand on pages 1 and 14 in `article` and
    `press-release`, 1 and 18 in `book`, 1 and 17 in `novel` and `thesis`, and the twelfth on 7, 7,
    8, 9 and 9. Nothing follows the last.

  **And the numbers follow the pages**: prediction 4, **once for a diagram that waits and once for
  one that does not fit**, in each look. At *a* = 45 in `article` the diagram stands above *First*
  on the same page, and its note is 2. In `article` and in `novel`, a document with a note in the
  abstract or in the chapter's title, two in one diagram, one in a second that goes to a later page,
  and notes of the text between them, two of them cited again after it. Sixteen diagrams in one
  document with notes of the text between them, so that numbers pass from 9 to 10 where they change.

  (4) **The head of the page.** `D(a, 0)` without the note in the caption, *a* = 20, 45, 60, 75 and
  90, and the same with that note first cited in the text: nothing stands above the diagram but a
  title or a chapter's opening, and no mark of the page under a note. The build before has the
  diagram at the foot in `article` at 60, 75 and 90.

  (5) **What is not the note does not move.** The documents of (1) with and without the note: every
  mark above the foot is the same, but a centred or flush-right line by the width of the number.
  **A text with every construct in it**, `samples/showcase/showcase.md`, and a plain table, a list,
  a task list and a quote under an abstract, each with and without a note in that abstract, at one
  and two columns: the same words, and the note's. The anchors of Phase 24's case (4) again, now
  with the text printed, and in a chapter's title at two columns. Every number links to the page of
  its text.

  (6) **The rest does not move.** The build after Phase 25 against the build after this phase, in
  two target directories, by a script that is run once and does not stay: the 173 runs, all equal,
  and the 30 of prediction 2. By a script too, 2,000 documents of two diagrams: 10 and 40 lines, a
  diagram higher by 0 to 18 with a note, nine lines, and one higher by 0 to 18 with a note and
  without, both in steps of 2, in all five looks. No note parted, no warning. By the same script,
  `D(a, 0)` with every *a* over a page in all five looks, with nothing, a heading and a table before
  the diagram and a note of one line and of 60 words: 1,356 documents, no note parted. `git diff`
  names no `frontmatter.rs`, and no `pub` line of `lib.rs` changes: **the frontmatter keys and the
  public API are unchanged.** In `emit.rs` one comment changes and no code.

  **What it costs in `cargo test`.** The library's own tests take 31 seconds there on eight cores.
  With the documents of Phases 24 to 27 beside them, 1,827 made for the gates, spread over 16
  `#[test]` functions, they take 63. In a single function the same work is 240 seconds, one after
  another. So this phase's are spread too, one function for each case at least, and **whatever
  sweeps every *a*, every height or the 173 runs is the script's of case (6)** and never the
  suite's.

  **The wrong fixes, and the case that catches each.** All were built into the prototype and
  run.

  | The wrong fix | Caught by |
  | --- | --- |
  | The note left inside the float | (1); (2), at the named equation |
  | The abstract and the diagram alone | (1), at a chapter's title |
  | The notes before the diagram | (3), a page early |
  | No waiting | (3), a page late |
  | Waiting only while the last pass saw them part | (3), Typst's warning |
  | Waiting without the space taken and given back | (3), at every *a* |
  | The space taken and not given back | (3), at page 1 without the diagram |
  | Waiting without the height | (3), at *a* = 18 and at two diagrams |
  | A height of a little over half a page | (3), at the twenty-four, in the chapter looks |
  | No float of 0.001pt | (3), at `D(a, 16)`, *a* = 18 and two diagrams |
  | No limit on the diagram's height | (3), at `D(5, 24)` |
  | A limit of 2em to 5em | (3), at `D(5, 23)` |
  | The place of the note read, and not of its text | (3), at two notes, two diagrams and the twenty-four |
  | The first note of a diagram alone | (3), at two notes |
  | All notes of a diagram in one place | (3), at the list in order |
  | The notes of every float read, those after the diagram too | (3), at three diagrams and the twenty-four |
  | The mark at the end of the note's text | (3), at the note that runs on |
  | Diagrams told apart by the number of their figure | (3), at the chapters that count, three diagrams and the twenty-four |
  | Only a diagram with a note waits | (3), at two diagrams and at the chapter's title |
  | The number of a note not hidden beside the float | (5), the text under it moves |
  | The notes in the flow and not in a float of no size | (3), a page early |
  | `top` only for a diagram with a note | (4) |
  | The numbers in the order of the source | (3), 1 and 3 on page 1, at both |
  | The numbers by page only where a diagram waits | (3), 1 and 3 on page 1, where it does not fit |
  | The abstract's notes before the keywords | (2), 1,500 words, most of them twice |
  | The document taken apart wherever something has children | (5), a plain table loses its header row |

- **Close-out.** `README.md`:
  - under "Footnotes", that a note in the abstract or in a chapter's title stands at the foot of the
    first column, and a wide diagram's at the foot of a column of its page. *"They run in the
    order the notes appear on the page"* stays, and is true of these too;
  - under diagrams, *"a captioned diagram floats across the whole page"*: at the head of a page;
  - under "Styling", `notes.typ` beside `chapters.typ`, as no look.

  `rules/pipeline.md` is at its cap, so **`max_lines` moves to the measured count**, and `sources`
  gains `core/assets/notes.typ`. These sentences stop being true or whole:
  - *"the emitter writes no numbers: Typst numbers footnotes in placement order"*: the emitter writes
    none still; Typst numbers in the order of the source, and the look by page;
  - *"a captioned diagram floats across the page (`placement: auto, scope: "parent"`)"*: `top`;
  - *"in two columns inside a float over both"*, of a chapter's opening, and *"the article look
    floats each"*, of the abstract: the notes stand beside it;
  - *"A footnote gets no rule"*: it has one, for its number; and *"at the foot of the column that
    holds the reference"*: three places where the reference is over both columns;
  - *"every bundled template, the file the chapter looks share"* and *"The prelude and
    `chapters.typ` are bound beside the looks"*, under "The world": one more file.

  The comments: over `abstract`, *"The three floats stack in source order"*, and over `diagram`,
  rule 3, in the three files; over `begin`; over `TypstWorld` and `CHAPTERS` in `lib.rs`; and
  *"placement order"* at the footnote arm of `emit.rs`, which is the one line this phase may change
  there.

  **Letur:** nothing to change. It takes the looks with the release. **Commit plan: two commits,
  one push**: `fix(mpdf-001)` with the README, then `spec(mpdf-001)`.

- **Not in this phase.** A note that breaks over a column's end, with a wide diagram after it in the
  same column, prints a part of its text twice. It is the same loop in Typst, it loses nothing and
  it is older than this phase. A note of three lines is enough: 31 of 204 documents made to find it,
  before this phase and after. A wide diagram's own note does it where a second wide diagram
  follows, three of 1,176. And a note in a heading that does not float can begin on a page before
  its number, or stand over the note of a diagram in the list, today and after. So can a short note
  of the text, where the next page begins with a wide diagram: three of 240 documents, and the build
  before shows it under a diagram without a note. A short note of the text can also begin on the
  page after its number, where a long note of a diagram fills the foot. Its number is that of its
  mark. Where a note prints a part twice, and now and then where pages are packed with diagrams, a
  note can stand over the longer one before it in the list, because Typst sets what fits while the
  other waits: 6 of 20 documents of sixty diagrams, none of 3,000 of two. Nothing is lost in any of
  these, and every number is right.

### Phase 27 — a number that begins bold text

*Produces the observable: yes — words that break out of their line today stand in it, as the
author wrote them.*

**Drafted 2026-12-31**, at the author's request, for the same release as Phases 24 to 26 and after
them. It settles OQ-18.

- **Step 0.** No: *"every special character is escaped"* is Phase 2's, and this is a place it did
  not reach. **Step 2.** The escape rule is this spec's, so the phase stands here.

**The fault.** `**1. One** two` prints *1. One*, and *two* on a line of its own; `Text *3. x* end.`
takes three lines. There is no error. It is in bold, slanted and struck text that begins with
digits, a full stop and a space or a line break, in every look, and in every place that holds such
text: a paragraph, a heading, a list, a task, a cell, a caption, a quote, a note, an abstract. In a
chapter's title the contents page and the line at the top are wrong with it. **A keyword is one more
place**, after the first: `alpha; 1. One; 2026. Two` prints its numbers on lines of their own. **A
space before the number changes nothing**, and it hides one that is right without it: a link's text,
`[ 1. One](https://a.b) two`, and a caption with two spaces after the colon, `:  1. One`.

**The cause.** The source is `#strong[1. One] two`. To Typst a `[` begins a line, and a number and a
full stop there begin a numbered list. `core/src/emit.rs:line_is_all_digits` looks back to the last
newline alone, and a space there ends its search, where Typst skips it.

**The rule.** A line begins where the buffer begins, after a newline, **or after a `[` the emitter
wrote**. From there **any spaces and tabs**, then digits to a full stop, and the full stop is `\.`.
An author's own bracket is `\[` in the buffer, so the two are never confused, and nothing new is
kept on the walk. What reaches the buffer without the escape never leaves a bare `[` before text:
code ends in `)`, a formula in `$`, a citation and a reference in `)`, and a link's address and an
image's words are strings that a `)` closes. A link's text, a note, a cell, an item and a caption
each begin a buffer of their own. A caption and a keyword lose the spaces at their ends later, so
the number stands straight after the `[` there.

- **Scope, `core/src/emit.rs` alone.** `line_is_all_digits` asks for that `[` too, and passes over
  spaces and tabs before the digits. Where a bracket is written *after* its words, the `\` goes in
  with the bracket, through one small function, `number_stop`, which says where the full stop stands
  and passes over them too. Two places do that: the block around a heading, where it takes the place
  of what Phase 24 wrote for the same purpose, and `core/src/emit.rs:close_keywords`.
- **Two rules, not three (decision, recorded).** Phase 24's number that begins a heading's block and
  this one are the same rule: a bracket begins a line. Phase 23's is another: what follows the *end*
  of a call, where Typst still reads code. They never meet, since one looks at a `[` and the other
  at a `]` or a `)`.
- **`1.5` gains the `\` too (decision, recorded).** The rule at a newline has always written `1\.5`,
  because the full stop is written before the next character is known. One rule is worth a `\`
  that no page shows.

- **Predictions**, measured on 2026-12-31 on the copy of Phase 26.

  1. **No golden, no fixture and no README line changes**, and no page. **One source does**:
     `samples/showcase/showcase.md` has `*1.1*`, and its source reads `#emph[1\.1]`. Of the 173 runs
     every PDF is equal, byte for byte.
  2. Documents made by a script for this phase, in five looks and the places named above: 1,353 with
     the fault all have their words in one line after it, and 1,134 with a form that is right today
     have the same PDF, byte for byte. Of 3,105 more, with no space, one, two, `&#32;` or `&#9;`
     before the number, 1,530 are wrong while spaces are not passed over, and none with the rule as
     it stands (measured on 2027-01-01).
  3. `alpha; 1. One; 2026. Two` is one line in every look, where it was four. The source is
     `#keywords(([alpha], [1\. One], [2026\. Two]))`.

- **Exit gate:** four cases, (1) and (2) read from the compiled page in all five looks.

  (1) **The words stay in their line**, against the same text with `1)` in the place of `1.`: as
  many lines, at the same heights to 0.05pt, and the same words in each, but for that mark. Not the
  places across, since `)` is wider. In a paragraph: `**1. One** two`, the same slanted and struck,
  `In **2026. A year** it was`, `a **1. One** b *2. Two* c`, `**1.` with a plain line break after
  it, and `**1. One [two](https://a.b)** x`. **Bold in slanted text** and the other way round, and
  all three at once. **A number in pieces**: `**1&#46; One**`, `**&#49;. One**` and
  `**1.&#32;One**`. Bold inside a link. **A space first**: `[ 1. One](https://a.b) two`, `**[ 1.
  One](https://a.b)** two`, `**&#32;1. One** two`, `**&#9;1. One** two`, `&#32;1. One two` on the
  second line of a paragraph, and `:  1. One two` under a table and under a listing. Then `**1.
  One** two`, the same slanted, and `**1&#46; One** two` in **every place** the fault names, and in
  a heading with a note. In a chapter's title, on the contents page and in the line at the top too,
  and the note once.

  (2) **Keywords**: `alpha; 1. One; 2026. Two`, in one line, with the look's own mark between them.
  `1\. One; b` is right today and keeps its source, with one `\` and not two. Without the author's
  `\` it is a list to markdown, and stays the error it is.

  (3) **What is right today stays**, by the source, as literals in `emit.rs`. *Unchanged to the
  byte:* bold that begins with `1)`, `-`, `+`, `=`, `/`, a letter, code or a formula; a number later
  in the bold text, `**One 2. two**`; one after the bold, `**One**1. two`, which is Phase 23's; the
  author's bracket, `\[1. One\]`, `x \[2020. y\]` and `**\[1. One\]**`; `\[ 1. One\]`, and `x 1.
  One` with no bold; code before the number, `` **`x`1. One** ``. *With one `\` more and the same
  page:* `**1.5 One**`, `**1.One**`, `**0.5.0**` and `**1.** two`. *And one in a heading with a
  note:* `## &#32;1. One two[^n]` is `== #[ 1\. One two#footnote[Note.]<fn-1>]`. Every literal of
  Phase 24 for a number that begins a heading holds as it is.

  (4) **The rest does not move**: the build after Phase 26 against the build after this phase, by a
  script that is run once and does not stay, over the 173 runs. `git diff` names `emit.rs`,
  `page_tests.rs` and documentation, and no `pub` line changes: **the frontmatter keys and the
  public API are unchanged.**

  **What it costs in `cargo test`.** 476 documents made for these cases took 12 seconds there, one
  after another, and are spread over several `#[test]` functions as Phase 26's are. With the gates
  of Phases 24 to 26 beside them, spread over 16 functions, the library's tests take 63 seconds on
  eight cores, and 31 without.

  | The wrong fix | Caught by |
  | --- | --- |
  | Bold alone | (1), at the slanted and the struck text |
  | The start of the paragraph alone | (1), at `In **2026. A year** it was` |
  | The full stop and the space sought in one piece of text | (1), at the number in pieces |
  | The heading alone, as Phase 24 has it | (1), in a paragraph |
  | Any `[`, the author's too | (3), at `\[1. One\]` |
  | After a `]` too | (3), at `**One**1. two` |
  | Every number and full stop | (3), at `**One 2. two**` and `x 1. One` |
  | The keywords forgotten | (2) |
  | Spaces not passed over | (1), at a space first |
  | Spaces passed over in `line_is_all_digits` alone | (3), at the heading with a note |
  | Spaces passed over as far as the author's `[` | (3), at `\[ 1. One\]` |

- **Close-out.** `README.md`: none needed. It does not speak of the fault, and what it says of
  escaping is true now where it was not. `rules/pipeline.md`, where **`max_lines` moves to the
  measured count**:
  - *"A `.` is escaped when every character before it on the output line is a digit"*: or every one
    back to a `[` the emitter wrote, with spaces and tabs before them passed over;
  - *"two inserts excepted"* and *"One insert is the equation label's"*, as Phase 24 leaves them:
    that phase's insert for a number is now `number_stop`'s;
  - *"no escape runs there at all"*, of the keywords: one does now, for a number that begins one.

  The comments: over `line_is_all_digits`, *"since the last newline"* over `escape_into`, at the
  block of a heading, and *"No escape runs here at all"* over `close_keywords`. **OQ-18 is resolved
  here. Letur:** nothing to change. **Commit plan: two commits, one push**: `fix(mpdf-001)`, then
  `spec(mpdf-001)`. **The release follows this phase**, for the four.

- **Not in this phase.** A line separator, a form feed or a carriage return written as an entity
  before the number, `**&#8232;1. One** two`: Typst begins a new line there. Each is older than this
  phase, outside bold too, and none can be typed by accident. `&nbsp;` is safe.


<!--
The review record is a sibling file, not a section: it lives at
specs/reviews/mpdf-001.md, append-only, one heading per round. See §7 of the
methodology.
-->
