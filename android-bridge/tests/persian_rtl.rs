//! Persian / right-to-left text extraction (port fix F6): a PDF that stores Persian text in
//! visual order (like OCR'd scans) must come out in logical reading order in every command that
//! shows or matches page text, and the output must not contain Chinese.

mod common;

use std::path::PathBuf;
use std::sync::Mutex;

static ORDER: Mutex<()> = Mutex::new(());

fn fixture() -> (PathBuf, PathBuf) {
    let dir = std::env::temp_dir().join(format!("pdfknife-fa-{}", std::process::id()));
    let m = common::write_all(&dir.join("fx"));
    (dir, m["persian"].clone())
}

fn run(args: &[&str], dir: &std::path::Path) -> (i32, String) {
    let log = dir.join("__log.txt");
    let code = pdfknife::run_captured(args.iter().map(|s| s.to_string()).collect(), log.to_str().unwrap());
    let text = std::fs::read_to_string(&log).unwrap_or_default();
    (code, text)
}

fn no_cjk(t: &str) {
    assert!(!t.chars().any(|c| ('\u{4E00}'..='\u{9FFF}').contains(&c)), "Chinese in output:\n{t}");
}

const LOGICAL: &[&str] = &["نقشه مفهومی و نمودار درختی", "زیست یازدهم", "آسه (اکسون)", "ناقل عصبی: دوپامین 50", "PDF Knife 0.3.1"];
const VISUAL: &[&str] = &["یتخرد رادومن", "مهدزای تسیز", ")نوسکا(", "نیماپود"];

#[test]
fn text_info_is_logical() {
    let _g = ORDER.lock().unwrap_or_else(|p| p.into_inner());
    let (dir, pdf) = fixture();
    let (code, out) = run(&["text-info", pdf.to_str().unwrap()], &dir);
    println!("{out}");
    assert_eq!(code, 0, "{out}");
    for l in LOGICAL {
        assert!(out.contains(&format!("\"{l}\"")), "missing logical line {l:?}:\n{out}");
    }
    for v in VISUAL {
        assert!(!out.contains(v), "visual-order text {v:?} left in:\n{out}");
    }
    assert!(out.contains("====== Page 1 ======"));
    assert!(out.contains("[RTL]"));
    assert!(out.contains("(≈11pt)"), "effective size shown:\n{out}");
    // unmapped glyphs: reported, not shown as "?"
    assert!(out.contains("[unmapped: 4 glyph(s)"), "{out}");
    assert!(out.contains("/C2_3:"), "{out}");
    assert!(!out.contains("????"), "{out}");
    no_cjk(&out);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn analyze_and_inspect_are_logical() {
    let _g = ORDER.lock().unwrap_or_else(|p| p.into_inner());
    let (dir, pdf) = fixture();
    let (code, out) = run(&["analyze", pdf.to_str().unwrap()], &dir);
    println!("{out}");
    assert_eq!(code, 0, "{out}");
    for l in ["زیست یازدهم", "آسه (اکسون)", "50", "PDF Knife 0.3.1"] {
        assert!(out.contains(l), "analyze: missing {l:?}:\n{out}");
    }
    for v in VISUAL {
        assert!(!out.contains(v), "analyze: visual-order text {v:?}:\n{out}");
    }
    assert!(out.contains("PDF document structure report") && out.contains("Page 1 (object ID"));
    no_cjk(&out);

    let (code, out) = run(&["inspect", pdf.to_str().unwrap(), "--text"], &dir);
    println!("{out}");
    assert_eq!(code, 0, "{out}");
    // per fragment, each in logical order
    for l in ["نقشه مفهومی و", "نمودار درختی", "زیست یازدهم", "آسه (اکسون)", "ناقل عصبی: دوپامین", "\"50\""] {
        assert!(out.contains(l), "inspect: missing {l:?}:\n{out}");
    }
    no_cjk(&out);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn auto_outline_titles_are_logical() {
    let _g = ORDER.lock().unwrap_or_else(|p| p.into_inner());
    let (dir, pdf) = fixture();
    let out_pdf = dir.join("o.pdf");
    let (code, out) = run(
        &["auto-outline", pdf.to_str().unwrap(), out_pdf.to_str().unwrap(), "--detect-headings", "--preview-headings", "--min-font-size=5", "--max-per-page=10"],
        &dir,
    );
    println!("{out}");
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("نقشه مفهومی و نمودار درختی"), "{out}");
    assert!(!out.contains("یتخرد"), "{out}");
    no_cjk(&out);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn default_outline_prefix_is_english() {
    let _g = ORDER.lock().unwrap_or_else(|p| p.into_inner());
    let (dir, pdf) = fixture();
    let out_pdf = dir.join("o.pdf");
    let (code, out) = run(&["auto-outline", pdf.to_str().unwrap(), out_pdf.to_str().unwrap()], &dir);
    assert_eq!(code, 0, "{out}");
    no_cjk(&out);
    let doc = lopdf::Document::load(&out_pdf).unwrap();
    let cat = doc.catalog().unwrap();
    let outlines = doc.get_object(cat.get(b"Outlines").unwrap().as_reference().unwrap()).unwrap().as_dict().unwrap();
    let first = doc.get_object(outlines.get(b"First").unwrap().as_reference().unwrap()).unwrap().as_dict().unwrap();
    let title = lopdf::decode_text_string(first.get(b"Title").unwrap()).unwrap();
    assert_eq!(title, "Page 1");
    let _ = std::fs::remove_dir_all(&dir);
}
