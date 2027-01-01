//! Font decoding for text extraction (Android-port fix F6).
//!
//! Maps the character codes of a text string to Unicode, with, in this order:
//! 1. the font's `/ToUnicode` CMap;
//! 2. for codes the ToUnicode map does not cover (or fonts without one):
//!    * composite (Type0) fonts with an embedded TrueType program (`/FontFile2`):
//!      CID → GID (`/CIDToGIDMap`) → Unicode, from the font's own `cmap` table (inverted) and
//!      its `post` table glyph names (`uni0627`, `uni0627.fina`, `u1EE00` …);
//!    * simple fonts: glyph names from `/Encoding /Differences` (`uniXXXX`, `uXXXX`, single
//!      letters, digits and common punctuation names);
//! 3. codes that still have no mapping become U+FFFD and are counted, so reports can say how many
//!    glyphs could not be mapped instead of printing "?".
//!
//! It also knows the glyph widths (`/Widths`, `/W`, `/DW`) so text positions can advance.

use crate::util::DecodedContent;
use lopdf::{Dictionary, Document, Object};
use std::collections::HashMap;

pub(crate) const UNMAPPED: char = '\u{FFFD}';

fn deref<'a>(doc: &'a Document, o: &'a Object) -> &'a Object {
    match o {
        Object::Reference(id) => doc.get_object(*id).unwrap_or(o),
        _ => o,
    }
}

fn num(o: &Object) -> f32 {
    match o {
        Object::Integer(i) => *i as f32,
        Object::Real(r) => *r,
        _ => 0.0,
    }
}

/// How a font's codes map to Unicode and how wide its glyphs are.
#[derive(Clone, Debug, Default)]
pub(crate) struct FontDecoder {
    /// code → Unicode (ToUnicode first, then the fallbacks).
    pub map: HashMap<u16, String>,
    pub has_to_unicode: bool,
    /// Some(true): 2-byte codes (Type0 with Identity/UCS-2 encodings); Some(false): 1-byte codes
    /// (simple fonts); None: unknown (decided per string by the mapping error rate).
    pub two_byte: Option<bool>,
    widths: HashMap<u16, f32>,
    default_width: f32,
    /// Extra mappings came from the embedded font program or glyph names.
    pub fallback_used: bool,
}

/// One decoded string.
#[derive(Clone, Debug, Default)]
pub(crate) struct Decoded {
    /// One entry per glyph, in painting order.
    pub units: Vec<String>,
    /// Sum of the glyph widths in text space units (/1000 em).
    pub width: f32,
    /// Number of glyphs.
    pub glyphs: usize,
    /// Single-byte code 32 count (word spacing applies to them).
    pub spaces: usize,
    /// Glyphs without a Unicode mapping.
    pub unmapped: usize,
}

impl FontDecoder {
    /// Decoder from a bare ToUnicode map (used where no font dictionary is at hand).
    pub fn from_cmap(map: Option<&HashMap<u16, String>>) -> Self {
        FontDecoder {
            map: map.cloned().unwrap_or_default(),
            has_to_unicode: map.is_some(),
            two_byte: None,
            widths: HashMap::new(),
            default_width: 500.0,
            fallback_used: false,
        }
    }

