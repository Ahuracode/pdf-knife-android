#[allow(unused_imports)]
use crate::util::DecodedContent; // Android-port fix, see util.rs
use crate::util::resolve_resources;
use lopdf::{Document, content::Content};
use crate::cmd::fontmap::FontDecoder;
use crate::text_order::{Fragment, Line, assemble_lines};
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Clone, Debug)]
#[allow(dead_code)]
pub(crate) struct TextRun {
    pub x: f32,
    pub y: f32,
    pub font_name: String,
    pub font_size: f32,
    pub text: String,
}

// ──────────────────────────────────────────────
// ToUnicode CMap 解析
// ──────────────────────────────────────────────

/// 从 ToUnicode 流数据中构建 GID→char 映射表
pub(crate) fn parse_to_unicode(data: &[u8]) -> HashMap<u16, String> {
    let mut map = HashMap::new();
    let text = String::from_utf8_lossy(data);

    // 解析 beginbfchar ... endbfchar
    for block in text.split("beginbfchar") {
        let end = match block.find("endbfchar") {
            Some(e) => e,
            None => continue,
        };
        for line in block[..end].lines() {
            let line = line.trim();
            if line.starts_with('<') {
                // 格式: <src_hex> <dst_hex>
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 2 {
                    let src = parse_hex_token(parts[0]);
                    let dst = decode_hex_unicode(parts[1]);
                    if let (Some(s), Some(d)) = (src, dst) {
                        map.insert(s, d);
                    }
                }
            }
        }
    }

    // 解析 beginbfrange ... endbfrange
    for block in text.split("beginbfrange") {
        let end = match block.find("endbfrange") {
            Some(e) => e,
            None => continue,
        };
        for line in block[..end].lines() {
            let line = line.trim();
            if line.starts_with('<') {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 3 {
                    let lo = parse_hex_token(parts[0]);
                    let hi = parse_hex_token(parts[1]);
                    if let (Some(l), Some(h)) = (lo, hi) {
                        // 第三个 token 可能是 <hex> 或 [ ... ]
                        if parts[2].starts_with('<')
                            && let Some(base_char) = decode_hex_unicode(parts[2])
                            && let Some(base_cp) = base_char.chars().next()
                        {
                            let base_cp = base_cp as u32;
                            for (i, code) in (l..=h).enumerate() {
                                if let Some(c) = char::from_u32(base_cp + i as u32) {
                                    map.insert(code, c.to_string());
                                }
                            }
                        }
                        // array form: <lo> <hi> [<u1> <u2> ...]
                        if let Some(p) = line.find('[') {
                            let inner = line[p + 1..].trim_end_matches(']');
                            let dsts: Vec<String> = inner
                                .split('>')
                                .filter_map(|t| {
                                    let t = t.trim().trim_start_matches('[').trim();
                                    if t.starts_with('<') { decode_hex_unicode(&format!("{t}>")) } else { None }
                                })
                                .collect();
                            for (i, code) in (l..=h).enumerate() {
                                if let Some(d) = dsts.get(i) {
                                    map.insert(code, d.clone());
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    map
}

pub(crate) fn parse_hex_token(s: &str) -> Option<u16> {
    let inner = s.strip_prefix('<')?.strip_suffix('>')?;
    u16::from_str_radix(inner, 16).ok()
}

pub(crate) fn decode_hex_unicode(s: &str) -> Option<String> {
    let inner = s.strip_prefix('<')?.strip_suffix('>')?;
    if inner.len() >= 4 && inner.len() % 4 == 0 {
        let codepoints: Vec<u16> = (0..inner.len())
            .step_by(4)
            .filter_map(|i| u16::from_str_radix(&inner[i..i + 4], 16).ok())
            .collect();
        Some(String::from_utf16_lossy(&codepoints))
    } else if inner.len() == 2 {
        let cp = u16::from_str_radix(inner, 16).ok()?;
        char::from_u32(cp as u32).map(|c| c.to_string())
    } else {
        // 其他奇数长度或非标准长度，尽可能解析
        let bytes = (0..inner.len())
            .step_by(2)
            .filter_map(|i| {
                let end = (i + 2).min(inner.len());
                u8::from_str_radix(&inner[i..end], 16).ok()
            })
            .collect::<Vec<u8>>();
        Some(String::from_utf8_lossy(&bytes).to_string())
    }
}

/// Decode a string operand with a ToUnicode map into *logical* text (visual-order right-to-left
/// runs are reordered, see `crate::text_order`). Codes without a mapping become U+FFFD.
pub(crate) fn decode_bytes_with_cmap(bytes: &[u8], cmap: Option<&HashMap<u16, String>>) -> String {
    let d = FontDecoder::from_cmap(cmap).decode(bytes);
    crate::text_order::fragment_text(&d.units)
}

pub(crate) fn decode_fallback(bytes: &[u8]) -> String {
    // 1. 如果全是 ASCII，直接返回
    if bytes.iter().all(|&b| (32..=126).contains(&b)) {
        return String::from_utf8_lossy(bytes).to_string();
    }
    // 2. 尝试 UTF-8
    if let Ok(s) = std::str::from_utf8(bytes) {
        return s.to_string();
    }
    // 3. 只有当字节数较多且包含大量高位字节时，才尝试 GBK
    if bytes.len() >= 2 {
        let high_byte_count = bytes.iter().filter(|&&b| b > 127).count();
        if high_byte_count as f32 / bytes.len() as f32 > 0.3 {
            let (res, _, has_error) = encoding_rs::GBK.decode(bytes);
            if !has_error {
                return res.into_owned();
            }
        }
    }
    // 4. 实在不行，逐字节处理：可见字符原样输出，不可见字符过滤
    bytes
        .iter()
        .filter_map(|&b| {
            if (32..=126).contains(&b) {
                Some(b as char)
            } else {
                None
            }
        })
        .collect()
}

/// Font decoders of a page's fonts (resource name → decoder).
pub(crate) fn build_font_table(doc: &Document, page_id: lopdf::ObjectId) -> HashMap<String, FontDecoder> {
    let mut table = HashMap::new();
    let Ok(resources) = crate::util::resolve_resources(doc, page_id) else {
        return table;
    };
    font_table_from_resources(doc, &resources, &mut table);
    table
}

pub(crate) fn font_table_from_resources(doc: &Document, resources: &lopdf::Dictionary, table: &mut HashMap<String, FontDecoder>) {
    let font_dict = match resources.get(b"Font") {
        Ok(f) => {
            if let Ok(r) = f.as_reference() {
                doc.get_object(r).and_then(|o| o.as_dict()).cloned().unwrap_or_default()
            } else {
                f.as_dict().cloned().unwrap_or_default()
            }
        }
        Err(_) => return,
    };
    for (font_key, font_ref) in &font_dict {
        let fname = String::from_utf8_lossy(font_key).to_string();
        let font_obj = match font_ref {
            lopdf::Object::Reference(id) => doc.get_object(*id).and_then(|o| o.as_dict()).ok(),
            o => o.as_dict().ok(),
        };
        if let Some(fd) = font_obj {
            table.insert(fname, FontDecoder::from_font(doc, fd));
        }
    }
}

type Mat = [f32; 6];
const IDENT: Mat = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

fn mul(m: &Mat, n: &Mat) -> Mat {
    [
        m[0] * n[0] + m[1] * n[2],
        m[0] * n[1] + m[1] * n[3],
        m[2] * n[0] + m[3] * n[2],
        m[2] * n[1] + m[3] * n[3],
        m[4] * n[0] + m[5] * n[2] + n[4],
        m[4] * n[1] + m[5] * n[3] + n[5],
    ]
}

fn apply(m: &Mat, x: f32, y: f32) -> (f32, f32) {
    (m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5])
}

enum Part<'a> {
    Str(&'a [u8]),
    Adj(f32),
}

/// Text state machine over one content stream; produces one fragment per text-showing operator.
struct TextWalker<'f> {
    fonts: &'f HashMap<String, FontDecoder>,
    ctm: Mat,
    stack: Vec<Mat>,
    tm: Mat,
    tlm: Mat,
    tc: f32,
    tw: f32,
    th: f32,
    tl: f32,
    rise: f32,
    font: String,
    size: f32,
    out: Vec<Fragment>,
}

impl<'f> TextWalker<'f> {
    fn new(fonts: &'f HashMap<String, FontDecoder>) -> Self {
        TextWalker {
            fonts,
            ctm: IDENT,
            stack: vec![],
            tm: IDENT,
            tlm: IDENT,
            tc: 0.0,
            tw: 0.0,
            th: 1.0,
            tl: 0.0,
            rise: 0.0,
            font: String::new(),
            size: 12.0,
            out: vec![],
        }
    }

    fn td(&mut self, tx: f32, ty: f32) {
        self.tlm = mul(&[1.0, 0.0, 0.0, 1.0, tx, ty], &self.tlm);
        self.tm = self.tlm;
    }

    fn show(&mut self, parts: &[Part]) {
        let fallback = FontDecoder::from_cmap(None);
        let dec = self.fonts.get(&self.font).unwrap_or(&fallback);
        let trm = mul(&self.tm, &self.ctm);
        let start = apply(&trm, 0.0, self.rise);
        let mut units: Vec<String> = Vec::new();
        let mut adv = 0f32;
        let mut unmapped = 0;
        for p in parts {
            match p {
                Part::Str(b) => {
                    let d = dec.decode(b);
                    adv += (d.width * self.size + self.tc * d.glyphs as f32 + self.tw * d.spaces as f32) * self.th;
                    unmapped += d.unmapped;
                    units.extend(d.units);
                }
                Part::Adj(n) => {
                    // a large negative adjustment moves the pen right: a word gap
                    if *n < -250.0 && units.last().map(|u| !u.trim().is_empty()).unwrap_or(false) {
                        units.push(" ".into());
                    }
                    adv -= n / 1000.0 * self.size * self.th;
                }
            }
        }
        let end = apply(&trm, adv, self.rise);
        self.tm = mul(&[1.0, 0.0, 0.0, 1.0, adv, 0.0], &self.tm);
        if units.iter().all(|u| u.trim().is_empty()) {
            return;
        }
        if end.0 < start.0 {
            // text advancing to the left (mirrored matrix): painting order is right to left
            units.reverse();
        }
        let scale = (trm[2] * trm[2] + trm[3] * trm[3]).sqrt();
        self.out.push(Fragment {
            x0: start.0.min(end.0),
            x1: start.0.max(end.0),
            y: start.1,
            size: (self.size * scale).abs(),
            font: self.font.clone(),
            font_size: self.size,
            units,
            unmapped,
        });
    }

    fn run(&mut self, ops: &[lopdf::content::Operation]) {
        for op in ops {
            let f = |i: usize| op.operands.get(i).and_then(|o| o.as_float().ok()).unwrap_or(0.0);
            match op.operator.as_str() {
                "q" => self.stack.push(self.ctm),
                "Q" => {
                    if let Some(m) = self.stack.pop() {
                        self.ctm = m;
                    }
                }
                "cm" if op.operands.len() >= 6 => {
                    self.ctm = mul(&[f(0), f(1), f(2), f(3), f(4), f(5)], &self.ctm);
                }
                "BT" => {
                    self.tm = IDENT;
                    self.tlm = IDENT;
                }
                "Tm" if op.operands.len() >= 6 => {
                    self.tm = [f(0), f(1), f(2), f(3), f(4), f(5)];
                    self.tlm = self.tm;
                }
                "Td" if op.operands.len() >= 2 => self.td(f(0), f(1)),
                "TD" if op.operands.len() >= 2 => {
                    self.tl = -f(1);
                    self.td(f(0), f(1));
                }
                "T*" => self.td(0.0, -self.tl),
                "Tc" if !op.operands.is_empty() => self.tc = f(0),
                "Tw" if !op.operands.is_empty() => self.tw = f(0),
                "Tz" if !op.operands.is_empty() => self.th = f(0) / 100.0,
                "TL" if !op.operands.is_empty() => self.tl = f(0),
                "Ts" if !op.operands.is_empty() => self.rise = f(0),
                "Tf" if op.operands.len() >= 2 => {
                    self.font = op.operands[0].as_name().map(|n| String::from_utf8_lossy(n).to_string()).unwrap_or_default();
                    self.size = op.operands[1].as_float().unwrap_or(self.size);
                }
                "Tj" => {
                    if let Some(b) = op.operands.first().and_then(|v| v.as_str().ok()) {
                        self.show(&[Part::Str(b)]);
                    }
                }
                "'" => {
                    self.td(0.0, -self.tl);
                    if let Some(b) = op.operands.first().and_then(|v| v.as_str().ok()) {
                        self.show(&[Part::Str(b)]);
                    }
                }
                "\"" if op.operands.len() >= 3 => {
                    self.tw = f(0);
                    self.tc = f(1);
                    self.td(0.0, -self.tl);
                    if let Ok(b) = op.operands[2].as_str() {
                        self.show(&[Part::Str(b)]);
                    }
                }
                "TJ" => {
                    if let Some(arr) = op.operands.first().and_then(|v| v.as_array().ok()) {
                        let parts: Vec<Part> = arr
                            .iter()
                            .filter_map(|o| match o {
                                lopdf::Object::String(b, _) => Some(Part::Str(b.as_slice())),
                                o => o.as_float().ok().map(Part::Adj),
                            })
                            .collect();
                        self.show(&parts);
                    }
                }
                _ => {}
            }
        }
    }
}

/// Text fragments of a page's content stream (one per text-showing operator), with positions
/// in page space and glyph units in painting order.
pub(crate) fn page_fragments(doc: &Document, page_id: lopdf::ObjectId) -> anyhow::Result<Vec<Fragment>> {
    let raw = doc.get_page_content(page_id)?;
    let content = Content::decode(&raw)?;
    let fonts = build_font_table(doc, page_id);
    let mut w = TextWalker::new(&fonts);
    w.run(&content.operations);
    Ok(w.out)
}

/// Lines of a page in logical reading order.
pub(crate) fn page_lines(doc: &Document, page: u32) -> anyhow::Result<Vec<Line>> {
    let page_id = get_page_id(doc, page)?;
    Ok(assemble_lines(&page_fragments(doc, page_id)?))
}

/// Text of a page as lines (logical order); used by `auto-outline`.
pub(crate) fn extract_page_text_runs(doc: &Document, page: u32) -> anyhow::Result<Vec<TextRun>> {
    Ok(page_lines(doc, page)?
        .into_iter()
        // glyphs without a Unicode mapping are useless in titles
        .map(|mut l| {
            l.text = l.text.replace(crate::cmd::fontmap::UNMAPPED, "").trim().to_string();
            l
        })
        .filter(|l| !l.text.is_empty())
        .map(|l| TextRun {
            x: l.x,
            y: l.y,
            font_name: l.fonts.first().cloned().unwrap_or_default(),
            font_size: if l.size > 0.0 { l.size } else { l.font_size },
            text: l.text,
        })
        .collect())
}

fn fmt_size(v: f32) -> String {
    let r = (v * 100.0).round() / 100.0;
    if (r - r.round()).abs() < 1e-6 { format!("{}", r.round() as i64) } else { format!("{r}") }
}

pub fn text_info(
    input: PathBuf,
    page: u32,
    all_pages: bool,
    password: &Option<String>,
) -> anyhow::Result<()> {
    let doc = crate::util::load_document(&input, password)?;
    let pages_to_run: Vec<u32> = if all_pages {
        let mut ps: Vec<u32> = doc.get_pages().keys().cloned().collect();
        ps.sort();
        ps
    } else {
        vec![page]
    };
    for cur_page in pages_to_run {
        println!("{}", tr!("\n====== Page {} ======", cur_page));
        let page_id = get_page_id(&doc, cur_page)?;
        let fonts = build_font_table(&doc, page_id);
        let lines = assemble_lines(&page_fragments(&doc, page_id)?);
        let mut unmapped_fonts: Vec<(String, usize)> = Vec::new();
        for line in &lines {
            let eff = if (line.size - line.font_size).abs() > 0.05 {
                format!(" (≈{}pt)", fmt_size(line.size))
            } else {
                String::new()
            };
            let dir = if line.rtl { " [RTL]" } else { "" };
            println!(
                "  ({:.1},{:.1}) /{} {}pt{}{}  \"{}\"",
                line.x,
                line.y,
                line.fonts.join("+/"),
                fmt_size(line.font_size),
                eff,
                dir,
                line.text
            );
            if line.unmapped > 0 {
                println!("{}", tr!("      [unmapped: {} glyph(s) shown as U+FFFD — no Unicode mapping in the font]", line.unmapped));
                for f in &line.fonts {
                    if let Some(e) = unmapped_fonts.iter_mut().find(|e| &e.0 == f) {
                        e.1 += line.unmapped;
                    } else {
                        unmapped_fonts.push((f.clone(), line.unmapped));
                    }
                }
            }
        }
        if !unmapped_fonts.is_empty() {
            let total: usize = unmapped_fonts.iter().map(|e| e.1).sum();
            println!("{}", tr!("  ⚠️  {} glyph(s) on this page have no Unicode mapping (shown as U+FFFD):", total));
            for (f, _) in &unmapped_fonts {
                let why = match fonts.get(f) {
                    Some(d) if !d.has_to_unicode && !d.fallback_used => tr!("the font has no /ToUnicode map and no usable glyph names"),
                    Some(_) => tr!("the font's /ToUnicode map (and embedded font data) do not cover these glyphs"),
                    None => tr!("font not found in the page resources"),
                };
                println!("      /{}: {}", f, why);
            }
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub fn inspect(
    input: PathBuf,
    page: u32,
    pages: Option<String>,
    all_pages: bool,
    show_annots: bool,
    show_resources: bool,
    show_raw: bool,
    show_text: bool,
    password: &Option<String>,
) -> anyhow::Result<()> {
    let doc = crate::util::load_document(&input, password)?;
    let pages_to_run = crate::util::select_pages(&doc, page, &pages, all_pages)?;
    for cur_page in &pages_to_run {
        let page_id = get_page_id(&doc, *cur_page)?;
        let page_dict = doc.get_object(page_id)?.as_dict()?;
        let show_all = !show_annots && !show_resources && !show_raw && !show_text;

        println!("\n========================================================");
        println!("{}", tr!("          PDF page audit report (page {})", cur_page));
        println!("========================================================");

        if show_all || show_raw {
            let raw = doc.get_page_content(page_id)?;
            println!("{}", tr!("\n[1. Raw data summary]"));
            println!("{}", tr!("  - Content stream size: {} bytes", raw.len()));
            println!("{}", tr!(
                "  - Contents reference: {:?}",
                page_dict
                    .get(b"Contents")
                    .map(|c| format!("{:?}", c))
                    .unwrap_or_else(|_| tr!("embedded directly"))
            ));
        }

        if show_all || show_text {
            println!("{}", tr!("\n[2. Text and positions]"));
            for frag in page_fragments(&doc, page_id)? {
                let txt = crate::text_order::fragment_text(&frag.units);
                let txt = txt.trim();
                if !txt.is_empty() {
                    println!("  - \"{}\" ----> ({:.2}, {:.2})", txt, frag.x0, frag.y);
                }
            }
        }

        if show_all || show_annots {
            println!("{}", tr!("\n[3. Annotation text]"));
            if let Ok(arr) = page_dict.get(b"Annots").and_then(|o| o.as_array()) {
                for (i, obj) in arr.iter().enumerate() {
                    if let Ok(id) = obj.as_reference()
                        && let Ok(d) = doc.get_object(id)?.as_dict()
                    {
                        let sub = d.get(b"Subtype").and_then(|s| s.as_name()).unwrap_or(b"?");
                        let decoded_ct = if let Ok(ct_obj) = d.get(b"Contents") {
                            lopdf::decode_text_string(ct_obj).unwrap_or_else(|_| {
                                String::from_utf8_lossy(ct_obj.as_str().unwrap_or(b"")).to_string()
                            })
                        } else {
                            String::new()
                        };
                        println!(
                            "  [#{} /{}] {}",
                            i + 1,
                            String::from_utf8_lossy(sub),
                            decoded_ct
                        );
                    }
                }
            } else {
                println!("{}", tr!("  No annotations."));
            }
        }

        if show_all || show_resources {
            println!("{}", tr!("\n[4. Resource integrity check]"));
            if let Ok(res) = resolve_resources(&doc, page_id) {
                let raw = doc.get_page_content(page_id)?;
                let content = Content::decode(&raw)?;
                let mut used: std::collections::HashSet<String> = Default::default();
                for op in &content.operations {
                    if op.operator == "Tf"
                        && let Some(n) = op.operands.first().and_then(|o| o.as_name().ok())
                    {
                        used.insert(String::from_utf8_lossy(n).to_string());
                    }
                }
                let defined = res.get(b"Font").and_then(|f| f.as_dict()).ok();
                for font in &used {
                    match defined {
                        Some(d) if d.has(font.as_bytes()) => println!("{}", tr!("  ✅ Font /{} OK.", font)),
                        Some(_) => println!("{}", tr!("  ❌ Font /{} is not defined in the resource dictionary!", font)),
                        None => println!("{}", tr!("  ❌ No font resources, but the content stream uses /{}.", font)),
                    }
                }
            }
        }
        println!("========================================================");
    }
    Ok(())
}

fn get_page_id(doc: &Document, page: u32) -> anyhow::Result<lopdf::ObjectId> {
    doc.get_pages()
        .get(&page)
        .cloned()
        .ok_or_else(|| anyhow::anyhow!("{}", tr!("page {} is out of range", page)))
}
