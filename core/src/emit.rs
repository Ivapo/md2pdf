//! Walks the pulldown-cmark event stream and emits Typst markup.
//!
//! Two rules keep the dialect honest. The emitter escapes every character that
//! Typst markup mode interprets, so body text reaches the PDF verbatim. And a
//! construct outside the dialect is an error that names the construct and its
//! line, never a silent drop.
//!
//! Nested blocks need indentation, and the walk writes into a stack of buffers
//! to get it. A list item and a block quote each open a buffer and indent it as
//! they close, so nothing is ever indented while it is being written. That is
//! what lets `escape_into` keep reading an un-indented line, and it is why a
//! code block, which reaches Typst as one line holding a string literal, cannot
//! be corrupted by the indentation around it.
//!
//! One document takes two walks of the same stream. Typst takes a footnote's
//! content at the reference site, and a markdown definition may sit after the
//! reference that cites it, so `collect_definitions` translates every
//! definition first and `emit` then writes the document.

use std::collections::{HashMap, HashSet};
use std::ops::Range;

use pulldown_cmark::{
    Alignment, BrokenLink, CodeBlockKind, CowStr, Event, LinkType, Options, Parser, Tag, TagEnd,
};
use typst::syntax::{PathError, VirtualPath, is_id_start};
use unicase::UniCase;

use crate::diagram::{self, Diagram};
use crate::frontmatter::{self, Author, Contents, Equations, Frontmatter, Listed};
use crate::math;
use crate::sections::Sources;
use crate::{BibliographyRef, Error, ImageRef, Location, Result};

/// Characters that Typst markup mode interprets inside a text run.
///
/// The spec names all of these except `~` and `/`. `~` is a non-breaking space
/// in Typst, and `//` opens a line comment, so both would change the rendered
/// text if they passed through unescaped.
const SPECIAL: &[char] = &[
    '\\', '#', '$', '*', '_', '`', '@', '<', '>', '[', ']', '~', '-', '+', '=', '/',
];

/// The file the math prelude is bound under, and the name the import writes.
///
/// It sits beside `main.typ` in the same virtual root the looks resolve in, so
/// the import needs no path of its own. `core/src/lib.rs` binds the bytes.
pub(crate) const PRELUDE_NAME: &str = "math.typ";

/// What the prelude defines, in the order the import lists them.
///
/// The names are written here rather than imported with `*` because Typst
/// searches user scopes before the library: a glob would shadow `image`, `table`
/// and `raw` — all of which the emitter calls — for the whole document. Naming
/// them also keeps this list and `core/assets/math.typ` in step, since a name in
/// one and not the other fails the compile.
const PRELUDE_NAMES: &str =
    "aligned, bmatrix, diff, matrix, mitexmathbf, mitexsqrt, negthinspace, pmatrix, sect, vmatrix";

/// The file extensions Typst's own `determine_format_from_path` names.
///
/// An extension outside this table is a construct error at the image arm, so
/// every local path that survives the walk has an extension the table names.
/// That is what lets the pre-compile check say "the extension decides the
/// format" and mean it. A URL is not a file name and is not read for one: its
/// bytes must hold some format in this table, whichever it is.
///
/// **It is public, and `crate::IMAGE_EXTENSIONS` re-exports it.** A caller that
/// wants to know which files this dialect will accept as a figure — the desktop
/// app's file panel is the one that asked — must read this list rather than
/// write a second one beside it, or the two drift and a perfectly legal `.jpg`
/// becomes invisible to the window that would compile it.
pub const IMAGE_EXTENSIONS: &[&str] = &["png", "jpg", "jpeg", "gif", "webp", "svg", "svgz", "pdf"];

/// One list the walk is inside.
struct ListFrame {
    /// The next item's number, for an ordered list; `None` for a bullet list.
    /// Every item carries its own number, so a start other than `1` needs no
    /// separate mechanism and nothing depends on how Typst continues a counter.
    next: Option<u64>,
    /// Whether the items are separated by a blank line in the output.
    loose: bool,
    /// Each item, already laid out under its marker — or, for a task item, its
    /// content alone, since the box the look draws is what stands in front of it.
    items: Vec<String>,
    /// Whether each item carried a task list marker, and which, parallel to
    /// `items`.
    ///
    /// **The marker is recorded, not written.** The box replaces the bullet, and
    /// Typst's `list` sets its marker per list rather than per item, so a list
    /// of task items crosses whole as one `checklist` call and the look lays it
    /// out. `Start(Item)` opens the slot and the marker arm fills it.
    marks: Vec<Option<bool>>,
}

/// The table the walk is inside.
///
/// A GFM table never nests, so one frame serves the whole walk, as one slot
/// serves a code block. The parser pads a short row with empty cells and drops
/// the excess, following GFM, so every row arrives with the header's cell count
/// and the emitter counts nothing itself.
struct TableFrame {
    /// One entry per column, from the delimiter row.
    align: Vec<Alignment>,
    /// The cells of the row being read.
    cells: Vec<String>,
    /// The header row, filled when the head closes.
    header: Vec<String>,
    /// Every body row, each cell already translated.
    rows: Vec<Vec<String>>,
}

/// What the walk is directly inside, for the one question that needs the answer:
/// whether a paragraph is a list item's own child.
enum Container {
    Item,
    Quote,
}

/// The alt text being flattened out of one image's content.
///
/// CommonMark reads alt text as the plain text of everything inside the image,
/// which is what pulldown-cmark's own HTML renderer implements, and Typst's
/// `alt` is a plain string too. So the walk collects rather than emits between
/// the image's two events.
struct AltCapture {
    /// The name the generated source asks for: the path a local image landed
    /// on, or [`remote_name`] of a URL.
    path: String,
    /// Whether the image opened its paragraph. Half of the standalone test; the
    /// next event settles the other half.
    opened: bool,
    /// The text collected so far.
    text: String,
    /// How many nested images are open. A nested image flattens by the same
    /// rule, so its own end event must not close the capture.
    depth: usize,
}

/// A block the walk has already written that a caption can attach to, and where
/// it sits.
///
/// Three constructs reach this: a standalone image, a table and a code block.
/// A caption looks *back* at one; nothing is ever held forward waiting for a
/// caption. The flush timing in `step` is load-bearing for `Walk::finish`, for
/// `collect_definitions`, and for `Walk.para`'s offset, so it does not move, and
/// a rewrite of what was written costs none of them anything.
///
/// The record is verified where it is spent rather than invalidated from the
/// walk's other arms, which rests on a property of the whole file: every write
/// into a `bufs` frame is an append, except the truncates that spend a record —
/// the splice below is one, and it updates this record in the same breath — and
/// three inserts. One is the label an equation's name writes. It is a narrower
/// exception than it looks: it lands at the end of a *live* [`Equation`] record,
/// so by liveness nothing but separator newlines stands after it in that frame,
/// and no offset read afterwards points past it. Another is the `\` that
/// [`escape_after`] puts before a full stop already written. That stop is the
/// last byte of the buffer, and prose no record covers, so nothing points past
/// it either. The third is the `#[` a heading's end puts before the heading's
/// words, with the `\` of a number that begins them. It can move one record, that
/// of an equation in the same heading, and that record is dead: the `]` the same
/// arm writes stands after it.
struct Figure {
    /// How deep the buffer stack was when the call was written.
    depth: usize,
    /// Where the call begins in that frame.
    start: usize,
    /// Exactly what stands there, checked before the point is spent.
    written: String,
    /// The same call without its `#`, which is what a `#figure(…)` wraps — or,
    /// for a diagram, what its caption extends.
    ///
    /// Stale once `captioned` is set, and unread after that: one construct
    /// takes one caption, so a spent point is never wrapped a second time.
    body: String,
    /// Whether a caption has already spliced here.
    ///
    /// This does not fall out of the three checks in [`Figure::live`]. A
    /// spliced region carries `#figure(…)`, which the content check accepts, so
    /// without this flag a second `: ` line would print as prose where the
    /// dialect names an error.
    captioned: bool,
    /// What a caption makes of the call.
    splice: Splice,
}

/// What a caption makes of a recorded call, which is one of two things.
///
/// **Every block but a diagram is wrapped**: the emitter builds the `#figure`
/// and the look styles it with a `show` rule, so the caption crosses no
/// argument. **A diagram's call takes the caption itself**, because the look
/// has to build that figure: whether it floats across the page is set when the
/// figure is constructed, through `placement` and `scope`, and it depends on
/// the diagram's width against the page, which exists only at layout time,
/// inside the look. A `#figure(diagram(…), …)` written here would fix both
/// before the look could decide anything. `mpdf-012` records the exception.
#[derive(Clone, Copy)]
enum Splice {
    /// `#figure(call, caption: […]) <name>`.
    Wrap,
    /// `#diagram(…, caption: […], name: label("…"))`.
    Diagram,
}

impl Figure {
    /// Whether the recorded point is still the thing it recorded.
    ///
    /// The rule is [`still_standing`]'s, which an [`Equation`] shares: a caption
    /// is a paragraph away from the block it captions, so the separator
    /// newlines the paragraph arms push are the one thing allowed after the
    /// call. Anything written in between — a heading, a rule, prose, an inline
    /// image — kills the record, and so does a buffer frame opened in between.
    fn live(&self, bufs: &[String]) -> bool {
        still_standing(bufs, self.depth, self.start, &self.written)
    }
}

/// A display equation the walk has already written, and where it sits.
///
/// The same argument as [`Figure`], and since Phase 12 the same rule: the name
/// rides the closing `$$`, or stands on the line below it, or in the paragraph
/// below that, and what bounds it is that everything between is the separator
/// newlines the paragraph arms push. Phase 4 had dropped that allowance on the
/// ground that a label is adjacent where a caption is a paragraph away, which
/// priced the mechanism and not the rule an author has to hold: a caption's
/// own name already stood on a continuation line, and the asymmetry was a rule
/// no one could keep. A `SoftBreak`'s newline between the fence and the group
/// is no longer enough to leave it prose; prose, a heading, a rule or an image
/// between them is.
///
/// Nothing is held forward waiting for a name, for the reason `Figure` records
/// at length: rounds 2 to 4 of Phase 1 each measured a different construct
/// broken by holding a call across an event, and nothing here needs a hold,
/// since the equation is already written when the name arrives. The label is
/// *inserted* at the record's own end rather than appended, because a paragraph
/// away the buffer already holds the separator newlines, and an append would
/// put the label after the break, where Typst attaches it to something else.
struct Equation {
    /// How deep the buffer stack was when the equation was written.
    depth: usize,
    /// Where it begins in that frame.
    start: usize,
    /// Exactly what stands there, checked before the point is spent.
    written: String,
}

impl Equation {
    /// Whether the recorded span still stands, with nothing but separator
    /// newlines after it — [`still_standing`]'s rule, shared with [`Figure`].
    fn live(&self, bufs: &[String]) -> bool {
        still_standing(bufs, self.depth, self.start, &self.written)
    }

    /// Where the label goes: the byte just past the span, which is the end of
    /// the buffer in the adjacent case and before the separator newlines in
    /// the others.
    fn end(&self) -> usize {
        self.start + self.written.len()
    }
}

/// Whether a recorded span still stands where it was written.
///
/// Three conditions, all read here and none maintained at a distance: the
/// same frame is on top, the region still carries what was written, and
/// everything after it is the separator newlines the paragraph arms push —
/// `SoftBreak`, `Start(Tag::Paragraph)` and `End(TagEnd::Paragraph)` push one
/// each, so a line below and a paragraph below both pass. Anything else in
/// between — a heading, a rule, prose, an inline image — fails the third, and
/// a buffer frame opened in between fails the first. [`Figure::live`] and
/// [`Equation::live`] are both this function, so the two cannot drift apart.
fn still_standing(bufs: &[String], depth: usize, start: usize, written: &str) -> bool {
    bufs.len() == depth
        && bufs[depth - 1]
            .get(start..)
            .and_then(|rest| rest.strip_prefix(written))
            .is_some_and(|tail| tail.bytes().all(|byte| byte == b'\n'))
}

/// The caption paragraph being collected, over the figure it will attach to.
struct Caption {
    /// The line the `: ` sits on, which every refusal here names.
    line: usize,
    /// The caption's own text, unescaped, for the `{#name}` test.
    ///
    /// The escaped form in the buffer cannot serve: `escape_into` turns the `#`
    /// of a name into `\#`, and the check is on what the author typed.
    text: String,
}

/// One caption paragraph, read.
///
/// What a `: ` line says once its `{#name}` group has left the text: the
/// escaped markup a `caption:` argument takes, and the name the label takes.
/// A single construct spends this at once; a group holds one until its closer,
/// which is the whole of why the reading is a step of its own.
struct Words {
    /// The line the `: ` sits on, which a refusal over the caption names.
    line: usize,
    /// The caption's markup, escaped, with the name group gone.
    content: String,
    /// The name that rode the line's end.
    name: Option<String>,
}

/// The `:::` group the walk is inside, and what it has collected.
///
/// A group is a figure with more than one member, which no arrangement of the
/// `: ` marker can express: that marker attaches to the construct immediately
/// above it, so nothing spells "these two images are one figure, with one
/// number and one caption".
///
/// It needs no second notion of what a member is. [`Figure`] already records
/// every captionable construct's bare call, so a group takes a `body` each time
/// a record is made while it is open, and the three member kinds are the three
/// a caption reaches by construction.
struct Group {
    /// The line the opener sits on, which every refusal over the group names.
    line: usize,
    /// How deep the buffer stack was when the opener stood.
    depth: usize,
    /// Where the opener's paragraph begins in that frame, which the closer
    /// truncates back to.
    start: usize,
    /// Each member's bare call, in the order the author wrote them.
    members: Vec<String>,
    /// The caption the group's own `: ` line carried.
    ///
    /// It is the last block before the closer, so a member taken while this
    /// stands is refused: a `: ` line after a member is exactly the spelling a
    /// subcaption will want, and letting it through as prose would ship a
    /// meaning a later phase would have to take back.
    caption: Option<Words>,
}

/// The `::: abstract` block the walk is inside.
///
/// A sibling of [`Group`] and never one, which is what keeps a figure's
/// machinery away from it: no caption attaches, because `step`'s caption arm
/// asks whether a group is open or a record is live and this is neither; no
/// number, no `<name>` and no counter, so `figures: sectioned` cannot be
/// perturbed by an abstract.
///
/// It carries no members. The closer wraps the prose the walk already wrote
/// between the delimiters, exactly as [`close_group`] wraps the calls its
/// members left, and on the same arithmetic.
struct Abstract {
    /// The line the opener sits on, which every refusal over it names.
    line: usize,
    /// Where the opener's paragraph begins in the document body, which the
    /// closer truncates back to.
    ///
    /// **No depth rides beside it, where [`Group`] carries one.** A group may
    /// open in a list item or a block quote, so it has a frame to be keyed to
    /// and one to be retired with; an abstract is refused anywhere but the top
    /// level, so the frame it opens in is the document body and nothing can pop
    /// it out from under this offset.
    start: usize,
}

/// The `::: keywords` block the walk is inside.
///
/// [`Abstract`]'s sibling in shape and its opposite in what the closer does
/// with the region: an abstract wraps the prose it holds, and this reads the
/// prose it holds, splits it on `;` and discards it. Both are refused anywhere
/// but the top level, so neither carries a depth.
///
/// **The terms cross as content and nothing here escapes them.** The walk has
/// already run `escape_into` over the region by the time the closer sees it,
/// and `;` is not in [`SPECIAL`]. The one `;` that does get a `\` stands
/// straight after a call, and every call is refused in here, so the separator
/// is never escaped and the split is safe under the plain-text rule.
struct Keywords {
    /// The line the opener sits on, which every refusal over it names.
    line: usize,
    /// Where the opener's paragraph begins in the document body, which the
    /// closer truncates back to.
    start: usize,
}

/// One name a walk declared, and what declared it.
struct Declaration {
    name: String,
    /// The line the caption sits on, or the line an equation's name group does.
    line: usize,
    /// Whether a display equation declared it, rather than a caption.
    ///
    /// A reference to an equation fails the compile unless the document numbers
    /// its equations, and Typst's message names neither line nor key. This is
    /// what lets `check_references` name both.
    equation: bool,
}

/// The names one walk declared, and the names it referenced.
///
/// A `Vec` on both sides rather than a map and a set, and that is a decision
/// rather than an oversight: where several references are refused, the error
/// is the one on the earliest line, and "the first" out of a set varies between
/// runs. The document holds a handful of names, so the linear scans cost
/// nothing a hash would save.
#[derive(Default)]
struct Names {
    /// Each declared name, the line that declared it, and what did.
    declared: Vec<Declaration>,
    /// Each referenced name and the line its link sits on.
    referenced: Vec<(String, usize)>,
    /// Each citation key this walk wrote, and the line its `[@…]` sits on.
    ///
    /// It travels with the two above rather than beside them, because it needs
    /// exactly what they need: a walk of a footnote definition collects these
    /// and is then discarded, so a citation that appears only inside a footnote
    /// must reach the document's walk on the [`Body`] its reference splices in.
    ///
    /// **The refusal it feeds cannot be raised where the citation is written.**
    /// `collect_definitions` never parses the frontmatter — the metadata block
    /// sits outside every definition — so its `front` is the default one, and a
    /// missing-bibliography test inside the walk would refuse a citation in a
    /// footnote of a document that names a bibliography perfectly well.
    cited: Vec<(String, usize)>,
}

/// The link the walk is inside, held while its text is collected.
///
/// Whether a link's text is empty is knowable only at its end event — the same
/// shape as an image's form, which `pending` settles one event late. So the
/// start arm parks the destination here and opens a frame, and the end arm
/// writes either the reference or the link.
struct LinkFrame {
    /// The destination the emitter would write, scheme included.
    url: String,
    /// The line the link opens on, which a refusal over it names.
    line: usize,
    /// Which shape of link the parser read.
    ///
    /// A citation arrives as an unresolved shortcut or collapsed reference whose
    /// destination the callback wrote, and that is half the discriminator. It
    /// rides `Tag::Link` at `Start` while the emitter decides at
    /// `End(TagEnd::Link)`, so it is carried here rather than read at the end.
    link_type: LinkType,
}