    pub fn from_font(doc: &Document, font: &Dictionary) -> Self {
        let mut d = FontDecoder { default_width: 500.0, ..Default::default() };
        if let Ok(tu) = font.get(b"ToUnicode")
            && let Object::Stream(s) = deref(doc, tu)
            && let Ok(data) = s.decompressed_content_or_raw()
        {
            d.map = crate::cmd::text::parse_to_unicode(&data);
            d.has_to_unicode = !d.map.is_empty();
        }
        let subtype = font.get(b"Subtype").ok().and_then(|s| s.as_name().ok()).unwrap_or(b"");
        if subtype == b"Type0" {
            let enc = font.get(b"Encoding").ok().map(|e| deref(doc, e));
            let enc_name = enc.and_then(|e| e.as_name().ok()).map(|n| String::from_utf8_lossy(n).to_string());
            d.two_byte = match enc_name.as_deref() {
                Some(n) if n.starts_with("Identity") || n.contains("UCS2") || n.contains("UTF16") => Some(true),
                Some(_) => None,
                None => Some(true), // embedded CMap stream: almost always 2-byte
            };
            let desc = font
                .get(b"DescendantFonts")
                .ok()
                .map(|o| deref(doc, o))
                .and_then(|o| o.as_array().ok())
                .and_then(|a| a.first())
                .map(|o| deref(doc, o))
                .and_then(|o| o.as_dict().ok());
            if let Some(cid) = desc {
                d.default_width = cid.get(b"DW").map(|o| num(deref(doc, o))).unwrap_or(1000.0);
                if let Ok(w) = cid.get(b"W")
                    && let Ok(arr) = deref(doc, w).as_array()
                {
                    parse_w_array(doc, arr, &mut d.widths);
                }
                if d.two_byte == Some(true) {
                    d.add_embedded_truetype(doc, cid);
                }
            }
        } else {
            d.two_byte = Some(false);
            let first = font.get(b"FirstChar").map(|o| num(deref(doc, o)) as i64).unwrap_or(0);
            let scale = if subtype == b"Type3" {
                font.get(b"FontMatrix")
                    .ok()
                    .and_then(|m| deref(doc, m).as_array().ok())
                    .and_then(|a| a.first())
                    .map(|o| num(deref(doc, o)) * 1000.0)
                    .unwrap_or(1.0)
            } else {
                1.0
            };
            if let Ok(w) = font.get(b"Widths")
                && let Ok(arr) = deref(doc, w).as_array()
            {
                for (i, o) in arr.iter().enumerate() {
                    let code = first + i as i64;
                    if (0..=255).contains(&code) {
                        d.widths.insert(code as u16, num(deref(doc, o)) * scale);
                    }
                }
            }
            if let Ok(fd) = font.get(b"FontDescriptor")
                && let Ok(fd) = deref(doc, fd).as_dict()
                && let Ok(mw) = fd.get(b"MissingWidth")
            {
                d.default_width = num(deref(doc, mw));
            }
            if let Ok(enc) = font.get(b"Encoding")
                && let Ok(enc) = deref(doc, enc).as_dict()
                && let Ok(diff) = enc.get(b"Differences")
                && let Ok(arr) = deref(doc, diff).as_array()
            {
                let mut code = 0i64;
                for o in arr {
                    match deref(doc, o) {
                        Object::Integer(i) => code = *i,
                        Object::Name(n) => {
                            if (0..=255).contains(&code)
                                && !d.map.contains_key(&(code as u16))
                                && let Some(u) = glyph_name_to_unicode(&String::from_utf8_lossy(n))
                            {
                                d.map.insert(code as u16, u);
                                d.fallback_used = true;
                            }
                            code += 1;
                        }
                        _ => {}
                    }
                }
            }
        }
        d
    }

    /// Fill codes missing from ToUnicode from an embedded TrueType program (CID fonts).
    fn add_embedded_truetype(&mut self, doc: &Document, cid_font: &Dictionary) {
        let Some(fd) = cid_font.get(b"FontDescriptor").ok().map(|o| deref(doc, o)).and_then(|o| o.as_dict().ok()) else {
            return;
        };
        let Some(Object::Stream(ff)) = fd.get(b"FontFile2").ok().map(|o| deref(doc, o)) else {
            return;
        };
        let Ok(data) = ff.decompressed_content_or_raw() else { return };
        let gid_to_uni = truetype_gid_to_unicode(&data);
        if gid_to_uni.is_empty() {
            return;
        }
        // CID → GID
        let cid_to_gid: Option<Vec<u8>> = match cid_font.get(b"CIDToGIDMap").ok().map(|o| deref(doc, o)) {
            Some(Object::Stream(s)) => s.decompressed_content_or_raw().ok(),
            _ => None, // Identity (or absent) → CID = GID
        };
        let max_cid: u32 = match &cid_to_gid {
            Some(m) => (m.len() / 2) as u32,
            None => 0x10000,
        };
        let lookup = |cid: u32| -> u16 {
            match &cid_to_gid {
                Some(m) => {
                    let i = cid as usize * 2;
                    if i + 1 < m.len() { ((m[i] as u16) << 8) | m[i + 1] as u16 } else { 0 }
                }
                None => cid as u16,
            }
        };
        if cid_to_gid.is_none() {
            for (gid, s) in &gid_to_uni {
                if !self.map.contains_key(gid) {
                    self.map.insert(*gid, s.clone());
                    self.fallback_used = true;
                }
            }
        } else {
            for cid in 0..max_cid {
                let gid = lookup(cid);
                if gid != 0
                    && let Some(s) = gid_to_uni.get(&gid)
                    && !self.map.contains_key(&(cid as u16))
                {
                    self.map.insert(cid as u16, s.clone());
                    self.fallback_used = true;
                }
            }
        }
    }

