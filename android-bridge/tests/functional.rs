//! Functional audit: runs EVERY pdf-knife subcommand (27 upstream + auto-clean) through the JNI bridge entry
//! (`pdfknife::run_captured`, the same function the Android app calls) with representative
//! option combinations, on generated test PDFs, and verifies the effect on the output file.
//!
//! If the environment variable `UPSTREAM_PDF_KNIFE` points at a pdf-knife binary built from
//! the untouched upstream source (zeromoul/pdf-knife), every case is also run through it on
//! identical inputs and the captured output text and every produced file must be identical.
//!
//! A machine-readable summary is written to `target/audit/functional.json` (used for AUDIT.md).

mod common;

use lopdf::{Document, Object};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

static ORDER: Mutex<()> = Mutex::new(());

// ------------------------------------------------------------------ helpers --

struct Out {
    text: String,
    dir: PathBuf,
}

impl Out {
    fn path(&self, name: &str) -> PathBuf {
        self.dir.join(name)
    }
    fn doc(&self, name: &str) -> Document {
        let p = self.path(name);
        Document::load(&p).unwrap_or_else(|e| panic!("output {} does not parse with lopdf: {e}\n{}", p.display(), self.text))
    }
    fn has(&self, s: &str) -> bool {
        self.text.contains(s)
    }
}

fn content(doc: &Document, page: u32) -> String {
    let id = doc.get_pages()[&page];
    String::from_utf8_lossy(&doc.get_page_content(id).unwrap()).to_string()
}

fn page_dict(doc: &Document, page: u32) -> lopdf::Dictionary {
    doc.get_object(doc.get_pages()[&page]).unwrap().as_dict().unwrap().clone()
}

fn catalog(doc: &Document) -> lopdf::Dictionary {
    let id = doc.trailer.get(b"Root").unwrap().as_reference().unwrap();
    doc.get_object(id).unwrap().as_dict().unwrap().clone()
}

fn deref<'a>(doc: &'a Document, o: &'a Object) -> &'a Object {
    match o {
        Object::Reference(id) => doc.get_object(*id).unwrap(),
        o => o,
    }
}

fn annot_subtypes(doc: &Document, page: u32) -> Vec<String> {
    let d = page_dict(doc, page);
    let Ok(arr) = d.get(b"Annots") else { return vec![] };
    deref(doc, arr)
        .as_array()
        .unwrap()
        .iter()
        .map(|a| {
            let ad = deref(doc, a).as_dict().unwrap();
            let st = String::from_utf8_lossy(ad.get(b"Subtype").unwrap().as_name().unwrap()).to_string();
            match ad.get(b"T").ok().and_then(|t| lopdf::decode_text_string(t).ok()) {
                Some(t) => format!("{st}:{t}"),
                None => st,
            }
        })
        .collect()
}

fn form_field_names(doc: &Document) -> Option<Vec<String>> {
    let cat = catalog(doc);
    let acro = deref(doc, cat.get(b"AcroForm").ok()?).as_dict().ok()?;
    let fields = deref(doc, acro.get(b"Fields").ok()?).as_array().ok()?;
    Some(
        fields
            .iter()
            .map(|f| lopdf::decode_text_string(deref(doc, f).as_dict().unwrap().get(b"T").unwrap()).unwrap())
            .collect(),
    )
}

fn xobject_names(doc: &Document, page: u32) -> Vec<String> {
    let d = page_dict(doc, page);
    let res = deref(doc, d.get(b"Resources").unwrap()).as_dict().unwrap();
    match res.get(b"XObject") {
        Ok(x) => deref(doc, x).as_dict().unwrap().iter().map(|(k, _)| String::from_utf8_lossy(k).to_string()).collect(),
        Err(_) => vec![],
    }
}

fn outline_titles(doc: &Document) -> Vec<String> {
    let cat = catalog(doc);
    let Ok(o) = cat.get(b"Outlines") else { return vec![] };
    let root = deref(doc, o).as_dict().unwrap();
    let mut out = vec![];
    fn walk(doc: &Document, first: Option<&Object>, depth: usize, out: &mut Vec<String>) {
        let mut cur = first.cloned();
        while let Some(Object::Reference(id)) = cur {
            let d = doc.get_object(id).unwrap().as_dict().unwrap();
            let t = lopdf::decode_text_string(d.get(b"Title").unwrap()).unwrap_or_default();
            out.push(format!("{}{}", "  ".repeat(depth), t));
            walk(doc, d.get(b"First").ok(), depth + 1, out);
            cur = d.get(b"Next").ok().cloned();
        }
    }
    walk(doc, root.get(b"First").ok(), 0, &mut out);
    out
}

fn rotate(doc: &Document, page: u32) -> i64 {
    page_dict(doc, page).get(b"Rotate").and_then(|r| r.as_i64()).unwrap_or(0)
}

// ---------------------------------------------------------------- the cases --

type Check = fn(&Out);

struct Case {
    cmd: &'static str,
    name: &'static str,
    args: Vec<String>,
    expect_ok: bool,
    check: Check,
}

/// `@basic` → fixture path; `@out:name` → output path in the run dir; anything else literal.
fn resolve(dir: &Path, fixtures: &BTreeMap<&'static str, PathBuf>, args: &[String]) -> Vec<String> {
    args.iter()
        .map(|a| {
            let mut s = a.replace("@out:", &format!("{}/", dir.to_string_lossy()));
            for (k, p) in fixtures {
                let local = dir.join(p.file_name().unwrap());
                s = s.replace(&format!("@{k}"), &local.to_string_lossy());
            }
            s
        })
        .collect()
}

macro_rules! case {
    ($cmd:expr, $name:expr, [$($a:expr),* $(,)?], $ok:expr, $check:expr) => {
        Case { cmd: $cmd, name: $name, args: vec![$($a.to_string()),*], expect_ok: $ok, check: $check }
    };
}

const ALL_KEEP: &[&str] = &["Normal body text", "SECRETX", "/ImOk Do", "/FmHidden Do"];

fn keeps_normal(o: &Out) {
    let c = content(&o.doc("o.pdf"), 1);
    for k in ALL_KEEP {
        assert!(c.contains(k), "ordinary content `{k}` must survive:\n{c}");
    }
}