/// Everything one walk of the event stream carries from event to event.
///
/// These were locals in one loop body. Grouping them is what lets that body be
/// a function of its own, which a walk that must catch an error, keep it, and
/// carry on to the next event needs: a `?` inside a loop body cannot do it.
struct Walk {
    /// The buffer stack. The base buffer is the document body; a list item, a
    /// block quote and a table cell each push one of their own and pop it as
    /// they close.
    bufs: Vec<String>,
    /// What the walk is directly inside.
    containers: Vec<Container>,
    /// Every list the walk is inside, outermost first.
    lists: Vec<ListFrame>,
    /// The code block the walk is inside: its language tag and its content.
    code: Option<(Option<String>, String)>,
    /// The table the walk is inside.
    table: Option<TableFrame>,
    /// Whether the walk is inside the frontmatter block.
    in_metadata: bool,
    /// The frontmatter text, laid out at the lines the author wrote it on.
    ///
    /// **The layout is why this is padded rather than concatenated.** The
    /// accumulator is never cleared, so a document carrying a second `---` block
    /// hands `frontmatter::parse` both blocks at once — which is what makes a key
    /// repeated across them a duplicate, and the behaviour a document may rely
    /// on. Concatenated end to end, the second block's keys sit at the first
    /// block's line numbers and every message about them names a line the author
    /// cannot find. Padded with the blank lines that stood between them — which
    /// `frontmatter::parse` skips without consuming a key — every key is reported
    /// where it was written.
    meta: String,
    /// Where that text starts, which is the line `meta`'s first line stands on.
    meta_offset: Option<usize>,
    /// The frontmatter this document carries.
    front: Frontmatter,
    /// Every image the walk has met, in the order it met them.
    images: Vec<ImageRef>,
    /// The line every heading the walk has met sits on, in that order.
    ///
    /// Nothing is written into the output for these — the heading is already
    /// there, which is the whole reason it is the anchor. A marker the emitter
    /// emitted would move every shipped golden file for a reason that has
    /// nothing to do with what the document says.
    ///
    /// A definition's walk collects these too and is then discarded, so a
    /// heading inside a footnote definition never reaches the document's list
    /// while its spliced content still typesets one. `crate::render` leaves the
    /// compiled one out before it pairs the two.
    headings: Vec<usize>,
    /// The heading the walk is inside: where its words begin in their buffer, and
    /// whether it holds a line break or a note's first reference.
    ///
    /// Either of the two would end a Typst heading early, and the heading's end
    /// writes the words into a content block then. Every other heading is written
    /// as it always was.
    heading: Option<(usize, bool)>,
    /// The alt text being flattened out of one image's content.
    alt: Option<AltCapture>,
    /// An image call waiting for the next event to settle its form.
    pending: Option<(String, bool)>,
    /// The last captionable block this walk wrote, and where it stands.
    ///
    /// A standalone image, a table or a code block, and **the last one written
    /// rather than the last one of its kind** — which is what makes a caption
    /// reach the construct directly above it and no other. A caption line
    /// splices it into a `#figure(…)`. Nothing else reads it, so a document
    /// with no caption in it carries this and writes exactly what it always
    /// wrote.
    figure: Option<Figure>,
    /// The display equation this walk last wrote, and where it stands.
    ///
    /// A name written immediately after it becomes its Typst label. Nothing
    /// else reads it, so a document that names no equation carries this and
    /// writes exactly what it always wrote.
    equation: Option<Equation>,
    /// The caption being collected, while its paragraph is open.
    caption: Option<Caption>,
    /// The `:::` group the walk is inside, while it is open.
    ///
    /// **An opener and its closer sit in the same frame, not merely at the same
    /// depth.** `- :::` / image / `- :::` puts the two delimiters in different
    /// list items and both at depth 2, so a closer that compared depths alone
    /// would truncate a frame its group never opened. The item and quote arms
    /// retire a group whose frame has gone, which keys this to the frame itself.
    group: Option<Group>,
    /// The `::: abstract` block the walk is inside, while it is open.
    ///
    /// A slot of its own rather than a second kind of [`Group`], which is what
    /// leaves every group rule reading `group` alone and untouched: a `: ` line
    /// inside an abstract is the ordinary prose it was before this construct
    /// existed, and refusing it is new code rather than a change of heart about
    /// a group's caption.
    r#abstract: Option<Abstract>,
    /// Whether this walk has already closed an abstract.
    ///
    /// Two readers, one fact. It is what makes a *second* `::: abstract` a
    /// refusal of its own rather than the not-first-block one — once the first
    /// closes, its `#abstract[…]` stands in the buffer and the position test
    /// would fail on it — and it is what tells `header` to widen the look's
    /// import, which is what keeps every shipped golden file still.
    wrote_abstract: bool,
    /// The `::: keywords` block the walk is inside, while it is open.
    ///
    /// A slot of its own beside [`Walk::abstract`] rather than a second kind of
    /// it, for the reason that one is not a [`Group`]: the two blocks share a
    /// position rule and share nothing else. This one holds one paragraph of
    /// plain text where that one collects every paragraph and every inline
    /// construct in them, and its closer reads the region rather than wrapping
    /// it.
    keywords: Option<Keywords>,
    /// Whether this walk has already closed a keywords block.
    ///
    /// [`Walk::wrote_abstract`]'s twin, and **two independent flags rather than
    /// one**: a document may open either block, both, or neither, and `header`
    /// reads them separately because the import names each separately.
    wrote_keywords: bool,
    /// Whether this walk wrote a diagram.
    ///
    /// The third flag of the kind, and for the same reason: `header` names the
    /// look's `diagram` in the import only for a document that has one, which is
    /// what keeps every shipped golden file still.
    wrote_diagram: bool,
    /// Whether this walk wrote a task list.
    ///
    /// The fourth flag of the kind, and for the same reason: `header` names the
    /// look's `checklist` in the import only for a document that has one. **It
    /// also crosses back from a footnote definition**, on the math flag's path,
    /// because a list inside a definition is accepted — a flag set by the main
    /// walk alone would leave `#checklist(` on the page with no import.
    wrote_checklist: bool,
    /// Where the document's front matter ends in the body buffer.
    ///
    /// **The position rule generalised, which is what makes two front-matter
    /// blocks one test.** Each closer advances this past what it wrote, and an
    /// opener asks whether the body holds only newlines *past* it. With the
    /// field still at zero that is exactly Phase 10's "the abstract is the
    /// document's first block", so the shipped refusal and its message are
    /// unmoved; what it newly permits is an abstract under keywords, and
    /// keywords under an abstract, in whichever order the author wrote them.
    front_matter: usize,
    /// The link the walk is inside, while its text is collected.
    link: Option<LinkFrame>,
    /// Every figure name this walk declared, and every one it referenced.
    ///
    /// A definition's walk collects these and is then discarded, so they travel
    /// with the body the way its images and its math flag do — otherwise a name
    /// declared inside a footnote would be met only by the walk that is thrown
    /// away, and a reference Typst resolves perfectly well would be refused.
    names: Names,
    /// Where the open paragraph began in the buffer that holds it.
    para: Option<usize>,
    /// Where the open paragraph ends in the source.
    ///
    /// A `:::` delimiter has to be the whole of its paragraph, and whether a
    /// text run is the whole of one is a later event — the trap [`Figure`]
    /// records at length. The paragraph's own span answers it now, so nothing
    /// is held across an event to learn it.
    para_end: Option<usize>,
    /// Whether this walk wrote any math.
    ///
    /// The prelude is imported only by a document that has one, which is what
    /// keeps every shipped golden file two lines long. The walk finishes before
    /// the header is written, so the answer is known in time.
    math: bool,
    /// What the last event left at the end of the buffer, for the text that may
    /// come next.
    tail: Tail,
}

/// What the last event left at the end of the buffer.
///
/// Typst goes on reading a call past its last bracket. There a `;` ends the
/// call and is lost, a `(` opens more arguments, and a `.` before a letter asks
/// for a field, so [`escape_after`] escapes the three in that one place.
///
/// **It is carried from one event to the next and never read off the buffer.**
/// A `]` could be told, because the author's own is always `\]`. A `)` cannot:
/// `#raw("x")` and an author's `"x")` end alike.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Tail {
    /// Nothing that Typst reads on from.
    #[default]
    Plain,
    /// A call.
    Call,
    /// A call and one full stop, where the piece of text ended. Whether the stop
    /// needs its `\` depends on a letter that is a later event.
    Stop,
}

impl Walk {
    fn new() -> Self {
        Self {
            bufs: vec![String::new()],
            containers: Vec::new(),
            lists: Vec::new(),
            code: None,
            table: None,
            in_metadata: false,
            meta: String::new(),
            meta_offset: None,
            front: Frontmatter::default(),
            images: Vec::new(),
            headings: Vec::new(),
            heading: None,
            alt: None,
            pending: None,
            figure: None,
            equation: None,
            caption: None,
            group: None,
            r#abstract: None,
            wrote_abstract: false,
            keywords: None,
            wrote_keywords: false,
            wrote_diagram: false,
            wrote_checklist: false,
            front_matter: 0,
            link: None,
            names: Names::default(),
            para: None,
            para_end: None,
            math: false,
            tail: Tail::Plain,
        }
    }

    /// The refusal a walk that ended with a delimiter still open owes.
    ///
    /// Both walks end, and both reach this. `emit` runs it after its loop;
    /// `collect_definitions` runs it at a definition's own end event, which
    /// OQ-7's finding makes reachable — a caption inside a definition already
    /// works, so a group inside one does too, and the document's walk skips
    /// that region entirely.
    ///
    /// **The three constructs name themselves rather than share one sentence.**
    /// An author who wrote `::: keywords` and never closed it, told about a
    /// figure group, is being named a construct they did not write — which is
    /// the defect this project's rule is about, wherever the message sits.
    /// Only one of the three can be open at a time, so the order here decides
    /// nothing.
    fn unclosed(&self) -> Result<()> {
        if let Some(open) = &self.r#abstract {
            return Err(never_closed("abstract", open.line));
        }
        if let Some(open) = &self.keywords {
            return Err(never_closed("keywords", open.line));
        }
        match &self.group {
            Some(open) => Err(never_closed("figure group", open.line)),
            None => Ok(()),
        }
    }

    /// The markup this walk wrote, and every image it met.
    ///
    /// Every image sits inside a block whose end event follows it, so the
    /// stream never runs out with a call still waiting. This writes one anyway,
    /// in the inline form, rather than let a future change drop an image
    /// silently.
    fn finish(mut self) -> (String, Vec<ImageRef>) {
        if let Some((call, _)) = self.pending.take() {
            write_image(&mut self.bufs, &call, false);
        }
        let body = self
            .bufs
            .pop()
            .expect("the document body outlives the walk");
        (body, self.images)
    }
}

/// The parser options every walk reads.
///
/// One builder for all of them: two walks of the same stream that disagreed
/// about the options would disagree about what the document says.
pub(crate) fn options() -> Options {
    let mut options = Options::empty();
    // The parser is what recognises the frontmatter block, so nothing strips it
    // from the input and every reported line number stays true to the user's
    // file. `frontmatter.rs` then reads the text between the delimiters.
    options.insert(Options::ENABLE_YAML_STYLE_METADATA_BLOCKS);
    // A pipe table is a GFM extension rather than CommonMark, so the parser
    // reads one only with this option on. Without it the pipes would reach the
    // PDF as prose, which is the silent flattening the dialect refuses.
    options.insert(Options::ENABLE_TABLES);
    // A footnote is a GFM extension too, and the same argument applies to it:
    // without this option `[^1]` and `[^1]: The source.` are ordinary text, and
    // the escape rule prints the brackets on the page.
    options.insert(Options::ENABLE_FOOTNOTES);
    // The last three carry the same argument, and each closed one arm of
    // `describe` that nothing could reach. Strikethrough, task lists and math
    // are all in the dialect now, so `describe` names none of them. Without
    // these options `~~x~~`, `- [ ] a`, `$x$` and `$$x$$` arrive
    // as text and the escape rule prints their markers on the page — which is
    // the silent flattening the dialect refuses, whether the construct is one
    // it converts or one it rejects.
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_TASKLISTS);
    options.insert(Options::ENABLE_MATH);
    options
}

/// The broken-link callback every walk reads, as a plain function pointer.
///
/// A `fn` satisfies `BrokenLinkCallback`, so the parser below is a concrete
/// type and nothing is boxed. The lifetime is the source's: the reference the
/// callback hands back borrows the markdown it was read from.
pub(crate) type Citations<'a> = fn(BrokenLink<'a>) -> Option<(CowStr<'a>, CowStr<'a>)>;

/// The parser every walk reads, options and callback together.
///
/// One constructor for all of them, on the argument [`options`] already carries
/// one builder under: two walks of the same stream that disagreed about the
/// parse would disagree about what the document says. **Both of this file's
/// walks take it** — `collect_definitions` and `emit` — or a citation inside a
/// footnote definition would print literally while the same text in the body
/// cited. So does [`crate::md_to_html`], which is what keeps the demo page's two
/// columns coming out of one parse.
pub(crate) fn parser(md: &str) -> Parser<'_, Citations<'_>> {
    Parser::new_with_broken_link_callback(md, options(), Some(citation_reference))
}

/// One include marker, as a master writes it.
///
/// **The shape is a paragraph whose entire content is one empty-text link whose
/// destination names a markdown file** — `[](sections/method.md)`. `mpdf-005`
/// reserved the empty-text link and claimed one destination under it, `#name`,
/// on the rule that "the empty text is what makes it a reference"; this is the
/// second destination claimed under that same rule, and claiming it cost no
/// document anything. Measured before it was claimed, `[](sections/intro.md)`
/// emitted `#link("sections/intro.md")[]` — a link with no content, which
/// typesets as nothing at all.
///
/// A link carrying text is untouched whatever its destination, exactly as it has
/// been since `mpdf-005`, so `[the method](sections/method.md)` stays the link it
/// is today.
pub(crate) struct Include {
    /// The destination exactly as the master wrote it, which is the name the
    /// caller's asset must carry.
    pub path: String,
    /// The 1-based line of the marker in the file this scan read.
    pub line: usize,
    /// The marker paragraph's byte range in that file — what the join splices
    /// the section's own text over.
    pub span: Range<usize>,
}

/// Every include marker in one file, in the order it wrote them.
///
/// **This is a scan of its own rather than a branch inside [`step`].** The walk
/// only ever sees the *joined* document, where a master's markers have already
/// been replaced by the text they named, so a marker surviving to the walk could
/// only have been written inside a section — which `crate::sections::assemble`
/// refuses by name. Nothing here touches the standalone test at the pending-image
/// flush, which `mpdf-005` §2 calls "the one discrimination every image in the
/// dialect flows through" and scoped a whole phase around not disturbing.
///
/// **A marker must be a whole paragraph, at the top level, beginning its own
/// line.** A marker inside a sentence would splice headings and tables into the
/// middle of a clause. A marker inside a block quote, a list item or a footnote
/// definition would be worse still — the join copies bytes over the paragraph's
/// range, and a chapter spliced inside a `> ` context walks straight out of it.
/// Every link this scan declines stays exactly the link it is today.
pub(crate) fn includes(md: &str) -> Vec<Include> {
    let events: Vec<(Event<'_>, Range<usize>)> = parser(md).into_offset_iter().collect();
    let lines = Lines::of(md);
    let mut found = Vec::new();
    let mut depth = 0usize;

    for (index, (event, range)) in events.iter().enumerate() {
        match event {
            // A paragraph never nests, so it is counted on neither side and
            // `depth` is exactly the number of containers around this one.
            Event::Start(Tag::Paragraph) => {
                if depth == 0
                    && at_line_start(md, range.start)
                    && let Some(path) = lone_markdown_link(&events[index + 1..])
                {
                    found.push(Include {
                        path,
                        line: lines.line_of(range.start),
                        span: range.clone(),
                    });
                }
            }
            Event::End(TagEnd::Paragraph) => {}
            Event::Start(_) => depth += 1,
            Event::End(_) => depth = depth.saturating_sub(1),
            _ => {}
        }
    }

    found
}

/// The destination, where the rest of this paragraph is one empty-text link
/// naming a markdown file and nothing else.
///
/// The three events are the whole test: a link start, a link end with no text
/// event between them, and the paragraph's own end. A single `Event::Text` in
/// the middle — which is what `[the method](x.md)` produces — fails the pattern,
/// and so does a second inline anything.
fn lone_markdown_link(rest: &[(Event<'_>, Range<usize>)]) -> Option<String> {
    let [
        (
            Event::Start(Tag::Link {
                dest_url, title, ..
            }),
            _,
        ),
        (Event::End(TagEnd::Link), _),
        (Event::End(TagEnd::Paragraph), _),
        ..,
    ] = rest
    else {
        return None;
    };

    if !title.is_empty() {
        return None;
    }

    // The same path rule the image arm and the `bibliography` key read, so a
    // destination this dialect would refuse as a path is not a marker at all —
    // it stays the link it has always been.
    let dest = dest_url.as_ref();
    if portable_path(dest).is_err() {
        return None;
    }
    if !extension_of(dest).is_some_and(|extension| extension.eq_ignore_ascii_case("md")) {
        return None;
    }

    Some(dest.to_string())
}

/// Whether a byte offset is the first byte of its line.
///
/// A paragraph indented by one to three spaces is still a paragraph, and
/// splicing a section's first line in after that indent would set it apart from
/// its own second line. Such a marker is declined instead.
fn at_line_start(md: &str, offset: usize) -> bool {
    offset == 0 || md.as_bytes().get(offset - 1) == Some(&b'\n')
}

/// Claim a broken shortcut reference that begins `@`, `+@` or `-@`, and no other.
///
/// **A `[@key]` is not a link until this makes it one.** A CommonMark shortcut
/// reference is a link only where a matching reference definition exists, and a
/// citation never has one: without this callback `See [@smith2020] ok.` parses
/// to five `Event::Text` runs and no `Tag::Link` at all, so the walk would never
/// see the construct. Stitching those runs back together was the alternative and
/// is refused — it would put a second, hand-written inline parser beside
/// `pulldown-cmark`, which is the thing a parser was chosen to avoid.
///
/// **The reference itself is the destination**, never an empty string: the
/// `Tag::Link` arm errors on an empty one, and the value also reaches
/// `crate::md_to_html`, where a citation renders as `<a href="@k">@k</a>` — which
/// is honest for a writer that has no notion of citations.
///
/// **`-@` and `+@` are not decoration.** They are the year form and the prose
/// form — Pandoc's suppressed author and natbib's `\citet` — which
/// [`cite_key`] reads as `form: "year"` and `form: "prose"`; under an
/// `@`-only predicate `[-@k]` and `[+@k]` would stay five text runs the emitter
/// never sees and would reach the page as `\[\-\@k\]` and `\[\+\@k\]`, which is
/// what the second did until `mpdf-007` Phase 5. The sigil counts only glued
/// to its at-sign: `[+ @k]` is the text `\[\+ \@k\]`, measured.
///
/// Returning `None` leaves the source exactly as it is, which is what keeps
/// `an [ open bracket, a ] close bracket`, `[see @k]` and `[a@b.com]` the
/// literal text they have always been.
fn citation_reference<'a>(link: BrokenLink<'a>) -> Option<(CowStr<'a>, CowStr<'a>)> {
    is_citation(&link.reference).then_some((link.reference, CowStr::Borrowed("")))
}

/// Whether a reference is one this dialect reads as a citation.
///
/// Read twice over the same string — once by the callback above, once by the
/// link's end arm over the destination the callback wrote — so the parse and the
/// emitter cannot disagree about what a citation is.
fn is_citation(reference: &str) -> bool {
    reference.starts_with('@') || reference.starts_with("-@") || reference.starts_with("+@")
}

/// One footnote label, folded the way the parser folds it.
///
/// pulldown-cmark keys its own label map by `UniCase`, so `[^A]` cites a
/// definition written `[^a]:`, and the events carry each label's original
/// spelling. Everything here that touches a label — the map, the citedness
/// test, the generated name — runs over that same equivalence. Keying by the
/// raw spelling would miss on valid input.
type Label = UniCase<String>;

fn label_of(text: &str) -> Label {
    UniCase::new(text.to_string())
}

/// One footnote definition's translation, and everything that travels with it.
///
/// The parts beside the content are here for one reason: this walk's own
/// `Walk` is thrown away, and the document's walk never enters a definition's
/// region. So a formula that appears only inside a footnote would reach the page
/// with no prelude imported, a file named only there would never join the
/// shopping list, and a figure named only there would be a name `core` never
/// saw — refusing a reference Typst resolves perfectly well.
struct Body {
    content: String,
    images: Vec<ImageRef>,
    math: bool,
    checklist: bool,
    names: Names,
}

/// What one walk of the definitions found.
#[derive(Default)]
struct Definitions {
    /// Each definition's translation, or the first error it produced. A label
    /// defined twice is held once: the second definition is refused where it
    /// stands. A definition inside another one holds the outer one's error.
    bodies: HashMap<Label, Result<Body>>,
    /// Every label that a reference outside a definition names.
    cited: HashSet<Label>,
}

impl Definitions {
    /// One definition's translation.
    ///
    /// Every reference the parser emits has a definition somewhere in the
    /// document — an unresolved one produces no event at all and stays literal
    /// text — and [`collect_definitions`] records every definition, one inside
    /// another included. So a lookup at a reference finds one, and so does a
    /// lookup at a region the walk has just entered.
    fn body(&self, label: &Label) -> &Result<Body> {
        self.bodies
            .get(label)
            .expect("the parser resolves every reference against a definition")
    }
}

/// What the document's own walk carries about footnotes.
struct Notes<'a> {
    /// What the walk of the definitions found.
    found: &'a Definitions,
    /// The definitions this walk has passed, so a second one for the same
    /// label is refused at the line it sits on.
    seen: HashSet<Label>,
    /// The name each label was given, by first reference.
    numbers: HashMap<Label, usize>,
    /// Whether the walk is inside a definition's region.
    skipping: bool,
}

impl Notes<'_> {
    /// Settle what a definition's region owes, then skip it.
    ///
    /// Three shapes are errors, per the escape-and-reject rule. A second
    /// definition for one label would lose a body, and choosing between two
    /// bodies is a guess the dialect does not make. A definition no reference
    /// cites would reach no page, and content that vanishes is what the rule
    /// exists to prevent. Last, the definition's own translation may have
    /// failed, and this is the position that error belongs to.
    ///
    /// They run in the order of the lines they name: the first two name this
    /// definition's own line, and a kept error names a line inside the region.
    fn enter(&mut self, label: Label, line: usize) -> Result<()> {
        let refuse = |construct: &str| {
            Err(Error::UnsupportedConstruct {
                construct: construct.to_string(),
                location: Location::at(line),
            })
        };

        if !self.seen.insert(label.clone()) {
            return refuse("footnote definition for a label already defined");
        }
        if !self.found.cited.contains(&label) {
            return refuse("footnote definition that no reference cites");
        }
        if let Err(error) = self.found.body(&label) {
            return Err(error.clone());
        }

        self.skipping = true;
        Ok(())
    }
}

