---
title: pipeline
sources:
  - core/src/lib.rs
  - core/src/emit.rs
  - core/src/sections.rs
  - core/src/frontmatter.rs
  - core/src/bibliography.rs
  - core/src/math.rs
  - core/src/diagram.rs
  - core/assets/math.typ
  - core/assets/template.typ
  - core/assets/press-release.typ
  - core/assets/book.typ
  - core/assets/novel.typ
  - core/assets/thesis.typ
  - core/assets/chapters.typ
  - cli/src/main.rs
covers: >
  the markdown-to-PDF pipeline: the supported dialect, the frontmatter schema, the
  escape rule, the rejection rule, the two walks footnotes need, the three asset
  channels, the marker a master names a section with, the join that makes several
  files one stream and the map that translates a line of it back, the directory a
  section's own images resolve against, the URL an image may name in place of a file and
  the name the source asks for it by, the location
  every message carries, the caption that makes an image, a table or a code block a figure and
  the splice that attaches it, the `:::` group that makes several of them one figure,
  the two words on an opener the dialect reads, the abstract one opens and the keywords
  the other does,
  the name a caption or a display equation declares and
  the reference that points at it, the citation the broken-link callback claims and the
  scheme its marks follow, the reference list it earns and the four ways the bibliography
  channel refuses,
  the extension table the crate re-exports and why,
  the LaTeX subset a formula may hold and the prelude
  it compiles against, the diagram a `mermaid` fence becomes and the rule that sizes it,
  the bundled looks and the call contract they meet, the equation numbering
  the author asks for and the look formats, the figure numbering a document may
  section by, the depth a document numbers its headings to, what sets its paragraphs
  apart, the contents page a document in chapters may ask for, the several authors one
  key carries and the affiliation each of their markers points at, the heading anchors a
  compile reports,
  the Typst world and its bundled fonts, the CLI contract, and the fetch the CLI makes when
  asked and the guards it keeps
max_lines: 1623
generated: 2026-09-04
---

# Pipeline

Markdown in, PDF out, in three steps. `pulldown-cmark` parses;
`core/src/emit.rs:collect_definitions` and `core/src/emit.rs:emit` walk the event stream
and write Typst markup; the embedded Typst compiler produces the PDF.
`core/src/lib.rs:md_to_typst` returns the source. `core/src/lib.rs:md_to_pdf` takes the
markdown and a slice of `core/src/lib.rs:Asset` — one image file each, named by the path
the markdown wrote — and returns the bytes; `core/src/lib.rs:image_paths` is the shopping
list that names those files, in the order a reader meets them, which puts an image inside
a footnote definition at the first reference to that footnote. An image named by an `http`
or `https` URL is on it as written, and `core/src/lib.rs:ImageRef::is_url` says so: its
bytes are the caller's to supply under the URL, or not, which is `Error::UnfetchedImage`.
`core/src/lib.rs:bibliography_path` is the shopping list's second half — the one file a
document names in its frontmatter rather than in its body, with the line it was named on.
`core/src/lib.rs:section_paths` is its third — every markdown file a master names, in the
order it names them — and it runs *first*, because the other two can only answer about a
document that has already been assembled out of them.
`core/src/lib.rs:md_to_pdf_with_anchors` returns those same bytes and, beside them, the
page each heading landed on. `core/src/lib.rs:md_to_html` returns the same parse written
as HTML. None of the seven touches
the filesystem, the clock, or the network; `cli/src/main.rs` does all file I/O and all
terminal output, the image files, the bibliography and the sections included.

**`md_to_typst`, `image_paths` and `bibliography_path` each take the sections beside the
markdown**, because a document written in several files is not one document until they
are joined in. `md_to_pdf` and `md_to_pdf_with_anchors` take them in the same `Asset`
slice as the images and the bibliography and ignore an asset the document never names.
`md_to_html` takes none, and is the one entry point a master is not fully answered by.
`core/src/emit.rs:IMAGE_EXTENSIONS` is the first of the crate's two non-function exports,
reaching a caller through the first `pub use` `lib.rs` has ever carried rather than by
moving, so the table stays beside `check_image`, the refusal it decides. It is public
because a caller listing the files a document *could* draw — the desktop app's file
panel — must read this
list rather than keep one of its own, which would drift and make a legal `.jpg` invisible
to the window that would compile it. The second is
`core/src/lib.rs:FONT_LICENSES`, a `&[(&str, &str)]` pairing `OFL.txt` and
`GUST-FONT-LICENSE.txt` with their text, `include_str!` beside the `include_bytes!` block
that embeds the faces they cover. It is public because the front end cannot reach those
files: a published `md2pdf-cli` archive holds no part of this crate, so an `include_str!`
into `core/assets/fonts/` resolves in a checkout and fails on the registry.

**`md_to_pdf` is a wrapper over `md_to_pdf_with_anchors`**, not a second route to the
same bytes — two paths over one input that could disagree eventually do — so a caller
wanting only the PDF pays nothing for the anchors and gets byte-identical output.

**`md_to_html` is not a second pipeline.** It hands `core/src/emit.rs:parser`' event
stream to `pulldown_cmark::html::push_html` instead of to the emitter, so it reads no
assets, returns no `Result` — the parse it runs cannot fail — and nothing on `md_to_pdf`'s
path calls it. It lives in this crate because the column it writes is only telling the
truth if both halves come out of one parse with one set of options and one callback, and
`parser` is `pub(crate)`. **The reader left with the page**: `mpdf-011` Phase 2 sent the
demo to Letur, so that column is Letur's own, generated there by
`app/tests/page_examples_test.rs`, and nothing in this repository calls this export —
`mpdf-011` OQ-7 holds what that costs. A `[@key]` renders in it as an ordinary link,
`<a href="@k">@k</a>`, which is what a writer with no notion of citations makes of one.

## The dialect

Twenty-eight things are supported: headings at levels 1–6, paragraph text, soft breaks,
emphasis, strong emphasis, strikethrough, inline code, math in both its forms, hard line
breaks, thematic breaks, links, cross-references, citations, include markers, images,
captions, figure groups, abstracts, keywords, bullet lists, task lists, ordered lists, code
blocks, diagrams, block quotes,
pipe tables, footnotes, and a leading YAML frontmatter block. Heading levels map to Typst
headings of the same level.

A task list crosses as one call per list, `#checklist(tight: …, (checked: …, body: […]), …)`,
and the look draws the box where the bullet was. One call per list and not one per item,
because Typst's `list` sets its marker per list: only a function that sees the whole list can
put a box in the bullet's place. `core/src/emit.rs:ListFrame` records each item's marker
rather than writing it, and `tight` is the plain arm's `loose`, negated. Two shapes are
refused where they stand: `task list marker in an ordered list`, at the marker, because the
number and the box both claim the place in front of the item; and `list mixing task items
and plain items`, at the first item whose kind differs from the first item's.

The inline constructs reach Typst as function calls, not as its own markup.
`#emph[…]` and `#strong[…]`, because Typst's `_…_` and `*…*` are word-boundary sensitive
while CommonMark permits intraword emphasis, so `foo*bar*baz` would either keep literal
underscores or fail to compile. `#strike[…]` because Typst has no markup form for a strike
at all; `Options::ENABLE_STRIKETHROUGH` parses one, and a delimiter run of one tilde counts
as well as one of two, so `~struck~` strikes as `~~struck~~` does. Inline code is
`#raw("…")`, its content a string literal through `core/src/emit.rs:typst_string`. A hard
break is a `\` before a newline; the same `\` before text is an escape sequence instead. A
thematic break calls `divider`, which every look exports and whose look the emitter decides
nothing about.

**A heading that holds a line break or a note's first reference is a content block**:
`= #[One#footnote[Note.]<fn-1> two]`. Typst ends a heading at a line's end and at a label, and
nothing inside a block ends the heading around it. Every other heading is `= ` and its words.
`core/src/emit.rs:Walk` has `heading`, where the open heading's words begin and whether it holds
one of the two; `core/src/emit.rs:hold` marks it, and the heading's end writes the block. A
break inside bold or a link marks it too. A plain break is a space on the page and a hard one
begins a second line.

A link is `#link("…")[…]`. The inline, reference and autolink forms all arrive as one
`Tag::Link` with the destination already resolved, so one arm serves them all; an
unresolved reference produces no link event at all and stays literal text. The URL goes
through `typst_string`, so a `#` in a destination survives, and the text keeps the markup
escape, which is what stops Typst reading an autolink's own text as a second link. An
email autolink's destination is the bare address, because pulldown-cmark leaves the scheme
to the renderer, so the emitter prepends `mailto:`.

Two link shapes are not links. `[](#name)` — **no text at all**, and a destination that is
`#` followed by a name — is a cross-reference, and the section below holds it. `[@key]` is
a citation, which is not a link event at all until a callback makes it one; the citation
section holds that. Every link
that carries text is untouched whatever its destination, `[Introduction](#introduction)`
included, which is what keeps the ordinary anchor idiom meaning what it always meant.
Whether a link's text is empty is knowable only at its end event, so the start arm parks
the destination in `Walk.link` and opens a frame on the buffer stack the way a table cell
does, and `Event::End(TagEnd::Link)` writes either the reference or the call the start arm
used to write.

An image is `#image(…)`, `#box(image(…))` or `#figure(image(…), caption: […])`; the two
sections below hold the whole subject, the caption's own section covering a table and a
code block with it.

Lists become `- ` and `N. ` items, every ordered item carrying its own number, so a start
other than 1 needs no mechanism of its own. A code block becomes
`#raw(block: true, lang: …)` — or `#figure(raw(…), caption: […])` where a caption follows
it — the tag the first word of the fence's info string and absent
for an indented block, and a fence tagged exactly `mermaid` the one exception, a diagram
(`## Diagrams`); one trailing newline is stripped, because pulldown-cmark reports the
final line's terminator as part of the content and a literal that kept it would typeset a
phantom empty line. A block quote becomes `#quote(block: true)[…]`. Neither lists nor
quotes get a template rule: the Typst defaults stand.

Tightness passes through structurally. pulldown-cmark wraps a loose list's item content in
paragraph events, and Typst derives `tight` from the blank lines between items and lets no
`set` rule override it, so the emitter writes adjacent items for one and separated items for
the other, and owns nothing about the spacing. Nesting is by indentation, which
`core/src/emit.rs:prefixed` applies. A list item and a block quote each open a buffer in a
stack and indent it as they close, so nothing is ever indented while it is written — which
keeps `core/src/emit.rs:line_is_all_digits` reading an un-indented line, and is why a code
block, one markup line holding a string literal, survives the indentation around it.

A table becomes `#table(columns: N, align: (…), table.header(…), …)`, or
`#figure(table(…), caption: […])` where a caption follows it, one markdown row to
one line. `Options::ENABLE_TABLES` is what parses it at all, a pipe table being GFM rather
than CommonMark. The column count is the alignment vector's length, which an integer
`columns` turns into that many auto-sized columns; `align` maps `None` to `auto` and is
omitted where the delimiter row set none. `table.header` repeats the header row across a
page break and carries the accessibility tagging. `core/src/emit.rs:TableFrame` holds the
one table a walk can be inside, since a GFM table never nests, and each cell opens a buffer
on the same stack, so the inline arms serve cell content unchanged. The emitter counts no
cells: pulldown-cmark pads a short row and drops the excess, following GFM, so the padding
arrives as the empty content block `[]`.

A footnote reference is `#footnote[…]<fn-N>` at its first use and `#footnote(<fn-N>)` at
every later one, Typst's own form for pointing at a footnote that already exists. A heading
that holds a first one is a content block, as above, or the label would land on it. `N`
counts labels by first use, and the emitter writes no numbers: Typst numbers footnotes in
placement order, which is the order GFM numbers them in. The user's label text never
reaches the output, because a markdown label may hold any character and a Typst label may
not. `Options::ENABLE_FOOTNOTES` is what parses one at all.

Both walks read `core/src/emit.rs:parser`, which is options and the broken-link callback
together — two walks of one stream that disagreed about the parse would disagree about
what the document says, and a citation inside a footnote definition would print literally
while the same text in the body cited.

Typst takes a footnote's content at the reference site while a markdown definition may
sit after the reference, so one document takes two walks.
`core/src/emit.rs:collect_definitions` enters the definition regions and nothing else,
each through the arms that already exist and a buffer on the same stack a list item uses;
`core/src/emit.rs:emit` then writes the document and skips those regions, with
`core/src/emit.rs:Notes` holding what the first walk found. Labels are matched under
Unicode case folding, through `core/src/emit.rs:Label`, because the parser keys its own
label map that way: `[^A]` cites `[^a]:`, and matching the raw spelling would miss on
valid input. A reference the parser cannot resolve produces no event at all and stays
literal text, so a dangling reference needs no error shape.

Four footnote shapes are errors, and `core/src/emit.rs:Notes::enter` reports them where
the definition sits: one no reference cites, which would reach no page; a second
definition for a label already defined, which would lose a body; a reference inside a
definition, which would need a recursive substitution with a cycle check; and a definition
inside a definition, for the same reason. The parser moves a definition indented straight under
another one out of it, so only one in a quote or a list arrives inside. The first walk records
that one too, with its outer region's error, because a reference to it may stand above the
region and the second walk looks it up there; and the outer region runs to its own end event,
so a reference below the inner definition cites nothing from outside. The first walk
never raises. A definition whose translation failed keeps that error, and the second walk
reports it at the region, so the first error in document order is still the one reported
and the frontmatter still wins over a construct error below it.