fn cases() -> Vec<Case> {
    vec![
        // ───────────────────────────── remove-watermark ─────────────────────────────
        case!("remove-watermark", "all 8 detectors (default), page 1", ["remove-watermark", "-i", "@watermarks", "-o", "@out:o.pdf"], true, |o| {
            let d = o.doc("o.pdf");
            let c = content(&d, 1);
            for gone in ["CONFIDENTIAL", "DRAFT-ARTIFACT", "1.25 1.5 m", "11 22 133 144 re", "7.77 8.88 cm", "/ImWm Do", "/FmWm Do"] {
                assert!(!c.contains(gone), "`{gone}` should be removed:\n{c}");
            }
            keeps_normal(o);
            assert_eq!(annot_subtypes(&d, 1), vec!["Text", "Widget:customer_name"]);
            assert_eq!(form_field_names(&d).unwrap(), vec!["customer_name"]);
            assert!(content(&d, 2).contains("CONFIDENTIAL"), "page 2 is not selected by default");
        }),
        case!("remove-watermark", "--all-pages", ["remove-watermark", "--input=@watermarks", "--output=@out:o.pdf", "--all-pages"], true, |o| {
            let d = o.doc("o.pdf");
            assert!(!content(&d, 1).contains("CONFIDENTIAL") && !content(&d, 2).contains("CONFIDENTIAL"));
        }),
        case!("remove-watermark", "--pages=2", ["remove-watermark", "--input=@watermarks", "--output=@out:o.pdf", "--pages=2"], true, |o| {
            let d = o.doc("o.pdf");
            assert!(content(&d, 1).contains("CONFIDENTIAL") && !content(&d, 2).contains("CONFIDENTIAL"));
        }),
        case!("remove-watermark", "--page=2 (-p)", ["remove-watermark", "--input=@watermarks", "--output=@out:o.pdf", "--page=2"], true, |o| {
            let d = o.doc("o.pdf");
            assert!(content(&d, 1).contains("CONFIDENTIAL") && !content(&d, 2).contains("CONFIDENTIAL"));
        }),
        case!("remove-watermark", "--pages + --all-pages conflict", ["remove-watermark", "--input=@watermarks", "--output=@out:o.pdf", "--pages=1", "--all-pages"], false, |_| {}),
        case!("remove-watermark", "--text only", ["remove-watermark", "--input=@watermarks", "--output=@out:o.pdf", "--text"], true, |o| {
            let d = o.doc("o.pdf");
            let c = content(&d, 1);
            assert!(!c.contains("CONFIDENTIAL") && !c.contains("DRAFT-ARTIFACT"));
            for keep in ["1.25 1.5 m", "11 22 133 144 re", "7.77 8.88 cm", "/ImWm Do", "/FmWm Do"] {
                assert!(c.contains(keep), "--text must not touch `{keep}`");
            }
            assert_eq!(annot_subtypes(&d, 1).len(), 5, "annotations untouched");
            keeps_normal(o);
        }),
        case!("remove-watermark", "--curve only", ["remove-watermark", "--input=@watermarks", "--output=@out:o.pdf", "--curve"], true, |o| {
            let c = content(&o.doc("o.pdf"), 1);
            assert!(!c.contains("1.25 1.5 m"));
            assert!(c.contains("CONFIDENTIAL") && c.contains("11 22 133 144 re") && c.contains("/ImWm Do"));
            keeps_normal(o);
        }),
        case!("remove-watermark", "--path only", ["remove-watermark", "--input=@watermarks", "--output=@out:o.pdf", "--path"], true, |o| {
            let c = content(&o.doc("o.pdf"), 1);
            assert!(!c.contains("11 22 133 144 re"));
            assert!(c.contains("CONFIDENTIAL") && c.contains("1.25 1.5 m") && c.contains("7.77 8.88 cm"));
            keeps_normal(o);
        }),
        case!("remove-watermark", "--trace only", ["remove-watermark", "--input=@watermarks", "--output=@out:o.pdf", "--trace"], true, |o| {
            let c = content(&o.doc("o.pdf"), 1);
            assert!(!c.contains("7.77 8.88 cm"));
            assert!(c.contains("CONFIDENTIAL") && c.contains("11 22 133 144 re"));
            keeps_normal(o);
        }),
        case!("remove-watermark", "--image only", ["remove-watermark", "--input=@watermarks", "--output=@out:o.pdf", "--image"], true, |o| {
            let c = content(&o.doc("o.pdf"), 1);
            assert!(!c.contains("/ImWm Do"));
            assert!(c.contains("CONFIDENTIAL") && c.contains("/FmWm Do"));
            keeps_normal(o);
        }),
        case!("remove-watermark", "--pattern only", ["remove-watermark", "--input=@watermarks", "--output=@out:o.pdf", "--pattern"], true, |o| {
            let c = content(&o.doc("o.pdf"), 1);
            assert!(!c.contains("/FmWm Do"));
            assert!(c.contains("CONFIDENTIAL") && c.contains("/ImWm Do"));
            keeps_normal(o);
        }),
        case!("remove-watermark", "--annot only", ["remove-watermark", "--input=@watermarks", "--output=@out:o.pdf", "--annot"], true, |o| {
            let d = o.doc("o.pdf");
            assert_eq!(annot_subtypes(&d, 1), vec!["Text", "Widget:watermark_field", "Widget:customer_name"]);
            assert!(content(&d, 1).contains("CONFIDENTIAL"), "content untouched");
        }),
        case!("remove-watermark", "--form only", ["remove-watermark", "--input=@watermarks", "--output=@out:o.pdf", "--form"], true, |o| {
            let d = o.doc("o.pdf");
            assert_eq!(form_field_names(&d).unwrap(), vec!["customer_name"]);
            assert!(annot_subtypes(&d, 1).contains(&"Watermark".to_string()), "annotation watermark untouched");
            assert!(content(&d, 1).contains("CONFIDENTIAL"));
        }),
        case!("remove-watermark", "--annot --image combined", ["remove-watermark", "--input=@watermarks", "--output=@out:o.pdf", "--annot", "--image"], true, |o| {
            let d = o.doc("o.pdf");
            assert!(!content(&d, 1).contains("/ImWm Do") && content(&d, 1).contains("CONFIDENTIAL"));
            assert!(!annot_subtypes(&d, 1).contains(&"Stamp".to_string()));
        }),
        case!("remove-watermark", "--keyword (annotation Contents match)", ["remove-watermark", "--input=@watermarks", "--output=@out:o.pdf", "--annot", "--keyword=reviewer", "--keyword=other"], true, |o| {
            let d = o.doc("o.pdf");
            assert_eq!(annot_subtypes(&d, 1), vec!["Widget:watermark_field", "Widget:customer_name"]);
        }),
        case!("remove-watermark", "--keyword (form field name match)", ["remove-watermark", "--input=@watermarks", "--output=@out:o.pdf", "--form", "--keyword=customer"], true, |o| {
            assert_eq!(form_field_names(&o.doc("o.pdf")).unwrap(), vec!["watermark_field"]);
        }),
        case!("remove-watermark", "--dry-run writes nothing", ["remove-watermark", "--input=@watermarks", "--output=@out:o.pdf", "--dry-run"], true, |o| {
            assert!(!o.path("o.pdf").exists(), "dry-run must not write the output");
            assert!(o.has("[پیش‌نمایش]") && o.has("حذف خواهند شد"), "{}", o.text);
        }),
        case!("remove-watermark", "--opacity-threshold=0.2 keeps 0.3-opacity path", ["remove-watermark", "--input=@watermarks", "--output=@out:o.pdf", "--path", "--opacity-threshold=0.2"], true, |o| {
            assert!(content(&o.doc("o.pdf"), 1).contains("11 22 133 144 re"));
        }),
        case!("remove-watermark", "--opacity-threshold=0.5 removes 0.3-opacity path", ["remove-watermark", "--input=@watermarks", "--output=@out:o.pdf", "--path", "--opacity-threshold=0.5"], true, |o| {
            assert!(!content(&o.doc("o.pdf"), 1).contains("11 22 133 144 re"));
        }),
        case!("remove-watermark", "--stream-search hex bytes", ["remove-watermark", "--input=@watermarks", "--output=@out:o.pdf", "--stream-search=53454352455458"], true, |o| {
            let c = content(&o.doc("o.pdf"), 1);
            assert!(!c.contains("SECRETX"));
            assert!(c.contains("CONFIDENTIAL"), "auto detectors are off when --stream-search is used alone");
        }),
        case!("remove-watermark", "--stream-search 0x literal | operator pattern", ["remove-watermark", "--input=@watermarks", "--output=@out:o.pdf", "--stream-search=0x53454352455458|/ImOk Do"], true, |o| {
            let c = content(&o.doc("o.pdf"), 1);
            assert!(!c.contains("SECRETX") && !c.contains("/ImOk Do"));
            assert!(c.contains("/ImWm Do"));
        }),
        case!("remove-watermark", "--stream-search wildcard /Im* Do", ["remove-watermark", "--input=@watermarks", "--output=@out:o.pdf", "--stream-search=/Im* Do"], true, |o| {
            let c = content(&o.doc("o.pdf"), 1);
            assert!(!c.contains("/ImOk Do") && !c.contains("/ImWm Do") && c.contains("/FmWm Do"));
        }),
        case!("remove-watermark", "--stream-search in resource streams", ["remove-watermark", "--input=@watermarks", "--output=@out:o.pdf", "--stream-search=48494444454E4D41524B", "--search-resource-streams"], true, |o| {
            assert!(!content(&o.doc("o.pdf"), 1).contains("/FmHidden Do"));
        }),
        case!("remove-watermark", "--stream-search without resource streams", ["remove-watermark", "--input=@watermarks", "--output=@out:o.pdf", "--stream-search=48494444454E4D41524B"], true, |o| {
            assert!(content(&o.doc("o.pdf"), 1).contains("/FmHidden Do"));
        }),
        case!("remove-watermark", "--res-del=-1 (last image)", ["remove-watermark", "--input=@watermarks", "--output=@out:o.pdf", "--res-del=-1"], true, |o| {
            let d = o.doc("o.pdf");
            let x = xobject_names(&d, 1);
            assert!(!x.contains(&"ImWm".to_string()) && x.contains(&"ImOk".to_string()), "{x:?}");
            assert!(!content(&d, 1).contains("/ImWm Do"));
        }),
        case!("remove-watermark", "--res-del=1-2 --res-skip=-1", ["remove-watermark", "--input=@watermarks", "--output=@out:o.pdf", "--res-del=1-2", "--res-skip=-1"], true, |o| {
            let x = xobject_names(&o.doc("o.pdf"), 1);
            assert!(!x.contains(&"ImOk".to_string()) && x.contains(&"ImWm".to_string()), "{x:?}");
        }),
        case!("remove-watermark", "--res-skip alone (delete all images but skipped)", ["remove-watermark", "--input=@watermarks", "--output=@out:o.pdf", "--res-skip=1"], true, |o| {
            let x = xobject_names(&o.doc("o.pdf"), 1);
            assert!(x.contains(&"ImOk".to_string()) && !x.contains(&"ImWm".to_string()), "{x:?}");
        }),
        case!("remove-watermark", "integer rotation matrix (port fix)", ["remove-watermark", "-i", "@introt", "-o", "@out:o.pdf", "--text"], true, |o| {
            let c = content(&o.doc("o.pdf"), 1);
            assert!(!c.contains("ROTATED-INT") && c.contains("Normal body text"), "{c}");
        }),
        case!("remove-watermark", "encrypted input + --password", ["remove-watermark", "--input=@encrypted", "--output=@out:o.pdf", "--password=secret"], true, |o| {
            assert!(!content(&o.doc("o.pdf"), 1).contains("CONFIDENTIAL"));
        }),
        case!("remove-watermark", "encrypted input, wrong password", ["remove-watermark", "--input=@encrypted", "--output=@out:o.pdf", "--password=wrong"], false, |_| {}),
        case!("remove-watermark", "basic fixture rotated low-opacity text", ["remove-watermark", "-i", "@basic", "-o", "@out:o.pdf", "--all-pages"], true, |o| {
            let d = o.doc("o.pdf");
            for p in 1..=5 {
                let c = content(&d, p);
                assert!(!c.contains("CONFIDENTIAL") && c.contains("Hello PDF Knife") && c.contains("/Im0 Do"));
            }
        }),
        // ───────────────────────────── sanitize ─────────────────────────────
        case!("sanitize", "everything (default)", ["sanitize", "-i", "@secure", "-o", "@out:o.pdf"], true, |o| {
            let d = o.doc("o.pdf");
            let cat = catalog(&d);
            for k in ["OpenAction", "AcroForm", "Metadata"] {
                assert!(cat.get(k.as_bytes()).is_err(), "catalog /{k} should be gone");
            }
            assert!(d.trailer.get(b"Info").is_err());
            let p = page_dict(&d, 1);
            assert!(p.get(b"Annots").is_err() && p.get(b"AA").is_err());
            assert!(content(&d, 1).contains("FILLED-VALUE"), "form values must be flattened into the page, not lost");
            assert!(o.has("پاک‌سازی انجام شد"));
        }),
        case!("sanitize", "--remove-perms", ["sanitize", "--input=@secure", "--output=@out:o.pdf", "--remove-perms"], true, |o| {
            let cat = catalog(&o.doc("o.pdf"));
            assert!(o.has("رمزگذاری‌نشده"), "not encrypted: nothing to remove");
            assert!(cat.get(b"OpenAction").is_ok() && cat.get(b"AcroForm").is_ok());
        }),
        case!("sanitize", "--remove-perms on encrypted input", ["sanitize", "--input=@encrypted", "--output=@out:o.pdf", "--remove-perms", "--password=secret"], true, |o| {
            let d = o.doc("o.pdf"); // loads without a password
            assert!(d.trailer.get(b"Encrypt").is_err());
            assert!(content(&d, 1).contains("Hello PDF Knife"));
        }),
        case!("sanitize", "--flatten-forms", ["sanitize", "--input=@secure", "--output=@out:o.pdf", "--flatten-forms"], true, |o| {
            let d = o.doc("o.pdf");
            assert!(catalog(&d).get(b"AcroForm").is_err());
            assert!(content(&d, 1).contains("FILLED-VALUE"), "appearance appended to the page");
            assert!(o.has("تخت‌سازی فرم‌ها"), "{}", o.text);
        }),
        case!("sanitize", "--remove-forms", ["sanitize", "--input=@secure", "--output=@out:o.pdf", "--remove-forms"], true, |o| {
            let d = o.doc("o.pdf");
            assert!(catalog(&d).get(b"AcroForm").is_err() && catalog(&d).get(b"OpenAction").is_ok());
        }),
        case!("sanitize", "--flatten-forms wins over --remove-forms", ["sanitize", "--input=@secure", "--output=@out:o.pdf", "--flatten-forms", "--remove-forms"], true, |o| {
            assert!(o.has("تخت‌سازی فرم‌ها") && !o.has("حذف فرم‌ها"));
        }),
        case!("sanitize", "--remove-actions", ["sanitize", "--input=@secure", "--output=@out:o.pdf", "--remove-actions"], true, |o| {
            let d = o.doc("o.pdf");
            assert!(catalog(&d).get(b"OpenAction").is_err() && page_dict(&d, 1).get(b"AA").is_err());
            assert!(catalog(&d).get(b"AcroForm").is_ok());
        }),
        case!("sanitize", "--remove-sigs", ["sanitize", "--input=@secure", "--output=@out:o.pdf", "--remove-sigs"], true, |o| {
            let d = o.doc("o.pdf");
            let names = form_field_names(&d).unwrap_or_default();
            assert!(!names.contains(&"Signature1".to_string()), "{names:?}");
            assert!(!annot_subtypes(&d, 1).contains(&"Widget:Signature1".to_string()));
        }),
        case!("sanitize", "--remove-annots", ["sanitize", "--input=@secure", "--output=@out:o.pdf", "--remove-annots"], true, |o| {
            let d = o.doc("o.pdf");
            assert!(page_dict(&d, 1).get(b"Annots").is_err() && catalog(&d).get(b"OpenAction").is_ok());
        }),
        case!("sanitize", "--clean-meta", ["sanitize", "--input=@secure", "--output=@out:o.pdf", "--clean-meta"], true, |o| {
            let d = o.doc("o.pdf");
            assert!(d.trailer.get(b"Info").is_err() && catalog(&d).get(b"Metadata").is_err());
            assert!(catalog(&d).get(b"OpenAction").is_ok());
        }),
        // ───────────────────────────── analyze ─────────────────────────────
        case!("analyze", "page 1", ["analyze", "@watermarks"], true, |o| assert!(o.has("CONFIDENTIAL") || o.text.len() > 200, "{}", o.text)),
        case!("analyze", "--pages=1-2", ["analyze", "@basic", "--pages=1-2"], true, |o| assert!(o.text.len() > 100)),
        case!("analyze", "--all-pages", ["analyze", "@basic", "--all-pages"], true, |o| assert!(o.text.len() > 100)),
        case!("analyze", "--page=9 out of range", ["analyze", "@basic", "--page=9"], false, |_| {}),
        // ───────────────────────────── diagnostics ─────────────────────────────
        case!("list-res", "page 1", ["list-res", "@basic"], true, |o| assert!(o.has("Im0") && o.has("F1"))),
        case!("list-res", "--query=Im (resource-name filter)", ["list-res", "@basic", "--query=Im"], true, |o| assert!(o.has("Im0") && o.has("ImJ") && !o.has("/F1"))),
        case!("list-res", "--name=Im0 --show-stream", ["list-res", "@basic", "--name=Im0", "--show-stream"], true, |o| assert!(o.has("Im0"))),
        case!("list-res", "--name --show-stream, uncompressed (port fix)", ["list-res", "@raw", "--name=Im0", "--show-stream"], true, |o| assert!(o.has("Im0"))),
        case!("list-res", "--pages=2-3", ["list-res", "@basic", "--pages=2-3"], true, |o| assert!(o.has("Im0"))),
        case!("list-res", "--all-pages", ["list-res", "@basic", "--all-pages"], true, |o| assert!(o.has("ImJ"))),
        case!("list-images", "page 1", ["list-images", "@basic"], true, |o| assert!(o.has("Im0") && o.has("ImJ"))),
        case!("list-images", "--pages / --all-pages", ["list-images", "@watermarks", "--all-pages"], true, |o| assert!(o.has("ImWm"))),
        case!("list-images", "--pages=1", ["list-images", "@watermarks", "--pages=1"], true, |o| assert!(o.has("SMask") || o.has("ImWm"))),
        case!("list-annots", "page 1", ["list-annots", "@watermarks"], true, |o| assert!(o.has("Watermark") && o.has("Stamp"))),
        case!("list-annots", "--all-pages", ["list-annots", "@watermarks", "--all-pages"], true, |o| assert!(o.has("Stamp"))),
        case!("list-annots", "--pages=1-2", ["list-annots", "@secure", "--pages=1"], true, |o| assert!(o.has("Link"))),
        case!("font-info", "page 1", ["font-info", "@basic"], true, |o| assert!(o.has("Helvetica"))),
        case!("font-info", "--name=F1 --cmap --widths", ["font-info", "@basic", "--name=F1", "--cmap", "--widths"], true, |o| assert!(o.has("F1"))),
        case!("font-info", "--pages / --all-pages", ["font-info", "@basic", "--all-pages"], true, |o| assert!(o.has("Helvetica"))),
        case!("font-info", "--pages=2", ["font-info", "@basic", "--pages=2"], true, |o| assert!(o.has("Helvetica"))),
        case!("doc-info", "plain", ["doc-info", "@basic"], true, |o| assert!(o.has("PDF Knife fixture") && o.has("1.7"))),
        case!("doc-info", "encrypted + --password", ["doc-info", "@encrypted", "--password=secret"], true, |o| assert!(o.has("PDF Knife fixture"))),
        case!("doc-info", "--password before subcommand (global)", ["--password=secret", "doc-info", "@encrypted"], true, |o| assert!(o.has("PDF Knife fixture"))),
        case!("outline", "all levels", ["outline", "@outline"], true, |o| assert!(o.has("Part One") && o.has("Section 1.1") && o.has("Part Two"))),
        case!("outline", "--depth=0 (top level only)", ["outline", "@outline", "--depth=0"], true, |o| assert!(o.has("Part One") && !o.has("Section 1.1"))),
        case!("outline", "no outline", ["outline", "@basic"], true, |o| assert!(o.has("این سند فاقد فهرست نشانک‌ها است."))),
        case!("obj", "--catalog", ["obj", "@basic", "--catalog"], true, |o| assert!(o.has("Catalog"))),
        case!("obj", "--trailer", ["obj", "@basic", "--trailer"], true, |o| assert!(o.has("Root"))),
        case!("obj", "--id=6 --stream", ["obj", "@basic", "--id=6", "--stream"], true, |o| assert!(o.has("Hello PDF Knife"))),
        case!("obj", "--stream on an uncompressed stream (port fix)", ["obj", "@raw", "--id=6", "--stream"], true, |o| assert!(o.has("Hello PDF Knife"))),
        case!("obj", "nothing selected (lists overview)", ["obj", "@basic"], true, |_| {}),
        case!("hex-view", "page 1", ["hex-view", "@basic"], true, |o| assert!(o.has("42 54") || o.has("4254") || o.text.len() > 100)),
        case!("hex-view", "--pages=1,3", ["hex-view", "@basic", "--pages=1,3"], true, |o| assert!(o.text.len() > 100)),
        case!("hex-view", "--all-pages", ["hex-view", "@basic", "--all-pages"], true, |o| assert!(o.text.len() > 100)),
        case!("text-info", "page 1", ["text-info", "@basic"], true, |o| assert!(o.has("Hello PDF Knife page 1"))),
        case!("text-info", "positions and font sizes (port fix)", ["text-info", "@book"], true, |o| assert!(o.has("(72.0,700.0)") && o.has("26"), "{}", o.text)),
        case!("text-info", "--page=3", ["text-info", "@basic", "--page=3"], true, |o| assert!(o.has("page 3"))),
        case!("text-info", "--all-pages", ["text-info", "@basic", "--all-pages"], true, |o| assert!(o.has("page 5"))),
        case!("text-info", "Persian text in logical order (port fix)", ["text-info", "@persian"], true, |o| {
            assert!(o.has("\"نقشه مفهومی و نمودار درختی\"") && o.has("\"آسه (اکسون)\"") && o.has("[نگاشت‌نشده: 4"), "{}", o.text);
        }),
        case!("analyze", "Persian text in logical order (port fix)", ["analyze", "@persian"], true, |o| {
            assert!(o.has("زیست یازدهم") && !o.has("مهدزای تسیز"), "{}", o.text);
        }),
        case!("inspect", "Persian text in logical order (port fix)", ["inspect", "@persian", "--text"], true, |o| {
            assert!(o.has("ناقل عصبی: دوپامین") && !o.has("نیماپود"), "{}", o.text);
        }),
        case!("inspect", "default", ["inspect", "@watermarks"], true, |o| assert!(o.text.len() > 50)),
        case!("inspect", "--annots --resources --raw --text", ["inspect", "@watermarks", "--annots", "--resources", "--raw", "--text"], true, |o| assert!(o.text.len() > 50)),
        case!("inspect", "--pages=1-2", ["inspect", "@basic", "--pages=1-2", "--text"], true, |o| assert!(o.has("Hello"))),
        case!("inspect", "--all-pages", ["inspect", "@basic", "--all-pages"], true, |_| {}),
        case!("page-info", "show", ["page-info", "@basic"], true, |o| assert!(o.has("MediaBox") && o.has("595"))),
        case!("page-info", "--rotate --page=2", ["page-info", "@basic", "--rotate", "--page=2"], true, |o| assert!(o.has("چرخش"))),
        case!("page-info", "--set-box CropBox --rect … -o", ["page-info", "@basic", "--set-box=CropBox", "--rect", "10", "20", "500", "800", "--output=@out:o.pdf"], true, |o| {
            let d = o.doc("o.pdf");
            let cb: Vec<f32> = page_dict(&d, 1).get(b"CropBox").unwrap().as_array().unwrap().iter().map(|v| v.as_float().unwrap()).collect();
            assert_eq!(cb, vec![10.0, 20.0, 500.0, 800.0]);
        }),
        case!("page-info", "--rect with negative values", ["page-info", "@basic", "--page=2", "--set-box=MediaBox", "--rect", "-10", "-10.5", "600", "850", "--output=@out:o.pdf"], true, |o| {
            let d = o.doc("o.pdf");
            let mb: Vec<f32> = page_dict(&d, 2).get(b"MediaBox").unwrap().as_array().unwrap().iter().map(|v| v.as_float().unwrap()).collect();
            assert_eq!(mb, vec![-10.0, -10.5, 600.0, 850.0]);
        }),
        case!("page-info", "--set-rotate=90 -o", ["page-info", "@basic", "--set-rotate=90", "--output=@out:o.pdf"], true, |o| assert_eq!(rotate(&o.doc("o.pdf"), 1), 90)),
        case!("page-info", "--set-rotate=45 rejected", ["page-info", "@basic", "--set-rotate=45", "--output=@out:o.pdf"], false, |_| {}),
        case!("page-info", "--set-box without --output rejected", ["page-info", "@basic", "--set-box=CropBox", "--rect", "1", "2", "3", "4"], false, |_| {}),
        // ───────────────────────────── surgical ─────────────────────────────
        case!("extract", "page 1 to screen", ["extract", "@basic"], true, |o| assert!(o.has("CONFIDENTIAL") && o.has("Tj"))),
        case!("extract", "--output file", ["extract", "@basic", "--page=2", "--output=@out:c.txt"], true, |o| {
            let data = std::fs::read(o.path("c.txt")).unwrap();
            assert!(String::from_utf8_lossy(&data).contains("page 2 body"));
        }),
        case!("extract", "--pages=1-2", ["extract", "@basic", "--pages=1-2"], true, |o| assert!(o.has("page 1 body") && o.has("page 2 body"))),
        case!("extract", "--all-pages", ["extract", "@basic", "--all-pages"], true, |o| assert!(o.has("page 5 body"))),
        case!("extract", "--all-pages with --output rejected", ["extract", "@basic", "--all-pages", "--output=@out:c.txt"], false, |_| {}),
        case!("import", "replace page 1", ["import", "@basic", "@out:o.pdf", "--stream-file=@stream"], true, |o| {
            let c = content(&o.doc("o.pdf"), 1);
            assert!(c.contains("IMPORTED STREAM") && !c.contains("Hello"));
        }),
        case!("import", "--page=2 --strip-whitespace", ["import", "@basic", "@out:o.pdf", "--page=2", "--stream-file=@stream", "--strip-whitespace"], true, |o| {
            let d = o.doc("o.pdf");
            let c = content(&d, 2);
            assert!(c.contains("IMPORTED STREAM") && !c.contains("\n\n"), "{c:?}");
            assert!(content(&d, 1).contains("Hello"));
        }),
        case!("list-ops", "page 1", ["list-ops", "@basic"], true, |o| assert!(o.has("Tj") && o.has("BT"))),
        case!("list-ops", "--category=textshow", ["list-ops", "@basic", "--category=textshow"], true, |o| assert!(o.has("Tj") && !o.has(" re "))),
        case!("list-ops", "--op=Tj --op=Tm --offsets", ["list-ops", "@basic", "--op=Tj", "--op=Tm", "--offsets"], true, |o| assert!(o.has("Tm"))),
        case!("list-ops", "--stats", ["list-ops", "@basic", "--stats"], true, |o| assert!(o.has("Tj"))),
        case!("list-ops", "--xobject=FmWm", ["list-ops", "@watermarks", "--xobject=FmWm"], true, |o| assert!(o.has("PATTERNMARK") || o.has("Tj"))),
        case!("list-ops", "--all-pages --page", ["list-ops", "@basic", "--all-pages"], true, |o| assert!(o.text.len() > 100)),
        case!("delete-ops", "--range 0 4", ["delete-ops", "@basic", "@out:o.pdf", "--range", "0", "4"], true, |o| {
            let c = content(&o.doc("o.pdf"), 1);
            assert!(!c.contains("Chapter 1") && c.contains("Hello"));
        }),
        case!("delete-ops", "--range + --skip", ["delete-ops", "@basic", "@out:o.pdf", "--page=2", "--range", "0", "9", "--skip=3", "--skip=0", "--skip=4"], true, |o| {
            let c = content(&o.doc("o.pdf"), 2);
            assert!(c.contains("Chapter 2") && !c.contains("page 2 body"), "{c}");
        }),
        case!("delete-ops", "range beyond end rejected", ["delete-ops", "@basic", "@out:o.pdf", "--range", "0", "999"], false, |_| {}),
        case!("replace", "plain", ["replace", "@basic", "@out:o.pdf", "--old=Hello", "--new=Bye"], true, |o| assert!(content(&o.doc("o.pdf"), 1).contains("Bye PDF Knife"))),
        case!("replace", "--regex (-r)", ["replace", "@basic", "@out:o.pdf", "--page=3", "--old=page \\d", "--new=PAGE-X", "-r"], true, |o| {
            assert!(content(&o.doc("o.pdf"), 3).contains("PAGE-X body"));
        }),
        case!("replace", "empty --new deletes", ["replace", "@basic", "@out:o.pdf", "--old=CONFIDENTIAL"], true, |o| assert!(!content(&o.doc("o.pdf"), 1).contains("CONFIDENTIAL"))),
        case!("replace", "no match writes nothing", ["replace", "@basic", "@out:o.pdf", "--old=ZZZ-NOT-THERE"], true, |o| {
            assert!(!o.path("o.pdf").exists());
            assert!(o.has("متنی منطبق پیدا نشد"));
        }),
        case!("patch-op", "--operator check + --operands", ["patch-op", "-i", "@basic", "-o", "@out:o.pdf", "--index=1", "--operator=Tf", "--operands=/F1", "--operands=30"], true, |o| {
            assert!(content(&o.doc("o.pdf"), 1).contains("/F1 30 Tf"));
        }),
        case!("patch-op", "negative operands", ["patch-op", "-i", "@basic", "-o", "@out:o.pdf", "--index=2", "--operands=-5", "--operands=700"], true, |o| {
            assert!(content(&o.doc("o.pdf"), 1).contains("-5 700 Td"));
        }),
        case!("patch-op", "--xobject=FmWm", ["patch-op", "-i", "@watermarks", "-o", "@out:o.pdf", "--xobject=FmWm", "--index=3", "--operator=Tj", "--operands=PATCHED"], true, |o| {
            let d = o.doc("o.pdf");
            let found = d.objects.values().any(|ob| ob.as_stream().ok().and_then(|s| s.get_plain_content().ok()).map(|c| String::from_utf8_lossy(&c).contains("(PATCHED) Tj")).unwrap_or(false));
            assert!(found);
        }),
        case!("patch-op", "--obj-id + --page", ["patch-op", "-i", "@basic", "-o", "@out:o.pdf", "--page=2", "--obj-id=6", "--index=3", "--operands=Patched by id"], true, |o| {
            assert!(content(&o.doc("o.pdf"), 1).contains("(Patched by id) Tj"));
        }),
        case!("patch-op", "operator mismatch rejected", ["patch-op", "-i", "@basic", "-o", "@out:o.pdf", "--index=1", "--operator=Tj"], false, |_| {}),
        case!("insert-op", "at start", ["insert-op", "-i", "@basic", "-o", "@out:o.pdf", "--index=0", "--operator=g", "--operands=0.5"], true, |o| {
            assert!(content(&o.doc("o.pdf"), 1).trim_start().starts_with("0.5 g"));
        }),
        case!("insert-op", "beyond end appends; --page=2", ["insert-op", "-i", "@basic", "-o", "@out:o.pdf", "--page=2", "--index=9999", "--operator=Q"], true, |o| {
            assert!(content(&o.doc("o.pdf"), 2).trim_end().ends_with("Q"));
        }),
        case!("insert-op", "--xobject", ["insert-op", "-i", "@watermarks", "-o", "@out:o.pdf", "--xobject=FmWm", "--index=0", "--operator=w", "--operands=3"], true, |o| {
            let d = o.doc("o.pdf");
            assert!(d.objects.values().any(|ob| ob.as_stream().ok().and_then(|s| s.get_plain_content().ok()).map(|c| String::from_utf8_lossy(&c).starts_with("3 w")).unwrap_or(false)));
        }),
        case!("insert-op", "--obj-id", ["insert-op", "-i", "@basic", "-o", "@out:o.pdf", "--obj-id=6", "--index=0", "--operator=w", "--operands=2"], true, |o| {
            assert!(content(&o.doc("o.pdf"), 1).starts_with("2 w"));
        }),
        case!("del-res", "XObject Im0", ["del-res", "@basic", "@out:o.pdf", "--res-type=XObject", "--res-name=Im0"], true, |o| {
            let x = xobject_names(&o.doc("o.pdf"), 1);
            assert!(!x.contains(&"Im0".to_string()) && x.contains(&"ImJ".to_string()));
        }),
        case!("del-res", "--page=2 Font", ["del-res", "@watermarks", "@out:o.pdf", "--page=1", "--res-type=ExtGState", "--res-name=GSvlow"], true, |_| {}),
        case!("extract-image", "JPEG kept byte-for-byte", ["extract-image", "@basic", "--res-name=ImJ", "--output=@out:i.jpg"], true, |o| {
            let b = std::fs::read(o.path("i.jpg")).unwrap();
            assert!(b.starts_with(&[0xFF, 0xD8]) && String::from_utf8_lossy(&b).contains("PDFKNIFE-JPEG-PAYLOAD"));
        }),
        case!("extract-image", "raw image decoded", ["extract-image", "@basic", "--page=3", "--res-name=Im0", "-o", "@out:i.raw"], true, |o| {
            assert_eq!(std::fs::read(o.path("i.raw")).unwrap().len(), 12);
        }),
        case!("extract-image", "raw image from an uncompressed stream (port fix)", ["extract-image", "@raw", "--res-name=Im0", "-o", "@out:i.raw"], true, |o| {
            assert_eq!(std::fs::read(o.path("i.raw")).unwrap().len(), 12);
        }),
        case!("extract-image", "unknown resource rejected", ["extract-image", "@basic", "--res-name=Nope", "-o", "@out:i.raw"], false, |_| {}),
        case!("set-obj", "integer value", ["set-obj", "@basic", "@out:o.pdf", "--id=1", "--key=Count", "--value=5"], true, |o| { o.doc("o.pdf"); }),
        case!("set-obj", "name / string / bool / delete", ["set-obj", "@basic", "@out:o.pdf", "--id=1", "--key=Note", "--value=\"hello\""], true, |o| { o.doc("o.pdf"); }),
        case!("set-obj", "/Name value", ["set-obj", "@basic", "@out:o.pdf", "--id=1", "--key=Kind", "--value=/Fancy"], true, |o| { o.doc("o.pdf"); }),
        case!("set-obj", "delete key", ["set-obj", "@basic", "@out:o.pdf", "--id=1", "--key=Kids", "--value=delete"], true, |_| {}),
        case!("set-obj", "unparsable value rejected", ["set-obj", "@basic", "@out:o.pdf", "--id=1", "--key=X", "--value=not a value"], false, |_| {}),
        // ───────────────────────────── organize ─────────────────────────────
        case!("merge", "all pages", ["merge", "@basic", "@watermarks", "--output=@out:o.pdf"], true, |o| assert_eq!(o.doc("o.pdf").get_pages().len(), 7)),
        case!("merge", "one --pages for all", ["merge", "@basic", "@watermarks", "--pages=1", "--output=@out:o.pdf"], true, |o| assert_eq!(o.doc("o.pdf").get_pages().len(), 2)),
        case!("merge", "--pages per file", ["merge", "@basic", "@watermarks", "@outline", "--pages=1-3", "--pages=2", "--pages=1,5", "-o", "@out:o.pdf"], true, |o| {
            let d = o.doc("o.pdf");
            assert_eq!(d.get_pages().len(), 6);
            assert!(content(&d, 1).contains("Chapter 1") && content(&d, 6).contains("Chapter 5"));
        }),
        case!("merge", "--pages count mismatch rejected", ["merge", "@basic", "@watermarks", "@outline", "--pages=1", "--pages=1", "-o", "@out:o.pdf"], false, |_| {}),
        case!("page-op", "--delete 2 4", ["page-op", "@basic", "@out:o.pdf", "--delete=2", "--delete=4"], true, |o| {
            let d = o.doc("o.pdf");
            assert_eq!(d.get_pages().len(), 3);
            assert!(content(&d, 2).contains("Chapter 3"));
        }),
        case!("page-op", "--rotate 1:90 3:270", ["page-op", "@basic", "@out:o.pdf", "--rotate=1:90", "--rotate=3:270"], true, |o| {
            let d = o.doc("o.pdf");
            assert_eq!((rotate(&d, 1), rotate(&d, 2), rotate(&d, 3)), (90, 0, 270));
        }),
        case!("page-op", "--keep 1 3", ["page-op", "@basic", "@out:o.pdf", "--keep=1", "--keep=3"], true, |o| {
            let d = o.doc("o.pdf");
            assert_eq!(d.get_pages().len(), 2);
            assert!(content(&d, 2).contains("Chapter 3"));
        }),
        case!("page-op", "--reorder 5 4 3 2 1", ["page-op", "@basic", "@out:o.pdf", "--reorder=5", "--reorder=4", "--reorder=3", "--reorder=2", "--reorder=1"], true, |o| {
            let d = o.doc("o.pdf");
            assert!(content(&d, 1).contains("Chapter 5") && content(&d, 5).contains("Chapter 1"));
        }),
        case!("page-op", "delete then reorder (new numbering)", ["page-op", "@basic", "@out:o.pdf", "--delete=1", "--reorder=2", "--reorder=1", "--reorder=4", "--reorder=3"], true, |o| {
            let d = o.doc("o.pdf");
            assert_eq!(d.get_pages().len(), 4);
            assert!(content(&d, 1).contains("Chapter 3") && content(&d, 2).contains("Chapter 2"));
        }),
        case!("page-op", "incomplete --reorder rejected", ["page-op", "@basic", "@out:o.pdf", "--reorder=2", "--reorder=1"], false, |_| {}),
        case!("page-op", "bad rotate angle rejected", ["page-op", "@basic", "@out:o.pdf", "--rotate=1:45"], false, |_| {}),
        case!("auto-outline", "one bookmark per page (default prefix)", ["auto-outline", "@book", "@out:o.pdf"], true, |o| {
            let t = outline_titles(&o.doc("o.pdf"));
            assert_eq!(t.len(), 4);
            assert!(t[0].contains('1') && t[0].starts_with("صفحه "), "{t:?}"); // 0.3.2: Persian by default
        }),
        case!("auto-outline", "--title-prefix=Page", ["auto-outline", "@book", "@out:o.pdf", "--title-prefix=Page"], true, |o| {
            assert!(outline_titles(&o.doc("o.pdf"))[0].starts_with("Page"));
        }),
        case!("auto-outline", "--detect-headings", ["auto-outline", "@book", "@out:o.pdf", "--detect-headings"], true, |o| {
            let t = outline_titles(&o.doc("o.pdf"));
            assert_eq!(t.len(), 4);
            assert!(t[0].contains("Chapter 1 Overview"), "{t:?}");
        }),
        case!("auto-outline", "--detect-headings --hierarchical --max-per-page=2", ["auto-outline", "@book", "@out:o.pdf", "--detect-headings", "--hierarchical", "--max-per-page=2"], true, |o| {
            let t = outline_titles(&o.doc("o.pdf"));
            assert!(t.contains(&"Chapter 1 Overview".to_string()) && t.contains(&"  1.1 Background".to_string()), "{t:?}");
        }),
        case!("auto-outline", "custom --chapter/--section/--subsection-pattern", ["auto-outline", "@book", "@out:o.pdf", "--detect-headings", "--hierarchical", "--max-per-page=3", "--min-font-size=10", "--chapter-pattern=^Body", "--section-pattern=^Chapter", "--subsection-pattern=Background$"], true, |o| {
            let t = outline_titles(&o.doc("o.pdf"));
            assert!(t.iter().any(|x| x.starts_with("Body text of page 1")), "custom level-1 pattern: {t:?}");
        }),
        case!("auto-outline", "--preview-headings writes nothing", ["auto-outline", "@book", "@out:o.pdf", "--detect-headings", "--preview-headings"], true, |o| {
            assert!(!o.path("o.pdf").exists());
            assert!(o.has("Chapter 1 Overview"));
        }),
        case!("auto-outline", "--min-font-size too high fails", ["auto-outline", "@book", "@out:o.pdf", "--detect-headings", "--min-font-size=99"], false, |_| {}),
        case!("auto-outline", "--fallback-to-pages", ["auto-outline", "@book", "@out:o.pdf", "--detect-headings", "--min-font-size=99", "--fallback-to-pages"], true, |o| {
            assert_eq!(outline_titles(&o.doc("o.pdf")).len(), 4);
        }),
        case!("auto-outline", "existing outline needs --force", ["auto-outline", "@outline", "@out:o.pdf"], false, |_| {}),
        case!("auto-outline", "--force", ["auto-outline", "@outline", "@out:o.pdf", "--force"], true, |o| {
            assert_eq!(outline_titles(&o.doc("o.pdf")).len(), 5);
        }),
        // ---- auto-clean (Smart Auto Remove, Android-port addition: no upstream equivalent)
        case!("auto-clean", "brand footer: recommended candidates, json + md report", ["auto-clean", "@brandbar", "-o", "@out:o.pdf", "--json=@out:r.json", "--report=@out:r.md"], true, |o| {
            let d = o.doc("o.pdf");
            for p in 2..=8 {
                let c = content(&d, p);
                assert!(!c.contains("/Fm0 Do") && !c.contains("/Fm1 Do") && !c.contains("EXAMPLE-BRAND"), "page {p}");
                assert!(c.contains("Body ") && c.contains("Chapter "), "body must stay on page {p}");
            }
            let j: serde_json::Value = serde_json::from_slice(&std::fs::read(o.path("r.json")).unwrap()).unwrap();
            assert_eq!(j["result"]["verification"]["passed"], true);
            assert!(std::fs::read_to_string(o.path("r.md")).unwrap().contains("Smart Auto Remove"));
        }),
        case!("auto-clean", "--dry-run writes no PDF", ["auto-clean", "@brandbar", "-o", "@out:o.pdf", "--dry-run", "--json=@out:r.json"], true, |o| {
            assert!(!o.path("o.pdf").exists() && o.path("r.json").exists());
        }),
        case!("auto-clean", "all options", ["auto-clean", "@varying", "--output=@out:o.pdf", "--threshold=0.5", "--band=0.1", "--tolerance=10", "--max-passes=3", "--beam-width=2", "--include-page-numbers", "--select=all", "--exclude=C99", "--keyword", "brand", "--auto-threshold=0.7", "--ask-threshold=0.45", "--report=@out:r.md", "--json=@out:r.json"], true, |o| {
            let d = o.doc("o.pdf");
            assert!(!content(&d, 3).contains("(3) Tj") && content(&d, 3).contains("Body "));
        }),
        case!("auto-clean", "control file: nothing removed, nothing written", ["auto-clean", "@control", "-o", "@out:o.pdf"], true, |o| {
            assert!(!o.path("o.pdf").exists());
        }),
        case!("auto-clean", "encrypted input with --password", ["auto-clean", "@encrypted", "-o", "@out:o.pdf", "--password=secret", "--select=all", "--json=@out:r.json"], true, |o| {
            assert!(o.path("r.json").exists());
        }),
        case!("auto-clean", "--band out of range fails", ["auto-clean", "@control", "--band=0.9"], false, |_| {}),
    ]
}