/// Which of the two walks is running.
enum Mode<'a, 'b> {
    /// The walk of the definitions, inside one definition's region.
    Definition,
    /// The walk of the document, with what the first walk found.
    Document(&'a mut Notes<'b>),
}

/// Translate every footnote definition, and record what the document cites.
///
/// This walk enters the definitions and nothing else. Outside a region two
/// events matter: the one that opens a region, and a reference, which is what
/// makes a definition cited.
///
/// It never raises. A region whose translation fails keeps that error, and the
/// document's walk reports it where the region stands, so the first error in
/// document order is still the one the user reads — a frontmatter error
/// included, which is parsed in that second walk and nowhere here.
///
/// **A definition inside another one is recorded too**, with the error its outer
/// region holds. A reference to it may stand above that region, and the
/// document's walk looks it up there, before it reaches the error.
fn collect_definitions(md: &str, lines: &Lines, sources: &Sources) -> Definitions {
    let mut found = Definitions::default();
    let mut walk = Walk::new();
    let mut open: Option<Label> = None;
    // How many definitions are open inside that one, so that its own end event
    // is the one that closes it.
    let mut inner = 0;
    let mut failure: Option<Error> = None;

    for (event, range) in parser(md).into_offset_iter() {
        if open.is_none() {
            match &event {
                Event::Start(Tag::FootnoteDefinition(label)) => {
                    open = Some(label_of(label));
                    walk = Walk::new();
                    failure = None;
                }
                Event::FootnoteReference(label) => {
                    found.cited.insert(label_of(label));
                }
                _ => {}
            }
            continue;
        }

        if matches!(event, Event::End(TagEnd::FootnoteDefinition)) {
            if inner > 0 {
                inner -= 1;
                continue;
            }
            let label = open.take().expect("a region is open");
            // A group left open inside a definition is refused where this walk
            // ends, which is here: the document's walk never enters the region,
            // so nothing else would ever meet it.
            let body = match failure.take().or_else(|| walk.unclosed().err()) {
                Some(error) => Err(error),
                None => {
                    let math = walk.math;
                    let checklist = walk.wrote_checklist;
                    let names = std::mem::take(&mut walk.names);
                    let (content, images) = std::mem::replace(&mut walk, Walk::new()).finish();
                    Ok(Body {
                        content: content.trim_matches('\n').to_string(),
                        images,
                        math,
                        checklist,
                        names,
                    })
                }
            };
            // The first definition of a label is the one held. A second one is
            // an error the document's walk raises where that second one sits.
            found.bodies.entry(label).or_insert(body);
            continue;
        }

        let nested = match &event {
            Event::Start(Tag::FootnoteDefinition(label)) => {
                inner += 1;
                Some(label_of(label))
            }
            _ => None,
        };

        // Once a region has failed, the rest of it is skipped: the error it
        // already holds is the first one in that region, and that is the one
        // to report.
        if failure.is_none()
            && let Err(error) = step(
                &mut walk,
                md,
                lines,
                event,
                range,
                Mode::Definition,
                sources,
            )
        {
            failure = Some(error);
        }

        // `step` refuses a definition inside another one, so the region has
        // failed by now, here or above.
        if let (Some(label), Some(error)) = (nested, &failure) {
            found
                .bodies
                .entry(label)
                .or_insert_with(|| Err(error.clone()));
        }
    }

    found
}

/// What one walk of a document produced.
///
/// A record rather than a tuple because six things travel and four callers each
/// want a different one. Every field comes out of the same walk that wrote the
/// source, which is what stops the markup and the shopping list disagreeing
/// about which paths the dialect accepts.
pub(crate) struct Emitted {
    /// The Typst markup, header and body and reference list.
    pub source: String,
    /// Every image the document names, in the order a reader meets them — which
    /// puts an image inside a footnote definition at the first reference to that
    /// footnote, where its content is set.
    pub images: Vec<ImageRef>,
    /// The line each heading sits on, in document order, which
    /// [`crate::md_to_pdf_with_anchors`] pairs with the pages the compiled
    /// headings landed on.
    pub headings: Vec<usize>,
    /// The bibliography the frontmatter named, if it named one.
    pub bibliography: Option<BibliographyRef>,
    /// Every citation key this document writes, with the line its `[@…]` sits
    /// on, from [`Names::cited`].
    ///
    /// It leaves the walk because the refusal it feeds cannot be raised inside
    /// one. Whether the bibliography holds a key is a question about the file's
    /// *bytes*, and emission reads no bytes on either channel — so the check
    /// lives beside `crate::collect`, which is the only place they exist.
    pub cited: Vec<(String, usize)>,
    /// Every name a `[](#name)` pointed at, with the line that link sits on,
    /// from [`Names::referenced`].
    ///
    /// It travels for one refusal only: Typst's labels are one namespace, so a
    /// name this document declares that the bibliography also holds is refused
    /// where a reference points at it. [`check_references`] has already refused
    /// every reference to a name nothing declares, so each of these is a
    /// declared name by the time the bytes are known.
    pub referenced: Vec<(String, usize)>,
}

/// Translate one markdown document into Typst markup.
pub(crate) fn emit(md: &str, sources: &Sources) -> Result<Emitted> {
    let lines = Lines::of(md);
    let found = collect_definitions(md, &lines, sources);
    let mut notes = Notes {
        found: &found,
        seen: HashSet::new(),
        numbers: HashMap::new(),
        skipping: false,
    };

    let mut walk = Walk::new();
    for (event, range) in parser(md).into_offset_iter() {
        step(
            &mut walk,
            md,
            &lines,
            event,
            range,
            Mode::Document(&mut notes),
            sources,
        )?;
    }

    walk.unclosed()?;
    check_references(&walk.names, walk.front.equations)?;
    check_citations(&walk.names, walk.front.bibliography.as_ref())?;

    // Taken off the walk before `finish` consumes it, the way the math flag
    // already is, so `Walk::finish` and `collect_definitions` need no change.
    // The two checks above have already read the names, and `declared` is
    // dropped here: every entry in `referenced` is a declared name once
    // `check_references` has passed, so nothing downstream needs the third.
    let headings = std::mem::take(&mut walk.headings);
    let bibliography = walk.front.bibliography.take();
    let Names {
        cited, referenced, ..
    } = std::mem::take(&mut walk.names);

    let mut out = header(
        &walk.front,
        walk.math,
        walk.wrote_abstract,
        walk.wrote_keywords,
        walk.wrote_diagram,
        walk.wrote_checklist,
    );
    let (body, images) = walk.finish();
    out.push_str(body.trim_end_matches('\n'));
    out.push('\n');

    // The reference list goes after the document's own content, which is where
    // a reference list goes and the only placement the markdown gives it: the
    // source names the file in the frontmatter and never names a position. What
    // it *looks* like is the look's, reached with a `show bibliography:` rule.
    //
    // **`title: none` is not a style preference.** Typst's default `title: auto`
    // realises a real heading, so a document with one markdown heading would
    // compile two — and `crate::anchors_from` withdraws *every* anchor on a
    // count mismatch, taking the desktop app's scroll sync with it and raising
    // nothing anywhere. The label above the list is the look's, and it must not
    // be a heading.
    if let Some(named) = &bibliography {
        out.push('\n');
        out.push_str("#bibliography(");
        out.push_str(&typst_string(&named.path));
        out.push_str(", title: none)\n");
    }

    Ok(Emitted {
        source: out,
        images,
        headings,
        bibliography,
        cited,
        referenced,
    })
}