**Some errors do not keep their document position.** The two reference refusals below are
checked after the walk, because a reference may precede its declaration; the
missing-bibliography refusal is checked there too, because `collect_definitions` never
parses the frontmatter and a test inside the walk would refuse a citation in a footnote of
a document that names a bibliography perfectly well. Later still, the asset stage checks
what needs a file's bytes — a missing or mislabeled image, and the two citation refusals
the bibliography's own contents answer. The walk aborts at the first construct error, so a
document carrying a bad reference on line 3 and a raw HTML block on line 5 reports the
HTML. Every other error, in either walk's territory, still surfaces where it stands.

**Where the asset stage has several candidates, the earliest line is the error.**
`core/src/lib.rs:collect` gathers every refusal it can raise and answers with one, by
`min_by_key` over the line: a document with a missing image on line 3 and an absent
citation key on line 9 reports the image, because the later one would send the author past
the first thing that is wrong. One rule over every class it raises, not one per class. The
line it sorts on is the *joined* document's, which is document order however many files the
document was written in — the translation to a file and a line happens after, on the way
out.

**Every error the pipeline raises names a place, and a place is a
`core/src/lib.rs:Location`.** Ten of the thirteen `core/src/lib.rs:Error` variants carry
one; `Compile`, `PdfExport` and `Internal` do not. A location renders `at line 12` where it
carries no file, which is every message a single-file document produces, and
`in sections/method.md at line 4` where it carries one. **A source file is never quoted and
an asset path always is**, so `no image file supplied for 'fig.png' in sections/two.md at
line 3` reads once. `core/src/lib.rs:ImageRef`, `core/src/lib.rs:BibliographyRef`,
`core/src/lib.rs:SectionRef` and `core/src/lib.rs:Anchor` carry one apiece.

**An assemble-time refusal precedes every other**: nothing can be walked that could not be
joined, so a master carrying both a bad frontmatter key and a marker naming a file the
caller did not supply reports the missing section.

**Everything else is an error** — raw HTML.
`core/src/emit.rs:describe` names the construct, `Error::UnsupportedConstruct` carries
that name with the 1-based line, and the CLI prints it to stderr and exits 1. Nothing is
dropped or flattened silently. The caption, group and link refusals below carry the same
error with a name built where they stand rather than through `describe`, which names only
what the walk rejects wholesale.

Every arm of `describe` is reachable, which is a property rather than an accident: a name
refuses nothing until a parser option produces the event it names. One name remains, raw
HTML. A footnote reference is not among them: the walk handles every one, and none can reach
the alt capture, because a `[^1]` claims its own `]` and the image around it never forms —
`core/src/emit.rs:no_footnote_reference_arrives_inside_an_image` pins that over twenty-five
spellings. `describe` names no math arm and no task list arm:
`Options::ENABLE_MATH` and `Options::ENABLE_TASKLISTS` now bring constructs the walk
handles, and the sections above and below hold them. Typst has no checkbox element, which is
why a task list's box is drawn by the look rather than named by the emitter.

Three link shapes are errors too, and the link arm names them itself rather than through
`describe`. An empty destination, legal CommonMark, would reach Typst as `#link("")`,
whose compile error names neither construct nor line; the test is on the resolved
destination, so a reference definition with an empty destination is caught with it. A
non-empty link title is something neither `link` nor the PDF can carry, so passing the link
on would drop it. An empty title is not a title, and the link stays in-dialect. The third is
a link inside another, where a reader could not tell which address a click opens. Markdown
makes the outer brackets plain text around every inner link but an autolink, so `<https://…>`
or `<a@b.example>` inside a link's text is the one that arrives. It is `link inside a link` at
the address's own line, and `link inside a citation` where the outer one is `[@key …]`, since
the author wrote no link there. The test is `Walk.link` already holding a record when a link
starts, and it runs before the other two. An address in an image's alt text is no link, and stays.

## Several files

A document may be written as a master and the sections it names.
**The marker is a paragraph whose whole content is an empty-text link naming a markdown
file** — `[](sections/method.md)`. `mpdf-005` reserved the empty-text link on the rule that
the empty text is what makes it a reference, and claimed `#name` under it; this is the
second destination claimed under the same rule, and before it was claimed the shape emitted
`#link("…")[]`, a link with no content that typeset as nothing at all. A link carrying text
is untouched whatever its destination.

`core/src/emit.rs:includes` reads them, in a scan of its own rather than a branch inside
`core/src/emit.rs:step`: the walk only ever sees the joined document, where the master's
markers have already been replaced by what they named. **A marker must be a whole paragraph
at the top level, beginning its own line.** Depth is counted, so a lone link inside a block
quote, a list item or a footnote definition is not a marker — the join copies bytes over the
paragraph's range, and a chapter spliced inside a `> ` context would walk out of it. Every
link the scan declines stays the link it was.

`core/src/sections.rs:assemble` does the joining, and **the joining is never the caller's**,
because the map is built out of the boundaries the join creates. It splices each section's
text over its marker's paragraph and **pads the seam to a blank line on both sides**: a file
ending `Last line of part one.` concatenated straight onto one beginning `First line of part
two.` is *one* paragraph, the two sentences separated by a soft break, with nothing raised
and nothing on the page to see. It records a `Segment` per run — master, section, master —
and `core/src/sections.rs:Sources` resolves a joined line to a file and a line by one binary
search over them. **A document naming no section has a one-entry map**, so the translation is
the identity and every message is exactly what it was: a property of the arithmetic, not of a
branch. **The line itself comes from the same search:** `core/src/emit.rs:Lines` records where
every line break in a string falls, once per string, and an event's offset finds its line by
binary search over it, while the join keeps a running count as it pushes. A count from byte
zero per event is quadratic in the document, and the walk meets offsets out of order, so
neither a rescan nor a counter serves.

The emitter is handed one string, which is why **every document-wide mechanism crosses a file
boundary with nothing added for it**: the figure numbering, the cross-references, the footnote
two-walk and the citation namespace were all written against an event stream and none of them
can tell where the bytes came from.

**Only the master carries frontmatter**, which is what makes the title, the look, the column
count, the numbering scheme and the bibliography one set of answers. Four refusals, each
naming the section's own file: a section that opens with a `---` line, a section that is not
UTF-8 text and a section naming a section of its own are each `Error::UnsupportedConstruct`
with the construct named; a marker naming a file the caller did not supply is
`Error::MissingSection`, located at the master's own line. Nesting is refused by name;
`core/src/lib.rs:SectionRef`'s location therefore never carries a file.

**A section's neighbours are its own**: an image named inside `sections/method.md` means
`sections/figure.png`, so a chapter folder holding its own figures can be moved or shared
whole. `core/src/sections.rs:Sources::resolve` answers a joined line with its file's
directory, and §"Images and their files" holds the prefix that reads it.
`core/src/lib.rs:md_to_html` takes no sections, rendering a master's markers as empty links.

## Math

An inline `$…$` span becomes `$…$` of Typst markup: `core/src/math.rs:convert` scans the LaTeX,
`mitex::convert_math` converts it, and the result is written between the delimiters
**unescaped**, because it is markup by then — through `escape_into` a fraction would set as
letters. A display `$$…$$` span becomes `$ … $`, the same delimiters with whitespace inside
them, which is Typst's block equation: `typst::syntax::ast:Equation::block` tests for a space
after the opening delimiter and before the closing one. Both arms call `convert`, so the scan
is one mechanism, and the display one consults no position — `$$` is the author's own signal,
where an image has none and `write_image` infers a form from `Walk.para`. So the block is
written wherever the span sits, and a paragraph holding one is split by it — everywhere the
dialect carries a span at all, an abstract being the one place a display equation is refused
rather than written. How that block then sits is a look decision, reached over the Typst
element the way every look already reaches `raw` and `table.cell`; nothing about math is
exported. Numbering is the one part of it the author has a say in, and it crosses in the
frontmatter's `equations` key rather than as an export — the look still owns the format.

The scan runs on what the author wrote, ahead of the conversion, and refuses anything off
three closed lists in `core/src/math.rs` — `COMMANDS` (the Greek letters in both cases, the
relations, the operators, the set and logic commands, the large operators, the constants,
`\frac \sqrt \binom \left \right`, the accents, the font commands, the named operators),
`SYMBOLS` (`\\ \, \; \: \! \{ \} \% \& \_ \# \$`), and `ENVIRONMENTS`
(`matrix pmatrix bmatrix vmatrix cases aligned`, matched case-sensitively). An unescaped
`%` is refused too. `core/src/math.rs:walk` is the one traversal that finds them, which is
what lets a test read the fixture back through the same rule the refusal uses.
`Error::Math` carries the problem and the 1-based line: `math error at line 3: unsupported
command '\notacommand'`.

It reads the input rather than the converted output because the failures that matter are
invisible in that output. `\includegraphics` converts to an `#image` call for a path
`check_image` never saw; `\label` to the empty string; `\begin{itemize}` to markup-mode
list syntax Typst then reads as an operator; and `%` opens a LaTeX comment, so mitex drops
the rest of the line and the PDF shows truncated prose. `\%` is that one's one-character
exit. `\text` is off the list for a reason of its own: its argument reaches the page as
Typst markup, where `\text{= head}` sets a heading and `\text{a \alpha b}` sets the words
"a alpha b". `\$` is still the exit math leaves prose — the backslash suppresses the span,
and the dollar reaches the page as itself.

What mitex repairs is accepted rather than fixed. `$\frac{a}{$` converts to `frac(a ,zws )`
and sets a fraction with an empty denominator: wrong on the page, which is the property the
`%` case lacked, and closing it would mean validating LaTeX group structure here.
`core/src/math.rs:normalise` collapses the markup to one line and keeps it from ending in a
backslash, which would escape the `$` that closes the equation.

`core/assets/math.typ` defines the ten names mitex writes that Typst 0.15.1 does not: the
four matrix environments, `aligned`, `mitexsqrt`, `mitexmathbf`, `negthinspace`, and `sect`
and `diff` — mitex writing the pre-0.13 spellings of `inter` and `partial`. That set is
derived, not chosen: convert every allowed command, take the multi-character heads, subtract
Typst's global, `math` and `sym` scopes, define the remainder. So it moves with the Typst
version, and `tests/fixtures/math.md` is what proves it complete — one formula per allowed
command, where a missing definition is a compile error. `core/src/emit.rs:header` imports
those names, and only for a document that has math, so every golden file written before
still opens with the same two lines. The flag rides a footnote definition's content the way
its images do, because that walk is discarded before the header is written.

## Diagrams

A fenced block whose tag is exactly `mermaid` — case-sensitive, so ` ```Mermaid ` and
` ```text ` stay listings, and never an indented block, which has no tag — becomes
`#diagram(bytes("<svg …>"), <width>, 16, alt: "…")`, the look's function over an SVG
`core/src/diagram.rs:render` drew in process with merman, pinned `=0.8.0-alpha.6` with its
`svg` feature alone. **The SVG crosses inline**, as a string literal `typst_string`
escapes, so a diagram adds nothing to the asset channels, `core/src/lib.rs:image_paths`
does not list one, and the world is unchanged. The width is the root `viewBox`'s third
number copied verbatim — checked to be a plain decimal before it enters the source — and
`16` is `core/src/diagram.rs:LABEL_PX`, merman's own label size, which a unit test holds
against the CSS merman writes.

`core/src/diagram.rs:ALLOWED` is the list, keyed on the id merman's detection reports rather
than on the keyword, with the keywords that reach each id and its alt text:
`flowchart-v2` (`flowchart`, `graph`; alt text `flowchart`), `sequence`
(`sequenceDiagram`; `sequence diagram`), `classDiagram` (`classDiagram`, `classDiagram-v2`;
`class diagram`), `stateDiagram` (`stateDiagram`, `stateDiagram-v2`; `state diagram`) and
`er` (`erDiagram`; `entity-relationship diagram`). Keying on the id is what folds each pair
of keywords into one type; `classDiagram-v2` reaches `classDiagram` because merman's class
renderer defaults to `dagre-wrapper`, and a unit test holds every keyword to its row's id. A
type is refused **before any layout**, named by the keyword the author wrote — the first
word of the first non-blank line not opening `%%` — at that line, with every keyword the
rows name, built from them. Before detection, `core/src/diagram.rs:scan` refuses `%%{`
anywhere in the block, because merman applies a directive wherever it finds one, and a
first non-blank line that trims to `---`, which is front matter; both would set the theme or
the label size the sizing rule assumes. The scan is textual because merman silently ignores
a malformed directive and renders. `Error::Diagram` carries the problem and the line:
`no diagram type is recognised` at the fence's; a syntax error in merman's own words at the
line its byte span starts on, the fence's plus one plus the newlines before it; any other
render failure at the fence's.

