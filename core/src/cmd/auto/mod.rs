//! `auto-clean` — Smart Auto Remove (Android port addition, not in upstream pdf-knife).
//!
//! Analyzes every page, finds repeated / watermark-like elements with a scoring engine
//! (clustering + logistic model + AHP/TOPSIS, see `docs/AUTO_ALGORITHM.md`), removes the
//! selected ones with an iterative beam search over removal strategies, re-analyzes the
//! output after each pass, verifies that the body is untouched and writes a report.

pub mod apply;
pub mod engine;
pub mod interp;

use crate::util::{load_document, save_document};
use apply::{Strategy, body_sig, damage, locate, page_texts, search, tmp_base_for};
use engine::{Band, Candidate, FEATURES, Params, analyze_doc, find_candidates};
use interp::Rect;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

pub struct Options {
    pub input: PathBuf,
    pub output: Option<PathBuf>,
    pub dry_run: bool,
    pub params: Params,
    pub max_passes: u32,
    pub beam_width: usize,
    pub select: Option<String>,
    pub exclude: Option<String>,
    pub report: Option<PathBuf>,
    pub json: Option<PathBuf>,
}

fn rect_json(r: &Option<Rect>) -> Value {
    match r {
        Some(r) => json!([round2(r.x0), round2(r.y0), round2(r.x1), round2(r.y1)]),
        None => Value::Null,
    }
}

fn round2(x: f64) -> f64 {
    (x * 100.0).round() / 100.0
}

fn round3(x: f64) -> f64 {
    (x * 1000.0).round() / 1000.0
}

fn cand_json(c: &Candidate, selected: bool, n_pages: usize) -> Value {
    let feats: serde_json::Map<String, Value> = FEATURES.iter().zip(c.features.iter()).map(|(k, v)| (k.to_string(), json!(round3(*v)))).collect();
    let crit: serde_json::Map<String, Value> = engine::CRITERIA.iter().zip(c.criteria.iter()).map(|(k, v)| (k.to_string(), json!(round3(*v)))).collect();
    json!({
        "id": c.id,
        "group": c.group,
        "kind": c.kind.label(),
        "band": c.band.label(),
        "confidence": round3(c.confidence),
        "p_model": round3(c.p_model),
        "topsis": round3(c.topsis),
        "selected": selected,
        "pages": c.pages,
        "coverage": round3(c.pages.len() as f64 / n_pages.max(1) as f64),
        "occurrences": c.members.len(),
        "text": c.text,
        "fonts": c.fonts,
        "xobjects": c.members.iter().flat_map(|m| m.xobjs.iter().map(|x| x.0.clone())).collect::<BTreeSet<_>>(),
        "vetoed": c.vetoed,
        "reasons": c.contributions.iter().take(6).map(|(f, v)| json!({"feature": f, "contribution": round3(*v)})).collect::<Vec<_>>(),
        "features": feats,
        "criteria": crit,
        "boxes": c.members.iter().map(|m| json!({"page": m.page, "bbox": rect_json(&m.bbox)})).collect::<Vec<_>>(),
    })
}

fn parse_ids(s: &Option<String>) -> Option<BTreeSet<String>> {
    s.as_ref().map(|v| v.split([',', ' ', ';']).map(|x| x.trim().to_uppercase()).filter(|x| !x.is_empty()).collect())
}