/// Translate one event into the walk's own state.
fn step(
    walk: &mut Walk,
    md: &str,
    lines: &Lines,
    event: Event,
    range: Range<usize>,
    mut mode: Mode,
    sources: &Sources,
) -> Result<()> {
    let Walk {
        bufs,
        containers,
        lists,
        code,
        table,
        in_metadata,
        meta,
        meta_offset,
        front,
        images,
        headings,
        heading,
        alt,
        pending,
        figure,
        equation,
        caption,
        group,
        r#abstract,
        wrote_abstract,
        keywords,
        wrote_keywords,
        wrote_diagram,
        wrote_checklist,
        front_matter,
        link,
        names,
        para,
        para_end,
        math,
        tail,
    } = walk;

    // A definition's region is not part of the document's flow: its content
    // travelled to the reference that cites it. This sits above the capture
    // below because a definition is a block, so no capture is ever open across
    // one.
    if let Mode::Document(notes) = &mut mode
        && notes.skipping
    {
        if matches!(event, Event::End(TagEnd::FootnoteDefinition)) {
            notes.skipping = false;
        }
        return Ok(());
    }

    // An open capture takes every event, because alt text is collected and
    // never emitted. A construct outside the dialect still errors here.
    if let Some(capture) = alt.as_mut() {
        match &event {
            Event::Text(text) => capture.text.push_str(text),
            Event::Code(code) => capture.text.push_str(code),
            // Alt text is plain text by CommonMark, so a formula inside it
            // contributes its LaTeX source and the span contributes nothing —
            // the disposition strikethrough got. No `$…$` is written into a
            // string that cannot typeset it, and a document whose only math
            // sits here still imports no prelude.
            //
            // Both forms belong here rather than below. `describe` no longer
            // names either one, so a display span left to the reject arm would
            // refuse an in-dialect construct with the nonsense message
            // `unsupported markdown construct 'supported construct'`.
            Event::InlineMath(latex) | Event::DisplayMath(latex) => capture.text.push_str(latex),
            // A break is whitespace under the alt reading, and one space is
            // what pulldown-cmark's own flattening writes for it.
            Event::SoftBreak | Event::HardBreak => capture.text.push(' '),
            // A wrapper contributes nothing of its own; its content still
            // arrives as text events inside it. Strikethrough belongs here
            // rather than below: it can occur inside alt content, so leaving
            // it to the reject arm would refuse an in-dialect construct.
            Event::Start(Tag::Emphasis | Tag::Strong | Tag::Strikethrough | Tag::Link { .. })
            | Event::End(
                TagEnd::Emphasis | TagEnd::Strong | TagEnd::Strikethrough | TagEnd::Link,
            ) => {}
            // A nested image's destination and title are not content under
            // the alt reading, so they are neither checked nor listed.
            Event::Start(Tag::Image { .. }) => capture.depth += 1,
            Event::End(TagEnd::Image) => {
                if capture.depth > 0 {
                    capture.depth -= 1;
                } else {
                    let capture = alt.take().expect("the capture is open");
                    *pending = Some((image_call(&capture.path, &capture.text), capture.opened));
                }
            }
            other => {
                return Err(Error::UnsupportedConstruct {
                    construct: describe(other).to_string(),
                    location: Location::at(lines.line_of(range.start)),
                });
            }
        }
        return Ok(());
    }

    // What stands before this event, taken out so that no arm below can leave it
    // standing for the next one. Neither return above needs to clear it: each
    // region begins with an event that came through here and did.
    let mut before = std::mem::take(tail);

    // Which form an image takes is known one event late, so the finished
    // call waits here until the next event settles it.
    if let Some((call, opened)) = pending.take() {
        let standalone = opened && matches!(&event, Event::End(TagEnd::Paragraph));
        let start = top(bufs).len();
        write_image(bufs, &call, standalone);
        // The inline form is a call, and it stands before the event in hand
        // rather than before the next one.
        if !standalone {
            before = Tail::Call;
        }
        // Only the standalone form is a candidate for a caption. A figure is a
        // block that floats, and an image inside a clause is not one, so the
        // inline form records nothing — and, by writing where a record would
        // have to end in newlines, retires any point still standing.
        if standalone {
            // An abstract takes none of a figure's machinery, and a standalone
            // image is where that would leak: the paragraph guard below cannot
            // see one, since at the event level an image in its own paragraph
            // *is* a paragraph, so a record would be set here and a `: ` line
            // after it would splice a `#figure(…)` inside the float. The image
            // is named rather than caught by accident.
            if r#abstract.is_some() {
                return Err(Error::UnsupportedConstruct {
                    construct: "image inside an abstract".to_string(),
                    location: Location::at(lines.line_of(range.start)),
                });
            }
            *figure = Some(Figure {
                depth: bufs.len(),
                start,
                written: top(bufs)[start..].to_string(),
                body: call,
                captioned: false,
                splice: Splice::Wrap,
            });
            take_member(group, figure, bufs)?;
        }
    }

    // A group holds its three member kinds and its own caption line, and
    // nothing else. A block of any other kind between two members is content
    // reaching a `grid` cell, which is the silent re-layout the dialect
    // refuses, so it is named where it was written. A paragraph is decided at
    // its end, where whether it wrote a member is known; every other block is
    // decided here.
    if group.is_some()
        && matches!(
            &event,
            Event::Start(Tag::Heading { .. } | Tag::List(_) | Tag::BlockQuote(_)) | Event::Rule
        )
    {
        return Err(uncaptionable(lines.line_of(range.start)));
    }

    // A front-matter block holds paragraphs and nothing else, which is the
    // *complement* of the group's set rather than the same one: a table and a
    // code block are members of a group and are not blocks either of these may
    // hold. Only one of the three can be open, so these two guards never both
    // fire — and the message names whichever block the author was inside, since
    // a refusal naming a construct they did not write is the defect.
    if let Some(what) = front_open(r#abstract, keywords)
        && matches!(
            &event,
            Event::Start(
                Tag::Heading { .. }
                    | Tag::List(_)
                    | Tag::BlockQuote(_)
                    | Tag::Table(_)
                    | Tag::CodeBlock(_)
                    | Tag::FootnoteDefinition(_)
            ) | Event::Rule
        )
    {
        return Err(Error::UnsupportedConstruct {
            construct: format!("block inside {what} that is not a paragraph"),
            location: Location::at(lines.line_of(range.start)),
        });
    }

    // What this event leaves for the next one, in one place and above the
    // dispatch, because the citation arm returns early. A citation and a
    // cross-reference are links to the parser, so the link's end covers both.
    // The text arm is the one that says more, and it overwrites this.
    *tail = match (&event, &mode) {
        (
            Event::End(TagEnd::Emphasis | TagEnd::Strong | TagEnd::Strikethrough | TagEnd::Link)
            | Event::Code(_),
            _,
        ) => Tail::Call,
        // Only a note cited before. The first reference ends in the label the
        // emitter writes there, and a label ends the call.
        (Event::FootnoteReference(label), Mode::Document(notes))
            if notes.numbers.contains_key(&label_of(label)) =>
        {
            Tail::Call
        }
        _ => Tail::Plain,
    };

    match event {
        Event::Start(Tag::MetadataBlock(_)) => *in_metadata = true,

        // The block is parsed here rather than after the walk, so a bad
        // frontmatter key is reported before any later construct error.
        Event::End(TagEnd::MetadataBlock(_)) => {
            *in_metadata = false;
            let first_line = lines.line_of(meta_offset.unwrap_or(range.start));
            *front = frontmatter::parse(meta, first_line)?;
        }

        Event::Start(Tag::Paragraph) => {
            // pulldown-cmark wraps a loose list's item content in paragraphs
            // and a tight list's in bare inlines. That is the whole
            // tightness signal, and Typst draws the same distinction from
            // the blank lines between items, so the emitter passes it
            // through structurally and owns nothing about the spacing.
            if matches!(containers.last(), Some(Container::Item))
                && let Some(frame) = lists.last_mut()
            {
                frame.loose = true;
            }
            // The length here is what an image compares itself against, to
            // learn whether it opened the paragraph.
            let out = top(bufs);
            out.push('\n');
            *para = Some(out.len());
            // The paragraph's own span, for the one question a text run inside
            // it cannot answer about itself: whether it is the whole of it.
            *para_end = Some(range.end);
        }
        Event::End(TagEnd::Paragraph) => {
            // A caption's paragraph is consumed rather than printed: its
            // content goes into the figure above it, and the `'\n'` this arm
            // pushes below closes the figure's own block.
            if let Some(open) = caption.take() {
                let content = bufs.pop().expect("a caption end follows its start");
                let words = caption_words(names, &open, &content)?;
                match group.as_mut() {
                    // Inside a group the caption is the group's own and waits
                    // for the closer, which is what puts one caption and one
                    // number over several members.
                    Some(held) => held.caption = Some(words),
                    None => splice_caption(bufs, figure, &words),
                }
            } else if let Some(held) = group.as_ref()
                && bufs.len() == held.depth
                && !top(bufs)[held.start..].bytes().all(|byte| byte == b'\n')
            {
                // Every member leaves the buffer as it is recorded, so what
                // stands past the group's own start is what no member wrote:
                // prose, an inline image, a display equation, two images in one
                // paragraph. This is `Figure::live`'s content check one level up.
                return Err(uncaptionable(lines.line_of(range.start)));
            }
            *para = None;
            *para_end = None;
            top(bufs).push('\n');
        }

        Event::Start(Tag::Heading { level, .. }) => {
            // The line, for the anchor. It is recorded and never written, so
            // the emitted markup is exactly what it was before this existed.
            headings.push(lines.line_of(range.start));

            let out = top(bufs);
            out.push('\n');
            for _ in 0..level as usize {
                out.push('=');
            }
            out.push(' ');
            *heading = Some((out.len(), false));
        }
        // Typst ends a heading at a line's end and at a label, and the emitter
        // writes a label after a note's first reference. Nothing inside a content
        // block ends the heading around it, so the words of a heading that holds
        // either go into one. It is the whole heading and not the note alone,
        // because a block around the note does nothing for a line break.
        Event::End(TagEnd::Heading(_)) => {
            let out = top(bufs);
            if let Some((start, true)) = heading.take() {
                // Straight after `= ` a number and a full stop are text. The block
                // begins a line, and there they would begin a numbered list.
                let words = &out[start..];
                let digits = words.bytes().take_while(u8::is_ascii_digit).count();
                if digits > 0 && words[digits..].starts_with('.') {
                    out.insert(start + digits, '\\');
                }
                out.insert_str(start, "#[");
                out.push(']');
            }
            out.push('\n');
        }

        Event::Start(Tag::List(start)) => lists.push(ListFrame {
            next: start,
            loose: false,
            items: Vec::new(),
            marks: Vec::new(),
        }),
        // The item arm has already refused a list whose items disagree, so the
        // first item's kind is every item's.
        Event::End(TagEnd::List(_)) => {
            let frame = lists.pop().expect("a list end follows its start");
            let out = top(bufs);
            out.push('\n');
            if frame.marks.first().is_some_and(Option::is_some) {
                // `tight` is `loose` negated, so the look decides the spacing
                // the plain arm expresses through its separator. Each body is
                // laid out as a quote's content is, and the markup escape is
                // what keeps a `]` in it from closing its block.
                let items: Vec<String> = frame
                    .items
                    .iter()
                    .zip(&frame.marks)
                    .map(|(body, mark)| {
                        let checked = mark.expect("every item of a task list carries a marker");
                        format!("(checked: {checked}, body: [\n{}\n])", prefixed("  ", body))
                    })
                    .collect();
                out.push_str(&format!(
                    "#checklist(tight: {}, {})",
                    !frame.loose,
                    items.join(", ")
                ));
                *wrote_checklist = true;
            } else {
                let separator = if frame.loose { "\n\n" } else { "\n" };
                out.push_str(&frame.items.join(separator));
            }
            out.push('\n');
        }

        Event::Start(Tag::Item) => {
            containers.push(Container::Item);
            bufs.push(String::new());
            lists
                .last_mut()
                .expect("an item sits inside a list")
                .marks
                .push(None);
        }
        // pulldown-cmark sends the marker right after `Start(Item)` in a tight
        // item and inside the item's paragraph, before its text, in a loose
        // one. Either way the innermost open list is the item's own, since a
        // nested list opens only after the marker.
        //
        // **A number and a box both claim the one place in front of the item**,
        // and choosing between them is the guess the dialect does not make.
        Event::TaskListMarker(checked) => {
            let frame = lists.last_mut().expect("a marker sits inside a list item");
            if frame.next.is_some() {
                return Err(Error::UnsupportedConstruct {
                    construct: "task list marker in an ordered list".to_string(),
                    location: Location::at(lines.line_of(range.start)),
                });
            }
            *frame.marks.last_mut().expect("the item opened its slot") = Some(checked);
        }
        Event::End(TagEnd::Item) => {
            containers.pop();
            let content = bufs.pop().expect("an item end follows its start");
            escaped_frame(group, bufs)?;
            let frame = lists.last_mut().expect("an item sits inside a list");
            // **The box replaces the bullet**, so a list mixing the two would
            // ask the look to set one list two ways. It is refused at the first
            // item whose kind differs from the first item's, which is the line
            // the one-keystroke fix belongs on.
            let task = frame.marks.last().is_some_and(Option::is_some);
            if task != frame.marks[0].is_some() {
                return Err(Error::UnsupportedConstruct {
                    construct: "list mixing task items and plain items".to_string(),
                    location: Location::at(lines.line_of(range.start)),
                });
            }
            if task {
                frame.items.push(content.trim_matches('\n').to_string());
                return Ok(());
            }
            let marker = match frame.next.as_mut() {
                Some(number) => {
                    let marker = format!("{number}. ");
                    *number += 1;
                    marker
                }
                None => String::from("- "),
            };
            let item = prefixed(&marker, content.trim_matches('\n'));
            frame.items.push(item);
        }

        Event::Start(Tag::BlockQuote(_)) => {
            containers.push(Container::Quote);
            bufs.push(String::new());
        }
        // The default look stands. Any styling later is a rule in
        // `template.typ`, as with everything else the emitter names.
        Event::End(TagEnd::BlockQuote(_)) => {
            containers.pop();
            let content = bufs.pop().expect("a quote end follows its start");
            escaped_frame(group, bufs)?;
            let out = top(bufs);
            out.push_str("\n#quote(block: true)[\n");
            out.push_str(&prefixed("  ", content.trim_matches('\n')));
            out.push_str("\n]\n");
        }

        // Each cell opens a buffer on the same stack a list item uses, so
        // the emphasis, code and link arms serve cell content unchanged,
        // and the markup escape is what keeps a `]` in a cell from closing
        // its block. A GFM cell holds inline content only, so nothing
        // inside one needs the indentation a nested block would.
        Event::Start(Tag::Table(align)) => {
            *table = Some(TableFrame {
                align,
                cells: Vec::new(),
                header: Vec::new(),
                rows: Vec::new(),
            });
        }
        Event::End(TagEnd::Table) => {
            let frame = table.take().expect("a table end follows its start");
            write_block(bufs, figure, table_call(&frame), Splice::Wrap);
            take_member(group, figure, bufs)?;
        }

        // The head holds its cells directly; no row event wraps them.
        Event::Start(Tag::TableHead | Tag::TableRow) => {}
        Event::End(TagEnd::TableHead) => {
            let frame = table.as_mut().expect("a head sits inside a table");
            frame.header = std::mem::take(&mut frame.cells);
        }
        Event::End(TagEnd::TableRow) => {
            let frame = table.as_mut().expect("a row sits inside a table");
            let row = std::mem::take(&mut frame.cells);
            frame.rows.push(row);
        }

        Event::Start(Tag::TableCell) => bufs.push(String::new()),
        Event::End(TagEnd::TableCell) => {
            let content = bufs.pop().expect("a cell end follows its start");
            let frame = table.as_mut().expect("a cell sits inside a table");
            frame.cells.push(content.trim_matches('\n').to_string());
        }

        // The language tag is the first word of the info string. An
        // indented block, or an empty info string, gets no `lang` argument.
        Event::Start(Tag::CodeBlock(kind)) => {
            let lang = match &kind {
                CodeBlockKind::Fenced(info) => info.split_whitespace().next().map(str::to_string),
                CodeBlockKind::Indented => None,
            };
            *code = Some((lang, String::new()));
        }
        Event::End(TagEnd::CodeBlock) => {
            let (lang, mut content) = code.take().expect("a block end follows its start");
            // pulldown-cmark reports the final line's terminator as part of
            // the content, and a string literal that kept it would typeset a
            // phantom empty line after every code block.
            if content.ends_with('\n') {
                content.pop();
            }
            // A fence tagged exactly `mermaid` is a diagram: the spelling
            // GitHub and GitLab draw, case-sensitively, so ` ```Mermaid ` and
            // ` ```text ` stay listings and an author writing *about* Mermaid
            // keeps an exit. An indented block has no tag, so it never is one.
            if lang.as_deref() == Some("mermaid") {
                // The end event's range starts where the start's did, at the
                // fence, so nothing is kept between the two events.
                let fence = lines.line_of(range.start);
                // **The look sizes a diagram against the column, from the
                // page's geometry**, which is the right width at the top level
                // and the wrong one everywhere below: a list item and a quote
                // are narrower than the column, a group lays its members out
                // in a grid, and a float can leave none of them. So those are
                // refused, before anything is drawn. `mpdf-012` OQ-1 carries
                // the lifting.
                let place = match (containers.last(), &mode, group.as_ref()) {
                    (Some(Container::Item), ..) => Some("a list item"),
                    (Some(Container::Quote), ..) => Some("a block quote"),
                    (None, Mode::Definition, _) => Some("a footnote definition"),
                    // `take_member`'s own test for a member.
                    (None, _, Some(open)) if bufs.len() == open.depth => Some("a figure group"),
                    _ => None,
                };
                if let Some(place) = place {
                    return Err(Error::Diagram {
                        location: Location::at(fence),
                        problem: format!("a diagram cannot stand inside {place}"),
                    });
                }
                let drawn = diagram::render(&content, fence)?;
                write_block(bufs, figure, diagram_call(&drawn), Splice::Diagram);
                *wrote_diagram = true;
            } else {
                // One arm serves the fenced block and the indented one,
                // differing only in whether a `lang` argument is written, so
                // both take a caption. Splitting them would make a `: ` line a
                // caption after one kind of block and prose after another, with
                // nothing on the page to tell an author which they had written.
                write_block(
                    bufs,
                    figure,
                    raw_call(lang.as_deref(), &content),
                    Splice::Wrap,
                );
                take_member(group, figure, bufs)?;
            }
        }

        Event::Text(text) => {
            if let Some((_, content)) = code.as_mut() {
                // Code is not markup, so it is not escaped here. It reaches
                // Typst as a string literal, like inline code before it.
                content.push_str(&text);
            } else if *in_metadata {
                let first = lines.line_of(*meta_offset.get_or_insert(range.start));
                let line = lines.line_of(range.start);
                while lines_in(meta) < line.saturating_sub(first) + 1 {
                    meta.push('\n');
                }
                meta.push_str(&text);
            } else {
                let opens = *para == Some(top(bufs).len());

                // `:::` is reserved at the first text of a paragraph, and only
                // there: a `:::` inside a sentence, one standing later in a
                // paragraph, and one inside a fenced or indented code block are
                // all untouched — which is where a document that documents this
                // syntax puts one. The run has to be the whole paragraph, and
                // that is what makes the tight div — one paragraph joined by
                // soft breaks — a named error rather than an opener whose
                // group can never close. **A paragraph that begins `:::` is a
                // delimiter or a mistyped one and never prose**, so there is no
                // such thing as a lone `:::` reaching the page.
                if opens && text.trim().starts_with(":::") {
                    let line = lines.line_of(range.start);
                    // The run has to be the whole paragraph *and* a delimiter's
                    // own shape, and both failures are the same error, on the
                    // sentence above.
                    let marker = whole_paragraph(md, &range, *para_end)
                        .then(|| group_marker(text.trim()))
                        .flatten();
                    let Some(marker) = marker else {
                        return Err(Error::UnsupportedConstruct {
                            construct:
                                "figure group delimiter that is neither an opener nor a closer"
                                    .to_string(),
                            location: Location::at(line),
                        });
                    };
                    // **The dispatch is four-state.** A bare `:::` closes
                    // whichever construct is open — and only one ever is,
                    // since each refuses the others inside it — so the two
                    // front-matter slots are read before this falls through to
                    // opening a group. A word opens the block the dialect
                    // reserves it for and a group where it reserves none.
                    let front = match &marker {
                        Marker::Word(word) => reserved(word),
                        Marker::Bare => None,
                    };
                    let opening = match front {
                        Some(front) => front_name(front),
                        None => "figure group",
                    };
                    match (
                        group.is_some(),
                        r#abstract.is_some(),
                        keywords.is_some(),
                        marker,
                    ) {
                        (true, _, _, Marker::Bare) => {
                            let open = group.take().expect("a group is open");
                            close_group(bufs, open)?;
                        }
                        (false, true, _, Marker::Bare) => {
                            let open = r#abstract.take().expect("an abstract is open");
                            close_abstract(bufs, open)?;
                            *wrote_abstract = true;
                            // The front matter now ends past what the closer
                            // wrote, which is what lets the other block follow
                            // this one.
                            *front_matter = top(bufs).len();
                        }
                        (false, false, true, Marker::Bare) => {
                            let open = keywords.take().expect("a keywords block is open");
                            close_keywords(bufs, open)?;
                            *wrote_keywords = true;
                            *front_matter = top(bufs).len();
                        }
                        (true, _, _, Marker::Word(_)) => {
                            return Err(nested(opening, "a figure group", line));
                        }
                        (false, true, _, Marker::Word(_)) => {
                            return Err(nested(opening, "an abstract", line));
                        }
                        (false, false, true, Marker::Word(_)) => {
                            return Err(nested(opening, "keywords", line));
                        }
                        (false, false, false, Marker::Word(_)) if front.is_some() => {
                            // The opener is a block boundary, so a record
                            // standing before it is retired, exactly as a
                            // group's opener retires one — the equation's too,
                            // for the reason given there.
                            *figure = None;
                            *equation = None;
                            match front.expect("the word is reserved") {
                                Front::Abstract => {
                                    *r#abstract = Some(open_abstract(
                                        line,
                                        bufs,
                                        &mode,
                                        *front_matter,
                                        *wrote_abstract,
                                    )?);
                                }
                                Front::Keywords => {
                                    *keywords = Some(open_keywords(
                                        line,
                                        bufs,
                                        &mode,
                                        *front_matter,
                                        *wrote_keywords,
                                    )?);
                                }
                            }
                        }
                        (false, false, false, _) => {
                            // The opener is a block boundary, so a record
                            // standing before it is retired: a caption inside
                            // the group is the group's own. The equation record
                            // goes too — the opener writes nothing into the
                            // frame, so its liveness test would not notice the
                            // boundary, and a name inside the group would be
                            // inserted before `Group.start`.
                            *figure = None;
                            *equation = None;
                            *group = Some(Group {
                                line,
                                depth: bufs.len(),
                                start: top(bufs).len(),
                                members: Vec::new(),
                                caption: None,
                            });
                        }
                    }
                    return Ok(());
                }

                // Neither front-matter block has anywhere to put a caption, so
                // a `: ` line inside one is named rather than printed. It does
                // not fall out of any rule around it: the caption arm attaches
                // over a group or a live record and neither block is either, so
                // `attaches` is false and the line would fall through to
                // `escape_into` — reaching the page as a bare `: ` inside a
                // float, or as a term in a keywords list. One guard for both,
                // because the hazard is one hazard.
                if let Some(what) = front_open(r#abstract, keywords)
                    && opens
                    && caption_marker(&text).is_some()
                {
                    return Err(Error::UnsupportedConstruct {
                        construct: format!("caption line inside {what}"),
                        location: Location::at(lines.line_of(range.start)),
                    });
                }

                // A paragraph that opens with `: ` captions the group it stands
                // in, or the standalone image, table or code block it stands
                // under. Everywhere else the marker is the ordinary prose it is
                // today, which is what keeps it from being a ban on a line an
                // author may already have written: the collision window is one
                // paragraph in one position.
                let marked = match opens {
                    true => caption_marker(&text),
                    false => None,
                };
                let attaches =
                    group.is_some() || figure.as_ref().is_some_and(|recorded| recorded.live(bufs));
                if let Some(rest) = marked
                    && attaches
                {
                    let line = lines.line_of(range.start);
                    // One construct takes one caption, and so does one group.
                    // Neither refusal falls out of the checks around it: a
                    // spliced region carries `#figure(…)`, which the content
                    // check accepts, and a group's caption is held rather than
                    // written at all.
                    let second = match group.as_ref() {
                        Some(held) => held.caption.is_some().then_some("figure group"),
                        None => figure
                            .as_ref()
                            .is_some_and(|recorded| recorded.captioned)
                            .then_some("figure"),
                    };
                    if let Some(what) = second {
                        return Err(Error::UnsupportedConstruct {
                            construct: format!("second caption for one {what}"),
                            location: Location::at(line),
                        });
                    }
                    *caption = Some(Caption {
                        line,
                        text: rest.to_string(),
                    });
                    // The caption is prose, so its content is walked as inline
                    // markdown into a frame of its own — the mechanism a list
                    // item, a block quote and a table cell already use.
                    //
                    // `para` is an offset into the frame below, and comparing
                    // it against this one's length would be reading a number
                    // against the wrong buffer. Clearing it is also what makes
                    // an image inside a caption unable to take the standalone
                    // form: a caption is not a paragraph.
                    *para = None;
                    bufs.push(String::new());
                    escape_into(top(bufs), rest);
                } else if let Some(recorded) = equation.as_ref()
                    && recorded.live(bufs)
                    && let Some(name) = equation_name(&text, lines.line_of(range.start))?
                {
                    // A name on the closing `$$`, on the line below it or in the
                    // paragraph below that, written where the equation was
                    // written: an insert at the record's end, which is the end
                    // of the buffer only in the adjacent case — a paragraph
                    // away the separator newlines already stand there, and an
                    // append would put the label after the break. Liveness is
                    // tested first, so a run after a dead record falls through
                    // to the refusal below or to prose; the run itself is
                    // consumed rather than escaped, which is what takes the
                    // group off the page.
                    let end = recorded.end();
                    declare(names, name, lines.line_of(range.start), true)?;
                    top(bufs).insert_str(end, &format!(" <{name}>"));
                    *equation = None;
                } else if opens
                    && caption.is_none()
                    && whole_paragraph(md, &range, *para_end)
                    && bare_group(&text).is_some()
                {
                    // A paragraph that is nothing but a `{#…}` group, with no
                    // caption open and nothing live to name, is a name written
                    // too far from its equation or above a figure with no
                    // caption to carry it — a mistake in every case the dialect
                    // can express, so it is refused at its own line rather than
                    // escaped onto the page, where a reference to it would fail
                    // at the reference's line and name neither. The paragraph
                    // is the unit and not the run, on `:::`'s own discipline:
                    // `An inline $x + 1$ {#eq:inline}` ends in a run that is a
                    // bare group and does not open its paragraph, and stays the
                    // prose Phase 4 made it. The caption test is defence in
                    // depth: the marker arm clears `para` before it pushes the
                    // caption's frame, so `opens` is already false inside one.
                    return Err(Error::UnsupportedConstruct {
                        construct: "name group with nothing to name".to_string(),
                        location: Location::at(lines.line_of(range.start)),
                    });
                } else {
                    if let Some(open) = caption.as_mut() {
                        open.text.push_str(&text);
                    }
                    *tail = escape_after(top(bufs), &text, before);
                }
            }
        }
        Event::SoftBreak => {
            hold(heading);
            top(bufs).push('\n');
        }

        // The function forms, not Typst's own `_…_` and `*…*`. Those
        // delimiters are word-boundary sensitive and CommonMark permits
        // intraword emphasis, so `foo*bar*baz` would reach the PDF with
        // literal underscores through one and would not compile at all
        // through the other.
        //
        // A term is plain text, so both forms are refused inside keywords under
        // one name: CommonMark calls `*x*` emphasis and `**x**` strong emphasis,
        // and an author told about the second having written the first learns
        // nothing the first name did not tell them.
        Event::Start(Tag::Emphasis) => {
            refuse_in_keywords(keywords, "emphasis", lines.line_of(range.start))?;
            top(bufs).push_str("#emph[");
        }
        Event::End(TagEnd::Emphasis) => top(bufs).push(']'),
        Event::Start(Tag::Strong) => {
            refuse_in_keywords(keywords, "emphasis", lines.line_of(range.start))?;
            top(bufs).push_str("#strong[");
        }
        Event::End(TagEnd::Strong) => top(bufs).push(']'),

        // The function form here is the only form there is: Typst has no
        // markup for a strike, so the delimiter argument above does not
        // arise. The parser admits a run of one tilde as well as two, so
        // `~struck~` reaches this arm too.
        Event::Start(Tag::Strikethrough) => {
            refuse_in_keywords(keywords, "strikethrough", lines.line_of(range.start))?;
            top(bufs).push_str("#strike[");
        }
        Event::End(TagEnd::Strikethrough) => top(bufs).push(']'),

        // The content is a string literal, never the markup escape, so it
        // reaches the PDF verbatim whatever it holds.
        Event::Code(inline) => {
            // A `;` inside `#raw("a;b")` is a semicolon the author never wrote
            // as a separator, which is the whole reason a term is plain text.
            refuse_in_keywords(keywords, "inline code", lines.line_of(range.start))?;
            let out = top(bufs);
            out.push_str("#raw(");
            out.push_str(&typst_string(&inline));
            out.push(')');
        }

        // A formula travels the same way a code span's content does: it is
        // Typst markup by the time it is written, so it does not go through
        // `escape_into`, which would break every span it touched.
        //
        // The metadata block needs no guard here, unlike the text arm: its body
        // reaches the walk as raw code text, so no inline event is produced
        // inside it at all.
        Event::InlineMath(latex) => {
            refuse_in_keywords(keywords, "formula", lines.line_of(range.start))?;
            let markup = math::convert(&latex, lines.line_of(range.start))?;
            let out = top(bufs);
            out.push('$');
            out.push_str(&markup);
            out.push('$');
            *math = true;
        }

        // Typst's block equation is the same two delimiters with whitespace
        // inside them — `typst::syntax::ast::Equation::block` tests for a space
        // after the opening one and before the closing one, so `$ x $` is a
        // block where `$x$`, `$ x$` and `$x $` are not. How that block then
        // sits — its spacing, its alignment, whether it is numbered — is a look
        // decision, and a look reaches it with
        // `show math.equation.where(block: true)` over a Typst element, the way
        // every bundled one already reaches `raw` and `table.cell`. So nothing
        // here is exported and nothing joins the look contract.
        //
        // The arm consults no position. An image carries no signal about which
        // form its author wanted, which is why `write_image` infers one from the
        // paragraph; `$$` *is* that signal. So the block form is written
        // wherever the span sits, and a paragraph holding one is split by it —
        // which is what the author's own `$$` asked for.
        Event::DisplayMath(latex) => {
            // A `$$` is an inline event inside a paragraph, so the block guard
            // above does not reach it. A numbered equation here would take
            // `math.equation`'s counter from inside a float, which is the
            // figure machinery an abstract is supposed to take none of.
            if r#abstract.is_some() {
                return Err(Error::UnsupportedConstruct {
                    construct: "display equation inside an abstract".to_string(),
                    location: Location::at(lines.line_of(range.start)),
                });
            }
            refuse_in_keywords(keywords, "formula", lines.line_of(range.start))?;
            let markup = math::convert(&latex, lines.line_of(range.start))?;
            let written = format!("$ {markup} $");
            let depth = bufs.len();
            let out = top(bufs);
            let start = out.len();
            out.push_str(&written);
            *math = true;

            // The record a `{#name}` group looks back at. **Nothing is recorded
            // while a caption is open**, and that guard is the whole of what
            // stops a display span inside a caption stealing the caption's own
            // name: `: See $$x = 1$$ {#fig:one}` names the *figure*, as it has
            // since Phase 3. The record's liveness test does not refuse it — the
            // marker arm pushes the caption's frame before anything later in
            // that paragraph is written, so the span records at that deeper
            // frame and would be spent at the same one, with nothing in between
            // to fail the content check.
            //
            // A `Walk` field rather than a frame-depth test, because a display
            // span nested inside a link inside a caption sits deeper still.
            *equation = caption.is_none().then_some(Equation {
                depth,
                start,
                written,
            });
        }

        // A URL reaches Typst as a string literal, never as markup, so
        // `typst_string` carries it whatever it holds. The link text is
        // ordinary inline content, so the markup escape still applies to
        // it — which is what stops Typst reading an autolink's own text as
        // a second link, or an email address as a reference.
        Event::Start(Tag::Link {
            link_type,
            dest_url,
            title,
            ..
        }) => {
            // The walk has room for one open link, and the dialect has no use
            // for a second: a reader could not tell which address a click
            // opens. Markdown itself makes the outer brackets plain text around
            // every inner link but an autolink, so an address in angle brackets
            // is the one that arrives here. A citation is a link only because
            // the callback made it one, so it is named as what the author wrote.
            if let Some(outer) = link {
                let outer = if wrote_citation(outer) {
                    "citation"
                } else {
                    "link"
                };
                return Err(Error::UnsupportedConstruct {
                    construct: format!("link inside a {outer}"),
                    location: Location::at(lines.line_of(range.start)),
                });
            }

            // Neither shape can be emitted honestly. `#link("")` fails the
            // compile naming neither construct nor line, and a title is
            // something neither `link` nor the PDF can carry, so passing it
            // on would mean dropping it.
            if dest_url.is_empty() {
                return Err(Error::UnsupportedConstruct {
                    construct: "link with an empty destination".to_string(),
                    location: Location::at(lines.line_of(range.start)),
                });
            }
            if !title.is_empty() {
                return Err(Error::UnsupportedConstruct {
                    construct: "link with a title".to_string(),
                    location: Location::at(lines.line_of(range.start)),
                });
            }

            // Every other form arrives with its destination resolved, so
            // the email autolink is the one case with work left: its
            // destination is the bare address, and the scheme is ours.
            let url = match link_type {
                LinkType::Email => format!("mailto:{dest_url}"),
                _ => dest_url.into_string(),
            };

            // The text goes into a frame of its own, the way a table cell's
            // already does, because whether it is empty is a later event and
            // that emptiness is the whole discriminator. Nothing else changes:
            // the end arm reassembles exactly the call this arm used to write.
            //
            // A frame here makes `para == top(bufs).len()` newly *reachable*
            // inside a link, so `caption_marker` can fire on a text run there.
            // It can never attach: `Figure::live` wants the recorded frame on
            // top, and a link frame is always one deeper than any recorded
            // block. An image inside a link flushes into this frame for the
            // same reason and writes the same bytes, and it is never standalone
            // there, since `para` is never `Some(0)`.
            *link = Some(LinkFrame {
                url,
                line: lines.line_of(range.start),
                link_type,
            });
            bufs.push(String::new());
        }
        // A link with no text at all and a `#` destination is a reference to a
        // name the document declares. Every link that carries text is the link
        // it has always been, whatever its destination — scoping by the text
        // rather than by declaredness is what leaves `[Introduction](#introduction)`,
        // the ordinary anchor idiom, meaning what it always meant.
        //
        // **Empty means empty.** `[ ](#name)` is a link, because the
        // discriminator has to be statable and `is_empty` is, where "text that
        // renders to nothing" is not.
        //
        // `#ref(<name>)` is the function form, not Typst's `@name` marker, on
        // the argument that put `#emph[…]` here over `_…_`: the marker swallows
        // what follows it, so `[](#fig:one)s` would emit `@fig:ones` and fail
        // the compile on a label the author never typed.
        Event::End(TagEnd::Link) => {
            let text = bufs.pop().expect("a link end follows its start");
            let frame = link.take().expect("a link end follows its start");

            // A citation is decided before either of the two below, and its
            // collected text is discarded: the payload is the destination the
            // callback wrote, and the brackets' content is that same payload
            // escaped as prose.
            if wrote_citation(&frame) {
                // A citation is inline text, so the block guard above does not
                // reach it either. One here would reach `check_citations` from
                // a position no reference list is guaranteed to follow.
                refuse_in_keywords(keywords, "citation", frame.line)?;
                if r#abstract.is_some() {
                    return Err(Error::UnsupportedConstruct {
                        construct: "citation inside an abstract".to_string(),
                        location: Location::at(frame.line),
                    });
                }
                let (form, keys) = cite_key(&frame.url, frame.line)?;
                // Every key joins the list at the group's line, so a key the
                // bibliography does not hold is named at the line its bracket
                // sits on, and `check_citations` reads nothing new.
                for key in &keys {
                    names.cited.push((key.to_string(), frame.line));
                }
                // A group's calls are adjacent with nothing between them. Typst
                // gathers `cite` elements separated by nothing, or by space
                // alone, into one group — one parenthesis, the style's own
                // separator between the sources — and a space here would be a
                // byte the author did not write.
                let out = top(bufs);
                for key in keys {
                    out.push_str("#cite(label(");
                    out.push_str(&typst_string(key));
                    out.push(')');
                    out.push_str(form.argument());
                    out.push(')');
                }
                return Ok(());
            }

            // A `;` inside a URL is a semicolon the author never wrote as a
            // separator, exactly as one inside a code span is — and a `#ref`
            // reaches this arm too, an empty-texted link being what one is.
            refuse_in_keywords(keywords, "link", frame.line)?;
            match frame.url.strip_prefix('#').filter(|_| text.is_empty()) {
                Some(name) => {
                    names.referenced.push((name.to_string(), frame.line));
                    let out = top(bufs);
                    out.push_str("#ref(<");
                    out.push_str(name);
                    out.push_str(">)");
                }
                None => {
                    let out = top(bufs);
                    out.push_str("#link(");
                    out.push_str(&typst_string(&frame.url));
                    out.push_str(")[");
                    out.push_str(&text);
                    out.push(']');
                }
            }
        }

        // An image is the one construct that needs a file, so this arm is
        // where the pipeline decides which files it will ever ask for. What
        // survives the checks opens the alt capture and joins the shopping
        // list.
        //
        // **A URL returns before any path is made of it.** It is an address,
        // not a path relative to anything, so its identity is the string the
        // author wrote: `Sources::resolve` normalises through `VirtualPath`,
        // which drops a non-leading empty segment and would turn `https://`
        // into `https:/`, and a section's prefix would put `sections/` in front
        // of it. Only the two checks that read the written destination and the
        // title run first. The list carries the URL as written, and the source
        // asks for `remote_name` of it, which a local path can never land on.
        //
        // **`check_image` is handed both the written destination and the one it
        // landed on, and the division is which string each shape is read off —
        // not which of them is computed first.** A scheme, a leading `/`, a
        // backslash and an empty destination are properties of what the author
        // *wrote*: `typst-syntax` normalises a non-leading empty segment away,
        // so `/x.png` prefixed to `one//x.png` would read as `/one/x.png` and an
        // absolute path would be laundered into a relative one, silently, and
        // `![alt]()` prefixed to `one/` would stop being empty at all.
        //
        // Leaving the document's folder is the one shape that is a property of
        // where the path *lands*, so it is the one read off the resolved
        // destination. That is what lets a section name a figure beside the
        // master: `../figures/plot.svg` written in `sections/method.md` lands on
        // `figures/plot.svg`, inside the folder, and only `../../escape.png`
        // actually climbs out.
        Event::Start(Tag::Image {
            dest_url, title, ..
        }) => {
            let line = lines.line_of(range.start);
            refuse_in_keywords(keywords, "image", line)?;

            check_destination(&dest_url, &title, line)?;

            // For a local image, the path the master would have written. It is
            // the identity every downstream reader keys on — the Typst source,
            // the world's `FileId`, and both wrappers' dedupe — which is why it
            // is settled here, at the one place that knows both the destination
            // and the file it was written in.
            let (listed, name) = if is_url(&dest_url) {
                (dest_url.to_string(), remote_name(&dest_url))
            } else {
                let dest = sources.resolve(line, &dest_url);
                check_image(&dest_url, &dest, line)?;
                (dest.clone(), dest)
            };
            images.push(ImageRef {
                path: listed,
                location: Location::at(line),
            });
            *alt = Some(AltCapture {
                opened: *para == Some(top(bufs).len()),
                path: name,
                text: String::new(),
                depth: 0,
            });
        }

        // A definition's content belongs to the reference that cites it, so
        // the region itself is never emitted. What it owes is settled at the
        // line it sits on, and the walk then skips it.
        Event::Start(Tag::FootnoteDefinition(label)) => {
            let line = lines.line_of(range.start);
            match &mut mode {
                Mode::Document(notes) => notes.enter(label_of(&label), line)?,
                // The parser hoists a definition indented straight under
                // another one to a sibling at the top level. One in a quote or
                // a list inside another stays where it is, and arrives here.
                // Refusing it keeps the walk of the definitions free of a
                // nesting it has no answer for.
                Mode::Definition => {
                    return Err(Error::UnsupportedConstruct {
                        construct: "footnote definition inside a footnote definition".to_string(),
                        location: Location::at(line),
                    });
                }
            }
        }

        // Typst takes a footnote's content at the reference site, so the first
        // reference to a label carries the content and every later one points
        // at the name that first one wrote. The user's own label text never
        // reaches the output: a markdown label may hold any character and a
        // Typst label may not, and generating the name removes the escaping
        // question rather than answering it. Typst numbers footnotes in
        // placement order, which is the order GFM numbers them in, so the
        // emitter writes no number itself.
        Event::FootnoteReference(label) => {
            refuse_in_keywords(keywords, "footnote", lines.line_of(range.start))?;
            let Mode::Document(notes) = &mut mode else {
                // Resolving a footnote inside a footnote would mean a recursive
                // substitution with a cycle check, for a construct real
                // articles do not carry.
                return Err(Error::UnsupportedConstruct {
                    construct: "footnote reference inside a footnote definition".to_string(),
                    location: Location::at(lines.line_of(range.start)),
                });
            };

            let label = label_of(&label);
            match notes.numbers.get(&label) {
                Some(number) => top(bufs).push_str(&format!("#footnote(<fn-{number}>)")),
                None => {
                    let number = notes.numbers.len() + 1;
                    notes.numbers.insert(label.clone(), number);
                    hold(heading);

                    let out = top(bufs);
                    out.push_str("#footnote[");
                    // A definition whose translation failed writes an empty
                    // footnote here and does not raise. Its own region raises,
                    // at the position that error belongs to, which is what lets
                    // an error between this reference and that region be
                    // reported first.
                    if let Ok(body) = notes.found.body(&label) {
                        out.push_str(&body.content);
                        images.extend(body.images.iter().cloned());
                        *math |= body.math;
                        *wrote_checklist |= body.checklist;
                        // A name inside a definition is declared where the
                        // definition is *set*, which is here — so an uncited
                        // definition declares nothing, and a reference to a name
                        // only it carries is refused, which is what Typst would
                        // do with a label that reached no page.
                        for seen in &body.names.declared {
                            declare(names, &seen.name, seen.line, seen.equation)?;
                        }
                        names
                            .referenced
                            .extend(body.names.referenced.iter().cloned());
                        // A citation inside a definition is cited where the
                        // definition is set, which is here — so an uncited
                        // definition cites nothing, exactly as it declares
                        // nothing.
                        names.cited.extend(body.names.cited.iter().cloned());
                    }
                    top(bufs).push_str(&format!("]<fn-{number}>"));
                }
            }
        }

        // Typst's line break is a `\` before a newline. The same `\`
        // directly before text is an escape sequence instead.
        // A hard break is written as a `\` and a newline, which inside a term
        // is a line break in the middle of an index term. An abstract permits
        // one, so the divergence is the author's to be told about.
        Event::HardBreak => {
            refuse_in_keywords(keywords, "hard break", lines.line_of(range.start))?;
            hold(heading);
            top(bufs).push_str("\\\n");
        }

        // The emitter names the rule and owns nothing about its look.
        Event::Rule => top(bufs).push_str("\n#divider()\n"),

        other => {
            return Err(Error::UnsupportedConstruct {
                construct: describe(&other).to_string(),
                location: Location::at(lines.line_of(range.start)),
            });
        }
    }

    Ok(())
}