The configuration is fixed in `core`, in `core/src/diagram.rs:site_config`: the `neutral`
theme, print spacing for flowcharts and sequence diagrams (class, state and ER diagrams keep
merman's own), `mirrorActors: false`, and no `fontFamily`, so Typst draws every label in
the look's own text font. The render always uses `SvgPipeline::resvg_safe()` — merman's
default puts flowchart, class, state and ER labels in `<foreignObject>`, which Typst does
not draw, and a unit test holds every allowed type free of it — and always `Engine::new()`,
whose runtime policy fixes the clock, time zone and seed, so the same block draws the same
bytes. `wasm32` and native agree on the flowchart, sequence, class and ER fixtures' sources
byte for byte; the state fixture's differs in the last digit of some trig-derived
coordinates, and its PDF is byte-identical, because usvg reads coordinates at a precision
that digit does not survive.

**A diagram stands only at the top level of a file.** `core/src/emit.rs:step` refuses one
in a list item, a block quote, a footnote definition or a `:::` group, at the fence's line
and before anything is drawn, because the look sizes it against the column from the page's
geometry, which is the wrong width in all four. Its call goes through `write_block` like any
block's, so it is recorded and captionable, and `core/src/emit.rs:header` imports `diagram`
only for a document that drew one.

**The look sizes it**, at layout time, in each look's `diagram`: labels at that look's caption
size (9pt in `article`, 9.5pt in the others) and never enlarged; if that is wider than the
column, kept in the column while shrinking keeps its labels at 8pt or more; otherwise a
captioned diagram floats across the page (`placement: auto, scope: "parent"`) in a look with
more than one column, and one wider than the page shrinks to it. An uncaptioned diagram never
floats, since only a caption gives a reader the number to find a float by. Two tests in
`core/src/lib.rs` read each image's width and each figure's scope off the introspector and hold
them to the rule in every look at one and two columns: one over six flowcharts and sequence
diagrams, one in each band, and one over the class, state and ER fixtures, which stay in their
column — the ER diagram, too wide at caption size, by the 8pt tolerance — but in `book`,
`novel` and `thesis` at two columns, whose 190.5pt column is under the tolerance and floats the
ER diagram.

## Images and their files

An image is `#image("…", alt: "…")` where its paragraph holds it and nothing else, and
`#box(image(…))` everywhere else — Typst lays an image out as a block and documents `box`
as the inline form, so a bare call mid-sentence would split the paragraph around it. The
form is known one event late, so `core/src/emit.rs:emit` parks the finished call in a
pending slot and the next event settles it; `core/src/emit.rs:write_image` writes either.
The path and the alt go through `typst_string`, and an empty alt leaves the argument out.
No size is emitted: with neither dimension forced, Typst bounds an image by the available
space and keeps its aspect ratio.

A standalone image with a caption beneath it becomes
`#figure(image(…), caption: […])` instead; the section below holds that, and the two
other constructs a caption reaches. The inline form is never wrapped: a figure is a block
that floats, and an image inside a clause is not one.

Alt text is flattened, not emitted, because Typst's `alt` is a plain string.
`core/src/emit.rs:AltCapture` takes every event between the image's two: text and code
contribute their text, a soft or hard break contributes one space, emphasis, strong,
strikethrough and link wrappers contribute nothing, and an out-of-dialect construct still
errors. A nested image flattens the same way under a depth count, contributing only its
inner text; its destination and title are not content under that reading, so they are
neither checked nor listed.

Seven destination shapes are refused, each an `UnsupportedConstruct` naming the shape and
the line, so `--emit-typst` rejects them too. `core/src/emit.rs:check_destination` refuses
the two that mirror the link arm, an empty destination and a title, first and on what the
author wrote. `core/src/emit.rs:check_image` refuses the rest, for a local path only. The
middle four are `core/src/emit.rs:portable_path`'s, which the `bibliography` key reads too —
one rule rendered twice by `core/src/emit.rs:PathShape`, because an image arm says what the
image is and a key says what the key takes. **The four divide by what each is a property
of**, which is why `check_image` is handed both the written destination and the one it
landed on. Three are properties of what the author *wrote*, read by
`core/src/emit.rs:written_shape`: a URI scheme other than `http` or `https` names no file
beside the document, which catches `data:`, `file:` and the drive path `C:\figure.png`,
read `a URL scheme other than http or https`; an absolute path converts on one machine
only; a backslash is a segment `VirtualPath` cannot hold, tested directly because
`landed_path` can fail for a second reason. The fourth is a property of where the path
*lands*: `core/src/emit.rs:landed_path` refuses one that leaves the document's folder, which
is `PathError::Escapes` from `typst-syntax`'s own `Segments::push_component` — it pops a
segment for each parent component and fails only when there is nothing left to pop. So
`../figures/plot.svg` written under `sections/` lands inside the folder and is legal, where
`../../escape.png` climbs out and is not. The extension is read off the same `VirtualPath`
`core/src/lib.rs:file_id` will build, so no caller hands `file_id` a path it cannot build —
`Error::Internal` means a broken build. Last, the extension must sit in Typst's own table —
`png`, `jpg`, `jpeg`, `gif`, `webp`, `svg`, `svgz`, `pdf` — read case-sensitively through
`VirtualPath::extension`, which Typst's own detection reads. A shape is named before an
extension.

**A destination written inside a section is prefixed with that section's own directory**,
by the `Tag::Image` arm of `core/src/emit.rs:step`, the one place that knows both the
destination and its file. It is the emitter's because the written path is an *identity*:
`core/src/emit.rs:image_call` writes it into the source, `core/src/lib.rs:collect` keys
`supplied`, `seen` and the world's `FileId` on it, and both wrappers dedupe on it, so two
sections each naming `figure.png` would otherwise set one figure twice, silently.
`core/src/emit.rs:collect_definitions` takes the map beside `core/src/emit.rs:emit`, or an
image inside a footnote definition would keep its written path. **The written half of the
shape check reads the destination before the prefix**, since `typst-syntax` drops a
non-leading empty segment and `/x.png` prefixed to `one//x.png` would read as `/one/x.png` —
an absolute path laundered into a relative one. **A file with no directory of its own
prefixes with nothing**, where `format!("{dir}/{dest}")` yields `/dot.png`.
**`core/src/sections.rs:Sources::resolve` then normalises, on both branches**, because the
identity is a string comparison: `figures/plot.svg` written by the master and
`../figures/plot.svg` written under `sections/` are one file and must arrive as one key. It
stays infallible — a path that will not normalise falls through as written, so
`check_image` still refuses it, at the author's own file and line.

`core/src/lib.rs:collect` then checks the bytes before the compile — Typst's own error
would name a span in a `main.typ` the user has never seen — once per path at its first
reference: no asset is `Error::MissingImage`, bytes that disagree with the extension are
`Error::ImageFormat`, and both name the path and the line. **The bibliography goes into
that same map, first and past no magic bytes**: its frontmatter line is earlier than every
image's, and the citation section's reader parses it and names a real error. A file the
caller did not supply is `Error::MissingBibliography`, the sibling of `MissingImage`;
without it the compile says "file not found (searched at refs.yml)".
`core/src/lib.rs:bytes_match` mirrors typst-library 0.15.1 by hand: the magic bytes for
the raster formats and PDF, the gzip magic for `svgz`, and a search for the SVG namespace
over the first 2048 bytes. Typst's fallback to content detection is not mirrored for a
file, because the emitter has already refused every extension it would apply to. A file
corrupt past its magic still fails at compile time, with the compiler's own message.

**An `http` or `https` destination is a URL, and a URL is a name the caller fills.**
`core/src/emit.rs:is_url` reads the scheme alone, as `has_scheme` does, in any case, so
`https:/x.png` is a URL too and fails where it is fetched. The `Tag::Image` arm takes a URL
after `check_destination` and before `Sources::resolve`, which would prefix it and turn
`https://` into `https:/`, so `image_paths` lists it exactly as written and
`core/src/lib.rs:ImageRef::is_url` says so. The source asks for
`core/src/emit.rs:remote_name` of it, `remote/` and its FNV-1a 64 hash in sixteen hex
digits: **no extension**, so Typst detects the format from the bytes and no local path can
land there, and **a hash, not a counter**, so a footnote definition's copy, walked apart by
`collect_definitions`, gets the same name. `collect` looks the bytes up by the URL: none is
`Error::UnfetchedImage`, `no image fetched for '…'`; bytes `bytes_match` accepts for no
extension in the table are `ImageFormat`, `does not hold image data`, so an HTML error page
is refused naming the URL, while HTML with the SVG namespace in its first 2048 bytes passes
and fails at compile time. **Every insert, the bibliography's included, goes through
`core/src/lib.rs:insert`**, which refuses a `FileId` held under another name — two URLs
sharing a hash, a bibliography named `remote/<hash>` — as `Error::Internal`, entered into
the earliest-line contest rather than returned at once.

## Captions and cross-references

A caption is one mechanism over three constructs. A standalone image, a table or a code
block with a caption beneath it becomes `#figure(image(…), caption: […])`,
`#figure(table(…), caption: […])` or `#figure(raw(…), caption: […])`, and Typst reads the
kind from the body it was handed: three supplements and three independent counters —
*Figure 1*, *Table 1*, *Listing 1* — with nothing configured and no format written here.
A `:::` group is the fourth place a caption attaches, and the section below holds it.
Nothing else in the dialect takes a caption; a display equation takes a name without one.

**The caption is what makes a figure.** An uncaptioned construct is written exactly as it is
above, because a `#figure` with no caption prints no number and still consumes the counter — so
the next captioned one would read "Figure 2" with no Figure 1 on the page — and because
`figure` centres its body where a bare block sits at the edge its look gives it — the prose's
for an image and a table, and 2em off it for a code block in every bundled look, which a
captioned listing is sent back to. So a caption is not decoration on a figure; **writing one is
the whole ask**, which is why no frontmatter key carries it: an equation has no caption to read
the ask from and needs the `equations` key, and these three have one. A look may still decide
per kind, with a `show figure.where(kind: …)` rule and no argument crossing the seam. Every
bundled look does so **twice**, over a listing's alignment and over its caption's inset; all
three kinds carry their numbers in each.

The caption is a paragraph of its own, immediately after the construct, opening `: `.
`: ` costs nothing here — it is Pandoc's own table-caption spelling, GFM gives it no
meaning, and `core/src/emit.rs:options` parses such a line as an ordinary paragraph.
`core/src/emit.rs:caption_marker` reads it, and the colon alone counts, since a line's
trailing space does not survive the parser. A `: ` paragraph anywhere else — after prose,
after a heading, after a list — is the ordinary paragraph it has always been, so the
marker is one paragraph in one position and not a ban.

**The blank line above it is the author's to get right, and what it costs differs by
construct.** Above an image it is required: without it the image and the caption are one
paragraph joined by a `SoftBreak`, so the image takes the inline form and the marker
reaches the page as text. Above a table it is required for a reason that is GFM's rather
than this dialect's — a non-blank line after the last row is another row, so the marker
becomes a cell. Above a code block it is optional: a fence and an indented block each end
at their own syntax, so what follows one is a paragraph either way.

`core/src/emit.rs:write_block` writes a table and a code block and records each; the
pending slot's flush records a standalone image. **The record is the last one written
rather than the last one of its kind**, so a caption reaches the construct directly above
it and no other. Both block calls arrive without their `#` —
`core/src/emit.rs:table_call` and `core/src/emit.rs:raw_call` return one the way
`core/src/emit.rs:image_call` does — because that bare call is what a `#figure(…)` wraps
and a `#` inside a code context is a syntax error. And `write_block` records *after* the
newline it pushes, because these two arms own the separators an image takes from the
paragraph arms around it; recorded from before it, the truncate below would eat the block
separator. One arm serves the fenced block and the indented one, so both take a caption:
splitting them would make a `: ` line a caption after one kind of block and prose after
another, with nothing on the page to tell an author which they had written.

The attachment is a **splice at a recorded point**, not a longer hold on the pending slot:
the flush timing is load-bearing for `core/src/emit.rs:Walk::finish`, for
`core/src/emit.rs:collect_definitions` and for `Walk.para`'s offset, and it does not move.
`core/src/emit.rs:Figure` records where a call was written, and what a caption makes of
it — its `Splice`;
`core/src/emit.rs:splice_caption` truncates back to it and writes the wrapper — or, for a
diagram, the call again with `caption: […]` and `name: label("…")` inside it — unwinding
the two `'\n'` the paragraph arms pushed for a paragraph that is consumed rather than
printed. `core/src/emit.rs:Figure::live` verifies the point where it is spent rather than
clearing it from the walk's other arms — same frame depth, same recorded call, only
separator newlines after it — which holds because every write into a `bufs` frame that is
not one of this file's five truncates is an append, three inserts excepted;
`core/src/emit.rs:take_member`, `core/src/emit.rs:close_group`,
`core/src/emit.rs:close_abstract` and `core/src/emit.rs:close_keywords` are the other
truncates — the count read *two* from Phase 5 until Phase 11 re-measured it, and nothing
mechanical reads it. One insert is the equation label's, and it is narrower than it looks: it
lands at the end of a *live* `Equation` record, so by that record's own liveness nothing but
newlines stands after it in the frame, and no offset read afterwards points past it. Another
is the `\` that `core/src/emit.rs:escape_after` puts before a full stop already written, which
is the last byte of the buffer then. The third is the `#[` a heading's end puts before the
heading's words, with the `\` of a number that begins them: the one record it can move is an
equation's in that heading, which is dead by the `]` after it. The record's `captioned` flag is the one
thing those three checks cannot supply: a spliced region carries `#figure(…)`, which the
content check accepts.

The caption's content is walked as inline markdown into a frame on the same buffer stack a
list item uses, so emphasis, code, a link and a `$…$` span all work inside one, and `para`
is cleared as that frame opens — it is an offset into the frame below, and clearing it also
stops an image inside a caption taking the standalone form. Two caption shapes are errors,
each an `UnsupportedConstruct` naming the author's line: a marker with no text, which
would put a bare "Figure 1:" on the page, and a second caption for one figure. Both read
the same over a table and a code block, the second included: a captioned table *is* a
Typst `figure`, so the message names the element the emitter writes.

**A figure may have more than one member, and a pair of `:::` paragraphs is what says so.**
A caption attaches to the construct directly above it, so no arrangement of the marker
spells "these two images are one figure". A paragraph whose whole text is `:::`, optionally
followed by one word, opens a group; one whose whole text is `:::` closes it; and the
closer writes `#figure(grid(columns: N, …), caption: […]) <name>` over the members, with
`N` their count. **The dialect reads two words on an opener, and every other one is the
author's convention**: `abstract` and `keywords` open the two front-matter constructs below,
and `table`, `figure` and the rest open a group and are not read, because Typst infers the
kind through the `grid` — two images opened `::: table` are a Figure.
`core/src/emit.rs:RESERVED` is the two-entry table of word to `core/src/emit.rs:Front` that
the opener arm looks the word up in, and every entry in it still buys its own look export,
its own refusals and its own gate rows — so a third word is a phase and not a line. The members are the three constructs a caption reaches, and
`core/src/emit.rs:take_member` needs no second notion of what one is: it takes a
`core/src/emit.rs:Figure` record's `body` each time one is made while a group is open,
and removes the call from the buffer as it does. One caption, in trailing position, and
`{#name}` rides it as it always has.

**`:::` is reserved at the first text of a paragraph and nowhere else**, on a census that
found no line in the fixtures, samples, README or rules beginning with one. A `:::` inside
a sentence, one later in a paragraph, and one inside a fenced or indented code block are
untouched — the last is where a document that documents this syntax puts one. The run must
be the whole paragraph, which `core/src/emit.rs:whole_paragraph` answers from the
paragraph's own source span rather than by holding anything across an event. So the tight
div — `:::` and the image under it with no blank line, which is one paragraph — is a named
error, and **a paragraph beginning `:::` is a delimiter or a mistyped one, never prose.**

**An opener and its closer sit in the same frame, not merely at the same depth.** `- :::` /
image / `- :::` puts them in different list items and both at depth 2, so a closer that
compared depths would truncate a frame its group never opened.
`core/src/emit.rs:escaped_frame` retires a group where its frame is popped, at the item and
quote arms — the only two an opener's paragraph can stand in — and
`core/src/emit.rs:Walk::unclosed` refuses one left open where either walk ends, a footnote
definition's included, since a caption inside one already works.

Ten group shapes are errors, each an `UnsupportedConstruct` naming the author's line: no
caption, no member, a second `: ` line, a `: ` line with a member after it, a group never
closed, a paragraph beginning `:::` that is neither delimiter, a block between the members
that is not one of the three, and any of the three constructs opened inside a group — a
nested group, a nested abstract and a nested keywords block being three messages rather than
one, since what the author nested is what the sentence names. The empty group is the one that
would otherwise reach Typst, as `grid(columns: 0)`, and fail the compile with `number must
be positive`, naming nothing the author would recognise. The `: `-line rule is what keeps
subcaptions open: a marker after a member is the spelling one will want.

**`::: abstract` opens the abstract a paper starts with, and a bare `:::` closes it.** The
dispatch is therefore four-state: a bare delimiter closes whichever of the three constructs
is open and opens a group where none is. `core/src/emit.rs:close_abstract` truncates back to
the opener's `start` and writes `#abstract[…]` over the prose the walk already emitted
between the delimiters — `core/src/emit.rs:close_group`'s own idiom, and the fourth
non-append write in the file. What it wraps is already-translated body, so emphasis,
inline code, a link, a footnote and an inline `$…$` all work inside one; `[` and `]` are in
`SPECIAL`, so a literal bracket in the prose cannot close the call.

**The abstract is not a figure and takes none of a figure's machinery** — no caption, no
`{#name}`, no number, no `#ref` and no counter — so `figures: sectioned` cannot be
perturbed by it and `core/src/lib.rs:anchors_from` still counts the headings the walk
counted. It crosses to the look as `#abstract[…]` against an **exported function**, not as
a call argument, and `core/src/emit.rs:header` names `abstract` in the import only for a
document that opened one, which is what leaves every other document's source unchanged.

**Both front-matter blocks must stand above the body, and their order between themselves is
the author's.** Every look lifts the abstract out of the flow, so one written lower would
appear at the top with source order and page order disagreeing.
`core/src/emit.rs:in_front_matter` is the one test both openers read: the body must hold only
newlines *past* `core/src/emit.rs:Walk::front_matter`, which each closer advances over what
it wrote. With that field still at zero the test is Phase 10's "the abstract is the
document's first block" unchanged, which is why the abstract's refusal still says so — every
document it fires on does have body content or a second abstract above it. What is newly
permitted is an abstract under keywords, and keywords under an abstract, in whichever order
was written. In a multi-file document the front matter is the front matter of the *joined*
stream, so either block may be a section file of its own.

Nine abstract shapes are errors, each an `UnsupportedConstruct` naming the author's line:
a second abstract, one that is not the first block, one opened in a list item, a block
quote or a footnote definition, a block inside it that is not a paragraph, a standalone
image, a display equation or a citation inside it, keywords inside it, an empty one, a `: `
line inside it, and one the document never closes. **The frame test is three conditions and not two**: a list
item and a block quote each open a fresh buffer frame, which `bufs.len() == 1` answers, and
`core/src/emit.rs:collect_definitions` runs every footnote definition through a fresh
`Walk::new()` where both a content test and that one pass — so `Mode::Document` is read
too, and an abstract flag is refused rather than propagated the way `math` is. The image,
the display equation and the citation are named separately because each is an *inline*
event inside a paragraph, which the block guard cannot see.

**`::: keywords` opens the terms a paper is indexed by, and holds exactly one paragraph of
plain text whose terms are separated by `;`.** `core/src/emit.rs:close_keywords` is
`close_abstract`'s sibling on the same truncate arithmetic, and its opposite in what it does
with the region: the abstract wraps the prose it holds, this one reads it, splits it and
discards it. The terms cross as an **array of content** — `#keywords(([a], [b]))`, built
with `core/src/emit.rs:typst_array` over `[…]` wrappers — and **no escape runs there at
all**: the walk ran `escape_into` at the `Event::Text` arm, so a hyphenated term is already
`cross\-references` by the time the closer sees it, which inside a string literal would not
be a string escape and escaped a second time would compound. `;` is not in `SPECIAL`, and the
one `;` that gets a `\` stands straight after a call. Every call is refused in here, so the
separator is never escaped.

**A term is plain text, and that is what makes the split safe rather than convenient.** With
markup permitted a `;` could stand inside `#raw("a;b")`, inside a link's URL or inside a
`$…$` span, and the split would break a term at a separator the author never wrote. So
`core/src/emit.rs:refuse_in_keywords` names nine spellings at the author's own line —
emphasis, strikethrough, inline code, a link, a formula, a footnote, an image, a citation
and a hard break — and every one of its call sites sits *below* the `:::` dispatch in
`core/src/emit.rs:step`, which is what leaves a `::: table` written inside the block reading
`figure group inside keywords` rather than being refused as non-text. The names are that
function's own mapping and cannot come from `core/src/emit.rs:describe`, which answers
`"markdown construct"` for an emphasis and `"supported construct"` for four of the rest.

**Keywords take none of a figure's machinery either**, and cross as a second exported
function that `core/src/emit.rs:header` names in the import only for a document that opened
one — separately from `abstract`, so a document may have either, both or neither.

Nine keywords shapes are errors, each an `UnsupportedConstruct` naming the author's line: a
second block, one with body content above it, one opened in a list item, a block quote or a
footnote definition, a block inside it that is not a paragraph, a second paragraph inside
it, any of the nine spellings above, an empty term or an empty block, a `: ` line inside it,
and one the document never closes. **The second-paragraph refusal is tested at the closer
and on the *trimmed* region**, because both event-level placements refuse a well-formed
block — counting `Start(Tag::Paragraph)` counts the closer's paragraph and counting `End`
counts the opener's — and because the untrimmed region ends in two newlines, from the term
paragraph's own end and the closer's start.

**A caption line may end in a `{#name}` group, which names the figure that caption makes.**
It becomes a Typst label written into the same string the record keeps —
`#figure(…, caption: […]) <name>`, or `name: label("…")` inside a diagram's call, since a
label written after a `context` lands on the context — and the label has to ride that string rather than the
buffer alone, or `Figure::live`'s content check — `core/src/emit.rs:still_standing`'s, the
one test a caption's record and an equation's share — fails and the second-caption refusal
silently stops firing. The group leaves the caption, and that is not a substring removal
of what stands in the buffer: `core/src/emit.rs:escape_into` has turned `{#fig-two}` into
`{\#fig\-two}` by then. `core/src/emit.rs:caption_name` reads the name from `Caption.text`,
the unescaped copy the walk keeps for exactly this test, and the group is stripped from
the buffer as its own escaped form — exact for a group in plain text, because it opens with
`{`: of the escape's two positional rules one looks back no further than the last newline, and
the other asks only what a piece begins with. A hard break before the group goes with it: an
odd run of `\` at the end loses its last one, and the white space before it, until the run is
even or gone. An even run is the author's own, each `\` written as two. The emptiness test
runs after the strip, so a line carrying a name and no words is refused as a caption with
no text.

**A name has one place: the end of its caption, in plain text on one line.** `Caption.text`
holds the text alone, so it can end with a group the buffer does not end with: one inside
bold, italics, a strike or a link, one with markup or a line break in it, or one that a note, a
formula, inline code, an image or a reference follows. `core/src/emit.rs:caption_words` refuses
each as an `Error::Name` at the caption's own line, `'{#fig:a}' must be the last thing in its
caption, on one line and outside bold, italics and links`, after `check_name`, so a name that is
wrong in itself keeps its own message. A group in inline code, or with a citation or more words
after it, is not at the end of the text either, so it is no name and stays on the page.

**A name is a closed character set with a position rule**, checked here rather than left
to Typst, because Typst's own failures name a label the author never typed and carry no
line: every character an ASCII letter, a digit, `-`, `_`, `:` or `.`; the first not `:`
and not `.`; non-empty; and not `fn-` followed by digits. The position rule is the one a
reader will not guess at — Typst's markup enters a label only where the character after
`<` continues an identifier, so `#figure(…) <:foo>` typesets the literal `<:foo>` and
raises nothing, which is a silent drop reached through a name the dialect would otherwise
have accepted. `fn-N` is reserved because `core/src/emit.rs:step`'s
`Event::FootnoteReference` arm generates those names rather than declaring them, so the
duplicate check would never see the collision. The prefix is otherwise the author's
convention and the dialect neither requires nor reads it: the kind comes from the body
Typst was handed, so `{#pipeline}` on an image is a figure and so is `{#tab:pipeline}`.

**A reference is `[](#name)` and becomes `#ref(<name>)`** — the function form, not Typst's
`@name` marker, on the argument that put `#emph[…]` here over `_…_`. The marker is
boundary-sensitive: `[](#fig:one)s` would emit `@fig:ones`, which this crate's own check
passes and Typst then fails on a label the author never typed, and `@fig:` drops its
trailing colon where `#ref(<fig:>)` does not. Empty means empty — `[ ](#name)`, whose text
is one space, is a link — because the discriminator has to be statable and `is_empty` is.

Whole-document checks, at two different times. `core/src/emit.rs:declare` refuses a
repeated name where the second one stands, which is backward-looking and the walk already
knows. `core/src/emit.rs:check_references` runs **after the walk**, because a reference may
precede its declaration and the emitter needs no pre-pass to write correctly: Typst is what
resolves a label, and this check exists only to name the author's line. It refuses two
things in one pass — a reference to a name nothing declares, and a reference to an
*equation* in a document that did not write `equations: numbered`, which Typst would fail
the whole compile over with `cannot reference equation without numbering`, naming neither
line nor key. The earliest line is the error across both classes together, which a `Vec`
settles deterministically where a set does not. Every one of these raises `Error::Name`,
which carries a problem string rather than a construct name — the construct is a caption,
an equation or a link, all in the dialect, and what is wrong is the name inside it.

A name declared inside a footnote definition is a declared name. `core/src/emit.rs:emit`
skips a definition's region, so those names travel in `core/src/emit.rs:Body` the way its
images and its math flag do and join the document's set where the definition is set, at
its first reference. An uncited definition reaches no page, so it declares nothing and a
reference to a name only it carries is refused — which is what Typst would do with a label
that reached no page.

**A display equation takes a name too, and it stands after the closing `$$`** — on the
fence, on the line below it, or in the paragraph below that. `$$…$$ {#eq:one}` becomes
`$ … $ <eq:one>`, and the reference is `[](#eq:one)` unchanged. `core/src/emit.rs:Equation`
records where the equation was written and the text arm *inserts* the label at the record's
own end — not an append, because a paragraph away the separator newlines already stand in
the buffer and an append would put the label after the break; in the adjacent case that
offset is the end of the buffer, so the bytes are Phase 4's. Its liveness test is
`Figure::live`'s, and since Phase 12 literally so: `core/src/emit.rs:still_standing` is the
one function both records call, and what bounds a name is that everything between the fence
and the group is the newlines the paragraph arms push — a soft break, one blank line or two
all name, and prose, a heading, a rule or an image between them kills the record. A `:::`
opener retires the record as it retires a figure's, since it writes nothing for the tail
test to see.

**The group must be the whole of the run** — the one on the fence, or the one a line or a
paragraph below it — so `$$…$$ {#eq:one} and more` and `$$…$$ see {#eq:one}` are both the
prose they were, and an inline `$…$` takes no name at all, because Typst numbers the block
form alone and a name on a thing that cannot number can never be pointed at. `core/src/emit.rs:equation_name` is that finding rule;
`core/src/emit.rs:check_name` holds the clauses it shares with a caption's name, where
`core/src/emit.rs:caption_name` keeps its own rule of taking the *last* group on a line.

**A paragraph that is nothing but a `{#name}` group, with no caption open and nothing live to
name, is an `UnsupportedConstruct`** — `name group with nothing to name`, at the group's own
line — where before Phase 12 it printed the group and a reference to it failed at the
*reference's* line, naming neither. The unit is the paragraph and not the run, tested with
`core/src/emit.rs:whole_paragraph` beside the text arm's own `opens`, the pair that keeps
`:::` a delimiter in one position: `An inline $x + 1$ {#eq:inline}` stays prose, a tight list
item's bare inlines stay prose, and a loose item's or a block quote's paragraph is refused.
`core/src/emit.rs:bare_group` is the shape test `equation_name` shares, and it reads the shape
and not the name, so `{#eq one}` alone takes this refusal where the same group under a live
equation takes `check_name`'s own message.

**Nothing is recorded while a caption is open**, which is what leaves a display span inside
a caption unable to claim the caption's own name: `: See $$x = 1$$ {#fig:one}` names the
figure. The liveness test does not refuse that on its own — the marker arm pushes the
caption's frame before anything later in that paragraph is written, so the span records at
that frame and would be spent at the same one.

**Naming an equation is refused nowhere a caption's name is not.** A labelled, unnumbered
equation compiles; only *pointing* at one needs `equations: numbered`, so a document that
names an equation before it points at one is never broken by a key it has not set yet. And
a `: ` line after a display equation stays the ordinary paragraph it has always been: the
caption marker attaches after a standalone image, a table and a code block, and nowhere
else.

## Citations and the bibliography

A citation is `[@key]`, bracketed, and it becomes `#cite(label("key"))`. The spelling is
Pandoc's because a reader arriving from Pandoc already types it; a syntax is not a
dependency, and nothing of Pandoc is embedded. **The bare `@key` form is not in the
dialect**, because an unbracketed `@` is load-bearing in text that has nothing to do with
citation — an email address is the everyday case.

**A `[@key]` is not a link event until a callback makes it one.** A CommonMark shortcut
reference is a link only where a matching reference definition exists, and a citation never
has one, so without help `See [@smith2020] ok.` parses to five text runs and no `Tag::Link`
at all. `core/src/emit.rs:parser` builds every walk with
`Parser::new_with_broken_link_callback` over `core/src/emit.rs:citation_reference`, which
claims a reference beginning `@`, `+@` or `-@` and hands the reference itself back as the
destination — never an empty string, which the link arm refuses. Every other broken
reference returns `None` and stays exactly the text it was, so `[see @k]`, `[a@b.com]`,
`a[0]` and an unmatched bracket pair all print as they always did. **This dialect has no
prefix form**, so `[see @k]` prints for the reason any unclaimed markdown prints.

`core/src/emit.rs:wrote_citation` decides at `Event::End(TagEnd::Link)`, on two halves:
the type is `ShortcutUnknown` **or** `CollapsedUnknown` — `[@k][]` is the second, and one
arm alone would send it to the generic link arm as `#link("@k")[@k]`, a wrong document
where today it is literal text — and the destination is one the same predicate the
callback read claims. The type rides `core/src/emit.rs:LinkFrame` from the start event,
because the decision is made at the end.

**The argument is `label("key")` and not `<key>`.** Typst's label syntax admits a narrower
character set than a bibliography key does: `#cite(<DBLP:books/lib/Knuth86a>)` fails to
*parse*, naming neither line nor construct. The key crosses through `typst_string`, the
same escaper a URL uses. It is checked against no character set, which is where this parts
from `core/src/emit.rs:check_name`: a figure name is authored inside this dialect, and a
citation key is authored in a file the author often did not write and cannot change.

`core/src/emit.rs:cite_key` reads the payload into a form and its keys, in one fixed order
so that no shape is guessed at: a `,` anywhere is the locator, refused first; then a leading
`+` is the prose form and a leading `-` the year form; then the rest splits on `;`, each
piece trimmed, and each piece must be `@` and a key; last, a form over more than one key is
refused. `[@k]` is `#cite(label("k"))` as it always was; `[+@k]` is
`#cite(label("k"), form: "prose")`, natbib's `\citet`, *Postigo (2026)* in the sentence; and
`[-@k]` is `form: "year"`, Pandoc's suppressed author, *2026* alone. `[@a; @b]` is the two
calls adjacent with no byte between, which Typst merges into one parenthesis with the
style's own separator, `(Claude and Knuth, 2025; Postigo, 2026)`. Three payloads are
refused, each an `Error::Citation` naming the line: the locator `[@k, p. 33]`, which nothing
has asked for; a form on a group, `[+@a; @b]`, because Typst's merged prose group is not a
sentence and "a form names one source" is the rule an author can hold; and a piece that is
not a key, `[@a; b]`. The two forms are why the callback claims `+@` and `-@` beside `@` —
under an `@`-only predicate `[+@k]` and `[-@k]` would stay text runs the emitter never sees
and would print as `\[\+\@k\]`, which is what the first did until `mpdf-007` Phase 5. A
sigil counts only glued to its at-sign: `[+ @k]` is text.

**A citation in a document that names no bibliography is refused, not printed.**
`core/src/emit.rs:check_citations` names the earliest one, because mapping only where the
frontmatter key is present would leave `[@smith2020]` on the page as `\[\@smith2020\]` —
the silent flattening the dialect refuses everywhere else — and Typst's own message, "the
document does not contain a bibliography", carries neither construct nor line. It runs
after the walk for the reason `core/src/emit.rs:Names::cited` records: `collect_definitions`
never parses the frontmatter, so a citation inside a footnote definition travels out on the
same `Body` that already carries that definition's images, its math flag and its names, and
is judged where the document's own frontmatter is known.

**The bibliography is read for its keys before the compile, by Typst's own reader.**
`core/src/bibliography.rs:keys` takes the bytes the caller supplied and returns the key set
the file holds, through `hayagriva` — the crate and the version `typst-library` 0.15.1
already depends on directly, so `core/Cargo.toml` naming it adds no crate to the tree, on
`wasm32` as much as natively, and the two key sets cannot disagree. The dispatch is the
extension through `core/src/emit.rs:extension_of`, **folded to lower case**, because
Typst's own `decode_library` matches on `ext.to_lowercase()` and `bibliography: refs.YML`
compiles perfectly well.

Four things the channel refuses, each an `Error::Citation` naming a line, and Typst raises
every one of them itself in words that carry none. Two are answered from the key set, at
the author's own markdown line:

- **A cited key the file does not hold**, at the line its `[@…]` sits on. Typst's own is
  ``citation key `k` is not present in the bibliography`` — the key, and no line, because
  `core/src/lib.rs:join` keeps a diagnostic's message and drops its span.
- **A name the document and the bibliography both hold**, at the line that *points* at it.
  Typst's labels are one namespace, and its ``label `<k>` occurs both in the document and a
  bibliography`` is raised while resolving a reference. **The reference is the trigger**: a
  figure named `{#k}` beside a bibliography holding `k` compiles clean, and so does the
  same document citing `[@k]`; only `[](#k)` raises it, and then whether or not the key is
  cited. So the test is on `core/src/emit.rs:Names::referenced` alone, which reaches the
  asset stage on `core/src/emit.rs:Emitted` beside `Names::cited`.

Two are about the file rather than the keys, and both name the frontmatter line, the only
line a bibliography has:

- **A file whose own parse fails**, the reader's message folded into the sentence. Nothing
  checks an extension against its content on either side, so a `.yml` holding BibLaTeX
  reaches this too, and so do bytes that are not UTF-8.
- **An extension that is neither**, which `core/src/frontmatter.rs` does not catch — it
  validates the path's *shape* through `portable_path` and nothing about its ending — so
  `bibliography: refs.txt` over a perfectly good Hayagriva file would otherwise reach
  Typst's "unknown bibliography format (must be .yaml/.yml or .bib)".

**All four run beside `core/src/lib.rs:collect` and none inside the walk**, because the
bibliography's bytes are the only thing that can answer any of them and emission reads no
file on either channel. One consequence is worth stating rather than discovering:
`--emit-typst` refuses none of the four, and emits `#cite(label("nope"))` for a key nothing
holds. That is correct — the flag reads no file, which is what lets it work on a document
whose bibliography is not beside it.

Where the frontmatter names a bibliography, `core/src/emit.rs:emit` appends
`#bibliography("…", title: none)` after the body. That is the only placement the markdown
gives it — the source names the file and never names a position. **`title: none` is not a
style preference.** Typst's default `title: auto` realises a real `HeadingElem`, so a
document with one markdown heading would compile two, and `core/src/lib.rs:anchors_from`
withdraws *every* anchor on a count mismatch — the desktop app's scroll sync would break
with nothing on the page to show for it. So the label above the list is the look's, drawn
as styled text by a `show bibliography:` rule that every bundled look carries, and it must
not be a heading.

**The scheme the marks follow is the author's, and the style that answers it is the
look's.** `citations` crosses as `header`'s ninth argument, and each bundled look answers it
with one `set bibliography(style: …)` in `equations`' ternary-in-argument shape:
`harvard-cite-them-right` under `author-date`, chosen on the merged group — it separates two
sources with a semicolon where Elsevier Harvard uses the comma it also puts between author
and year — and `ieee` by name under `numeric`, Typst's own default, so the numeric page is
provably the page it always was. `cite`'s own `style` defaults to the bibliography's, so the
marks and the list take the one rule. Under `numeric` the forms still render — `form:
"prose"` reads *I. Postigo [1]* — so they need no refusal.

## The frontmatter

Thirteen keys, all optional: `title`, a string; `author` and `affiliation`, lists; `date`, a
free string the template typesets verbatim; `columns`, `1` or `2`; `template`, the look,
`article`, `press-release`, `book`, `novel` or `thesis`; `equations`, `plain` or `numbered`;
`figures`, `flat` or `sectioned`; `headings`, `plain` or a depth `1`–`6`; `contents`, `none` or a depth `1`–`6`; `citations`, `numeric` or
`author-date`; `paragraphs`, `spaced` or `indented`; and `bibliography`, a path. An absent
block is valid, and `core/src/frontmatter.rs:Frontmatter::default` gives the article look,
no title block, no author, no affiliation, no date, one column, no equation numbers, flat
figure numbers, unnumbered headings, no contents page, numeric citation marks, spaced paragraphs
and no bibliography. Twelve reach the look: `core/src/emit.rs:header` always names all ten arguments
and the selected file, and writes `contents` as a call where the document asks for the page.

`author` and `affiliation` are lists inside one line, because `core/src/frontmatter.rs:parse`
refuses an indented line outright and a YAML list is therefore not available.
`core/src/frontmatter.rs:entries` splits on `;` and trims every element, so `Po, Iva` stays one
person where a comma-split would silently make two. There is no `authors` and no `affiliations` —
this schema has no synonyms — and a one-name document is a one-element list whose page does not
move.

An affiliation is a *relation* between the two lists rather than a third string, so the marker
rides the name: `author: Iva Po^1; Someone Else^2; A Third Person^1, 2` against `affiliation:
Anthropic, San Francisco; MIT, Cambridge`. `core/src/frontmatter.rs:author` splits a name from its
markers at the **first** `^`, then splits the markers on `,` and trims each; a marker is a non-
empty run of ASCII digits indexing `affiliation` in written order, from 1.
`core/src/frontmatter.rs:Author` is what crosses, and `core/src/frontmatter.rs:Listed` keeps each
key's own line — the second key a line is kept for, because two of the refusals are cross-key and
`affiliation` may sit above or below `author`.

Five refusals, each an `Error::Frontmatter` naming the line of the key the author would have to
edit. A marker naming an affiliation the document does not carry, on the `author` line, which
begins at **one** entry — Typst cannot catch that one, because by then it is a number in a list
and a superscript pointing at nothing is what would ship. An `affiliation` whose relation is
unstated, on the `affiliation` line, which begins at **two**;
`core/src/frontmatter.rs:resolve_affiliations` runs both of those after the line loop. A marker
that is not a number, so `A^B^1` is refused naming `B^1` rather than guessed into a name `A^B`. An
empty element in **either** list, since `affiliation: MIT;` leaves a blank a `^2` would point at
without tripping the first. And an entry with no name before its `^`. The last three are faults in
what the author typed rather than in a relation, so all three fire in the line loop, unscoped.

**The count answers three ways.** With **no** affiliation there is nothing to point at, so
`resolve_affiliations` empties every author's `markers` and the block is valid — a document
drafted with the key commented out, or with the markers written before it, compiles rather than
stopping. With **exactly one** the markers are optional and a document that writes none is valid,
every author belonging to it, which makes one lab and several authors writable without a lone `¹`
on every name; a marker written anyway is honoured, because at one it is true. From **two** up the
relation has to be stated, so a document that gains a second is *refused* until its author writes
the markers and the page cannot move behind them. An author with no marker beside marked ones is
deliberately not refused: three authors from one lab and a fourth from none is a real document.

The clearing at zero is `core`'s and not a look's, so what crosses the seam is the truth about the
document and neither `.typ` file changes by a character. What licenses a drop is what it leaves on
the page — `Iva Po^1` sets as `Iva Po`, correctly typeset — where
`core/src/emit.rs:check_citations` refuses its dangling relation over glyphs a reader misreads.

`bibliography` is the one key that names a *file*, and the only one that carries a line —
`core/src/lib.rs:BibliographyRef` holds both, because a bibliography is never
walked and this is the only place its position is ever known. The records are deliberately
not in the block: carrying them there would put a bibliography in every document that cites
it rather than in one file several documents share, and would mean inventing a record
format or embedding Hayagriva's inside a YAML subset this hand-written reader parses a line
at a time. Typst reads Hayagriva `.yaml`/`.yml` and BibLaTeX `.bib`, and the emitter writes
the same call either way, so both are accepted and nothing here reads the file. The value
takes `core/src/emit.rs:portable_path`'s shape rule, phrased for a key: a URL, an absolute
path, a backslash and a path that leaves the document's folder are each `Error::Frontmatter`
naming the key and the line. `core/src/frontmatter.rs:parse` holds no
`core/src/sections.rs:Sources`, so a key's written path is where it lands and the whole rule
applies to it unchanged — `bibliography: figures/../refs.bib` is accepted and
`bibliography: ../refs.bib` is not.

`equations`, `figures`, `headings`, `contents`, `citations` and `paragraphs` are names against closed
sets rather than booleans, and `core/src/frontmatter.rs:Equations::from_name`, `Figures::from_name`,
`Headings::from_name`, `Contents::from_name`, `Citations::from_name` and `Paragraphs::from_name` each resolve one exactly as
`Template::from_name` resolves the look.
The closed set is what makes a further scheme of the *same* question a new name rather than
a further key — a per-chapter figure restart without a prefix is `figures`' third name and
not a key of its own. A key is added where the question is different: `headings` asks
how deep the *headings* number, which no name of `figures` could say.
The author decides whether a document numbers its display equations, whether a figure
number carries its section, how deep its headings number and whether a gap or an indent parts
two paragraphs; the look decides what each looks like and where it sits.

`headings` and `contents` are the two keys whose set is seven names. The value of `headings` is the deepest level that
carries a number, `1` through `6`, and `plain` is the default — a depth rather than a
boolean because the question is genuinely not binary, and with no `numbered` beside `6`
because this schema has no synonyms. `core/src/frontmatter.rs:Headings` holds the seven as
unit variants, so `name()` is exhaustive over what exists and needs no arm for a depth the
schema cannot produce. The value crosses as the string it was written as and the look
converts it, so no depth arithmetic and no numbering format reaches
`core/src/emit.rs:header`.

**`contents` is the one key that some looks refuse.** Its value is the deepest level the contents page
lists, held by `core/src/frontmatter.rs:Contents` on `Headings`' shape with `none` for `plain`.
`core/src/frontmatter.rs:Template::in_chapters` says which looks have the page, and under `article`
and `press-release` any depth is an `Error::Frontmatter` at the key's own line, *key 'contents' needs
template book or novel or thesis, not 'article'*, because a key that reached no page would be a silent
omission. `core/src/frontmatter.rs:parse` asks it after the whole block is read, as it resolves
`columns`, since `template` may stand below; a value outside the set is refused at once, under any look.
`none` is accepted under all five and writes nothing.

**`equations` and `figures` do not meet on the page, and that is a consequence rather
than an oversight.** Typst numbers a display equation through `math.equation` and a figure through
`figure`, and `figures` reaches only the second — so a `$$…$$` under
`equations: numbered` keeps its `(1)` in a sectioned document and takes no section
prefix.

An absent `columns` takes the selected look's convention, which is `1` for every look since
`mpdf-001` Phase 17; two columns is the author's `columns: 2`. It is resolved in
`core/src/frontmatter.rs:parse` after the whole block is read, because `template` may sit below
`columns`. The resolution stays per look although all answer alike, so a later look may bring a
count of its own. Until one does, no test can tell a resolution that reads `template` from one
that ignores it. An explicit value wins either way. The schema is the home of every default; a
template's own defaults are the fallback for a hand-written call and never reach a document.

`Options::ENABLE_YAML_STYLE_METADATA_BLOCKS` recognises the block, so nothing strips it
from the input and every reported line number stays true to the user's file.
`core/src/frontmatter.rs:parse` runs at `TagEnd::MetadataBlock`, inside the walk, so a bad
key is reported before any later construct error.

That parser is hand-written over a documented YAML subset, not a dependency, and applies
the dialect's policy: one `key: value` scalar per line, blank and `#` comment lines
skipped, one pair of quotes stripped. Nesting, a missing colon, an unknown key, a repeated
key, any other `columns` value, and a name outside its set for any of the seven keys that take one are
`Error::Frontmatter`, naming the key and the line. A name error lists the names the key
accepts.

## The escape rule

`core/src/emit.rs:escape_into` backslash-escapes every occurrence of
`\ # $ * _ ` @ < > [ ] ~ - + = /`. The spec names all of these except `~`, a non-breaking
space in Typst, and `/`, which opens a `//` line comment.

Two rules depend on position. A `.` is escaped when every character before it on the
output line is a digit, because `2. text` at a line start opens a Typst enumeration.
`core/src/emit.rs:line_is_all_digits` is that test. A heading's words have `= ` before them, so
`= 1. One` needs no `\`; where the heading is a content block the line begins with the block, and
the heading's end writes the `\`: `= #[1\. One…]`.

**The other is for text straight after a call**, where Typst is still reading code: a `;`
ends the call and is lost, a `(` is more arguments, and a `.` before a letter is a field.
`core/src/emit.rs:escape_after` puts a `\` before a `;` or a `(` that comes first there, and
before a `.` where the next character can begin a Typst name by
`typst::syntax::is_id_start`. `_` is left out, because it is written `\_` and ends the call.
It wraps `escape_into`, and only the last branch of the `Event::Text` arm calls it.

What stands there is `core/src/emit.rs:Tail`, on the walk: nothing, a call, or a call and one
full stop where the piece ended. **It is told by the event and never by the bytes in the
buffer**, because `#raw("x")` and an author's `"x")` end alike. `core/src/emit.rs:step` sets
it in one place above the dispatch. These leave a call: the end of an emphasis, a strong
emphasis, a strikethrough or a link, which covers a citation and a cross-reference; a code
span; and a note cited before. Everything else clears it, a note cited for the first time
included, because the label the emitter writes there ends the call. Two cases span events:
- An image's inline call is written by the event after it, so it counts as a call for that
  event and not for the next.
- In `**two**.&eacute;t` the stop and the letter are two events. The stop is written as it is,
  and the `\` goes in before it when the letter arrives.

`core/src/emit.rs:typst_string` is a second, smaller escape, for what reaches Typst as a
string literal rather than as markup: the title, the author, every `#raw` content, and
every link destination. A literal interprets only `\` and `"`, and the markup escape
inside one would reach the PDF.
A newline becomes `\n`, which only a code block needs, because CommonMark folds a code
span's line endings to spaces.

Quotation marks in body text are **not** escaped. Every look sets
`smartquote(enabled: false)` instead, which is why they still reach the PDF verbatim.

## The templates

Five looks are bundled, and `core/src/frontmatter.rs:Template` names them:
`core/assets/template.typ` is `article`, the default, `core/assets/press-release.typ` is
`press-release`, and `core/assets/book.typ`, `core/assets/novel.typ` and
`core/assets/thesis.typ` are `book`, `novel` and `thesis`, for a document in chapters. Each owns
all styling — page, fonts, heading style, title block, column count — and the emitter passes
the frontmatter through and adds no styling of its own, so a new look is a new `.typ` file
and one enum variant.

**`core/assets/chapters.typ` is not a look.** It holds everything the looks for a document in
chapters share: the page setup, the chapter rule, the line at the top, the front matter, the
contents page, the reference list, and every rule about figures, code, headings, equations and citations. No
`Template` variant names it, so no `template` key selects it, and the emitter never writes its
name: only a look file imports it. A look on it draws four things and hands them over in one
dictionary: `front-page(title, authors, affiliations, date)`; `opening(label, title)`, where
`label` is *Chapter 1* or `none`; `running(label, title)`, the line at the top; and
`front: (width: …, name: …)`, the abstract's width and a function that draws what stands over
it. Its `template` is `#let template(..args) = chaptered((…), ..args)`, and it exports the
other six names by importing them from the shared file. The shared file also holds
`small-name`, the small centred *Abstract* that `novel` and `thesis` hand over as `name`; `book`
draws its own.

**What each of the three draws**, over one behaviour. `book` is flush left and bold: a thick line
over the title, the date 0.7cm under the authors, the affiliations at the foot under a thin line
and no line there without them, an opening at the top of the text over a line, and the title over
a thin line at the top of the other pages. `novel` is centred and light: a short grey line under
the title, the date 1.1cm under what is above it, an opening 2.6cm down with *Chapter 1* in small
capitals and no line, and the title alone in italics at the top. `thesis` sets the title between
two lines with everything together, opens a chapter flush right 1.6cm down over a line, and puts
*Chapter 1* at the left and the title at the right over a thin line at the top; a title too long
for that line runs on to a second, which begins at the left. `novel` and `thesis` set the
abstract and the keywords at 85% of the text's width, `book` at all of it. An opening is drawn
inside its heading, so `show heading: set block(…)` reaches it: the line under a chapter's title
stands 1.7em below it in `book` and `thesis`, more than either file writes, and the space after
an opening is added to what the look writes last. Tests in `core/src/page_tests.rs` hold `novel`
and `thesis` to their values, position by position, and the title page of all three with each of
its parts left out.

**What `chaptered` does with a document.** `show heading.where(level: 1)` breaks the page,
restarts the figure counters under `sectioned` and calls `opening`, in two columns inside a
float over both. The opening leaves a `metadata` mark, and the page's header reads the last
one: it calls `running` on every page after the one the mark stands on, and draws nothing on
that page, before the first mark, or where the last mark's `opens` is `false`. A mark is `(opens: …,
label: …, listed: …)`: the title through `bare`, *Chapter 1* or `none`, and whether this is the
reference list, which `show bibliography` alone says. **Inside a quote, a list, a term list or a footnote a
second, scoped rule sets a `#` where it was written**, at a `##`'s size, because Typst breaks
no page in a container; it is still counted, so the chapter after it is numbered one higher.
A preface written as a `#` is numbered as a chapter too. The title page is a `page` call of its
own, with no number, and is page 1, so a printed number is the PDF reader's. **`abstract` and
`keywords` return a `metadata` value and float nothing**: `chaptered` takes both out of the
document's own children and sets them on one page of one column, in the author's order, and a
long abstract runs on. An emitter that wrapped the body would lose them with no error, and a
test in `core/src/page_tests.rs` holds that it does not. That file reads the lines of each
page, with their places and sizes, off the compiled frames. A title set again, in the line
at the top and on the contents page, goes through `bare`, which drops its footnotes, its
citations and its line breaks; the newline after a break is the space there.

**The contents page is `chapters.typ`'s `contents-page`.** `contents(depth: 2)` returns a `metadata`
value too, and `chaptered` sets the page after the front matter and before everything else, by a
`page` call of its own with one column that keeps the page number. Its name is `begin(opening, none,
"Contents")`, outside a heading as *References* is, so the two stand alike. The lines are Typst's
`outline` with `title: none`, whose own title is a real heading and would withdraw every anchor, and
`indent: auto`; a `show outline.entry` rule draws each. A chapter's line is bold, 1.3em under the one
above, with nothing before its page number and never less than 0.8em; a deeper one is regular, a leading
under the one above, with dots 0.35em apart. The rule asks a heading's numbering for its answer first and
hands `outline` no number where it is empty, because Typst leaves a gap even then. `sym.wj` takes a
title's last word down with a page number that no longer fits. Each line is one link over its whole
width; a cross-reference in a title keeps its own link over that. **The reference list is no heading, so
the page writes its line itself**, last, from the mark that says `listed` — not from the words, since a
chapter called *References* leaves the same ones. After the `page` call stands `metadata((opens:
false))`, or the text before the first `#` would say *Contents* at its top; it is `false` and not `none`,
because a title that is only a footnote has `none` and `book` and `thesis` draw their line over it.
A `#` in a quote, a list, a task or a footnote is listed. A document with no heading that deep still
gets the page. The page adds no anchor and moves each by the pages it takes.

Every look exports `template`, `divider`, `abstract`, `keywords`, `diagram` and `checklist`, a look for
a document in chapters `contents` as well, and its `template` takes `title`, `author`, `affiliation`, `columns`, `date`, `equations`,
`figures`, `headings`, `citations` and `paragraphs` before the trailing `doc`. That is the
contract, because `core/src/emit.rs:header` names all ten on every call and imports the first two names on every
document, the third on one that opened an abstract, the fourth on one that opened a keywords
block, the fifth on one that drew a diagram and the sixth on one that wrote a task list —
including one only a cited footnote definition carries, since that flag crosses back on the
math flag's path. `contents` stands last in the list, on a document that asked for the page, and then
`#contents(depth: 2)` is the line under the `#show`. A look missing a name would fail the compile with
an error naming neither the document nor the key. **The export list is six, seven in a look for a
document in chapters, and the call is ten** — both front-matter blocks, the diagram, the task list and
the contents page cross as functions beside `divider` rather than as arguments, the last because an
argument stands on every call and two looks have no such page. The call stood at eight from `mpdf-001` Phase 11 until `citations` made it nine
in `mpdf-007` Phase 5 and `paragraphs` ten in `mpdf-001` Phase 21. No golden file pins it, so a test in `core/tests/golden_test.rs` reads
each look's source — a chapter look's together with `chapters.typ` — and asserts it — one needle per
exported name; two needles for `equations`, the parameter and `math.equation`; two for
`figures`, the parameter and `counter(figure.where(kind:`; two for `headings`, the parameter
and `int(headings)`; two for `affiliation`, the parameter and `super(`; and two for
`citations`, the parameter and `harvard-cite-them-right`, the style name only a look that maps
the scheme can carry; two for `paragraphs`, the comparison `paragraphs == "indented"` — the bare
word is in every look's comments — and `first-line-indent`; and two for `checklist`, the export and `checked`, the field a look must
read to tell a ticked task from an open one — knowingly weaker than `super(`, since it names a
field read rather than a call made, and no call is common to every way of drawing a tick —
because the parameter alone is satisfied by a look that takes it and ignores it. `headings`'
second needle is the conversion rather than the comparison: `n.pos().len() <=` is carried by a
look that hardcoded its own depth and never read the key. `affiliation`'s second is the
superscript a marker is rendered as, which no look can carry while printing the names alone.
**`contents` is asked beside that list and not in it**: `#let contents(` is in the source of the three
looks for a document in chapters and not in the two others. That the three pass it on is held by
`core/src/page_tests.rs:every_look_exports_every_name`, which compiles a page.
Each pair leaves the *format* off the list: `(1)` against `1.`, `1.1` against anything else,
and how far beneath the names an affiliation sits, is each look's own call.

`author` and `affiliation` cross as Typst *arrays* — `author`'s elements as `(name: "…", markers:
(…))` dictionaries, through `core/src/emit.rs:typst_authors_or_none` and
`core/src/emit.rs:typst_affiliations_or_none`, neither of them
`core/src/emit.rs:typst_string_or_none`, which renders one literal from an `Option<&str>`.
`core/src/emit.rs:typst_array` gives a one-element array its trailing comma, because `("Iva Po")`
is a parenthesized string and not an array at all, and an absent key crosses as `none` rather than
`()`, because every look guards the title block on the keys being `none`. What crosses is the
relation and never the typography: joining the names into one string here would hand a look a
rendered decision it is supposed to make.

Every look answers `equations` with
`set math.equation(numbering: if equations == "numbered" { "(1)" } else { none })`, at the
top level of the template body with the condition inside the argument. A `set` written
inside a scoped `if` block would compile, emit a valid PDF and number nothing, because it
dies with the block. `(1)` is each look's own choice and they happen to agree; the
emitter writes no format string anywhere. Typst numbers the block form alone, so an inline
formula takes no number and one `$$…$$` span takes one whatever it holds — a multi-line
`aligned` derivation is numbered once, against its lines, not once per line.

**`figures` is answered by three rules per look, and the shape of each is load-bearing.**
`set heading(numbering: …)` **replaces** the plain `set heading(numbering: none)` rather
than joining it: a figure's section prefix is built off `counter(heading)`, which does not
advance while its own numbering is `none` — every figure reads `Table 0.1` — and the later
of two set rules over one field wins, so an old line left below silently no-ops the scheme.
`show heading: it => it.body` reaches the same page and is refused: it leaves
`show heading: set block(…)` nothing to apply to, and a sectioned document's headings lose
their spacing. `article` and `press-release` set that same body in a `block`, below. `show
heading.where(level: 1):` resets `counter(figure.where(kind: image))`, `kind: table` and `kind:
raw` — all three, because each kind runs a counter of its own and a reset naming one hands the
others an advancing prefix with no restart; scoped to level 1, because an unscoped rule restarts
at a `##` and two tables either side of a subheading both read `Table 1.1`. `set
figure(numbering: …)` builds `numbering("1.1", counter(heading).get().first(), n.pos().first())`
under `sectioned` and Typst's own `"1"` under `flat`.

**A heading without a number starts at the edge of its text, which is one more rule in `article`
and `press-release`.** Typst sets 0.3em after a number, and sets it too where the numbering
answers `none`: every heading past the depth, and every one under `plain` with `figures:
sectioned`, would stand 3.0 to 4.2pt to the right.

```typst
show heading: it => {
  let number = if it.numbering != none { numbering(it.numbering, ..counter(heading).get()) }
  if number != none { it } else { block(it.body) }
}
```

`it.numbering` is `none` in a plain document, and `counter(heading).display()` answers content and
never `none`, so neither test is spare. The block takes its spacing from `show heading: set
block(…)` and stays with the text under it by Typst's own rule for headings, and the heading keeps
its anchor and its bookmark. **The rule stands above the one that restarts the counters**: the
later rule runs first and must hand the heading on, and below it a section under `plain` restarts
nothing. The chapter looks need no such rule: `chapters.typ` draws the number of every heading itself,
for the same reason.

**`headings` is answered by the *same* `set heading(numbering: …)` rule, which is why there
is one and not two.** Every look carries it whole:

```typst
set heading(numbering: if headings != "plain" {
  (..n) => if n.pos().len() <= int(headings) { numbering("1.1", ..n.pos()) }
} else if figures == "sectioned" { (..n) => none } else { none })
```

The cap is the closure returning nothing above the depth, and that is what makes it a cap on
the *number* rather than on the heading: a `###` past a depth of `2` carries no number and
the `##` after it still reads `1.2`, where suppressing the element would have cost the
levels below it their numbers too. `numbering("1.1", ..)` repeats its last separator for
arguments beyond the pattern, so one pattern serves all six levels and no look carries six.
**The two keys compose without either knowing about the other**: `figures`' `(..n) => none`
branch exists only to advance `counter(heading)`, and a real numbering function advances it
too — so a `figures: sectioned` document under `headings: 2` reads `1 First`,
`1.1 Background` and `2 Second` beside `Table 1.1`, `Table 1.2` and `Table 2.1`, and
`[](#tab:one)` reads `Table 1.1`. Under `plain` the numbering is exactly the line `figures`
wrote, and where the heading stands is the rule's above. When `headings` arrived that was
measured as byte-identical PDFs across the trees either side of the phase over three documents —
`figures: sectioned`, `figures: flat`, and no block at all — which come to two hashes rather than
three, because `flat` is the resolved default.

