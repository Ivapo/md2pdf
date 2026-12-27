//! The exit gates that reach the binary, at the binary level.
//!
//! These run the real `md2pdf` binary, so they cover the argument contract and
//! the exit codes that the library tests cannot reach.

use std::collections::BTreeSet;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

const BIN: &str = env!("CARGO_BIN_EXE_md2pdf");

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../tests/fixtures")
        .join(name)
}

fn sample(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../samples")
        .join(name)
}

fn golden(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../tests/golden")
        .join(name);
    std::fs::read_to_string(path).unwrap()
}

fn run(args: &[&std::ffi::OsStr]) -> Output {
    Command::new(BIN).args(args).output().unwrap()
}

/// A scratch directory that this test process owns, so runs do not collide.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("md2pdf-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir.join(name)
}

/// A scratch directory of its own, for a test that needs a document and the
/// files beside it rather than one file.
fn scratch_dir(name: &str) -> PathBuf {
    let dir = scratch(name);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn emit_typst_prints_the_golden_file() {
    for (fixture_name, golden_name) in [
        ("basic.md", "basic.typ"),
        ("hostile.md", "hostile.typ"),
        ("frontmatter.md", "frontmatter.typ"),
        ("single_column.md", "single_column.typ"),
        ("inline.md", "inline.typ"),
        ("hostile_code.md", "hostile_code.typ"),
        ("blocks.md", "blocks.typ"),
        ("list_spacing.md", "list_spacing.typ"),
        ("links.md", "links.typ"),
        ("math.md", "math.typ"),
        ("display_math.md", "display_math.typ"),
        ("numbered_equations.md", "numbered_equations.typ"),
        ("captions.md", "captions.typ"),
        ("captioned_blocks.md", "captioned_blocks.typ"),
        ("cross_references.md", "cross_references.typ"),
        ("equation_names.md", "equation_names.typ"),
        ("plain_equation_names.md", "plain_equation_names.typ"),
        ("equation_names_apart.md", "equation_names_apart.typ"),
        ("groups.md", "groups.typ"),
        ("abstract.md", "abstract.typ"),
        ("keywords.md", "keywords.typ"),
        ("keywords_alone.md", "keywords_alone.typ"),
        ("sectioned_figures.md", "sectioned_figures.typ"),
        ("numbered_headings.md", "numbered_headings.typ"),
        ("table.md", "table.typ"),
        // Emission reads paths and no bytes. This fixture names `fig#2.png`,
        // which no directory holds, and it still prints its golden file.
        ("images.md", "images.typ"),
        ("footnotes.md", "footnotes.typ"),
        // This one names `dot.png`, which emission reads no bytes from either.
        ("strikethrough.md", "strikethrough.typ"),
        ("dated.md", "dated.typ"),
        // The only fixture whose import line names a look other than the
        // default one.
        ("press_release.md", "press_release.typ"),
        // The only fixture that is four files. `--emit-typst` reads no image and
        // no bibliography, but it does read the sections: a master is not a
        // document until they are joined in, so there would be nothing to emit.
        ("multi_file.md", "multi_file.typ"),
    ] {
        let out = run(&[fixture(fixture_name).as_ref(), "--emit-typst".as_ref()]);
        assert!(out.status.success(), "{fixture_name} did not exit 0");
        assert_eq!(String::from_utf8(out.stdout).unwrap(), golden(golden_name));
    }
}

#[test]
fn the_o_flag_writes_a_pdf() {
    let output = scratch("explicit.pdf");
    let out = run(&[fixture("basic.md").as_ref(), "-o".as_ref(), output.as_ref()]);
    assert!(out.status.success(), "the run failed: {:?}", out);

    let bytes = std::fs::read(&output).unwrap();
    assert!(bytes.starts_with(b"%PDF"), "the output is not a PDF");
    assert!(!bytes.is_empty());
}

#[test]
fn without_o_the_pdf_lands_beside_the_input() {
    // Copy the fixture, so the default output path stays inside the scratch
    // directory and the repository stays clean.
    let input = scratch("default.md");
    std::fs::copy(fixture("basic.md"), &input).unwrap();

    let out = run(&[input.as_ref()]);
    assert!(out.status.success(), "the run failed: {:?}", out);

    let expected = input.with_extension("pdf");
    let bytes = std::fs::read(&expected).unwrap();
    assert!(bytes.starts_with(b"%PDF"), "the output is not a PDF");
}

/// Rejection survives the widening. Images left the out-of-dialect list in
/// `mpdf-002`'s Phase 1, and a raw HTML block took over this gate.
#[test]
fn a_raw_html_block_exits_non_zero_and_names_it() {
    let out = run(&[fixture("unsupported_html.md").as_ref()]);
    assert!(!out.status.success(), "the run should have failed");

    let stderr = String::from_utf8(out.stderr).unwrap();
    assert!(stderr.contains("raw HTML block"), "stderr: {stderr}");
    assert!(stderr.contains("line 5"), "stderr: {stderr}");
}

/// Math and a task list marker exit non-zero and name themselves.
///
/// Each was an unreachable arm until this phase set its parser option, so each
/// printed its markers on the page while the code claimed to refuse it.
///
/// Math was refused in both its forms when this phase shipped, and `mpdf-004`
/// took both of them into the dialect — the inline form in its Phase 1 and the
/// display form in its Phase 2. So what the first fixture names is no longer the
/// span but the LaTeX inside it. `mpdf-001` Phase 15 took task lists in, so the
/// second fixture's markers stand in a list that also holds a plain item, and
/// what it names is that mixture, at the plain item's line.
#[test]
fn math_and_a_task_list_marker_exit_non_zero_and_name_themselves() {
    for (fixture_name, construct, line) in [
        ("unsupported_math.md", r"\includegraphics", "line 3"),
        (
            "mixed_task_list.md",
            "list mixing task items and plain items",
            "line 5",
        ),
    ] {
        let out = run(&[fixture(fixture_name).as_ref()]);
        assert!(!out.status.success(), "{fixture_name} should have failed");

        let stderr = String::from_utf8(out.stderr).unwrap();
        assert!(
            stderr.contains(construct),
            "{fixture_name} stderr: {stderr}"
        );
        assert!(stderr.contains(line), "{fixture_name} stderr: {stderr}");
    }
}

/// A document and the files it names convert together.
///
/// The images live in the scratch directory and the test runs from the crate
/// directory, so this pins that a path resolves against the input file rather
/// than against the current directory. The nested `figures/mark.svg` pins that
/// a path in a subdirectory reaches the compiler too.
#[test]
fn a_document_and_its_images_convert() {
    let dir = scratch_dir("figure-doc");
    let input = dir.join("figure.md");
    std::fs::copy(fixture("figure.md"), &input).unwrap();
    std::fs::copy(fixture("dot.png"), dir.join("dot.png")).unwrap();
    std::fs::create_dir_all(dir.join("figures")).unwrap();
    std::fs::copy(fixture("mark.svg"), dir.join("figures/mark.svg")).unwrap();

    let out = run(&[input.as_ref()]);
    assert!(out.status.success(), "the run failed: {:?}", out);

    let bytes = std::fs::read(input.with_extension("pdf")).unwrap();
    assert!(bytes.starts_with(b"%PDF"), "the output is not a PDF");
}

/// The same document beside no images at all. `dot.png` sits next to the
/// fixture, `figures/mark.svg` does not, so the second reference fails.
#[test]
fn a_missing_image_file_names_the_path_the_line_and_the_reason() {
    let out = run(&[fixture("figure.md").as_ref()]);
    assert!(!out.status.success(), "the run should have failed");

    let stderr = String::from_utf8(out.stderr).unwrap();
    assert!(stderr.contains("mark.svg"), "stderr: {stderr}");
    assert!(stderr.contains("line 5"), "stderr: {stderr}");
    assert!(stderr.contains("os error"), "stderr: {stderr}");
}

/// Without `--fetch`, a document naming an image by URL exits 1 in `core`'s own
/// words with the hint under them, and the binary reads no file for the URL.
///
/// A real PNG sits at `https:/example.com/figures/plot.png` under the scratch
/// directory, which is where joining the URL onto that directory would land. A
/// binary that read it would compile the document and exit 0, so the exact
/// stderr is what proves the URL was skipped rather than opened.
#[test]
fn a_url_image_exits_non_zero_and_reads_no_file_for_it() {
    let dir = scratch_dir("url-doc");
    let input = dir.join("url.md");
    std::fs::write(
        &input,
        "# H\n\n![A plot](https://example.com/figures/plot.png)\n",
    )
    .unwrap();
    let decoy = dir.join("https:/example.com/figures");
    std::fs::create_dir_all(&decoy).unwrap();
    std::fs::copy(fixture("dot.png"), decoy.join("plot.png")).unwrap();

    let out = run(&[input.as_ref()]);
    assert_eq!(out.status.code(), Some(1), "the run: {:?}", out);
    assert_eq!(
        String::from_utf8(out.stderr).unwrap(),
        "error: no image fetched for 'https://example.com/figures/plot.png' at line 3\n\
         hint: pass --fetch to download images named by a URL\n"
    );
    assert!(!input.with_extension("pdf").exists(), "a PDF was written");
}

// -- mpdf-002 Phase 4: the CLI fetches, when asked ---------------------------

/// `cli/src/main.rs:FETCH_LIMIT`, written out again rather than shared: the
/// test holds the binary to the number the spec names.
const FETCH_LIMIT: usize = 20 * 1024 * 1024;

/// One answer from [`serve`]: the status line's code and reason, any header
/// beyond the two every answer carries, and the body.
struct Reply {
    status: &'static str,
    headers: Vec<(&'static str, String)>,
    body: Vec<u8>,
}

impl Reply {
    fn ok(body: &[u8]) -> Self {
        Self {
            status: "200 OK",
            headers: Vec::new(),
            body: body.to_vec(),
        }
    }

    fn status(status: &'static str) -> Self {
        Self {
            status,
            headers: Vec::new(),
            body: Vec::new(),
        }
    }
}

/// A server on `127.0.0.1` that answers every request with `answer(path)` and
/// counts the requests it was sent.
///
/// `std::net::TcpListener` in a thread, so the suite needs no new dependency
/// and no internet. One request per connection, answered with `Connection:
/// close`, is all a client fetching one image at a time needs. A failed write
/// is ignored, because the cap clause hangs up in the middle of a body on
/// purpose. The count is taken before the answer is written, so it is final by
/// the time the binary has exited.
fn serve(answer: impl Fn(&str) -> Reply + Send + 'static) -> (u16, Arc<AtomicUsize>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let requests = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&requests);

    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else {
                continue;
            };

            let mut head = Vec::new();
            let mut byte = [0u8; 1];
            while !head.ends_with(b"\r\n\r\n") {
                match stream.read(&mut byte) {
                    Ok(1) => head.push(byte[0]),
                    _ => break,
                }
            }
            let head = String::from_utf8_lossy(&head);
            let Some(path) = head.split_whitespace().nth(1) else {
                continue;
            };
            counted.fetch_add(1, Ordering::SeqCst);

            let reply = answer(path);
            let mut out = format!(
                "HTTP/1.1 {}\r\nContent-Length: {}\r\nConnection: close\r\n",
                reply.status,
                reply.body.len()
            );
            for (name, value) in &reply.headers {
                out.push_str(&format!("{name}: {value}\r\n"));
            }
            out.push_str("\r\n");
            let _ = stream
                .write_all(out.as_bytes())
                .and_then(|()| stream.write_all(&reply.body));
        }
    });

    (port, requests)
}

