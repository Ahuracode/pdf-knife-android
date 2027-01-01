//! End-to-end: build a small PDF with lopdf and run real commands through the bridge,
//! checking that output is captured and files are written.

use lopdf::content::{Content, Operation};
use lopdf::{Document, Object, Stream, dictionary};

fn make_pdf(path: &std::path::Path) {
    let mut doc = Document::with_version("1.5");
    let pages_id = doc.new_object_id();
    let font_id = doc.add_object(dictionary! {"Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica"});
    let gs_id = doc.add_object(dictionary! {"Type" => "ExtGState", "ca" => 0.3, "CA" => 0.3});
    let resources_id = doc.add_object(dictionary! {
        "Font" => dictionary! {"F1" => font_id},
        "ExtGState" => dictionary! {"GS1" => gs_id},
    });
    let content = Content {
        operations: vec![
            Operation::new("BT", vec![]),
            Operation::new("Tf", vec!["F1".into(), 24.into()]),
            Operation::new("Td", vec![100.into(), 700.into()]),
            Operation::new("Tj", vec![Object::string_literal("Hello PDF Knife")]),
            Operation::new("ET", vec![]),
            Operation::new("q", vec![]),
            Operation::new("gs", vec!["GS1".into()]),
            Operation::new("BT", vec![]),
            Operation::new("Tf", vec!["F1".into(), 72.into()]),
            Operation::new("Td", vec![100.into(), 400.into()]),
            Operation::new("Tj", vec![Object::string_literal("CONFIDENTIAL")]),
            Operation::new("ET", vec![]),
            Operation::new("Q", vec![]),
        ],
    };
    let mut pages = Vec::new();
    for _ in 0..3 {
        let content_id = doc.add_object(Stream::new(dictionary! {}, content.encode().unwrap()));
        let page_id = doc.add_object(dictionary! {
            "Type" => "Page", "Parent" => pages_id, "Contents" => content_id,
            "Resources" => resources_id, "MediaBox" => vec![0.into(), 0.into(), 595.into(), 842.into()],
        });
        pages.push(page_id.into());
    }
    doc.objects.insert(pages_id, Object::Dictionary(dictionary! {"Type" => "Pages", "Kids" => pages, "Count" => 3}));
    let catalog_id = doc.add_object(dictionary! {"Type" => "Catalog", "Pages" => pages_id});
    doc.trailer.set("Root", catalog_id);
    doc.save(path).unwrap();
}

fn run(args: &[&str], dir: &std::path::Path) -> (i32, String) {
    let log = dir.join("log.txt");
    let code = pdfknife::run_captured(args.iter().map(|s| s.to_string()).collect(), log.to_str().unwrap());
    (code, std::fs::read_to_string(&log).unwrap_or_default())
}

#[test]
fn smoke() {
    let dir = std::env::temp_dir().join(format!("pdfknife-smoke-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let pdf = dir.join("in.pdf");
    make_pdf(&pdf);
    let p = pdf.to_str().unwrap();
    let out = dir.join("out.pdf");
    let o = out.to_str().unwrap();

    let (c, s) = run(&["doc-info", p], &dir);
    assert_eq!(c, 0, "{s}");
    assert!(!s.is_empty());

    let (c, s) = run(&["analyze", p, "--all-pages"], &dir);
    assert_eq!(c, 0, "{s}");
    assert!(s.contains("CONFIDENTIAL") || s.len() > 100, "{s}");

    let (c, s) = run(&["remove-watermark", "--input", p, "--output", o, "--all-pages"], &dir);
    assert_eq!(c, 0, "{s}");
    assert!(out.exists());

    let merged = dir.join("merged.pdf");
    let (c, s) = run(&["merge", p, o, "--pages=1", "--output", merged.to_str().unwrap()], &dir);
    assert_eq!(c, 0, "{s}");
    assert!(merged.exists());

    let (c, s) = run(&["--help"], &dir);
    assert_eq!(c, 0, "{s}");
    assert!(s.contains("remove-watermark"));

    let (c, s) = run(&["list-ops", "--bogus"], &dir);
    assert_eq!(c, 1);
    assert!(s.contains("خطا"), "{s}");

    let (c, s) = run(&["obj", "/does/not/exist.pdf", "--catalog"], &dir);
    assert_eq!(c, 1, "{s}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn native_panic_is_caught_and_logged() {
    let dir = std::env::temp_dir().join(format!("pdfknife-panic-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let log = dir.join("log.txt");
    pdf_knife::i18n::set_lang(pdf_knife::i18n::Lang::Fa);
    for verbose in [false, true] {
        pdfknife::set_verbose(verbose);
        let code = pdfknife::run_captured_with(|| panic!("boom from test"), log.to_str().unwrap());
        assert_eq!(code, pdfknife::EXIT_PANIC);
        let text = std::fs::read_to_string(&log).unwrap();
        // "PANIC" stays untranslated (the app recognizes failed runs by it); the rest is Persian
        assert!(text.contains("PANIC (هستهٔ بومی)") && text.contains("boom from test"), "{text}");
        assert_eq!(text.contains("ردیابی پشته (backtrace):"), verbose, "{text}");
    }
    pdfknife::set_verbose(false);
    // the bridge keeps working after a panic
    let code = pdfknife::run_captured(vec!["--version".into()], log.to_str().unwrap());
    assert_eq!(code, 0);
    let _ = std::fs::remove_dir_all(&dir);
}