**Only the third takes `equations`' ternary-in-argument shape — the bibliography's `set`
under `citations` is its fourth taker — and the difference is the rule kind rather than a
style.** A `set` carries its condition in its argument because a
`set` inside a scoped `if` dies with the block; a `show` rule has no such form, so the
second rule's branch sits inside the closure and the rule itself is installed
unconditionally. Under `flat` all three are inert, measured as byte-identical PDFs across
the trees either side of the phase rather than asserted in-suite: `header` writes the
*resolved* default on every call, so "no key" and `figures: flat` emit identical Typst and
a sibling of `the_two_forms_of_the_default_compile_to_the_same_bytes` could only catch a
wrong default in `frontmatter.rs`. The same instrument held `citations`: the two citation
fixtures, one per look, hash identically either side of `mpdf-007` Phase 5.

**`paragraphs` is answered by three rules per look**, in `template.typ`, `press-release.typ` and
`chapters.typ`, each with its condition behind it, `show par: set par(…) if paragraphs ==
"indented"`, so that under `spaced` nothing is set:

| | article | press release | `chapters.typ` |
| --- | --- | --- | --- |
| `show par: set par(first-line-indent: 1.5em, spacing: …)` | 0.65em | 0.8em | 0.7em |
| `show raw.where(block: true): set par(spacing: …)` | 12pt | 12.1pt | 12.65pt |
| in `show footnote.entry`, the first with `spacing` alone | 0.5em | 0.5em | 0.5em |
| in the same, the second | 10.8pt | 10.45pt | 10.75pt |

