//! What stands on the page, read off the compiled frames rather than judged by
//! eye. For the looks for a document in chapters: which page each part begins on,
//! what stands at its head and its foot, and where each line sits. For every
//! look: that text straight after a call reads as the author wrote it.
//!
//! **Here and not in `tests/`** because the public API returns only bytes. The
//! exit gates of `mpdf-001` Phases 19 to 25 are written against this file, and each
//! test names the case it is: Phase 19's, where it names no phase.

use super::*;
use typst::layout::{Abs, Frame, FrameItem, Point};
use typst::text::FontStyle;
use typst::visualize::{Color, Geometry, Luma, Paint, ProcessColor};

/// One run of text, or one line of it: its baseline from the top of the page, its
/// left edge, its type size, all in pt, and its words.
#[derive(Debug, Clone)]
struct Line {
    y: f64,
    x: f64,
    size: f64,
    text: String,
}

/// The top margin of every look on `chapters.typ`, 3.5cm. What stands above it is
/// the line at the top of the page and nothing else.
const TOP: f64 = 3.5 / 2.54 * 72.0;

fn collect_runs(frame: &Frame, at: Point, out: &mut Vec<Line>) {
    for (offset, item) in frame.items() {
        let here = at + *offset;
        match item {
            FrameItem::Group(group) => collect_runs(&group.frame, here, out),
            FrameItem::Text(text) => out.push(Line {
                y: here.y.to_pt(),
                x: here.x.to_pt(),
                size: text.size.to_pt(),
                text: text.text.to_string(),
            }),
            _ => {}
        }
    }
}

/// Compiles a document and reads each of its pages.
fn each_page<T>(md: &str, assets: &[Asset], read: impl Fn(&Frame) -> T) -> Vec<T> {
    let (joined, sources) = sections::assemble(md, assets).unwrap();
    let emitted = emit::emit(&joined, &sources).unwrap();
    let assets = collect(&emitted, assets).unwrap();
    compiled(emitted.source, assets, read)
}

/// Compiles Typst source and reads each of its pages.
fn compiled<T>(
    source: String,
    assets: HashMap<FileId, Bytes>,
    read: impl Fn(&Frame) -> T,
) -> Vec<T> {
    let world = TypstWorld::new(source, assets).unwrap();
    let Warned { output, .. } = typst::compile(&world);
    let document = output.unwrap_or_else(|diags| panic!("{}", join(&diags)));
    typst_pdf::pdf(&document, &PdfOptions::default()).unwrap();
    document
        .pages()
        .iter()
        .map(|page| read(&page.frame))
        .collect()
}

/// Every page as its runs of text, top to bottom and left to right.
fn runs(md: &str, assets: &[Asset]) -> Vec<Vec<Line>> {
    each_page(md, assets, frame_runs)
}

/// One page as its runs of text.
fn frame_runs(frame: &Frame) -> Vec<Line> {
    let mut found = Vec::new();
    collect_runs(frame, Point::new(Abs::zero(), Abs::zero()), &mut found);
    found.sort_by(|a, b| a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x)));
    found
}

/// Every page as its lines: the runs on one baseline, joined. A line has the size
/// of its first run.
fn pages(md: &str, assets: &[Asset]) -> Vec<Vec<Line>> {
    runs(md, assets).into_iter().map(lines_of).collect()
}

/// The lines these runs make.
fn lines_of(page: Vec<Line>) -> Vec<Line> {
    let mut lines: Vec<Line> = Vec::new();
    for run in page {
        match lines.last_mut() {
            Some(line) if (line.y - run.y).abs() < 0.5 => line.text.push_str(&run.text),
            _ => lines.push(run),
        }
    }
    lines
}

/// What stands in the top margin.
fn head(page: &[Line]) -> Vec<&str> {
    page.iter()
        .filter(|line| line.y < TOP)
        .map(|line| line.text.trim_end())
        .collect()
}

/// The line at the top of a chapter's page. `thesis` sets the chapter's number at its
/// left, and the runs on one baseline are joined with no space.
fn chapter_head(look: &str, label: &str, title: &str) -> String {
    if look.contains("thesis") {
        format!("{label}{title}")
    } else {
        title.to_string()
    }
}

/// The first line under the top margin.
fn first(page: &[Line]) -> &str {
    page.iter()
        .find(|line| line.y >= TOP)
        .map_or("", |line| line.text.trim_end())
}

/// Every look for a document in chapters, at one column and at two.
const CHAPTER_LOOKS: [&str; 6] = [
    "template: book\n",
    "template: book\ncolumns: 2\n",
    "template: novel\n",
    "template: novel\ncolumns: 2\n",
    "template: thesis\n",
    "template: thesis\ncolumns: 2\n",
];

const TITLED: &str = "title: T\nauthor: A\naffiliation: B\ndate: D\n";

fn long(paragraphs: usize) -> String {
    let one = "The water rises in the glass and the observer writes the figure down. ".repeat(8);
    vec![one.trim_end(); paragraphs].join("\n\n")
}

/// A `.bib` file of this many invented books, under the keys `k0`, `k1`, …
fn library(entries: usize) -> Asset {
    let bib: String = (0..entries)
        .map(|n| {
            format!(
                "@book{{k{n},\n author={{Holt, P}},\n title={{A Rather Long Invented Title for \
                 the Sake of Filling Lines}},\n year={{2000}},\n publisher={{Sample}},\n}}\n"
            )
        })
        .collect();
    Asset {
        path: "r.bib".into(),
        bytes: bib.into_bytes(),
    }
}

/// Gate (1). The page a chapter's anchor names is the one after its break.
#[test]
fn a_chapters_anchor_names_the_page_it_opens() {
    let body = "# One\n\ntext\n\n## Sub\n\ntext\n\n# Two\n\ntext\n\n# Three\n\ntext\n";
    for look in CHAPTER_LOOKS {
        for headings in ["plain", "2"] {
            for (title, want) in [(TITLED, [2, 2, 3, 4]), ("", [1, 1, 2, 3])] {
                let md = format!("---\n{title}{look}headings: {headings}\n---\n\n{body}");
                let found: Vec<usize> = md_to_pdf_with_anchors(&md, &[])
                    .unwrap()
                    .anchors
                    .iter()
                    .map(|anchor| anchor.page)
                    .collect();
                assert_eq!(found, want, "{look:?}, headings {headings}, {title:?}");
            }
        }
    }
}

/// Gate (2). The foot carries the reader's own page number, the title page none; the
/// head carries the chapter's title on every page but the one it opens.
///
/// Every part runs past two pages, so each has a page that opens it and pages that
/// do not. The first title ends with a citation and then a footnote, and the line
/// at the top is compared whole, so either one kept there fails.
#[test]
fn the_head_and_the_foot_of_every_page() {
    let assets = [library(120)];
    let cited: String = (0..120).map(|n| format!("[@k{n}] ")).collect();
    let text = long(20);
    for look in CHAPTER_LOOKS {
        let document = |headings: &str| {
            format!(
                "---\n{TITLED}{look}headings: {headings}\nbibliography: r.bib\n---\n\n{text}\n\n\
                 # One [@k0][^n]\n\n{text}\n\n# Two\n\n{cited}\n\n{text}\n\n[^n]: A note.\n"
            )
        };
        let pages = pages(&document("1"), &assets);

        for (index, page) in pages.iter().enumerate().skip(1) {
            let n = index + 1;
            let foot = &page.last().unwrap().text;
            assert_eq!(*foot, n.to_string(), "{look:?}: the foot of page {n}");
        }
        assert!(
            pages[0].iter().all(|line| line.text.trim() != "1"),
            "{look:?}: the title page carries a number: {:?}",
            pages[0]
        );

        let opens = |words: &str| {
            pages
                .iter()
                .position(|page| first(page) == words)
                .unwrap_or_else(|| panic!("{look:?}: no page opens with {words:?}"))
        };
        let (one, two, list) = (opens("Chapter 1"), opens("Chapter 2"), opens("References"));
        for (part, from, to) in [
            ("the text before the first chapter", 1, one),
            ("chapter 1", one, two),
            ("chapter 2", two, list),
            ("the reference list", list, pages.len()),
        ] {
            assert!(to > from + 2, "{look:?}: {part} is not over two pages long");
        }

        for (index, page) in pages.iter().enumerate() {
            let want = if index <= one || index == two || index == list {
                vec![]
            } else if index < two {
                vec![chapter_head(look, "Chapter 1", "One")]
            } else if index < list {
                vec![chapter_head(look, "Chapter 2", "Two")]
            } else {
                vec!["References".to_string()]
            };
            assert_eq!(head(page), want, "{look:?}: the head of page {}", index + 1);
        }

        for line in self::pages(&document("plain"), &assets).iter().flatten() {
            assert!(
                !line.text.starts_with("Chapter"),
                "{look:?}: a chapter is labelled under plain: {line:?}"
            );
        }
    }
}

/// A title that is nothing but a note or a citation leaves the line at the top
/// empty, and the document still compiles, as it does under the other looks.
///
/// Its words are empty and its line is not: `book` and `thesis` draw their thin line over
/// such a chapter's later pages. Phase 22's gate (3) asks that too, because the text after
/// a contents page is what must have none.
#[test]
fn a_title_that_is_only_a_note_or_a_citation_compiles() {
    let text = long(12);
    for look in CHAPTER_LOOKS {
        for title in ["[^n]", "*[^n]*", "**[@k0]**", "[@k0]"] {
            let note = if title.contains("[^n]") {
                "[^n]: A note.\n"
            } else {
                ""
            };
            let md = format!(
                "---\n{look}bibliography: r.bib\n---\n\n# {title}\n\n{text}\n\n\
                 Cited [@k0].\n\n{note}"
            );
            let pages = pages(&md, &[library(1)]);
            assert!(pages.len() > 2, "{look:?}, {title}: the text is too short");
            assert!(head(&pages[1]).join("").is_empty(), "{look:?}, {title}");
            let ruled = marks(&md, &[library(1)])[1]
                .iter()
                .any(|mark| mark.kind == Kind::Rule && mark.y < TOP);
            assert_eq!(
                ruled,
                !look.contains("novel"),
                "{look:?}, {title}: the thin line at the top"
            );
        }
    }
}

/// Gate (3). The abstract and the keywords share the page after the title page, in
/// the author's order, and whatever follows begins a page of its own.
///
/// That page is the same at one column and at two in each look, which is what shows
/// that it is set in one. `novel` and `thesis` draw it alike, and `book` does not.
#[test]
fn the_front_matter_takes_one_page() {
    let abs = format!("::: abstract\n\nThe summary. {}\n\n:::\n\n", long(1));
    let key = "::: keywords\n\nrain; gauges\n\n:::\n\n";
    for (front, order) in [
        (format!("{abs}{key}"), &["The summary.", "rain, gauges"][..]),
        (format!("{key}{abs}"), &["rain, gauges", "The summary."][..]),
        (abs.clone(), &["The summary."][..]),
        (key.to_string(), &["rain, gauges"][..]),
        (String::new(), &[][..]),
    ] {
        let taken = usize::from(!order.is_empty());
        for (title, at) in [(TITLED, 1), ("", 0)] {
            let set = CHAPTER_LOOKS.map(|look| {
                let what = format!("{look:?} {title:?} {order:?}");
                let md = format!("---\n{title}{look}---\n\n{front}Before.\n\n# One\n\ntext\n");
                let pages = pages(&md, &[]);
                assert_eq!(pages.len(), at + taken + 2, "{what}");
                assert_eq!(first(&pages[at + taken]), "Before.", "{what}");
                let heights: Vec<f64> = order
                    .iter()
                    .map(|words| {
                        pages[at]
                            .iter()
                            .find(|line| line.text.contains(words))
                            .unwrap_or_else(|| panic!("{what}: {words:?} is not on its page"))
                            .y
                    })
                    .collect();
                assert!(heights.is_sorted_by(|a, b| a < b), "{what}: the order");
                pages[at]
                    .iter()
                    .map(|line| format!("{:.2} {:.2} {}", line.y, line.x, line.text))
                    .collect::<Vec<_>>()
            });
            if taken == 1 {
                let [
                    book,
                    book_in_two,
                    novel,
                    novel_in_two,
                    thesis,
                    thesis_in_two,
                ] = &set;
                for (look, one, two) in [
                    ("book", book, book_in_two),
                    ("novel", novel, novel_in_two),
                    ("thesis", thesis, thesis_in_two),
                ] {
                    assert_eq!(one, two, "{look}, {title:?} {order:?}: one column and two");
                }
                assert_eq!(novel, thesis, "{title:?} {order:?}: novel and thesis");
                assert_ne!(novel, book, "{title:?} {order:?}: novel and book");
            }
        }
    }
}

/// Gate (3), its second half: an abstract longer than a page runs on and loses
/// nothing, and the chapter opens on the page after it.
#[test]
fn a_long_abstract_runs_on() {
    for look in CHAPTER_LOOKS {
        let md = format!(
            "---\n{look}headings: 1\n---\n\n::: abstract\n\n{}\n\nThe last words.\n\n:::\n\n# One\n",
            long(18)
        );
        let pages = pages(&md, &[]);
        let last = pages
            .iter()
            .position(|page| {
                let foot = page.last().unwrap().y;
                page.iter()
                    .any(|line| line.text.contains("The last words.") && line.y < foot)
            })
            .unwrap_or_else(|| panic!("{look:?}: the abstract's end is lost"));
        assert!(last >= 1, "{look:?}: the abstract fits one page");
        assert_eq!(pages.len(), last + 2, "{look:?}: the pages after it");
        assert_eq!(first(&pages[last + 1]), "Chapter 1", "{look:?}");
    }
}

/// Gate (3), its last half: both blocks are still there in a master with a section
/// and a bibliography.
///
/// `chaptered` finds the two only among the document's own children, so an emitter
/// that wrapped the text for some documents would lose them with no error.
#[test]
fn the_front_matter_survives_a_section_and_a_bibliography() {
    for look in CHAPTER_LOOKS {
        let md = format!(
            "---\n{TITLED}{look}bibliography: r.bib\n---\n\n::: abstract\n\nThe summary.\n\n:::\n\n\
             ::: keywords\n\nrain; gauges\n\n:::\n\n[](a.md)\n"
        );
        let section = Asset {
            path: "a.md".into(),
            bytes: b"# One\n\nSeen before [@k0].\n".to_vec(),
        };
        let pages = pages(&md, &[section, library(1)]);
        assert_eq!(pages.len(), 4, "{look:?}");
        for words in ["The summary.", "rain, gauges"] {
            assert!(
                pages[1].iter().any(|line| line.text.contains(words)),
                "{look:?}: {words:?} is lost: {:?}",
                pages[1]
            );
        }
    }
}

/// Gate (4). Each chapter restarts the figures, the tables and the listings, and a
/// `##` restarts none of them.
#[test]
fn a_chapter_restarts_all_three_counters() {
    let three = "| a |\n| - |\n| b |\n\n: Tab.\n\n```\ncode\n```\n\n: Lst.\n\n\
                 ```mermaid\nflowchart TB\n  A --> B\n```\n\n: Fig.\n\n";
    for look in CHAPTER_LOOKS {
        for headings in ["plain", "1"] {
            let md = format!(
                "---\n{look}figures: sectioned\nheadings: {headings}\n---\n\n\
                 # One\n\n{three}## Sub\n\n{three}# Two\n\n{three}"
            );
            let text: String = pages(&md, &[])
                .iter()
                .flatten()
                .map(|line| line.text.replace('\u{a0}', " ") + "\n")
                .collect();
            for kind in ["Table", "Listing", "Figure"] {
                for number in ["1.1", "1.2", "2.1"] {
                    let want = format!("{kind} {number}.");
                    assert_eq!(
                        text.matches(&want).count(),
                        1,
                        "{look:?} {headings}: {want}\n{text}"
                    );
                }
            }
        }
    }
}

/// Gate (5). A `#` where no page can break stands where it was written, at the size
/// of a `##`, and is still counted.
#[test]
fn a_chapter_heading_inside_a_container_breaks_no_page() {
    for look in CHAPTER_LOOKS {
        for (what, inside) in [
            ("a quote", "> # Inside\n>\n> text"),
            ("a list", "- # Inside"),
            ("a numbered list", "1. # Inside"),
            ("a list in a quote", "> - # Inside"),
        ] {
            let what = format!("{look:?}, {what}");
            let document = |after: &str| {
                format!(
                    "---\n{look}headings: 1\n---\n\n# One\n\n{inside}\n\n{after}# Two\n\ntext\n"
                )
            };
            let md = document("");
            let found: Vec<usize> = md_to_pdf_with_anchors(&md, &[])
                .unwrap_or_else(|e| panic!("{what}: {e}"))
                .anchors
                .iter()
                .map(|anchor| anchor.page)
                .collect();
            assert_eq!(found, [1, 1, 2], "{what}");

            let opening = &runs(&md, &[])[0];
            let title = opening
                .iter()
                .find(|run| run.text == "Inside")
                .unwrap_or_else(|| panic!("{what}: the inner heading is not set: {opening:?}"));
            assert!((title.size - 14.0).abs() < 0.01, "{what}: {title:?}");
            assert!(
                opening.iter().any(|run| run.text == "2"
                    && (run.size - 14.0).abs() < 0.01
                    && (run.y - title.y).abs() < 0.5
                    && run.x < title.x),
                "{what}: the inner heading's number: {opening:?}"
            );
            assert_eq!(first(&pages(&md, &[])[1]), "Chapter 3", "{what}");

            // The next page belongs to the chapter, not to the heading inside it.
            let pages = pages(&document(&format!("{}\n\n", long(14))), &[]);
            assert!(pages.len() > 2, "{what}: the text fills no second page");
            let want = chapter_head(look, "Chapter 1", "One");
            assert_eq!(head(&pages[1]), [want], "{what}");
        }
        let md = format!("---\n{look}---\n\n# One\n\nclaim[^n]\n\n[^n]: # Inside\n");
        md_to_pdf(&md, &[]).unwrap_or_else(|e| panic!("{look:?}, a note: {e}"));
        let md = format!("---\n{look}---\n\n# One\n\n- [ ] a\n\n    # Inside\n");
        md_to_pdf(&md, &[]).unwrap_or_else(|e| panic!("{look:?}, a task: {e}"));
    }
}

/// Gate (6). One file, and a master with sections, are one document.
///
/// This guards the joining of the files and not the look: both sides reach the
/// look as one source.
#[test]
fn a_book_in_sections_is_the_book_in_one_file() {
    let (one, two) = (
        format!("# One\n\n{}\n", long(9)),
        format!("# Two\n\n{}\n", long(9)),
    );
    for look in CHAPTER_LOOKS {
        let head = format!("---\n{TITLED}{look}headings: 1\n---\n\n");
        let whole = md_to_pdf(&format!("{head}{one}\n{two}"), &[]).unwrap();
        let assets = [("a.md", &one), ("b.md", &two)].map(|(path, text)| Asset {
            path: path.into(),
            bytes: text.clone().into_bytes(),
        });
        let joined = md_to_pdf(&format!("{head}[](a.md)\n\n[](b.md)\n"), &assets).unwrap();
        assert!(whole == joined, "{look:?}");
    }
}

/// Every look passes on every name the emitter may import.
///
/// The needles over a look's source cannot say this of a look built on
/// `chapters.typ`: they find the definition there whether or not the look imports it.
///
/// The three looks for a document in chapters are asked for a contents page as well,
/// which is Phase 22's gate (7): a look that does not pass that name on fails here.
#[test]
fn every_look_exports_every_name() {
    let md = "::: abstract\n\nA.\n\n:::\n\n::: keywords\n\nk\n\n:::\n\n# H\n\n- [x] done\n\n---\n\n\
              ```mermaid\nflowchart TB\n  A --> B\n```\n";
    for look in crate::frontmatter::Template::ALL {
        let (key, seventh) = match look.in_chapters() {
            true => ("contents: 2\n", Some("contents")),
            false => ("", None),
        };
        let md = format!("---\ntemplate: {}\n{key}---\n\n{md}", look.name());
        let source = md_to_typst(&md, &[]).unwrap();
        let names = [
            "template",
            "divider",
            "abstract",
            "keywords",
            "diagram",
            "checklist",
        ];
        for name in names.into_iter().chain(seventh) {
            assert!(
                source.lines().next().unwrap().contains(name),
                "{name} is not imported"
            );
        }
        md_to_pdf(&md, &[]).unwrap_or_else(|e| panic!("{}: {e}", look.name()));
    }
}

/// A document with nothing in it compiles under every look.
#[test]
fn an_empty_document_compiles_under_every_look() {
    for look in crate::frontmatter::Template::ALL {
        for title in [TITLED, ""] {
            let md = format!("---\n{title}template: {}\n---\n", look.name());
            md_to_pdf(&md, &[]).unwrap_or_else(|e| panic!("{} {title:?}: {e}", look.name()));
        }
    }
}

/// What a mark is. A level line is told apart from every other shape, because a test
/// below counts the rules on a page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Type,
    Rule,
    Image,
    /// A task's box or its tick, or an upright line of a table.
    Shape,
}

