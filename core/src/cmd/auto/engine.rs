//! Decision engine of Smart Auto Remove (`auto-clean`).
//!
//! 1. **Clustering** – blocks of all pages are grouped by structure hash, then each group is
//!    split by DBSCAN over position/size (ε = tolerance, minPts = 2) so near-identical repeats
//!    with small coordinate drift form one cluster. Text blocks in the header/footer band that
//!    change from page to page are clustered by *slot* (same font, same baseline band) to catch
//!    page numbers and per-page running titles.
//! 2. **Features** – a 20-dimensional feature vector per cluster (see [`FEATURES`]).
//! 3. **Probabilistic model** – logistic (naive-Bayes-style log-likelihood-ratio) scoring:
//!    P = σ(b + Σ wᵢ·fᵢ); the contribution wᵢ·fᵢ of every feature is kept as the explanation.
//! 4. **MCDA** – TOPSIS over 6 criteria whose weights come from an AHP pairwise-comparison
//!    matrix (principal eigenvector, consistency ratio checked).
//! 5. **Decision** – confidence = 0.75·P + 0.25·C_topsis with a body-safety veto, mapped to
//!    three bands: auto-remove / ask / keep.

use super::interp::{Block, Ctx, Kind, PageBlocks, Rect, WM_WORDS, h64, page_blocks};
use lopdf::{Document, ObjectId};
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::OnceLock;

#[derive(Clone, Debug)]
pub struct Params {
    /// share of pages a block must repeat on to count as "repeated" (default 0.6, min 2 pages)
    pub threshold: f64,
    /// header/footer band as a fraction of page height (default 0.12)
    pub band: f64,
    /// position tolerance in points for clustering repeats (DBSCAN ε)
    pub tol: f64,
    pub include_page_numbers: bool,
    pub keywords: Vec<String>,
    pub auto_t: f64,
    pub ask_t: f64,
}

impl Default for Params {
    fn default() -> Self {
        Params { threshold: 0.6, band: 0.12, tol: 12.0, include_page_numbers: false, keywords: vec![], auto_t: 0.70, ask_t: 0.45 }
    }
}

pub struct DocAnalysis {
    pub pages: Vec<PageBlocks>,
    pub page_ids: Vec<ObjectId>,
}

impl DocAnalysis {
    pub fn n(&self) -> usize {
        self.pages.len()
    }
}

pub fn analyze_doc(doc: &Document) -> DocAnalysis {
    analyze_pages(doc, None)
}

/// Analyze all pages, or only `only` (others left empty).
pub fn analyze_pages(doc: &Document, only: Option<&BTreeSet<u32>>) -> DocAnalysis {
    let mut ctx = Ctx::new(doc);
    let mut pages = vec![];
    let mut ids = vec![];
    for (p, id) in doc.get_pages() {
        ids.push(id);
        if only.map(|o| o.contains(&p)).unwrap_or(true) {
            pages.push(page_blocks(&mut ctx, p, id));
        } else {
            pages.push(PageBlocks { blocks: vec![], ops: vec![], infos: vec![], mediabox: super::interp::page_box(doc, id) });
        }
    }
    DocAnalysis { pages, page_ids: ids }
}

// ------------------------------------------------------------------ features --

pub const FEATURES: [&str; 20] = [
    "coverage",
    "repeated",
    "position_consistency",
    "header_footer_band",
    "area_share",
    "transparency",
    "rotation",
    "artifact_tag",
    "ocg_watermark_layer",
    "identical_stream",
    "text_pattern",
    "color_contrast",
    "font_differs",
    "draw_order_extreme",
    "inside_body_clip",
    "varies_per_page",
    "annotation_stamp",
    "page_number",
    "large_opaque_area",
    "soft_mask",
];

