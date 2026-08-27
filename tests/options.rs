//! `Options` reach the PDF writer and nothing else.
//!
//! Every other format renders through the shared GFM serializer, which has no
//! switches, so the same options must leave its output untouched.

mod common;

use anydoc::{Options, to_markdown, to_markdown_with_options};
use common::fixture_root;
use std::path::PathBuf;

fn pdf() -> PathBuf {
    fixture_root().join("pdf").join("text.pdf")
}

const BOTH: Options = Options { page_markers: true, image_placeholders: true };

#[test]
fn the_default_options_convert_exactly_as_the_optionless_call_does() {
    for path in [pdf(), fixture_root().join("docx").join("text.docx")] {
        let plain = to_markdown(&path).unwrap();
        let defaulted = to_markdown_with_options(&path, Options::default()).unwrap();
        assert_eq!(plain, defaulted, "{}", path.display());
    }
}

#[test]
fn page_markers_open_each_pdf_page_and_count_from_one() {
    let markdown = to_markdown_with_options(pdf(), Options { page_markers: true, ..BOTH }).unwrap();
    assert!(markdown.starts_with("<!-- Page 1 -->"), "first marker opens the output");
    let markers: Vec<&str> =
        markdown.lines().filter(|line| line.starts_with("<!-- Page ")).collect();
    assert!(markers.len() > 1, "a multi-page fixture marks every page: {markers:?}");
    for (index, marker) in markers.iter().enumerate() {
        assert_eq!(*marker, format!("<!-- Page {} -->", index + 1));
    }
}

#[test]
fn image_placeholders_hold_the_image_position_in_the_reading_order() {
    let options = Options { image_placeholders: true, ..Options::default() };
    let markdown = to_markdown_with_options(pdf(), options).unwrap();
    let placeholder = markdown
        .lines()
        .find(|line| line.starts_with("![Image: "))
        .expect("the fixture's inline image keeps a placeholder");
    assert!(placeholder.ends_with("](image)"), "{placeholder}");
    // The fixture draws it under "Objects", so the placeholder has to land
    // after that heading and before the text box that follows it.
    let before = markdown.find("## Objects").expect("the section holding the image");
    let at = markdown.find(placeholder).unwrap();
    let after = markdown.find("Text box:").expect("the paragraph past the image");
    assert!(before < at && at < after, "placeholder out of order at {at}");
}

#[test]
fn neither_switch_shows_up_without_being_asked_for() {
    let markdown = to_markdown(pdf()).unwrap();
    assert!(!markdown.contains("<!-- Page "));
    assert!(!markdown.contains("![Image: "));
}

#[test]
fn options_leave_every_other_format_alone() {
    let root = fixture_root();
    let mut files = Vec::new();
    common::walk(&root, &mut files);
    for path in files {
        let rel = path.strip_prefix(&root).unwrap();
        // PDF is the one format that reads them; abuse/ shapes are for the
        // limit tests, not this one.
        if rel.starts_with("abuse") || rel.starts_with("pdf") {
            continue;
        }
        let Ok(plain) = to_markdown(&path) else { continue };
        let with_options = to_markdown_with_options(&path, BOTH).unwrap();
        assert_eq!(plain, with_options, "{}", rel.display());
    }
}