pub fn auto_clean(o: Options, password: &Option<String>) -> anyhow::Result<()> {
    let prm = &o.params;
    anyhow::ensure!((0.0..=1.0).contains(&prm.threshold), "{}", tr!( "--threshold must be between 0 and 1"));
    anyhow::ensure!(prm.band > 0.0 && prm.band < 0.5, "{}", tr!( "--band must be between 0 and 0.5"));
    let doc = load_document(&o.input, password)?;
    let n_pages = doc.get_pages().len();
    let an = analyze_doc(&doc);
    let cands = find_candidates(&an, prm);

    // ---- full analysis summary (same facts doc-info / list-res / list-images / list-annots report)
    let mut fonts = BTreeSet::new();
    let mut images = 0usize;
    let mut forms = 0usize;
    let mut annots = 0usize;
    let mut text_runs = 0usize;
    let mut ops = 0usize;
    for p in &an.pages {
        ops += p.ops.len();
        for b in &p.blocks {
            fonts.extend(b.fonts.iter().cloned());
            images += b.images;
            forms += b.xobjs.iter().filter(|_| b.kind == interp::Kind::Form).count();
            if b.kind == interp::Kind::Annot {
                annots += 1;
            }
            text_runs += b.raw_texts.len();
        }
    }
    let info_str = |k: &[u8]| -> Option<String> {
        let info = doc.trailer.get(b"Info").ok().and_then(|i| interp::dict_of(&doc, i))?;
        let v = interp::deref(&doc, info.get(k).ok()?);
        Some(lopdf::decode_text_string(v).unwrap_or_else(|_| format!("{v:?}")))
    };
    let outline_entries = doc.get_toc().map(|t| t.toc.len()).unwrap_or(0);
    let analysis = json!({
        "pages": n_pages,
        "operators": ops,
        "blocks": an.pages.iter().map(|p| p.blocks.len()).sum::<usize>(),
        "text_runs": text_runs,
        "fonts": fonts,
        "images_drawn": images,
        "form_xobjects_drawn": forms,
        "annotations": annots,
        "outline_entries": outline_entries,
        "producer": info_str(b"Producer"),
        "creator": info_str(b"Creator"),
        "encrypted": doc.is_encrypted() || password.is_some(),
    });

    // ---- selection
    let explicit = parse_ids(&o.select);
    let excluded = parse_ids(&o.exclude).unwrap_or_default();
    let is_sel = |c: &Candidate| -> bool {
        if excluded.contains(&c.id) {
            return false;
        }
        match &explicit {
            Some(s) if s.contains("ALL") => c.band != Band::Keep,
            Some(s) if s.contains("RECOMMENDED") => c.band == Band::Auto,
            Some(s) => s.contains(&c.id),
            None => c.band == Band::Auto,
        }
    };
    let selected: Vec<Candidate> = cands.iter().filter(|c| is_sel(c)).cloned().collect();

    // ---- print analysis
    let (w, cr) = engine::ahp_weights(&engine::AHP);
    println!("{}", tr!("Smart Auto Remove (auto-clean) — {}", o.input.display()));
    println!("{}", tr!("Pages: {n_pages}   blocks analysed: {}   fonts: {}   images drawn: {images}   annotations: {annots}", analysis["blocks"], fonts.len()));
    println!("{}", tr!("Engine: DBSCAN clustering (ε={} pt) · logistic model · AHP-TOPSIS (CR={:.3}) · bands auto≥{} / ask≥{}", prm.tol, cr, prm.auto_t, prm.ask_t));
    println!("{}", tr!("Candidates: {} (auto {}, ask {}, keep {}), selected {}", cands.len(), cands.iter().filter(|c| c.band == Band::Auto).count(), cands.iter().filter(|c| c.band == Band::Ask).count(), cands.iter().filter(|c| c.band == Band::Keep).count(), selected.len()));
    for c in &cands {
        let mark = if selected.iter().any(|s| s.id == c.id) { "[x]" } else { "[ ]" };
        let reasons: Vec<String> = c.contributions.iter().take(3).map(|(f, v)| format!("{f} {v:+.2}")).collect();
        println!("{}", tr!(
            "{mark} {} {:<5} {:<22} conf {:.2} (P {:.2}, TOPSIS {:.2}) pages {}/{} {} “{}” — {}{}",
            c.id,
            c.band.label(),
            c.group,
            c.confidence,
            c.p_model,
            c.topsis,
            c.pages.len(),
            n_pages,
            page_list(&c.pages),
            trunc(&c.text, 40),
            reasons.join(", "),
            c.vetoed.map(|v| tr!(" (veto: {v})")).unwrap_or_default()
        ));
    }

    let mut result = json!({"dry_run": o.dry_run});
    let mut md_result = String::new();
    if !o.dry_run && !selected.is_empty() {
        let output = o.output.clone().unwrap_or_else(|| {
            let stem = o.input.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "out".into());
            o.input.with_file_name(format!("{stem}_clean.pdf"))
        });
        let tmp = tmp_base_for(&output);
        let res = search(&doc, &selected, prm, o.max_passes, o.beam_width, &tmp)?;
        let mut out_doc = res.doc;
        save_document(&mut out_doc, &output)?;

        // ---- verification on the written file
        let re = load_document(&output, &None).or_else(|_| load_document(&output, password));
        let parses = re.is_ok();
        let mut ver = json!({"output_parses": parses});
        let mut removed_pp: BTreeMap<u32, Vec<String>> = BTreeMap::new();
        if let Ok(rd) = re {
            let an2 = analyze_doc(&rd);
            let sel_refs: Vec<&Candidate> = selected.iter().collect();
            let (db, dt) = damage(&body_sig(&an, &sel_refs, prm.tol), &body_sig(&an2, &sel_refs, prm.tol), None);
            let t0 = page_texts(&an);
            let t1 = page_texts(&an2);
            let mut removed_strings: BTreeSet<String> = BTreeSet::new();
            let mut unexpected: Vec<String> = vec![];
            let cand_texts: BTreeMap<u32, BTreeSet<String>> = {
                let mut m: BTreeMap<u32, BTreeSet<String>> = BTreeMap::new();
                for c in &selected {
                    for mm in &c.members {
                        m.entry(mm.page).or_default().extend(mm.texts.iter().cloned());
                    }
                }
                m
            };
            for p in 1..=n_pages as u32 {
                let a = t0.get(&p).cloned().unwrap_or_default();
                let mut b = t1.get(&p).cloned().unwrap_or_default();
                for s in a {
                    if let Some(i) = b.iter().position(|x| *x == s) {
                        b.remove(i);
                    } else if cand_texts.get(&p).map(|c| c.contains(&s)).unwrap_or(false) {
                        removed_strings.insert(s);
                    } else {
                        unexpected.push(format!("p{p}: -“{}”", trunc(&s, 60)));
                    }
                }
                for s in b {
                    unexpected.push(format!("p{p}: +“{}”", trunc(&s, 60)));
                }
            }
            let left: BTreeMap<String, usize> = selected.iter().map(|c| (c.id.clone(), locate(&an2, c, prm.tol).len())).collect();
            for c in &selected {
                let remaining_pages: BTreeSet<u32> = locate(&an2, c, prm.tol).iter().map(|b| b.page).collect();
                for p in &c.pages {
                    if !remaining_pages.contains(p) {
                        removed_pp.entry(*p).or_default().push(c.id.clone());
                    }
                }
            }
            let pc_ok = rd.get_pages().len() == n_pages;
            let body_ok = db == 0 && dt == 0 && unexpected.is_empty();
            ver = json!({
                "output_parses": parses,
                "page_count_before": n_pages,
                "page_count_after": rd.get_pages().len(),
                "page_count_ok": pc_ok,
                "body_blocks_changed": db,
                "body_text_runs_changed": dt,
                "body_text_intact": body_ok,
                "removed_strings": removed_strings,
                "unexpected_text_changes": unexpected,
                "remaining_occurrences": left,
                "passed": parses && pc_ok && body_ok,
            });
        }
        let chosen: Vec<Value> = res.chosen.iter().map(|(c, s, p)| json!({"candidate": c, "strategy": s.label(), "pass": p})).collect();
        let attempts: Vec<Value> = res
            .attempts
            .iter()
            .map(|a| json!({"pass": a.pass, "candidate": a.candidate, "strategy": a.strategy.label(), "applied": a.applied, "removed": a.removed, "remaining": a.remaining, "damage_blocks": a.damage_blocks, "damage_texts": a.damage_texts, "objective": if a.objective.is_finite() { json!(round3(a.objective)) } else { Value::Null }, "accepted": a.accepted}))
            .collect();
        result = json!({
            "dry_run": false,
            "output": output.to_string_lossy(),
            "passes": res.passes,
            "rolled_back_passes": res.rolled_back_passes,
            "chosen": chosen,
            "attempts": attempts,
            "removed_per_page": removed_pp.iter().map(|(p, v)| (p.to_string(), json!(v))).collect::<serde_json::Map<_, _>>(),
            "verification": ver,
        });
        println!();
        println!("{}", tr!("Output: {}", output.display()));
        println!("{}", tr!("Passes: {}   rolled back: {:?}", res.passes, res.rolled_back_passes));
        for (c, s, p) in &res.chosen {
            println!("{}", tr!("  pass {p}: {c} removed with {}", s.label()));
        }
        let v = &result["verification"];
        println!("{}", tr!(
            "Verification: parses={} pages {}→{} body blocks changed={} body text runs changed={} body text intact={} → {}",
            v["output_parses"], v["page_count_before"], v["page_count_after"], v["body_blocks_changed"], v["body_text_runs_changed"], v["body_text_intact"], if v["passed"] == json!(true) { "PASSED" } else { "FAILED" }
        ));
        md_result = md_result_section(&result, &selected);
        let _ = std::fs::remove_file(tmp.with_extension("auto-in.pdf"));
        let _ = std::fs::remove_file(tmp.with_extension("auto-out.pdf"));
    } else if !o.dry_run {
        println!("{}", tr!("Nothing selected — no output written."));
        result = json!({"dry_run": false, "nothing_selected": true});
    }

    let sel_ids: BTreeSet<String> = selected.iter().map(|c| c.id.clone()).collect();
    let report = json!({
        "tool": "pdf-knife auto-clean",
        "version": env!("CARGO_PKG_VERSION"),
        "input": o.input.to_string_lossy(),
        "pages": n_pages,
        "page_boxes": an.pages.iter().map(|p| rect_json(&Some(p.mediabox))).collect::<Vec<_>>(),
        "params": {"threshold": prm.threshold, "band": prm.band, "tolerance": prm.tol, "include_page_numbers": prm.include_page_numbers, "keywords": prm.keywords, "auto_threshold": prm.auto_t, "ask_threshold": prm.ask_t, "max_passes": o.max_passes, "beam_width": o.beam_width},
        "engine": {"ahp_criteria": engine::CRITERIA, "ahp_weights": w.iter().map(|x| round3(*x)).collect::<Vec<_>>(), "ahp_consistency_ratio": round3(cr), "logistic_bias": engine::BIAS, "logistic_weights": FEATURES.iter().zip(engine::WEIGHTS.iter()).map(|(k, v)| (k.to_string(), json!(v))).collect::<serde_json::Map<_, _>>()},
        "analysis": analysis,
        "candidates": cands.iter().map(|c| cand_json(c, sel_ids.contains(&c.id), n_pages)).collect::<Vec<_>>(),
        "result": result,
    });
    if let Some(j) = &o.json {
        std::fs::write(j, serde_json::to_string_pretty(&report)?)?;
        println!("{}", tr!("JSON report: {}", j.display()));
    }
    if let Some(r) = &o.report {
        std::fs::write(r, markdown(&report, &cands, &sel_ids, &md_result))?;
        println!("{}", tr!("Markdown report: {}", r.display()));
    }
    let _ = Strategy::DropBlock;
    Ok(())
}