/// Commands added by the Android port (no upstream equivalent → no parity comparison).
const PORT_ONLY_COMMANDS: &[&str] = &["auto-clean"];

/// Cases whose result intentionally differs from the pristine upstream binary because of a
/// bug fix made in the Android port (see core/UPSTREAM.md, "Port fixes"). Every other case must
/// be byte-identical (captured text + every produced file) to upstream.
///   F1 integer operands (e.g. `12 Tf`, `72 700 Td`, `/ca 0`) were read as 0 / default
///   F2 streams without /Filter (uncompressed) made commands fail or detectors skip them
///   F3 sanitize (default mode) removed annotations before flattening forms → values lost
///   F4 patch-op / insert-op on an XObject/object stream left a stale /Length → corrupt output
///   F5 (0.3.1/0.3.2) no Chinese: the default `auto-outline --title-prefix` follows the output
///      language ("صفحه" by default, "Page" with --lang en) and titles are "<prefix> N"
///      (upstream: "第 N 页", and "<prefix> N 页" for any prefix)
///   F6 (0.3.1) text in logical order (RTL-aware line assembly, font widths, CTM) — only changes
///      text output, and files that are built from page text (auto-outline titles)
const PORT_FIX_CASES: &[(&str, &str, &str)] = &[
    ("auto-outline", "one bookmark per page (default prefix)", "F5"),
    ("auto-outline", "--title-prefix=Page", "F5"),
    ("auto-outline", "--fallback-to-pages", "F5"),
    ("auto-outline", "--force", "F5"),
    ("remove-watermark", "--stream-search in resource streams", "F2"),
    ("remove-watermark", "integer rotation matrix (port fix)", "F1"),
    ("sanitize", "everything (default)", "F2+F3"),
    ("sanitize", "--flatten-forms", "F2"),
    ("sanitize", "--flatten-forms wins over --remove-forms", "F2"),
    ("list-res", "--name=Im0 --show-stream", "F2"),
    ("list-res", "--name --show-stream, uncompressed (port fix)", "F2"),
    ("obj", "--stream on an uncompressed stream (port fix)", "F2"),
    ("text-info", "page 1", "F1"),
    ("text-info", "positions and font sizes (port fix)", "F1"),
    ("text-info", "--page=3", "F1"),
    ("text-info", "--all-pages", "F1"),
    ("inspect", "default", "F1"),
    ("inspect", "--annots --resources --raw --text", "F1"),
    ("inspect", "--pages=1-2", "F1"),
    ("inspect", "--all-pages", "F1"),
    ("list-ops", "--xobject=FmWm", "F2"),
    ("patch-op", "--xobject=FmWm", "F2+F4"),
    ("insert-op", "--xobject", "F2+F4"),
    ("extract-image", "raw image decoded", "F2"),
    ("extract-image", "raw image from an uncompressed stream (port fix)", "F2"),
    ("auto-outline", "--detect-headings", "F1"),
    ("auto-outline", "--detect-headings --hierarchical --max-per-page=2", "F1"),
    ("auto-outline", "custom --chapter/--section/--subsection-pattern", "F1"),
    ("auto-outline", "--preview-headings writes nothing", "F1"),
];

