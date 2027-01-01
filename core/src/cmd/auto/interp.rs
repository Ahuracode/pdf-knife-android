//! Content-stream interpreter for the Smart Auto Remove engine (`auto-clean`).
//!
//! Walks a page (or Form XObject) content stream with a graphics-state stack and
//! records, for every operator, what it paints: its bounding box in page space, opacity,
//! fill colour, rotation, text (raw bytes + Unicode), fonts and referenced XObjects.
//! The page is then segmented into *blocks* — the units the engine reasons about and
//! removes: a top-level `q…Q` group, a `BT…ET` text object, a path painted at top level,
//! an XObject `Do`, an inline image, or a marked-content section tagged as artifact /
//! watermark. Non-artifact marked-content containers (e.g. InDesign `/PlacedPDF`) and
//! `q…Q` groups that set a clip and hold many painting operators are *containers*: the
//! engine descends into them and marks their children as inside a body clip region.

use crate::cmd::text::{decode_bytes_with_cmap, parse_to_unicode};
use crate::util::DecodedContent;
use lopdf::content::{Content, Operation};
use lopdf::{Dictionary, Document, Object, ObjectId};
use std::collections::{BTreeSet, HashMap};
use std::hash::{Hash, Hasher};
use std::rc::Rc;

pub type Mat = [f64; 6];
pub const IDENT: Mat = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

/// `a` applied first, then `b` (PDF row-vector convention: p' = p × a × b).
pub fn mul(a: &Mat, b: &Mat) -> Mat {
    [
        a[0] * b[0] + a[1] * b[2],
        a[0] * b[1] + a[1] * b[3],
        a[2] * b[0] + a[3] * b[2],
        a[2] * b[1] + a[3] * b[3],
        a[4] * b[0] + a[5] * b[2] + b[4],
        a[4] * b[1] + a[5] * b[3] + b[5],
    ]
}

pub fn apply(m: &Mat, x: f64, y: f64) -> (f64, f64) {
    (x * m[0] + y * m[2] + m[4], x * m[1] + y * m[3] + m[5])
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
}

impl Rect {
    pub fn from_points(pts: &[(f64, f64)]) -> Option<Rect> {
        let mut it = pts.iter().filter(|p| p.0.is_finite() && p.1.is_finite());
        let f = it.next()?;
        let mut r = Rect { x0: f.0, y0: f.1, x1: f.0, y1: f.1 };
        for p in it {
            r.x0 = r.x0.min(p.0);
            r.y0 = r.y0.min(p.1);
            r.x1 = r.x1.max(p.0);
            r.y1 = r.y1.max(p.1);
        }
        Some(r)
    }
    pub fn union(a: Option<Rect>, b: Option<Rect>) -> Option<Rect> {
        match (a, b) {
            (Some(a), Some(b)) => Some(Rect { x0: a.x0.min(b.x0), y0: a.y0.min(b.y0), x1: a.x1.max(b.x1), y1: a.y1.max(b.y1) }),
            (a, None) => a,
            (None, b) => b,
        }
    }
    pub fn transform(&self, m: &Mat) -> Rect {
        Rect::from_points(&[apply(m, self.x0, self.y0), apply(m, self.x1, self.y0), apply(m, self.x0, self.y1), apply(m, self.x1, self.y1)])
            .unwrap()
    }
    pub fn intersect(&self, o: &Rect) -> Option<Rect> {
        let r = Rect { x0: self.x0.max(o.x0), y0: self.y0.max(o.y0), x1: self.x1.min(o.x1), y1: self.y1.min(o.y1) };
        if r.x1 >= r.x0 && r.y1 >= r.y0 { Some(r) } else { None }
    }
    pub fn w(&self) -> f64 {
        self.x1 - self.x0
    }
    pub fn h(&self) -> f64 {
        self.y1 - self.y0
    }
    pub fn area(&self) -> f64 {
        self.w().max(0.0) * self.h().max(0.0)
    }
    pub fn cx(&self) -> f64 {
        (self.x0 + self.x1) / 2.0
    }
    pub fn cy(&self) -> f64 {
        (self.y0 + self.y1) / 2.0
    }
}

pub fn num(o: &Object) -> f64 {
    match o {
        Object::Integer(i) => *i as f64,
        Object::Real(r) => *r as f64,
        _ => 0.0,
    }
}

fn nums(ops: &[Object]) -> Vec<f64> {
    ops.iter().map(num).collect()
}

pub fn h64<T: Hash + ?Sized>(t: &T) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    t.hash(&mut h);
    h.finish()
}

pub fn deref<'a>(doc: &'a Document, o: &'a Object) -> &'a Object {
    let mut cur = o;
    for _ in 0..8 {
        match cur {
            Object::Reference(id) => match doc.get_object(*id) {
                Ok(x) => cur = x,
                Err(_) => return cur,
            },
            _ => return cur,
        }
    }
    cur
}

pub fn dict_of<'a>(doc: &'a Document, o: &'a Object) -> Option<&'a Dictionary> {
    match deref(doc, o) {
        Object::Dictionary(d) => Some(d),
        Object::Stream(s) => Some(&s.dict),
        _ => None,
    }
}

/// Page resources, following the /Parent chain for inherited /Resources.
pub fn page_resources(doc: &Document, page_id: ObjectId) -> Dictionary {
    let mut cur = doc.get_object(page_id).ok().and_then(|o| o.as_dict().ok());
    for _ in 0..32 {
        let Some(d) = cur else { break };
        if let Ok(r) = d.get(b"Resources")
            && let Some(rd) = dict_of(doc, r)
        {
            return rd.clone();
        }
        cur = d.get(b"Parent").ok().and_then(|p| dict_of(doc, p));
    }
    Dictionary::new()
}