/// One thing drawn on a page: a stretch of type in one style, a rule, an image or
/// another shape. Lengths are in pt, from the top and the left edge of the page.
#[derive(Debug, Clone)]
struct Mark {
    kind: Kind,
    /// The type's baseline, or the top of anything else.
    y: f64,
    left: f64,
    right: f64,
    /// `None` for what is not type.
    words: Option<String>,
    /// The type's size, the rule's thickness, or the height of an image or a shape.
    size: f64,
    bold: bool,
    italic: bool,
    colour: Paint,
}

fn collect_marks(frame: &Frame, at: Point, out: &mut Vec<Mark>) {
    for (offset, item) in frame.items() {
        let here = at + *offset;
        let (left, y) = (here.x.to_pt(), here.y.to_pt());
        match item {
            FrameItem::Group(group) => collect_marks(&group.frame, here, out),
            FrameItem::Shape(shape, _) => {
                let stroke = shape.stroke.as_ref().expect("a shape has a stroke");
                let around = shape.geometry.bbox(None);
                let level =
                    matches!(shape.geometry, Geometry::Line(to) if to.y.to_pt().abs() < 0.01);
                let (kind, size) = if level {
                    (Kind::Rule, stroke.thickness)
                } else {
                    (Kind::Shape, around.max.y - around.min.y)
                };
                out.push(Mark {
                    kind,
                    y: y + around.min.y.to_pt(),
                    left: left + around.min.x.to_pt(),
                    right: left + around.max.x.to_pt(),
                    words: None,
                    size: size.to_pt(),
                    bold: false,
                    italic: false,
                    colour: stroke.paint.clone(),
                });
            }
            FrameItem::Image(_, size, _) => out.push(Mark {
                kind: Kind::Image,
                y,
                left,
                right: left + size.x.to_pt(),
                words: None,
                size: size.y.to_pt(),
                bold: false,
                italic: false,
                colour: Paint::Solid(Color::BLACK),
            }),
            FrameItem::Text(text) => {
                let face = text.font.info().variant;
                assert!(
                    [400, 700].contains(&face.weight.to_number()),
                    "a weight that is neither regular nor bold: {face:?}"
                );
                out.push(Mark {
                    kind: Kind::Type,
                    y,
                    left,
                    right: left + text.width().to_pt(),
                    words: Some(text.text.to_string()),
                    size: text.size.to_pt(),
                    bold: face.weight.to_number() == 700,
                    italic: face.style == FontStyle::Italic,
                    colour: text.fill.clone(),
                });
            }
            _ => {}
        }
    }
}

/// Every page as its marks, in the order its frames hold them.
fn drawn(md: &str, assets: &[Asset]) -> Vec<Vec<Mark>> {
    each_page(md, assets, frame_marks)
}

/// One page as its marks.
fn frame_marks(frame: &Frame) -> Vec<Mark> {
    let mut found = Vec::new();
    collect_marks(frame, Point::new(Abs::zero(), Abs::zero()), &mut found);
    found
}

/// Every page as its marks, top to bottom and left to right. Runs that touch on one
/// baseline in one style are one mark, so a name and its superscript are not two.
fn marks(md: &str, assets: &[Asset]) -> Vec<Vec<Mark>> {
    drawn(md, assets).into_iter().map(joined).collect()
}

/// The marks of one page in that order, and what touches as one.
fn joined(mut found: Vec<Mark>) -> Vec<Mark> {
    found.sort_by(|a, b| a.y.total_cmp(&b.y).then(a.left.total_cmp(&b.left)));
    let mut joined: Vec<Mark> = Vec::new();
    for mark in found {
        match (joined.last_mut(), &mark.words) {
            (Some(last), Some(more))
                if last.words.is_some()
                    && (last.y - mark.y).abs() < 0.01
                    && (last.right - mark.left).abs() < 0.01
                    && (last.size - mark.size).abs() < 0.01
                    && (last.bold, last.italic) == (mark.bold, mark.italic)
                    && last.colour == mark.colour =>
            {
                last.words.as_mut().unwrap().push_str(more);
                last.right = mark.right;
            }
            _ => joined.push(mark),
        }
    }
    joined
}

/// Where a mark stands across the page, between the edges of the text.
#[derive(Debug, Clone, Copy)]
enum Across {
    Full,
    Centred,
    CentredLong(f64),
    From(f64),
    To(f64),
    Between(f64, f64),
}
use Across::*;

const LEFT: f64 = 99.21;
const RIGHT: f64 = 496.06;

fn near(found: f64, want: f64) -> bool {
    (found - want).abs() < 0.1
}

impl Across {
    fn holds(self, left: f64, right: f64) -> bool {
        let centred = near(left - LEFT, RIGHT - right);
        match self {
            Full => near(left, LEFT) && near(right, RIGHT),
            Centred => centred,
            CentredLong(length) => centred && near(right - left, length),
            From(edge) => near(left, edge),
            To(edge) => near(right, edge),
            Between(from, to) => near(left, from) && near(right, to),
        }
    }
}

/// One row of the gate's tables, with what the values say of the type or the rule.
#[derive(Debug)]
struct Row {
    y: f64,
    across: Across,
    words: Option<&'static str>,
    size: f64,
    bold: bool,
    italic: bool,
    luma: f32,
}

/// A rule, black.
fn rule(y: f64, across: Across, thickness: f64) -> Row {
    Row {
        y,
        across,
        words: None,
        size: thickness,
        bold: false,
        italic: false,
        luma: 0.0,
    }
}

/// Type, black, upright and regular.
fn set(y: f64, across: Across, words: &'static str, size: f64) -> Row {
    Row {
        words: Some(words),
        ..rule(y, across, size)
    }
}

impl Row {
    fn bold(self) -> Row {
        Row { bold: true, ..self }
    }

    fn italic(self) -> Row {
        Row {
            italic: true,
            ..self
        }
    }

    fn grey(self, luma: f32) -> Row {
        Row { luma, ..self }
    }

    fn holds(&self, mark: &Mark) -> bool {
        let colour = Color::Process(ProcessColor::Luma(Luma::new(self.luma, 1.0)));
        let kind = match self.words {
            Some(_) => Kind::Type,
            None => Kind::Rule,
        };
        mark.kind == kind
            && near(mark.y, self.y)
            && self.across.holds(mark.left, mark.right)
            && mark.words.as_deref().map(str::trim_end) == self.words
            && (mark.size - self.size).abs() < 0.01
            && (mark.bold, mark.italic) == (self.bold, self.italic)
            && mark.colour == Paint::Solid(colour)
    }
}

const LONG_TITLED: &str = "title: A Rather Long Title about Measuring Rain in the Valley\n\
                           author: A^1; E^2\naffiliation: B; C\ndate: D\n";
const LONG_CHAPTER: &str =
    "A Rather Long Chapter Title about Measuring Rain in the Valley over Many Wet Years";
const UNTITLED: &str = "author: A\naffiliation: B\ndate: D\n";

/// What `novel` draws in each of the three documents, by page. `two` is whether the
/// document runs in two columns, and `last` the number of its last page.
fn drawn_by_novel(document: &str, two: bool, last: usize) -> Vec<(usize, Vec<Row>)> {
    let label = || set(181.47, Between(264.19, 331.09), "Chapter 1", 13.0);
    match document {
        "short" => vec![
            (
                1,
                vec![
                    set(292.69, Centred, "T", 30.0),
                    rule(332.37, CentredLong(85.04), 0.6).grey(0.4),
                    set(376.26, Centred, "A", 15.0),
                    set(403.20, Centred, "B", 11.0).italic(),
                    set(442.27, Centred, "D", 12.0),
                ],
            ),
            (2, abstract_page()),
            (
                3,
                vec![
                    label(),
                    set(219.18, Centred, "One", 25.0),
                    set(if two { 268.60 } else { 267.50 }, From(LEFT), "Body.", 11.0),
                ],
            ),
            (4, vec![set(69.45, Centred, "One", 10.0).italic()]),
            (last, vec![set(189.36, Centred, "References", 25.0)]),
        ],
        "long" => vec![
            (
                1,
                vec![
                    set(292.69, Centred, "A Rather Long Title about", 30.0),
                    set(325.93, Centred, "Measuring Rain in the Valley", 30.0),
                    rule(365.61, CentredLong(85.04), 0.6).grey(0.4),
                    set(409.50, Centred, "A1, E2", 15.0),
                    set(436.44, Centred, "1B", 11.0).italic(),
                    set(451.23, Centred, "2C", 11.0).italic(),
                    set(490.31, Centred, "D", 12.0),
                ],
            ),
            (
                3,
                vec![
                    label(),
                    set(219.18, Centred, "A Rather Long Chapter Title about", 25.0),
                    set(246.88, Centred, "Measuring Rain in the Valley over", 25.0),
                    set(274.58, Centred, "Many Wet Years", 25.0),
                    set(if two { 324.00 } else { 322.90 }, From(LEFT), "Body.", 11.0),
                ],
            ),
        ],
        "untitled" => vec![(
            1,
            vec![
                set(282.82, Centred, "A", 15.0),
                set(309.76, Centred, "B", 11.0).italic(),
                set(348.83, Centred, "D", 12.0),
            ],
        )],
        _ => unreachable!(),
    }
}

/// What `thesis` draws in each of the three documents, as [`drawn_by_novel`].
fn drawn_by_thesis(document: &str, two: bool, last: usize) -> Vec<(usize, Vec<Row>)> {
    let label = || set(155.53, Between(430.29, RIGHT), "Chapter 1", 17.0).italic();
    match document {
        "short" => vec![
            (
                1,
                vec![
                    rule(278.36, Full, 0.8),
                    set(321.29, Centred, "T", 27.0).bold(),
                    rule(346.80, Full, 0.8),
                    set(392.86, Centred, "A", 14.0),
                    set(416.96, Centred, "B", 11.0).italic(),
                    set(456.04, Centred, "D", 12.0),
                ],
            ),
            (2, abstract_page()),
            (
                3,
                vec![
                    label(),
                    set(189.95, To(RIGHT), "One", 27.0).bold(),
                    rule(208.65, Full, 0.5),
                    set(if two { 255.24 } else { 254.14 }, From(LEFT), "Body.", 11.0),
                ],
            ),
            (
                4,
                vec![
                    set(64.50, From(LEFT), "Chapter 1", 10.0),
                    set(64.50, To(RIGHT), "One", 10.0).italic(),
                    rule(69.45, Full, 0.4),
                ],
            ),
            (
                last,
                vec![
                    set(161.98, To(RIGHT), "References", 27.0).bold(),
                    rule(178.99, Full, 0.5),
                ],
            ),
        ],
        "long" => vec![
            (
                1,
                vec![
                    rule(261.30, Full, 0.8),
                    set(304.23, Centred, "A Rather Long Title about", 27.0).bold(),
                    set(333.79, Centred, "Measuring Rain in the Valley", 27.0).bold(),
                    rule(359.30, Full, 0.8),
                    set(405.36, Centred, "A1, E2", 14.0),
                    set(429.47, Centred, "1B", 11.0).italic(),
                    set(444.26, Centred, "2C", 11.0).italic(),
                    set(483.34, Centred, "D", 12.0),
                ],
            ),
            (
                3,
                vec![
                    label(),
                    set(189.95, To(RIGHT), "A Rather Long Chapter Title", 27.0).bold(),
                    set(218.17, To(RIGHT), "about Measuring Rain in the", 27.0).bold(),
                    set(246.38, To(RIGHT), "Valley over Many Wet Years", 27.0).bold(),
                    rule(265.08, Full, 0.5),
                    set(if two { 311.67 } else { 310.57 }, From(LEFT), "Body.", 11.0),
                ],
            ),
        ],
        "untitled" => vec![(
            1,
            vec![
                set(328.07, Centred, "A", 14.0),
                set(352.17, Centred, "B", 11.0).italic(),
                set(391.25, Centred, "D", 12.0),
            ],
        )],
        _ => unreachable!(),
    }
}

/// The abstract's page, which both looks draw alike.
fn abstract_page() -> Vec<Row> {
    vec![
        set(150.76, Centred, "Abstract", 14.0).bold(),
        set(171.20, From(128.98), "Summary.", 11.0),
    ]
}

/// Phase 20's gate (2). `novel` and `thesis` are drawn to the values: where each part
/// of a title page, an opening, a line at the top and the abstract's name stands, to
/// 0.1pt, with its size, weight, slope and colour.
///
/// **Without it a `novel.typ` that is a copy of `book.typ` passes nearly everything
/// here.** The edges of *Chapter 1* tell small capitals and their tracking from plain
/// letters, the long document tells the leading of a title, and the untitled one a
/// distance that goes when the title does from one that stays.
///
/// A page is compared from its top down to the last row it has here, and a title page
/// whole. The rules on a page are counted besides, which is what holds that there is
/// none where the tables say so.
#[test]
fn novel_and_thesis_are_drawn_to_the_values() {
    type Drawn = fn(&str, bool, usize) -> Vec<(usize, Vec<Row>)>;
    let looks: [(&str, Drawn); 2] = [("novel", drawn_by_novel), ("thesis", drawn_by_thesis)];
    for (look, drawn) in looks {
        for two in [false, true] {
            for (document, title, chapter) in [
                ("short", TITLED, "One"),
                ("long", LONG_TITLED, LONG_CHAPTER),
                ("untitled", UNTITLED, "One"),
            ] {
                let columns = if two { "columns: 2\n" } else { "" };
                let md = format!(
                    "---\n{title}template: {look}\n{columns}headings: 1\nbibliography: r.bib\n---\n\n\
                     ::: abstract\n\nSummary.\n\n:::\n\n# {chapter}\n\nBody.\n\n{} [@k0]\n",
                    long(9)
                );
                let pages = marks(&md, &[library(1)]);
                assert!(pages.len() > 4, "{look}, {document}: the chapter is short");

                for (number, rows) in drawn(document, two, pages.len()) {
                    let what = format!("{look}, {document}, {columns:?}, page {number}");
                    let page = &pages[number - 1];
                    if number == 1 {
                        assert_eq!(page.len(), rows.len(), "{what}: {page:#?}");
                    }
                    for (index, row) in rows.iter().enumerate() {
                        let mark = page.get(index);
                        assert!(
                            mark.is_some_and(|mark| row.holds(mark)),
                            "{what}: {mark:#?} is not {row:#?}"
                        );
                    }
                    assert_eq!(
                        page.iter().filter(|mark| mark.kind == Kind::Rule).count(),
                        rows.iter().filter(|row| row.words.is_none()).count(),
                        "{what}: how many rules"
                    );
                }
            }
        }
    }
}