    pub fn width_of(&self, code: u16) -> f32 {
        self.widths.get(&code).copied().unwrap_or(self.default_width)
    }

    /// Decode a string operand into glyph units.
    pub fn decode(&self, bytes: &[u8]) -> Decoded {
        if self.map.is_empty() {
            // No mapping at all: original fallback (ASCII / UTF-8 / GBK / printable bytes).
            let text = crate::cmd::text::decode_fallback(bytes);
            let mut d = Decoded::default();
            for &b in bytes {
                d.width += self.width_of(b as u16) / 1000.0;
                if b == 32 && self.two_byte != Some(true) {
                    d.spaces += 1;
                }
            }
            d.glyphs = if self.two_byte == Some(true) { bytes.len().div_ceil(2) } else { bytes.len() };
            d.units = text.chars().map(|c| c.to_string()).collect();
            return d;
        }
        match self.two_byte {
            Some(true) => self.decode_codes(bytes, true),
            Some(false) => self.decode_codes(bytes, false),
            None => {
                let d2 = self.decode_codes(bytes, true);
                let d1 = self.decode_codes(bytes, false);
                let r2 = d2.unmapped as f32 / d2.glyphs.max(1) as f32;
                let r1 = d1.unmapped as f32 / d1.glyphs.max(1) as f32;
                if r2 > 0.8 && r1 > 0.8 {
                    let text = crate::cmd::text::decode_fallback(bytes);
                    let mut d = d1;
                    d.units = text.chars().map(|c| c.to_string()).collect();
                    d.unmapped = 0;
                    return d;
                }
                if r2 <= r1 { d2 } else { d1 }
            }
        }
    }

    fn decode_codes(&self, bytes: &[u8], two: bool) -> Decoded {
        let mut d = Decoded::default();
        let codes: Vec<u16> = if two {
            bytes.chunks(2).map(|c| if c.len() == 2 { ((c[0] as u16) << 8) | c[1] as u16 } else { c[0] as u16 }).collect()
        } else {
            bytes.iter().map(|b| *b as u16).collect()
        };
        for code in codes {
            d.glyphs += 1;
            d.width += self.width_of(code) / 1000.0;
            if !two && code == 32 {
                d.spaces += 1;
            }
            match self.map.get(&code) {
                Some(s) => d.units.push(s.clone()),
                None if !two && !self.has_to_unicode && (32..=126).contains(&code) => {
                    d.units.push((code as u8 as char).to_string())
                }
                None => {
                    d.units.push(UNMAPPED.to_string());
                    d.unmapped += 1;
                }
            }
        }
        d
    }
}

fn parse_w_array(doc: &Document, arr: &[Object], out: &mut HashMap<u16, f32>) {
    let mut i = 0;
    while i < arr.len() {
        let first = num(deref(doc, &arr[i])) as i64;
        match arr.get(i + 1).map(|o| deref(doc, o)) {
            Some(Object::Array(ws)) => {
                for (k, w) in ws.iter().enumerate() {
                    let c = first + k as i64;
                    if (0..=0xFFFF).contains(&c) {
                        out.insert(c as u16, num(deref(doc, w)));
                    }
                }
                i += 2;
            }
            Some(last) => {
                let last = num(last) as i64;
                let w = arr.get(i + 2).map(|o| num(deref(doc, o))).unwrap_or(0.0);
                if last >= first && last - first <= 0xFFFF {
                    for c in first..=last {
                        if (0..=0xFFFF).contains(&c) {
                            out.insert(c as u16, w);
                        }
                    }
                }
                i += 3;
            }
            None => break,
        }
    }
}