pub fn page_box(doc: &Document, page_id: ObjectId) -> Rect {
    let mut cur = doc.get_object(page_id).ok().and_then(|o| o.as_dict().ok());
    for key in [&b"CropBox"[..], b"MediaBox"] {
        let mut c = cur;
        for _ in 0..32 {
            let Some(d) = c else { break };
            if let Ok(b) = d.get(key)
                && let Object::Array(a) = deref(doc, b)
                && a.len() == 4
            {
                let v: Vec<f64> = a.iter().map(|x| num(deref(doc, x))).collect();
                return Rect { x0: v[0].min(v[2]), y0: v[1].min(v[3]), x1: v[0].max(v[2]), y1: v[1].max(v[3]) };
            }
            c = d.get(b"Parent").ok().and_then(|p| dict_of(doc, p));
        }
        cur = doc.get_object(page_id).ok().and_then(|o| o.as_dict().ok());
    }
    Rect { x0: 0.0, y0: 0.0, x1: 612.0, y1: 792.0 }
}

fn sub_entry<'a>(doc: &'a Document, res: &'a Dictionary, cat: &[u8], name: &[u8]) -> Option<(&'a Object, Option<ObjectId>)> {
    let c = dict_of(doc, res.get(cat).ok()?)?;
    let o = c.get(name).ok()?;
    let id = o.as_reference().ok();
    Some((deref(doc, o), id))
}

pub fn stream_bytes(doc: &Document, o: &Object) -> Option<Vec<u8>> {
    match deref(doc, o) {
        Object::Stream(s) => s.decompressed_content_or_raw().ok(),
        _ => None,
    }
}

// ---------------------------------------------------------------- fonts --

pub struct FontInfo {
    pub base: String,
    pub two_byte: bool,
    pub first_char: i64,
    pub widths: Vec<f64>,
    pub cmap: Option<HashMap<u16, String>>,
}

impl FontInfo {
    fn width(&self, code: u32) -> f64 {
        if self.two_byte {
            return 0.55;
        }
        let i = code as i64 - self.first_char;
        if i >= 0 && (i as usize) < self.widths.len() && self.widths[i as usize] > 0.0 {
            self.widths[i as usize] / 1000.0
        } else {
            0.5
        }
    }
}

// ------------------------------------------------------------ op records --

/// Marked-content information attached to a BDC/BMC operator.
#[derive(Clone, Debug, Default)]
pub struct MarkInfo {
    pub tag: String,
    /// `/Artifact` with `/Subtype /Watermark`, a `/Watermark` tag, or OC with a watermark-like layer name
    pub watermark: bool,
    /// `/Artifact` of type Pagination (header / footer / page number)
    pub pagination: bool,
    pub ocg_name: Option<String>,
}

/// Summary of a Form XObject, in form space (before /Matrix).
#[derive(Clone, Debug, Default)]
pub struct FormSummary {
    pub bbox: Option<Rect>,
    pub texts: Vec<String>,
    pub raw_texts: Vec<(String, Vec<u8>)>,
    pub fonts: BTreeSet<String>,
    pub min_alpha: f64,
    pub color: Option<[f64; 3]>,
    pub images: usize,
    pub paint_ops: usize,
    pub hash: u64,
    pub watermark_mark: bool,
    pub angle: f64,
    pub keyword_name: bool,
}

#[derive(Clone, Debug, Default)]
pub struct OpInfo {
    pub paint: bool,
    pub bbox: Option<Rect>,
    pub alpha: f64,
    pub color: Option<[f64; 3]>,
    pub angle: f64,
    pub text: Option<String>,
    pub raw_text: Option<(String, Vec<u8>)>,
    pub font: Option<String>,
    pub xobj: Option<(String, Option<ObjectId>, bool)>, // (name, id, is_form)
    pub form: Option<Rc<FormSummary>>,
    pub image_hash: Option<u64>,
    pub mark: Option<MarkInfo>,
    pub clip: Option<Rect>,
    /// hash of the resolved resource (form/image content, font base name, gs dict) for identity
    pub res_hash: Option<u64>,
    pub smask: bool,
}

#[derive(Clone)]
struct GState {
    ctm: Mat,
    fill_a: f64,
    stroke_a: f64,
    fill: Option<[f64; 3]>,
    stroke: Option<[f64; 3]>,
    fill_n: usize,
    stroke_n: usize,
    font: Option<Rc<FontInfo>>,
    font_name: String,
    size: f64,
    tc: f64,
    tw: f64,
    th: f64,
    rise: f64,
    tl: f64,
    smask: bool,
}

impl GState {
    fn new(ctm: Mat) -> Self {
        GState {
            ctm,
            fill_a: 1.0,
            stroke_a: 1.0,
            fill: Some([0.0; 3]),
            stroke: Some([0.0; 3]),
            fill_n: 1,
            stroke_n: 1,
            font: None,
            font_name: String::new(),
            size: 0.0,
            tc: 0.0,
            tw: 0.0,
            th: 1.0,
            rise: 0.0,
            tl: 0.0,
            smask: false,
        }
    }
}

pub const WM_WORDS: &[&str] = &["watermark", "draft", "confidential", "sample", "copy", "stamp", "水印", "机密", "草稿", "واترمارک", "پیش‌نویس", "محرمانه"];

fn wm_name(s: &str) -> bool {
    let l = s.to_lowercase();
    WM_WORDS.iter().any(|w| l.contains(w))
}

fn cmyk(c: f64, m: f64, y: f64, k: f64) -> [f64; 3] {
    [(1.0 - c) * (1.0 - k), (1.0 - m) * (1.0 - k), (1.0 - y) * (1.0 - k)]
}

fn color_from(v: &[f64]) -> Option<[f64; 3]> {
    match v.len() {
        1 => Some([v[0]; 3]),
        3 => Some([v[0], v[1], v[2]]),
        4 => Some(cmyk(v[0], v[1], v[2], v[3])),
        _ => None,
    }
}

/// Shared caches for one document.
pub struct Ctx<'a> {
    pub doc: &'a Document,
    fonts: HashMap<ObjectId, Rc<FontInfo>>,
    forms: HashMap<ObjectId, Rc<FormSummary>>,
    stream_hash: HashMap<ObjectId, u64>,
    in_progress: BTreeSet<ObjectId>,
}