/// Say that the open heading, if there is one, holds what would end it early: a
/// line break, or a note's first reference and the label after it.
fn hold(heading: &mut Option<(usize, bool)>) {
    if let Some((_, holds)) = heading {
        *holds = true;
    }
}

/// The buffer the walk is currently writing into.
fn top(bufs: &mut [String]) -> &mut String {
    bufs.last_mut().expect("the document body is always open")
}

// -- paths ------------------------------------------------------------------

/// A shape a path in this dialect may not have.
///
/// Two renderings rather than one sentence, because the two readers name the
/// path differently: an image arm says what the image is, and a frontmatter key
/// says what the key takes. The rule underneath is the same rule, which is the
/// point of the enum.
///
/// **The first three are properties of what the author wrote and the last is a
/// property of where the path lands**, which is the division
/// [`written_shape`] and [`landed_path`] are named after.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PathShape {
    Scheme,
    Absolute,
    Backslash,
    Escapes,
}

impl PathShape {
    /// The fragment the image arm names.
    ///
    /// `Scheme` names the schemes it leaves out, because an `http` or `https`
    /// destination never reaches this check: the image arm takes it as a URL
    /// first, and "a URL destination" would read as a contradiction beside one
    /// that compiles.
    fn image(self) -> &'static str {
        match self {
            PathShape::Scheme => "a URL scheme other than http or https",
            PathShape::Absolute => "an absolute path",
            PathShape::Backslash => "a backslash in its path",
            PathShape::Escapes => "a path that leaves the document's folder",
        }
    }

    /// The fragment a frontmatter key that takes a path names.
    ///
    /// `Escapes` reads the same words in both, and that is deliberate: the other
    /// three are about how a destination is *spelled*, where this one is about
    /// its effect, and an effect has no second phrasing to earn.
    pub fn key(self) -> &'static str {
        match self {
            PathShape::Scheme => "a URL",
            PathShape::Absolute => "an absolute path",
            PathShape::Backslash => "a path with a backslash",
            PathShape::Escapes => "a path that leaves the document's folder",
        }
    }
}

/// The shapes a destination is refused for by how it is *written*.
///
/// A scheme names something other than a file beside the document, which
/// catches `data:`, `file:` and the drive path `C:\figure.png`. An image arm
/// has already taken an `http` or `https` destination as a URL by the time it
/// asks, and the `bibliography` key and the include marker refuse every URL. An
/// absolute path converts on one machine only; a Windows separator writes a
/// segment Typst's own virtual filesystem cannot hold.
///
/// **These are read off the destination the author wrote and never off the one
/// it resolved to**, which is load-bearing rather than tidy: `Sources::resolve`
/// is a `format!` with no guard, so `/x.png` written in a section becomes
/// `sections//x.png`, and `typst-syntax` maps a non-leading empty segment to
/// `Component::Current` and ignores it — read off the prefixed string, an
/// absolute path would be laundered into a relative one with nothing raised.
///
/// **The backslash is tested here rather than inferred from `VirtualPath`'s own
/// error**, because [`landed_path`] can now fail for a second reason and the two
/// would be indistinguishable. `components()` splits on `/` and a backslash
/// lands inside a segment `Segment::new` rejects, so this test is exactly the
/// `PathError::Backslash` it replaces.
fn written_shape(dest: &str) -> std::result::Result<(), PathShape> {
    if has_scheme(dest) {
        return Err(PathShape::Scheme);
    }
    if dest.starts_with('/') {
        return Err(PathShape::Absolute);
    }
    if dest.contains('\\') {
        return Err(PathShape::Backslash);
    }
    Ok(())
}

/// The virtual path a destination lands on, or the one shape that is a property
/// of *where* it lands rather than of how it was written.
///
/// A document and the files it names travel as one folder, so a path that leaves
/// that folder is refused — but leaving it is not the same statement as carrying
/// a `..`. `sections/../figures/plot.svg` carries one and lands inside;
/// `../figures/plot.svg` carries one and does not. `Segments::push_component`
/// pops a segment for a parent component and returns `PathError::Escapes` only
/// when there is nothing left to pop, which is this dialect's rule stated once by
/// the layer that owns the virtual root.
///
/// **The resolution happens here rather than after the check**, so the extension
/// is read off the same `VirtualPath` `crate::file_id` will later build, and a
/// caller never hands `file_id` a path it cannot build — which returns
/// `Error::Internal`, whose own contract says a broken build rather than bad
/// input.
fn landed_path(dest: &str) -> std::result::Result<VirtualPath, PathShape> {
    VirtualPath::new(dest).map_err(|error| match error {
        PathError::Escapes => PathShape::Escapes,
        PathError::Backslash => PathShape::Backslash,
    })
}

/// Both halves, for a caller whose written destination is where it lands.
///
/// The `bibliography` frontmatter key is one — it is the master's own key, and
/// `crate::frontmatter::parse` holds no `Sources` to prefix anything with — and
/// [`lone_markdown_link`] is the other, reading it as a predicate to tell an
/// include marker from a link the dialect would refuse as a path.
pub(crate) fn portable_path(dest: &str) -> std::result::Result<(), PathShape> {
    written_shape(dest)?;
    landed_path(dest)?;
    Ok(())
}

// -- images -----------------------------------------------------------------

/// Refuse the two image destinations the link arm refuses too, for the same
/// two reasons: an empty destination, and a title.
///
/// **These run before anything else, on the destination as written**, because
/// they are the only checks a URL and a local path share. `![alt]()` stays an
/// empty destination rather than whatever it would look like with `sections/`
/// in front of it.
fn check_destination(written: &str, title: &str, line: usize) -> Result<()> {
    let refuse = |construct: &str| {
        Err(Error::UnsupportedConstruct {
            construct: construct.to_string(),
            location: Location::at(line),
        })
    };

    if written.is_empty() {
        return refuse("image with an empty destination");
    }
    if !title.is_empty() {
        return refuse("image with a title");
    }
    Ok(())
}

/// Refuse every local image path the pipeline cannot carry, naming the shape.
///
/// **Two destinations rather than one, because the shapes divide by what each is
/// a property of.** `written` is what the author typed; `landed` is where it
/// resolved to — the same string for an image the master names, and prefixed
/// with the section's own directory for one written in a section. A URL never
/// arrives here: the image arm takes it before anything is resolved.
///
/// The first three are [`written_shape`]'s and are read off `written`, which is
/// what keeps `/x.png` an absolute path rather than whatever it would look like
/// with `sections/` in front of it. The next is [`landed_path`]'s and is read
/// off `landed`, because leaving the document's folder is a property of where a
/// path ends up: `../figures/plot.svg` written under `sections/` lands inside
/// the folder and only `../../escape.png` climbs out. **Which string reaches
/// which check is the whole of the division** — not when the prefix is
/// computed. The last is the format gate's first half: Typst reads the
/// extension before the content, so an extension it does not name leaves the
/// format undecided, and the dialect refuses to guess about a file.
///
/// A shape is named before an extension, as it always has been, so `../../a.bmp`
/// is refused for leaving the folder and not for its ending.
fn check_image(written: &str, landed: &str, line: usize) -> Result<()> {
    let refuse = |construct: String| {
        Err(Error::UnsupportedConstruct {
            construct,
            location: Location::at(line),
        })
    };

    if let Err(shape) = written_shape(written) {
        return refuse(format!("image with {}", shape.image()));
    }

    let vpath = match landed_path(landed) {
        Ok(vpath) => vpath,
        Err(shape) => return refuse(format!("image with {}", shape.image())),
    };
    match vpath.extension() {
        None => refuse("image with no file extension".to_string()),
        Some(extension) if !IMAGE_EXTENSIONS.contains(&extension) => {
            refuse(format!("image with a .{extension} extension"))
        }
        Some(_) => Ok(()),
    }
}

/// The extension of a path the walk has already accepted.
///
/// This reads `VirtualPath::extension`, the function Typst's own format
/// detection reads, so the two can never disagree about where a name ends and
/// its extension begins.
pub(crate) fn extension_of(path: &str) -> Option<String> {
    VirtualPath::new(path).ok()?.extension().map(str::to_string)
}