/// The binary, with every proxy variable `ureq` reads removed from its
/// environment.
///
/// `ureq` sends every fetch through a proxy the environment names, loopback
/// included, so one `HTTP_PROXY` in a developer's shell would fail each
/// fetching clause with a refused connection that says nothing about the code.
/// Both cases, because `ureq` reads both.
fn run_fetching(args: &[&std::ffi::OsStr]) -> Output {
    let mut command = Command::new(BIN);
    for name in [
        "ALL_PROXY",
        "all_proxy",
        "HTTPS_PROXY",
        "https_proxy",
        "HTTP_PROXY",
        "http_proxy",
        "NO_PROXY",
        "no_proxy",
    ] {
        command.env_remove(name);
    }
    command.args(args).output().unwrap()
}

/// A document naming `url` twice, alone in its paragraph on line 3 and inline
/// on line 5, in a scratch directory of its own.
fn url_document(name: &str, url: &str) -> PathBuf {
    let input = scratch_dir(name).join("doc.md");
    std::fs::write(
        &input,
        format!("# H\n\n![A plot]({url})\n\nThe same ![plot]({url}) inline.\n"),
    )
    .unwrap();
    input
}

/// **The observable Phase 4 produces.** With `--fetch`, a document naming an
/// image by URL writes a PDF, and a URL named twice is fetched once.
#[test]
fn with_fetch_a_url_image_is_downloaded_once_and_converts() {
    let dot = std::fs::read(fixture("dot.png")).unwrap();
    let (port, requests) = serve(move |_| Reply::ok(&dot));
    let input = url_document("fetch-ok", &format!("http://127.0.0.1:{port}/plot.png"));

    let out = run_fetching(&[input.as_ref(), "--fetch".as_ref()]);
    assert!(out.status.success(), "the run failed: {:?}", out);

    let bytes = std::fs::read(input.with_extension("pdf")).unwrap();
    assert!(bytes.starts_with(b"%PDF"), "the output is not a PDF");
    assert_eq!(requests.load(Ordering::SeqCst), 1, "one URL, one request");
}

/// Without `--fetch`, nothing is sent, and the refusal carries the hint that
/// names the flag.
#[test]
fn without_fetch_nothing_is_sent_and_the_hint_names_the_flag() {
    let (port, requests) = serve(|_| Reply::ok(b""));
    let url = format!("http://127.0.0.1:{port}/plot.png");
    let input = url_document("fetch-off", &url);

    let out = run_fetching(&[input.as_ref()]);
    assert_eq!(out.status.code(), Some(1), "the run: {:?}", out);
    assert_eq!(
        String::from_utf8(out.stderr).unwrap(),
        format!(
            "error: no image fetched for '{url}' at line 3\n\
             hint: pass --fetch to download images named by a URL\n"
        )
    );
    assert_eq!(requests.load(Ordering::SeqCst), 0, "a request was sent");
}