impl<'a> Ctx<'a> {
    pub fn new(doc: &'a Document) -> Self {
        Ctx { doc, fonts: HashMap::new(), forms: HashMap::new(), stream_hash: HashMap::new(), in_progress: BTreeSet::new() }
    }

    fn font(&mut self, res: &Dictionary, name: &[u8]) -> Option<Rc<FontInfo>> {
        let doc = self.doc;
        let (o, id) = sub_entry(doc, res, b"Font", name)?;
        let key = id.unwrap_or((0, 0));
        if let Some(f) = self.fonts.get(&key)
            && id.is_some()
        {
            return Some(f.clone());
        }
        let d = dict_of(doc, o)?;
        let base = d.get(b"BaseFont").ok().and_then(|b| deref(doc, b).as_name().ok()).map(|b| String::from_utf8_lossy(b).to_string()).unwrap_or_default();
        let base = match base.find('+') {
            Some(p) if p == 6 => base[7..].to_string(),
            _ => base,
        };
        let subtype = d.get(b"Subtype").ok().and_then(|b| b.as_name().ok()).unwrap_or(b"");
        let two_byte = subtype == b"Type0";
        let first_char = d.get(b"FirstChar").map(|o| num(deref(doc, o)) as i64).unwrap_or(0);
        let widths = match d.get(b"Widths").map(|o| deref(doc, o)) {
            Ok(Object::Array(a)) => a.iter().map(|x| num(deref(doc, x))).collect(),
            _ => vec![],
        };
        let cmap = d.get(b"ToUnicode").ok().and_then(|t| stream_bytes(doc, t)).map(|b| parse_to_unicode(&b)).filter(|m| !m.is_empty());
        let f = Rc::new(FontInfo { base, two_byte, first_char, widths, cmap });
        if id.is_some() {
            self.fonts.insert(key, f.clone());
        }
        Some(f)
    }

    pub fn stream_hash(&mut self, id: ObjectId) -> u64 {
        if let Some(h) = self.stream_hash.get(&id) {
            return *h;
        }
        let doc = self.doc;
        let h = match doc.get_object(id) {
            Ok(Object::Stream(s)) => {
                let data = s.decompressed_content_or_raw().unwrap_or_else(|_| s.content.clone());
                let mut hh = std::collections::hash_map::DefaultHasher::new();
                data.hash(&mut hh);
                for k in [&b"Subtype"[..], b"Width", b"Height"] {
                    if let Ok(v) = s.dict.get(k) {
                        format!("{v:?}").hash(&mut hh);
                    }
                }
                hh.finish()
            }
            _ => h64(&id),
        };
        self.stream_hash.insert(id, h);
        h
    }

    /// Summarize a Form XObject (recursively, depth-limited, cached per object).
    pub fn form(&mut self, id: ObjectId, depth: usize) -> Rc<FormSummary> {
        if let Some(f) = self.forms.get(&id) {
            return f.clone();
        }
        if depth > 8 || self.in_progress.contains(&id) {
            return Rc::new(FormSummary { min_alpha: 1.0, ..Default::default() });
        }
        self.in_progress.insert(id);
        let doc = self.doc;
        let mut sum = FormSummary { min_alpha: 1.0, ..Default::default() };
        if let Ok(Object::Stream(s)) = doc.get_object(id) {
            let data = s.decompressed_content_or_raw().unwrap_or_default();
            let res = s.dict.get(b"Resources").ok().and_then(|r| dict_of(doc, r)).cloned().unwrap_or_default();
            let ops = Content::decode(&data).map(|c| c.operations).unwrap_or_default();
            let infos = self.interpret(&ops, &res, IDENT, depth + 1);
            let mut hh = std::collections::hash_map::DefaultHasher::new();
            data.hash(&mut hh);
            let mut area_best = -1.0;
            for inf in &infos {
                if let Some(h) = inf.res_hash {
                    h.hash(&mut hh);
                }
                if inf.mark.as_ref().map(|m| m.watermark).unwrap_or(false) {
                    sum.watermark_mark = true;
                }
                if !inf.paint {
                    continue;
                }
                sum.paint_ops += 1;
                sum.bbox = Rect::union(sum.bbox, inf.bbox);
                sum.min_alpha = sum.min_alpha.min(inf.alpha);
                if let Some(t) = &inf.text {
                    sum.texts.push(t.clone());
                }
                if let Some(r) = &inf.raw_text {
                    sum.raw_texts.push(r.clone());
                }
                if let Some(f) = &inf.font {
                    sum.fonts.insert(f.clone());
                }
                if inf.image_hash.is_some() {
                    sum.images += 1;
                }
                if let Some(fs) = &inf.form {
                    sum.images += fs.images;
                    sum.texts.extend(fs.texts.iter().cloned());
                    sum.raw_texts.extend(fs.raw_texts.iter().cloned());
                    sum.fonts.extend(fs.fonts.iter().cloned());
                    sum.watermark_mark |= fs.watermark_mark;
                }
                if inf.angle.abs() > sum.angle.abs() {
                    sum.angle = inf.angle;
                }
                let a = inf.bbox.map(|b| b.area()).unwrap_or(0.0);
                if inf.color.is_some() && a > area_best {
                    area_best = a;
                    sum.color = inf.color;
                }
            }
            // clip to /BBox
            if let Ok(Object::Array(bb)) = s.dict.get(b"BBox").map(|o| deref(doc, o))
                && bb.len() == 4
            {
                let v: Vec<f64> = bb.iter().map(|x| num(deref(doc, x))).collect();
                let r = Rect { x0: v[0].min(v[2]), y0: v[1].min(v[3]), x1: v[0].max(v[2]), y1: v[1].max(v[3]) };
                sum.bbox = sum.bbox.and_then(|b| b.intersect(&r));
            }
            sum.hash = hh.finish();
            for k in [&b"OC"[..], b"PieceInfo"] {
                if let Ok(v) = s.dict.get(k) {
                    let t = format!("{:?}", deref(doc, v));
                    if wm_name(&t) {
                        sum.watermark_mark = true;
                    }
                }
            }
        }
        self.in_progress.remove(&id);
        let rc = Rc::new(sum);
        self.forms.insert(id, rc.clone());
        rc
    }