/// The same path with its `.` and `..` segments resolved away, where it resolves
/// at all.
///
/// `crate::sections::Sources::resolve` reads this so that one file named two
/// ways arrives as one string: `figures/plot.svg` written by the master and
/// `../figures/plot.svg` written by a section under `sections/` are the same
/// file, and `crate::collect` keys `supplied`, `seen` and the world's `FileId` on
/// that string. **`None` is not a refusal** — it is a path that leaves the
/// folder, which [`check_image`] refuses in the author's own words and at the
/// author's own line.
pub(crate) fn normalise(path: &str) -> Option<String> {
    VirtualPath::new(path)
        .ok()
        .map(|vpath| vpath.get_without_slash().to_string())
}

/// True when the destination opens with a URI scheme, as RFC 3986 writes one.
///
/// This is what turns `data:` and `file:` into errors, and the Windows drive
/// path `C:\figure.png` with them. The relative form is the portable one. An
/// image arm asks [`is_url`] first, so `http:` and `https:` reach this only from
/// a reader that refuses every URL.
fn has_scheme(dest: &str) -> bool {
    let Some(colon) = dest.find(':') else {
        return false;
    };
    let mut chars = dest[..colon].chars();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic())
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
}

/// True when an image destination is a URL: its scheme, read the way
/// [`has_scheme`] reads one, is `http` or `https` in any case.
///
/// **The scheme alone decides.** Nothing looks for a `//`, so the malformed
/// `https:/example.com/x.png` is a URL too. It then fails where it is fetched,
/// naming itself, rather than being refused under a sentence about other
/// schemes.
pub(crate) fn is_url(dest: &str) -> bool {
    has_scheme(dest)
        && dest.split_once(':').is_some_and(|(scheme, _)| {
            scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https")
        })
}

/// The name the generated source asks for in place of a URL.
///
/// `remote/`, then the sixteen lowercase hex digits of the URL's 64-bit FNV-1a
/// hash. `specs/images_spec.md` §2 records the two choices:
///
/// - **No extension**, so Typst detects the format from the bytes. A URL is not
///   a file name, and its ending says nothing reliable about what it serves.
///   It also keeps the name clear of every local path, since [`check_image`]
///   refuses a local path with no extension.
/// - **A hash and not a counter**, so the name depends on the URL alone and not
///   on which walk meets it first. A footnote definition's images are walked
///   separately, by [`collect_definitions`].
///
/// Written by hand, with no dependency, because the algorithm is two lines.
pub(crate) fn remote_name(url: &str) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in url.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    format!("remote/{hash:016x}")
}

/// One image as a Typst call, without the leading `#`.
///
/// The path and the alt both travel as string literals, never as markup, so a
/// `#` in a filename and a `"` in an alt text both survive. An empty alt leaves
/// the argument out rather than naming an empty description.
fn image_call(path: &str, alt: &str) -> String {
    let mut out = String::from("image(");
    out.push_str(&typst_string(path));
    if !alt.is_empty() {
        out.push_str(", alt: ");
        out.push_str(&typst_string(alt));
    }
    out.push(')');
    out
}

/// Write a finished image call in the form the source drew.
///
/// Typst lays an image out as a block, and its documented inline form is
/// `box(image(..))`. A paragraph holding one image and nothing else is a block
/// in the source too, so it stays one; every other occurrence would otherwise
/// split the paragraph around it, which rewrites the user's prose.
fn write_image(bufs: &mut [String], call: &str, standalone: bool) {
    let out = top(bufs);
    if standalone {
        out.push('#');
        out.push_str(call);
    } else {
        out.push_str("#box(");
        out.push_str(call);
        out.push(')');
    }
}

// -- captions ---------------------------------------------------------------

/// Write a block-level call in a block of its own, and record where it stands.
///
/// A table and a code block own their separators where a standalone image does
/// not: this pushes both the `'\n'` that opens the block and the one that
/// closes it, where an image takes both from the paragraph arms around it. So
/// **the record starts after the leading newline**. Recorded from before it,
/// `splice_caption`'s truncate would eat the block separator and glue
/// `#figure(` onto the line above.
///
/// The call arrives without its `#`, the way `image_call` returns one, because
/// that bare call is what a `#figure(…)` wraps: a `#` inside a code context is
/// a syntax error rather than a mismatch. `splice` says whether a caption will
/// wrap it or extend it.
fn write_block(bufs: &mut [String], figure: &mut Option<Figure>, call: String, splice: Splice) {
    let depth = bufs.len();
    let out = top(bufs);
    out.push('\n');
    let start = out.len();
    out.push('#');
    out.push_str(&call);
    out.push('\n');

    *figure = Some(Figure {
        depth,
        start,
        written: format!("#{call}"),
        body: call,
        captioned: false,
        splice,
    });
}

/// The caption a paragraph's first text run opens with, if it opens with the
/// marker at all.
///
/// `: ` is the marker because it costs nothing in this dialect: it is Pandoc's
/// own table-caption spelling, GFM gives it no meaning, and `options` parses
/// such a line as an ordinary paragraph.
///
/// The colon alone is the marker too. It is how an author writes one with
/// nothing after it — the parser strips a line's trailing space, so `": "`
/// never survives as a text event — and that shape is a mistake the dialect
/// names rather than a caption it guesses at.
fn caption_marker(text: &str) -> Option<&str> {
    match text {
        ":" => Some(""),
        _ => text.strip_prefix(": "),
    }
}

/// Read one caption paragraph: its words, and the name that rode its end.
///
/// Shared by the single construct and the group, because the line is the same
/// line and its two refusals are the same two. What differs is only when the
/// reading is spent — at once for one construct, at the closer for a group.
///
/// The name is read from the unescaped copy the walk kept, because
/// `escape_into` has turned `{#fig-two}` into `{\#fig\-two}` in the buffer by
/// now — `#`, `-` and `_` are all in `SPECIAL`.
///
/// **That copy holds the text alone**, so it can end with a group the caption
/// does not end with: one inside bold or a link, one a formula or a note
/// follows, one broken over two lines. The buffer is what tells them apart, and
/// the name is refused there: a name has one place, and nothing is guessed.
fn caption_words(names: &mut Names, caption: &Caption, content: &str) -> Result<Words> {
    let content = content.trim();
    let typed = caption.text.trim_end();
    let named = caption_name(typed, caption.line)?;

    // The group leaves the caption, and that is not a substring removal of what
    // the author typed. It is stripped from the buffer as its own escaped form,
    // which is exact for a group in plain text. Of the two positional rules,
    // `escape_into`'s looks back no further than the last newline, and
    // `escape_after`'s asks only what a piece begins with. The group opens with
    // `{`, so no character inside it escapes differently in place than it does
    // alone. A buffer that does not end with that form therefore has markup or a
    // line break in the group, or something after it that is not text.
    let content = match named {
        Some((group, _)) => {
            let mut escaped = String::new();
            escape_into(&mut escaped, group);
            let Some(rest) = content.strip_suffix(escaped.as_str()) else {
                return Err(Error::Name {
                    location: Location::at(caption.line),
                    problem: format!(
                        "'{group}' must be the last thing in its caption, on one line and outside bold, italics and links"
                    ),
                });
            };
            // A hard break before the group is one `\` with nothing after it now, and
            // it would take the bracket that closes the caption. The author's own `\`
            // is written as two, so an odd run ends in a break and an even one does
            // not. Two breaks in a row are two runs, one to a line.
            let mut kept = rest.trim_end();
            while (kept.len() - kept.trim_end_matches('\\').len()) % 2 == 1 {
                kept = kept[..kept.len() - 1].trim_end();
            }
            kept
        }
        None => content,
    };

    // A marker with no caption after it would put a bare "Figure 1:" on the
    // page, which is a mistake better named than emitted. The test runs after
    // the group is dropped, so a line carrying a name and no words is refused
    // here too rather than captioning a figure with nothing.
    if content.is_empty() {
        return Err(Error::UnsupportedConstruct {
            construct: "caption with no text".to_string(),
            location: Location::at(caption.line),
        });
    }

    if let Some((_, name)) = named {
        declare(names, name, caption.line, false)?;
    }

    Ok(Words {
        line: caption.line,
        content: content.to_string(),
        name: named.map(|(_, name)| name.to_string()),
    })
}

/// Rewrite a recorded block into the figure its caption makes it.
///
/// **The caption is what makes a figure**, which is why this runs only where a
/// caption line stands. An uncaptioned `#figure` prints no number and still
/// consumes the counter, so the next captioned one would read "Figure 2" with
/// no Figure 1 anywhere, and `figure` centres its body where a bare block sits
/// flush left. Wrapping unconditionally would therefore re-lay-out and
/// mis-number every document that shows an image, a table or a code block,
/// which is the property `mpdf-004` Phase 3 stated: no document's typeset
/// output changes unless its author asks.
///
/// The truncate unwinds two newlines the paragraph arms have already pushed —
/// one closing the image's paragraph, one opening the caption's, for a
/// paragraph that is about to be consumed. It is one of the two writes in this
/// file that are not appends — [`close_group`] is the other — and it updates
/// the record it spends.
///
/// The emitter writes no supplement, no separator and no number: the author
/// supplies the words, and the look decides what a caption looks like.
fn splice_caption(bufs: &mut [String], figure: &mut Option<Figure>, words: &Words) {
    let recorded = figure
        .as_mut()
        .expect("a caption opens only over a recorded figure or a group");
    let call = match recorded.splice {
        Splice::Wrap => {
            let mut call = format!("#figure({}, caption: [{}])", recorded.body, words.content);
            // The label rides the same string the record keeps. Appended to
            // the buffer alone it would fail `Figure::live`'s content check,
            // and Phase 1's second-caption refusal would silently stop firing
            // over a named figure.
            if let Some(name) = &words.name {
                call.push_str(&format!(" <{name}>"));
            }
            call
        }
        // **The name goes into the call, not after it.** The look builds the
        // figure inside `context`, and a label written after the call lands on
        // the context element: Typst refuses it with `cannot reference
        // context`. Passed in, the look attaches it to the figure it built.
        Splice::Diagram => {
            let args = recorded
                .body
                .strip_suffix(')')
                .expect("a diagram call ends with its closing parenthesis");
            let mut call = format!("#{args}, caption: [{}]", words.content);
            if let Some(name) = &words.name {
                call.push_str(&format!(", name: label({})", typst_string(name)));
            }
            call.push(')');
            call
        }
    };

    let out = top(bufs);
    out.truncate(recorded.start);
    out.push_str(&call);

    recorded.written = call;
    recorded.captioned = true;
}

// -- groups -----------------------------------------------------------------

/// The front-matter block a reserved word opens.
///
/// The word is the author's spelling and this is what the walk dispatches on,
/// so the table below is the only place the two are related. Every member costs
/// a slot on [`Walk`], a look export, its own refusals and its own gate rows —
/// **the mechanism generalises and the namespace does not**, which is why a
/// third word is a phase rather than a line here.
enum Front {
    Abstract,
    Keywords,
}

/// The words `:::` reserves, and the construct each one opens.
///
/// **Two entries, and the shape is the point.** `abstract` and `keywords` are
/// the words the dialect reads; every other one is the author's own convention
/// and opens the figure group it always did. A third reserved word would be a
/// third entry here rather than a third mechanism anywhere — but it would still
/// buy its own look export, its own refusals and its own gate rows, which is
/// what keeps this a table and not an open namespace.
const RESERVED: [(&str, Front); 2] = [("abstract", Front::Abstract), ("keywords", Front::Keywords)];

/// The construct a `:::` opener's word reserves, if it reserves one.
fn reserved(word: &str) -> Option<&'static Front> {
    RESERVED
        .iter()
        .find_map(|(name, front)| (*name == word).then_some(front))
}

/// What a front-matter construct is called in a message about it.
///
/// The nesting sentence names what the author nested, so the two constructs
/// answer for themselves here rather than at each of the arms that ask.
fn front_name(front: &Front) -> &'static str {
    match front {
        Front::Abstract => "abstract",
        Front::Keywords => "keywords",
    }
}

/// Which front-matter block the walk is inside, named the way a refusal about
/// what stands *in* one names it.
///
/// The article differs from [`front_name`]'s and that is the whole reason this
/// is a second function: "a block inside **an abstract**" against "a block
/// inside **keywords**". Only one can be open, so the order decides nothing.
fn front_open(r#abstract: &Option<Abstract>, keywords: &Option<Keywords>) -> Option<&'static str> {
    match (r#abstract, keywords) {
        (Some(_), _) => Some("an abstract"),
        (_, Some(_)) => Some("keywords"),
        _ => None,
    }
}

/// Which delimiter a `:::` paragraph is.
///
/// **Neither variant names a single construct any more.** A bare `:::` closes
/// whichever of the three is open and opens a group where none is; a word opens
/// the front-matter block [`RESERVED`] names and a group where it names none.
/// What the paragraph *is* is settled here; what it *does* is settled by the
/// walk, which is the only place that knows what already stands open.
enum Marker {
    /// `:::` — a closer, and an opener where nothing is open.
    Bare,
    /// `::: word` — an opener, and only ever an opener.
    Word(String),
}

/// The delimiter a paragraph's whole text is, if it is one at all.
///
/// **The word after an opener is returned rather than discarded, and the
/// dialect reads the two [`RESERVED`] names it.** `abstract` and `keywords`
/// open the front-matter blocks; `table`, `figure` and everything else stay the
/// author's convention over a group, because Typst infers a figure's kind from
/// the `grid` it is handed and no word ever selects one. One word and no more,
/// because `::::`, `:::x` and
/// `::: two words` are mistypings better named than guessed at — a reserved
/// position that is reserved for some spellings and not others is a rule no
/// author can hold.
fn group_marker(run: &str) -> Option<Marker> {
    if run == ":::" {
        return Some(Marker::Bare);
    }
    let word = run.strip_prefix("::: ")?;
    (!word.is_empty() && !word.contains(char::is_whitespace))
        .then(|| Marker::Word(word.to_string()))
}

/// Whether a text run is the whole of the paragraph it opens.
///
/// The one question a run cannot answer about itself, and the trap [`Figure`]
/// records at length: the next event settles it, and nothing here is held
/// across one. The paragraph's own source span answers it now, since the parser
/// hands a `Start` event the range of the whole element — whitespace is all that
/// may stand between the run's end and the paragraph's.
fn whole_paragraph(md: &str, run: &Range<usize>, para_end: Option<usize>) -> bool {
    match para_end {
        Some(end) if run.end <= end => md[run.end..end].trim().is_empty(),
        _ => false,
    }
}

/// The refusal a block inside a group that is not a member takes.
///
/// A paragraph sitting between two members is content reaching a `grid` cell,
/// which is a silent re-layout of what the author wrote — so it is named at its
/// own line rather than softened into pass-through prose.
fn uncaptionable(line: usize) -> Error {
    Error::UnsupportedConstruct {
        construct: "block inside a figure group that is not an image, a table or a code block"
            .to_string(),
        location: Location::at(line),
    }
}

/// The refusal a delimiter the document never closes takes.
///
/// One sentence built in one place, so the callers cannot drift — and the
/// payoff for having built it that way is that a third construct is a third
/// **value** for `what` rather than a third literal. **Only a group reaches it
/// from [`escaped_frame`]**: both front-matter blocks are refused unless they
/// stand at the top level, so the frame each opens in is the document body and
/// there is no frame under one to pop.
fn never_closed(what: &str, line: usize) -> Error {
    Error::UnsupportedConstruct {
        construct: format!("{what} the document never closes"),
        location: Location::at(line),
    }
}

/// The refusal one `:::` construct opened inside another takes.
///
/// **What the author nested is what the sentence has to name**, which is why
/// this is one message over nine pairings rather than one literal: each of the
/// three constructs opened inside each of the three. An `::: abstract` inside a
/// group, a `::: table` inside an abstract and an `::: abstract` inside an
/// abstract are all wrong to describe as a figure group inside a figure group,
/// and the pairing that *is* that reads exactly as it always did. Phase 11 adds
/// the five keywords carries and no mechanism at all.
fn nested(inner: &str, outer: &str, line: usize) -> Error {
    Error::UnsupportedConstruct {
        construct: format!("{inner} inside {outer}"),
        location: Location::at(line),
    }
}

/// Refuse a group whose own buffer frame has just been popped.
///
/// **An opener and its closer sit in the same frame, not merely at the same
/// depth.** `- :::` / image / `- :::` puts the two delimiters in different list
/// items and *both at depth 2*, so a depth-only test would accept the pair and
/// truncate a frame the group never opened. Retiring a group where its frame
/// goes is what keys the record to the frame itself, and a list item and a
/// block quote are the only two frames an opener's paragraph can stand in.
fn escaped_frame(group: &Option<Group>, bufs: &[String]) -> Result<()> {
    match group {
        Some(open) if bufs.len() < open.depth => Err(never_closed("figure group", open.line)),
        _ => Ok(()),
    }
}

/// Take the block just recorded into the group it stands in.
///
/// A group collects a [`Figure`]'s `body` each time a record is made while it
/// is open, so it needs no second notion of what a member is. The call leaves
/// the buffer as it is collected and every member is written back inside one
/// `grid` at the closer — the second write in this file that is not an append,
/// and it spends the record it removes in the same breath.
fn take_member(
    group: &mut Option<Group>,
    figure: &mut Option<Figure>,
    bufs: &mut [String],
) -> Result<()> {
    let Some(open) = group.as_mut() else {
        return Ok(());
    };
    if bufs.len() != open.depth {
        return Ok(());
    }

    // The group's caption is the last block before the closer. A `: ` line with
    // a member after it is exactly the spelling a subcaption will want, so it
    // is refused now rather than shipped as a meaning to take back.
    if let Some(words) = &open.caption {
        return Err(Error::UnsupportedConstruct {
            construct: "figure group caption with a member after it".to_string(),
            location: Location::at(words.line),
        });
    }

    let recorded = figure
        .take()
        .expect("a member is taken where a record was just made");
    open.members.push(recorded.body);
    top(bufs).truncate(open.start);
    Ok(())
}

/// Write the group its closer ends as one figure over a `grid`.
///
/// `columns` is structural and the gutter is not: the emitter writes how many
/// members there are and never how far apart they sit, which is each look's own
/// call, reached with a `show` rule and nothing crossing the seam. **No `kind`
/// is written either** — Typst infers one through the `grid`, so a group of
/// images is a Figure and a group of tables is a Table with nothing configured.
///
/// The truncate takes back the delimiter paragraphs' own newlines along with
/// whatever the members left, so a group emits the `\n#figure(…)\n` a spliced
/// caption emits and the closer's paragraph end supplies the last of them.
fn close_group(bufs: &mut [String], open: Group) -> Result<()> {
    // The one refusal here that would otherwise reach Typst: `grid(columns: 0)`
    // fails the compile with `number must be positive`, naming no line and no
    // construct the author would recognise.
    if open.members.is_empty() {
        return Err(Error::UnsupportedConstruct {
            construct: "figure group with no member".to_string(),
            location: Location::at(open.line),
        });
    }
    // The caption is what makes a figure, over one member or several.
    let Some(words) = open.caption else {
        return Err(Error::UnsupportedConstruct {
            construct: "figure group with no caption".to_string(),
            location: Location::at(open.line),
        });
    };

    let mut call = format!(
        "#figure(grid(columns: {}, {}), caption: [{}])",
        open.members.len(),
        open.members.join(", "),
        words.content
    );
    if let Some(name) = &words.name {
        call.push_str(&format!(" <{name}>"));
    }

    let out = top(bufs);
    out.truncate(open.start);
    out.push_str(&call);
    Ok(())
}

// -- the abstract -----------------------------------------------------------

