//! Smart Auto Remove (`auto-clean`): decision engine + end-to-end removal on synthetic fixtures
//! that reproduce real-world structures (InDesign brand footer, repeated logo, diagonal transparent
//! watermark, Artifact watermark, stamp annotation) and on control files that must stay untouched.

mod common;

use pdf_knife::auto::apply::{Strategy, apply_strategy, body_sig, damage};
use pdf_knife::auto::engine::{AHP, Band, Params, ahp_weights, analyze_doc, dbscan, find_candidates, topsis};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

static ORDER: Mutex<()> = Mutex::new(());

fn fixtures() -> &'static (PathBuf, std::collections::BTreeMap<&'static str, PathBuf>) {
    static F: OnceLock<(PathBuf, std::collections::BTreeMap<&'static str, PathBuf>)> = OnceLock::new();
    F.get_or_init(|| {
        let root = std::env::temp_dir().join(format!("pdfknife-auto-{}", std::process::id()));
        let m = common::write_all(&root.join("fx"));
        (root, m)
    })
}

fn fx(name: &str) -> PathBuf {
    fixtures().1[name].clone()
}

fn run(args: &[&str]) -> (i32, String) {
    let dir = &fixtures().0;
    let log = dir.join(format!("log-{}.txt", args.join("_").len()));
    let code = pdfknife::run_captured(args.iter().map(|s| s.to_string()).collect(), log.to_str().unwrap());
    let text = std::fs::read_to_string(&log).unwrap_or_default();
    (code, text)
}

/// Run auto-clean with extra args; returns the JSON report and the output path.
fn auto(fixture: &str, extra: &[&str]) -> (Value, PathBuf, String) {
    let dir = fixtures().0.join(format!("{fixture}-{}", extra.join("").replace(['-', '/', ','], "")));
    std::fs::create_dir_all(&dir).unwrap();
    let out = dir.join("out.pdf");
    let json = dir.join("r.json");
    let inp = fx(fixture);
    let mut args = vec!["auto-clean", inp.to_str().unwrap(), "-o", out.to_str().unwrap(), "--json", json.to_str().unwrap()];
    args.extend_from_slice(extra);
    let (code, text) = run(&args);
    assert_eq!(code, 0, "auto-clean failed:\n{text}");
    let v: Value = serde_json::from_str(&std::fs::read_to_string(&json).unwrap()).unwrap();
    (v, out, text)
}

fn cands<'a>(v: &'a Value, band: &str) -> Vec<&'a Value> {
    v["candidates"].as_array().unwrap().iter().filter(|c| c["band"] == band).collect()
}

fn page_content(p: &Path, page: u32) -> String {
    let d = lopdf::Document::load(p).unwrap();
    String::from_utf8_lossy(&d.get_page_content(d.get_pages()[&page]).unwrap()).to_string()
}

fn verification_passed(v: &Value) {
    let ver = &v["result"]["verification"];
    assert_eq!(ver["passed"], true, "verification: {ver:#}");
    assert_eq!(ver["body_blocks_changed"], 0);
    assert_eq!(ver["body_text_runs_changed"], 0);
    assert_eq!(ver["page_count_ok"], true);
}

// ------------------------------------------------------------------ engine --

#[test]
fn ahp_matrix_is_consistent_and_weights_sum_to_one() {
    let (w, cr) = ahp_weights(&AHP);
    assert!(cr < 0.1, "AHP consistency ratio {cr} must be < 0.1");
    assert!((w.iter().sum::<f64>() - 1.0).abs() < 1e-9);
    // body safety is the most important criterion, distinctness the least
    let max = w.iter().cloned().fold(0.0, f64::max);
    assert_eq!(w[5], max);
    assert!(w[4] < w[0] && w[4] < w[1]);
}

#[test]
fn topsis_is_monotonic_and_bounded() {
    let lo = topsis(&[0.0; 6]);
    let hi = topsis(&[1.0; 6]);
    assert!(lo.abs() < 1e-12 && (hi - 1.0).abs() < 1e-12);
    let mut c = [0.5; 6];
    let base = topsis(&c);
    for i in 0..6 {
        c[i] = 0.9;
        assert!(topsis(&c) > base, "raising criterion {i} must raise closeness");
        c[i] = 0.5;
    }
}

#[test]
fn dbscan_groups_small_drift_and_splits_far_repeats() {
    // same element drifting 3 pt per page + one far away + two near each other elsewhere
    let pts = vec![[100.0, 20.0, 50.0, 10.0], [103.0, 21.0, 50.0, 10.0], [106.0, 19.0, 50.0, 10.0], [300.0, 700.0, 50.0, 10.0], [400.0, 400.0, 50.0, 10.0], [405.0, 402.0, 50.0, 10.0]];
    let l = dbscan(&pts, 12.0);
    assert!(l[0] == l[1] && l[1] == l[2], "{l:?}");
    assert!(l[3] != l[0] && l[4] != l[0] && l[3] != l[4]);
    assert_eq!(l[4], l[5]);
}