/// A look as Phase 21's gate asks after it: its name, its margin in cm, and how much
/// further apart it sets two blocks of code in a row under `indented`, in pt.
type Look = (&'static str, f64, f64);

const ARTICLE: Look = ("article", 2.5, 1.2);
const PRESS_RELEASE: Look = ("press-release", 3.0, 1.65);
const BOOK: Look = ("book", 3.5, 1.72);
const NOVEL: Look = ("novel", 3.5, 1.72);
const THESIS: Look = ("thesis", 3.5, 1.72);
const EVERY_LOOK: [Look; 5] = [ARTICLE, PRESS_RELEASE, BOOK, NOVEL, THESIS];

/// A4, in pt.
const PAGE: (f64, f64) = (595.28, 841.89);

fn in_chapters(look: Look) -> bool {
    [BOOK, NOVEL, THESIS].contains(&look)
}

/// The two agree as Phase 21's gate asks: to 0.02pt.
fn agree(one: f64, two: f64) -> bool {
    (one - two).abs() < 0.02
}

/// One document under `paragraphs: spaced` and under `indented`, as its marks.
fn both_ways(look: Look, columns: u8, keys: &str, text: &str) -> [Vec<Vec<Mark>>; 2] {
    let svg = br#"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="30"><rect width="40" height="30"/></svg>"#;
    let picture = |path: &str| Asset {
        path: path.into(),
        bytes: svg.to_vec(),
    };
    let assets = [picture("a.svg"), picture("b.svg"), library(3)];
    ["spaced", "indented"].map(|paragraphs| {
        let md = format!(
            "---\ntemplate: {}\ncolumns: {columns}\nparagraphs: {paragraphs}\n{keys}---\n\n{text}",
            look.0
        );
        drawn(&md, &assets)
    })
}

/// The words of a mark, and nothing for what has none.
fn words(mark: &Mark) -> &str {
    mark.words.as_deref().map_or("", str::trim)
}

/// Where the one mark that says this stands among the others.
fn at(marks: &[Mark], said: &str, what: &str) -> usize {
    let found: Vec<usize> = (0..marks.len())
        .filter(|&index| words(&marks[index]) == said)
        .collect();
    assert_eq!(found.len(), 1, "{what}: {said:?} in {marks:#?}");
    found[0]
}

/// The two hold the same things in the same order, wherever they stand.
fn same_things(spaced: &[Mark], indented: &[Mark], what: &str) {
    let things = |marks: &[Mark]| -> Vec<(Kind, String)> {
        marks
            .iter()
            .map(|mark| (mark.kind, words(mark).to_string()))
            .collect()
    };
    assert_eq!(things(spaced), things(indented), "{what}: what is drawn");
}

/// The two are the same marks at the same places on every page.
fn same_pages(spaced: &[Vec<Mark>], indented: &[Vec<Mark>], what: &str) {
    assert_eq!(spaced.len(), indented.len(), "{what}: how many pages");
    for (number, (one, two)) in spaced.iter().zip(indented).enumerate() {
        let what = format!("{what}, page {}", number + 1);
        same_things(one, two, &what);
        for (one, two) in one.iter().zip(two) {
            assert!(
                agree(one.y, two.y)
                    && agree(one.left, two.left)
                    && agree(one.right, two.right)
                    && agree(one.size, two.size),
                "{what}: {one:#?} became {two:#?}"
            );
        }
    }
}

/// A paragraph that wraps in every look at either column count, so that the distance
/// between two of its lines can be read off it.
const WRAPS: &str = "Pone words that run on for long enough to wrap whatever the column is and then a \
                     few more words that run on for long enough to wrap whatever the column is.";

const DIAGRAM: &str = "```mermaid\nflowchart TB\n  A --> B\n```";

/// Phase 21's gate (2), the blocks: a name, the markdown between `Ptwo.` and
/// `Pafter.`, and the paragraphs in it or right after it that follow a paragraph.
fn blocks() -> Vec<(&'static str, String, &'static [&'static str])> {
    let code = "```\nCode\n```";
    let table = "| Tone |\n| - |\n| Ttwo |";
    let none: &'static [&'static str] = &[];
    let plain = |name, block: &str| (name, block.to_string(), none);
    vec![
        plain("a ##", "## Sub"),
        plain("a ###", "### Subsub"),
        plain("a rule", "---"),
        plain("a quote", "> Qone"),
        plain("a table", table),
        plain("an equation", "$$\nx = 1\n$$"),
        plain("code", code),
        plain("an image", "![a](a.svg)"),
        plain("a diagram", DIAGRAM),
        plain("a captioned table", &format!("{table}\n\n: Tab.")),
        plain("a captioned listing", &format!("{code}\n\n: Lst.")),
        plain("a captioned image", "![a](a.svg)\n\n: Fig."),
        plain("a captioned diagram", &format!("{DIAGRAM}\n\n: Dia.")),
        plain(
            "a group",
            "::: figure\n\n![a](a.svg)\n\n![b](b.svg)\n\n: Both.\n\n:::",
        ),
        plain("a tight list", "- Ione\n- Itwo"),
        plain("a loose list", "- Ione\n\n- Itwo"),
        plain("a tight numbered list", "1. Ione\n2. Itwo"),
        plain("a loose numbered list", "1. Ione\n\n2. Itwo"),
        plain("a tight task list", "- [x] Ione\n- [ ] Itwo"),
        plain("a loose task list", "- [x] Ione\n\n- [ ] Itwo"),
        plain("a ## and then code", &format!("## Sub\n\n{code}")),
        plain("code and then a ##", &format!("{code}\n\n## Sub")),
        plain("code and then a list", &format!("{code}\n\n- Ione\n- Itwo")),
        plain("code twice", &format!("{code}\n\n```\nCodetwo\n```")),
        (
            "a quote of two paragraphs",
            "> Qone\n>\n> Qtwo".into(),
            &["Qtwo"][..],
        ),
        (
            "a bullet item of two paragraphs",
            "- Ione\n\n  Iand\n\n- Itwo".into(),
            &["Iand"][..],
        ),
        (
            "a numbered item of two paragraphs",
            "1. Ione\n\n   Iand\n\n2. Itwo".into(),
            &["Iand"][..],
        ),
        (
            "a task of two paragraphs",
            "- [x] Ione\n\n  Iand\n\n- [ ] Itwo".into(),
            &["Iand"][..],
        ),
        plain(
            "a quote with code between its two",
            "> Qone\n>\n> ```\n> Code\n> ```\n>\n> Qtwo",
        ),
        plain(
            "a bullet item with code between its two",
            "- Ione\n\n  ```\n  Code\n  ```\n\n  Iand\n\n- Itwo",
        ),
        plain(
            "a task with code between its two",
            "- [x] Ione\n\n  ```\n  Code\n  ```\n\n  Iand\n\n- [ ] Itwo",
        ),
        (
            "an equation inside a paragraph",
            "Before the formula $$x = 1$$ after it.".into(),
            &["Before the formula", "Pafter."][..],
        ),
    ]
}

/// Phase 21's gate (2), for one look at one column count. Under `indented` a paragraph
/// that follows a paragraph moves in by 1.5em and stands one line under it, everything
/// below comes up by the gap that closed, and nothing else moves.
///
/// Every mark on the page is compared, so a block that lost some of its own gap fails
/// here, and so does a list mark or a task box that parted from its words. No document
/// is skipped: one that did not fit its page or its column fails.
fn every_block_keeps_its_gap(look: Look, columns: u8) {
    let margin = look.1 / 2.54 * 72.0;
    for (block, md, inner) in blocks() {
        let what = format!("{} at {columns}, {block}", look.0);
        let text = format!("{WRAPS}\n\nPtwo.\n\n{md}\n\nPafter.\n\nPlast.\n");
        let pages = both_ways(look, columns, "", &text);
        assert!(pages.iter().all(|pages| pages.len() == 1), "{what}: pages");

        // The page number is the one thing under the text, and it stays.
        let [(foot, spaced), (foot_too, indented)] = pages.map(|mut pages| {
            let page = pages.remove(0);
            page.into_iter()
                .partition::<Vec<Mark>, _>(|mark| mark.y > PAGE.1 - margin)
        });
        assert_eq!(foot.len(), usize::from(in_chapters(look)), "{what}: foot");
        same_pages(&[foot], &[foot_too], &what);

        same_things(&spaced, &indented, &what);
        for mark in spaced.iter().chain(&indented) {
            assert!(
                columns == 1 || mark.right < PAGE.0 / 2.0,
                "{what}: past the first column: {mark:?}"
            );
        }

        // The wrapped paragraph: its lines are what stands over `Ptwo.`.
        let second = spaced[at(&spaced, "Ptwo.", &what)].y;
        let lines: Vec<&Mark> = spaced.iter().filter(|mark| mark.y < second - 1.0).collect();
        assert!(lines.len() > 1, "{what}: the first paragraph does not wrap");
        let pitch = lines[1].y - lines[0].y;

        for mark in &spaced {
            let said = words(mark);
            let of_the_text = mark.y < second + 1.0
                || ["Pafter.", "Plast.", "Before the formula", "after it."].contains(&said);
            assert!(
                !of_the_text || agree(mark.left, margin),
                "{what}: not at the margin under spaced: {mark:?}"
            );
        }

        // Where the text comes up, and by how much: at each paragraph that follows one,
        // by what its gap was over one line, and down again at the second block of code.
        let set_in: Vec<usize> = ["Ptwo.", "Plast."]
            .iter()
            .chain(inner)
            .map(|said| at(&spaced, said, &what))
            .collect();
        let over = |page: &[Mark], index: usize| {
            let above = page
                .iter()
                .filter(|mark| mark.kind == Kind::Type && mark.y < page[index].y - 1.0)
                .map(|mark| mark.y)
                .fold(f64::MIN, f64::max);
            page[index].y - above
        };
        let mut moves: Vec<(f64, f64)> = Vec::new();
        for &index in &set_in {
            let closed = over(&spaced, index) - pitch;
            assert!(closed > 1.0, "{what}: no gap to close: {:?}", spaced[index]);
            moves.push((spaced[index].y, closed));
            assert!(
                agree(over(&indented, index), pitch),
                "{what}: not one line under the last: {:?}",
                indented[index]
            );
        }
        if block == "code twice" {
            moves.push((spaced[at(&spaced, "Codetwo", &what)].y, -look.2));
        }

        for (index, (one, two)) in spaced.iter().zip(&indented).enumerate() {
            let up: f64 = moves
                .iter()
                .filter(|(from, _)| one.y > from - 0.5)
                .map(|(_, by)| by)
                .sum();
            let inwards = if set_in.contains(&index) {
                1.5 * one.size
            } else {
                0.0
            };
            assert!(
                agree(two.y, one.y - up)
                    && agree(two.left, one.left + inwards)
                    && agree(two.right, one.right + inwards),
                "{what}: up by {up:.2} and in by {inwards:.2} was asked of {one:#?}, and it is {two:#?}"
            );
        }
    }
}

/// One test for each look at each column count, so that they run side by side.
macro_rules! every_block_keeps_its_gap_in {
    ($($name:ident: $look:ident at $columns:literal,)*) => {$(
        #[test]
        fn $name() {
            every_block_keeps_its_gap($look, $columns);
        }
    )*};
}

every_block_keeps_its_gap_in! {
    every_block_keeps_its_gap_in_the_article: ARTICLE at 1,
    every_block_keeps_its_gap_in_the_article_in_two_columns: ARTICLE at 2,
    every_block_keeps_its_gap_in_the_press_release: PRESS_RELEASE at 1,
    every_block_keeps_its_gap_in_the_press_release_in_two_columns: PRESS_RELEASE at 2,
    every_block_keeps_its_gap_in_the_book: BOOK at 1,
    every_block_keeps_its_gap_in_the_book_in_two_columns: BOOK at 2,
    every_block_keeps_its_gap_in_the_novel: NOVEL at 1,
    every_block_keeps_its_gap_in_the_novel_in_two_columns: NOVEL at 2,
    every_block_keeps_its_gap_in_the_thesis: THESIS at 1,
    every_block_keeps_its_gap_in_the_thesis_in_two_columns: THESIS at 2,
}

/// Phase 21's gate (3), the note. It is set in its own size and its own leading, so a
/// paragraph in it moves in by 1.5em of that and stands one of *its* lines under the
/// last. The code and the list keep their distances: the list is what a look that
/// closed the paragraph setting inside the note fails at.
#[test]
fn a_note_sets_its_paragraphs_apart_by_its_own_lines() {
    let text = format!(
        "Body[^n].\n\n[^n]: None {}\n\n    Ntwo.\n\n    ```\n    Code\n    ```\n\n    Nthree.\n\n    \
         Nfour.\n\n    - Lone\n\n    - Ltwo\n\n    Nfive.\n",
        "words that run on and wrap in the note itself ".repeat(5)
    );
    for look in EVERY_LOOK {
        for columns in [1, 2] {
            let what = format!("{} at {columns}, a note", look.0);
            let bottom = PAGE.1 - look.1 / 2.54 * 72.0;
            let [spaced, indented] = both_ways(look, columns, "", &text).map(|mut pages| {
                assert_eq!(pages.len(), 1, "{what}: pages");
                let mut page = pages.remove(0);
                page.retain(|mark| mark.y < bottom);
                let first = page.iter().position(|mark| words(mark).starts_with("None"));
                let first = first.unwrap_or_else(|| panic!("{what}: no note: {page:#?}"));
                page.split_off(first)
            });
            same_things(&spaced, &indented, &what);
            let from = at(&spaced, "Ntwo.", &what);
            assert!(from > 1, "{what}: the first paragraph does not wrap");
            let said: Vec<&str> = spaced[from..]
                .iter()
                .map(words)
                .filter(|said| *said != "•")
                .collect();
            assert_eq!(
                said,
                [
                    "Ntwo.", "Code", "Nthree.", "Nfour.", "Lone", "Ltwo", "Nfive."
                ],
                "{what}"
            );

            let (edge, pitch) = (spaced[1].left, spaced[1].y - spaced[0].y);
            for index in 1..spaced.len() {
                let (one, two) = (&spaced[index], &indented[index]);
                let said = words(one);
                assert!(
                    !said.starts_with('N') || agree(one.left, edge),
                    "{what}: not at the note's margin under spaced: {one:?}"
                );
                let set_in = ["Ntwo.", "Nfour."].contains(&said);
                let gap = |page: &[Mark]| page[index].y - page[index - 1].y;
                let (inwards, want) = if set_in {
                    assert!(gap(&spaced) > pitch + 1.0, "{what}: no gap to close");
                    (1.5 * one.size, pitch)
                } else {
                    (0.0, gap(&spaced))
                };
                assert!(
                    agree(two.left, one.left + inwards) && agree(gap(&indented), want),
                    "{what}: in by {inwards:.2} and {want:.2} under the last was asked of \
                     {one:#?}, and it is {two:#?} at {:.2}",
                    gap(&indented)
                );
            }
        }
    }
}

/// Phase 21's gate (3), the abstract, which each look sets in its own size. The first
/// paragraph of the text after it begins at the margin.
#[test]
fn an_abstract_sets_its_paragraphs_apart_by_its_own_lines() {
    let text = format!(
        "::: abstract\n\nAone {}\n\nAtwo.\n\nAthree.\n\n:::\n\nPone.\n",
        "words that run on and wrap in the abstract itself ".repeat(5)
    );
    for look in EVERY_LOOK {
        for columns in [1, 2] {
            let what = format!("{} at {columns}, an abstract", look.0);
            let margin = look.1 / 2.54 * 72.0;
            let [spaced, indented] = both_ways(look, columns, "", &text).map(|pages| {
                let all: Vec<Mark> = pages.into_iter().flatten().collect();
                let body = &all[at(&all, "Pone.", &what)];
                assert!(agree(body.left, margin), "{what}: {body:?}");
                let first = all.iter().position(|mark| words(mark).starts_with("Aone"));
                let last = at(&all, "Athree.", &what);
                all[first.unwrap()..=last].to_vec()
            });
            same_things(&spaced, &indented, &what);
            let count = spaced.len();
            assert!(count > 3, "{what}: the first paragraph does not wrap");
            assert_eq!(words(&spaced[count - 2]), "Atwo.", "{what}");

            let pitch = spaced[1].y - spaced[0].y;
            for index in 1..count {
                let (one, two) = (&spaced[index], &indented[index]);
                assert!(agree(one.left, spaced[0].left), "{what}: {one:?}");
                let inwards = if index >= count - 2 {
                    1.5 * one.size
                } else {
                    0.0
                };
                assert!(
                    agree(two.left, one.left + inwards)
                        && agree(two.y - indented[index - 1].y, pitch),
                    "{what}: in by {inwards:.2} and {pitch:.2} under the last was asked of \
                     {one:#?}, and it is {two:#?}"
                );
            }
        }
    }
}

/// Phase 21's gate (3), a diagram that floats. It is not between the two paragraphs
/// around it, so the second follows the first. Where it stays in the column the second
/// begins at the margin, and nothing on the page moves.
#[test]
fn a_paragraph_follows_the_one_before_a_floating_diagram() {
    let text = format!(
        "{WRAPS}\n\n```mermaid\nerDiagram\n    MASTER ||--o{{ SECTION : names\n    \
         MASTER ||--o| BIBLIOGRAPHY : names\n    SECTION ||--o{{ IMAGE : names\n```\n\n\
         : What a master names, and what its sections do.\n\nPafter.\n"
    );
    for look in EVERY_LOOK {
        for columns in [1, 2] {
            let what = format!("{} at {columns}, a wide diagram", look.0);
            let pages = both_ways(look, columns, "", &text);
            assert!(pages.iter().all(|pages| pages.len() == 1), "{what}: pages");
            let [spaced, indented] = &pages;
            let after = at(&spaced[0], "Pafter.", &what);
            let margin = look.1 / 2.54 * 72.0;
            assert!(agree(spaced[0][after].left, margin), "{what}: under spaced");
            if !in_chapters(look) || columns == 1 {
                same_pages(spaced, indented, &what);
                continue;
            }
            let drawing = indented[0].iter().find(|mark| mark.kind == Kind::Image);
            assert!(
                drawing.is_some_and(|mark| mark.right > PAGE.0 / 2.0),
                "{what}: it does not float: {drawing:?}"
            );
            let first = indented[0]
                .iter()
                .position(|mark| words(mark).starts_with("Pone"))
                .unwrap();
            let (lines, found) = (&indented[0][first..], &indented[0][after]);
            let last = lines
                .iter()
                .filter(|mark| mark.kind == Kind::Type && mark.y < found.y - 1.0)
                .map(|mark| mark.y)
                .fold(f64::MIN, f64::max);
            assert!(
                agree(found.left, margin + 1.5 * found.size)
                    && agree(found.y - last, lines[1].y - lines[0].y),
                "{what}: not set in, one line under the last: {found:?}"
            );
        }
    }
}

const FRONT: &str = "title: T\nauthor: A^1; B^2\naffiliation: C; D\ndate: E\nheadings: 1\n";
const SUMMARY: &str = "::: abstract\n\nSummary.\n\n:::\n\n";
const TERMS: &str = "::: keywords\n\nrain; gauges\n\n:::\n\n";

/// Phase 21's gate (4), for one document in which no paragraph follows a paragraph:
/// the two values give the same page, title page, openings and reference list included.
fn what_a_look_sets_for_itself_stays(
    keys: &str,
    text: &str,
    check: impl Fn(&str, Look, &[Vec<Mark>]),
) {
    for look in EVERY_LOOK {
        for columns in [1, 2] {
            let what = format!("{} at {columns}", look.0);
            let [spaced, indented] = both_ways(look, columns, &format!("{FRONT}{keys}"), text);
            check(&what, look, &spaced);
            same_pages(&spaced, &indented, &what);
        }
    }
}

/// Gate (4), its first document. The one paragraph of the chapter is longer than a
/// page, so that in the chapter looks a page has a line at its top.
#[test]
fn the_front_matter_a_long_chapter_and_the_references_stay() {
    let one = "The water rises in the glass and the observer writes the figure down. ".repeat(120);
    let text = format!("{SUMMARY}{TERMS}# One\n\n{one}[@k0] [@k1] [@k2]\n\n# Two\n\nBody.\n");
    what_a_look_sets_for_itself_stays("bibliography: r.bib\n", &text, |what, look, pages| {
        if in_chapters(look) {
            assert!(pages.len() >= 5, "{what}: {} pages", pages.len());
            assert!(
                pages.iter().flatten().any(|mark| mark.y < TOP),
                "{what}: no page has a line at its top"
            );
        } else {
            assert!(pages.len() >= 2, "{what}: the paragraph fits one page");
        }
    });
}

/// Gate (4), its second document: the keywords first, and text before the chapter.
#[test]
fn the_front_matter_in_the_other_order_stays() {
    let text = format!("{TERMS}{SUMMARY}Before.\n\n# One\n\nBody [@k0] [@k1].\n");
    what_a_look_sets_for_itself_stays("bibliography: r.bib\n", &text, |_, _, _| {});
}

/// Gate (4), its third document: a reference list with no numbers.
#[test]
fn an_author_date_reference_list_stays() {
    what_a_look_sets_for_itself_stays(
        "bibliography: r.bib\ncitations: author-date\n",
        "# One\n\nBody [@k0] [@k1] [@k2].\n",
        |_, _, _| {},
    );
}

/// Gate (4), its fourth document: the first words after a title block or a title page.
#[test]
fn a_title_block_and_the_first_paragraph_stay() {
    what_a_look_sets_for_itself_stays("", "Body.\n", |_, _, _| {});
}

// ---- Phase 22, the contents page ----

/// A place in the compiled document: the page, and the distance from its left and its
/// top edge in pt.
type Place = (usize, f64, f64);

/// One link on a page: its four edges in pt, and the place it leads to, where Typst
/// knows one.
#[derive(Debug, Clone, Copy)]
struct Leads {
    top: f64,
    foot: f64,
    left: f64,
    right: f64,
    to: Option<Place>,
}

/// Every link to a place in the document, by page, and where each heading stands.
///
/// It compiles for itself, because a link carries a location and only the document it
/// came from can say what place that is.
fn links(md: &str, assets: &[Asset]) -> (Vec<Vec<Leads>>, Vec<Place>) {
    use typst::introspection::Location;
    use typst::model::Destination;

    fn walk(
        frame: &Frame,
        at: Point,
        to: &dyn Fn(Location) -> Option<Place>,
        out: &mut Vec<Leads>,
    ) {
        for (offset, item) in frame.items() {
            let here = at + *offset;
            match item {
                FrameItem::Group(group) => walk(&group.frame, here, to, out),
                FrameItem::Link(Destination::Location(place), size) => out.push(Leads {
                    top: here.y.to_pt(),
                    foot: (here.y + size.y).to_pt(),
                    left: here.x.to_pt(),
                    right: (here.x + size.x).to_pt(),
                    to: to(*place),
                }),
                _ => {}
            }
        }
    }

    let (joined, sources) = sections::assemble(md, assets).unwrap();
    let emitted = emit::emit(&joined, &sources).unwrap();
    let assets = collect(&emitted, assets).unwrap();
    let world = TypstWorld::new(emitted.source, assets).unwrap();
    let Warned { output, .. } = typst::compile(&world);
    let document = output.unwrap_or_else(|diags| panic!("{}", join(&diags)));
    typst_pdf::pdf(&document, &PdfOptions::default()).unwrap();

    let introspector = document.introspector();
    let place = |location: Location| -> Option<Place> {
        let found = introspector.position(location)?;
        let (x, y) = (found.point.x.to_pt(), found.point.y.to_pt());
        Some((found.page.get(), x, y))
    };
    let headings = introspector
        .query(&HeadingElem::ELEM.select())
        .iter()
        .map(|heading| place(heading.location().unwrap()).unwrap())
        .collect();
    let links = document
        .pages()
        .iter()
        .map(|page| {
            let mut found = Vec::new();
            walk(&page.frame, Point::zero(), &place, &mut found);
            found.sort_by(|a, b| a.top.total_cmp(&b.top));
            found
        })
        .collect();
    (links, headings)
}

/// One line of a contents page, as it stands on the paper. A title that runs on to a
/// second line is two of these, and only the last has a page number.
#[derive(Debug, Clone)]
struct Entry {
    y: f64,
    /// The heading's number and its left edge.
    number: Option<(String, f64)>,
    title: String,
    left: f64,
    right: f64,
    /// The page the line prints, and that number's two edges.
    page: Option<(usize, f64, f64)>,
    bold: bool,
    /// Each dot's two edges.
    dots: Vec<(f64, f64)>,
}

/// The lines of a contents page between its name and its foot, top to bottom.
///
/// The page number is told from the title by where it stands: digits that end at the
/// right margin. The word joiners the look writes are no glyphs, and are left out.
fn entries(page: &[Mark]) -> Vec<Entry> {
    let mut rows: Vec<Vec<&Mark>> = Vec::new();
    let mut lines: Vec<&Mark> = page
        .iter()
        .filter(|mark| mark.kind == Kind::Type && mark.size < 12.0)
        .filter(|mark| mark.y > TOP && mark.y < PAGE.1 - TOP)
        .collect();
    lines.sort_by(|a, b| a.y.total_cmp(&b.y).then(a.left.total_cmp(&b.left)));
    for mark in lines {
        match rows.last_mut() {
            Some(row) if (row[0].y - mark.y).abs() < 0.5 => row.push(mark),
            _ => rows.push(vec![mark]),
        }
    }

    let clean = |mark: &Mark| words(mark).replace('\u{2060}', "");
    let digits = |said: &str| !said.is_empty() && said.bytes().all(|b| b.is_ascii_digit());
    let read = |row: Vec<&Mark>| {
        let (dots, mut rest): (Vec<&Mark>, Vec<&Mark>) =
            row.iter().partition(|mark| clean(mark) == ".");
        let page = rest
            .last()
            .filter(|mark| digits(&clean(mark)) && near(mark.right, RIGHT))
            .map(|mark| (clean(mark).parse().unwrap(), mark.left, mark.right));
        if page.is_some() {
            rest.pop();
        }
        let number = rest
            .first()
            .filter(|mark| clean(mark).split('.').all(digits))
            .map(|mark| (clean(mark), mark.left));
        if number.is_some() {
            rest.remove(0);
        }
        let title: String = rest
            .iter()
            .map(|mark| mark.words.as_deref().unwrap().replace('\u{2060}', ""))
            .collect();
        Entry {
            y: row[0].y,
            number,
            title: title.trim().to_string(),
            left: rest.first().map_or(0.0, |mark| mark.left),
            right: rest.last().map_or(0.0, |mark| mark.right),
            page,
            bold: row.iter().all(|mark| mark.bold),
            dots: dots.iter().map(|mark| (mark.left, mark.right)).collect(),
        }
    };
    rows.into_iter().map(read).collect()
}

/// A chapter with a section and a deeper one under it, a second chapter, and notes and
/// citations in a title and in the text. The first three headings share a page.
const LISTED: &str = "# Ones [@k1][^n]\n\nBody[^m].\n\n## Subs\n\nBody.\n\n### Deeps\n\nBody.\n\n\
                      # Twos\n\nBody.\n\n[^n]: A note.\n\n[^m]: Another.\n";

/// A document under one look at one column count, with a reference list where it cites.
fn asking(look: &str, columns: u8, keys: &str, text: &str) -> String {
    let list = if text.contains("[@") {
        "bibliography: r.bib\n"
    } else {
        ""
    };
    format!("---\ntemplate: {look}\ncolumns: {columns}\n{list}{keys}---\n\n{text}")
}

/// What is not at the foot of a page, on every page.
fn above_the_foot(pages: &[Vec<Mark>]) -> Vec<Vec<Mark>> {
    let above = |page: &Vec<Mark>| {
        let kept = page.iter().filter(|mark| mark.y < PAGE.1 - TOP);
        kept.cloned().collect()
    };
    pages.iter().map(above).collect()
}

/// Phase 22's gate (1). Every line of the page is drawn to the values: its height, its
/// number, its words, its dots and its page number, and the link over its whole width.
///
/// **A link is compared by the place it leads to and not by its page alone**, because
/// the first three headings share one: a link to the wrong one of them would pass. The
/// reference list is no heading, so its link leads to the top of the opening instead.
#[test]
fn every_line_of_the_contents_page_is_drawn_to_the_values() {
    let titles = ["Ones", "Subs", "Deeps", "Twos", "References"];
    let down = [0.0, 14.94, 14.94, 21.39, 21.39];
    // For each line, its number with the edge that begins at, and the edge of its words.
    type Edges = [(Option<(&'static str, f64)>, f64); 5];
    let across: [(&str, Edges); 4] = [
        (
            "plain",
            [
                (None, 99.21),
                (None, 112.41),
                (None, 125.61),
                (None, 99.21),
                (None, 99.21),
            ],
        ),
        (
            "1",
            [
                (Some(("1", 99.21)), 110.37),
                (None, 110.37),
                (None, 123.57),
                (Some(("2", 99.21)), 110.37),
                (None, 99.21),
            ],
        ),
        (
            "2",
            [
                (Some(("1", 99.21)), 110.37),
                (Some(("1.1", 110.37)), 128.52),
                (None, 128.52),
                (Some(("2", 99.21)), 110.37),
                (None, 99.21),
            ],
        ),
        (
            "3",
            [
                (Some(("1", 99.21)), 110.37),
                (Some(("1.1", 110.37)), 128.52),
                (Some(("1.1.1", 128.52)), 154.20),
                (Some(("2", 99.21)), 110.37),
                (None, 99.21),
            ],
        ),
    ];
    for (look, name, under, first) in [
        ("book", 115.98, Some(130.16), 171.39),
        ("novel", 189.36, None, 241.94),
        ("thesis", 161.98, Some(178.99), 228.73),
    ] {
        for columns in [1, 2] {
            for (headings, edges) in &across {
                for figures in ["flat", "sectioned"] {
                    let what = format!("{look} at {columns}, headings {headings}, {figures}");
                    let keys = format!("headings: {headings}\nfigures: {figures}\ncontents: 3\n");
                    let md = asking(look, columns, &keys, LISTED);
                    let assets = [library(3)];
                    let pages = marks(&md, &assets);
                    let page = &pages[0];

                    assert_eq!(words(&page[0]), "Contents", "{what}");
                    assert!(near(page[0].y, name), "{what}: {:?}", page[0]);
                    let rules: Vec<f64> = page
                        .iter()
                        .filter(|mark| mark.kind == Kind::Rule)
                        .map(|mark| mark.y)
                        .collect();
                    assert!(
                        rules.len() == usize::from(under.is_some())
                            && under.is_none_or(|y| near(rules[0], y)),
                        "{what}: the line under the name: {rules:?}"
                    );

                    let lines = entries(page);
                    let said: Vec<&str> = lines.iter().map(|line| line.title.as_str()).collect();
                    assert_eq!(said, titles, "{what}");

                    let (links, places) = links(&md, &assets);
                    assert_eq!(links[0].len(), 5, "{what}: {:?}", links[0]);
                    assert_eq!(places.len(), 4, "{what}: headings");
                    assert!(
                        (0..3).all(|n| places[n].0 == places[0].0)
                            && places[0].2 + 1.0 < places[1].2
                            && places[1].2 + 1.0 < places[2].2,
                        "{what}: the three do not share a page at three places: {places:?}"
                    );

                    let mut y = first;
                    for (index, line) in lines.iter().enumerate() {
                        y += down[index];
                        let what = format!("{what}: {line:#?}");
                        let (number, left) = &edges[index];
                        assert!(near(line.y, y), "wanted at {y}, {what}");
                        assert_eq!(
                            line.number.as_ref().map(|(said, _)| said.as_str()),
                            number.map(|(said, _)| said),
                            "{what}"
                        );
                        if let (Some((_, found)), Some((_, want))) = (&line.number, number) {
                            assert!(near(*found, *want), "the number's edge, {what}");
                        }
                        assert!(near(line.left, *left), "the words' edge, {what}");

                        let (to, at, end) = line.page.expect("a page number");
                        assert_eq!(to, [2, 2, 2, 3, 4][index], "{what}");
                        assert!(near(end, RIGHT), "{what}");

                        let chapter = [0, 3, 4].contains(&index);
                        assert_eq!(
                            (line.bold, line.dots.is_empty()),
                            (chapter, chapter),
                            "{what}"
                        );
                        if !chapter {
                            let (from, last) = (line.dots[0], line.dots.last().unwrap());
                            assert!(
                                near(from.0, line.right + 4.4) && near(last.1, at - 4.4),
                                "the ends of the dots, {what}"
                            );
                            for two in line.dots.windows(2) {
                                let gap = two[1].0 - two[0].1;
                                assert!((3.84..4.0).contains(&gap), "{gap} between, {what}");
                            }
                        }

                        let link = &links[0][index];
                        let what = format!("{link:#?}, {what}");
                        assert!(link.top < line.y && link.foot > line.y - 0.1, "{what}");
                        assert!(near(link.left, LEFT) && near(link.right, RIGHT), "{what}");
                        let leads = link.to.expect("a place");
                        assert_eq!(leads.0, to, "{what}");
                        match places.get(index) {
                            Some(place) => assert_eq!(leads, *place, "{what}"),
                            None => {
                                let opening = pages[to - 1]
                                    .iter()
                                    .find(|mark| words(mark) == "References")
                                    .expect("the list's opening");
                                assert!(
                                    leads.2 > TOP - 0.1 && leads.2 < opening.y,
                                    "not the opening at {}, {what}",
                                    opening.y
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Phase 22's gate (2). What the page lists, by title and page, and what it does not.
#[test]
fn the_contents_page_lists_every_heading_down_to_its_depth() {
    let nested = "# One\n\n> # Quoted\n\nText.\n\n- # Item\n\nText.\n\n1. # Numbered\n\nText.\n\n\
                  - [ ] a\n\n    # Task\n\n# Two\n\nBody [@k0].\n";
    let noted = "# One\n\nBody [@k0][^n].\n\n# Two\n\n[^n]: # Noted\n";
    let cases: [(&str, &str, &[(&str, usize)]); 9] = [
        ("1", LISTED, &[("Ones", 2), ("Twos", 3), ("References", 4)]),
        (
            "2",
            LISTED,
            &[("Ones", 2), ("Subs", 2), ("Twos", 3), ("References", 4)],
        ),
        // The list is told from a chapter of the same name.
        (
            "1",
            "# References\n\nBody [@k0].\n",
            &[("References", 2), ("References", 3)],
        ),
        ("1", "# References\n\nBody.\n", &[("References", 2)]),
        // No heading that deep, and the page is there all the same.
        ("2", "Body [@k0].\n", &[("References", 3)]),
        ("1", "## Sub\n\nBody.\n", &[]),
        ("2", "## Sub\n\nBody.\n", &[("Sub", 2)]),
        (
            "1",
            nested,
            &[
                ("One", 2),
                ("Quoted", 2),
                ("Item", 2),
                ("Numbered", 2),
                ("Task", 2),
                ("Two", 3),
                ("References", 4),
            ],
        ),
        (
            "1",
            noted,
            &[("One", 2), ("Noted", 2), ("Two", 3), ("References", 4)],
        ),
    ];
    for look in ["book", "novel", "thesis"] {
        for columns in [1, 2] {
            for (depth, text, want) in &cases {
                let what = format!("{look} at {columns}, {depth}, {text:?}");
                let md = asking(look, columns, &format!("contents: {depth}\n"), text);
                let page = &marks(&md, &[library(3)])[0];
                assert_eq!(words(&page[0]), "Contents", "{what}");
                let lines = entries(page);
                let found: Vec<(&str, usize)> = lines
                    .iter()
                    .map(|line| (line.title.as_str(), line.page.map_or(0, |page| page.0)))
                    .collect();
                assert_eq!(found, *want, "{what}");
            }
            let md = asking(look, columns, "contents: none\n", LISTED);
            let pages = marks(&md, &[library(3)]);
            assert!(
                pages.iter().flatten().all(|mark| words(mark) != "Contents"),
                "{look} at {columns}: a page under none"
            );
        }
    }
}

/// Phase 22's gate (3). The page stands after the title page and the abstract, nothing
/// stands at the top of the text before the first chapter, and every page after it is
/// the page it was, one further on.
#[test]
fn the_contents_page_stands_after_the_front_matter_and_moves_nothing() {
    let text = long(9);
    for look in CHAPTER_LOOKS {
        for (title, front, at) in [
            (TITLED, SUMMARY, 2),
            (TITLED, "", 1),
            ("", SUMMARY, 1),
            ("", "", 0),
        ] {
            let what = format!("{look:?} {title:?} {front:?}");
            let document = |contents: &str| {
                format!(
                    "---\n{title}{look}contents: {contents}\nbibliography: r.bib\n---\n\n{front}\
                     {text} [@k0]\n\n# One [@k1][^n]\n\n{text}\n\n# Two\n\nBody.\n\n[^n]: A note.\n"
                )
            };
            let assets = [library(3)];
            let with = marks(&document("1"), &assets);
            let without = marks(&document("none"), &assets);
            let named: Vec<usize> = (0..with.len())
                .filter(|&page| with[page].iter().any(|mark| words(mark) == "Contents"))
                .collect();
            assert_eq!(named, [at], "{what}: where the page stands");

            let anchors = |contents: &str| -> Vec<usize> {
                md_to_pdf_with_anchors(&document(contents), &assets)
                    .unwrap()
                    .anchors
                    .iter()
                    .map(|anchor| anchor.page)
                    .collect()
            };
            let (before, after) = (anchors("none"), anchors("1"));
            assert_eq!(before.len(), 2, "{what}: anchors");
            let further: Vec<usize> = before.iter().map(|page| page + 1).collect();
            assert_eq!(after, further, "{what}: anchors");

            // `after` counts from 1 and `with` from 0, so `after[0]` is the page after
            // the one the first chapter opens.
            assert!(after[0] >= at + 4, "{what}: the text before is short");
            assert!(after[1] > after[0] + 1, "{what}: the chapter is short");
            for page in &with[at..after[0]] {
                assert!(
                    page.iter().all(|mark| mark.y >= TOP),
                    "{what}: something at the top: {:?}",
                    page[0]
                );
            }
            assert!(
                with[after[0]].iter().any(|mark| mark.y < TOP),
                "{what}: no line at the top of the chapter"
            );

            assert_eq!(with.len(), without.len() + 1, "{what}: pages");
            same_pages(
                &above_the_foot(&with[at + 1..]),
                &above_the_foot(&without[at..]),
                &what,
            );
            for (index, page) in with.iter().enumerate().skip(at) {
                let foot = words(page.last().unwrap());
                assert_eq!(foot, (index + 1).to_string(), "{what}: the foot");
            }
        }
    }
}

/// Phase 22's gate (4), a page that runs on. Every title begins behind the widest
/// number, so the first nine stand as far in as the rest.
#[test]
fn fifty_chapters_run_on_to_a_second_contents_page() {
    let text: String = (0..50)
        .map(|n| format!("# Part{}\n\nBody.\n\n", char::from(b'a' + n % 26)))
        .collect();
    for look in CHAPTER_LOOKS {
        let md = format!("---\n{look}headings: 1\ncontents: 1\n---\n\n{text}");
        let anchors: Vec<usize> = md_to_pdf_with_anchors(&md, &[])
            .unwrap()
            .anchors
            .iter()
            .map(|anchor| anchor.page)
            .collect();
        assert_eq!((anchors.len(), anchors[0]), (50, 3), "{look:?}: two pages");

        let pages = marks(&md, &[]);
        let head = |page: &[Mark]| -> Vec<String> {
            page.iter()
                .filter(|mark| mark.y < TOP && mark.kind == Kind::Type)
                .map(|mark| words(mark).to_string())
                .collect()
        };
        assert!(head(&pages[0]).is_empty(), "{look:?}: the first page");
        assert_eq!(head(&pages[1]), ["Contents"], "{look:?}: the second page");
        assert!(head(&pages[2]).is_empty(), "{look:?}: the first chapter");
        for (index, page) in pages[..2].iter().enumerate() {
            let foot = words(page.last().unwrap());
            assert_eq!(foot, (index + 1).to_string(), "{look:?}: the foot");
        }

        let lines: Vec<Entry> = pages[..2].iter().flat_map(|page| entries(page)).collect();
        assert_eq!(lines.len(), 50, "{look:?}");
        for (index, (line, anchor)) in lines.iter().zip(&anchors).enumerate() {
            let (number, edge) = line.number.as_ref().expect("a number");
            let (page, _, end) = line.page.expect("a page number");
            assert_eq!(*number, (index + 1).to_string(), "{look:?}");
            assert_eq!(page, *anchor, "{look:?}: {line:?}");
            assert!(
                near(*edge, LEFT) && near(line.left, 116.02) && near(end, RIGHT),
                "{look:?}: {line:?}"
            );
        }
    }
}

/// Phase 22's gate (4), titles of every length around one line. The page number never
/// stands on a line alone and never touches the title, and a second line begins under
/// the first.
#[test]
fn a_long_title_keeps_its_page_number_off_and_beside_it() {
    let text: String = (1..40)
        .map(|n| {
            let more = "i".repeat(n);
            let title = "word ".repeat(12);
            format!("# {title}{more}\n\n## {title}{more}\n\n")
        })
        .collect();
    for look in CHAPTER_LOOKS {
        let md = format!("---\n{look}headings: 2\ncontents: 2\n---\n\n{text}");
        let lines: Vec<Entry> = marks(&md, &[])
            .iter()
            .take_while(|page| page.iter().any(|mark| words(mark) == "Contents"))
            .flat_map(|page| entries(page))
            .collect();

        // How many titles of each level take one line, and how many more.
        let (mut fits, mut wraps) = ([0, 0], [0, 0]);
        let mut over: Option<&Entry> = None;
        for line in &lines {
            let what = format!("{look:?}: {line:#?}");
            assert!(!line.title.is_empty(), "a number alone, {what}");
            if let Some(over) = over {
                assert!(
                    line.number.is_none() && near(line.left, over.left),
                    "not under {over:#?}, {what}"
                );
            } else {
                assert!(line.number.is_some(), "{what}");
            }
            let Some((_, at, end)) = line.page else {
                over = over.or(Some(line));
                continue;
            };
            assert!(near(end, RIGHT), "{what}");
            assert!(at - line.right > 8.8 - 0.1, "too near, {what}");
            let level = usize::from(!line.bold);
            match over.take() {
                Some(_) => wraps[level] += 1,
                None => fits[level] += 1,
            }
        }
        for level in [0, 1] {
            assert_eq!(fits[level] + wraps[level], 39, "{look:?}: level {level}");
            assert!(
                fits[level] > 3 && wraps[level] > 3,
                "{look:?}: {fits:?} fit and {wraps:?} wrap"
            );
        }
    }
}

/// Phase 22's gate (4), what a title may hold. Its note and its citation are dropped,
/// everything else stands as in the heading, and the text cites and notes as before.
#[test]
fn a_title_is_listed_without_its_notes_and_as_it_is_set() {
    let text = "Before [@k0][^m].\n\n# A `code` *it* [@k1][^n]\n\nBody.\n\n\
                ## Form $x$ and [a link](https://typst.app)\n\nBody.\n\n\
                ## Pic ![a](a.svg) in\n\nBody.\n\n[^n]: Title note.\n\n[^m]: Text note.\n";
    let picture = Asset {
        path: "a.svg".into(),
        bytes: br#"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="30"><rect width="40" height="30"/></svg>"#.to_vec(),
    };
    let assets = [library(2), picture];
    for look in CHAPTER_LOOKS {
        let document = |contents: &str| {
            format!("---\n{look}contents: {contents}\nbibliography: r.bib\n---\n\n{text}")
        };
        let with = marks(&document("2"), &assets);
        let lines = entries(&with[0]);
        let said: Vec<&str> = lines.iter().map(|line| line.title.as_str()).collect();
        assert_eq!(
            said,
            ["A code it", "Form 𝑥 and a link", "Pic  in", "References"],
            "{look:?}"
        );

        let the = |said: &str| &with[0][at(&with[0], said, look)];
        let (code, slanted) = (the("code"), the("it"));
        assert!(
            near(code.size, 9.5) && !code.bold,
            "{look:?}: the code: {code:?}"
        );
        assert!(
            slanted.italic && slanted.bold,
            "{look:?}: the italics: {slanted:?}"
        );
        let images: Vec<(f64, f64)> = with[0]
            .iter()
            .filter(|mark| mark.kind == Kind::Image)
            .map(|mark| (mark.right - mark.left, mark.size))
            .collect();
        assert!(
            images.len() == 1 && near(images[0].0, 30.0) && near(images[0].1, 22.5),
            "{look:?}: the image: {images:?}"
        );

        let (links, _) = links(&document("2"), &assets);
        assert_eq!(links[0].len(), lines.len(), "{look:?}: links");
        same_pages(
            &above_the_foot(&with[1..]),
            &above_the_foot(&marks(&document("none"), &assets)),
            look,
        );
    }
}

/// Phase 22's gate (5). No line of the page is a paragraph, so what sets paragraphs
/// apart does not reach it.
#[test]
fn the_contents_page_is_the_same_under_both_values_of_paragraphs() {
    let fifty = "# Part\n\nBody.\n\n".repeat(50);
    let long = format!(
        "# {}\n\n## {}\n\nBody.\n",
        "word ".repeat(20),
        "word ".repeat(20)
    );
    for look in [BOOK, NOVEL, THESIS] {
        for columns in [1, 2] {
            for headings in ["plain", "2"] {
                for (name, text) in [
                    ("the lines", LISTED),
                    ("fifty chapters", &fifty),
                    ("long titles", &long),
                ] {
                    let what = format!("{} at {columns}, headings {headings}, {name}", look.0);
                    let keys = format!("headings: {headings}\ncontents: 3\nbibliography: r.bib\n");
                    let text = format!("{text}\n\n# Last\n\nBody [@k2].\n");
                    let [spaced, indented] = both_ways(look, columns, &keys, &text);
                    let named = spaced[0].iter().any(|mark| words(mark) == "Contents");
                    assert!(named, "{what}: no contents page");
                    same_pages(&spaced, &indented, &what);
                }
            }
        }
    }
}

/// Phase 22's gate (6), the depths. Each lists that many levels.
#[test]
fn a_contents_page_goes_as_deep_as_it_is_asked() {
    let text = "# One\n\n## Two\n\n### Three\n\n#### Four\n\n##### Five\n\n###### Six\n";
    for look in ["book", "novel", "thesis"] {
        for columns in [1, 2] {
            for depth in 1..=6 {
                let md = asking(look, columns, &format!("contents: {depth}\n"), text);
                let lines = entries(&marks(&md, &[])[0]);
                let said: Vec<&str> = lines.iter().map(|line| line.title.as_str()).collect();
                let want = ["One", "Two", "Three", "Four", "Five", "Six"];
                assert_eq!(said, want[..depth], "{look} at {columns}, {depth}");
            }
        }
    }
}

// ---- Phase 23, text straight after a call ----

/// The files these documents name: three books and a small square.
fn beside() -> Vec<Asset> {
    let square = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20"><rect width="20" height="20"/></svg>"#;
    let picture = Asset {
        path: "a.svg".into(),
        bytes: square.into(),
    };
    vec![library(3), picture]
}

/// Everything text can stand straight after: what the author writes, the Typst it
/// becomes, and the words it prints.
const CALLS: [(&str, &str, &str); 18] = [
    ("**two**", "#strong[two]", "two"),
    ("*two*", "#emph[two]", "two"),
    ("~~two~~", "#strike[two]", "two"),
    ("`two`", r#"#raw("two")"#, "two"),
    (
        "[two](https://a.example)",
        r#"#link("https://a.example")[two]"#,
        "two",
    ),
    (
        "<https://a.example>",
        r#"#link("https://a.example")[https:\/\/a.example]"#,
        "https://a.example",
    ),
    (
        "<a@b.example>",
        r#"#link("mailto:a@b.example")[a\@b.example]"#,
        "a@b.example",
    ),
    IMAGE,
    ("[@k1]", r#"#cite(label("k1"))"#, "[1]"),
    (
        "[+@k1]",
        r#"#cite(label("k1"), form: "prose")"#,
        "P. Holt [1]",
    ),
    ("[-@k1]", r#"#cite(label("k1"), form: "year")"#, "2000"),
    (
        "[@k1; @k2]",
        r#"#cite(label("k1"))#cite(label("k2"))"#,
        "[1], [2]",
    ),
    ("[](#fig:a)", "#ref(<fig:a>)", "Figure 1"),
    ("[^n]", "#footnote(<fn-1>)", "1"),
    ("***two***", "#emph[#strong[two]]", "two"),
    ("[two](#fig:a)", r##"#link("#fig:a")[two]"##, "two"),
    ("[two][r]", r#"#link("https://r.example")[two]"#, "two"),
    (
        "[![x](a.svg)](u)",
        r#"#link("u")[#box(image("a.svg", alt: "x"))]"#,
        "",
    ),
];

const IMAGE: (&str, &str, &str) = ("![x](a.svg)", r#"#box(image("a.svg", alt: "x"))"#, "");

/// Each call after a word, and the image once more where it opens its paragraph. There
/// the walk holds it as one that may stand alone, and what follows makes it inline.
fn every_call() -> Vec<(&'static str, (&'static str, &'static str, &'static str))> {
    let mut calls: Vec<_> = CALLS.map(|call| ("One ", call)).into();
    calls.push(("", IMAGE));
    calls
}

/// Whether markdown reads a bracket straight after this as part of it, and makes a link
/// of the two: a citation and a note.
fn takes_a_bracket(form: &str) -> bool {
    form.starts_with("[^")
        || form.starts_with("[@")
        || form.get(1..3).is_some_and(|c| c == "+@" || c == "-@")
}

/// A document with one paragraph under test, `text` and then *end.*, and everything a
/// call in it may point at: a note cited before, a figure, a source and a link's
/// address. A second note stands there where the text cites it, for the first time.
fn sentence(text: &str) -> String {
    let second = if text.contains("[^m]") {
        "[^m]: M.\n\n"
    } else {
        ""
    };
    format!(
        "---\nbibliography: r.bib\n---\n\nZero[^n].\n\n{text} end.\n\n![x](a.svg)\n\n\
         : Cap. {{#fig:a}}\n\n[^n]: N.\n\n{second}[r]: https://r.example\n"
    )
}

fn source(md: &str) -> String {
    md_to_typst(md, &[]).unwrap()
}

/// The whole line that says `word`, left to right and what is raised on it too, as it
/// stands on the page, or that there is no page.
///
/// Typst's own error becomes a value here, so that one run can name every document that
/// fails and not the first.
fn line_saying(md: &str, word: &str) -> String {
    std::panic::catch_unwind(|| {
        let pages = runs(md, &beside());
        let says = |run: &&Line| run.text.contains(word);
        let (page, y) = pages
            .iter()
            .find_map(|page| page.iter().find(says).map(|run| (page, run.y)))
            .unwrap();
        let mut line: Vec<&Line> = page.iter().filter(|run| (run.y - y).abs() < 7.0).collect();
        line.sort_by(|a, b| a.x.total_cmp(&b.x));
        let said: String = line.iter().map(|run| run.text.as_str()).collect();
        said.replace('\u{a0}', " ").trim().to_string()
    })
    .unwrap_or_else(|_| "no PDF".to_string())
}

/// Fails with everything that is wrong, one to a line.
fn none_of(wrong: &[String]) {
    assert!(
        wrong.is_empty(),
        "{} wrong\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// Phase 23's gate (1). Every call, and after it each of the three characters Typst
/// would read on into, however the author writes it.
#[test]
fn each_of_the_three_reads_as_written_after_every_call() {
    // What the author writes, the Typst it becomes, and what it prints. In two of them
    // the full stop and its letter are two events, and the names are fields that some
    // call has.
    let three = [
        (";", r"\;", ";"),
        (r"\;", r"\;", ";"),
        ("&#59;", r"\;", ";"),
        ("(note)", r"\(note)", "(note)"),
        ("()", r"\()", "()"),
        (r"\(note)", r"\(note)", "(note)"),
        ("&#40;note)", r"\(note)", "(note)"),
        (".md", r"\.md", ".md"),
        (r"\.md", r"\.md", ".md"),
        ("&#46;md", r"\.md", ".md"),
        (".&#109;d", r"\.md", ".md"),
        (".&eacute;t", r"\.ét", ".ét"),
        (".中", r"\.中", ".中"),
        (".℘", r"\.℘", ".℘"),
        (".if", r"\.if", ".if"),
        (".body", r"\.body", ".body"),
        (".text", r"\.text", ".text"),
        (".dest", r"\.dest", ".dest"),
        (".target", r"\.target", ".target"),
    ];
    let (mut wrong, mut documents) = (Vec::new(), 0);
    for (lead, (form, typst, words)) in every_call() {
        for (after, escaped, read) in three {
            if after.starts_with('(') && takes_a_bracket(form) {
                continue;
            }
            documents += 1;
            let md = sentence(&format!("{lead}{form}{after}"));
            let source = source(&md);
            if !source.contains(&format!("\n{lead}{typst}{escaped} end.\n")) {
                wrong.push(format!("the source of {lead}{form}{after}: {source}"));
            }
            // Typst takes the space before a note away.
            let lead = if form == "[^n]" { "One" } else { lead };
            let line = line_saying(&md, "end");
            if line != format!("{lead}{words}{read} end.") {
                wrong.push(format!("the page of {lead}{form}{after}: {line}"));
            }
        }
    }
    none_of(&wrong);
    assert_eq!(documents, 351);
}

/// Phase 23's gate (2). What was right before the phase is the same bytes after it: what
/// else may follow a call, and the three after what is no call.
///
/// The Typst here is what the emitter wrote before the phase, and this test passes on
/// that emitter. A `\` too many changes no word on a page, so only the source can tell.
#[test]
fn what_was_right_before_keeps_its_bytes() {
    let mut wrong = Vec::new();
    let mut check = |text: String, want: String| {
        let source = source(&sentence(&text));
        if !source.contains(&format!("\n{want} end.\n")) {
            wrong.push(format!("{text:?} is not {want:?}: {source}"));
        }
    };

    // What Typst is handed exactly as the author wrote it.
    let same = [
        "",
        ".",
        ". A",
        ".\nA",
        ".5",
        ".5a",
        "..",
        "..a",
        ".)",
        ".\"q\"",
        ".\u{301}",
        " ;",
        " (note)",
        " .md",
        "\n;",
        "\n(note)",
        "\n.md",
        "\\\n;",
        "\\\n(note)",
        "\\\n.md",
        "\u{a0}(note)",
        ",(note)",
        ");",
        "\\](note)",
        ",;",
        ":.md",
        "\\[",
        ":",
        ",",
        "!",
        "\"",
        "'",
        "\\~",
        "{",
        "\\*",
        "\\_",
        "\\\\",
        "\\`",
        "%",
        "?",
        "|",
        "^",
        "1",
        "a",
    ];
    // What is escaped or translated, as it is anywhere else.
    let translated = [
        ("..&eacute;t", "..ét"),
        (", a.&eacute;t", ", a.ét"),
        ("._x", r".\_x"),
        (".**x**", ".#strong[x]"),
        (".`x`", r#".#raw("x")"#),
        (".[x](u)", r#".#link("u")[x]"#),
        ("[(note)](u)", r#"#link("u")[(note)]"#),
        ("[.md](u)", r#"#link("u")[.md]"#),
        ("-", r"\-"),
        ("--", r"\-\-"),
        ("$", r"\$"),
        ("=", r"\="),
        ("+", r"\+"),
        ("/", r"\/"),
        ("//", r"\/\/"),
        ("@", r"\@"),
        ("#", r"\#"),
        ("&amp;", "&"),
        ("&lt;", r"\<"),
    ];
    for (lead, (form, typst, _)) in every_call() {
        for (after, want) in same.map(|same| (same, same)).into_iter().chain(translated) {
            if after.starts_with('[') && takes_a_bracket(form) {
                continue;
            }
            check(
                format!("{lead}{form}{after}"),
                format!("{lead}{typst}{want}"),
            );
        }
    }

    // A formula, an address with no brackets, a key in prose, a note cited for the first
    // time, and text that ends as a call does, its bracket typed or an entity.
    for (text, typst) in [
        ("$x$", "$x$"),
        ("https://a.example", r"https:\/\/a.example"),
        ("@k1", r"\@k1"),
        ("[^m]", "#footnote[M.]<fn-2>"),
        (r"two\]", r"two\]"),
        ("two&#93;", r"two\]"),
        ("two)", "two)"),
        ("two&#41;", "two)"),
        (r"two\\\]", r"two\\\]"),
        ("\"two&#34;)", "\"two\")"),
    ] {
        for (after, want) in [
            (";", ";"),
            (r"\;", ";"),
            ("&#59;", ";"),
            ("(note)", "(note)"),
            (r"\(note)", "(note)"),
            ("&#40;note)", "(note)"),
            (".md", ".md"),
            (r"\.md", ".md"),
            ("&#46;md", ".md"),
            (".&eacute;t", ".ét"),
        ] {
            if after == "(note)" && takes_a_bracket(text) {
                continue;
            }
            check(format!("One {text}{after}"), format!("One {typst}{want}"));
        }
    }
    none_of(&wrong);
}

/// The three as gate (3) and gate (5) write them: what the author writes, the Typst
/// straight after a call, and what it prints. In the last the letter is a later event.
const AFTER: [(&str, &str, &str); 4] = [
    (";", r"\;", ";"),
    ("(note)", r"\(note)", "(note)"),
    (".body", r"\.body", ".body"),
    (".&eacute;t", r"\.ét", ".ét"),
];

/// Phase 23's gate (3), the places. A call and what follows it, everywhere text can
/// stand, each with what else its line holds before it and after it.
#[test]
fn text_after_a_call_reads_as_written_in_every_place() {
    let places = [
        ("a heading", "# A @", "A ", ""),
        ("a head cell", "| @ | b |\n|---|---|\n| c | d |", "", "b"),
        ("a cell", "| a | b |\n|---|---|\n| c | @ |", "c", ""),
        ("a bullet", "- @", "•", ""),
        ("a numbered item", "1. c\n2. @", "2.", ""),
        ("a loose item", "- c\n\n- @", "•", ""),
        ("a task", "- [x] c\n- [ ] @", "", ""),
        ("a quote", "> @", "", ""),
        ("a note", "c[^q]\n\n[^q]: @", "1", ""),
        ("an image's caption", "![x](a.svg)\n\n: @", "Figure 1. ", ""),
        (
            "a table's caption",
            "| a |\n|---|\n| b |\n\n: @",
            "Table 1. ",
            "",
        ),
        (
            "a group's caption",
            ":::\n\n![x](a.svg)\n\n![x](a.svg)\n\n: @\n\n:::",
            "Figure 1. ",
            "",
        ),
        (
            "a caption with a name",
            "![x](a.svg)\n\n: @ {#fig:b}",
            "Figure 1. ",
            "",
        ),
        ("a link's text", "[@](https://a.example)", "", ""),
        ("the abstract", "::: abstract\n\n@\n\n:::\n\nT.", "", ""),
        ("slanted text", "*c @*", "c ", ""),
        ("bold text", "**@**", "", ""),
        ("struck text", "~~@~~", "", ""),
    ];
    let mut wrong = Vec::new();
    for (place, shape, left, right) in places {
        let (form, typst) = if place == "bold text" {
            ("*two*", "#emph[two]")
        } else {
            ("**two**", "#strong[two]")
        };
        for (after, escaped, read) in AFTER {
            let md = format!("{}\n", shape.replace('@', &format!("{form}{after} end")));
            let source = source(&md);
            if !source.contains(&format!("{typst}{escaped} end")) {
                wrong.push(format!("the source of {place}, {after}: {source}"));
            }
            let line = line_saying(&md, "end");
            if line != format!("{left}two{read} end{right}") {
                wrong.push(format!("the page of {place}, {after}: {line}"));
            }
        }
    }
    none_of(&wrong);
}

/// Phase 23's gate (3), the starts. A place with a buffer of its own begins with nothing
/// before it, although a call ended what came before the place.
///
/// The source alone, for the reason [`what_was_right_before_keeps_its_bytes`] gives.
#[test]
fn the_start_of_a_buffer_is_never_straight_after_a_call() {
    let places = [
        ("| **c** | @ |\n|---|---|\n| a | b |", "[#strong[c]], [@]"),
        ("| a | b |\n|---|---|\n| **c** | @ |", "[#strong[c]], [@]"),
        (
            "| a | **c** |\n|---|---|\n| @ | b |",
            "[#strong[c]]),\n  [@], [b],",
        ),
        (
            "| a | b |\n|---|---|\n| a | **c** |\n| @ | b |",
            "[#strong[c]],\n  [@], [b],",
        ),
        ("- **c**\n- @", "- #strong[c]\n- @\n"),
        ("- **c**\n\n- @", "- #strong[c]\n\n- @\n"),
        ("1. **c**\n2. @", "1. #strong[c]\n2. @\n"),
        ("- [x] **c**\n- [ ] @", "body: [\n  @\n]"),
        ("- **c**\n  - @", "- #strong[c]\n  - @\n"),
        ("**c**\n\n> @", "[\n  @\n]"),
        ("**c**[^q]\n\n[^q]: @", "#strong[c]#footnote[@]"),
        ("| a |\n|---|\n| **c** |\n\n: @", "caption: [@]"),
        ("**c**[@](u)", r#"#strong[c]#link("u")[@]"#),
        ("**c**_@_", "#strong[c]#emph[@]"),
        ("**c**~~@~~", "#strong[c]#strike[@]"),
    ];
    let (mut wrong, mut documents) = (Vec::new(), 0);
    for (shape, typst) in places {
        for (after, _, read) in AFTER {
            documents += 1;
            let source = source(&format!("{}\n", shape.replace('@', after)));
            if !source.contains(&typst.replace('@', read)) {
                wrong.push(format!("{shape:?}, {after}: {source}"));
            }
        }
    }
    none_of(&wrong);
    assert_eq!(documents, 60);
}

/// Phase 23's gate (4), a caption that ends in a name. The group is stripped from the
/// buffer as its own escaped form, so what stands before it may not change it.
#[test]
fn a_caption_keeps_its_name_and_its_words_after_a_call() {
    let mut wrong = Vec::new();
    for (caption, name, typst, read) in [
        ("**two**{#fig.b}", "fig.b", "#strong[two]", "two"),
        ("**two**. {#fig:b}", "fig:b", "#strong[two].", "two."),
        ("**two**.{#fig:b}", "fig:b", "#strong[two].", "two."),
        ("**two**; {#fig:b}", "fig:b", r"#strong[two]\;", "two;"),
        (
            "**two**(note){#fig:b}",
            "fig:b",
            r"#strong[two]\(note)",
            "two(note)",
        ),
        ("**two**.md{#fig:b}", "fig:b", r"#strong[two]\.md", "two.md"),
        (
            "**two**.&eacute;{#fig:b}",
            "fig:b",
            r"#strong[two]\.é",
            "two.é",
        ),
    ] {
        let md = format!("![x](a.svg)\n\n: A {caption}\n\nSee [](#{name}) too.\n");
        let source = source(&md);
        if !source.contains(&format!("caption: [A {typst}]) <{name}>\n")) {
            wrong.push(format!("the source of {caption}: {source}"));
        }
        for (word, want) in [
            ("two", format!("Figure 1. A {read}")),
            ("See", "See Figure 1 too.".to_string()),
        ] {
            let line = line_saying(&md, word);
            if line != want {
                wrong.push(format!("the page of {caption}: {line}"));
            }
        }
    }
    none_of(&wrong);
}

/// Phase 23's gate (4), the rest: where a call and the text around it meet and the rule
/// has to stop, and the two places that never see it, code and keywords.
#[test]
fn the_seams_between_a_call_and_the_text_around_it() {
    let mut wrong = Vec::new();
    for (text, typst, read) in [
        // A full stop that ends a piece, and then no text: no `\`, or one too late.
        (
            "[x **two**.](u)word",
            r#"#link("u")[x #strong[two].]word"#,
            "x two.word",
        ),
        ("**two**.*word*", "#strong[two].#emph[word]", "two.word"),
        (
            "**two**.![x](a.svg)word",
            r#"#strong[two].#box(image("a.svg", alt: "x"))word"#,
            "two.word",
        ),
        ("**two**.$x$word", "#strong[two].$x$word", "two.𝑥word"),
        (
            "**two**.[^m]word",
            "#strong[two].#footnote[M.]<fn-2>word",
            "two.2word",
        ),
        // One `\`, and what comes after it is text again.
        (
            "**two**.&eacute;.word; (a)",
            r"#strong[two]\.é.word; (a)",
            "two.é.word; (a)",
        ),
        // Bytes that look like the end of a call, and are what the code says.
        ("`a](b);c.d`", r#"#raw("a](b);c.d")"#, "a](b);c.d"),
        // The `;` between two citations, which used to be lost and leave one group.
        (
            "[@k1];[@k2]",
            r#"#cite(label("k1"))\;#cite(label("k2"))"#,
            "[1];[2]",
        ),
    ] {
        let md = sentence(text);
        let source = source(&md);
        if !source.contains(&format!("\n{typst} end.\n")) {
            wrong.push(format!("the source of {text}: {source}"));
        }
        let line = line_saying(&md, "end");
        if line != format!("{read} end.") {
            wrong.push(format!("the page of {text}: {line}"));
        }
    }
    none_of(&wrong);

    let listed = |terms: &str| format!("::: keywords\n\n{terms}\n\n:::\n\nT.\n");
    let source = source(&listed("alpha; beta (note); .md; (x)"));
    let terms = "#keywords(([alpha], [beta (note)], [.md], [(x)]))\n";
    assert!(source.contains(terms), "{source}");
    let refused = md_to_typst(&listed("**two**; beta"), &[]).unwrap_err();
    assert!(
        refused.to_string().contains("emphasis inside keywords"),
        "{refused}"
    );
}

/// Phase 23's gate (5). A title in all five looks, in each place a look sets it: the
/// heading, and in a document in chapters the contents page and the line at the top of a
/// later page. **Each is asked for by itself**, because a count of all three would pass
/// with one of them missing and another there twice.
#[test]
fn a_title_reads_as_written_in_every_place_it_is_set() {
    let mut wrong = Vec::new();
    for look in frontmatter::Template::ALL {
        let name = look.name();
        let contents = if look.in_chapters() {
            "contents: 1\n"
        } else {
            ""
        };
        for (after, escaped, read) in AFTER {
            let md = format!(
                "---\ntemplate: {name}\nheadings: 1\n{contents}---\n\n\
                 # A **two**{after} `b`{after} end\n\n{}\n",
                long(14)
            );
            let source = source(&md);
            let heading = format!("\n= A #strong[two]{escaped} #raw(\"b\"){escaped} end\n");
            if !source.contains(&heading) {
                wrong.push(format!("the source in {name}, {after}: {source}"));
            }

            let title = format!("A two{read} b{read} end");
            let set = std::panic::catch_unwind(|| title_places(&md, name, look.in_chapters()));
            let want = if look.in_chapters() {
                let top = chapter_head(name, "Chapter 1", &title);
                [vec![title.clone()], vec![title], vec![top]]
            } else {
                [vec![format!("1{title}")], vec![], vec![]]
            };
            match set {
                Ok(set) if set == want => {}
                Ok(set) => wrong.push(format!("{name}, {after}: {set:?}")),
                Err(_) => wrong.push(format!("{name}, {after}: no PDF")),
            }
        }
    }
    none_of(&wrong);
}

/// Where a document of one heading and nothing else but text sets that heading's title:
/// the heading, the contents page, and the head of the page after the one it opens.
fn title_places(md: &str, look: &str, in_chapters: bool) -> [Vec<String>; 3] {
    let plain = |text: &str| text.replace('\u{a0}', " ").trim().to_string();
    let pages = pages(md, &[]);
    // The text is one sentence over and over, and no line of it says *two*.
    let heading = |page: &[Line]| {
        let lines = page.iter().filter(|line| line.y >= TOP || !in_chapters);
        let titled = lines.filter(|line| line.text.contains("two"));
        titled.map(|line| plain(&line.text)).collect()
    };
    if !in_chapters {
        return [heading(&pages[0]), vec![], vec![]];
    }
    assert_eq!(first(&pages[0]), "Contents", "{look}: the contents page");
    let listed = entries(&marks(md, &[])[0]);
    [
        heading(&pages[1]),
        listed.iter().map(|line| plain(&line.title)).collect(),
        head(&pages[2]).into_iter().map(plain).collect(),
    ]
}

// ---- Phase 24, a note or a line break inside a heading ----

/// One test for each look, so that they run side by side.
macro_rules! in_every_look {
    ($held:ident: $($name:ident $look:ident,)*) => {$(
        #[test]
        fn $name() {
            $held($look);
        }
    )*};
}

/// What fills the pages of these documents, a page with two of it or fewer: images, which
/// cost a compile next to nothing where text enough for a page does.
const FILLING: &str = "![x](tall.svg)\n\n![x](tall.svg)";

/// The images these documents name: one as high as a page or a column has room for, one
/// of which three or four do, and a small square.
fn tall() -> Vec<Asset> {
    let drawing = |name: &str, height: usize| {
        Asset {
        path: name.into(),
        bytes: format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="80" height="{height}"><rect width="80" height="{height}"/></svg>"#
        )
        .into_bytes(),
    }
    };
    vec![
        drawing("tall.svg", 740),
        drawing("row.svg", 240),
        drawing("a.svg", 20),
    ]
}

/// A document under one look that numbers two levels of headings and, in chapters, has a
/// contents page.
fn numbered(look: Look, columns: u8, text: &str) -> String {
    counted(look, columns, Counted::Two, text)
}

/// Which of a document's headings carry a number.
#[derive(Debug, Clone, Copy)]
enum Counted {
    Two,
    One,
    /// None does, and every one is counted, because the figures ask for it.
    Silently,
}

/// The same document, with the headings numbered as asked.
fn counted(look: Look, columns: u8, headings: Counted, text: &str) -> String {
    let keys = match headings {
        Counted::Two => "headings: 2\n",
        Counted::One => "headings: 1\n",
        Counted::Silently => "headings: plain\nfigures: sectioned\n",
    };
    let contents = if in_chapters(look) {
        "contents: 3\n"
    } else {
        ""
    };
    format!(
        "---\ntemplate: {}\ncolumns: {columns}\n{keys}{contents}---\n\n{text}\n",
        look.0
    )
}

/// The words without the spaces around them, and with no space that does not break.
fn plain(text: &str) -> String {
    text.replace('\u{a0}', " ").trim().to_string()
}

/// What a document of one title says, each place by itself: the lines of the heading, the
/// lines of the contents page, and the head of the page after the one the heading stands
/// on. Then every line that says a note or cites one in the text.
struct Said {
    heading: Vec<String>,
    /// Where each line of the heading begins, a list's bullet passed over.
    edges: Vec<f64>,
    contents: Vec<String>,
    top: Vec<String>,
    notes: Vec<String>,
}

fn said(md: &str, look: Look) -> Said {
    let chapters = in_chapters(look);
    // One compile for the lines and the marks of every page.
    let read = |frame: &Frame| (lines_of(frame_runs(frame)), joined(frame_marks(frame)));
    let (pages, marks): (Vec<_>, Vec<_>) = each_page(md, &tall(), read).into_iter().unzip();
    let saying = |page: &[Line], top: f64, those: &[&str]| -> Vec<String> {
        page.iter()
            .filter(|line| line.y >= top && those.iter().any(|word| line.text.contains(word)))
            .map(|line| plain(&line.text))
            .collect()
    };
    // Nothing else in these documents says one of these words.
    let title = ["One", "two", "three", "Title", "second", "third"];
    let opens = usize::from(chapters);
    let edges = pages[opens]
        .iter()
        .filter(|line| title.iter().any(|word| line.text.contains(word)))
        .map(|line| {
            let on = |mark: &&Mark| mark.words.is_some() && (mark.y - line.y).abs() < 0.5;
            let words = marks[opens].iter().filter(on);
            let edge = words
                .filter(|mark| self::words(mark) != "•")
                .map(|mark| mark.left);
            edge.fold(f64::INFINITY, f64::min)
        })
        .collect();
    let notes = pages
        .iter()
        .flat_map(|page| saying(page, 0.0, &["Note.", "Other.", "Text"]))
        .collect();
    // Under the first note of a page stand the other notes and the page's number.
    for page in &pages {
        let under = page
            .iter()
            .skip_while(|line| !line.text.contains("Note."))
            .filter(|line| !line.text.contains("Note.") && !line.text.contains("Other."));
        for line in under {
            assert!(line.text.trim().parse::<usize>().is_ok(), "{line:?}");
        }
    }
    if !chapters {
        return Said {
            heading: saying(&pages[0], 0.0, &title),
            edges,
            contents: vec![],
            top: vec![],
            notes,
        };
    }
    let listed = entries(&marks[0]);
    Said {
        heading: saying(&pages[1], TOP, &title),
        edges,
        contents: listed.iter().map(|line| plain(&line.title)).collect(),
        top: head(&pages[2]).into_iter().map(plain).collect(),
        notes,
    }
}

/// One heading under test.
struct Titled {
    /// What the author writes, and the words of the heading in Typst.
    md: String,
    typst: String,
    level: usize,
    /// The lines it prints, and the one line of the two other places.
    lines: Vec<String>,
    once: String,
    /// What stands at the foot and in the text.
    notes: Vec<&'static str>,
    /// What the line begins with inside a list or a quote, where a `#` opens no chapter
    /// and has its number before it in every look.
    held: Option<&'static str>,
}

/// The source and all three places, each asked for by itself. A heading without a number
/// is asked for its edge as well, which is Phase 25's gate (4).
fn check_title(look: Look, headings: Counted, title: &Titled, wrong: &mut Vec<String>) {
    let (name, chapters) = (look.0, in_chapters(look));
    let first = if title.level == 2 { "# First\n\n" } else { "" };
    let mut text = format!("{first}{}", title.md);
    for (cited, note) in [("[^n]", "[^n]: Note."), ("[^m]", "[^m]: Other.")] {
        if title.md.contains(cited) {
            text.push_str(&format!("\n\n{note}"));
        }
    }
    if chapters {
        // The words keep the heading on its page, which an image this high would take to
        // the next one with it.
        text.push_str(&format!("\n\nBody.\n\n{FILLING}"));
    }
    let md = counted(look, 1, headings, &text);
    let what = format!("{name}, {headings:?}, {:?}", title.md);

    let (source, marks) = (source(&md), "=".repeat(title.level));
    if !source.contains(&format!("{marks} {}\n", title.typst)) {
        wrong.push(format!("{what}: the source: {source}"));
    }

    let Ok(said) = std::panic::catch_unwind(|| said(&md, look)) else {
        wrong.push(format!("{what}: no PDF"));
        return;
    };
    let has_number = match headings {
        Counted::Two => true,
        Counted::One => title.level == 1,
        Counted::Silently => false,
    };
    let number = match (title.held, title.level, chapters) {
        (held, _, _) if !has_number => held.unwrap_or("").trim_end_matches('1'),
        (Some(mark), _, _) => mark,
        (_, 2, _) => "1.1",
        (_, _, true) => "",
        (_, _, false) => "1",
    };
    let mut lines = title.lines.clone();
    lines[0].insert_str(0, number);
    if said.heading != lines {
        wrong.push(format!(
            "{what}: the heading: {:?}, not {lines:?}",
            said.heading
        ));
    }
    if !has_number {
        let edges = edges(look);
        let edge = match title.held {
            None => edges.text,
            Some("•1") => edges.list,
            Some(_) => edges.quote,
        };
        if !said.edges.iter().all(|&found| near(found, edge)) {
            wrong.push(format!("{what}: the edge: {:?}, not {edge}", said.edges));
        }
    }
    if said.notes != title.notes {
        wrong.push(format!("{what}: the notes: {:?}", said.notes));
    }
    if !chapters {
        return;
    }
    let listed = match title.level {
        1 => vec![title.once.clone()],
        _ => vec!["First".to_string(), title.once.clone()],
    };
    if said.contents != listed {
        wrong.push(format!("{what}: the contents page: {:?}", said.contents));
    }
    let top = match (title.held, title.level) {
        (Some(_), _) => vec![],
        (_, 1) => vec![chapter_head(name, "Chapter 1", &title.once)],
        _ => vec![chapter_head(name, "Chapter 1", "First")],
    };
    if said.top != top {
        wrong.push(format!("{what}: the top of a later page: {:?}", said.top));
    }
}

/// The documents of Phase 24's gate (1), which Phase 25's (4) sets again.
fn titles_with_a_note() -> Vec<Titled> {
    const NOTE: &str = "#footnote[Note.]<fn-1>";
    const AGAIN: &str = "#footnote(<fn-1>)";
    // The number the author typed, and the heading after it; that in Typst, with `@` for
    // the first citation, `%` for one more of the same note and `+` for another's first;
    // the text under it; what the heading prints, where a note's number is a digit on the
    // line; and what the two other places do.
    let shapes = [
        ("", "One[^n] two", "One@ two", "", "One1 two", "One two"),
        ("", "[^n]One two", "@One two", "", "1One two", "One two"),
        ("", "One[^n][^m]", "One@+", "", "One12", "One"),
        ("", "One[^n]", "One@", "Text[^n].", "One1", "One"),
        (
            "",
            "One[^n] two[^n] three",
            "One@ two% three",
            "",
            "One1 two1 three",
            "One two three",
        ),
        ("1. ", "One[^n] two", "One@ two", "", "One1 two", "One two"),
        ("2026. ", "One[^n]", "One@", "Text[^n].", "One1", "One"),
    ];
    let typst = |words: &str| {
        words
            .replace('@', NOTE)
            .replace('%', AGAIN)
            .replace('+', "#footnote[Other.]<fn-2>")
    };
    let mut titles = Vec::new();
    for (number, words, shape, text, printed, once) in shapes {
        let mut notes = vec!["1Note."];
        if words.contains("[^m]") {
            notes.push("2Other.");
        }
        if !text.is_empty() {
            notes.insert(0, "Text1.");
        }
        let escaped = number.replace('.', r"\.");
        // Plain, all of it bold but the number, and its first and last word as code.
        let code = |words: &str, left: &str, right: &str| {
            words
                .replace("One", &format!("{left}One{right}"))
                .replace("two", &format!("{left}two{right}"))
        };
        for (md, set) in [
            (words.to_string(), typst(shape)),
            (format!("**{words}**"), format!("#strong[{}]", typst(shape))),
            (code(words, "`", "`"), code(&typst(shape), "#raw(\"", "\")")),
        ] {
            let title = |lead: &str, rest: &str, held| Titled {
                md: format!("{lead}# {number}{md}\n{rest}{text}"),
                typst: format!("#[{escaped}{set}]"),
                level: 1,
                lines: vec![format!("{number}{printed}")],
                once: format!("{number}{once}"),
                notes: notes.clone(),
                held,
            };
            titles.push(title("", "\n", None));
            titles.push(title("- ", "\n  ", Some("•1")));
            titles.push(title("> ", ">\n> ", Some("1")));
        }
    }
    titles
}

/// Every one of these titles, in one look, with the headings numbered as asked.
fn every_title_holds(look: Look, headings: Counted, titles: &[Titled]) {
    let mut wrong = Vec::new();
    for title in titles {
        check_title(look, headings, title, &mut wrong);
    }
    none_of(&wrong);
}

/// Phase 24's gate (1). A note keeps its place in a heading that stays one line, a note
/// cited twice has one number, and its text stands once, at the foot.
fn a_note_keeps_its_place_in_a_heading(look: Look) {
    every_title_holds(look, Counted::Two, &titles_with_a_note());
}

in_every_look! {
    a_note_keeps_its_place_in_a_heading:
    a_note_keeps_its_place_in_a_heading_in_the_article ARTICLE,
    a_note_keeps_its_place_in_a_heading_in_the_press_release PRESS_RELEASE,
    a_note_keeps_its_place_in_a_heading_in_the_book BOOK,
    a_note_keeps_its_place_in_a_heading_in_the_novel NOVEL,
    a_note_keeps_its_place_in_a_heading_in_the_thesis THESIS,
}

/// The documents of the rest of that gate. A first citation ends in its label, so only one
/// more of the same note needs the `\`.
fn titles_with_text_after_a_note() -> Vec<Titled> {
    let mut titles = Vec::new();
    for (after, typst, read) in [
        (r"\(two)", "(two)", "(two)"),
        ("; two", "; two", "; two"),
        (".md two", ".md two", ".md two"),
    ] {
        titles.push(Titled {
            md: format!("# One[^n]{after}"),
            typst: format!("#[One#footnote[Note.]<fn-1>{typst}]"),
            level: 1,
            lines: vec![format!("One1{read}")],
            once: format!("One{read}"),
            notes: vec!["1Note."],
            held: None,
        });
        titles.push(Titled {
            md: format!("# One[^n] three[^n]{after}"),
            typst: format!(r"#[One#footnote[Note.]<fn-1> three#footnote(<fn-1>)\{typst}]"),
            level: 1,
            lines: vec![format!("One1 three1{read}")],
            once: format!("One three{read}"),
            notes: vec!["1Note."],
            held: None,
        });
    }
    titles
}

/// Phase 24's gate (1), the rest. Straight after a note in a heading the three characters
/// Typst would read on into print as written.
fn text_after_a_note_in_a_heading_reads_as_written(look: Look) {
    every_title_holds(look, Counted::Two, &titles_with_text_after_a_note());
}

in_every_look! {
    text_after_a_note_in_a_heading_reads_as_written:
    text_after_a_note_in_a_heading_reads_as_written_in_the_article ARTICLE,
    text_after_a_note_in_a_heading_reads_as_written_in_the_press_release PRESS_RELEASE,
    text_after_a_note_in_a_heading_reads_as_written_in_the_book BOOK,
    text_after_a_note_in_a_heading_reads_as_written_in_the_novel NOVEL,
    text_after_a_note_in_a_heading_reads_as_written_in_the_thesis THESIS,
}

/// The documents of Phase 24's gate (2), which Phase 25's (4) sets again.
fn titles_with_a_line_break() -> Vec<Titled> {
    let image = r#"#box(image("a.svg", alt: "x"))"#;
    // What the author writes and the Typst it becomes, with `@` for the break; the words
    // before it and after it as they print; and the one line of the two other places.
    let shapes = [
        (
            "Title@second line",
            "Title@second line",
            "Title",
            "second line",
            "",
        ),
        (
            "Title[^n]@second[^m] line",
            "Title#footnote[Note.]<fn-1>@second#footnote[Other.]<fn-2> line",
            "Title1",
            "second2 line",
            "Title second line",
        ),
        (
            "Title@12. second",
            r"Title@12\. second",
            "Title",
            "12. second",
            "",
        ),
        (
            "Title@(second) line",
            "Title@(second) line",
            "Title",
            "(second) line",
            "",
        ),
        (
            r"2026\. Title@second line",
            r"2026\. Title@second line",
            "2026. Title",
            "second line",
            "",
        ),
        (
            "Title ![x](a.svg)@second line",
            &format!("Title {image}@second line"),
            "Title",
            "second line",
            "Title  second line",
        ),
        (
            "**Title@second** line",
            "#strong[Title@second] line",
            "Title",
            "second line",
            "",
        ),
    ];
    let mut titles = Vec::new();
    for (md, typst, before, after, once) in shapes {
        let once = match once {
            "" => format!("{before} {after}"),
            once => once.to_string(),
        };
        let notes = if md.contains("[^n]") {
            vec!["1Note.", "2Other."]
        } else {
            vec![]
        };
        for (level, under) in [(1, "==="), (2, "---")] {
            for (typed, set, hard) in [
                ("\n", "\n", false),
                ("\\\n", "\\\n", true),
                ("  \n", "\\\n", true),
            ] {
                let lines = if hard {
                    vec![before.to_string(), after.to_string()]
                } else if md.contains("![") {
                    // The space on each side of the image, which has no words.
                    vec![once.clone()]
                } else {
                    vec![format!("{before} {after}")]
                };
                titles.push(Titled {
                    md: format!("{}\n{under}", md.replace('@', typed)),
                    typst: format!("#[{}]", typst.replace('@', set)),
                    level,
                    lines,
                    once: once.clone(),
                    notes: notes.clone(),
                    held: None,
                });
            }
        }
    }
    for (md, typst, lines) in [
        (
            "Title\nsecond\\\nthird\n===",
            "#[Title\nsecond\\\nthird]",
            vec!["Title second", "third"],
        ),
        (
            "Title\\\nsecond\\\nthird\n===",
            "#[Title\\\nsecond\\\nthird]",
            vec!["Title", "second", "third"],
        ),
    ] {
        titles.push(Titled {
            md: md.to_string(),
            typst: typst.to_string(),
            level: 1,
            lines: lines.into_iter().map(String::from).collect(),
            once: "Title second third".to_string(),
            notes: vec![],
            held: None,
        });
    }
    titles
}

/// Phase 24's gate (2). A plain break is a space and a hard one begins a second line, and
/// on the contents page and at the top of a later page both are a space.
fn a_line_break_in_a_heading_is_a_space_or_a_second_line(look: Look) {
    every_title_holds(look, Counted::Two, &titles_with_a_line_break());
}

in_every_look! {
    a_line_break_in_a_heading_is_a_space_or_a_second_line:
    a_line_break_in_a_heading_is_a_space_or_a_second_line_in_the_article ARTICLE,
    a_line_break_in_a_heading_is_a_space_or_a_second_line_in_the_press_release PRESS_RELEASE,
    a_line_break_in_a_heading_is_a_space_or_a_second_line_in_the_book BOOK,
    a_line_break_in_a_heading_is_a_space_or_a_second_line_in_the_novel NOVEL,
    a_line_break_in_a_heading_is_a_space_or_a_second_line_in_the_thesis THESIS,
}

/// Phase 24's gate (2), the places. The two lines stand on the baselines of the phase's
/// third prediction, and the second begins where a long title's second line does: under
/// the first word, or in a document in chapters as its look sets a chapter's title, and a
/// deeper heading's at the edge of the text.
#[test]
fn a_heading_of_two_lines_stands_at_its_values() {
    for (look, one, two) in [
        (ARTICLE, 79.90, 98.03),
        (PRESS_RELEASE, 92.78, 110.12),
        (BOOK, 137.12, 164.29),
        (NOVEL, 219.18, 246.88),
        (THESIS, 189.95, 218.17),
    ] {
        two_lines_stand_at_their_values(look, one, two, "headings: 2\n");
    }
}

/// One look under these keys, with the baselines of a `#` heading's two lines.
fn two_lines_stand_at_their_values(look: Look, one: f64, two: f64, keys: &str) {
    let long = "words that run on ".repeat(8);
    let name = look.0;
    let keys = format!("---\ntemplate: {name}\n{keys}---\n\n");
    for (level, under) in [("#", "==="), ("##", "---")] {
        let what = format!("{name}, {level}");
        let broken = marks(
            &format!("{keys}Title\\\nsecond line\n{under}\n\nBody.\n"),
            &[],
        );
        let first = &broken[0][at(&broken[0], "Title", &what)];
        let second = &broken[0][at(&broken[0], "second line", &what)];
        if level == "#" {
            assert!(
                (first.y - one).abs() < 0.01 && (second.y - two).abs() < 0.01,
                "{what}: {} and {}",
                first.y,
                second.y
            );
        }

        let wrapped = marks(&format!("{keys}{level} {long}\n\nBody.\n"), &[]);
        let mut lines = wrapped[0]
            .iter()
            .filter(|mark| words(mark).contains("words that run"));
        let (_, under) = (lines.next().unwrap(), lines.next().unwrap());
        let edge: fn(&Mark) -> f64 = match (name, level) {
            ("novel", "#") => |mark| (mark.left + mark.right) / 2.0,
            ("thesis", "#") => |mark| mark.right,
            _ => |mark| mark.left,
        };
        assert!(
            agree(edge(second), edge(under)),
            "{what}: {second:#?} and a long title's {under:#?}"
        );
        if !in_chapters(look) {
            assert!(agree(second.left, first.left), "{what}: {second:#?}");
        } else if level == "##" {
            assert!(near(second.left, LEFT), "{what}: {second:#?}");
        }
    }
}

/// The five constructs a caption stands under, with `@` for the caption's line, and the
/// name each of them can have.
const CAPTIONED: [(&str, &str, &str); 5] = [
    ("![x](a.svg)\n\n: @", "fig:x", "Figure"),
    ("| a | b |\n|---|---|\n| c | d |\n\n: @", "tbl:x", "Table"),
    ("```\ncode\n```\n\n: @", "lst:x", "Listing"),
    (
        "```mermaid\nflowchart TB\n  A --> B\n```\n\n: @",
        "fig:x",
        "Figure",
    ),
    (
        ":::\n\n![x](a.svg)\n\n![x](a.svg)\n\n: @\n\n:::",
        "fig:x",
        "Figure",
    ),
];

/// One caption under every construct and in every look: its words in Typst, and what the
/// caption and a reference to it print.
fn check_caption(caption: &str, typst: &str, read: &str, wrong: &mut Vec<String>) {
    for (shape, name, kind) in CAPTIONED {
        let caption = caption.replace("NAME", &format!("{{#{name}}}"));
        for look in EVERY_LOOK {
            let what = format!("{}, {caption:?} on {shape:?}", look.0);
            let document = shape.replace('@', &caption);
            let md = format!(
                "---\ntemplate: {}\n---\n\n{document}\n\nSee [](#{name}) too.\n",
                look.0
            );
            let source = source(&md);
            if !source.contains(&format!("caption: [{typst}]")) {
                wrong.push(format!("{what}: the source: {source}"));
            }
            let line = line_saying(&md, "caption");
            if !(line.starts_with(&format!("{kind} 1")) && line.ends_with(read)) {
                wrong.push(format!("{what}: the caption: {line}"));
            }
            let line = line_saying(&md, "See");
            if line != format!("See {kind} 1 too.") {
                wrong.push(format!("{what}: the reference: {line}"));
            }
        }
    }
}

/// Phase 24's gate (3). A hard break with nothing after it but the caption's name is
/// dropped, and so is each of two in a row. The last takes only the break: the `\` before
/// it is the author's own.
#[test]
fn a_break_before_a_captions_name_is_dropped() {
    let mut wrong = Vec::new();
    for caption in [
        "A caption\\\nNAME",
        "A caption  \nNAME",
        "A caption\\\n\\\nNAME",
        "A caption  \n\\\nNAME",
    ] {
        check_caption(caption, "A caption", " A caption", &mut wrong);
    }
    check_caption(
        "A caption\\\\\\\nNAME",
        r"A caption\\",
        r" A caption\",
        &mut wrong,
    );
    none_of(&wrong);
}

/// Phase 24's gate (3), the author's own `\`. It is typed as two and prints one, with the
/// name on its line and on the next. This was right before the phase, and it is here for
/// a rule that drops a `\` too many.
#[test]
fn a_backslash_the_author_typed_before_a_captions_name_prints() {
    let mut wrong = Vec::new();
    for caption in [r"A caption\\ NAME", "A caption\\\\\nNAME"] {
        check_caption(caption, r"A caption\\", r" A caption\", &mut wrong);
    }
    none_of(&wrong);
}

/// Phase 24's gate (4). A `#` in a note costs the document no anchor and has none: each
/// one names a heading of the text and the page that heading stands on.
///
/// Each heading of the text stands on a page of its own, so an anchor paired with the page
/// of the note's heading, or of another one, is a wrong one here.
fn a_heading_in_a_note_costs_no_anchor(look: Look) {
    let filling = [FILLING; 2].join("\n\n");
    let rows = "| ![x](row.svg) | d |\n".repeat(24);
    let assets = tall();
    let after = format!("{filling}\n\n## Secondly\n\n{filling}\n\n# Thirdly\n\nEnd.");
    let wide = "```mermaid\nerDiagram\n    MASTER ||--o{ SECTION : names\n    \
                MASTER ||--o| BIBLIOGRAPHY : names\n    SECTION ||--o{ IMAGE : names\n```";
    // Where the note is cited, and on how many pages its heading stands at the least. One
    // in an abstract or under a diagram may be on none, which is Phase 26's.
    let places = [
        ("the text", format!("# Firstly\n\nClaim[^n].\n\n{after}"), 1),
        ("a heading", format!("# Firstly[^n] so\n\n{after}"), 0),
        (
            "a heading's end and the text",
            format!("# Firstly[^n]\n\nClaim[^n].\n\n{after}"),
            0,
        ),
        (
            "the text twice",
            format!("# Firstly\n\nClaim[^n] and[^n].\n\n{after}"),
            1,
        ),
        (
            "a table's head",
            format!("# Firstly\n\n| a[^n] | b |\n|---|---|\n{rows}\n{after}"),
            4,
        ),
        (
            "the abstract",
            format!("::: abstract\n\nWords[^n].\n\n:::\n\n# Firstly\n\n{after}"),
            0,
        ),
        (
            "a wide diagram",
            format!("# Firstly\n\n{wide}\n\n: Cap[^n].\n\n{after}"),
            0,
        ),
    ];
    let mut documents = Vec::new();
    for (place, text, pages) in &places {
        for note in ["# Inside", "- # Inside", "> # Inside"] {
            let what = format!("{note:?} in {place}");
            documents.push((what, format!("{text}\n\n[^n]: {note}"), *pages));
        }
    }
    let over_a_page = format!("{}\n\n    # Inside\n\n    So.", long(1).repeat(16));
    documents.push((
        "a note of over a page".to_string(),
        format!("{}\n\n[^n]: {over_a_page}", places[0].1),
        1,
    ));
    documents.push((
        "two of them".to_string(),
        format!(
            "# Firstly\n\nClaim[^n].\n\n{filling}\n\nClaim[^m].\n\n{after}\n\n\
             [^n]: {over_a_page}\n\n[^m]: {over_a_page}"
        ),
        2,
    ));
    documents.push((
        "a break in the note's heading".to_string(),
        format!("{}\n\n[^n]: Inside\\\n    too\n    ===", places[0].1),
        1,
    ));

    let mut wrong = Vec::new();
    for columns in [1, 2] {
        for (what, text, times) in &documents {
            let what = format!("{} at {columns}, {what}", look.0);
            let md = numbered(look, columns, text);
            let pages = pages(&md, &assets);
            // The pages whose text says this, without the contents page and the line at
            // the top.
            let on = |word: &str| -> Vec<usize> {
                let top = if in_chapters(look) { TOP } else { 0.0 };
                (0..pages.len())
                    .filter(|&page| !in_chapters(look) || first(&pages[page]) != "Contents")
                    .filter(|&page| {
                        let mut lines = pages[page].iter();
                        lines.any(|line| line.y >= top && line.text.contains(word))
                    })
                    .map(|page| page + 1)
                    .collect()
            };
            let want: Vec<(usize, usize)> = ["Firstly", "Secondly", "Thirdly"]
                .iter()
                .map(|word| {
                    let line = md.lines().position(|line| line.contains(word)).unwrap();
                    (line + 1, on(word)[0])
                })
                .collect();
            let inside = on("Inside");
            assert!(inside.len() >= *times, "{what}: the note is on {inside:?}");
            if text.contains("    # Inside\n\n    So.") {
                let cited = on("Claim")[0];
                assert!(inside[0] > cited, "{what}: a note of one page: {inside:?}");
            }
            assert!(
                want[0].1 < want[1].1 && want[1].1 < want[2].1,
                "{what}: two headings share a page: {want:?}"
            );
            let rendered = md_to_pdf_with_anchors(&md, &assets).unwrap();
            let anchors: Vec<(usize, usize)> = rendered
                .anchors
                .iter()
                .map(|anchor| (anchor.location.line, anchor.page))
                .collect();
            if anchors != want {
                wrong.push(format!("{what}: {anchors:?}, not {want:?}"));
            }

            // In a document in chapters it stands in the note with the next number and is
            // listed, and it opens no page.
            if !in_chapters(look) || !what.ends_with("\"# Inside\" in the text") {
                continue;
            }
            let marks = marks(&md, &assets);
            let listed: Vec<(String, String, usize)> = entries(&marks[0])
                .into_iter()
                .map(|line| (line.number.unwrap().0, line.title, line.page.unwrap().0))
                .collect();
            let lines: Vec<(&str, &str, usize)> = listed
                .iter()
                .map(|(number, title, page)| (number.as_str(), title.as_str(), *page))
                .collect();
            let want = [
                ("1", "Firstly", want[0].1),
                ("2", "Inside", want[0].1),
                ("2.1", "Secondly", want[1].1),
                ("3", "Thirdly", want[2].1),
            ];
            if lines != want {
                wrong.push(format!("{what}: the contents page: {lines:?}"));
            }
            let page = &marks[want[0].2 - 1];
            let (claim, note) = (at(page, "Claim1.", &what), at(page, "Inside", &what));
            if !(page[note].y > page[claim].y && near(page[note].size, 14.0)) {
                wrong.push(format!("{what}: the note's heading: {:?}", page[note]));
            }
        }
    }
    none_of(&wrong);
}

in_every_look! {
    a_heading_in_a_note_costs_no_anchor:
    a_heading_in_a_note_costs_no_anchor_in_the_article ARTICLE,
    a_heading_in_a_note_costs_no_anchor_in_the_press_release PRESS_RELEASE,
    a_heading_in_a_note_costs_no_anchor_in_the_book BOOK,
    a_heading_in_a_note_costs_no_anchor_in_the_novel NOVEL,
    a_heading_in_a_note_costs_no_anchor_in_the_thesis THESIS,
}

/// What a document says to Typst, after the import and the look's own line.
fn body(source: &str) -> &str {
    source.split_once("\")\n\n").unwrap().1
}

/// Phase 24's gate (5). What was right before the phase is the same bytes after it. The
/// Typst here is what the emitter wrote before, and this test passes on that emitter.
///
/// No page is read: the source is compared whole, and in all five looks.
#[test]
fn headings_notes_and_captions_that_were_right_keep_their_source() {
    let note = "\n\n[^n]: Note.";
    let picture = r#"#figure(image("a.svg", alt: "x"), caption: "#;
    let mut wrong = Vec::new();
    for (text, want) in [
        (
            format!("Text[^n].\n\n# One[^n] two{note}"),
            "Text#footnote[Note.]<fn-1>.\n\n= One#footnote(<fn-1>) two".to_string(),
        ),
        ("# One two".into(), "= One two".into()),
        ("# 1. One".into(), "= 1. One".into()),
        (
            "# 1. One **two** `three`".into(),
            r#"= 1. One #strong[two] #raw("three")"#.into(),
        ),
        (r"# Title\".into(), r"= Title\\".into()),
        ("# One [^no] two".into(), r"= One \[^no\] two".into()),
        (
            "![x](a.svg)\n\n: A caption\\\nmore {#fig:x}".into(),
            format!("{picture}[A caption\\\nmore]) <fig:x>"),
        ),
        (
            "![x](a.svg)\n\n: A caption\nmore {#fig:x}".into(),
            format!("{picture}[A caption\nmore]) <fig:x>"),
        ),
        (
            "![x](a.svg)\n\n: A caption\\".into(),
            format!(r"{picture}[A caption\\])"),
        ),
        (
            format!("![x](a.svg)\n\n: A caption[^n] more {{#fig:x}}{note}"),
            format!("{picture}[A caption#footnote[Note.]<fn-1> more]) <fig:x>"),
        ),
        (
            format!("| a | b |\n|---|---|\n| c | d |\n\n: A caption[^n]{note}"),
            "#figure(table(\n  columns: 2,\n  table.header([a], [b]),\n  [c], [d],\n), \
             caption: [A caption#footnote[Note.]<fn-1>])"
                .into(),
        ),
        (
            format!("| a[^n] | b |\n|---|---|\n| c | d[^n] |{note}"),
            "#table(\n  columns: 2,\n  table.header([a#footnote[Note.]<fn-1>], [b]),\n  \
             [c], [d#footnote(<fn-1>)],\n)"
                .into(),
        ),
        (
            format!("- a[^n]\n- b[^n] c{note}"),
            "- a#footnote[Note.]<fn-1>\n- b#footnote(<fn-1>) c".into(),
        ),
        (
            format!("1. a[^n]\n\n2. b{note}"),
            "1. a#footnote[Note.]<fn-1>\n\n2. b".into(),
        ),
        (
            format!("> a[^n] b{note}"),
            "#quote(block: true)[\n  a#footnote[Note.]<fn-1> b\n]".into(),
        ),
        (
            format!("One[^n] two[^n]; three\\\nfour\nfive{note}"),
            "One#footnote[Note.]<fn-1> two#footnote(<fn-1>)\\; three\\\nfour\nfive".into(),
        ),
        (
            "**One\\\ntwo** three\nfour".into(),
            "#strong[One\\\ntwo] three\nfour".into(),
        ),
        ("One\n12. two".into(), "One\n12\\. two".into()),
    ] {
        for look in EVERY_LOOK {
            let source = source(&format!("---\ntemplate: {}\n---\n\n{text}\n", look.0));
            if body(&source) != format!("{want}\n") {
                wrong.push(format!("{}, {text:?}: {}", look.0, body(&source)));
            }
        }
    }
    none_of(&wrong);
}

/// Phase 24's gate (5), the page alone. Three headings that were right gain the block in
/// their source, and no mark on their page moves.
///
/// The page before the phase is compiled here too, from the source the emitter wrote
/// then, which is the one of today without the block.
#[test]
fn a_heading_that_was_right_keeps_its_page() {
    for (text, before) in [
        (
            "# One **two[^n] c** three\n\nBody.\n\n[^n]: Note.",
            "= One #strong[two#footnote[Note.]<fn-1> c] three\n",
        ),
        (
            "# One two[^n]\n\nBody.\n\n[^n]: Note.",
            "= One two#footnote[Note.]<fn-1>\n",
        ),
        (
            "**Title\\\nsecond** line\n===\n\nBody.",
            "= #strong[Title\\\nsecond] line\n",
        ),
    ] {
        for look in EVERY_LOOK {
            let what = format!("{}, {text:?}", look.0);
            let md = format!("---\ntemplate: {}\nheadings: 2\n---\n\n{text}\n", look.0);
            let source = source(&md);
            let (lead, rest) = source.split_once("\n= ").unwrap();
            let after = rest.split_once("\n\nBody.").unwrap().1;
            let old = format!("{lead}\n{before}\nBody.{after}");
            same_pages(
                &compiled(source.clone(), HashMap::new(), frame_marks),
                &compiled(old, HashMap::new(), frame_marks),
                &what,
            );
        }
    }
}

/// Phase 24's gate (5), the bookmarks. Typst writes a heading's plain text after its own
/// number. A break is a space there, and the text of a note runs into the title, which is
/// a known cost. The last is right today, and the one above it has its *1.* back.
#[test]
fn the_bookmark_of_a_heading_with_a_note_or_a_break() {
    for look in EVERY_LOOK {
        for (text, want) in [
            ("# One[^n] two\n\n[^n]: Note.", "OneNote. two"),
            ("Title\nsecond line\n===", "Title second line"),
            ("Title\\\nsecond line\n===", "Title second line"),
            ("# 1. One[^n] two\n\n[^n]: Note.", "1. OneNote. two"),
            ("# 1. One", "1. One"),
        ] {
            let md = numbered(look, 1, text);
            assert_eq!(bookmarks(&md), [want], "{}, {text:?}", look.0);
        }
    }
}

/// The plain text of every heading, which is what the PDF's own bookmarks say.
fn bookmarks(md: &str) -> Vec<String> {
    let (joined, sources) = sections::assemble(md, &[]).unwrap();
    let emitted = emit::emit(&joined, &sources).unwrap();
    let world = TypstWorld::new(emitted.source, HashMap::new()).unwrap();
    let Warned { output, .. } = typst::compile(&world);
    let document = output.unwrap_or_else(|diags| panic!("{}", join(&diags)));
    typst_pdf::pdf(&document, &PdfOptions::default()).unwrap();
    let headings = document.introspector().query(&HeadingElem::ELEM.select());
    headings
        .iter()
        .map(|heading| {
            let heading = heading.to_packed::<HeadingElem>().unwrap();
            heading.body.plain_text().to_string()
        })
        .collect()
}

// ---- Phase 25, the date, the reference list's name and a heading without a number ----

/// Where the text begins in a look that is not in chapters, in a list and in a quote.
struct Edges {
    text: f64,
    list: f64,
    quote: f64,
}

fn edges(look: Look) -> Edges {
    let [text, list, quote] = match look {
        ARTICLE => [70.87, 79.38, 80.87],
        PRESS_RELEASE => [85.04, 94.40, 96.04],
        _ => unreachable!("a look for a document in chapters"),
    };
    Edges { text, list, quote }
}

/// The height of everything on a title page, from its top down, for each choice of its
/// parts: *T* the title, *A* the authors, *B* one affiliation and *D* the date.
///
/// The rows with a date in `book` and `novel` are the phase's. All of `thesis` and every
/// row without a date are what the build before it drew.
fn title_page_heights(look: Look) -> [(&'static str, &'static [f64]); 15] {
    match look {
        BOOK => [
            ("TABD", &[227.91, 276.64, 314.85, 341.93, 721.27, 742.68]),
            ("TAD", &[227.91, 276.64, 314.85, 341.93]),
            ("TBD", &[227.91, 276.64, 312.22, 721.27, 742.68]),
            ("TD", &[227.91, 276.64, 312.22]),
            ("ABD", &[237.78, 264.86, 721.27, 742.68]),
            ("AD", &[237.78, 264.86]),
            ("BD", &[235.14, 721.27, 742.68]),
            ("D", &[235.14]),
            ("TAB", &[227.91, 276.64, 314.85, 721.27, 742.68]),
            ("TA", &[227.91, 276.64, 314.85]),
            ("TB", &[227.91, 276.64, 721.27, 742.68]),
            ("T", &[227.91, 276.64]),
            ("AB", &[237.78, 721.27, 742.68]),
            ("A", &[237.78]),
            ("B", &[721.27, 742.68]),
        ],
        NOVEL => [
            ("TABD", &[292.69, 332.37, 376.26, 403.20, 442.27]),
            ("TAD", &[292.69, 332.37, 376.26, 415.34]),
            ("TBD", &[292.69, 332.37, 359.31, 398.39]),
            ("TD", &[292.69, 332.37, 371.45]),
            ("ABD", &[282.82, 309.76, 348.83]),
            ("AD", &[282.82, 321.90]),
            ("BD", &[280.04, 319.12]),
            ("D", &[280.84]),
            ("TAB", &[292.69, 332.37, 376.26, 403.20]),
            ("TA", &[292.69, 332.37, 376.26]),
            ("TB", &[292.69, 332.37, 359.31]),
            ("T", &[292.69, 332.37]),
            ("AB", &[282.82, 309.76]),
            ("A", &[282.82]),
            ("B", &[280.04]),
        ],
        THESIS => [
            ("TABD", &[278.36, 321.29, 346.80, 392.86, 416.96, 456.04]),
            ("TAD", &[287.63, 330.56, 356.07, 402.13, 441.21]),
            ("TBD", &[296.08, 339.00, 364.52, 388.62, 427.70]),
            ("TD", &[305.35, 348.27, 373.79, 412.86]),
            ("ABD", &[328.07, 352.17, 391.25]),
            ("AD", &[337.34, 376.42]),
            ("BD", &[336.04, 375.11]),
            ("D", &[351.56]),
            ("TAB", &[293.39, 336.32, 361.83, 407.89, 431.99]),
            ("TA", &[302.66, 345.59, 371.10, 417.16]),
            ("TB", &[311.11, 354.03, 379.54, 403.65]),
            ("T", &[320.38, 363.30, 388.82]),
            ("AB", &[343.10, 367.20]),
            ("A", &[352.37]),
            ("B", &[351.07]),
        ],
        _ => unreachable!("a look with no title page"),
    }
}

/// What a look draws for these parts, in the order it stands on the page.
fn title_page(look: Look, parts: &str, heights: &[f64]) -> Vec<Row> {
    let drawn: [(char, &[fn(f64) -> Row]); 4] = match look {
        BOOK => [
            (
                'T',
                &[
                    |y| rule(y, Full, 3.0),
                    |y| set(y, From(LEFT), "T", 36.0).bold(),
                ],
            ),
            ('A', &[|y| set(y, From(LEFT), "A", 15.0)]),
            ('D', &[|y| set(y, From(LEFT), "D", 11.0)]),
            (
                'B',
                &[|y| rule(y, Full, 0.5), |y| set(y, From(LEFT), "B", 11.0)],
            ),
        ],
        NOVEL => [
            (
                'T',
                &[
                    |y| set(y, Centred, "T", 30.0),
                    |y| rule(y, CentredLong(85.04), 0.6).grey(0.4),
                ],
            ),
            ('A', &[|y| set(y, Centred, "A", 15.0)]),
            ('B', &[|y| set(y, Centred, "B", 11.0).italic()]),
            ('D', &[|y| set(y, Centred, "D", 12.0)]),
        ],
        THESIS => [
            (
                'T',
                &[
                    |y| rule(y, Full, 0.8),
                    |y| set(y, Centred, "T", 27.0).bold(),
                    |y| rule(y, Full, 0.8),
                ],
            ),
            ('A', &[|y| set(y, Centred, "A", 14.0)]),
            ('B', &[|y| set(y, Centred, "B", 11.0).italic()]),
            ('D', &[|y| set(y, Centred, "D", 12.0)]),
        ],
        _ => unreachable!("a look with no title page"),
    };
    let rows: Vec<fn(f64) -> Row> = drawn
        .iter()
        .filter(|(part, _)| parts.contains(*part))
        .flat_map(|(_, rows)| rows.iter().copied())
        .collect();
    assert_eq!(rows.len(), heights.len(), "{}, {parts}", look.0);
    rows.iter().zip(heights).map(|(row, &y)| row(y)).collect()
}

/// The page holds these rows and nothing else.
fn check_page(page: &[Mark], rows: &[Row], what: &str, wrong: &mut Vec<String>) {
    let same = page.len() == rows.len() && rows.iter().zip(page).all(|(row, mark)| row.holds(mark));
    if !same {
        let found: Vec<String> = page
            .iter()
            .map(|mark| format!("{:?} {:.2}", mark.words.as_deref().unwrap_or("-"), mark.y))
            .collect();
        wrong.push(format!("{what}: {}", found.join(", ")));
    }
}

/// Phase 25's gate (1). The date stands under the authors, and under the affiliations in
/// `novel`; the affiliations of `book` stay at the foot under their thin line, and without
/// one there is no line there.
///
/// Every choice of the four parts is a page of its own, compared whole: each line's height,
/// edge, size and slope, and each rule. A distance that goes with the part it stands over
/// is told from one that stays only by leaving the parts out one at a time.
fn a_title_page_of_any_parts_is_drawn_to_its_values(look: Look) {
    let mut wrong = Vec::new();
    for (parts, heights) in title_page_heights(look) {
        let keys: String = [
            ('T', "title: T\n"),
            ('A', "author: A\n"),
            ('B', "affiliation: B\n"),
            ('D', "date: D\n"),
        ]
        .iter()
        .filter(|(part, _)| parts.contains(*part))
        .map(|(_, key)| *key)
        .collect();
        let md = format!("---\ntemplate: {}\n{keys}---\n\n# One\n\nBody.\n", look.0);
        check_page(
            &marks(&md, &[])[0],
            &title_page(look, parts, heights),
            &format!("{}, {parts}", look.0),
            &mut wrong,
        );
    }
    none_of(&wrong);
}

in_every_look! {
    a_title_page_of_any_parts_is_drawn_to_its_values:
    a_title_page_of_any_parts_is_drawn_to_its_values_in_the_book BOOK,
    a_title_page_of_any_parts_is_drawn_to_its_values_in_the_novel NOVEL,
    a_title_page_of_any_parts_is_drawn_to_its_values_in_the_thesis THESIS,
}

/// Phase 25's gate (1), Phase 20's long document in `book`. The other two looks are held
/// to theirs by `novel_and_thesis_are_drawn_to_the_values`.
#[test]
fn a_long_title_page_is_drawn_to_its_values_in_the_book() {
    let md = format!("---\n{LONG_TITLED}template: book\n---\n\n# One\n\nBody.\n");
    let mut wrong = Vec::new();
    check_page(
        &marks(&md, &[])[0],
        &[
            rule(227.91, Full, 3.0),
            set(276.64, From(LEFT), "A Rather Long Title", 36.0).bold(),
            set(314.26, From(LEFT), "about Measuring Rain", 36.0).bold(),
            set(351.88, From(LEFT), "in the Valley", 36.0).bold(),
            set(390.09, From(LEFT), "A1, E2", 15.0),
            set(417.17, From(LEFT), "D", 11.0),
            rule(706.33, Full, 0.5),
            set(727.74, From(LEFT), "1B", 11.0),
            set(742.68, From(LEFT), "2C", 11.0),
        ],
        "book, the long one",
        &mut wrong,
    );
    none_of(&wrong);
}

/// Every place the reference list's name stands: its page, its column, its height, and
/// whether a line of an entry stands under it in that column. An entry is told by its
/// words, because the page may have other lines there.
fn names_of_the_list(pages: &[Vec<Mark>], columns: u8) -> Vec<(usize, usize, f64, bool)> {
    let column = |mark: &Mark| match columns {
        2 if mark.left > PAGE.0 / 2.0 => 2,
        _ => 1,
    };
    let mut found = Vec::new();
    for (index, page) in pages.iter().enumerate() {
        for name in page.iter().filter(|mark| words(mark) == "References") {
            let under = page.iter().any(|mark| {
                mark.y > name.y + 1.0
                    && column(mark) == column(name)
                    && ["Holt", "Rather Long", "Filling Lines"]
                        .iter()
                        .any(|entry| words(mark).contains(entry))
            });
            found.push((index + 1, column(name), name.y, under));
        }
    }
    found
}

/// Phase 25's gate (2). *References* goes to the next column or page where no line of its
/// list has room under it, and stays where one has.
///
/// `want` is how many lines stand before it, and the page and the column of the name. The
/// first count of a pair is the last with room and the second the first without, so a
/// break before every list fails as surely as none.
fn the_reference_lists_name_stands_with_its_list(
    look: Look,
    columns: u8,
    want: &[(usize, usize, usize)],
) {
    let mut wrong = Vec::new();
    for citations in ["numeric", "author-date"] {
        for paragraphs in ["spaced", "indented"] {
            for &(count, page, column) in want {
                let lines: Vec<String> = (0..count).map(|n| format!("Line {n}")).collect();
                let md = format!(
                    "---\ntemplate: {}\ncolumns: {columns}\ncitations: {citations}\n\
                     paragraphs: {paragraphs}\nbibliography: r.bib\n---\n\n{} [@k0] [@k1].\n",
                    look.0,
                    lines.join("\\\n")
                );
                let found = names_of_the_list(&marks(&md, &[library(2)]), columns);
                let holds = matches!(found[..], [(on, across, _, true)]
                    if (on, across) == (page, column));
                if !holds {
                    wrong.push(format!(
                        "{} at {columns}, {citations}, {paragraphs}, {count} lines: {found:?}",
                        look.0
                    ));
                }
            }
        }
    }
    none_of(&wrong);
}

#[test]
fn the_reference_lists_name_stands_with_its_list_at_one_column_in_the_article() {
    let want = [(20, 1, 1), (51, 1, 1), (52, 2, 1)];
    the_reference_lists_name_stands_with_its_list(ARTICLE, 1, &want);
}

#[test]
fn the_reference_lists_name_stands_with_its_list_at_two_columns_in_the_article() {
    let want = [(50, 1, 1), (51, 1, 2), (104, 1, 2), (105, 2, 1)];
    the_reference_lists_name_stands_with_its_list(ARTICLE, 2, &want);
}

#[test]
fn the_reference_lists_name_stands_with_its_list_at_one_column_in_the_press_release() {
    let want = [(20, 1, 1), (39, 1, 1), (40, 2, 1)];
    the_reference_lists_name_stands_with_its_list(PRESS_RELEASE, 1, &want);
}

#[test]
fn the_reference_lists_name_stands_with_its_list_at_two_columns_in_the_press_release() {
    let want = [
        (38, 1, 1),
        (39, 1, 2),
        (80, 1, 2),
        (81, 2, 1),
        (122, 2, 1),
        (123, 2, 2),
    ];
    the_reference_lists_name_stands_with_its_list(PRESS_RELEASE, 2, &want);
}

/// Phase 25's gate (2), the long list. One of over a page begins where it began before the
/// phase, on the first page: the name keeps to the first lines and not to all of them.
#[test]
fn a_long_reference_list_begins_on_the_first_page() {
    let cited: Vec<String> = (0..70).map(|n| format!("[@k{n}]")).collect();
    let mut wrong = Vec::new();
    for (look, citations, y) in [
        (ARTICLE, "numeric", 138.43),
        (ARTICLE, "author-date", 151.51),
        (PRESS_RELEASE, "numeric", 167.93),
        (PRESS_RELEASE, "author-date", 200.01),
    ] {
        let md = format!(
            "---\ntemplate: {}\ncolumns: 1\ncitations: {citations}\nbibliography: r.bib\n---\n\n{}\n",
            look.0,
            cited.join(" ")
        );
        let pages = marks(&md, &[library(70)]);
        let found = names_of_the_list(&pages, 1);
        let holds = matches!(found[..], [(1, 1, at, true)] if near(at, y));
        if !holds || pages.len() < 2 {
            let count = pages.len();
            wrong.push(format!("{}, {citations}, {count} pages: {found:?}", look.0));
        }
    }
    none_of(&wrong);
}

/// The heading that says this on a page, and the number on its line if it has one.
fn heading_saying<'a>(page: &'a [Mark], said: &str) -> Option<(&'a Mark, Option<&'a Mark>)> {
    let heading = page.iter().find(|mark| words(mark) == said)?;
    let before = |mark: &&Mark| agree(mark.y, heading.y) && mark.left < heading.left;
    let number = page.iter().filter(before).find(|mark| words(mark) != "•");
    Some((heading, number))
}

/// Six headings, one of each level, with a line under each.
const SIX: [&str; 6] = ["Alpha", "Beta", "Gamma", "Delta", "Epsilon", "Zeta"];

fn six_levels() -> String {
    let headings: Vec<String> = (1..)
        .zip(SIX)
        .map(|(level, word)| format!("{} {word}\n\nBody.", "#".repeat(level)))
        .collect();
    headings.join("\n\n")
}

/// Phase 25's gate (3). A heading without a number starts at the edge of the text, and one
/// with a number, and every one in the three looks in chapters, where it did before the
/// phase. No baseline moves.
///
/// The heights, and the places of the words after a number, are what the build before the
/// phase drew. Six levels tell a rule for `##` and deeper from one for all.
fn every_heading_stands_at_its_edge(look: Look) {
    // The six heights with no number on the page and with some, where a `#` begins, and
    // where the words after a number of one, two and three levels do.
    let (plain, numbered, opening, after) = match look {
        ARTICLE => (
            [79.90, 122.22, 158.85, 193.88, 228.91, 263.94],
            [79.90, 122.22, 158.85, 193.88, 228.91, 263.94],
            70.87,
            [82.26, 89.73, 94.17],
        ),
        PRESS_RELEASE => (
            [92.78, 139.56, 186.34, 233.11, 279.89, 326.67],
            [92.78, 139.56, 186.34, 233.11, 279.89, 326.67],
            85.04,
            [94.81, 103.90, 113.00],
        ),
        BOOK => (
            [115.98, 204.49, 252.47, 296.30, 339.24, 382.17],
            [137.12, 225.63, 273.61, 317.45, 360.38, 403.31],
            LEFT,
            [0.0, 125.42, 130.77],
        ),
        NOVEL => (
            [189.36, 270.51, 318.49, 362.32, 405.26, 448.19],
            [219.18, 300.33, 348.30, 392.14, 435.07, 478.00],
            266.73,
            [0.0, 125.42, 130.77],
        ),
        _ => (
            [161.98, 259.00, 306.97, 350.81, 393.74, 436.67],
            [189.95, 286.97, 334.95, 378.78, 421.71, 464.65],
            421.25,
            [0.0, 125.42, 130.77],
        ),
    };
    let edge = if in_chapters(look) {
        LEFT
    } else {
        edges(look).text
    };
    let mut wrong = Vec::new();
    for (depth, headings) in ["plain", "1", "2", "3"].into_iter().enumerate() {
        for figures in ["flat", "sectioned"] {
            let md = format!(
                "---\ntemplate: {}\nheadings: {headings}\nfigures: {figures}\n---\n\n{}\n",
                look.0,
                six_levels()
            );
            let page = &marks(&md, &[])[0];
            for (index, word) in SIX.into_iter().enumerate() {
                let y = if depth == 0 { plain } else { numbered }[index];
                // A chapter's number is a line of its own, over its title.
                let has_number = index < depth && !(index == 0 && in_chapters(look));
                let want = match has_number {
                    true => (after[index], Some((["1", "1.1", "1.1.1"][index], edge))),
                    false if index == 0 => (opening, None),
                    false => (edge, None),
                };
                let found = heading_saying(page, word);
                let holds = found.is_some_and(|(heading, number)| {
                    let same = match (number, want.1) {
                        (Some(mark), Some((said, left))) => {
                            words(mark) == said && near(mark.left, left)
                        }
                        (None, None) => true,
                        _ => false,
                    };
                    same && near(heading.y, y) && near(heading.left, want.0)
                });
                if !holds {
                    let found = found.map(|(heading, number)| {
                        let number = number.map(|mark| (words(mark), mark.left));
                        (heading.y, heading.left, number)
                    });
                    wrong.push(format!(
                        "{}, {headings}, {figures}, {word}: {found:?}, not {y} {want:?}",
                        look.0
                    ));
                }
            }
        }
    }
    none_of(&wrong);
}

in_every_look! {
    every_heading_stands_at_its_edge:
    every_heading_stands_at_its_edge_in_the_article ARTICLE,
    every_heading_stands_at_its_edge_in_the_press_release PRESS_RELEASE,
    every_heading_stands_at_its_edge_in_the_book BOOK,
    every_heading_stands_at_its_edge_in_the_novel NOVEL,
    every_heading_stands_at_its_edge_in_the_thesis THESIS,
}

/// The keys under which a heading in these tests has no number: none at all with every
/// heading counted, or one for a `#` and none for the rest.
const SILENT: &str = "headings: plain\nfigures: sectioned\n";
const ONE_DEEP: &str = "headings: 1\n";

/// Phase 25's gate (3), a heading in a list and in a quote. Its edge is where the other
/// text there begins. The heights, and the headings with a number, are as before the phase.
#[test]
fn a_heading_in_a_list_or_a_quote_starts_at_that_places_edge() {
    let text =
        "Text.\n\n- Item.\n\n  # Alpha\n\n  ## Beta\n\n> Quoted.\n>\n> # Gamma\n>\n> ## Delta\n";
    let mut wrong = Vec::new();
    for (look, heights, after) in [
        (ARTICLE, [124.66, 149.20, 208.41, 232.95], [90.77, 92.26]),
        (
            PRESS_RELEASE,
            [140.96, 170.30, 233.27, 262.61],
            [104.17, 105.81],
        ),
    ] {
        let Edges { list, quote, .. } = edges(look);
        for (keys, numbered) in [(SILENT, false), (ONE_DEEP, true)] {
            let md = format!("---\ntemplate: {}\n{keys}---\n\n{text}", look.0);
            let page = &marks(&md, &[])[0];
            let first = |place, words| if numbered { words } else { place };
            for (word, y, place, left) in [
                ("Alpha", heights[0], ("Item.", list), first(list, after[0])),
                ("Beta", heights[1], ("Item.", list), list),
                (
                    "Gamma",
                    heights[2],
                    ("Quoted.", quote),
                    first(quote, after[1]),
                ),
                ("Delta", heights[3], ("Quoted.", quote), quote),
            ] {
                let what = format!("{}, {keys:?}, {word}", look.0);
                let text = &page[at(page, place.0, &what)];
                assert!(near(text.left, place.1), "{what}: {text:?}");
                let found =
                    heading_saying(page, word).map(|(heading, _)| (heading.y, heading.left));
                if !found.is_some_and(|(top, edge)| near(top, y) && near(edge, left)) {
                    wrong.push(format!("{what}: {found:?}, not {y} {left}"));
                }
            }
        }
    }
    none_of(&wrong);
}

/// Phase 25's gate (3), a title of more than one line. Without a number every line starts
/// at the edge of the text, and with one where it did before the phase, under the first
/// word.
#[test]
fn every_line_of_a_long_title_starts_at_one_edge() {
    let long = "words that run on ".repeat(8);
    let mut wrong = Vec::new();
    for (look, heights, after) in [
        (
            ARTICLE,
            [&[79.90, 98.03, 116.16][..], &[78.61, 94.15]],
            [82.26, 89.73],
        ),
        (
            PRESS_RELEASE,
            [&[92.78, 110.12][..], &[92.78, 110.12]],
            [94.81, 103.90],
        ),
    ] {
        let edge = edges(look).text;
        for (keys, level, left) in [
            (SILENT, 1, edge),
            (SILENT, 2, edge),
            (ONE_DEEP, 2, edge),
            (ONE_DEEP, 1, after[0]),
            ("headings: 2\n", 2, after[1]),
        ] {
            let marked = "#".repeat(level);
            let md = format!(
                "---\ntemplate: {}\n{keys}---\n\n{marked} {long}\n\nBody.\n",
                look.0
            );
            let page = &marks(&md, &[])[0];
            let lines: Vec<(f64, f64)> = page
                .iter()
                .filter(|mark| {
                    ["words", "that", "run on"]
                        .iter()
                        .any(|one| words(mark).contains(one))
                })
                .map(|mark| (mark.y, mark.left))
                .collect();
            let want = heights[level - 1];
            let holds = lines.len() == want.len()
                && lines
                    .iter()
                    .zip(want)
                    .all(|(line, &y)| near(line.0, y) && near(line.1, left));
            if !holds {
                wrong.push(format!(
                    "{}, {keys:?}, {marked}: {lines:?}, not {left}",
                    look.0
                ));
            }
        }
    }
    none_of(&wrong);
}

/// Phase 25's gate (3), the foot of a page. A heading without a number that has no room for
/// a line under it goes to the next page with its text, as before the phase.
#[test]
fn a_heading_at_the_foot_goes_with_its_text() {
    let mut wrong = Vec::new();
    for (look, count, heading, text) in [
        (ARTICLE, 51, 78.61, 94.79),
        (ARTICLE, 52, 78.61, 94.79),
        (PRESS_RELEASE, 40, 92.78, 110.22),
    ] {
        let lines: Vec<String> = (0..count).map(|n| format!("Line {n}")).collect();
        let md = format!(
            "---\ntemplate: {}\n{ONE_DEEP}---\n\n{}\n\n## Beta\n\nBody.\n",
            look.0,
            lines.join("\\\n")
        );
        let found: Vec<(usize, String, f64)> = (1..)
            .zip(marks(&md, &[]))
            .flat_map(|(number, page)| {
                page.into_iter()
                    .map(move |mark| (number, words(&mark).to_string(), mark.y))
            })
            .filter(|(_, said, _)| !said.starts_with("Line"))
            .collect();
        let holds = matches!(&found[..], [(2, one, top), (2, two, under)]
            if one == "Beta" && two == "Body." && near(*top, heading) && near(*under, text));
        if !holds {
            wrong.push(format!("{}, {count} lines: {found:?}", look.0));
        }
    }
    none_of(&wrong);
}

/// Phase 25's gate (3), the counters. A section that prints no number still restarts its
/// tables, which a rule that stands below the one that restarts them would undo.
#[test]
fn a_section_without_a_number_restarts_its_tables() {
    let table = "| a |\n| - |\n| b |\n\n: Words.\n\n";
    let mut wrong = Vec::new();
    for look in [ARTICLE, PRESS_RELEASE] {
        let md = format!(
            "---\ntemplate: {}\n{SILENT}---\n\n# One\n\n{table}## Sub\n\n{table}# Two\n\n{table}",
            look.0
        );
        let found: Vec<String> = pages(&md, &[])
            .iter()
            .flatten()
            .map(|line| plain(&line.text))
            .filter(|line| line.starts_with("Table"))
            .map(|line| line.chars().take("Table 1.1".len()).collect())
            .collect();
        if found != ["Table 1.1", "Table 1.2", "Table 2.1"] {
            wrong.push(format!("{}: {found:?}", look.0));
        }
    }
    none_of(&wrong);
}

/// Phase 25's gate (3), its last. A heading set in the look's own block is still a heading:
/// the document has an anchor and a bookmark for each.
#[test]
fn a_heading_without_a_number_keeps_its_anchor_and_its_bookmark() {
    for look in [ARTICLE, PRESS_RELEASE] {
        for keys in [SILENT, ONE_DEEP] {
            let what = format!("{}, {keys:?}", look.0);
            let md = format!("---\ntemplate: {}\n{keys}---\n\n{}\n", look.0, six_levels());
            let want: Vec<(usize, usize)> = (1..)
                .zip(md.lines())
                .filter(|(_, line)| line.starts_with('#'))
                .map(|(number, _)| (number, 1))
                .collect();
            assert_eq!(want.len(), SIX.len(), "{what}");
            let found: Vec<(usize, usize)> = md_to_pdf_with_anchors(&md, &[])
                .unwrap()
                .anchors
                .iter()
                .map(|anchor| (anchor.location.line, anchor.page))
                .collect();
            assert_eq!(found, want, "{what}: the anchors");
            assert_eq!(bookmarks(&md), SIX, "{what}: the bookmarks");
        }
    }
}

/// Phase 25's gate (4). Phase 24's headings with a note, where no heading prints its
/// number: each starts at the edge of its place, and all else that phase asks holds.
fn a_note_keeps_its_place_in_a_heading_without_a_number(look: Look) {
    let mut titles = titles_with_a_note();
    titles.extend(titles_with_text_after_a_note());
    every_title_holds(look, Counted::Silently, &titles);
}

in_every_look! {
    a_note_keeps_its_place_in_a_heading_without_a_number:
    a_note_keeps_its_place_in_a_heading_without_a_number_in_the_article ARTICLE,
    a_note_keeps_its_place_in_a_heading_without_a_number_in_the_press_release PRESS_RELEASE,
}

/// Phase 25's gate (4), a line break. Both lines start at the edge.
fn a_line_break_in_a_heading_without_a_number_leaves_both_lines_at_the_edge(look: Look) {
    every_title_holds(look, Counted::Silently, &titles_with_a_line_break());
}

in_every_look! {
    a_line_break_in_a_heading_without_a_number_leaves_both_lines_at_the_edge:
    a_line_break_in_a_heading_without_a_number_leaves_both_lines_at_the_edge_in_the_article ARTICLE,
    a_line_break_in_a_heading_without_a_number_leaves_both_lines_at_the_edge_in_the_press_release
    PRESS_RELEASE,
}

/// Phase 25's gate (4), the `##` ones once more under `headings: 1`, where the `#` before
/// them has a number and they have none.
fn a_line_break_past_the_depth_leaves_both_lines_at_the_edge(look: Look) {
    let mut titles = titles_with_a_line_break();
    titles.retain(|title| title.level == 2);
    assert_eq!(titles.len(), 21, "the headings of the second level");
    every_title_holds(look, Counted::One, &titles);
}

in_every_look! {
    a_line_break_past_the_depth_leaves_both_lines_at_the_edge:
    a_line_break_past_the_depth_leaves_both_lines_at_the_edge_in_the_article ARTICLE,
    a_line_break_past_the_depth_leaves_both_lines_at_the_edge_in_the_press_release PRESS_RELEASE,
}

/// Phase 25's gate (4), the places of the two lines: on the baselines they have with a
/// number, and the second where a long title's second line begins.
#[test]
fn a_heading_of_two_lines_without_a_number_stands_at_the_same_heights() {
    for (look, one, two) in [(ARTICLE, 79.90, 98.03), (PRESS_RELEASE, 92.78, 110.12)] {
        for keys in [SILENT, ONE_DEEP] {
            two_lines_stand_at_their_values(look, one, two, keys);
        }
    }
}
