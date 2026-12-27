//! What the looks for a document in chapters put on the page, read off the
//! compiled frames rather than judged by eye: which page each part begins on,
//! what stands at its head and its foot, and where each line sits.
//!
//! **Here and not in `tests/`** because the public API returns only bytes. The
//! exit gate of `mpdf-001` Phase 19 is written against this file, and each test
//! names the case it is.

use super::*;
use typst::layout::{Abs, Frame, FrameItem, Point};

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

/// Every page as its runs of text, top to bottom and left to right.
fn runs(md: &str, assets: &[Asset]) -> Vec<Vec<Line>> {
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
        .map(|page| {
            let mut found = Vec::new();
            collect_runs(
                &page.frame,
                Point::new(Abs::zero(), Abs::zero()),
                &mut found,
            );
            found.sort_by(|a, b| a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x)));
            found
        })
        .collect()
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

/// The first line under the top margin.
fn first(page: &[Line]) -> &str {
    page.iter()
        .find(|line| line.y >= TOP)
        .map_or("", |line| line.text.trim_end())
}

/// Every look for a document in chapters, at one column and at two.
const CHAPTER_LOOKS: [&str; 2] = ["template: book\n", "template: book\ncolumns: 2\n"];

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
            let want: &[&str] = if index <= one || index == two || index == list {
                &[]
            } else if index < two {
                &["One"]
            } else if index < list {
                &["Two"]
            } else {
                &["References"]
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
/// That page is the same at one column and at two, which is what shows that it is
/// set in one.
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
                assert_eq!(set[0], set[1], "{title:?} {order:?}: one column and two");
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
            assert_eq!(head(&pages[1]), ["One"], "{what}");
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