The first closes the gap to the look's own leading. It is a `show` rule and not a `set` because
Typst takes the gap around a list, a block of code, a table and an equation, between the items of
a loose list and between two references from the paragraph setting around them, and a plain
`set par` closes all of those; a quote has a gap of its own that neither form moves. The second
gives code back the text's gap: code sets smaller, so its own is smaller, and the larger of two
neighbours counts. The third is there because a note is set in its own size and leading. **Known
cost: two blocks of code with nothing between them stand further apart** under `indented`, by
1.2pt, 1.65pt and 1.72pt, and in a note by 1.46pt in the chapter looks alone.

What is set in is a paragraph that follows a paragraph, by Typst's own rule, and that holds inside
a quote, an abstract, a list item, a task and a note, each at its own size. What follows anything
else begins at the margin, the words after a display equation inside a paragraph among them. **A
diagram that floats is not between the two paragraphs around it**, so the second is set in. Tests
in `core/src/page_tests.rs` compile each kind of block between paragraphs under both values, in
every look at one and two columns, and compare every mark on the page.

A caption crosses no argument at all, and neither does a group — **with one exception, a
diagram's**. Whether a figure floats is set when it is built, through `placement` and
`scope`, and a diagram's depends on its width against the page, which exists only at layout
time, so the look builds that figure and the caption and the name cross into `diagram` to
reach it. The look still styles that caption with the rules below. Each look carries
`set figure.caption(…)`, `show figure: set block(…)`, `show figure.caption: …`,
`show figure: set grid(gutter: …)`, `show figure.where(kind: raw): set align(left)` and
`show figure.caption.where(kind: raw): …` of its own, plus one rule that reaches past a
figure entirely — `show raw.where(block: true): set block(inset: …)`. Neither front-matter
block crosses an argument either, and both answer in a `#let` rather than a `show`: the
article look floats each with `place(top + center, scope: "parent", float: true)` — the
title block's own shape, so the three stack in source order and whichever of the two the
author wrote first is set first — at 80% of the text width, the abstract under a centred
bold `Abstract` label and the terms under a bold-italic `Keywords:` run-in. The press
release sets the abstract as a standfirst under the masthead rule and prints no label, a
press release having a lede rather than an abstract, and does label the terms in the same
bold italic: a bare comma list under a lede reads as a stray sentence rather than as index
terms. The chapter looks' two are above. **The separator between two terms
is each look's own**, applied with `join` over the array the emitter hands over, which is
why `core` writes no separator at all. **No label is a `heading`**, on
the reference list's own reasoning: one heading more than the markdown wrote withdraws every
anchor `core/src/lib.rs:anchors_from` reports, and would take a section number under
`headings` and restart every figure counter under `figures: sectioned`. All seven `show`
rules, and the one on a heading without a number in two looks, reach Typst elements the way every
look already reaches `raw` and `table.cell`, so the contract stays at seven. **The first four are
kind-agnostic in every look**, which is what styled and numbered a captioned table, a captioned
listing and a group the day the emitter first emitted one, with no look edit at all. **The fifth
and sixth are the only `.where(kind: …)` *rules* in any look** — `figures`' counter reset names
all three kinds, but through `counter(figure.where(kind: …))`, which is a selector rather than a
rule.

