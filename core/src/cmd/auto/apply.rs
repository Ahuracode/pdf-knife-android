//! Removal strategies, beam search and verification for Smart Auto Remove.
//!
//! Every selected candidate is removed by searching over strategies. A search state is a
//! modified copy of the document; each expansion applies one strategy to one candidate and
//! is scored by the verification objective
//!
//! ```text
//! J = evidence_removed − 10·body_damage − 0.02·strategy_cost
//! ```
//!
//! where *evidence_removed* is the share of the candidate's occurrences no longer found by
//! re-analysis and *body_damage* the number of body blocks / body text runs (everything that
//! is not a selected candidate) that changed or disappeared. Expansions with damage are
//! rolled back (discarded). The best `beam_width` states survive after each candidate.
//! Several passes are run: after each pass the output is re-analyzed and candidates whose
//! evidence remains are retried with the strategies not tried yet.

use super::engine::{Candidate, DocAnalysis, Params, analyze_pages};
use super::interp::{Block, Kind, page_content_ops};
use lopdf::content::{Content, Operation};
use lopdf::{Document, Object, ObjectId};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Strategy {
    /// delete the block's operators (balanced q…Q, BDC…EMC, Do, path) — like delete-ops
    DropBlock,
    /// delete only painting operators inside the block, keep state operators
    StripPaint,
    /// empty the Form XObject stream when only this candidate uses it — like del-res
    EmptyXObject,
    /// remove the annotation — like remove-watermark --annot
    RemoveAnnot,
    /// core remove-watermark --stream-search with patterns built from the candidate
    CoreStreamSearch,
    /// core remove-watermark with all 8 detectors, opacity threshold sweep 0.8 / 0.5 / 0.3
    CoreDetectors,
}

impl Strategy {
    pub fn label(&self) -> &'static str {
        match self {
            Strategy::DropBlock => "drop-block",
            Strategy::StripPaint => "strip-paint",
            Strategy::EmptyXObject => "empty-xobject",
            Strategy::RemoveAnnot => "remove-annotation",
            Strategy::CoreStreamSearch => "core-stream-search",
            Strategy::CoreDetectors => "core-detectors",
        }
    }
    fn cost(&self) -> f64 {
        match self {
            Strategy::DropBlock => 0.0,
            Strategy::RemoveAnnot => 0.0,
            Strategy::StripPaint => 1.0,
            Strategy::EmptyXObject => 2.0,
            Strategy::CoreStreamSearch => 3.0,
            Strategy::CoreDetectors => 4.0,
        }
    }
    pub fn all_for(c: &Candidate) -> Vec<Strategy> {
        if c.kind == Kind::Annot {
            return vec![Strategy::RemoveAnnot];
        }
        let mut v = vec![Strategy::DropBlock, Strategy::StripPaint];
        if c.members.iter().any(|m| m.xobjs.iter().any(|x| x.1.is_some())) {
            v.push(Strategy::EmptyXObject);
        }
        v.push(Strategy::CoreStreamSearch);
        if c.features[5] > 0.0 || c.features[6] > 0.3 || c.features[7] > 0.0 || c.features[8] > 0.0 || c.features[19] > 0.0 {
            v.push(Strategy::CoreDetectors);
        }
        v
    }
}

/// Body signature: per page, multiset of exact hashes of blocks that belong to no selected
/// candidate, and multiset of their text runs.
#[derive(Clone, Default, Debug)]
pub struct BodySig {
    pub blocks: BTreeMap<u32, HashMap<u64, usize>>,
    pub texts: BTreeMap<u32, HashMap<(String, Vec<u8>), usize>>,
    pub unicode: BTreeMap<u32, Vec<String>>,
}

pub fn locate<'a>(an: &'a DocAnalysis, c: &Candidate, tol: f64) -> Vec<&'a Block> {
    an.pages.iter().flat_map(|p| p.blocks.iter()).filter(|b| c.pages.contains(&b.page) && c.matches(b, tol)).collect()
}

pub fn body_sig(an: &DocAnalysis, sel: &[&Candidate], tol: f64) -> BodySig {
    let mut s = BodySig::default();
    for p in &an.pages {
        for b in &p.blocks {
            if sel.iter().any(|c| c.pages.contains(&b.page) && c.matches(b, tol)) {
                continue;
            }
            *s.blocks.entry(b.page).or_default().entry(b.exact).or_default() += 1;
            for r in &b.raw_texts {
                *s.texts.entry(b.page).or_default().entry(r.clone()).or_default() += 1;
            }
            s.unicode.entry(b.page).or_default().extend(b.texts.iter().cloned());
        }
    }
    s
}