fn trunc(s: &str, n: usize) -> String {
    let c: Vec<char> = s.chars().collect();
    if c.len() > n { format!("{}…", c[..n].iter().collect::<String>()) } else { s.to_string() }
}

pub fn page_list(p: &[u32]) -> String {
    let mut out = vec![];
    let mut i = 0;
    while i < p.len() {
        let mut j = i;
        while j + 1 < p.len() && p[j + 1] == p[j] + 1 {
            j += 1;
        }
        out.push(if j > i { format!("{}-{}", p[i], p[j]) } else { p[i].to_string() });
        i = j + 1;
    }
    out.join(",")
}

fn md_result_section(r: &Value, sel: &[Candidate]) -> String {
    let mut s = String::new();
    s.push_str("\n## Result / نتیجه\n\n");
    s.push_str(&format!("- Output / خروجی: `{}`\n", r["output"].as_str().unwrap_or("")));
    s.push_str(&format!("- Passes / تعداد دورها: {} (rolled back / برگشت‌خورده: {})\n", r["passes"], r["rolled_back_passes"]));
    s.push_str("\n| Pass | Candidate | Strategy |\n|---|---|---|\n");
    for c in r["chosen"].as_array().into_iter().flatten() {
        s.push_str(&format!("| {} | {} | {} |\n", c["pass"], c["candidate"].as_str().unwrap_or(""), c["strategy"].as_str().unwrap_or("")));
    }
    s.push_str("\n### Removed per page / حذف‌شده در هر صفحه\n\n| Page | Candidates |\n|---|---|\n");
    if let Some(m) = r["removed_per_page"].as_object() {
        let mut v: Vec<(u32, String)> = m.iter().map(|(k, v)| (k.parse().unwrap_or(0), v.as_array().map(|a| a.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join(", ")).unwrap_or_default())).collect();
        v.sort();
        for (p, ids) in v {
            let names: Vec<String> = ids
                .split(", ")
                .map(|id| sel.iter().find(|c| c.id == id).map(|c| format!("{id} ({})", c.group)).unwrap_or_else(|| id.to_string()))
                .collect();
            s.push_str(&format!("| {p} | {} |\n", names.join(", ")));
        }
    }
    let v = &r["verification"];
    s.push_str("\n### Verification / راستی‌آزمایی\n\n");
    s.push_str(&format!("- Output parses / خروجی سالم خوانده می‌شود: {}\n", v["output_parses"]));
    s.push_str(&format!("- Pages before → after / صفحات قبل ← بعد: {} → {}\n", v["page_count_before"], v["page_count_after"]));
    s.push_str(&format!("- Body blocks changed / بلوک‌های متن اصلی تغییرکرده: {}\n", v["body_blocks_changed"]));
    s.push_str(&format!("- Body text runs changed / قطعه‌های متن اصلی تغییرکرده: {}\n", v["body_text_runs_changed"]));
    s.push_str(&format!("- Body text intact / متن اصلی دست‌نخورده: {}\n", v["body_text_intact"]));
    s.push_str(&format!("- Removed strings / رشته‌های حذف‌شده: {}\n", v["removed_strings"]));
    s.push_str(&format!("- Remaining occurrences / موارد باقی‌مانده: {}\n", v["remaining_occurrences"]));
    s.push_str(&format!("- **Passed / قبول: {}**\n", v["passed"]));
    s.push_str("\n### Search log / روند جستجو\n\n| Pass | Candidate | Strategy | Removed | Left | Damage | J | Kept |\n|---|---|---|---|---|---|---|---|\n");
    for a in r["attempts"].as_array().into_iter().flatten() {
        s.push_str(&format!(
            "| {} | {} | {} | {} | {} | {}+{} | {} | {} |\n",
            a["pass"], a["candidate"].as_str().unwrap_or(""), a["strategy"].as_str().unwrap_or(""), a["removed"], a["remaining"], a["damage_blocks"], a["damage_texts"], a["objective"], if a["accepted"] == json!(true) { "✅" } else { "↩︎" }
        ));
    }
    s
}