/// Only 2xx succeeds, and a failure names the status the way a reader knows it.
///
/// The 304 is the row `ureq`'s own default would have let through: it refuses
/// 4xx and 5xx only, and the empty body would have reached `core` as "does not
/// hold image data", which names the wrong problem.
#[test]
fn a_status_outside_2xx_fails_naming_the_code_and_its_reason() {
    for (status, name) in [
        ("404 Not Found", "fetch-404"),
        ("304 Not Modified", "fetch-304"),
    ] {
        let (port, _) = serve(move |_| Reply::status(status));
        let url = format!("http://127.0.0.1:{port}/plot.png");
        let input = url_document(name, &url);

        let out = run_fetching(&[input.as_ref(), "--fetch".as_ref()]);
        assert_eq!(out.status.code(), Some(1), "for {status}: {:?}", out);
        assert_eq!(
            String::from_utf8(out.stderr).unwrap(),
            format!("error: cannot fetch {url} for the image at line 3: {status}\n")
        );
    }
}

/// A fetch nothing answers fails naming the URL and the line.
#[test]
fn a_fetch_nothing_answers_fails_naming_the_url_and_the_line() {
    // Bound and dropped, so the port is known and nothing listens on it.
    let port = {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.local_addr().unwrap().port()
    };
    let url = format!("http://127.0.0.1:{port}/plot.png");
    let input = url_document("fetch-refused", &url);

    let out = run_fetching(&[input.as_ref(), "--fetch".as_ref()]);
    assert_eq!(out.status.code(), Some(1), "the run: {:?}", out);
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert!(
        stderr.starts_with(&format!(
            "error: cannot fetch {url} for the image at line 3: "
        )),
        "stderr: {stderr}"
    );
}

/// **The cap, at its boundary.** A body of exactly `FETCH_LIMIT` bytes gets
/// through, and `core` refuses the zeros as no image. One byte more is refused
/// by the cap, in the CLI's own words.
#[test]
fn the_cap_lets_exactly_twenty_megabytes_through_and_not_one_byte_more() {
    for (len, name) in [
        (FETCH_LIMIT, "fetch-at-cap"),
        (FETCH_LIMIT + 1, "fetch-over-cap"),
    ] {
        let (port, _) = serve(move |_| Reply::ok(&vec![0; len]));
        let url = format!("http://127.0.0.1:{port}/plot.png");
        let input = url_document(name, &url);

        let out = run_fetching(&[input.as_ref(), "--fetch".as_ref()]);
        assert_eq!(out.status.code(), Some(1), "for {len} bytes: {:?}", out);
        let expected = if len == FETCH_LIMIT {
            format!("error: image file '{url}' at line 3 does not hold image data\n")
        } else {
            format!("error: cannot fetch {url} for the image at line 3: larger than 20 MB\n")
        };
        assert_eq!(String::from_utf8(out.stderr).unwrap(), expected);
    }
}