    fn mark_info(&self, op: &Operation, res: &Dictionary) -> MarkInfo {
        let doc = self.doc;
        let tag = op.operands.first().and_then(|o| o.as_name().ok()).map(|n| String::from_utf8_lossy(n).to_string()).unwrap_or_default();
        let mut mi = MarkInfo { tag: tag.clone(), ..Default::default() };
        let props: Option<Dictionary> = match op.operands.get(1) {
            Some(Object::Name(n)) => sub_entry(doc, res, b"Properties", n).and_then(|(o, _)| dict_of(doc, o)).cloned(),
            Some(o) => dict_of(doc, o).cloned(),
            None => None,
        };
        if tag == "Watermark" {
            mi.watermark = true;
        }
        if let Some(p) = &props {
            let get_name = |k: &[u8]| p.get(k).ok().and_then(|v| deref(doc, v).as_name().ok()).map(|n| String::from_utf8_lossy(n).to_string());
            if tag == "Artifact" {
                let ty = get_name(b"Type").unwrap_or_default();
                let st = get_name(b"Subtype").unwrap_or_default();
                if st == "Watermark" || ty == "Watermark" {
                    mi.watermark = true;
                } else if ty == "Pagination" || matches!(st.as_str(), "Header" | "Footer" | "PageNum") {
                    mi.pagination = true;
                }
            }
            if tag == "OC" {
                // an OCG (/Name) or an OCMD (/OCGs)
                let mut names = vec![];
                if let Ok(n) = p.get(b"Name")
                    && let Ok(s) = deref(doc, n).as_str()
                {
                    names.push(String::from_utf8_lossy(s).to_string());
                }
                if let Ok(o) = p.get(b"OCGs") {
                    let list: Vec<&Object> = match deref(doc, o) {
                        Object::Array(a) => a.iter().collect(),
                        x => vec![x],
                    };
                    for g in list {
                        if let Some(gd) = dict_of(doc, g)
                            && let Ok(n) = gd.get(b"Name")
                            && let Ok(s) = deref(doc, n).as_str()
                        {
                            names.push(String::from_utf8_lossy(s).to_string());
                        }
                    }
                }
                if let Some(n) = names.into_iter().next() {
                    if wm_name(&n) {
                        mi.watermark = true;
                    }
                    mi.ocg_name = Some(n);
                }
            }
        }
        mi
    }