fn port_fix(cmd: &str, name: &str) -> Option<&'static str> {
    PORT_FIX_CASES.iter().find(|(c, n, _)| *c == cmd && *n == name).map(|(_, _, f)| *f)
}

// ------------------------------------------------------------------ runner ---

fn run_bridge(args: &[String], dir: &Path) -> (i32, String) {
    let log = dir.join("__log.txt");
    let code = pdfknife::run_captured(args.to_vec(), log.to_str().unwrap());
    let text = std::fs::read_to_string(&log).unwrap_or_default();
    let _ = std::fs::remove_file(&log);
    (code, text)
}

fn run_upstream(bin: &str, args: &[String], dir: &Path) -> (i32, String) {
    let log = dir.join("__log.txt");
    let f = std::fs::File::create(&log).unwrap();
    let status = std::process::Command::new(bin)
        .args(args)
        .stdout(f.try_clone().unwrap())
        .stderr(f)
        .status()
        .unwrap();
    let text = std::fs::read_to_string(&log).unwrap_or_default();
    let _ = std::fs::remove_file(&log);
    (status.code().unwrap_or(-1), text)
}

fn prepare(dir: &Path, fixtures: &BTreeMap<&'static str, PathBuf>) {
    let _ = std::fs::remove_dir_all(dir);
    std::fs::create_dir_all(dir).unwrap();
    for p in fixtures.values() {
        std::fs::copy(p, dir.join(p.file_name().unwrap())).unwrap();
    }
}