/// Ten redirects are followed and an eleventh is not, which pins the limit at
/// exactly 10.
#[test]
fn ten_redirects_are_followed_and_an_eleventh_is_not() {
    let dot = std::fs::read(fixture("dot.png")).unwrap();
    let (port, _) =
        serve(
            move |path| match path.strip_prefix("/r/").and_then(|n| n.parse::<u32>().ok()) {
                Some(n) if n > 0 => Reply {
                    status: "302 Found",
                    headers: vec![("Location", format!("/r/{}", n - 1))],
                    body: Vec::new(),
                },
                _ => Reply::ok(&dot),
            },
        );

    for (hops, succeeds) in [(10, true), (11, false)] {
        let input = url_document(
            &format!("fetch-redirect-{hops}"),
            &format!("http://127.0.0.1:{port}/r/{hops}"),
        );
        let out = run_fetching(&[input.as_ref(), "--fetch".as_ref()]);
        assert_eq!(
            out.status.success(),
            succeeds,
            "{hops} redirects: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

/// A gzip body is handed on as it arrived, not decoded.
///
/// `dot.png.gz` carries the gzip magic, so `core` passes it as SVGZ — its own
/// recorded limit for bytes corrupt past their marker — and Typst's SVG reader
/// refuses what is inside. A build with `ureq`'s `gzip` on would decode it to
/// `dot.png` and exit 0, so this tells the two apart.
#[test]
fn a_gzip_body_is_handed_on_undecoded() {
    let gz = std::fs::read(fixture("dot.png.gz")).unwrap();
    let (port, _) = serve(move |_| Reply {
        status: "200 OK",
        headers: vec![("Content-Encoding", "gzip".to_string())],
        body: gz.clone(),
    });
    let input = url_document("fetch-gzip", &format!("http://127.0.0.1:{port}/plot.png"));

    let out = run_fetching(&[input.as_ref(), "--fetch".as_ref()]);
    assert_eq!(out.status.code(), Some(1), "the run: {:?}", out);
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert!(
        stderr.starts_with("error: typst compilation failed"),
        "stderr: {stderr}"
    );
}

/// `--emit-typst` fetches nothing, with `--fetch` or without it, just as it
/// reads no image file.
#[test]
fn emit_typst_fetches_nothing_even_with_fetch() {
    let (port, requests) = serve(|_| Reply::ok(b""));
    let input = url_document("fetch-emit", &format!("http://127.0.0.1:{port}/plot.png"));

    let out = run_fetching(&[input.as_ref(), "--emit-typst".as_ref(), "--fetch".as_ref()]);
    assert!(out.status.success(), "the run failed: {:?}", out);
    assert_eq!(requests.load(Ordering::SeqCst), 0, "a request was sent");
}

/// A document, its bibliography and the PDF that carries the reference list.
///
/// The second channel the caller reads, tested the way the image channel
/// already is: the file travels beside the document, and the binary is what
/// opens it.
#[test]
fn a_document_and_its_bibliography_convert() {
    let dir = scratch_dir("citations-doc");
    let input = dir.join("citations.md");
    std::fs::copy(fixture("citations.md"), &input).unwrap();
    std::fs::copy(fixture("refs.yml"), dir.join("refs.yml")).unwrap();

    let out = run(&[input.as_ref()]);
    assert!(out.status.success(), "the run failed: {:?}", out);

    let bytes = std::fs::read(input.with_extension("pdf")).unwrap();
    assert!(bytes.starts_with(b"%PDF"), "the output is not a PDF");
}

/// The same document beside no bibliography at all.
///
/// `refs.yml` sits in `tests/fixtures` next to the fixture, so this runs from a
/// scratch directory holding the document alone.
#[test]
fn a_missing_bibliography_file_names_the_path_the_line_and_the_reason() {
    let dir = scratch_dir("citations-alone");
    let input = dir.join("citations.md");
    std::fs::copy(fixture("citations.md"), &input).unwrap();

    let out = run(&[input.as_ref()]);
    assert!(!out.status.success(), "the run should have failed");

    let stderr = String::from_utf8(out.stderr).unwrap();
    assert!(stderr.contains("refs.yml"), "stderr: {stderr}");
    assert!(stderr.contains("line 3"), "stderr: {stderr}");
    assert!(stderr.contains("os error"), "stderr: {stderr}");
}

/// Emission needs paths and no bytes on either channel, so the flag works on
/// the document whose bibliography is not beside it.
#[test]
fn emit_typst_reads_no_bibliography() {
    let dir = scratch_dir("citations-emit");
    let input = dir.join("citations.md");
    std::fs::copy(fixture("citations.md"), &input).unwrap();

    let out = run(&[input.as_ref(), "--emit-typst".as_ref()]);
    assert!(out.status.success(), "the run failed: {:?}", out);

    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(
        stdout.contains(r#"#cite(label("DBLP:books/lib/Knuth86a"))"#),
        "stdout: {stdout}"
    );
    assert!(
        stdout.contains(r#"#bibliography("refs.yml", title: none)"#),
        "stdout: {stdout}"
    );
}

/// A key the bibliography does not hold exits non-zero and names its line.
///
/// **On a compile run, and that is the assertion.** Both of this phase's
/// refusals need the bibliography's bytes, so neither can run on `--emit-typst`
/// — which is correct, and which `emit_typst_reads_no_bibliography` above pins
/// from the other side. Without the check the same run prints Typst's own
/// ``typst compilation failed: citation key `nosuchkey` is not present in the
/// bibliography``: the key, and no line.
#[test]
fn an_absent_key_exits_non_zero_and_names_the_key_and_the_line() {
    let dir = scratch_dir("citations-absent");
    let input = dir.join("absent.md");
    std::fs::write(
        &input,
        "---\ntitle: T\nbibliography: refs.yml\n---\n\n# H\n\nA cite [@nosuchkey] here.\n",
    )
    .unwrap();
    std::fs::copy(fixture("refs.yml"), dir.join("refs.yml")).unwrap();

    let out = run(&[input.as_ref()]);
    assert!(!out.status.success(), "the run should have failed");

    let stderr = String::from_utf8(out.stderr).unwrap();
    assert!(
        stderr.contains("citation error at line 8"),
        "stderr: {stderr}"
    );
    assert!(stderr.contains("nosuchkey"), "stderr: {stderr}");
    assert!(
        !stderr.contains("typst compilation failed"),
        "the Typst diagnostic still escapes: {stderr}"
    );
}

/// Each citation the dialect refuses exits non-zero and prints its sentence.
///
/// Read here as a user reads them, rather than only as an `Error` value: a
/// form over a group, which is refused because a form names one source; the
/// locator Pandoc spells and this dialect does not read; and a citation in a
/// document that names no bibliography. The group and the suppressed author
/// were rows here until `mpdf-007` Phase 5 landed both.
#[test]
fn each_refused_citation_exits_non_zero_and_names_its_payload() {
    for (body, needle) in [
        ("A cite [@smith2020] here.", "names no bibliography"),
        ("Several [+@a; @b] here.", "puts a form on several sources"),
        ("A locator [@k, p. 33] here.", "carries a locator"),
    ] {
        let input = scratch(&format!("refused-{}.md", needle.replace(' ', "-")));
        std::fs::write(&input, format!("# H\n\n{body}\n")).unwrap();

        let out = run(&[input.as_ref()]);
        assert!(!out.status.success(), "the run should have failed: {body}");

        let stderr = String::from_utf8(out.stderr).unwrap();
        assert!(
            stderr.contains("citation error at line 3"),
            "stderr: {stderr}"
        );
        assert!(stderr.contains(needle), "stderr: {stderr}");
    }
}

/// Emission needs paths and no bytes, so the flag works on the same document
/// whose second image is absent.
#[test]
fn emit_typst_reads_no_image() {
    let out = run(&[fixture("figure.md").as_ref(), "--emit-typst".as_ref()]);
    assert!(out.status.success(), "the run failed: {:?}", out);

    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(stdout.contains(r#"#image("dot.png""#), "stdout: {stdout}");
    assert!(
        stdout.contains(r#"#box(image("figures/mark.svg""#),
        "stdout: {stdout}"
    );
}

#[test]
fn an_unknown_frontmatter_key_exits_non_zero_and_names_it() {
    let out = run(&[fixture("unknown_key.md").as_ref()]);
    assert!(!out.status.success(), "the run should have failed");

    let stderr = String::from_utf8(out.stderr).unwrap();
    assert!(stderr.contains("subtitle"), "stderr: {stderr}");
    assert!(stderr.contains("line 3"), "stderr: {stderr}");
}

/// A look outside the set exits non-zero, names the key, and lists the names.
///
/// The author who guessed a name needs both halves at the terminal: which key
/// was wrong, and which names would have worked.
#[test]
fn a_template_name_outside_the_set_exits_non_zero_and_lists_the_names() {
    let out = run(&[fixture("unknown_template.md").as_ref()]);
    assert!(!out.status.success(), "the run should have failed");

    let stderr = String::from_utf8(out.stderr).unwrap();
    for needle in [
        "template",
        "article",
        "press-release",
        "book",
        "novel",
        "thesis",
        "line 3",
    ] {
        assert!(stderr.contains(needle), "stderr: {stderr}");
    }
}

/// A press release writes a PDF, not just Typst source.
///
/// This is the phase's observable at the binary level: one changed frontmatter
/// line, a second look on the page.
#[test]
fn a_press_release_writes_a_pdf() {
    let output = scratch("press-release.pdf");
    let out = run(&[
        fixture("press_release.md").as_ref(),
        "-o".as_ref(),
        output.as_ref(),
    ]);
    assert!(out.status.success(), "the run failed: {:?}", out);

    let bytes = std::fs::read(&output).unwrap();
    assert!(bytes.starts_with(b"%PDF"), "the output is not a PDF");
}

/// The file the binary writes is the bytes the library makes, exactly.
///
/// This is one half of `mpdf-003`'s Phase 3 gate, and it lives here because
/// `CARGO_BIN_EXE_md2pdf` is set only for integration tests of the package that
/// defines that binary. The other half is in `app/src/preview.rs`, where the
/// desktop export writes what its pane holds; the two meet at an in-test
/// `md2pdf_core::md_to_pdf` call, which each of them makes over assets it read
/// itself. The claim they compose is that both front ends produce one file.
///
/// It runs in a scratch directory because the binary's default output path and
/// the desktop export's default output path are the same path.
#[test]
fn the_binarys_file_is_byte_identical_to_the_librarys_bytes() {
    let dir = scratch_dir("byte-identity");
    let input = dir.join("article.md");
    std::fs::copy(sample("article.md"), &input).unwrap();
    std::fs::copy(sample("pipeline.svg"), dir.join("pipeline.svg")).unwrap();
    std::fs::copy(sample("check.svg"), dir.join("check.svg")).unwrap();

    let out = run(&[input.as_ref()]);
    assert!(out.status.success(), "the run failed: {:?}", out);
    let written = std::fs::read(input.with_extension("pdf")).unwrap();

    // The assets are read here rather than by `read_assets`, which is the
    // reader under test: a comparison fed by it would only prove it agrees
    // with itself. `samples/article.md` names each figure once, so there is no
    // dedup subtlety to mirror.
    let markdown = std::fs::read_to_string(&input).unwrap();
    let assets: Vec<md2pdf_core::Asset> = ["pipeline.svg", "check.svg"]
        .into_iter()
        .map(|name| md2pdf_core::Asset {
            path: name.to_string(),
            bytes: std::fs::read(dir.join(name)).unwrap(),
        })
        .collect();

    assert_eq!(written, md2pdf_core::md_to_pdf(&markdown, &assets).unwrap());
}

/// A frontmatter document writes a PDF, not just Typst source.
#[test]
fn a_frontmatter_document_writes_a_pdf() {
    let output = scratch("columns.pdf");
    let out = run(&[
        fixture("single_column.md").as_ref(),
        "-o".as_ref(),
        output.as_ref(),
    ]);
    assert!(out.status.success(), "the run failed: {:?}", out);

    let bytes = std::fs::read(&output).unwrap();
    assert!(bytes.starts_with(b"%PDF"), "the output is not a PDF");
}

/// A document with formulas converts, and the PDF carries them.
///
/// `mpdf-004`'s observable at the CLI level: a document that exited non-zero
/// before this phase now produces a PDF.
#[test]
fn a_document_with_formulas_writes_a_pdf() {
    let out_path = scratch("math.pdf");
    let out = run(&[
        fixture("math.md").as_ref(),
        "-o".as_ref(),
        out_path.as_ref(),
    ]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let bytes = std::fs::read(&out_path).unwrap();
    assert!(bytes.starts_with(b"%PDF"), "the output is not a PDF");
}

/// Every shape the dialect refuses inside a formula exits non-zero at the CLI,
/// naming the LaTeX the author typed and its line.
///
/// The library test of the same name proves the error; this one proves the user
/// sees it. The documents are written here rather than kept as fixtures because
/// each is one line long and the set is the point, not the files.
#[test]
fn each_refused_formula_exits_non_zero_and_names_its_latex() {
    for (name, span, named) in [
        (
            "math_includegraphics.md",
            r"\includegraphics{fig.png}",
            r"\includegraphics",
        ),
        ("math_label.md", r"\label{eq}", r"\label"),
        (
            "math_itemize.md",
            r"\begin{itemize}\item a\end{itemize}",
            "itemize",
        ),
        ("math_unknown.md", r"\notacommand", r"\notacommand"),
        ("math_percent.md", "x = 100 % of y", "%"),
        ("math_text.md", r"\text{a}", r"\text"),
    ] {
        let path = scratch(name);
        std::fs::write(&path, format!("# H\n\nA ${span}$ here.\n")).unwrap();

        let out = run(&[path.as_ref()]);
        assert!(!out.status.success(), "{name} should have failed");

        let stderr = String::from_utf8(out.stderr).unwrap();
        assert!(stderr.contains(named), "{name} stderr: {stderr}");
        assert!(stderr.contains("line 3"), "{name} stderr: {stderr}");
    }
}

/// A master and the three files it names, converted from the disk they sit on.
///
/// The library gate covers the join; this one covers the pass that finds the
/// files. `read_sections` resolves each path against the master's directory and
/// reads them before the images, so the whole document exists before anything is
/// asked about it.
///
/// **The figures sit in `sections/`, beside the files that name them**, which is
/// the layout this phase exists for. `read_assets` is unedited: `core` writes
/// `sections/dot.png` into the shopping list, and joining that against the
/// master's directory finds it.
#[test]
fn a_master_and_its_sections_convert() {
    let dir = scratch_dir("multi-file");
    std::fs::create_dir_all(dir.join("sections")).unwrap();

    let input = dir.join("multi_file.md");
    std::fs::copy(fixture("multi_file.md"), &input).unwrap();
    for name in ["introduction.md", "method.md", "results.md"] {
        std::fs::copy(
            fixture(&format!("sections/{name}")),
            dir.join("sections").join(name),
        )
        .unwrap();
    }
    for name in ["dot.png", "mark.svg"] {
        std::fs::copy(
            fixture(&format!("sections/{name}")),
            dir.join("sections").join(name),
        )
        .unwrap();
    }

    let out = run(&[input.as_ref()]);
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    let pdf = std::fs::read(dir.join("multi_file.pdf")).unwrap();
    assert!(pdf.starts_with(b"%PDF"), "not a PDF");
}

/// A section names a figure that sits beside the master, and it is found there.
///
/// **The observable `mpdf-008` Phase 5 produces.** `../figures/plot.svg` written
/// in `sections/one.md` is prefixed to `sections/../figures/plot.svg`, which lands
/// on `figures/plot.svg`, and it is the landing place the dialect judges rather
/// than the segments it is spelled with.
///
/// **`read_assets` is unedited, and that is the point of running this at the CLI
/// rather than only in the library.** `core` writes the normalised path into the
/// shopping list, so joining it against the master's directory finds the file — a
/// path still carrying `..` would have been joined just as happily, but the
/// identity `collect` keys on would have differed from the master's own spelling.
#[test]
fn a_section_may_name_a_figure_beside_the_master() {
    let dir = scratch_dir("multi-file-neighbour");
    std::fs::create_dir_all(dir.join("sections")).unwrap();
    std::fs::create_dir_all(dir.join("figures")).unwrap();

    let input = dir.join("master.md");
    std::fs::write(&input, "---\ntitle: A Report\n---\n\n[](sections/one.md)\n").unwrap();
    std::fs::write(
        dir.join("sections/one.md"),
        "# One\n\n![A plot](../figures/plot.svg)\n",
    )
    .unwrap();
    std::fs::copy(fixture("mark.svg"), dir.join("figures/plot.svg")).unwrap();

    let out = run(&[input.as_ref(), "--emit-typst".as_ref()]);
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let source = String::from_utf8(out.stdout).unwrap();
    assert!(
        source.contains(r#"image("figures/plot.svg", alt: "A plot")"#),
        "source: {source}"
    );

    let out = run(&[input.as_ref()]);
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let pdf = std::fs::read(dir.join("master.pdf")).unwrap();
    assert!(pdf.starts_with(b"%PDF"), "not a PDF");
}

/// The same master beside no sections at all.
///
/// The third of the same sentence the image and the bibliography already print:
/// the resolved path, the line the master named it on, and the message the OS
/// gave. Not made byte-exact, for the reason the other two are not — the tail is
/// the operating system's own words.
#[test]
fn a_missing_section_file_names_the_path_the_line_and_the_reason() {
    let dir = scratch_dir("multi-file-alone");
    let input = dir.join("multi_file.md");
    std::fs::copy(fixture("multi_file.md"), &input).unwrap();

    let out = run(&[input.as_ref()]);
    assert!(!out.status.success(), "the run should have failed");

    let stderr = String::from_utf8(out.stderr).unwrap();
    assert!(
        stderr.contains("sections/introduction.md"),
        "stderr: {stderr}"
    );
    assert!(stderr.contains("line 7"), "stderr: {stderr}");
    assert!(stderr.contains("os error"), "stderr: {stderr}");
}

/// An error inside a section reaches the terminal naming that section's file.
///
/// The whole sentence, because the phrasing is what the phase delivers: the
/// author is sent to a line they can find, in a file they wrote.
#[test]
fn an_error_inside_a_section_reaches_stderr_naming_that_file() {
    let dir = scratch_dir("multi-file-refused");
    std::fs::create_dir_all(dir.join("sections")).unwrap();

    let input = dir.join("master.md");
    std::fs::write(&input, "[](sections/one.md)\n\n[](sections/two.md)\n").unwrap();
    std::fs::write(dir.join("sections/one.md"), "# One\n\nA paragraph.\n").unwrap();
    std::fs::write(
        dir.join("sections/two.md"),
        "# Two\n\nA formula $\\undefinedcmd$ here.\n",
    )
    .unwrap();

    let out = run(&[input.as_ref()]);
    assert!(!out.status.success(), "the run should have failed");

    assert_eq!(
        String::from_utf8(out.stderr).unwrap(),
        "error: math error in sections/two.md at line 3: unsupported command '\\undefinedcmd'\n"
    );
}

// -- diagrams -----------------------------------------------------------------

/// A document whose `mermaid` fences become diagrams converts from disk.
#[test]
fn a_document_with_diagrams_writes_a_pdf() {
    let out_path = scratch("diagrams.pdf");
    let out = run(&[
        fixture("diagrams.md").as_ref(),
        "-o".as_ref(),
        out_path.as_ref(),
    ]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let bytes = std::fs::read(&out_path).unwrap();
    assert!(bytes.starts_with(b"%PDF"), "the output is not a PDF");
}

/// Every refusal `mpdf-012`'s error table gates exits non-zero at the CLI,
/// naming what was refused and its line.
///
/// The library test `every_diagram_refusal_names_what_and_where` proves the
/// error; this one proves the user sees it. The fence stands on line 3 of every
/// document `block` builds, so the block's own lines are 4 onward.
#[test]
fn each_refused_diagram_exits_non_zero_and_names_its_line() {
    const F: &str = "```";
    let block = |body: &str| format!("# H\n\n{F}mermaid\n{body}\n{F}\n");

    for (name, md, line, named) in [
        (
            "diagram_gantt.md",
            block("gantt\n    title A plan\n    section One\n    Task :a1, 2026-01-01, 3d"),
            4,
            "diagram type 'gantt' is not supported",
        ),
        (
            "diagram_flowchat.md",
            block("flowchat LR\n    a --> b"),
            3,
            "no diagram type is recognised",
        ),
        (
            "diagram_empty.md",
            format!("# H\n\n{F}mermaid\n{F}\n"),
            3,
            "no diagram type is recognised",
        ),
        (
            "diagram_syntax.md",
            block("sequenceDiagram\n    A->>B: hello\n    A->>: missing\n    B-->>A: hi"),
            6,
            "Diagram parse error (sequence)",
        ),
        (
            "diagram_init.md",
            block("%%{init: {\"theme\": \"dark\"}}%%\nflowchart LR\n    a --> b"),
            4,
            "directive '%%{'",
        ),
        (
            "diagram_malformed.md",
            block("%%{init: {\"theme\": }}%%\nflowchart LR\n    a --> b"),
            4,
            "directive '%%{'",
        ),
        (
            "diagram_same_line.md",
            block("flowchart LR\n    a --> b %%{init: {\"theme\": \"dark\"}}%%"),
            5,
            "directive '%%{'",
        ),
        (
            "diagram_in_comment.md",
            block("flowchart LR\n    %% a note %%{init: {\"theme\": \"dark\"}}%%\n    a --> b"),
            5,
            "directive '%%{'",
        ),
        (
            "diagram_front.md",
            block("---\ntitle: A plan\n---\nflowchart LR\n    a --> b"),
            4,
            "front matter is not allowed",
        ),
        (
            "diagram_list.md",
            format!("# H\n\n- item\n\n  {F}mermaid\n  flowchart LR\n      a --> b\n  {F}\n"),
            5,
            "inside a list item",
        ),
        (
            "diagram_quote.md",
            format!("# H\n\n> {F}mermaid\n> flowchart LR\n>     a --> b\n> {F}\n"),
            3,
            "inside a block quote",
        ),
        (
            "diagram_footnote.md",
            format!(
                "# H\n\nText.[^n]\n\n[^n]: A note.\n\n    {F}mermaid\n    flowchart LR\n        a --> b\n    {F}\n"
            ),
            7,
            "inside a footnote definition",
        ),
        (
            "diagram_group.md",
            format!(
                "# H\n\n:::\n\n{F}mermaid\nflowchart LR\n    a --> b\n{F}\n\n![b](dot.png)\n\n: Two.\n\n:::\n"
            ),
            5,
            "inside a figure group",
        ),
    ] {
        let path = scratch(name);
        std::fs::write(&path, md).unwrap();

        let out = run(&[path.as_ref()]);
        assert!(!out.status.success(), "{name} should have failed");

        let stderr = String::from_utf8(out.stderr).unwrap();
        assert!(stderr.contains("diagram error"), "{name} stderr: {stderr}");
        assert!(stderr.contains(named), "{name} stderr: {stderr}");
        assert!(
            stderr.contains(&format!("at line {line}:")),
            "{name} stderr: {stderr}"
        );
    }
}

/// A diagram refused inside a section file names that file at the terminal.
#[test]
fn a_diagram_refused_in_a_section_names_the_section() {
    let dir = scratch_dir("diagram-in-a-section");
    std::fs::create_dir_all(dir.join("sections")).unwrap();

    let input = dir.join("master.md");
    std::fs::write(&input, "[](sections/one.md)\n").unwrap();
    std::fs::write(
        dir.join("sections/one.md"),
        "# One\n\n```mermaid\ngantt\n    title A plan\n```\n",
    )
    .unwrap();

    let out = run(&[input.as_ref()]);
    assert!(!out.status.success(), "the run should have failed");

    assert_eq!(
        String::from_utf8(out.stderr).unwrap(),
        "error: diagram error in sections/one.md at line 4: diagram type 'gantt' is not \
         supported; the supported types are flowchart, graph, sequenceDiagram, classDiagram, \
         classDiagram-v2, stateDiagram, stateDiagram-v2 and erDiagram\n"
    );
}

// -- the licences the binary carries ----------------------------------------

/// A file this repository holds, read off disk rather than compiled in.
///
/// The point of reading them here is that the binary compiles them in: a test
/// that used the same `include_str!` would agree with the binary about a file
/// that had been truncated, reordered or dropped.
fn licence_file(relative: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()))
}

/// The four parts, assembled the way the phase pins them.
fn expected_licences() -> String {
    [
        licence_file("LICENSE"),
        format!("OFL.txt\n{}", licence_file("../core/assets/fonts/OFL.txt")),
        format!(
            "GUST-FONT-LICENSE.txt\n{}",
            licence_file("../core/assets/fonts/GUST-FONT-LICENSE.txt")
        ),
        licence_file("THIRD-PARTY-LICENSES.md"),
    ]
    .join("\n\n")
}

/// The flag runs without a document, and the document still runs without it.
///
/// `extra.md` does not exist in this tree and must not be created: the clause
/// is that the arm returns before anything is read, and against a file that
/// exists it would prove only that parsing succeeded. A bare `md2pdf` still
/// exits non-zero, on clap's own message, which is what the optional field
/// keeps rather than acquires.
///
/// **This is the test that holds the bare flag's stdout**, so the notice's
/// shape is pinned here: bounded at both ends, short enough to read at a
/// terminal, and not the texts. That last clause is the swap detector — the
/// four files carry `SIL OPEN FONT LICENSE` and the notice does not, so two
/// arms exchanged fail this test and
/// `licences_print_the_four_files_byte_for_byte` both.
#[test]
fn licences_run_without_a_document_and_a_document_runs_without_them() {
    let out = run(&["--licenses".as_ref()]);
    assert!(out.status.success(), "the run failed: {:?}", out);

    let notice = String::from_utf8(out.stdout).unwrap();
    let lines: Vec<&str> = notice.lines().collect();
    assert!(
        lines.len() <= 50,
        "the notice runs to {} lines",
        lines.len()
    );
    assert_eq!(
        lines.first().copied(),
        Some("md2pdf — its own source is MIT.")
    );
    assert_eq!(
        lines.last().copied(),
        Some("This records provenance and is not legal advice.")
    );
    assert!(
        !notice.contains("SIL OPEN FONT LICENSE"),
        "the bare flag printed the texts: {notice}"
    );

    // Both positionals are ignored and both print the same thing. The second is
    // the cost `require_equals` accepts, named: `--licenses full` with a space
    // ignores `full` exactly as the first ignores `extra.md`.
    for beside in ["extra.md", "full"] {
        let out = run(&["--licenses".as_ref(), beside.as_ref()]);
        assert!(
            out.status.success(),
            "a positional beside the flag should be ignored: {:?}",
            out
        );
        assert_eq!(
            String::from_utf8(out.stdout).unwrap(),
            notice,
            "`--licenses {beside}` printed something other than the notice"
        );
    }

    // A value outside the set is clap's own refusal, and it names both.
    let bogus = run(&["--licenses=bogus".as_ref()]);
    assert_eq!(
        bogus.status.code(),
        Some(2),
        "stderr: {}",
        String::from_utf8_lossy(&bogus.stderr)
    );
    let stderr = String::from_utf8(bogus.stderr).unwrap();
    for value in ["notice", "full"] {
        assert!(stderr.contains(value), "stderr: {stderr}");
    }

    let bare = run(&[]);
    assert!(
        !bare.status.success(),
        "a bare invocation should still be refused"
    );
}

/// The count of faces as the notice spells it: a word, then `face` or `faces`.
///
/// The prose is derived from the count rather than checked beside it, so a
/// directory that gained a face and a notice still reading `five faces` fails
/// rather than passing on a number nobody re-read.
fn faces(count: usize) -> String {
    let word = ["zero", "one", "two", "three", "four", "five", "six"]
        .get(count)
        .unwrap_or_else(|| panic!("the notice has no word for {count} faces"));
    if count == 1 {
        format!("{word} face")
    } else {
        format!("{word} faces")
    }
}

/// Every fact in the notice is derived from the file or the directory that
/// holds it, never copied beside it.
///
/// The notice is hand-written prose, which is the shape that rots: a version
/// bumped in the generated table, a crate added to the resolve or a face added
/// to `core/assets/fonts/` leaves a sentence quietly false. So nothing here is
/// a literal that could have been typed twice — each expectation is read off
/// the source the sentence claims to be about, and the notice is searched for
/// the result.
///
/// **The copyleft clause is the one that most needs this**, and
/// `copyleft_findings` holds it: the notice's account of copyleft is a claim
/// about a resolve of several hundred crates that no author will re-audit by
/// hand.
#[test]
fn the_notice_states_the_facts_the_table_and_the_font_directory_hold() {
    let out = run(&["--licenses".as_ref()]);
    assert!(out.status.success(), "the run failed: {:?}", out);
    let notice = String::from_utf8(out.stdout).unwrap();

    // Every table row, as its three cells. Read off disk, for `licence_file`'s
    // reason: a test compiling the same file in would agree with the binary
    // about a table that had been truncated.
    let table = licence_file("THIRD-PARTY-LICENSES.md");
    let rows: Vec<Vec<&str>> = table
        .lines()
        .filter(|line| line.starts_with("| `"))
        .map(|line| line.trim_matches('|').split('|').map(str::trim).collect())
        .collect();
    assert!(
        rows.len() > 300,
        "the table did not parse: {} rows",
        rows.len()
    );

    let version_of = |name: &str| -> &str {
        rows.iter()
            .find(|row| row[0] == format!("`{name}`"))
            .unwrap_or_else(|| panic!("{name} is not in the table"))[1]
    };

    let terms: BTreeSet<&str> = rows.iter().flat_map(|row| terms_of(row[2])).collect();
    assert!(
        !terms.is_empty(),
        "no licence terms parsed out of the table"
    );

    for term in &terms {
        assert!(
            notice.contains(term),
            "the table lists {term} and the notice does not name it"
        );
    }
    let findings = copyleft_findings(&rows, &notice);
    assert!(findings.is_empty(), "{findings:#?}");

    for fact in [
        format!("Typst {}", version_of("typst")),
        format!("mitex {}", version_of("mitex")),
        format!("merman {}", version_of("merman")),
        format!("the {} crates", rows.len()),
    ] {
        assert!(notice.contains(&fact), "the notice does not say {fact:?}");
    }

    // The faces, from the directory the binary embeds them from. `../core` is
    // the path `expected_licences` already reaches through.
    let fonts = Path::new(env!("CARGO_MANIFEST_DIR")).join("../core/assets/fonts");
    let (mut libertinus, mut newcm) = (0usize, 0usize);
    for entry in std::fs::read_dir(&fonts).unwrap() {
        let name = entry.unwrap().file_name().to_string_lossy().into_owned();
        if !name.ends_with(".otf") {
            continue;
        }
        libertinus += usize::from(name.starts_with("Libertinus"));
        newcm += usize::from(name.starts_with("NewCMMath"));
    }

    for fact in [
        faces(libertinus),
        faces(newcm),
        "NewCMMath-Regular".to_string(),
        "SIL Open Font License 1.1".to_string(),
        "GUST Font License".to_string(),
    ] {
        assert!(notice.contains(&fact), "the notice does not say {fact:?}");
    }
}

/// The terms a licence expression names, each a slice of the cell.
///
/// Splitting on the four separators and trimming the parentheses an `AND` puts
/// around an `OR` is what turns `(MIT OR Apache-2.0) AND Unicode-3.0` into
/// three. **Trimming is load-bearing**: `fnv`'s cell is `Apache-2.0 / MIT`,
/// spaces about the slash, and untrimmed it yields two terms that are nobody's
/// licence.
fn terms_of(cell: &str) -> Vec<&str> {
    let split = cell
        .replace(" OR ", "\u{1}")
        .replace(" AND ", "\u{1}")
        .replace(" WITH ", "\u{1}")
        .replace('/', "\u{1}");
    let mut terms = Vec::new();
    for piece in split.split('\u{1}') {
        let term = piece.trim().trim_matches(['(', ')']).trim();
        if !term.is_empty() {
            // The borrow has to outlive `split`, and every term is a slice of
            // the original cell: find it there.
            let start = cell.find(term).expect("a term the cell does not hold");
            terms.push(&cell[start..start + term.len()]);
        }
    }
    terms
}

/// Everything the table and the notice say about copyleft that they must not.
///
/// `mpdf-012` let MPL-2.0 into the tree, through the four crates Cloudflare's
/// `lol_html` brings under merman, and its §2 settled what may follow: MPL-2.0
/// is copyleft per file, it is accepted, and a crate under it is named in the
/// notice, which says where its source is. So there are three findings:
///
/// - **a term containing `GPL`, `MPL`, `EUPL`, `CDDL`, `EPL` or `OSL` that is
///   not exactly `MPL-2.0`** — `contains`, so an `LGPL-2.1` is caught, and
///   case-sensitively over the terms rather than the rows: a case-insensitive
///   sweep over whole rows hits the crate *names* `simplecss`,
///   `thiserror-impl`, `unic-langid-impl` and `unic-langid-macros-impl`, none
///   of which is a licence;
/// - **an MPL-2.0 crate the notice does not name**, as a whole word, so that
///   `cssparser-macros` in the prose does not stand in for `cssparser`;
/// - **the sentence `mpdf-001` Phase 14 wrote**, "None is copyleft", which a
///   notice naming an MPL-2.0 crate may no longer carry.
///
/// A function rather than inline assertions so that
/// `the_copyleft_check_fails_each_way_it_is_meant_to` can hand it a table
/// this tree does not hold.
fn copyleft_findings(rows: &[Vec<&str>], notice: &str) -> Vec<String> {
    let words: BTreeSet<&str> = notice
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_'))
        .collect();
    let mut findings = Vec::new();
    for row in rows {
        let name = row[0].trim_matches('`');
        for term in terms_of(row[2]) {
            if !["GPL", "MPL", "EUPL", "CDDL", "EPL", "OSL"]
                .iter()
                .any(|copyleft| term.contains(copyleft))
            {
                continue;
            }
            if term != "MPL-2.0" {
                findings.push(format!(
                    "`{name}` is under {term}, and MPL-2.0 is the one copyleft term accepted"
                ));
            } else if !words.contains(name) {
                findings.push(format!(
                    "`{name}` is MPL-2.0 and the notice does not name it"
                ));
            }
        }
    }
    if notice.contains("None is copyleft") {
        findings.push("the notice still says \"None is copyleft\"".to_string());
    }
    findings
}

/// The check fails in each of the three ways `mpdf-012`'s §2 says it must.
///
/// The real table passes it, which alone would pass a check that finds
/// nothing. So each failure is handed to it here, one at a time, over a table
/// and a notice that pass until the one change is made.
#[test]
fn the_copyleft_check_fails_each_way_it_is_meant_to() {
    let notice = "Of those, cssparser and selectors are MPL-2.0, which is copyleft per file.";
    let clean: Vec<Vec<&str>> = vec![
        vec!["`cssparser`", "0.36.0", "MPL-2.0"],
        vec!["`selectors`", "0.37.0", "MPL-2.0"],
        vec!["`fnv`", "1.0.7", "Apache-2.0 / MIT"],
    ];
    assert_eq!(copyleft_findings(&clean, notice), Vec::<String>::new());

    let mut gpl = clean.clone();
    gpl.push(vec!["`readline`", "8.2.0", "LGPL-2.1-or-later OR MIT"]);
    assert_eq!(
        copyleft_findings(&gpl, notice).len(),
        1,
        "an LGPL row passed"
    );

    // A prefix of a name the notice does carry, which is what the whole-word
    // match is for.
    let mut unnamed = clean.clone();
    unnamed.push(vec!["`cssparser-macros`", "0.6.1", "MPL-2.0"]);
    let unnamed_notice = notice.replace("cssparser", "cssparser-macros");
    assert_eq!(
        copyleft_findings(&clean, &unnamed_notice).len(),
        1,
        "`cssparser-macros` stood in for `cssparser`"
    );
    assert_eq!(
        copyleft_findings(&unnamed, notice).len(),
        1,
        "an unnamed MPL row passed"
    );

    let stale = format!("{notice} None is copyleft, so what they ask for is attribution.");
    assert_eq!(
        copyleft_findings(&clean, &stale).len(),
        1,
        "the old sentence passed"
    );
}

/// What the full form prints is what the repository holds, byte for byte.
#[test]
fn licences_print_the_four_files_byte_for_byte() {
    let out = run(&["--licenses=full".as_ref()]);
    assert!(out.status.success(), "the run failed: {:?}", out);

    assert_eq!(String::from_utf8(out.stdout).unwrap(), expected_licences());
}

/// The text a reader actually needs is in it, which the byte comparison
/// cannot say: two wrong files assembled correctly pass that one.
///
/// One literal per file, and the fifth discriminates the maths font's licence
/// from the OFL the other five faces carry — a list with both entries pointing
/// at `OFL.txt` passes every other clause. The last three are `mpdf-012`'s: the
/// MPL-2.0 text, the heading `identify` files it under, and the renderer whose
/// tree brought it.
#[test]
fn licences_carry_the_text_a_reader_needs() {
    let out = run(&["--licenses=full".as_ref()]);
    let stdout = String::from_utf8(out.stdout).unwrap();

    for literal in [
        "MIT License",
        "SIL OPEN FONT LICENSE",
        "Apache License",
        "| `typst` | 0.15.1 | Apache-2.0 |",
        "of the GUST Font License",
        "Mozilla Public License Version 2.0",
        "### MPL-2.0",
        "| `merman` | 0.8.0-alpha.6 | MIT OR Apache-2.0 |",
    ] {
        assert!(stdout.contains(literal), "{literal:?} is not in the output");
    }

    // The MPL-2.0 crates are reproduced under the text above, not listed among
    // the crates whose text is missing, whose prose says they ship no licence
    // file: three of the four do.
    for name in ["cssparser", "cssparser-macros", "dtoa-short", "selectors"] {
        assert!(
            stdout.contains(&format!("| `{name}` | ")),
            "`{name}` is not in the table"
        );
        assert!(
            !stdout.contains(&format!("\n- `{name}` ")),
            "`{name}` is listed as a crate whose text is not reproduced"
        );
    }
}