    /// Interpret `ops` with resources `res` starting at `ctm`. Returns one record per operator.
    pub fn interpret(&mut self, ops: &[Operation], res: &Dictionary, ctm: Mat, depth: usize) -> Vec<OpInfo> {
        let doc = self.doc;
        let mut out = vec![OpInfo::default(); ops.len()];
        let mut gs = GState::new(ctm);
        let mut stack: Vec<GState> = vec![];
        let mut tm = IDENT;
        let mut tlm = IDENT;
        let mut path: Vec<(f64, f64)> = vec![];
        let mut cur = (0.0, 0.0);
        let mut pending_clip = false;
        let mut start_pt = (0.0, 0.0);

        for (i, op) in ops.iter().enumerate() {
            let o = &op.operands;
            let n = nums(o);
            let info = &mut out[i];
            info.alpha = 1.0;
            match op.operator.as_str() {
                "q" => stack.push(gs.clone()),
                "Q" => {
                    if let Some(g) = stack.pop() {
                        gs = g;
                    }
                }
                "cm" if n.len() == 6 => {
                    let m = [n[0], n[1], n[2], n[3], n[4], n[5]];
                    gs.ctm = mul(&m, &gs.ctm);
                }
                "gs" => {
                    if let Some(name) = o.first().and_then(|x| x.as_name().ok())
                        && let Some((g, _)) = sub_entry(doc, res, b"ExtGState", name)
                        && let Some(gd) = dict_of(doc, g)
                    {
                        if let Ok(v) = gd.get(b"ca") {
                            gs.fill_a = num(deref(doc, v));
                        }
                        if let Ok(v) = gd.get(b"CA") {
                            gs.stroke_a = num(deref(doc, v));
                        }
                        if let Ok(v) = gd.get(b"SMask") {
                            gs.smask = !matches!(deref(doc, v), Object::Name(n) if n == b"None");
                        }
                        info.res_hash = Some(h64(&format!("{gd:?}")));
                    }
                }
                "g" => {
                    gs.fill = color_from(&n);
                    gs.fill_n = 1
                }
                "G" => {
                    gs.stroke = color_from(&n);
                    gs.stroke_n = 1
                }
                "rg" => {
                    gs.fill = color_from(&n);
                    gs.fill_n = 3
                }
                "RG" => {
                    gs.stroke = color_from(&n);
                    gs.stroke_n = 3
                }
                "k" => {
                    gs.fill = color_from(&n);
                    gs.fill_n = 4
                }
                "K" => {
                    gs.stroke = color_from(&n);
                    gs.stroke_n = 4
                }
                "sc" | "scn" => {
                    let v: Vec<f64> = o.iter().filter(|x| matches!(x, Object::Integer(_) | Object::Real(_))).map(num).collect();
                    gs.fill = if o.iter().any(|x| x.as_name().is_ok()) { None } else { color_from(&v) };
                }
                "SC" | "SCN" => {
                    let v: Vec<f64> = o.iter().filter(|x| matches!(x, Object::Integer(_) | Object::Real(_))).map(num).collect();
                    gs.stroke = if o.iter().any(|x| x.as_name().is_ok()) { None } else { color_from(&v) };
                }
                "cs" => {
                    gs.fill_n = 0;
                    gs.fill = Some([0.0; 3]);
                }
                "CS" => {
                    gs.stroke_n = 0;
                    gs.stroke = Some([0.0; 3]);
                }
                "BT" => {
                    tm = IDENT;
                    tlm = IDENT;
                }
                "Tf" if o.len() >= 2 => {
                    gs.size = num(&o[1]);
                    if let Ok(name) = o[0].as_name() {
                        gs.font = self.font(res, name);
                        gs.font_name = gs.font.as_ref().map(|f| f.base.clone()).filter(|b| !b.is_empty()).unwrap_or_else(|| String::from_utf8_lossy(name).to_string());
                        info.res_hash = Some(h64(&gs.font_name));
                    }
                }
                "Tc" if !n.is_empty() => gs.tc = n[0],
                "Tw" if !n.is_empty() => gs.tw = n[0],
                "Tz" if !n.is_empty() => gs.th = n[0] / 100.0,
                "TL" if !n.is_empty() => gs.tl = n[0],
                "Ts" if !n.is_empty() => gs.rise = n[0],
                "Td" if n.len() >= 2 => {
                    tlm = mul(&[1.0, 0.0, 0.0, 1.0, n[0], n[1]], &tlm);
                    tm = tlm;
                }
                "TD" if n.len() >= 2 => {
                    gs.tl = -n[1];
                    tlm = mul(&[1.0, 0.0, 0.0, 1.0, n[0], n[1]], &tlm);
                    tm = tlm;
                }
                "Tm" if n.len() >= 6 => {
                    tlm = [n[0], n[1], n[2], n[3], n[4], n[5]];
                    tm = tlm;
                }
                "T*" => {
                    tlm = mul(&[1.0, 0.0, 0.0, 1.0, 0.0, -gs.tl], &tlm);
                    tm = tlm;
                }
                "Tj" | "TJ" | "'" | "\"" => {
                    if op.operator == "'" || op.operator == "\"" {
                        if op.operator == "\"" && n.len() >= 2 {
                            gs.tw = n[0];
                            gs.tc = n[1];
                        }
                        tlm = mul(&[1.0, 0.0, 0.0, 1.0, 0.0, -gs.tl], &tlm);
                        tm = tlm;
                    }
                    let mut bytes: Vec<u8> = vec![];
                    let mut adv = 0.0; // in text space units
                    let items: Vec<&Object> = match o.last() {
                        Some(Object::Array(a)) => a.iter().collect(),
                        Some(x) => vec![x],
                        None => vec![],
                    };
                    for it in items {
                        match it {
                            Object::String(s, _) => {
                                bytes.extend_from_slice(s);
                                let f = gs.font.clone();
                                let two = f.as_ref().map(|f| f.two_byte).unwrap_or(false);
                                let codes: Vec<u32> = if two {
                                    s.chunks(2).map(|c| if c.len() == 2 { ((c[0] as u32) << 8) | c[1] as u32 } else { c[0] as u32 }).collect()
                                } else {
                                    s.iter().map(|b| *b as u32).collect()
                                };
                                for c in codes {
                                    let w0 = f.as_ref().map(|f| f.width(c)).unwrap_or(0.5);
                                    let mut tx = w0 * gs.size + gs.tc;
                                    if !two && c == 32 {
                                        tx += gs.tw;
                                    }
                                    adv += tx * gs.th;
                                }
                            }
                            x => adv -= num(x) / 1000.0 * gs.size * gs.th,
                        }
                    }
                    let trm = mul(&tm, &gs.ctm);
                    let lo = -0.22 * gs.size + gs.rise;
                    let hi = 0.8 * gs.size + gs.rise;
                    let pts = [apply(&trm, 0.0, lo), apply(&trm, adv, lo), apply(&trm, 0.0, hi), apply(&trm, adv, hi)];
                    info.paint = true;
                    info.bbox = Rect::from_points(&pts);
                    info.alpha = gs.fill_a;
                    info.color = gs.fill;
                    info.angle = trm[1].atan2(trm[0]).to_degrees();
                    let cmap = gs.font.as_ref().and_then(|f| f.cmap.as_ref());
                    let text = decode_bytes_with_cmap(&bytes, cmap);
                    info.text = Some(text);
                    info.raw_text = Some((gs.font_name.clone(), bytes));
                    info.font = Some(gs.font_name.clone());
                    info.smask = gs.smask;
                    tm = mul(&[1.0, 0.0, 0.0, 1.0, adv, 0.0], &tm);
                }
                "m" if n.len() >= 2 => {
                    cur = (n[0], n[1]);
                    start_pt = cur;
                    path.push(apply(&gs.ctm, n[0], n[1]));
                }
                "l" if n.len() >= 2 => {
                    cur = (n[0], n[1]);
                    path.push(apply(&gs.ctm, n[0], n[1]));
                }
                "c" if n.len() >= 6 => {
                    for k in 0..3 {
                        path.push(apply(&gs.ctm, n[2 * k], n[2 * k + 1]));
                    }
                    cur = (n[4], n[5]);
                }
                "v" | "y" if n.len() >= 4 => {
                    path.push(apply(&gs.ctm, n[0], n[1]));
                    path.push(apply(&gs.ctm, n[2], n[3]));
                    cur = (n[2], n[3]);
                }
                "h" => {
                    cur = start_pt;
                }
                "re" if n.len() >= 4 => {
                    let (x, y, w, h) = (n[0], n[1], n[2], n[3]);
                    for (a, b) in [(x, y), (x + w, y), (x, y + h), (x + w, y + h)] {
                        path.push(apply(&gs.ctm, a, b));
                    }
                    cur = (x, y);
                }
                "W" | "W*" => pending_clip = true,
                "n" | "S" | "s" | "f" | "F" | "f*" | "B" | "B*" | "b" | "b*" => {
                    let bb = Rect::from_points(&path);
                    if pending_clip {
                        info.clip = bb;
                    }
                    if op.operator != "n" {
                        info.paint = true;
                        info.bbox = bb;
                        let stroke_only = matches!(op.operator.as_str(), "S" | "s");
                        info.alpha = if stroke_only { gs.stroke_a } else { gs.fill_a };
                        info.color = if stroke_only { gs.stroke } else { gs.fill };
                        info.smask = gs.smask;
                    }
                    path.clear();
                    pending_clip = false;
                    let _ = cur;
                }
                "sh" => {
                    info.paint = true;
                    info.bbox = None; // unknown extent (clip); treated as large
                    info.alpha = gs.fill_a;
                }
                "BI" => {
                    let pts = [apply(&gs.ctm, 0.0, 0.0), apply(&gs.ctm, 1.0, 0.0), apply(&gs.ctm, 0.0, 1.0), apply(&gs.ctm, 1.0, 1.0)];
                    info.paint = true;
                    info.bbox = Rect::from_points(&pts);
                    info.alpha = gs.fill_a;
                    info.angle = gs.ctm[1].atan2(gs.ctm[0]).to_degrees();
                    if let Some(Object::Stream(s)) = o.first() {
                        info.image_hash = Some(h64(&s.content));
                        info.res_hash = info.image_hash;
                    }
                }
                "Do" => {
                    if let Some(name) = o.first().and_then(|x| x.as_name().ok())
                        && let Some((x, id)) = sub_entry(doc, res, b"XObject", name)
                    {
                        let nm = String::from_utf8_lossy(name).to_string();
                        let sd = match x {
                            Object::Stream(s) => Some(&s.dict),
                            _ => None,
                        };
                        let sub = sd.and_then(|d| d.get(b"Subtype").ok()).and_then(|s| s.as_name().ok()).unwrap_or(b"");
                        info.paint = true;
                        info.alpha = gs.fill_a;
                        info.smask = gs.smask;
                        if sub == b"Form" {
                            info.xobj = Some((nm, id, true));
                            if let Some(fid) = id {
                                let f = self.form(fid, depth);
                                let mm = sd
                                    .and_then(|d| d.get(b"Matrix").ok())
                                    .and_then(|m| if let Object::Array(a) = deref(doc, m) { Some(a.iter().map(|v| num(deref(doc, v))).collect::<Vec<f64>>()) } else { None })
                                    .filter(|v| v.len() == 6)
                                    .map(|v| [v[0], v[1], v[2], v[3], v[4], v[5]])
                                    .unwrap_or(IDENT);
                                let tot = mul(&mm, &gs.ctm);
                                info.bbox = f.bbox.map(|b| b.transform(&tot));
                                info.alpha = gs.fill_a.min(f.min_alpha);
                                info.color = f.color;
                                info.angle = if f.angle != 0.0 { f.angle } else { tot[1].atan2(tot[0]).to_degrees() };
                                info.res_hash = Some(f.hash);
                                info.form = Some(f);
                            }
                        } else {
                            info.xobj = Some((nm, id, false));
                            let pts = [apply(&gs.ctm, 0.0, 0.0), apply(&gs.ctm, 1.0, 0.0), apply(&gs.ctm, 0.0, 1.0), apply(&gs.ctm, 1.0, 1.0)];
                            info.bbox = Rect::from_points(&pts);
                            info.angle = gs.ctm[1].atan2(gs.ctm[0]).to_degrees();
                            if let Some(iid) = id {
                                let h = self.stream_hash(iid);
                                info.image_hash = Some(h);
                                info.res_hash = Some(h);
                            }
                            if let Some(d) = sd
                                && d.get(b"SMask").is_ok()
                            {
                                info.smask = true;
                            }
                        }
                    }
                }
                "BDC" | "BMC" => {
                    info.mark = Some(self.mark_info(op, res));
                }
                _ => {}
            }
        }
        out
    }
}