// ------------------------------------------------------- fixtures: engine --

#[test]
fn brand_footer_found_and_nothing_else_recommended() {
    let _g = ORDER.lock().unwrap_or_else(|p| p.into_inner());
    let d = lopdf::Document::load(fx("brandbar")).unwrap();
    let an = analyze_doc(&d);
    let c = find_candidates(&an, &Params::default());
    let auto: Vec<_> = c.iter().filter(|c| c.band == Band::Auto).collect();
    assert_eq!(auto.len(), 3, "{:#?}", c.iter().map(|c| (&c.id, &c.group, c.confidence, &c.text)).collect::<Vec<_>>());
    for a in &auto {
        assert_eq!(a.pages, (2..=8).collect::<Vec<u32>>(), "{} must cover pages 2-8", a.id);
        assert!(a.confidence >= 0.7);
        assert!(!a.contributions.is_empty());
    }
    let groups: Vec<&str> = auto.iter().map(|a| a.group.as_str()).collect();
    assert_eq!(groups.iter().filter(|g| **g == "repeated_form").count(), 2);
    assert!(auto.iter().any(|a| a.text.contains("WWW.EXAMPLE-BRAND.COM")));
    // the drifting body decoration, the per-page titles and the page numbers are not recommended
    for k in c.iter().filter(|c| c.band != Band::Auto) {
        assert!(!k.text.contains("BRAND"), "{k:?}");
    }
    assert!(c.iter().any(|k| k.group == "running_text" && k.band == Band::Keep));
    assert!(c.iter().any(|k| k.group == "page_number" && k.band == Band::Keep && k.vetoed == Some("page_numbers_off")));
}

#[test]
fn control_and_varying_body_have_no_recommended_or_ask_candidates() {
    let _g = ORDER.lock().unwrap_or_else(|p| p.into_inner());
    for f in ["control", "varying"] {
        let d = lopdf::Document::load(fx(f)).unwrap();
        let c = find_candidates(&analyze_doc(&d), &Params::default());
        let bad: Vec<_> = c.iter().filter(|c| c.band != Band::Keep).map(|c| (&c.id, &c.group, c.confidence, &c.text)).collect();
        assert!(bad.is_empty(), "{f}: false positives {bad:?}");
    }
}

// ----------------------------------------------------- fixtures: end to end --

#[test]
fn removes_brand_footer_and_keeps_body() {
    let _g = ORDER.lock().unwrap_or_else(|p| p.into_inner());
    let (v, out, _text) = auto("brandbar", &["--report", &fixtures().0.join("brand.md").to_string_lossy()]);
    verification_passed(&v);
    assert_eq!(v["result"]["passes"], 1);
    for p in 2..=8 {
        let c = page_content(&out, p);
        assert!(!c.contains("/Fm0 Do") && !c.contains("/Fm1 Do") && !c.contains("WWW.EXAMPLE-BRAND.COM"), "page {p}:\n{c}");
        assert!(c.contains("PlacedPDF") && c.contains("Body ") && c.contains("Chapter "), "body must stay on page {p}");
        assert!(c.contains(&format!("({})", p + 40)), "page number must stay on page {p}");
        assert!(c.contains("470.5"), "decorative tab must stay on page {p}");
    }
    assert!(page_content(&out, 1).contains("/ImC Do"));
    let removed = v["result"]["removed_per_page"].as_object().unwrap();
    assert_eq!(removed.len(), 7);
    let md = std::fs::read_to_string(fixtures().0.join("brand.md")).unwrap();
    assert!(md.contains("Verification") && md.contains("راستی‌آزمایی") && md.contains("Passed / قبول: true"));
}

#[test]
fn removes_repeated_logo_and_diagonal_transparent_watermark() {
    let _g = ORDER.lock().unwrap_or_else(|p| p.into_inner());
    let (v, out, _) = auto("logos", &[]);
    verification_passed(&v);
    let groups: Vec<&str> = cands(&v, "auto").iter().map(|c| c["group"].as_str().unwrap()).collect();
    assert!(groups.contains(&"repeated_image") && groups.contains(&"repeated_text"), "{groups:?}");
    for p in 1..=4 {
        let c = page_content(&out, p);
        assert!(!c.contains("/Logo Do") && !c.contains("CONFIDENTIAL"), "{c}");
        assert!(c.contains("Body "));
    }
}