fn markdown(r: &Value, cands: &[Candidate], sel: &BTreeSet<String>, result: &str) -> String {
    let mut s = String::new();
    s.push_str("# Smart Auto Remove report / گزارش حذف خودکار هوشمند\n\n");
    s.push_str(&format!("- Input / ورودی: `{}`\n- Pages / صفحات: {}\n", r["input"].as_str().unwrap_or(""), r["pages"]));
    let a = &r["analysis"];
    s.push_str(&format!(
        "- Analysis / تحلیل: {} operators, {} blocks, {} text runs, {} fonts, {} images, {} annotations, {} outline entries, producer {}\n",
        a["operators"], a["blocks"], a["text_runs"], a["fonts"].as_array().map(|x| x.len()).unwrap_or(0), a["images_drawn"], a["annotations"], a["outline_entries"], a["producer"]
    ));
    let p = &r["params"];
    s.push_str(&format!("- Parameters / پارامترها: threshold {} · band {} · tolerance {} pt · page numbers {} · auto ≥ {} · ask ≥ {}\n", p["threshold"], p["band"], p["tolerance"], p["include_page_numbers"], p["auto_threshold"], p["ask_threshold"]));
    s.push_str(&format!("- Engine / موتور: AHP weights {} (CR {})\n\n", r["engine"]["ahp_weights"], r["engine"]["ahp_consistency_ratio"]));
    s.push_str("## Candidates / موارد شناسایی‌شده\n\n| ✓ | ID | Band | Type | Confidence | P | TOPSIS | Pages | Text | Top reasons |\n|---|---|---|---|---|---|---|---|---|---|\n");
    for c in cands {
        let reasons: Vec<String> = c.contributions.iter().take(3).map(|(f, v)| format!("{f} {v:+.2}")).collect();
        s.push_str(&format!(
            "| {} | {} | {} | {} | {:.2} | {:.2} | {:.2} | {} ({}) | {} | {}{} |\n",
            if sel.contains(&c.id) { "✅" } else { "" },
            c.id,
            c.band.label(),
            c.group,
            c.confidence,
            c.p_model,
            c.topsis,
            page_list(&c.pages),
            c.pages.len(),
            trunc(&c.text, 40).replace('|', "/"),
            reasons.join(", "),
            c.vetoed.map(|v| format!(" · veto: {v}")).unwrap_or_default()
        ));
    }
    if r["result"]["dry_run"] == json!(true) {
        s.push_str("\n_Dry run: nothing written. / پیش‌نمایش: فایلی نوشته نشد._\n");
    }
    s.push_str(result);
    s
}