// ----------------------------------------------------------- segmentation --

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Kind {
    Group,
    Text,
    Path,
    Form,
    Image,
    Shading,
    Marked,
    Annot,
}

impl Kind {
    pub fn label(&self) -> &'static str {
        match self {
            Kind::Group => "group",
            Kind::Text => "text",
            Kind::Path => "path",
            Kind::Form => "form",
            Kind::Image => "image",
            Kind::Shading => "shading",
            Kind::Marked => "marked",
            Kind::Annot => "annotation",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Block {
    pub page: u32,
    pub start: usize,
    pub end: usize,
    pub kind: Kind,
    pub bbox: Option<Rect>,
    pub min_alpha: f64,
    pub color: Option<[f64; 3]>,
    pub angle: f64,
    pub texts: Vec<String>,
    pub raw_texts: Vec<(String, Vec<u8>)>,
    pub fonts: BTreeSet<String>,
    pub xobjs: Vec<(String, Option<ObjectId>)>,
    pub images: usize,
    pub paint_ops: usize,
    pub watermark_mark: bool,
    pub pagination_mark: bool,
    pub ocg_name: Option<String>,
    pub in_clip: bool,
    pub order: f64,
    pub smask: bool,
    /// structure hash: operators + non-positional operands + resolved resources + strings
    pub key: u64,
    /// exact hash: everything including coordinates
    pub exact: u64,
    pub annot_id: Option<ObjectId>,
    pub annot_subtype: Option<String>,
}

impl Block {
    pub fn text(&self) -> String {
        self.texts.join(" ").trim().to_string()
    }
}

/// Bracket matching for q/Q, BT/ET, BDC|BMC/EMC.
fn match_brackets(ops: &[Operation]) -> Vec<Option<usize>> {
    let mut m = vec![None; ops.len()];
    let mut sq: Vec<usize> = vec![];
    let mut sb: Vec<usize> = vec![];
    let mut sm: Vec<usize> = vec![];
    for (i, op) in ops.iter().enumerate() {
        match op.operator.as_str() {
            "q" => sq.push(i),
            "Q" => {
                if let Some(j) = sq.pop() {
                    m[j] = Some(i);
                }
            }
            "BT" => sb.push(i),
            "ET" => {
                if let Some(j) = sb.pop() {
                    m[j] = Some(i);
                }
            }
            "BDC" | "BMC" => sm.push(i),
            "EMC" => {
                if let Some(j) = sm.pop() {
                    m[j] = Some(i);
                }
            }
            _ => {}
        }
    }
    m
}

const PATH_OPS: &[&str] = &["m", "l", "c", "v", "y", "h", "re"];
const PAINT_PATH: &[&str] = &["S", "s", "f", "F", "f*", "B", "B*", "b", "b*", "n"];

fn is_quant_op(op: &str) -> bool {
    matches!(op, "cm" | "Tm" | "Td" | "TD" | "re" | "m" | "l" | "c" | "v" | "y")
}

fn hash_ops(ops: &[Operation], infos: &[OpInfo], exact: bool) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    for (op, inf) in ops.iter().zip(infos) {
        op.operator.hash(&mut h);
        if let Some(r) = inf.res_hash {
            r.hash(&mut h);
            if op.operator == "Tf" && op.operands.len() > 1 {
                ((num(&op.operands[1]) * 2.0).round() as i64).hash(&mut h);
            }
            if op.operator == "Do" || op.operator == "gs" || op.operator == "Tf" {
                continue;
            }
        }
        if !exact && is_quant_op(&op.operator) {
            if op.operator == "cm" || op.operator == "Tm" {
                // keep scale/rotation (rounded), drop translation
                for v in op.operands.iter().take(4) {
                    ((num(v) * 10.0).round() as i64).hash(&mut h);
                }
            }
            continue;
        }
        for o in &op.operands {
            match o {
                Object::Integer(_) | Object::Real(_) => {
                    let q = if exact { 1000.0 } else { 20.0 };
                    ((num(o) * q).round() as i64).hash(&mut h);
                }
                Object::String(s, _) => s.hash(&mut h),
                Object::Array(a) => {
                    for x in a {
                        match x {
                            Object::String(s, _) => s.hash(&mut h),
                            x if exact => ((num(x) * 1000.0).round() as i64).hash(&mut h),
                            _ => {}
                        }
                    }
                }
                Object::Name(n) => n.hash(&mut h),
                Object::Stream(s) => s.content.hash(&mut h),
                other => format!("{other:?}").hash(&mut h),
            }
        }
    }
    h.finish()
}

fn is_container_group(ops: &[Operation], infos: &[OpInfo], s: usize, e: usize) -> bool {
    // a q…Q group that sets a clip near its start and holds many painting operators (body region)
    let head = (s + 1..e.min(s + 8)).any(|k| infos[k].clip.is_some());
    if !head {
        return false;
    }
    let paints = (s..=e).filter(|k| infos[*k].paint).count();
    let _ = ops;
    paints >= 12
}

pub struct PageBlocks {
    pub blocks: Vec<Block>,
    pub ops: Vec<Operation>,
    pub infos: Vec<OpInfo>,
    pub mediabox: Rect,
}

/// Build one block for ops[s..=e].
fn make_block(page: u32, ops: &[Operation], infos: &[OpInfo], s: usize, e: usize, kind: Kind, in_clip: bool, marks: &[MarkInfo], total: usize) -> Block {
    let mut b = Block {
        page,
        start: s,
        end: e,
        kind,
        bbox: None,
        min_alpha: 1.0,
        color: None,
        angle: 0.0,
        texts: vec![],
        raw_texts: vec![],
        fonts: BTreeSet::new(),
        xobjs: vec![],
        images: 0,
        paint_ops: 0,
        watermark_mark: marks.iter().any(|m| m.watermark),
        pagination_mark: marks.iter().any(|m| m.pagination),
        ocg_name: marks.iter().find_map(|m| m.ocg_name.clone()),
        in_clip,
        order: if total > 1 { s as f64 / (total - 1) as f64 } else { 0.0 },
        smask: false,
        key: 0,
        exact: 0,
        annot_id: None,
        annot_subtype: None,
    };
    if ops.is_empty() {
        return b;
    }
    let mut best_area = -1.0;
    let mut kinds = BTreeSet::new();
    for k in s..=e {
        let inf = &infos[k];
        if let Some(m) = &inf.mark {
            b.watermark_mark |= m.watermark;
            b.pagination_mark |= m.pagination;
            if b.ocg_name.is_none() {
                b.ocg_name = m.ocg_name.clone();
            }
        }
        if let Some((n, id, _)) = &inf.xobj {
            b.xobjs.push((n.clone(), *id));
        }
        if !inf.paint {
            continue;
        }
        b.paint_ops += 1;
        b.smask |= inf.smask;
        b.bbox = Rect::union(b.bbox, inf.bbox);
        b.min_alpha = b.min_alpha.min(inf.alpha);
        if inf.angle.abs() > b.angle.abs() && (inf.text.is_some() || inf.form.is_some() || inf.image_hash.is_some()) {
            b.angle = inf.angle;
        }
        if let Some(t) = &inf.text {
            b.texts.push(t.clone());
            kinds.insert(Kind::Text);
        }
        if let Some(r) = &inf.raw_text {
            b.raw_texts.push(r.clone());
        }
        if let Some(f) = &inf.font {
            b.fonts.insert(f.clone());
        }
        if inf.image_hash.is_some() {
            b.images += 1;
            kinds.insert(Kind::Image);
        }
        if let Some(f) = &inf.form {
            b.texts.extend(f.texts.iter().cloned());
            b.raw_texts.extend(f.raw_texts.iter().cloned());
            b.fonts.extend(f.fonts.iter().cloned());
            b.images += f.images;
            b.watermark_mark |= f.watermark_mark;
            kinds.insert(Kind::Form);
        }
        if ops[k].operator == "sh" {
            kinds.insert(Kind::Shading);
        }
        if PAINT_PATH.contains(&ops[k].operator.as_str()) {
            kinds.insert(Kind::Path);
        }
        let a = inf.bbox.map(|x| x.area()).unwrap_or(0.0);
        if inf.color.is_some() && a > best_area {
            best_area = a;
            b.color = inf.color;
        }
    }
    if kind == Kind::Group && kinds.len() == 1 {
        b.kind = *kinds.iter().next().unwrap();
    }
    b.key = h64(&(b.kind, hash_ops(&ops[s..=e], &infos[s..=e], false)));
    b.exact = hash_ops(&ops[s..=e], &infos[s..=e], true);
    b
}

fn segment(page: u32, ops: &[Operation], infos: &[OpInfo], br: &[Option<usize>], s: usize, e: usize, in_clip: bool, marks: &mut Vec<MarkInfo>, out: &mut Vec<Block>) {
    let total = ops.len();
    let mut i = s;
    let mut path_start: Option<usize> = None;
    while i < e {
        let op = ops[i].operator.as_str();
        match op {
            "q" => {
                let j = br[i].filter(|j| *j < e).unwrap_or(e - 1);
                if is_container_group(ops, infos, i, j) {
                    segment(page, ops, infos, br, i + 1, j, true, marks, out);
                } else {
                    out.push(make_block(page, ops, infos, i, j, Kind::Group, in_clip, marks, total));
                }
                i = j + 1;
                continue;
            }
            "BT" => {
                let j = br[i].filter(|j| *j < e).unwrap_or(e - 1);
                out.push(make_block(page, ops, infos, i, j, Kind::Text, in_clip, marks, total));
                i = j + 1;
                continue;
            }
            "BDC" | "BMC" => {
                let j = br[i].filter(|j| *j < e).unwrap_or(e - 1);
                let mi = infos[i].mark.clone().unwrap_or_default();
                if mi.watermark || mi.pagination {
                    out.push(make_block(page, ops, infos, i, j, Kind::Marked, in_clip, marks, total));
                } else {
                    marks.push(mi);
                    segment(page, ops, infos, br, i + 1, j, in_clip, marks, out);
                    marks.pop();
                }
                i = j + 1;
                continue;
            }
            "Do" | "BI" | "sh" => {
                let k = if op == "Do" { if infos[i].xobj.as_ref().map(|x| x.2).unwrap_or(false) { Kind::Form } else { Kind::Image } } else if op == "BI" { Kind::Image } else { Kind::Shading };
                out.push(make_block(page, ops, infos, i, i, k, in_clip, marks, total));
            }
            _ if PATH_OPS.contains(&op) => {
                if path_start.is_none() {
                    path_start = Some(i);
                }
            }
            _ if PAINT_PATH.contains(&op) => {
                if let Some(ps) = path_start.take()
                    && infos[i].clip.is_none()
                    && op != "n"
                {
                    out.push(make_block(page, ops, infos, ps, i, Kind::Path, in_clip, marks, total));
                }
            }
            "W" | "W*" => {}
            _ => {}
        }
        i += 1;
    }
}

pub fn page_content_ops(doc: &Document, page_id: ObjectId) -> Vec<Operation> {
    let raw = doc.get_page_content(page_id).unwrap_or_default();
    Content::decode(&raw).map(|c| c.operations).unwrap_or_default()
}

/// Analyze one page: interpret and segment into blocks (+ annotation pseudo-blocks).
pub fn page_blocks(ctx: &mut Ctx, page: u32, page_id: ObjectId) -> PageBlocks {
    let doc = ctx.doc;
    let ops = page_content_ops(doc, page_id);
    let res = page_resources(doc, page_id);
    let infos = ctx.interpret(&ops, &res, IDENT, 0);
    let br = match_brackets(&ops);
    let mut blocks = vec![];
    let mut marks = vec![];
    segment(page, &ops, &infos, &br, 0, ops.len(), false, &mut marks, &mut blocks);
    blocks.retain(|b| b.paint_ops > 0);
    // annotations
    if let Ok(pd) = doc.get_object(page_id).and_then(|o| o.as_dict())
        && let Ok(a) = pd.get(b"Annots")
        && let Object::Array(arr) = deref(doc, a)
    {
        for (k, it) in arr.iter().enumerate() {
            let Some(ad) = dict_of(doc, it) else { continue };
            let st = ad.get(b"Subtype").ok().and_then(|s| s.as_name().ok()).map(|s| String::from_utf8_lossy(s).to_string()).unwrap_or_default();
            if matches!(st.as_str(), "Link" | "Widget" | "Popup") {
                continue;
            }
            let rect = match ad.get(b"Rect").map(|o| deref(doc, o)) {
                Ok(Object::Array(r)) if r.len() == 4 => {
                    let v: Vec<f64> = r.iter().map(|x| num(deref(doc, x))).collect();
                    Some(Rect { x0: v[0].min(v[2]), y0: v[1].min(v[3]), x1: v[0].max(v[2]), y1: v[1].max(v[3]) })
                }
                _ => None,
            };
            let mut texts = vec![];
            for key in [&b"Contents"[..], b"NM", b"T"] {
                if let Ok(v) = ad.get(key)
                    && let Ok(s) = deref(doc, v).as_str()
                {
                    let t = lopdf::decode_text_string(&Object::string_literal(s.to_vec())).unwrap_or_else(|_| String::from_utf8_lossy(s).to_string());
                    if !t.trim().is_empty() {
                        texts.push(t);
                    }
                }
            }
            let ap_hash = ad
                .get(b"AP")
                .ok()
                .and_then(|ap| dict_of(doc, ap))
                .and_then(|ap| ap.get(b"N").ok())
                .and_then(|n| n.as_reference().ok())
                .map(|id| ctx.stream_hash(id))
                .unwrap_or(0);
            let name = ad.get(b"Name").ok().and_then(|n| n.as_name().ok()).map(|n| String::from_utf8_lossy(n).to_string()).unwrap_or_default();
            let mut b = make_block(page, &[], &[], 0, 0, Kind::Annot, false, &[], 1);
            b.start = usize::MAX - k;
            b.end = b.start;
            b.bbox = rect;
            b.paint_ops = 1;
            b.texts = texts;
            b.annot_id = it.as_reference().ok();
            b.annot_subtype = Some(st.clone());
            b.watermark_mark = st == "Watermark" || wm_name(&name);
            if let Ok(ca) = ad.get(b"CA") {
                b.min_alpha = num(deref(doc, ca));
            }
            b.key = h64(&(Kind::Annot, &st, ap_hash, &b.texts));
            b.exact = h64(&(b.key, rect.map(|r| ((r.x0 * 10.0) as i64, (r.y0 * 10.0) as i64))));
            blocks.push(b);
        }
    }
    let mediabox = page_box(doc, page_id);
    PageBlocks { blocks, ops, infos, mediabox }
}