/// Open an abstract, or refuse where one may not stand.
///
/// **Three refusals, and the order between them is what makes each message the
/// right one.** A second opener is named as a second abstract before the
/// first-block test can catch it on the `#abstract[…]` the first one left in the
/// buffer; and an opener in a frame or a walk of its own is named as that before
/// the first-block test can catch it on a frame that happens to be empty.
///
/// **The first-block test is three conditions and not two.** A list item and a
/// block quote each open a *fresh* buffer frame, so a content-only test reads
/// the first block of one as the first block of the document — which is what
/// `bufs.len() == 1` answers. And `collect_definitions` runs every footnote
/// definition through a fresh `Walk::new()`, where `top(bufs)` is empty *and*
/// `bufs.len() == 1`, so the fix for the frame hole opens the definition hole
/// unless the mode is read too. An abstract inside a footnote is nonsense in
/// every venue, and the alternative — lifting a flag onto `Body` and ORing it
/// back at the reference arm, the way `math` already travels — would make a
/// document's import line depend on whether a footnote was cited.
///
/// The block must stand in the front matter because every look lifts it out of
/// the flow: an abstract written at the end would appear at the top, which is
/// source order and page order disagreeing. In a multi-file document that is
/// judged against the *joined* stream, `mpdf-008` having joined before the walk
/// begins.
///
/// **The message still says "the document's first block", and that is
/// deliberate.** Phase 11 widened the rule so an abstract may follow a keywords
/// block, but every document this refusal still fires on has body content or a
/// second abstract above it — which does mean the abstract is not the first
/// block. Widening a refusal moves no document that compiles, and moving the
/// literal would move rows that pin it.
fn open_abstract(
    line: usize,
    bufs: &[String],
    mode: &Mode,
    front_matter: usize,
    wrote_abstract: bool,
) -> Result<Abstract> {
    if wrote_abstract {
        return Err(Error::UnsupportedConstruct {
            construct: "second abstract in one document".to_string(),
            location: Location::at(line),
        });
    }
    if bufs.len() != 1 || !matches!(mode, Mode::Document(_)) {
        return Err(Error::UnsupportedConstruct {
            construct: "abstract inside a list item, a block quote or a footnote definition"
                .to_string(),
            location: Location::at(line),
        });
    }
    let body = in_front_matter(bufs, front_matter).ok_or_else(|| Error::UnsupportedConstruct {
        construct: "abstract that is not the document's first block".to_string(),
        location: Location::at(line),
    })?;
    Ok(Abstract { line, start: body })
}

/// Whether an opener stands in the document's front matter, and where it stands.
///
/// **One test for both front-matter blocks, which is OQ-20's answer as code.**
/// Phase 10 asked whether the document body held only newlines; this asks
/// whether it holds only newlines *past where the front matter ends*, and each
/// closer advances that offset over what it wrote. With the offset still at zero
/// the two questions are the same one, so Phase 10's own refusal is unmoved and
/// a third front-matter block would read this rather than write a fourth.
fn in_front_matter(bufs: &[String], front_matter: usize) -> Option<usize> {
    let body = bufs.last().expect("the document body is always open");
    body[front_matter..]
        .bytes()
        .all(|byte| byte == b'\n')
        .then_some(body.len())
}

/// Write the abstract its closer ends as one call over the prose it holds.
///
/// **The truncate is [`close_group`]'s, on the same arithmetic.** `start` was
/// taken after the opener's paragraph arm pushed its `'\n'`, so what stands
/// before it ends in one and the closer's own paragraph end supplies the last —
/// which is how this emits the `\n#abstract(…)\n` a spliced caption emits.
///
/// What it wraps is already-translated body, so emphasis, inline code and a
/// hard break inside an abstract cost nothing and are specified nowhere: the
/// walk wrote them before this ran. A literal bracket among them is escaped,
/// `[` and `]` both being in `SPECIAL`, which is the same reason `#footnote[…]`
/// can wrap a walk's output at all.
fn close_abstract(bufs: &mut [String], open: Abstract) -> Result<()> {
    let out = top(bufs);
    let held = out[open.start..].trim_matches('\n').to_string();
    // An empty abstract would set a label over nothing, which is the caption
    // marker with no text one construct along.
    if held.is_empty() {
        return Err(Error::UnsupportedConstruct {
            construct: "abstract with no text".to_string(),
            location: Location::at(open.line),
        });
    }

    out.truncate(open.start);
    out.push_str(&format!("#abstract[\n{held}\n]"));
    Ok(())
}

// -- keywords ---------------------------------------------------------------

/// Open a keywords block, or refuse where one may not stand.
///
/// [`open_abstract`]'s sibling, refusal for refusal and in the same order, and
/// on the same three-condition frame test: a list item and a block quote each
/// open a fresh buffer frame, and `collect_definitions` runs every footnote
/// definition through a fresh `Walk::new()` where a frame test alone passes.
fn open_keywords(
    line: usize,
    bufs: &[String],
    mode: &Mode,
    front_matter: usize,
    wrote_keywords: bool,
) -> Result<Keywords> {
    if wrote_keywords {
        return Err(Error::UnsupportedConstruct {
            construct: "second keywords block in one document".to_string(),
            location: Location::at(line),
        });
    }
    if bufs.len() != 1 || !matches!(mode, Mode::Document(_)) {
        return Err(Error::UnsupportedConstruct {
            construct: "keywords inside a list item, a block quote or a footnote definition"
                .to_string(),
            location: Location::at(line),
        });
    }
    let body = in_front_matter(bufs, front_matter).ok_or_else(|| Error::UnsupportedConstruct {
        construct: "keywords with body content above them".to_string(),
        location: Location::at(line),
    })?;
    Ok(Keywords { line, start: body })
}

/// Refuse a construct written inside a keywords block.
///
/// **The nine names are this guard's own mapping and cannot come from
/// [`describe`]**, which answers `"markdown construct"` for an emphasis and
/// `"supported construct"` for inline code, a formula and a hard break — seven
/// of the nine collapsed into two strings, and its doc comment makes a
/// load-bearing claim that a construct the walk *handles* is absent from it.
///
/// **Every caller sits below the `:::` dispatch in [`step`]**, which is what
/// makes a `::: table` written inside a keywords block take the nesting message
/// rather than this one. The citation is why the two link callers are at the
/// *end* event: `wrote_citation` is what tells a citation from a link, and it
/// reads a frame the start arm has only just built.
fn refuse_in_keywords(keywords: &Option<Keywords>, what: &str, line: usize) -> Result<()> {
    match keywords {
        Some(_) => Err(Error::UnsupportedConstruct {
            construct: format!("{what} inside keywords"),
            location: Location::at(line),
        }),
        None => Ok(()),
    }
}

/// Write the keywords its closer ends as one call over the terms it holds.
///
/// **The truncate is [`close_abstract`]'s, on the same arithmetic**, and what
/// differs is only what the region is for: the abstract wraps it, and this reads
/// it, splits it and discards it. `start` was taken after the opener's paragraph
/// arm pushed its `'\n'`, so the region opens and closes with separator
/// newlines and the trim is what takes them off.
///
/// **The blank-line test runs on the *trimmed* region and that is load-bearing.**
/// Untrimmed, a well-formed block ends in two newlines — the term paragraph's
/// own end and the closer's start — so a raw test would refuse every one. Tested
/// here rather than at an event, because both event-level placements refuse a
/// well-formed block: counting `Start(Tag::Paragraph)` counts the closer's
/// paragraph and counting `End` counts the opener's.
///
/// **No escape runs here at all.** The walk ran `escape_into` at the
/// `Event::Text` arm, and the terms cross as an array of *content* on
/// [`splice_caption`]'s precedent rather than as string literals on
/// `typst_authors_or_none`'s: a hyphen is in [`SPECIAL`], so `cross-references`
/// is already `cross\-references` in the region, which inside quotes is not a
/// string escape at all and escaped again would compound.
fn close_keywords(bufs: &mut [String], open: Keywords) -> Result<()> {
    let refuse = |construct: &str| {
        Err(Error::UnsupportedConstruct {
            construct: construct.to_string(),
            location: Location::at(open.line),
        })
    };

    let out = top(bufs);
    let held = out[open.start..].trim_matches('\n').to_string();
    // A blank line inside the region is a second paragraph, and this block holds
    // one: the terms are a list rather than prose, and a second paragraph of
    // them is a document saying something the call cannot carry.
    if held.contains("\n\n") {
        return refuse("second paragraph inside keywords");
    }
    // An empty block is the one that would otherwise reach Typst. `#keywords(())`
    // compiles — an empty array's `join` is `none` — and prints the look's label
    // with nothing after it, which is Phase 1's bare *"Figure 1:"* one construct
    // along.
    if held.is_empty() {
        return refuse("keywords with no terms");
    }

    let terms: Vec<&str> = held.split(';').map(str::trim).collect();
    // `a;;b`, a leading `;` and a trailing `;` are each a term with no text, and
    // `core` refuses them because a look has no way to tell an empty list from a
    // list it should decline.
    if terms.iter().any(|term| term.is_empty()) {
        return refuse("keywords with an empty term");
    }

    let written: Vec<String> = terms.iter().map(|term| format!("[{term}]")).collect();
    let out = top(bufs);
    out.truncate(open.start);
    out.push_str(&format!("#keywords({})", typst_array(&written)));
    Ok(())
}

// -- names ------------------------------------------------------------------

/// What a name may be, whatever construct declared it.
///
/// The set is closed rather than "whatever Typst accepts", because the error has
/// to be able to name what it accepts, and each clause is a measurement:
///
/// - `fig:one`, `fig-two`, `fig_three`, `fig.four` and `fig5` are all labels.
/// - **A name opening with `:` or `.` is not a label at all.** Typst's markup
///   enters a label only where the character after `<` continues an identifier,
///   so `#figure(…) <:foo>` typesets the literal `<:foo>` on the page and raises
///   nothing — the silent drop the dialect exists to refuse, reached through a
///   name it would otherwise have accepted.
/// - **`fn-N` is a namespace the emitter already owns**, written by the
///   `Event::FootnoteReference` arm. Those names are generated rather than
///   declared, so the duplicate check would never see the collision; Typst
///   would, with a message naming a label and no line.
///
/// These clauses are shared and the *finding* rule is not: a caption's group
/// sits at the end of a line, where an equation's is the whole of a text run.
fn check_name(name: &str, line: usize) -> Result<()> {
    let refuse = |problem: String| {
        Err(Error::Name {
            location: Location::at(line),
            problem,
        })
    };

    if name.is_empty() {
        return refuse("a name is empty".to_string());
    }
    if let Some(bad) = name
        .chars()
        .find(|ch| !(ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | ':' | '.')))
    {
        return refuse(format!(
            "'{name}' holds '{bad}', and a name may hold only letters, digits, '-', '_', ':' and '.'"
        ));
    }
    if name.starts_with(':') || name.starts_with('.') {
        return refuse(format!(
            "'{name}' begins with ':' or '.', which Typst does not read as a name at all"
        ));
    }
    if let Some(digits) = name.strip_prefix("fn-")
        && !digits.is_empty()
        && digits.chars().all(|ch| ch.is_ascii_digit())
    {
        return refuse(format!("'{name}' is reserved for footnotes"));
    }

    Ok(())
}

/// The `{#…}` group a caption's text ends with, and the name inside it.
///
/// Returns the group as it was typed — which is what the buffer's escaped copy
/// must be stripped of — beside the name the label takes. The text says nothing
/// of the markup around it, so whether the caption itself ends there is
/// [`caption_words`]'s question.
///
/// The prefix is the author's convention and the dialect neither requires nor
/// reads it: the kind comes from the body Typst was handed, so `{#pipeline}` on
/// an image is a figure and so is `{#tab:pipeline}`.
fn caption_name(typed: &str, line: usize) -> Result<Option<(&str, &str)>> {
    let Some(open) = typed.rfind('{') else {
        return Ok(None);
    };
    if !typed.ends_with('}') || !typed[open..].starts_with("{#") {
        return Ok(None);
    }

    let group = &typed[open..];
    let name = &group[2..group.len() - 1];
    check_name(name, line)?;

    Ok(Some((group, name)))
}

/// The name a text run is entirely, where that run follows a display equation
/// on its closing `$$`, on the line below it, or in the paragraph below that.
///
/// **The group must be the whole of the run**, which is the same discipline that
/// keeps `: ` a marker in one position rather than a ban: `$$…$$ {#eq:one} and
/// more` and `$$…$$ see {#eq:one}` are both the prose they have always been. The
/// run is trimmed at both ends because the parser hands the group over with the
/// space the author typed before it, so `{#eq:one}`, ` {#eq:one}` and
/// `$$…$${#eq:one}` all name. Which run may name is the record's question and
/// not this one's: [`Equation::live`] answers it.
///
/// A finding rule of its own rather than [`caption_name`]'s: that one takes the
/// *last* group on a line, so reusing it would label the leading-text shape.
fn equation_name(run: &str, line: usize) -> Result<Option<&str>> {
    let Some(name) = bare_group(run) else {
        return Ok(None);
    };
    check_name(name, line)?;

    Ok(Some(name))
}

/// The name inside a run that is nothing but a `{#…}` group, unchecked.
///
/// The shape alone, shared by [`equation_name`] and by the refusal of a
/// paragraph that is only a group with nothing to name. The refusal reads the
/// shape and not the name, which is what keeps precedence a non-question: under
/// a live equation `{#eq one}` and `{#}` take [`check_name`]'s own message, and
/// with nothing live they take the refusal, since the walk never reaches the
/// name.
fn bare_group(run: &str) -> Option<&str> {
    run.trim()
        .strip_prefix("{#")
        .and_then(|rest| rest.strip_suffix('}'))
}

/// Record a declared name, refusing one the document has already declared.
///
/// Backward-looking, so the walk already knows: the error stands where the
/// second declaration does. Typst's own message —
/// ``label `<dup>` occurs multiple times in the document`` — names no line.
fn declare(names: &mut Names, name: &str, line: usize, equation: bool) -> Result<()> {
    if names.declared.iter().any(|seen| seen.name == name) {
        return Err(Error::Name {
            location: Location::at(line),
            problem: format!("'{name}' is declared twice"),
        });
    }
    names.declared.push(Declaration {
        name: name.to_string(),
        line,
        equation,
    });
    Ok(())
}

/// Refuse a reference the document cannot honour, naming the earliest one.
///
/// Two refusals, one pass. A reference to a name nothing declares is the first.
/// The second is a reference to an *equation* in a document that did not write
/// `equations: numbered`: every look answers that key with
/// `set math.equation(numbering: … else { none })`, and Typst then fails the
/// whole compile with `cannot reference equation without numbering`, a message
/// naming neither the line nor the key. **Naming an equation is not refused
/// there, only pointing at one** — a labelled unnumbered equation compiles
/// perfectly well, and refusing the name would break a document that names one
/// before it points at it.
///
/// Both run after the walk rather than during it, because a reference may
/// precede its declaration and the emitter needs no pre-pass to write correctly:
/// Typst is what resolves a label. The check exists only so the error names the
/// author's own line. A declaration pre-pass would keep the ordering and costs
/// more than it is worth — a name is declared only on a caption line that
/// *attaches*, so finding one means re-running the walk that decides attachment.
///
/// **This is the one error in the pipeline that does not keep its document
/// position.** The walk aborts at the first construct error, so a document with
/// a bad reference on line 3 and a raw HTML block on line 5 reports the HTML.
///
/// The earliest line is the error, across both classes together, which
/// `min_by_key` over a `Vec` settles deterministically where "the first" out of
/// a set does not.
fn check_references(names: &Names, equations: Equations) -> Result<()> {
    let refusal = names
        .referenced
        .iter()
        .filter_map(
            |(name, line)| match names.declared.iter().find(|seen| &seen.name == name) {
                None => Some((*line, format!("nothing declares the name '{name}'"))),
                Some(seen) if seen.equation && equations != Equations::Numbered => Some((
                    *line,
                    format!(
                        "'{name}' names an equation, and a document that points at one must set 'equations: numbered'"
                    ),
                )),
                Some(_) => None,
            },
        )
        .min_by_key(|(line, _)| *line);

    match refusal {
        Some((line, problem)) => Err(Error::Name {
            location: Location::at(line),
            problem,
        }),
        None => Ok(()),
    }
}

/// Refuse a citation the document cannot honour, naming the earliest one.
///
/// **A `[@key]` in a document that names no bibliography is refused, not
/// printed.** Mapping only where the frontmatter key is present would leave it
/// reaching the page as `\\[\\@smith2020\\]` — visible, meaningless, and exactly
/// the silent flattening the dialect refuses for every other construct. Typst
/// would raise on its own, with "the document does not contain a bibliography",
/// which carries neither the construct nor the line.
///
/// This runs after the walk for the reason [`Names::cited`] records, and so it
/// shares [`check_references`]' one limit: the walk aborts at the first
/// construct error, so a document with a citation on line 3 and a raw HTML block
/// on line 5 reports the HTML.
fn check_citations(names: &Names, bibliography: Option<&BibliographyRef>) -> Result<()> {
    if bibliography.is_some() {
        return Ok(());
    }

    match names.cited.iter().min_by_key(|(_, line)| *line) {
        Some((key, line)) => Err(Error::Citation {
            location: Location::at(*line),
            problem: format!("'@{key}' is cited and the frontmatter names no bibliography"),
        }),
        None => Ok(()),
    }
}

/// Whether a finished link is a citation the callback claimed.
///
/// Two halves, and both are load-bearing. The type has to be an unresolved
/// shortcut **or** an unresolved collapsed reference — `[@k][]` is the second,
/// and one arm alone would send it to the generic link arm as `#link("@k")[@k]`,
/// a wrong document where today it is literal text. And the destination has to
/// be one [`is_citation`] claims, which is the same predicate the callback read,
/// so the parse and the emitter cannot disagree about what a citation is.
fn wrote_citation(frame: &LinkFrame) -> bool {
    matches!(
        frame.link_type,
        LinkType::ShortcutUnknown | LinkType::CollapsedUnknown
    ) && is_citation(&frame.url)
}

/// The form a citation asks for, and the `#cite` argument that asks Typst for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CiteForm {
    /// `[@k]`: the parenthetical mark, Typst's default and the one form the
    /// dialect had before `mpdf-007` Phase 5.
    Normal,
    /// `[+@k]`: the mark reads in the sentence — natbib's `\citet`.
    Prose,
    /// `[-@k]`: the year alone — Pandoc's suppressed-author form.
    Year,
}

impl CiteForm {
    /// The named argument written after the label, and nothing for the normal
    /// form, so that `[@k]` emits the byte-identical call it always has.
    fn argument(self) -> &'static str {
        match self {
            CiteForm::Normal => "",
            CiteForm::Prose => ", form: \"prose\"",
            CiteForm::Year => ", form: \"year\"",
        }
    }
}

/// The form a citation's payload asks for and the keys it names, or the refusal
/// the payload earns — read in one fixed order, so that no shape is guessed at.
///
/// A `,` anywhere is the locator, first, so `[+@a; @b, p. 33]` is refused as
/// the locator and never as a form over a group. Then a leading `+` is the
/// prose form and a leading `-` the year form — [`is_citation`] has already
/// established that a payload reaching here begins `@`, `+@` or `-@`, so what
/// follows the sigil begins `@`. Then the rest splits on `;`, each piece
/// trimmed, because `[@a ; @b]` reaches the callback with its spaces; each
/// piece must be a key, `@` and at least one character, so `[@a; b]`, `[@a;]`
/// and `[@a;;@b]` are refused as pieces that are not keys rather than written
/// as `label("b")` for Typst to fail on with a message naming no line. Last, a
/// form over more than one key is refused: Typst's merged prose group reads
/// `Claude and Knuth (2025), Postigo (2026)`, which is not a sentence, and "a
/// form names one source" is the rule an author can hold.
///
/// The locator stays refused on purpose. Typst's `supplement` would render it,
/// but nothing has asked for it, and OQ-3 leaves that half open.
///
/// **The key is not checked against a character set**, which is where this parts
/// from `check_name`. A figure name is authored inside this dialect and can be
/// constrained; a citation key is authored in a file the author often did not
/// write and cannot change, so a rule here would refuse real bibliographies
/// rather than protect anyone.
fn cite_key(payload: &str, line: usize) -> Result<(CiteForm, Vec<&str>)> {
    let refuse = |problem: String| Error::Citation {
        location: Location::at(line),
        problem,
    };

    if payload.contains(',') {
        return Err(refuse(format!(
            "'{payload}' carries a locator, which the dialect does not read"
        )));
    }

    let (form, rest) = if let Some(rest) = payload.strip_prefix('+') {
        (CiteForm::Prose, rest)
    } else if let Some(rest) = payload.strip_prefix('-') {
        (CiteForm::Year, rest)
    } else {
        (CiteForm::Normal, payload)
    };

    let mut keys = Vec::new();
    for piece in rest.split(';') {
        let piece = piece.trim();
        let Some(key) = piece.strip_prefix('@').filter(|key| !key.is_empty()) else {
            return Err(refuse(format!(
                "'{payload}' holds '{piece}', which is not a key"
            )));
        };
        keys.push(key);
    }

    if form != CiteForm::Normal && keys.len() > 1 {
        return Err(refuse(format!(
            "'{payload}' puts a form on several sources, and a form names one"
        )));
    }

    Ok((form, keys))
}