/// Unicode text for a glyph name (`uni0627`, `uni06440627`, `u1EE00`, `a`, `zero`, `parenleft`,
/// with any `.suffix` such as `.fina`/`.init` stripped).
pub(crate) fn glyph_name_to_unicode(name: &str) -> Option<String> {
    let base = name.split('.').next().unwrap_or(name);
    let base = base.split('_').next().unwrap_or(base);
    if let Some(hex) = base.strip_prefix("uni")
        && !hex.is_empty()
        && hex.len() % 4 == 0
        && hex.chars().all(|c| c.is_ascii_hexdigit())
    {
        let cps: Vec<u16> = (0..hex.len()).step_by(4).filter_map(|i| u16::from_str_radix(&hex[i..i + 4], 16).ok()).collect();
        return String::from_utf16(&cps).ok().filter(|s| !s.is_empty());
    }
    if let Some(hex) = base.strip_prefix('u')
        && (4..=6).contains(&hex.len())
        && hex.chars().all(|c| c.is_ascii_hexdigit())
    {
        return u32::from_str_radix(hex, 16).ok().and_then(char::from_u32).map(|c| c.to_string());
    }
    if base.len() == 1 && base.chars().all(|c| c.is_ascii_alphabetic()) {
        return Some(base.to_string());
    }
    let s = match base {
        "space" => " ",
        "zero" => "0",
        "one" => "1",
        "two" => "2",
        "three" => "3",
        "four" => "4",
        "five" => "5",
        "six" => "6",
        "seven" => "7",
        "eight" => "8",
        "nine" => "9",
        "period" => ".",
        "comma" => ",",
        "colon" => ":",
        "semicolon" => ";",
        "hyphen" | "minus" => "-",
        "parenleft" => "(",
        "parenright" => ")",
        "bracketleft" => "[",
        "bracketright" => "]",
        "braceleft" => "{",
        "braceright" => "}",
        "slash" => "/",
        "exclam" => "!",
        "question" => "?",
        "quotedbl" => "\"",
        "quotesingle" => "'",
        "percent" => "%",
        "guillemotleft" | "guillemetleft" => "«",
        "guillemotright" | "guillemetright" => "»",
        _ => return None,
    };
    Some(s.to_string())
}

fn be16(d: &[u8], o: usize) -> Option<u16> {
    Some(((*d.get(o)? as u16) << 8) | *d.get(o + 1)? as u16)
}
fn be32(d: &[u8], o: usize) -> Option<u32> {
    Some(((be16(d, o)? as u32) << 16) | be16(d, o + 2)? as u32)
}

fn tt_table<'a>(data: &'a [u8], tag: &[u8; 4]) -> Option<&'a [u8]> {
    let n = be16(data, 4)? as usize;
    for i in 0..n {
        let rec = 12 + i * 16;
        if data.get(rec..rec + 4)? == tag {
            let off = be32(data, rec + 8)? as usize;
            let len = be32(data, rec + 12)? as usize;
            return data.get(off..off.checked_add(len)?);
        }
    }
    None
}

/// GID → Unicode from an embedded TrueType font: inverted `cmap` (format 4 / 12, Unicode or
/// Windows-Unicode subtables) and `post` format 2 glyph names.
pub(crate) fn truetype_gid_to_unicode(data: &[u8]) -> HashMap<u16, String> {
    let mut out: HashMap<u16, String> = HashMap::new();
    if let Some(post) = tt_table(data, b"post") {
        post_names(post, &mut out);
    }
    if let Some(cmap) = tt_table(data, b"cmap") {
        let mut inv: HashMap<u16, u32> = HashMap::new();
        cmap_inverse(cmap, &mut inv);
        for (gid, cp) in inv {
            if let Some(c) = char::from_u32(cp) {
                // a direct cmap entry beats a glyph name
                out.insert(gid, c.to_string());
            }
        }
    }
    out.remove(&0);
    out
}