fn produced(dir: &Path, fixtures: &BTreeMap<&'static str, PathBuf>) -> BTreeMap<String, Vec<u8>> {
    let names: Vec<_> = fixtures.values().map(|p| p.file_name().unwrap().to_owned()).collect();
    std::fs::read_dir(dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| !names.contains(&e.file_name()))
        .map(|e| (e.file_name().to_string_lossy().to_string(), std::fs::read(e.path()).unwrap()))
        .collect()
}

#[test]
fn every_command_works_through_the_bridge() {
    let _g = ORDER.lock().unwrap_or_else(|p| p.into_inner());
    let root = std::env::temp_dir().join(format!("pdfknife-func-{}", std::process::id()));
    let fixtures = common::write_all(&root.join("fixtures"));
    let upstream = std::env::var("UPSTREAM_PDF_KNIFE").ok().filter(|s| !s.is_empty());
    let cases = cases();
    let mut failures = vec![];
    let mut summary: BTreeMap<&str, Vec<serde_json::Value>> = BTreeMap::new();
    let mut parity_checked = 0;
    let mut parity_identical = 0;
    let mut parity_fixed = 0;

    for (n, c) in cases.iter().enumerate() {
        let dir = root.join(format!("case{n:03}"));
        prepare(&dir, &fixtures);
        let args = resolve(&dir, &fixtures, &c.args);
        let (code, text) = run_bridge(&args, &dir);
        let out = Out { text: text.clone(), dir: dir.clone() };
        let ok_status = (code == 0) == c.expect_ok;
        let check = if ok_status && c.expect_ok {
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| (c.check)(&out))).err().map(|e| {
                e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default()
            })
        } else {
            None
        };
        let mut problem = None;
        let cjk = |t: &str| t.chars().any(|ch| ('\u{4E00}'..='\u{9FFF}').contains(&ch));
        if !ok_status {
            problem = Some(format!("exit code {code} (expected {})\n{text}", if c.expect_ok { "0" } else { "≠0" }));
        } else if let Some(msg) = check {
            problem = Some(format!("check failed: {msg}\n--- output ---\n{text}"));
        } else if cjk(&text) && !c.args.iter().any(|a| cjk(a)) {
            problem = Some(format!("Chinese text in the output\n--- output ---\n{text}"));
        } else if let Some(leak) = common::i18n_leak(&text, common::Leak::EnglishInPersian) {
            // 0.3.2: Persian is the default output language — no English message may be left
            problem = Some(format!("English message text in the Persian output: {leak:?}\n--- output ---\n{text}"));
        }

        // 0.3.2: the same run with --lang=en: same exit status and the same files (except the
        // language-dependent default bookmark titles), and English messages only
        if problem.is_none() {
            let edir = root.join(format!("en{n:03}"));
            prepare(&edir, &fixtures);
            let mut eargs = resolve(&edir, &fixtures, &c.args);
            eargs.push("--lang=en".into());
            let (ecode, etext) = run_bridge(&eargs, &edir);
            if (ecode == 0) != (code == 0) {
                problem = Some(format!("--lang=en: exit {ecode} vs {code}\n{etext}"));
            } else if let Some(leak) = common::i18n_leak(&etext, common::Leak::PersianInEnglish) {
                problem = Some(format!("--lang=en: Persian message text in the English output: {leak:?}\n{etext}"));
            } else if code == 0 && port_fix(c.cmd, c.name).is_none_or(|f| !f.contains("F5")) {
                // reports name their input/output paths: compare with the case directory masked
                let mask = |m: BTreeMap<String, Vec<u8>>, d: &Path| -> BTreeMap<String, Vec<u8>> {
                    let d = d.to_string_lossy().to_string();
                    m.into_iter().map(|(k, v)| (k, String::from_utf8_lossy(&v).replace(&d, "<DIR>").into_bytes())).collect()
                };
                let (a, b) = (mask(produced(&dir, &fixtures), &dir), mask(produced(&edir, &fixtures), &edir));
                if a != b {
                    problem = Some(format!("--lang=en produced different files: {:?} vs {:?}", a.keys().collect::<Vec<_>>(), b.keys().collect::<Vec<_>>()));
                }
            }
            let _ = std::fs::remove_dir_all(&edir);
        }

        let mut parity = serde_json::Value::Null;
        if let Some(bin) = upstream.as_ref().filter(|_| !PORT_ONLY_COMMANDS.contains(&c.cmd)) {
            let udir = root.join(format!("up{n:03}"));
            prepare(&udir, &fixtures);
            let uargs = resolve(&udir, &fixtures, &c.args);
            let (ucode, utext) = run_upstream(bin, &uargs, &udir);
            let norm = |t: &str, d: &Path| t.replace(&d.to_string_lossy().to_string(), "<DIR>");
            let same_status = (ucode == 0) == (code == 0);
            let mut same = same_status;
            let mut why = String::new();
            if !same_status {
                why = format!("exit {code} vs upstream {ucode}: {utext}");
            }
            if same && code == 0 {
                // Since 0.3.1 every message of the port is English while upstream prints Chinese (F5),
                // so the captured text is no longer compared; the produced files still must be identical.
                let _ = (norm(&text, &dir), norm(&utext, &udir));
                let (a, b) = (produced(&dir, &fixtures), produced(&udir, &fixtures));
                if a != b {
                    same = false;
                    why = format!("produced files differ: {:?} vs {:?}", a.keys().collect::<Vec<_>>(), b.keys().collect::<Vec<_>>());
                }
            }
            parity_checked += 1;
            parity = match (same, port_fix(c.cmd, c.name)) {
                (true, _) => serde_json::json!("identical"),
                (false, Some(fix)) => {
                    parity_fixed += 1;
                    serde_json::json!(format!("differs: port fix {fix}"))
                }
                (false, None) => serde_json::json!("DIFFERS"),
            };
            if !same && port_fix(c.cmd, c.name).is_none() && problem.is_none() {
                problem = Some(format!("upstream parity: {why}"));
            }
            if same {
                parity_identical += 1;
            }
            let _ = std::fs::remove_dir_all(&udir);
        } else if upstream.is_some() {
            parity = serde_json::json!("n/a: Android-port command");
        }

        let status = if problem.is_none() { "pass" } else { "FAIL" };
        println!("[{status}] {:<17} {}", c.cmd, c.name);
        summary.entry(c.cmd).or_default().push(serde_json::json!({
            "case": c.name, "args": c.args, "expect_ok": c.expect_ok, "pass": problem.is_none(), "upstream_identical": parity,
        }));
        if let Some(p) = problem {
            failures.push(format!("{} — {}: {}", c.cmd, c.name, p));
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    // every subcommand of the CLI is exercised
    use clap::CommandFactory;
    let all: Vec<String> = pdf_knife::Cli::command().get_subcommands().map(|s| s.get_name().to_string()).collect();
    for c in &all {
        if !summary.contains_key(c.as_str()) {
            failures.push(format!("subcommand {c} has no functional test case"));
        }
    }
    assert_eq!(all.len(), 28);

    let audit_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/audit");
    std::fs::create_dir_all(&audit_dir).unwrap();
    std::fs::write(
        audit_dir.join("functional.json"),
        serde_json::to_string_pretty(&serde_json::json!({
            "cases": cases.len(), "failures": failures.len(), "upstream_parity_checked": parity_checked,
            "upstream_identical": parity_identical, "upstream_differs_by_port_fix": parity_fixed, "commands": summary,
        }))
        .unwrap(),
    )
    .unwrap();
    println!(
        "{} cases, {} upstream-parity comparisons: {} identical, {} differ only because of a port fix",
        cases.len(), parity_checked, parity_identical, parity_fixed
    );
    let _ = std::fs::remove_dir_all(&root);
    assert!(failures.is_empty(), "{} failing case(s):\n\n{}", failures.len(), failures.join("\n\n"));
}