#[test]
fn removes_artifact_watermark_stamp_and_transparent_text_single_page() {
    let _g = ORDER.lock().unwrap_or_else(|p| p.into_inner());
    let (v, out, _) = auto("marks", &[]);
    verification_passed(&v);
    let groups: Vec<&str> = cands(&v, "auto").iter().map(|c| c["group"].as_str().unwrap()).collect();
    assert!(groups.contains(&"tagged_watermark") && groups.contains(&"annotation") && groups.contains(&"transparent_or_rotated"), "{groups:?}");
    let c = page_content(&out, 1);
    assert!(!c.contains("DRAFT-ARTIFACT") && !c.contains("SAMPLE"));
    let d = lopdf::Document::load(&out).unwrap();
    let pd = d.get_object(d.get_pages()[&1]).unwrap().as_dict().unwrap();
    let annots = pd.get(b"Annots").unwrap().as_array().unwrap();
    assert_eq!(annots.len(), 1, "the note annotation must stay, the stamp must go");
}

#[test]
fn control_file_writes_nothing_and_varying_body_untouched() {
    let _g = ORDER.lock().unwrap_or_else(|p| p.into_inner());
    let (v, out, _) = auto("control", &[]);
    assert_eq!(v["result"]["nothing_selected"], true);
    assert!(!out.exists());
    let (v, out, _) = auto("varying", &[]);
    assert_eq!(v["result"]["nothing_selected"], true);
    assert!(!out.exists());
    // page numbers only with the toggle, body untouched
    let (v, out, _) = auto("varying", &["--include-page-numbers"]);
    verification_passed(&v);
    let sel: Vec<&Value> = v["candidates"].as_array().unwrap().iter().filter(|c| c["selected"] == true).collect();
    assert_eq!(sel.len(), 1);
    assert_eq!(sel[0]["group"], "page_number");
    for p in 1..=6 {
        let c = page_content(&out, p);
        assert!(!c.contains(&format!("({p}) Tj")) && c.contains("Body ") && c.contains("Part "), "{c}");
    }
}

#[test]
fn dry_run_select_exclude_and_reasons() {
    let _g = ORDER.lock().unwrap_or_else(|p| p.into_inner());
    let (v, out, _) = auto("brandbar", &["--dry-run"]);
    assert!(!out.exists());
    assert_eq!(v["result"]["dry_run"], true);
    let c1 = &v["candidates"][0];
    assert!(c1["reasons"].as_array().unwrap().len() >= 3);
    assert!(c1["features"]["coverage"].as_f64().unwrap() > 0.8);
    assert!(v["engine"]["ahp_consistency_ratio"].as_f64().unwrap() < 0.1);
    // explicit selection + exclusion
    let (v, out, _) = auto("brandbar", &["--select", "C01,C02", "--exclude", "C02"]);
    verification_passed(&v);
    let chosen: Vec<&str> = v["result"]["chosen"].as_array().unwrap().iter().map(|c| c["candidate"].as_str().unwrap()).collect();
    assert_eq!(chosen, vec!["C01"]);
    assert!(page_content(&out, 2).contains("/Fm0 Do") || page_content(&out, 2).contains("/Fm1 Do"));
}

#[test]
fn damage_is_detected_for_a_strategy_that_hits_the_body() {
    let _g = ORDER.lock().unwrap_or_else(|p| p.into_inner());
    // core stream-search on a body string deletes the enclosing clip group (the whole body):
    // the verification objective must see the damage so the search rolls it back.
    let d = lopdf::Document::load(fx("brandbar")).unwrap();
    let an = analyze_doc(&d);
    let prm = Params::default();
    let mut cs = find_candidates(&an, &Params { include_page_numbers: true, ..prm.clone() });
    let pn = cs.iter_mut().find(|c| c.group == "page_number").unwrap().clone();
    // turn it into a fake candidate pointing at one body line of page 2
    let body = an.pages[1].blocks.iter().find(|b| b.in_clip && b.text().starts_with("Body 2.0")).unwrap();
    let mut fake = pn.clone();
    fake.pages = vec![2];
    fake.slot = false;
    fake.keys = [body.key].into_iter().collect();
    fake.members.truncate(1);
    fake.members[0].page = 2;
    fake.members[0].bbox = body.bbox;
    fake.members[0].raw_texts = body.raw_texts.clone();
    fake.members[0].xobjs.clear();
    let mut d2 = d.clone();
    let tmp = fixtures().0.join("dmg");
    assert!(apply_strategy(&mut d2, &fake, Strategy::CoreStreamSearch, &prm, &tmp, &[&fake]).unwrap());
    let (db, dt) = damage(&body_sig(&an, &[&fake], prm.tol), &body_sig(&analyze_doc(&d2), &[&fake], prm.tol), None);
    assert!(db + dt > 5, "stream-search removed the whole clipped body; damage {db}+{dt} must be detected");
    // while dropping just that block is lossless
    let mut d3 = d.clone();
    assert!(apply_strategy(&mut d3, &fake, Strategy::DropBlock, &prm, &tmp, &[&fake]).unwrap());
    let (db, dt) = damage(&body_sig(&an, &[&fake], prm.tol), &body_sig(&analyze_doc(&d3), &[&fake], prm.tol), None);
    assert_eq!(db + dt, 0);
}