fn cmap_inverse(cmap: &[u8], inv: &mut HashMap<u16, u32>) -> Option<()> {
    let n = be16(cmap, 2)? as usize;
    let mut subtables = vec![];
    for i in 0..n {
        let rec = 4 + i * 8;
        let (pid, eid, off) = (be16(cmap, rec)?, be16(cmap, rec + 2)?, be32(cmap, rec + 4)? as usize);
        if pid == 0 || (pid == 3 && (eid == 1 || eid == 10)) {
            subtables.push(off);
        }
    }
    for off in subtables {
        let st = cmap.get(off..)?;
        match be16(st, 0)? {
            4 => {
                let seg2 = be16(st, 6)? as usize;
                let ends = 14;
                let starts = ends + seg2 + 2;
                let deltas = starts + seg2;
                let ranges = deltas + seg2;
                for s in 0..seg2 / 2 {
                    let end = be16(st, ends + s * 2)? as u32;
                    let start = be16(st, starts + s * 2)? as u32;
                    let delta = be16(st, deltas + s * 2)?;
                    let ro = be16(st, ranges + s * 2)? as usize;
                    if start > end || start == 0xFFFF {
                        continue;
                    }
                    for c in start..=end {
                        let gid = if ro == 0 {
                            (c as u16).wrapping_add(delta)
                        } else {
                            let addr = ranges + s * 2 + ro + 2 * (c - start) as usize;
                            let g = be16(st, addr).unwrap_or(0);
                            if g == 0 { 0 } else { g.wrapping_add(delta) }
                        };
                        if gid != 0 {
                            // prefer the smallest code point (base letter over presentation form)
                            let e = inv.entry(gid).or_insert(c);
                            if c < *e {
                                *e = c;
                            }
                        }
                    }
                }
            }
            12 => {
                let ngroups = be32(st, 12)? as usize;
                for g in 0..ngroups.min(100_000) {
                    let rec = 16 + g * 12;
                    let (sc, ec, sg) = (be32(st, rec)?, be32(st, rec + 4)?, be32(st, rec + 8)?);
                    if ec < sc || ec - sc > 0x10FFFF {
                        continue;
                    }
                    for c in sc..=ec {
                        let gid = sg + (c - sc);
                        if gid > 0 && gid <= 0xFFFF {
                            let e = inv.entry(gid as u16).or_insert(c);
                            if c < *e {
                                *e = c;
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }
    Some(())
}

fn post_names(post: &[u8], out: &mut HashMap<u16, String>) -> Option<()> {
    if be32(post, 0)? != 0x0002_0000 {
        return None;
    }
    let n = be16(post, 32)? as usize;
    let idx_start = 34;
    let mut names: Vec<String> = Vec::new();
    let mut p = idx_start + 2 * n;
    while p < post.len() {
        let len = post[p] as usize;
        let s = post.get(p + 1..p + 1 + len)?;
        names.push(String::from_utf8_lossy(s).to_string());
        p += 1 + len;
    }
    for gid in 0..n {
        let ni = be16(post, idx_start + 2 * gid)? as usize;
        if ni >= 258
            && let Some(name) = names.get(ni - 258)
            && let Some(u) = glyph_name_to_unicode(name)
        {
            out.insert(gid as u16, u);
        }
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glyph_names() {
        assert_eq!(glyph_name_to_unicode("uni0627").as_deref(), Some("ا"));
        assert_eq!(glyph_name_to_unicode("uni06CC.fina").as_deref(), Some("ی"));
        assert_eq!(glyph_name_to_unicode("uni06440627").as_deref(), Some("لا"));
        assert_eq!(glyph_name_to_unicode("u1EE00").as_deref(), Some("\u{1EE00}"));
        assert_eq!(glyph_name_to_unicode("parenleft").as_deref(), Some("("));
        assert_eq!(glyph_name_to_unicode("afii57409"), None);
    }
}
