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
    assert!(out.contains("====== صفحه 1 ======"), "{out}");
    assert!(out.contains("[RTL]"));
    assert!(out.contains("(≈11pt)"), "effective size shown:\n{out}");
    // unmapped glyphs: reported, not shown as "?"
    assert!(out.contains("[نگاشت‌نشده: 4 نویسه"), "{out}");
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
    assert!(out.contains("گزارش ساختار سند PDF") && out.contains("صفحهٔ 1 (شناسهٔ شیء"), "{out}");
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
fn default_outline_prefix_follows_the_language() {
    let _g = ORDER.lock().unwrap_or_else(|p| p.into_inner());
    let (dir, pdf) = fixture();
    for (lang, want) in [(None, "صفحه 1"), (Some("--lang=en"), "Page 1"), (Some("--lang=fa"), "صفحه 1")] {
        let out_pdf = dir.join("o.pdf");
        let _ = std::fs::remove_file(&out_pdf);
        let mut args = vec!["auto-outline", pdf.to_str().unwrap(), out_pdf.to_str().unwrap()];
        args.extend(lang);
        let (code, out) = run(&args, &dir);
        assert_eq!(code, 0, "{out}");
        no_cjk(&out);
        let doc = lopdf::Document::load(&out_pdf).unwrap();
        let cat = doc.catalog().unwrap();
        let outlines = doc.get_object(cat.get(b"Outlines").unwrap().as_reference().unwrap()).unwrap().as_dict().unwrap();
        let first = doc.get_object(outlines.get(b"First").unwrap().as_reference().unwrap()).unwrap().as_dict().unwrap();
        let title = lopdf::decode_text_string(first.get(b"Title").unwrap()).unwrap();
        assert_eq!(title, want, "{lang:?}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// 0.3.2: Persian by default, English with --lang en / PDFKNIFE_LANG=en; the flag wins.
#[test]
fn output_language_selection() {
    let _g = ORDER.lock().unwrap_or_else(|p| p.into_inner());
    let (dir, pdf) = fixture();
    let p = pdf.to_str().unwrap();
    let (code, fa) = run(&["list-annots", p], &dir);
    assert_eq!(code, 0, "{fa}");
    assert!(fa.contains("✅ صفحهٔ 1 هیچ حاشیه‌نویسی‌ای ندارد."), "{fa}");
    let (code, en) = run(&["list-annots", p, "--lang", "en"], &dir);
    assert_eq!(code, 0, "{en}");
    assert!(en.contains("✅ Page 1 has no annotations."), "{en}");
    let (code, en2) = run(&["--lang=en", "list-annots", p], &dir);
    assert_eq!(code, 0);
    assert_eq!(en, en2);
    // errors: localized message, machine-stable option names kept
    let (code, e) = run(&["list-annots", p, "--page=9"], &dir);
    assert_eq!(code, 1);
    assert!(e.contains("خطا: صفحهٔ 9 بیرون از 1~1 است"), "{e}");
    let (code, e) = run(&["list-annots", p, "--page=9", "--lang=en"], &dir);
    assert_eq!(code, 1);
    assert!(e.contains("Error: page 9 is outside 1~1"), "{e}");
    let (code, e) = run(&["list-annots", p, "--bogus"], &dir);
    assert_eq!(code, 1);
    assert!(e.contains("آرگومان غیرمنتظره") && e.contains("--bogus"), "{e}");
    // invalid --lang value is rejected by the parser
    let (code, e) = run(&["list-annots", p, "--lang=de"], &dir);
    assert_eq!(code, 1, "{e}");
    // environment variable (the flag wins)
    unsafe { std::env::set_var("PDFKNIFE_LANG", "en") };
    let (_, env_en) = run(&["list-annots", p], &dir);
    let (_, flag_fa) = run(&["list-annots", p, "--lang=fa"], &dir);
    unsafe { std::env::remove_var("PDFKNIFE_LANG") };
    assert_eq!(env_en, en);
    assert_eq!(flag_fa, fa);
    let _ = std::fs::remove_dir_all(&dir);
}