/// Items of `orig` missing from `new` (multiset difference), on `pages`.
pub fn damage(orig: &BodySig, new: &BodySig, pages: Option<&BTreeSet<u32>>) -> (usize, usize) {
    let mut blocks = 0;
    let mut texts = 0;
    for (p, m) in &orig.blocks {
        if pages.map(|s| !s.contains(p)).unwrap_or(false) {
            continue;
        }
        let e = HashMap::new();
        let nm = new.blocks.get(p).unwrap_or(&e);
        for (k, n) in m {
            blocks += n.saturating_sub(*nm.get(k).unwrap_or(&0));
        }
    }
    for (p, m) in &orig.texts {
        if pages.map(|s| !s.contains(p)).unwrap_or(false) {
            continue;
        }
        let e = HashMap::new();
        let nm = new.texts.get(p).unwrap_or(&e);
        for (k, n) in m {
            texts += n.saturating_sub(*nm.get(k).unwrap_or(&0));
        }
    }
    (blocks, texts)
}

fn set_ops(doc: &mut Document, page_id: ObjectId, ops: Vec<Operation>) -> anyhow::Result<()> {
    let data = Content { operations: ops }.encode()?;
    doc.change_page_content(page_id, data)?;
    Ok(())
}

const PAINT_TEXT: &[&str] = &["Tj", "TJ"];
const PAINT_PATH: &[&str] = &["S", "s", "f", "F", "f*", "B", "B*", "b", "b*"];

fn is_balanced_drop(ops: &[Operation], s: usize, e: usize) -> bool {
    let first = ops[s].operator.as_str();
    let last = ops[e].operator.as_str();
    match (first, last) {
        ("q", "Q") | ("BDC", "EMC") | ("BMC", "EMC") => true,
        ("Do", "Do") | ("BI", "BI") | ("sh", "sh") => s == e,
        ("BT", "ET") => {
            // dropping a text object is safe when it sets no graphics state that outlives ET
            !ops[s..=e].iter().any(|o| matches!(o.operator.as_str(), "cs" | "CS" | "sc" | "scn" | "SC" | "SCN" | "g" | "G" | "rg" | "RG" | "k" | "K" | "gs" | "w" | "d" | "ri" | "i" | "j" | "J" | "M"))
        }
        _ => {
            // a path: construction ops + one painting op
            ops[s..=e].iter().all(|o| matches!(o.operator.as_str(), "m" | "l" | "c" | "v" | "y" | "h" | "re") || PAINT_PATH.contains(&o.operator.as_str()))
        }
    }
}