**Where a listing sits is three rules together and none is redundant.** `figure` centres its
body, which an image and a table want and code cannot have, so a captioned listing would
otherwise stand where its uncaptioned twin does not: the fifth sends it back, caption and
all, and a group of listings with it. The seventh then moves *both* twins 2em off the prose's
edge — on `raw` rather than on the `figure`, because a figure rule reaches only the captioned
one and would part the two edges again. The sixth carries the caption after the body, which
neither of the others can, since a caption is not a `raw` block. The two `2em` resolve
against two sizes, the code's and the caption's, so what a new look inherits is "the
caption sits on the block's edge" rather than "both numbers are 2em".

Each look answers for itself: the article separates the number from the words with a full stop,
as the chapter looks do, and the press release with a dash, all set the caption beneath, the gutters
differ, and they agree on where a listing sits because how code is read is not house style. The
gutter rule is not optional — Typst's own default is zero, so two members would touch. Four
tests in `core/tests/golden_test.rs` hold these, by needles over each look's source: `show
figure` and `figure.caption` for the caption, `set grid(gutter:` for the gutter, keyed to the
exact phrase because every look already carries `show figure: set block(…)`,
`figure.where(kind: raw): set align(left)` for the alignment — **the whole rule**, since
`figures`' counter reset puts the selector alone in both files and a needle keyed to it passes
with the rule deleted — and `raw.where(block: true)` with `figure.caption.where(kind: raw)` for
the inset. The caption's position, the gutter's value, the alignment's direction and the
inset's length are deliberately not needles.

**An eighth rule, `show bibliography:`, draws the label above the reference list**, and it is
not optional either: the emitter writes `title: none`, so without it the list runs straight on
from the last paragraph unlabelled. Every look draws "References" and none draws a `heading` —
a heading here is exactly what `title: none` exists to prevent. Each sets it to its own rhythm:
the article at 1.2em with its heading's spacing, the press release at 12pt and further from the
text, the chapter looks as an opening of their own with no label, on a new page. In the article and
the press release the label's block is `sticky`, as Typst's own headings are, so it goes to the next
column or page where no line of its list has room under it. A fourth needle, `show
bibliography`, holds that each look answers the question; that the label is not a heading is
held by `a_bibliography_withdraws_no_heading_anchor` instead, which compiles a one-heading
document under each look and asserts exactly one anchor comes back — stronger than any needle
over the source could be.

The article's title block uses `place(scope: "parent", float: true)`, which lifts it out of
the column grid so it spans the page; Typst supports that scope only together with `float`.
The authors run on one line, comma-separated, each name carrying its markers as one `super()`; the
affiliations set directly beneath them, one to a line, each behind the number that points at it;
the date sets beneath the block. The press release sets its dateline above a flush-left title over
a `divider`, in one column, so its masthead reads date, title, authors, affiliations. Every look
omits its title block when `title`, `author`, `affiliation` and `date` are all absent — each joins
that test, because a key the author wrote that reached no page would vanish.

**Whether a marker reaches the page is the look's, read off the data rather than off a key.** All
compute it the same way, `author.any(one => one.markers.len() > 0)`, and apply the one answer to
the names and the affiliations together, so a one-affiliation document that wrote no marker prints
none rather than a `¹` for a relation its author did not need to state. With **no** affiliation the
suppression is not the look's at all: `resolve_affiliations` has already cleared the data they read,
so none decides anything. Each look answers the typography for itself — the article sets its
affiliations italic, as `novel` and `thesis` do, the press release upright, the byline above them
being already italic there, and `book` upright.

**How far apart that block sets its lines is a value, and no needle pins it** — the rule that
keeps a caption's separator and a listing's inset off the needle lists. Each look picks its
own: a `v()` per run in the article, carried on the run rather than on its index since which
of the four are present varies, and `above:` on each of the press release's author and
affiliation blocks, which sits there because the title block's `below:` also governs a
title-only document's gap to its `divider`. Lowering any of them would put one run back into
the descenders of the one above and nothing in the suite would say so. The joins are read by hand, with `pdftotext -bbox`, and they are
the joins *between* keys: a wrapping headline sets its own two lines tighter, deliberately.

Every look carries `show table.cell.where(y: 0): strong`, which sets a table's header row in
strong type. A GFM table
has exactly one header row and it is always the first, so row zero is the header by
construction. Typst's own default sets it in body type, which would flatten a distinction
the markdown source draws.

A footnote gets no rule, for the reason lists and quotes get none: the Typst default
already sets one apart, with a superscript marker, a separator, and the note at the foot
of the column that holds the reference — the column, not the page, because the composer
keeps its footnote insertions per column.

## The world

`core/src/lib.rs:TypstWorld` holds `main.typ`, every bundled template, the file the chapter
looks share, the math prelude, and the images the document names, all under
`VirtualRoot::Project`. The prelude and `chapters.typ` are bound beside the looks rather than
as two of them: a `Template` variant would make either selectable from the `template`
frontmatter key. It implements no package resolution, so no import can reach the network on any
target. It binds every look rather than the selected one, so the walk never has to plumb its
choice out: the looks are compile-time constants either way, and
`core/src/lib.rs:template_source` maps each `Template` variant to its `include_str!`, so the
same enum drives the filename and the bytes.

An asset rides that same virtual filesystem rather than a channel of its own, because
`World::file` already serves the templates from it. `main.typ` sits at the virtual root,
so a relative path in the generated source resolves to the file id built from that same
path, and `collect` keys the map by it. `World::source` is untouched by the assets — an
image is never Typst source — which is what keeps the import story exactly as it was.

Fonts are embedded with `include_bytes!` from `core/assets/fonts/`: five faces from one
Libertinus release, so their metrics agree, under the OFL. Serif Regular, Bold, Italic and
BoldItalic carry body text; Libertinus Mono carries `#raw`, which every look names in a
`show raw` rule. NewCMMath-Regular carries math and is the sixth, under the GUST Font
License beside them — a math font is a different kind of file, carrying an OpenType MATH
table, and without one Typst has no glyph for a variable or a Greek letter and a formula
sets as a row of boxes. It registers under the family Typst's own default math asks for,
so no look names a math family. Every face the dialect can
reach is bundled, because Typst renders the closest match it finds and synthesises none —
without the italic, `#emph` would come out as body text. No target discovers fonts from
the OS, so the same markdown compiles to the same PDF on every machine.

`World::today` returns `None`. The spec's §2 lists the current date among what the world
supplies, but an OS clock would break the same section's no-OS-access rule and make the
PDF differ between machines — silently, because this call touches the compile alone and never
the emitted source, so the golden files would stay byte-stable over a PDF that differed by
machine. Every look does typeset a date, and takes it from the frontmatter's `date` key: the
author writes the dateline.

## The heading anchors

`core/src/lib.rs:md_to_pdf_with_anchors` returns a `core/src/lib.rs:Rendered` — the bytes,
and one `core/src/lib.rs:Anchor` per heading pairing the markdown line with the page its
compiled form landed on. **The anchor is a heading because the Nth markdown heading is the
Nth compiled one outside a note**, so no source map is needed and, load-bearing, **the emitter writes
nothing for it**: `core/src/emit.rs:Walk` records each heading's line in a `headings` field
that never reaches the output, so no golden file moves.

The pages come from the compiled document's own introspector, queried for `HeadingElem` and
resolved to a page each. **The extraction is inline in that function and cannot be factored
out**: `typst` re-exports `typst-library`, `typst-syntax` and `typst-utils` and not
`typst-layout`, so the document's type is unnameable here — method calls on the inferred
value work, a helper taking it as a parameter would need a new pinned dependency. The PDF
export comes *before* the query for the same reason: it is what pins that type.

**A heading inside a note is left out first, and has no anchor.**
`core/src/emit.rs:collect_definitions` walks it into a `Walk` that is discarded, and its content
is spliced in at the *reference*, so the document typesets a heading the walk never counted.
`core/src/lib.rs:headings_in_notes` finds each in the generated source, inside a call of
`footnote` at any depth. They are not counted, because how often one is typeset is Typst's to
know: a note in a table's head is set again on every page, and one in a float may not be set. It
is one pass over the syntax tree; a lookup for each heading grows with the square of the document.

`core/src/lib.rs:anchors_from` then pairs the two collections **by ordinal, and answers nothing
when their counts differ**. That is a guard: no document is known to reach it. Two limits,
recorded: it catches one extra or one missing and not one of each, and what it guards is a
consumer's mis-scroll rather than a wrong document — no byte of the PDF depends on it.

## The CLI

**Two crates on crates.io, one binary.** `md2pdf-core` is the library and `md2pdf-cli` is
the front end that wraps it; `cargo install md2pdf-cli` puts a binary called `md2pdf` on
`PATH`, which is how anything outside this workspace reaches the compiler — Letur's
browser harness among them, which compiles every document it serves through it and
installs it with `--locked`, because it then compares what came out. The registry name
`md2pdf` belongs to an unrelated project, which is why neither crate carries it and the
binary does. Both manifests name `repository`, `readme` and `keywords` for the crate page,
and `cli/Cargo.toml`'s dependency carries a `version` beside its `path`: a published crate
cannot depend on a path, and `cargo publish` refuses it outright without one.

**Each package carries four licence artifacts, and three of them are symlinks.** `LICENSE`
and `THIRD-PARTY-LICENSES.md` sit at the repository root and are linked into `core/` and
`cli/`, which cargo resolves into the archive as ordinary files — one file of truth, no
copy to keep in step. They travel because the binary is statically linked: Typst, `mitex`,
merman and 370-odd other crates are compiled into `md2pdf` rather than installed beside it, so
their terms follow it and their text has to as well. `THIRD-PARTY-LICENSES.md` is
generated by `tools/third-party-licenses.py` from the resolve graph and is deliberately a
superset of what any one feature selection compiles. The two font licences are the fourth
and are not symlinks: `core/assets/fonts/OFL.txt` and `GUST-FONT-LICENSE.txt` sit inside
the package already, beside the faces they cover. **The binary is a fourth reader of the
same four files**: `cli/src/main.rs:licenses` compiles all four in with `include_str!` and
`--licenses=full` prints them, so the text reaches someone holding an executable and no
crate around it.

`md2pdf input.md [-o output.pdf] [--emit-typst] [--fetch]`, or `md2pdf
--licenses[=notice|=full]`, the one invocation that needs no input. The positional is an
`Option` carrying `required_unless_present`, and it needs both: `clap_derive` infers
`required(true)` from a non-`Option` field, which collides with the attribute, and the
attribute is what keeps clap's own message for a bare `md2pdf`. **`--licenses` has two
forms and prints something different in each.** Bare, or `=notice`, it prints
`cli/src/main.rs:NOTICE` — 47 lines of hand-written prose saying what the binary carries
and under what terms: Typst and `mitex` compiled in under Apache-2.0 and merman under MIT
or Apache-2.0, five Libertinus faces under the OFL and one NewCMMath face under the GUST
licence, the crate graph in one paragraph — naming the four MPL-2.0 crates merman's
`lol_html` brings, copyleft per file and unmodified, and where their source is — and the
sentence that this records provenance and is not legal advice. `=full` prints the four
files `cli/src/main.rs:licenses` joins — this program's MIT text, the two font licences
each under its filename, and `THIRD-PARTY-LICENSES.md`, joined by blank lines. Both return
before any file is read, so a positional given beside the flag is ignored and there is no
path on which either can fail. **`require_equals` is what keeps that true of the
positional**: without it clap takes the next bare token as the value, so `--licenses
extra.md` would exit 2 on an invalid value instead of 0 — the cost being that `--licenses
full` with a space prints the notice and ignores `full`. A value outside the set is clap's
own exit 2 naming both. **Every fact in the notice is derived by the suite from the file
that holds it** — the table in `THIRD-PARTY-LICENSES.md` for the three versions, the crate
count, the licence terms and the MPL-2.0 crates, `core/assets/fonts/` for the two face
counts — so the prose cannot drift from the resolve without a test failing. The copyleft
check is a function a second test hands three failures: a copyleft term other than
MPL-2.0, an MPL-2.0 crate the notice does not name, and "None is copyleft". Without `-o`
the PDF lands at the input path with a `.pdf` extension. `--emit-typst` prints the Typst
source and ignores `-o`; that output imports the selected look, which exists only inside
the world, so it serves inspection and not a standalone `typst compile`.

`cli/src/main.rs:read_sections` runs first and on every path, `--emit-typst` included: the
markers are in the master's own text, so the sections are read before anything is asked
about the document they assemble into. A section that will not read is exit 1 naming the
resolved path, the line the master named it on, and the message the OS gave.

`cli/src/main.rs:read_assets` fills the rest of the shopping list, on both remaining
channels, and carries the sections out on the same array: each path joins the parent
directory of the input file, so a figure is found beside the document and not beside the
current directory, and a repeated path is read once — **a section's own images included**,
since `core` wrote the folder into the path before this saw it. The asset keeps the path the
markdown wrote, never the resolved one, because that is the name the generated source
asks for. A file that will not read is exit 1 naming the resolved path, the line, and the
message the OS gave. The bibliography is read first, from `bibliography_path` rather than
from the image list, because it is one frontmatter value that no walk would ever meet and
the line it names is the earliest in the file. `--emit-typst` returns before that call but
after the sections, so emission reads no file on either channel, fetches nothing, and works
on a document whose figures and whose bibliography are absent.

**`--fetch` is the one way the binary reaches the network, and it is off by default**
(`mpdf-002` OQ-3). Without it an image whose `is_url()` holds is skipped, never joined onto
the directory, so `core`'s own `no image fetched for '…'` names it, and `main` prints
`hint: pass --fetch to download images named by a URL` under that refusal alone: `run`
fails with a `Failure` whose `hint` only `Error::UnfetchedImage` without the flag fills, so
every other message is byte-identical. With it, each distinct URL is one blocking GET by
`cli/src/main.rs:fetch_image`, in document order beside the file reads, on the agent
`fetch_agent` builds at the first URL, and the bytes ride out under the URL. A failure is
exit 1 as `cannot fetch {url} for the image {location}: {reason}`: a status outside 2xx as
`404 Not Found`, or the bare code where there is no reason phrase; the cap as
`larger than 20 MB`; anything else as `ureq::Error` displays it. This runs before `core` and
stops at its first failure, so a later unreadable file or failed fetch is reported ahead of
an earlier skipped URL: the earliest-line rule holds inside `collect`, not across the two.

**Eight guards, each a named constant or an explicit call rather than a client default:**
the opt-in; two schemes, since `core` refused every other and `ureq` refuses one in a
redirect's `Location`; `FETCH_TIMEOUT`, 30 s as the global timeout, which bounds the body
read too; `FETCH_LIMIT`, 20 MB, read with `limit(FETCH_LIMIT + 1)` because `LimitReader`
refuses a body that *reaches* its limit; `MAX_REDIRECTS`, 10, although it is the default;
2xx only, by `http_status_as_error(false)` and `is_success()`, where `ureq`'s own check
would pass a 304 through as an empty body; no state, meaning no cookie store, no cache and
nothing on disk; and no trust in `Content-Type`, because `core`'s byte check is the
authority. `ureq` is built with `default-features = false, features = ["rustls"]`: bundled
webpki roots, and no `gzip`, whose decoder sits outside the cap, so the cap counts exactly
the bytes `core` is handed. **Proxies the environment names are honoured, as a decision**:
`ureq` sends every fetch through the first of `ALL_PROXY`, `HTTPS_PROXY` and `HTTP_PROXY`
that is set, in either case, with `NO_PROXY` exempting hosts, so every test that fetches
removes all eight variables.