/// Log-likelihood-ratio weights of the logistic model (same order as FEATURES) and the bias.
/// Positive = evidence for "removable page decoration / watermark", negative = evidence for body.
pub const BIAS: f64 = -4.0;
pub const WEIGHTS: [f64; 20] = [1.2, 1.0, 0.8, 2.0, 0.0, 3.0, 2.5, 5.0, 4.5, 0.8, 2.2, 0.8, 0.8, 0.6, -3.5, -4.0, 4.5, 3.0, -2.5, 0.5];
/// Weight used for `page_number` when the user did not ask to remove page numbers.
pub const PAGE_NUMBER_OFF_WEIGHT: f64 = -6.0;

pub const CRITERIA: [&str; 6] = ["repetition", "location", "content_pattern", "style_anomaly", "distinctness", "body_safety"];
/// AHP pairwise comparison matrix (Saaty 1–9 scale) for the TOPSIS criteria.
pub const AHP: [[f64; 6]; 6] = [
    [1.0, 2.0, 2.0, 1.0, 4.0, 0.5],
    [0.5, 1.0, 1.0, 0.5, 3.0, 1.0 / 3.0],
    [0.5, 1.0, 1.0, 0.5, 3.0, 1.0 / 3.0],
    [1.0, 2.0, 2.0, 1.0, 4.0, 0.5],
    [0.25, 1.0 / 3.0, 1.0 / 3.0, 0.25, 1.0, 0.2],
    [2.0, 3.0, 3.0, 2.0, 5.0, 1.0],
];

/// Principal eigenvector (weights) and consistency ratio of an AHP matrix.
pub fn ahp_weights(m: &[[f64; 6]; 6]) -> ([f64; 6], f64) {
    let mut w = [1.0 / 6.0; 6];
    let mut lambda = 6.0;
    for _ in 0..100 {
        let mut nw = [0.0; 6];
        for i in 0..6 {
            for j in 0..6 {
                nw[i] += m[i][j] * w[j];
            }
        }
        let s: f64 = nw.iter().sum();
        lambda = (0..6).map(|i| nw[i] / w[i]).sum::<f64>() / 6.0;
        for i in 0..6 {
            nw[i] /= s;
        }
        w = nw;
    }
    let ci = (lambda - 6.0) / 5.0;
    let ri = 1.24; // Saaty random index, n = 6
    (w, ci / ri)
}

fn ahp() -> &'static ([f64; 6], f64) {
    static W: OnceLock<([f64; 6], f64)> = OnceLock::new();
    W.get_or_init(|| ahp_weights(&AHP))
}

/// TOPSIS closeness against the absolute ideal (all criteria 1) and anti-ideal (all 0).
pub fn topsis(crit: &[f64; 6]) -> f64 {
    let (w, _) = ahp();
    let mut dp = 0.0;
    let mut dn = 0.0;
    for i in 0..6 {
        let x = crit[i].clamp(0.0, 1.0) * w[i];
        dp += (w[i] - x).powi(2);
        dn += x.powi(2);
    }
    let (dp, dn) = (dp.sqrt(), dn.sqrt());
    if dp + dn == 0.0 { 0.0 } else { dn / (dp + dn) }
}