/// Apply a strategy to one candidate on `doc`. Returns false when not applicable.
pub fn apply_strategy(doc: &mut Document, c: &Candidate, st: Strategy, prm: &Params, tmp_base: &Path, all_sel: &[&Candidate]) -> anyhow::Result<bool> {
    let pages: BTreeSet<u32> = c.pages.iter().cloned().collect();
    match st {
        Strategy::DropBlock | Strategy::StripPaint => {
            let an = analyze_pages(doc, Some(&pages));
            let mut changed = false;
            for p in &pages {
                let pb = &an.pages[(*p - 1) as usize];
                let mut ranges: Vec<(usize, usize)> = pb.blocks.iter().filter(|b| b.kind != Kind::Annot && c.matches(b, prm.tol)).map(|b| (b.start, b.end)).collect();
                if ranges.is_empty() {
                    continue;
                }
                ranges.sort();
                let mut ops = pb.ops.clone();
                if st == Strategy::DropBlock {
                    if !ranges.iter().all(|(s, e)| is_balanced_drop(&ops, *s, *e)) {
                        return Ok(false);
                    }
                    for (s, e) in ranges.iter().rev() {
                        ops.drain(*s..=*e);
                    }
                } else {
                    let mut del = BTreeSet::new();
                    for (s, e) in &ranges {
                        for k in *s..=*e {
                            let o = ops[k].operator.as_str();
                            if PAINT_TEXT.contains(&o) || matches!(o, "Do" | "sh" | "BI") {
                                del.insert(k);
                            } else if o == "'" || o == "\"" {
                                ops[k] = Operation::new("T*", vec![]);
                            } else if PAINT_PATH.contains(&o) {
                                ops[k] = Operation::new("n", vec![]);
                            }
                        }
                    }
                    for k in del.iter().rev() {
                        ops.remove(*k);
                    }
                }
                set_ops(doc, an.page_ids[(*p - 1) as usize], ops)?;
                changed = true;
            }
            Ok(changed)
        }
        Strategy::EmptyXObject => {
            let ids: BTreeSet<ObjectId> = c.members.iter().flat_map(|m| m.xobjs.iter().filter_map(|x| x.1)).collect();
            if ids.is_empty() {
                return Ok(false);
            }
            // every other block (on every page) that references one of these ids blocks this strategy
            let an = analyze_pages(doc, None);
            for p in &an.pages {
                for b in &p.blocks {
                    if all_sel.iter().any(|s| s.pages.contains(&b.page) && s.matches(b, prm.tol)) {
                        continue;
                    }
                    if b.xobjs.iter().any(|x| x.1.map(|i| ids.contains(&i)).unwrap_or(false)) {
                        return Ok(false);
                    }
                }
            }
            for id in ids {
                if let Ok(Object::Stream(s)) = doc.get_object_mut(id) {
                    s.dict.remove(b"Filter");
                    s.dict.remove(b"DecodeParms");
                    if s.dict.get(b"Subtype").ok().and_then(|x| x.as_name().ok()) == Some(b"Form") {
                        s.set_plain_content(vec![]);
                    } else {
                        return Ok(false);
                    }
                }
            }
            Ok(true)
        }
        Strategy::RemoveAnnot => {
            let ids: BTreeSet<ObjectId> = c.members.iter().filter_map(|m| m.annot_id).collect();
            if ids.is_empty() {
                return Ok(false);
            }
            let page_ids: Vec<ObjectId> = doc.get_pages().values().cloned().collect();
            let mut changed = false;
            for pid in page_ids {
                let annots = doc.get_object(pid).ok().and_then(|o| o.as_dict().ok()).and_then(|d| d.get(b"Annots").ok()).cloned();
                let Some(a) = annots else { continue };
                let (arr, aid) = match a {
                    Object::Array(v) => (v, None),
                    Object::Reference(r) => match doc.get_object(r) {
                        Ok(Object::Array(v)) => (v.clone(), Some(r)),
                        _ => continue,
                    },
                    _ => continue,
                };
                let n0 = arr.len();
                let kept: Vec<Object> = arr.into_iter().filter(|o| o.as_reference().map(|r| !ids.contains(&r)).unwrap_or(true)).collect();
                if kept.len() != n0 {
                    changed = true;
                    match aid {
                        Some(r) => {
                            doc.objects.insert(r, Object::Array(kept));
                        }
                        None => {
                            if let Ok(Object::Dictionary(d)) = doc.get_object_mut(pid) {
                                d.set("Annots", Object::Array(kept));
                            }
                        }
                    }
                }
            }
            Ok(changed)
        }
        Strategy::CoreStreamSearch | Strategy::CoreDetectors => {
            let tin = tmp_base.with_extension("auto-in.pdf");
            let tout = tmp_base.with_extension("auto-out.pdf");
            let mut copy = doc.clone();
            copy.save(&tin)?;
            let pages_s = pages.iter().map(|p| p.to_string()).collect::<Vec<_>>().join(",");
            let mut best: Option<Document> = None;
            if st == Strategy::CoreStreamSearch {
                let mut pats: BTreeSet<String> = BTreeSet::new();
                for m in &c.members {
                    for (n, _) in &m.xobjs {
                        if m.kind == Kind::Form || m.kind == Kind::Image || m.start == m.end {
                            pats.insert(format!("/{n} Do"));
                        }
                    }
                    if m.xobjs.is_empty() {
                        for (_, b) in &m.raw_texts {
                            if b.len() >= 3 {
                                pats.insert(b.iter().map(|x| format!("{x:02X}")).collect::<String>());
                            }
                        }
                    }
                }
                if pats.is_empty() {
                    return Ok(false);
                }
                let pat = pats.into_iter().collect::<Vec<_>>().join("|");
                println!("{}", tr!("  · core remove-watermark --stream-search \"{pat}\" --pages {pages_s}"));
                crate::cmd::watermark::remove_watermark(
                    tin.clone(), tout.clone(), Some(pages_s.clone()), false, 1, false, false, false, false, false, false, false, false, 0.8, prm.keywords.clone(), false, Some(pat), false, None, None, &None,
                )?;
                best = Document::load(&tout).ok();
            } else {
                for t in [0.8f32, 0.5, 0.3] {
                    println!("{}", tr!("  · core remove-watermark (8 detectors) --opacity-threshold {t} --pages {pages_s}"));
                    if crate::cmd::watermark::remove_watermark(
                        tin.clone(), tout.clone(), Some(pages_s.clone()), false, 1, false, false, false, false, false, false, false, false, t, prm.keywords.clone(), false, None, false, None, None, &None,
                    )
                    .is_ok()
                        && let Ok(d) = Document::load(&tout)
                    {
                        // take the most conservative threshold that removes the evidence
                        let an = analyze_pages(&d, Some(&pages));
                        let left = super::apply::locate(&an, c, prm.tol).len();
                        best = Some(d);
                        if left == 0 {
                            break;
                        }
                    }
                }
            }
            let _ = std::fs::remove_file(&tin);
            let _ = std::fs::remove_file(&tout);
            match best {
                Some(d) => {
                    *doc = d;
                    Ok(true)
                }
                None => Ok(false),
            }
        }
    }
}