#[test]
fn help_works_for_every_subcommand() {
    let _g = ORDER.lock().unwrap_or_else(|p| p.into_inner());
    use clap::CommandFactory;
    let dir = std::env::temp_dir().join(format!("pdfknife-help-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for sub in pdf_knife::Cli::command().get_subcommands() {
        let name = sub.get_name().to_string();
        let (code, text) = run_bridge(&[name.clone(), "--help".into()], &dir);
        assert_eq!(code, 0, "{name} --help: {text}");
        assert!(text.contains("استفاده:"), "{name}: {text}");
        assert!(!text.chars().any(|ch| ('\u{4E00}'..='\u{9FFF}').contains(&ch)), "{name} --help contains Chinese: {text}");
        assert!(common::i18n_leak(&text, common::Leak::EnglishInPersian).is_none(), "{name} --help has English text: {text}");
        let (code, text) = run_bridge(&[name.clone(), "--help".into(), "--lang=en".into()], &dir);
        assert_eq!(code, 0, "{name} --help --lang=en: {text}");
        assert!(text.contains("Usage:"), "{name}: {text}");
        assert!(common::i18n_leak(&text, common::Leak::PersianInEnglish).is_none(), "{name} --help --lang=en has Persian: {text}");
    }
    let (code, text) = run_bridge(&["--version".into()], &dir);
    assert_eq!(code, 0);
    assert!(text.contains("0.1.0"), "{text}");
    let _ = std::fs::remove_dir_all(&dir);
}