fn sigmoid(z: f64) -> f64 {
    1.0 / (1.0 + (-z).exp())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Band {
    Auto,
    Ask,
    Keep,
}

impl Band {
    pub fn label(&self) -> &'static str {
        match self {
            Band::Auto => "auto",
            Band::Ask => "ask",
            Band::Keep => "keep",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Member {
    pub page: u32,
    pub bbox: Option<Rect>,
    pub exact: u64,
    pub key: u64,
    pub kind: Kind,
    pub start: usize,
    pub end: usize,
    pub xobjs: Vec<(String, Option<ObjectId>)>,
    pub annot_id: Option<ObjectId>,
    pub raw_texts: Vec<(String, Vec<u8>)>,
    pub texts: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct Candidate {
    pub id: String,
    pub group: String,
    pub kind: Kind,
    pub members: Vec<Member>,
    pub pages: Vec<u32>,
    pub keys: BTreeSet<u64>,
    pub slot: bool,
    pub text: String,
    pub fonts: BTreeSet<String>,
    pub features: [f64; 20],
    pub criteria: [f64; 6],
    pub p_model: f64,
    pub topsis: f64,
    pub confidence: f64,
    pub band: Band,
    /// (feature, contribution w·f) sorted by |contribution| desc
    pub contributions: Vec<(&'static str, f64)>,
    pub vetoed: Option<&'static str>,
}

impl Candidate {
    /// does block `b` belong to this candidate (used after modifications, op indices shift)?
    pub fn matches(&self, b: &Block, tol: f64) -> bool {
        if self.slot {
            if !is_page_number(&b.text()) && self.group == "page_number" {
                return false;
            }
        }
        if !self.keys.contains(&b.key) {
            return false;
        }
        let Some(bb) = b.bbox else { return self.members.iter().any(|m| m.page == b.page || m.bbox.is_none()) };
        self.members.iter().any(|m| match m.bbox {
            Some(mb) => (mb.cx() - bb.cx()).abs() <= tol * 2.0 && (mb.cy() - bb.cy()).abs() <= tol * 2.0,
            None => false,
        })
    }
}

fn re_url() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| {
        Regex::new(r"(?i)(https?://|www\.|[a-z0-9-]+\.(com|ir|org|net|io|info|co|me|app|edu|gov|xyz|site|online|shop|store)\b|[\w.+-]+@[\w-]+\.\w+|(^|\s)@[A-Za-z0-9_]{3,}|t\.me/|\+?\d[\d\s()-]{8,}\d)").unwrap()
    })
}

pub fn is_page_number(s: &str) -> bool {
    static R: OnceLock<Regex> = OnceLock::new();
    let r = R.get_or_init(|| Regex::new(r"(?i)^\W*(page|p\.|صفحه|第)?\s*[0-9۰-۹٠-٩]{1,4}\s*((/|of|از|页)\s*[0-9۰-۹٠-٩]{1,4})?\W*$").unwrap());
    let t = s.trim();
    !t.is_empty() && r.is_match(t)
}

fn text_pattern(text: &str, names: &[String], keywords: &[String]) -> bool {
    if re_url().is_match(text) {
        return true;
    }
    let l = text.to_lowercase();
    let kw: Vec<String> = if keywords.is_empty() { WM_WORDS.iter().map(|s| s.to_string()).collect() } else { keywords.iter().map(|k| k.to_lowercase()).collect() };
    if kw.iter().any(|k| !k.is_empty() && l.contains(k.as_str())) {
        return true;
    }
    names.iter().any(|n| {
        let nl = n.to_lowercase();
        kw.iter().any(|k| !k.is_empty() && nl.contains(k.as_str()))
    })
}

fn saturation(c: &[f64; 3]) -> f64 {
    let mx = c.iter().cloned().fold(0.0, f64::max);
    let mn = c.iter().cloned().fold(1.0, f64::min);
    (mx - mn).clamp(0.0, 1.0)
}

fn band_frac(b: &Rect, mb: &Rect, band: f64) -> f64 {
    let bh = band * mb.h();
    let bot = (mb.y0, mb.y0 + bh);
    let top = (mb.y1 - bh, mb.y1);
    let h = b.h();
    if h <= 0.01 {
        let y = b.cy();
        return if (y >= bot.0 && y <= bot.1) || (y >= top.0 && y <= top.1) { 1.0 } else { 0.0 };
    }
    let ov = |r: (f64, f64)| (b.y1.min(r.1) - b.y0.max(r.0)).max(0.0);
    ((ov(bot) + ov(top)) / h).clamp(0.0, 1.0)
}

/// DBSCAN (minPts = 2) over 4-D points with Chebyshev distance scaled by ε. Returns cluster ids.
pub fn dbscan(pts: &[[f64; 4]], eps: f64) -> Vec<usize> {
    let n = pts.len();
    let dist = |a: &[f64; 4], b: &[f64; 4]| (0..4).map(|k| (a[k] - b[k]).abs()).fold(0.0, f64::max);
    let mut label: Vec<Option<usize>> = vec![None; n];
    let mut next = 0;
    let neighbors = |i: usize| (0..n).filter(|j| *j != i && dist(&pts[i], &pts[*j]) <= eps).collect::<Vec<_>>();
    for i in 0..n {
        if label[i].is_some() {
            continue;
        }
        let nb = neighbors(i);
        if nb.is_empty() {
            // noise → its own singleton cluster
            label[i] = Some(next);
            next += 1;
            continue;
        }
        let c = next;
        next += 1;
        label[i] = Some(c);
        let mut queue = nb;
        while let Some(j) = queue.pop() {
            if label[j].is_some() {
                continue;
            }
            label[j] = Some(c);
            let nb2 = neighbors(j);
            // minPts = 2: every point with ≥1 neighbour is a core point
            if !nb2.is_empty() {
                queue.extend(nb2.into_iter().filter(|k| label[*k].is_none()));
            }
        }
    }
    label.into_iter().map(|l| l.unwrap()).collect()
}

fn pos(b: &Block, mb: &Rect) -> [f64; 4] {
    match b.bbox {
        Some(r) => [r.cx(), r.cy(), r.w(), r.h()],
        None => [mb.cx(), mb.cy(), mb.w(), mb.h()],
    }
}

fn member(b: &Block) -> Member {
    Member {
        page: b.page,
        bbox: b.bbox,
        exact: b.exact,
        key: b.key,
        kind: b.kind,
        start: b.start,
        end: b.end,
        xobjs: b.xobjs.clone(),
        annot_id: b.annot_id,
        raw_texts: b.raw_texts.clone(),
        texts: b.texts.clone(),
    }
}

/// Run clustering + features + scoring on an analysis.
pub fn find_candidates(an: &DocAnalysis, prm: &Params) -> Vec<Candidate> {
    let n_pages = an.n().max(1);
    // all blocks
    let all: Vec<(usize, usize)> = an.pages.iter().enumerate().flat_map(|(pi, p)| (0..p.blocks.len()).map(move |bi| (pi, bi))).collect();
    let blk = |x: &(usize, usize)| &an.pages[x.0].blocks[x.1];

    // document statistics: font usage by characters, body saturation
    let mut font_chars: HashMap<String, usize> = HashMap::new();
    let mut total_chars = 0usize;
    let mut sats = vec![];
    for x in &all {
        let b = blk(x);
        let c: usize = b.texts.iter().map(|t| t.chars().count()).sum();
        total_chars += c;
        for f in &b.fonts {
            *font_chars.entry(f.clone()).or_default() += c / b.fonts.len().max(1);
        }
        if let Some(col) = b.color {
            sats.push(saturation(&col));
        }
    }
    sats.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let body_sat = if sats.is_empty() { 0.0 } else { sats[sats.len() / 2] };

    // 1) structure-key groups → DBSCAN
    let mut groups: BTreeMap<u64, Vec<(usize, usize)>> = BTreeMap::new();
    for x in &all {
        groups.entry(blk(x).key).or_default().push(*x);
    }
    let mut clusters: Vec<(Vec<(usize, usize)>, bool)> = vec![];
    let mut in_multi: BTreeSet<(usize, usize)> = BTreeSet::new();
    for (_, g) in groups {
        let pts: Vec<[f64; 4]> = g.iter().map(|x| pos(blk(x), &an.pages[x.0].mediabox)).collect();
        let lab = dbscan(&pts, prm.tol);
        let mut by: BTreeMap<usize, Vec<(usize, usize)>> = BTreeMap::new();
        for (i, l) in lab.into_iter().enumerate() {
            by.entry(l).or_default().push(g[i]);
        }
        for (_, c) in by {
            let pages: BTreeSet<usize> = c.iter().map(|x| x.0).collect();
            if pages.len() >= 2 {
                in_multi.extend(c.iter().cloned());
            }
            clusters.push((c, false));
        }
    }

    // 2) slot clustering of per-page varying text in the header/footer band
    let mut slot_groups: BTreeMap<u64, Vec<(usize, usize)>> = BTreeMap::new();
    for x in &all {
        let b = blk(x);
        if b.kind != Kind::Text || in_multi.contains(x) {
            continue;
        }
        let Some(bb) = b.bbox else { continue };
        if band_frac(&bb, &an.pages[x.0].mediabox, prm.band) < 0.5 {
            continue;
        }
        let pn = is_page_number(&b.text());
        slot_groups.entry(h64(&(&b.fonts, (bb.h() / 2.0).round() as i64, pn))).or_default().push(*x);
    }
    for (_, g) in slot_groups {
        let pts: Vec<[f64; 4]> = g.iter().map(|x| {
            let p = pos(blk(x), &an.pages[x.0].mediabox);
            [0.0, p[1], 0.0, 0.0]
        }).collect();
        let lab = dbscan(&pts, prm.tol);
        let mut by: BTreeMap<usize, Vec<(usize, usize)>> = BTreeMap::new();
        for (i, l) in lab.into_iter().enumerate() {
            by.entry(l).or_default().push(g[i]);
        }
        for (_, c) in by {
            let pages: BTreeSet<usize> = c.iter().map(|x| x.0).collect();
            let distinct: BTreeSet<String> = c.iter().map(|x| blk(x).text()).collect();
            if pages.len() >= 2 && distinct.len() >= 2 {
                // remove these blocks' singleton clusters, add the slot cluster
                let set: BTreeSet<(usize, usize)> = c.iter().cloned().collect();
                clusters.retain(|(cc, slot)| *slot || !(cc.len() == 1 && set.contains(&cc[0])));
                clusters.push((c, true));
            }
        }
    }

    // 3) features + scoring
    let (ahp_w, _) = ahp();
    let _ = ahp_w;
    let mut cands: Vec<Candidate> = vec![];
    for (c, slot) in clusters {
        let bs: Vec<&Block> = c.iter().map(blk).collect();
        let pages: BTreeSet<u32> = bs.iter().map(|b| b.page).collect();
        let np = pages.len();
        let first = bs[0];
        let mut f = [0.0f64; 20];
        let coverage = np as f64 / n_pages as f64;
        let repeated = if np >= 2 && coverage + 1e-9 >= prm.threshold { 1.0 } else { 0.0 };
        f[0] = coverage;
        f[1] = repeated;
        // position consistency
        let cx: Vec<f64> = bs.iter().filter_map(|b| b.bbox.map(|r| r.cx())).collect();
        let cy: Vec<f64> = bs.iter().filter_map(|b| b.bbox.map(|r| r.cy())).collect();
        let sd = |v: &[f64]| {
            if v.len() < 2 {
                return 0.0;
            }
            let m = v.iter().sum::<f64>() / v.len() as f64;
            (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / v.len() as f64).sqrt()
        };
        let spread = (sd(&cx).powi(2) + sd(&cy).powi(2)).sqrt();
        f[2] = repeated * (-spread / prm.tol).exp();
        // band + area
        let mut bandv = 0.0;
        let mut area = 0.0;
        for b in &bs {
            let mb = &an.pages[(b.page - 1) as usize].mediabox;
            match b.bbox {
                Some(r) => {
                    bandv += band_frac(&r, mb, prm.band);
                    area += (r.area() / mb.area().max(1.0)).min(1.0);
                }
                None => area += 1.0,
            }
        }
        f[3] = bandv / bs.len() as f64;
        f[4] = area / bs.len() as f64;
        let min_alpha = bs.iter().map(|b| b.min_alpha).fold(1.0, f64::min);
        f[5] = (1.0 - min_alpha).clamp(0.0, 1.0);
        let ang = bs.iter().map(|b| b.angle).fold(0.0, |a: f64, x| if x.abs() > a.abs() { x } else { a });
        f[6] = (2.0 * ang.to_radians()).sin().abs();
        f[7] = if bs.iter().any(|b| b.watermark_mark && b.kind != Kind::Annot) {
            1.0
        } else if bs.iter().any(|b| b.pagination_mark) {
            0.6
        } else {
            0.0
        };
        f[8] = if bs.iter().any(|b| b.ocg_name.as_ref().map(|n| text_pattern("", &[n.clone()], &[])).unwrap_or(false)) { 1.0 } else { 0.0 };
        let mut ex: HashMap<u64, usize> = HashMap::new();
        for b in &bs {
            *ex.entry(b.exact).or_default() += 1;
        }
        f[9] = repeated * (*ex.values().max().unwrap_or(&0) as f64 / bs.len() as f64);
        let text = {
            let mut seen = BTreeSet::new();
            let mut v = vec![];
            for b in &bs {
                let t = b.text();
                if !t.is_empty() && seen.insert(t.clone()) {
                    v.push(t);
                }
                if v.len() >= 4 {
                    break;
                }
            }
            v.join(" | ")
        };
        let names: Vec<String> = bs.iter().flat_map(|b| b.xobjs.iter().map(|x| x.0.clone())).collect();
        f[10] = if text_pattern(&text, &names, &prm.keywords) { 1.0 } else { 0.0 };
        f[11] = first.color.map(|c| (saturation(&c) - body_sat).abs()).unwrap_or(0.0).clamp(0.0, 1.0);
        let fonts: BTreeSet<String> = bs.iter().flat_map(|b| b.fonts.iter().cloned()).collect();
        if !fonts.is_empty() && total_chars > 0 {
            let own: usize = bs.iter().map(|b| b.texts.iter().map(|t| t.chars().count()).sum::<usize>()).sum();
            let foreign = fonts
                .iter()
                .filter(|ft| {
                    let used = *font_chars.get(*ft).unwrap_or(&0);
                    let other = used.saturating_sub(own);
                    (other as f64) / (total_chars as f64) < 0.03
                })
                .count();
            f[12] = foreign as f64 / fonts.len() as f64;
        }
        f[13] = bs.iter().map(|b| (1.0 - 4.0 * b.order.min(1.0 - b.order)).max(0.0)).sum::<f64>() / bs.len() as f64;
        f[14] = bs.iter().filter(|b| b.in_clip).count() as f64 / bs.len() as f64;
        if slot {
            let distinct: BTreeSet<String> = bs.iter().map(|b| b.text()).collect();
            f[15] = if bs.len() > 1 { (distinct.len() as f64 - 1.0) / (bs.len() as f64 - 1.0) } else { 0.0 };
        }
        let annot = bs.iter().any(|b| {
            b.kind == Kind::Annot
                && (matches!(b.annot_subtype.as_deref(), Some("Watermark" | "Stamp")) || b.watermark_mark || (b.annot_subtype.as_deref() == Some("FreeText") && text_pattern(&b.text(), &[], &prm.keywords)))
        });
        f[16] = if annot { 1.0 } else { 0.0 };
        let page_number = slot && bs.iter().all(|b| is_page_number(&b.text()));
        f[17] = if page_number { 1.0 } else { 0.0 };
        if page_number {
            f[15] = 0.0; // page numbers vary by definition; judged by the page_number feature instead
        }
        f[18] = if f[4] > 0.4 && f[5] < 0.1 && f[6] < 0.3 && f[7] == 0.0 { 1.0 } else { 0.0 };
        f[19] = if bs.iter().any(|b| b.smask) { 1.0 } else { 0.0 };

        // which clusters are worth listing at all
        let strong_single = f[7] > 0.0 || f[8] > 0.0 || f[16] > 0.0 || (f[5] >= 0.2 && (f[6] >= 0.3 || f[10] > 0.0 || f[4] > 0.05)) || (f[10] > 0.0 && f[3] > 0.5);
        if np < 2 && !strong_single {
            continue;
        }
        if bs.iter().all(|b| b.kind == Kind::Annot) && f[16] == 0.0 && f[10] == 0.0 {
            continue; // ordinary annotations (notes, highlights) are user content
        }

        // logistic model
        let mut z = BIAS;
        let mut contrib: Vec<(&'static str, f64)> = vec![];
        for i in 0..20 {
            let w = if i == 17 && !prm.include_page_numbers { PAGE_NUMBER_OFF_WEIGHT } else { WEIGHTS[i] };
            let c = w * f[i];
            z += c;
            if c != 0.0 {
                contrib.push((FEATURES[i], c));
            }
        }
        contrib.sort_by(|a, b| b.1.abs().partial_cmp(&a.1.abs()).unwrap());
        let p = sigmoid(z);
        // criteria for TOPSIS
        let style = f[5].max(f[6] * if f[5] > 0.05 || f[10] > 0.0 { 1.0 } else { 0.5 }).max(f[7]).max(f[8]).max(f[19] * 0.5);
        let safety = 1.0 - f[14].max(f[15]).max(f[18]).max(if f[17] > 0.0 && !prm.include_page_numbers { 1.0 } else { 0.0 });
        let crit = [f[0] * (0.5 + 0.5 * f[2].max(1.0 - repeated)) * (0.5 + 0.5 * f[9].max(1.0 - repeated)), f[3], f[10].max(f[16]).max(if prm.include_page_numbers { f[17] } else { 0.0 }), style, (f[11] + f[12] + f[13]) / 3.0, safety];
        let t = topsis(&crit);
        let mut conf = 0.75 * p + 0.25 * t;
        let explicit = f[7] >= 1.0 || f[8] > 0.0 || f[16] > 0.0;
        let mut veto = None;
        if safety < 0.35 && !explicit {
            veto = Some(if f[17] > 0.0 && !prm.include_page_numbers {
                "page_numbers_off"
            } else if f[15] >= f[14] && f[15] >= f[18] {
                "varies_per_page"
            } else if f[14] >= f[18] {
                "inside_body_clip"
            } else {
                "large_opaque_area"
            });
            conf = conf.min(prm.ask_t - 0.01);
        }
        let band = if conf >= prm.auto_t { Band::Auto } else if conf >= prm.ask_t { Band::Ask } else { Band::Keep };
        if band == Band::Keep && conf < 0.25 && !slot {
            continue; // ordinary repeated body graphics: not worth listing
        }
        let kind = if bs.iter().all(|b| b.kind == first.kind) { first.kind } else { Kind::Group };
        let group = if f[16] > 0.0 || kind == Kind::Annot {
            "annotation"
        } else if page_number {
            "page_number"
        } else if slot {
            "running_text"
        } else if f[7] > 0.0 || f[8] > 0.0 {
            "tagged_watermark"
        } else if np >= 2 {
            match kind {
                Kind::Form => "repeated_form",
                Kind::Image => "repeated_image",
                Kind::Text => "repeated_text",
                Kind::Path => "repeated_graphic",
                _ => "repeated_block",
            }
        } else if f[5] > 0.0 || f[6] > 0.3 {
            "transparent_or_rotated"
        } else {
            "single_mark"
        };
        let keys: BTreeSet<u64> = bs.iter().map(|b| b.key).collect();
        cands.push(Candidate {
            id: String::new(),
            group: group.into(),
            kind,
            members: bs.iter().map(|b| member(b)).collect(),
            pages: pages.into_iter().collect(),
            keys,
            slot,
            text,
            fonts,
            features: f,
            criteria: crit,
            p_model: p,
            topsis: t,
            confidence: conf,
            band,
            contributions: contrib,
            vetoed: veto,
        });
    }
    // deterministic order: by confidence band, then first page / position
    cands.sort_by(|a, b| {
        a.band
            .cmp(&b.band)
            .then(b.confidence.partial_cmp(&a.confidence).unwrap())
            .then(a.pages.first().cmp(&b.pages.first()))
            .then(a.members[0].start.cmp(&b.members[0].start))
    });
    for (i, c) in cands.iter_mut().enumerate() {
        c.id = format!("C{:02}", i + 1);
    }
    cands
}