/// Lay a block out under a prefix: the first line takes `prefix`, and every
/// later line takes the same width in spaces.
///
/// This is what makes a list item's continuation and a quote's content indented
/// past their opener, which is how Typst reads them as belonging to it. An empty
/// line stays empty, so no line ever carries trailing whitespace, and empty
/// content leaves the prefix alone rather than a trailing space after a marker.
fn prefixed(prefix: &str, content: &str) -> String {
    if content.is_empty() {
        return prefix.trim_end().to_string();
    }

    let padding = " ".repeat(prefix.len());
    let mut out = String::new();
    for (index, line) in content.lines().enumerate() {
        if index > 0 {
            out.push('\n');
        }
        if !line.is_empty() {
            out.push_str(if index == 0 { prefix } else { &padding });
            out.push_str(line);
        }
    }
    out
}

/// Render one code block as a Typst `raw` call, without the leading `#`.
///
/// An indented block has no info string and gets no `lang` argument. The
/// content travels as a string literal rather than as markup, the way inline
/// code already does, so nothing inside a fence is escaped and nothing needs
/// to be.
fn raw_call(lang: Option<&str>, content: &str) -> String {
    let mut out = String::from("raw(block: true, ");
    if let Some(lang) = lang {
        out.push_str("lang: ");
        out.push_str(&typst_string(lang));
        out.push_str(", ");
    }
    out.push_str(&typst_string(content));
    out.push(')');
    out
}

/// Render one diagram as a call to the look's `diagram`, without the leading
/// `#`.
///
/// The SVG crosses **inline**, as a string literal read as bytes, so a diagram
/// adds nothing to what a caller must supply and nothing to the world. The
/// width is the `viewBox`'s own text and the label size merman's, and the look
/// sizes the image from the two: its labels at the look's caption size, never
/// enlarged, floating across the page when a column is too narrow.
fn diagram_call(drawn: &Diagram) -> String {
    format!(
        "diagram(bytes({}), {}, {}, alt: {})",
        typst_string(&drawn.svg),
        drawn.width,
        diagram::LABEL_PX,
        typst_string(drawn.alt),
    )
}

/// Render one table as a Typst `table` call, without the leading `#`, one
/// markdown row to one line.
///
/// The column count is the alignment vector's length, and an integer `columns`
/// gives that many auto-sized columns. The header row travels as
/// `table.header`, which is what repeats it across page breaks and carries the
/// accessibility tagging; `template.typ` owns how it looks. A row a cell short
/// arrives padded, so its last cell is the empty content block `[]`.
fn table_call(frame: &TableFrame) -> String {
    let mut out = format!("table(\n  columns: {},\n", frame.align.len());

    // A delimiter row that sets no alignment at all leaves the argument out,
    // rather than naming `auto` for every column and saying nothing with it.
    if frame
        .align
        .iter()
        .any(|align| !matches!(align, Alignment::None))
    {
        let names: Vec<&str> = frame.align.iter().map(align_name).collect();
        out.push_str("  align: (");
        out.push_str(&names.join(", "));
        // One column needs the trailing comma, or Typst reads a parenthesised
        // word where an array is meant.
        if names.len() == 1 {
            out.push(',');
        }
        out.push_str("),\n");
    }

    out.push_str("  table.header(");
    out.push_str(&row_cells(&frame.header));
    out.push_str("),\n");

    for row in &frame.rows {
        out.push_str("  ");
        out.push_str(&row_cells(row));
        out.push_str(",\n");
    }

    out.push(')');
    out
}

/// One row's cells, each a content block.
fn row_cells(row: &[String]) -> String {
    row.iter()
        .map(|cell| format!("[{cell}]"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The Typst alignment for one column, `auto` where the delimiter row set none.
fn align_name(align: &Alignment) -> &'static str {
    match align {
        Alignment::None => "auto",
        Alignment::Left => "left",
        Alignment::Center => "center",
        Alignment::Right => "right",
    }
}

/// The two lines the emitter puts above every document, the third a document with
/// math gets, and the last one a document that asked for a contents page gets.
///
/// The math import is conditional because it is the only thing keeping the
/// prelude out of every shipped golden file: a document that names no formula
/// compiles to exactly the same two lines it always did. It sits between the
/// look's import and the show rule, where a reader of `--emit-typst` finds both
/// imports together.
///
/// The import names the look the frontmatter selected, and every bundled look
/// reaches the compiler as bytes in the world's virtual filesystem, so this
/// import resolves there and nowhere else. A fixed name would make two
/// documents in two looks emit identical source, and the `--emit-typst` output
/// exists to show what a document compiles to.
///
/// Every argument is named on every call, including the ones the frontmatter
/// left out, so that same output shows the layout the document actually gets.
/// A bundled look therefore accepts all ten, and one missing an argument
/// would fail the compile with an error naming neither the document nor the
/// key.
///
/// `author` and `affiliation` cross as Typst *arrays*, and `author`'s elements
/// as dictionaries, because what crosses this seam is structure and never
/// typography: the look decides that a marker is a superscript, that the names
/// run on one line, and how far the affiliations sit beneath them. Joining the
/// names back into one string here would hand a look a rendered decision it is
/// supposed to make. An absent `author` crosses as `none` and never as `()`,
/// because every look guards the whole title block on the keys being `none` and
/// an empty array is not.
///
/// `equations`, `figures`, `headings`, `citations` and `paragraphs` cross as Typst strings
/// rather than through `typst_string_or_none`: the schema resolves each to a
/// name on every document, so the `none` arm would be dead, and a bare `plain`
/// reaching the call unquoted fails the compile with `unknown variable: plain`
/// — at compile time rather than at the schema, naming an identifier the author
/// never typed. `headings` crosses as the name it was written as, `"2"` and not
/// `2`, for the same reason and one more: it is the look that converts it, so
/// no numbering format and no depth arithmetic reaches this file. The name is
/// all that crosses; what a number looks like, whether it carries the section
/// it stands in, and how deep the numbers go, is the look's own. `citations`
/// crosses on the same rule as the scheme's name and never as a style's: the
/// look maps `author-date` to one of Typst's bundled styles, so no style name
/// reaches this file either. `paragraphs` crosses the same way, and how far a
/// first line is set in is the look's.
///
/// `contents` is the author's question too and crosses as a call of its own,
/// `#contents(depth: 2)`, directly under the `#show`, and only where it was asked. An
/// argument stands on every call, and two of the looks have no such page to give: naming
/// it there would ask them about something they do not have. So it joins the import as
/// `diagram` does, last, and a document without it reads as it did before the key.
fn header(
    front: &Frontmatter,
    math: bool,
    has_abstract: bool,
    has_keywords: bool,
    has_diagram: bool,
    has_checklist: bool,
) -> String {
    let prelude = match math {
        true => format!("#import \"{PRELUDE_NAME}\": {PRELUDE_NAMES}\n"),
        false => String::new(),
    };
    // **Independent flags and not one.** A document may open either block, both
    // or neither, and may draw a diagram or a task list or not, so the list is built rather
    // than matched: the import names each construct separately, and widening it
    // for a document that has none would move every shipped golden file.
    let mut names = vec!["template", "divider"];
    if has_abstract {
        names.push("abstract");
    }
    if has_keywords {
        names.push("keywords");
    }
    if has_diagram {
        names.push("diagram");
    }
    if has_checklist {
        names.push("checklist");
    }
    let contents = match front.contents {
        Contents::None => String::new(),
        depth => {
            names.push("contents");
            format!("#contents(depth: {})\n", depth.name())
        }
    };
    let exports = names.join(", ");
    format!(
        "#import \"{}\": {exports}\n\
         {prelude}\
         #show: template.with(title: {}, author: {}, affiliation: {}, columns: {}, date: {}, equations: {}, figures: {}, headings: {}, citations: {}, paragraphs: {})\n\
         {contents}",
        front.template.file(),
        typst_string_or_none(front.title.as_deref()),
        typst_authors_or_none(front.author.as_ref()),
        typst_affiliations_or_none(front.affiliation.as_ref()),
        front.columns,
        typst_string_or_none(front.date.as_deref()),
        typst_string(front.equations.name()),
        typst_string(front.figures.name()),
        typst_string(front.headings.name()),
        typst_string(front.citations.name()),
        typst_string(front.paragraphs.name()),
    )
}

/// Render a frontmatter value as a Typst string literal, or `none` where the
/// document left the key out.
fn typst_string_or_none(value: Option<&str>) -> String {
    match value {
        Some(value) => typst_string(value),
        None => String::from("none"),
    }
}

/// Render the authors as a Typst array of dictionaries, or `none`.
///
/// Each element is `(name: "…", markers: (…))`, so the look reads the relation
/// off a field rather than off a position. A dictionary rather than a pair also
/// keeps `--emit-typst` legible: the second half of an author is a list of
/// numbers, and nothing but its name says what they index.
fn typst_authors_or_none(authors: Option<&Listed<Author>>) -> String {
    match authors {
        None => String::from("none"),
        Some(authors) => {
            let written: Vec<String> = authors
                .list
                .iter()
                .map(|author| {
                    let markers: Vec<String> =
                        author.markers.iter().map(usize::to_string).collect();
                    format!(
                        "(name: {}, markers: {})",
                        typst_string(&author.name),
                        typst_array(&markers)
                    )
                })
                .collect();
            typst_array(&written)
        }
    }
}

/// Render the affiliations as a Typst array of strings, or `none`.
///
/// Not through `typst_string_or_none`: that renders one literal from an
/// `Option<&str>`, and a list-valued key needs the array-or-`none` beside it.
fn typst_affiliations_or_none(affiliations: Option<&Listed<String>>) -> String {
    match affiliations {
        None => String::from("none"),
        Some(affiliations) => {
            let written: Vec<String> = affiliations
                .list
                .iter()
                .map(|name| typst_string(name))
                .collect();
            typst_array(&written)
        }
    }
}

/// Render already-written Typst expressions as an array literal.
///
/// A one-element array needs its trailing comma. `("Iva Po")` is a
/// parenthesized string and not an array at all, so a one-author document would
/// hand the look a value it could neither map nor index.
fn typst_array(written: &[String]) -> String {
    match written {
        [only] => format!("({only},)"),
        _ => format!("({})", written.join(", ")),
    }
}

/// Render a string as a Typst string literal.
///
/// This is a different escape from `escape_into`. That one escapes what markup
/// mode interprets; a string literal interprets only `\` and `"`, and escaping
/// the markup set inside one would put the backslashes into the PDF. Two kinds
/// of thing travel this way: the frontmatter's own strings — the title, the
/// author, the date and the `equations`, `figures`, `headings`, `citations` and
/// `paragraphs` names — the
/// content of every `#raw` call the walk writes, for inline code and for code
/// blocks alike, and the two a citation needs, the key inside `label(…)` and
/// the bibliography's own path.
///
/// A newline is the one addition a code block needs. A literal cannot hold one,
/// and inline code never carries one, because CommonMark folds a code span's
/// line endings to spaces.
fn typst_string(value: &str) -> String {
    let mut out = String::from("\"");
    for ch in value.chars() {
        match ch {
            '\\' | '"' => {
                out.push('\\');
                out.push(ch);
            }
            '\n' => out.push_str("\\n"),
            _ => out.push(ch),
        }
    }
    out.push('"');
    out
}

/// Append `text` to `out`, escaping everything Typst would otherwise interpret.
///
/// One rule depends on position: a `.` that follows only digits since the last
/// newline opens a Typst enumeration, so it is escaped there and left alone
/// everywhere else. That case is reachable, because CommonMark does not let an
/// ordered list whose start number is not `1` interrupt a paragraph. A number
/// that begins a heading has `= ` before it and is not such a line. Where the
/// heading becomes a content block it is one, and the heading's end writes the `\`.
///
/// The other rule that depends on position is [`escape_after`]'s, which wraps
/// this one: what Typst reads straight after a call.
fn escape_into(out: &mut String, text: &str) {
    for ch in text.chars() {
        if SPECIAL.contains(&ch) {
            out.push('\\');
            out.push(ch);
        } else if ch == '.' && line_is_all_digits(out) {
            out.push_str("\\.");
        } else {
            out.push(ch);
        }
    }
}

/// Append `text` as [`escape_into`] does, after what `before` says stands there,
/// and say what it leaves in turn.
///
/// Straight after a call a `;` and a `(` get a `\`, and so does a `.` where the
/// next character can begin a Typst name, by Typst's own test. `_` can begin one
/// too and is left out: it reaches the source as `\_`, which ends the call.
///
/// **The next character may be in the next event**, as in `**two**.&eacute;t`.
/// The stop is written as it is then, and the `\` goes in before it when the
/// letter arrives. The stop is the buffer's last byte at that point.
fn escape_after(out: &mut String, text: &str, before: Tail) -> Tail {
    let begins_name = |ch: Option<char>| ch.is_some_and(|ch| ch != '_' && is_id_start(ch));
    let mut chars = text.chars();
    let (first, second) = (chars.next(), chars.next());
    match (before, first) {
        // The parser sends no empty piece. One would change nothing.
        (_, None) => return before,
        (Tail::Call, Some(';' | '(')) => out.push('\\'),
        (Tail::Call, Some('.')) if begins_name(second) => out.push('\\'),
        (Tail::Stop, first) if begins_name(first) => out.insert(out.len() - 1, '\\'),
        _ => {}
    }
    escape_into(out, text);

    if before == Tail::Call && text == "." {
        Tail::Stop
    } else {
        Tail::Plain
    }
}

/// True when the current output line holds at least one digit and nothing else.
///
/// The buffer this reads is never indented while it is being written, so a list
/// item's own continuation line is tested the same way a top-level one is.
fn line_is_all_digits(out: &str) -> bool {
    let line = match out.rfind('\n') {
        Some(i) => &out[i + 1..],
        None => out,
    };
    !line.is_empty() && line.chars().all(|c| c.is_ascii_digit())
}

/// How many lines a buffer holds — the line its next character would land on.
fn lines_in(text: &str) -> usize {
    text.bytes().filter(|&byte| byte == b'\n').count() + 1
}

/// Where every line break in one string falls, so a byte offset finds its line
/// by binary search.
///
/// **A table built once per string, rather than a count.** Counting the line
/// breaks before an offset is linear in the offset, and the walk asks once per
/// event, which made the emitter quadratic in document bytes. A running counter
/// would not do instead: the walk does not meet offsets in order — an `End`
/// event's range starts where its `Start` did — `meta_offset` reaches back to
/// where a frontmatter block began, and `collect_definitions` and `emit` each
/// cover the whole string.
pub(crate) struct Lines(Vec<usize>);

impl Lines {
    /// The byte offset of every `'\n'` in `text`, ascending by construction.
    pub(crate) fn of(text: &str) -> Self {
        Self(
            text.bytes()
                .enumerate()
                .filter(|&(_, byte)| byte == b'\n')
                .map(|(at, _)| at)
                .collect(),
        )
    }

    /// The 1-based line a byte offset falls on: one more than the number of
    /// line breaks before it. An offset past the end lands on the last line.
    pub(crate) fn line_of(&self, offset: usize) -> usize {
        self.0.partition_point(|&at| at < offset) + 1
    }
}

/// A name for an out-of-dialect construct, for the error message.
///
/// Only what the walk can still reject is named here. A construct the walk
/// handles is not listed, so this function keeps telling the truth about what
/// the dialect leaves out.
///
/// Every arm below is reachable, which is what makes that claim checkable. A
/// name needs a parser option before the parser produces the event it names, so
/// an arm whose option `options` leaves off is an arm that refuses nothing while
/// the construct it names prints on the page.
fn describe(event: &Event) -> &'static str {
    match event {
        Event::Start(tag) => match tag {
            Tag::HtmlBlock => "raw HTML block",
            _ => "markdown construct",
        },
        Event::End(tag) => match tag {
            TagEnd::HtmlBlock => "raw HTML block",
            _ => "markdown construct",
        },
        Event::Html(_) | Event::InlineHtml(_) => "raw HTML",
        // The walk handles these, so they never reach this function. The match
        // must still cover them. A footnote reference belongs here too: the walk
        // handles every one, and the alt capture never meets one, because a
        // `[^1]` claims its own `]` and the image around it never forms —
        // `tests::no_footnote_reference_arrives_inside_an_image` pins that.
        Event::FootnoteReference(_)
        | Event::Text(_)
        | Event::SoftBreak
        | Event::Code(_)
        | Event::HardBreak
        | Event::Rule
        | Event::InlineMath(_)
        | Event::DisplayMath(_)
        | Event::TaskListMarker(_) => "supported construct",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A footnote reference never arrives inside an image, so the alt capture
    /// never hands one to `describe`.
    ///
    /// The twenty-five spellings `mpdf-001` Phase 16 lists, verbatim. Each must
    /// yield a reference somewhere, so no row passes by testing nothing, and
    /// none may yield one while an image is open. A later pulldown-cmark that
    /// nests one fails here, before the alt capture would refuse it with the
    /// nonsense name `supported construct`.
    #[test]
    fn no_footnote_reference_arrives_inside_an_image() {
        for spelling in [
            "![a [^1] b](x.png)",
            "![see[^1]](x.png)",
            "![a[^1]](x.png)",
            "![a [^1]b](x.png)",
            "![[^1]](x.png)",
            "![a[^1] ](x.png)",
            "![ [^1] ](x.png)",
            "![a[^1]][r]\n\n[r]: x.png",
            "![a [^1]][r]\n\n[r]: x.png",
            "![a[^1]]\n\n[a[^1]]: x.png",
            "![a [^1]][]\n\n[a [^1]]: x.png",
            "![a [^1]]: x.png",
            "![a *[^1]*](x.png)",
            "![a `x` [^1]](x.png)",
            "![a [^1][] b](x.png)",
            "![a [b [^1] c](y) d](x.png)",
            "![a ![b[^1]](y.png) c](x.png)",
            "![a\n[^1]](x.png)",
            "![a [^1]](<x.png>)",
            "![a [^1]] (x.png)",
            "![a [^1]](x.png \"t\")",
            "![a [^1]](x.png)[^1]",
            "- ![a [^1]](x.png)",
            "> ![a[^1]](x.png)",
            "| h |\n|---|\n| ![a[^1]](x.png) |",
        ] {
            let md = format!("{spelling}\n\n[^1]: n\n");
            let mut depth = 0;
            let mut references = 0;
            for event in parser(&md) {
                match event {
                    Event::Start(Tag::Image { .. }) => depth += 1,
                    Event::End(TagEnd::Image) => depth -= 1,
                    Event::FootnoteReference(_) => {
                        assert_eq!(
                            depth, 0,
                            "a reference arrived inside an image: {spelling:?}"
                        );
                        references += 1;
                    }
                    _ => {}
                }
            }
            assert!(references > 0, "no reference arrived at all: {spelling:?}");
        }
    }

    /// The name is FNV-1a 64, pinned by the published vectors.
    ///
    /// The two short inputs are the algorithm's own known answers, so a wrong
    /// basis, a wrong prime or a multiply before the xor fails here rather than
    /// in a golden file someone regenerates. The third is the literal the
    /// library-level gate asserts in the generated source, computed by the same
    /// algorithm outside this crate.
    #[test]
    fn a_remote_name_is_the_fnv1a_hash_of_the_url() {
        assert_eq!(remote_name(""), "remote/cbf29ce484222325");
        assert_eq!(remote_name("a"), "remote/af63dc4c8601ec8c");
        assert_eq!(
            remote_name("https://example.com/figures/plot.png"),
            "remote/e195045359e9f05c"
        );
    }

    /// Two schemes, in any case, and the scheme alone decides.
    #[test]
    fn a_url_is_an_http_or_https_scheme_and_nothing_else() {
        for url in [
            "https://example.com/x.png",
            "http://example.com/x.png",
            "HTTPS://example.com/x.png",
            "Http://example.com/x.png",
            "https:/example.com/x.png",
        ] {
            assert!(is_url(url), "{url} is a URL");
        }

        for dest in [
            "data:image/png;base64,iVBOR",
            "file:///x.png",
            "ftp://example.com/x.png",
            "C:/figure.png",
            "httpx://example.com/x.png",
            "figures/https://x.png",
            "x.png",
            "",
        ] {
            assert!(!is_url(dest), "{dest} is not a URL");
        }
    }
}
