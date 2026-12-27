//! What the looks for a document in chapters put on the page, read off the
//! compiled frames rather than judged by eye: which page each part begins on,
//! what stands at its head and its foot, and where each line sits.
//!
//! **Here and not in `tests/`** because the public API returns only bytes. The
//! exit gates of `mpdf-001` Phases 19 and 20 are written against this file, and each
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
    let world = TypstWorld::new(emitted.source, assets).unwrap();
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
    each_page(md, assets, |frame| {
        let mut found = Vec::new();
        collect_runs(frame, Point::new(Abs::zero(), Abs::zero()), &mut found);
        found.sort_by(|a, b| a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x)));
        found
    })
}

/// Every page as its lines: the runs on one baseline, joined. A line has the size
/// of its first run.
fn pages(md: &str, assets: &[Asset]) -> Vec<Vec<Line>> {
    runs(md, assets)
        .into_iter()
        .map(|page| {
            let mut lines: Vec<Line> = Vec::new();
            for run in page {
                match lines.last_mut() {
                    Some(line) if (line.y - run.y).abs() < 0.5 => line.text.push_str(&run.text),
                    _ => lines.push(run),
                }
            }
            lines
        })
        .collect()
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
#[test]
fn every_look_exports_every_name() {
    let md = "::: abstract\n\nA.\n\n:::\n\n::: keywords\n\nk\n\n:::\n\n# H\n\n- [x] done\n\n---\n\n\
              ```mermaid\nflowchart TB\n  A --> B\n```\n";
    for look in crate::frontmatter::Template::ALL {
        let md = format!("---\ntemplate: {}\n---\n\n{md}", look.name());
        let source = md_to_typst(&md, &[]).unwrap();
        for name in [
            "template",
            "divider",
            "abstract",
            "keywords",
            "diagram",
            "checklist",
        ] {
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

/// One thing drawn on a page: a rule, or a stretch of type in one style. Lengths are
/// in pt, from the top and the left edge of the page.
#[derive(Debug, Clone)]
struct Mark {
    /// The rule's height, or the type's baseline.
    y: f64,
    left: f64,
    right: f64,
    /// `None` for a rule.
    words: Option<String>,
    /// The type's size, or the rule's thickness.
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
                let Geometry::Line(to) = shape.geometry else {
                    panic!("a shape that is no line: {shape:?}");
                };
                assert!(to.y.to_pt().abs() < 0.01, "a rule that is not level");
                let stroke = shape.stroke.as_ref().expect("a rule has a stroke");
                out.push(Mark {
                    y,
                    left,
                    right: left + to.x.to_pt(),
                    words: None,
                    size: stroke.thickness.to_pt(),
                    bold: false,
                    italic: false,
                    colour: stroke.paint.clone(),
                });
            }
            FrameItem::Text(text) => {
                let face = text.font.info().variant;
                assert!(
                    [400, 700].contains(&face.weight.to_number()),
                    "a weight that is neither regular nor bold: {face:?}"
                );
                out.push(Mark {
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

/// Every page as its marks, top to bottom and left to right. Runs that touch on one
/// baseline in one style are one mark, so a name and its superscript are not two.
fn marks(md: &str, assets: &[Asset]) -> Vec<Vec<Mark>> {
    each_page(md, assets, |frame| {
        let mut found = Vec::new();
        collect_marks(frame, Point::new(Abs::zero(), Abs::zero()), &mut found);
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
    })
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
        near(mark.y, self.y)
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
                    set(742.68, Centred, "D", 12.0),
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
                    set(742.68, Centred, "D", 12.0),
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
                set(742.68, Centred, "D", 12.0),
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
                        page.iter().filter(|mark| mark.words.is_none()).count(),
                        rows.iter().filter(|row| row.words.is_none()).count(),
                        "{what}: how many rules"
                    );
                }
            }
        }
    }
}