#[derive(Clone, Debug)]
pub struct Attempt {
    pub pass: u32,
    pub candidate: String,
    pub strategy: Strategy,
    pub applied: bool,
    pub removed: usize,
    pub remaining: usize,
    pub damage_blocks: usize,
    pub damage_texts: usize,
    pub objective: f64,
    pub accepted: bool,
}

#[derive(Clone)]
struct State {
    doc: Document,
    score: f64,
    used: Vec<(String, Strategy)>,
}

pub struct SearchResult {
    pub doc: Document,
    pub attempts: Vec<Attempt>,
    pub passes: u32,
    pub chosen: Vec<(String, Strategy, u32)>,
    pub remaining: BTreeMap<String, usize>,
    pub rolled_back_passes: Vec<u32>,
}

/// Iterative multi-pass beam search.
pub fn search(orig: &Document, sel: &[Candidate], prm: &Params, max_passes: u32, beam_width: usize, tmp_base: &Path) -> anyhow::Result<SearchResult> {
    let sel_refs: Vec<&Candidate> = sel.iter().collect();
    let an0 = analyze_pages(orig, None);
    let body0 = body_sig(&an0, &sel_refs, prm.tol);
    let mut current = orig.clone();
    let mut tried: BTreeMap<String, BTreeSet<Strategy>> = BTreeMap::new();
    let mut attempts = vec![];
    let mut chosen = vec![];
    let mut rolled = vec![];
    let mut passes = 0;
    let mut remaining: BTreeMap<String, usize> = sel.iter().map(|c| (c.id.clone(), locate(&an0, c, prm.tol).len())).collect();

    for pass in 1..=max_passes.max(1) {
        let todo: Vec<&Candidate> = sel.iter().filter(|c| remaining.get(&c.id).copied().unwrap_or(0) > 0).collect();
        if todo.is_empty() {
            break;
        }
        passes = pass;
        println!("{}", tr!("Pass {pass}: {} candidate(s) to remove", todo.len()));
        let mut beam = vec![State { doc: current.clone(), score: 0.0, used: vec![] }];
        let mut progress = false;
        for c in &todo {
            let pages: BTreeSet<u32> = c.pages.iter().cloned().collect();
            let mut next: Vec<State> = vec![];
            for st in &beam {
                let before = locate(&analyze_pages(&st.doc, Some(&pages)), c, prm.tol).len();
                let mut any = false;
                for strat in Strategy::all_for(c) {
                    if tried.get(&c.id).map(|t| t.contains(&strat)).unwrap_or(false) {
                        continue;
                    }
                    let mut d = st.doc.clone();
                    let applied = match apply_strategy(&mut d, c, strat, prm, tmp_base, &sel_refs) {
                        Ok(a) => a,
                        Err(e) => {
                            println!("  ! {} {}: {e}", c.id, strat.label());
                            false
                        }
                    };
                    let mut att = Attempt { pass, candidate: c.id.clone(), strategy: strat, applied, removed: 0, remaining: before, damage_blocks: 0, damage_texts: 0, objective: f64::NEG_INFINITY, accepted: false };
                    if applied {
                        let an = analyze_pages(&d, None);
                        let after = locate(&an, c, prm.tol).len();
                        let body = body_sig(&an, &sel_refs, prm.tol);
                        let (db, dt) = damage(&body0, &body, None);
                        let removed = before.saturating_sub(after);
                        let obj = removed as f64 / before.max(1) as f64 - 10.0 * (db + dt) as f64 - 0.02 * strat.cost();
                        att.removed = removed;
                        att.remaining = after;
                        att.damage_blocks = db;
                        att.damage_texts = dt;
                        att.objective = obj;
                        if db + dt == 0 && removed > 0 {
                            att.accepted = true;
                            any = true;
                            let mut used = st.used.clone();
                            used.push((c.id.clone(), strat));
                            next.push(State { doc: d, score: st.score + obj, used });
                        }
                    }
                    println!("{}", tr!(
                        "  {} {:<18} applied={} removed={} remaining={} damage={}+{} → {}",
                        c.id,
                        strat.label(),
                        att.applied,
                        att.removed,
                        att.remaining,
                        att.damage_blocks,
                        att.damage_texts,
                        if att.accepted { tr!("kept in beam") } else { tr!("rolled back") }
                    ));
                    let full = att.accepted && att.remaining == 0;
                    attempts.push(att);
                    if full {
                        break; // greedy: a lossless complete removal needs no costlier strategy
                    }
                }
                if !any {
                    next.push(st.clone());
                }
            }
            next.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap());
            next.truncate(beam_width.max(1));
            beam = next;
        }
        let best = beam.into_iter().next().unwrap();
        for (cid, s) in &best.used {
            tried.entry(cid.clone()).or_default().insert(*s);
        }
        // strategies that failed everywhere are not retried either
        for a in attempts.iter().filter(|a| a.pass == pass && !a.accepted) {
            tried.entry(a.candidate.clone()).or_default().insert(a.strategy);
        }
        // verify the pass as a whole; roll back if the body changed
        let an = analyze_pages(&best.doc, None);
        let body = body_sig(&an, &sel_refs, prm.tol);
        let (db, dt) = damage(&body0, &body, None);
        if db + dt > 0 || best.doc.get_pages().len() != orig.get_pages().len() {
            println!("{}", tr!("Pass {pass}: body changed ({db} blocks, {dt} text runs) → pass rolled back"));
            rolled.push(pass);
            continue;
        }
        if !best.used.is_empty() {
            progress = true;
        }
        for (cid, s) in &best.used {
            chosen.push((cid.clone(), *s, pass));
        }
        current = best.doc;
        remaining = sel.iter().map(|c| (c.id.clone(), locate(&an, c, prm.tol).len())).collect();
        let left: usize = remaining.values().sum();
        println!("{}", tr!("Pass {pass}: re-analysis → {left} occurrence(s) left"));
        if left == 0 || !progress {
            if !progress {
                // nothing new could be applied; further passes would repeat the same search
                let untried = todo.iter().any(|c| Strategy::all_for(c).iter().any(|s| !tried.get(&c.id).map(|t| t.contains(s)).unwrap_or(false)));
                if !untried {
                    break;
                }
            } else {
                break;
            }
        }
    }
    Ok(SearchResult { doc: current, attempts, passes, chosen, remaining, rolled_back_passes: rolled })
}

/// Unicode text of all pages (for the final verification).
pub fn page_texts(an: &DocAnalysis) -> BTreeMap<u32, Vec<String>> {
    let mut m: BTreeMap<u32, Vec<String>> = BTreeMap::new();
    for p in &an.pages {
        for b in &p.blocks {
            m.entry(b.page).or_default().extend(b.texts.iter().filter(|t| !t.trim().is_empty()).cloned());
        }
    }
    m
}

pub fn tmp_base_for(output: &Path) -> PathBuf {
    let mut p = output.to_path_buf();
    let stem = p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "out".into());
    p.set_file_name(format!(".{stem}.{}", std::process::id()));
    p
}

#[allow(dead_code)]
pub fn ops_of(doc: &Document, page_id: ObjectId) -> Vec<Operation> {
    page_content_ops(doc, page_id)
}
