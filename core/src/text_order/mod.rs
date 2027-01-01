//! Logical reading order for text extracted from PDF content streams (Android-port fix F6).
//!
//! A PDF paints the glyphs of one string (`Tj`/`TJ`) from left to right. Arabic-script (Persian,
//! Arabic, Urdu …) and Hebrew text is therefore stored in *visual* order: decoding the glyphs one by
//! one yields the words reversed ("یتخرد رادومن" instead of "نمودار درختی"). This module turns such
//! visual-order glyph sequences back into logical (reading/typing) order:
//!
//! * [`visual_to_logical`] — reverses right-to-left runs while keeping numbers and Latin runs
//!   left-to-right, re-attaches combining marks, fixes mirrored brackets and normalizes Arabic
//!   presentation forms (U+FB50–U+FDFF, U+FE70–U+FEFE) to base letters (NFKC on those ranges).
//! * [`assemble_lines`] — merges fragments that sit on the same baseline into one line (right to
//!   left for right-to-left lines) before the reordering, so a line split over several operators
//!   comes out as one logical line.
//!
//! Text that contains no right-to-left characters is returned unchanged (apart from the
//! presentation-form normalization, which only touches Arabic presentation forms).

mod forms;

use forms::ARABIC_FORMS;

/// Bidirectional type of a glyph unit (a small subset of the Unicode Bidi classes).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum T {
    /// Strong right-to-left (Hebrew, Arabic letters, Arabic presentation forms).
    R,
    /// Strong left-to-right (Latin, Greek, Cyrillic, CJK …).
    L,
    /// Digit (European 0-9, Arabic-Indic and Extended Arabic-Indic digits).
    EN,
    /// Number separator (. , : / + - and the Arabic decimal/thousands separators).
    CS,
    /// Number terminator (% ‰ ٪ $ € ° #).
    ET,
    /// Whitespace.
    WS,
    /// Other neutral (punctuation, brackets, symbols, ZWNJ/ZWJ).
    ON,
    /// Non-spacing (combining) mark.
    NSM,
}

fn char_type(c: char) -> T {
    let u = c as u32;
    match u {
        0x30..=0x39 | 0x660..=0x669 | 0x6F0..=0x6F9 => T::EN,
        0x2B | 0x2C | 0x2D | 0x2E | 0x2F | 0x3A | 0x60C | 0x66B | 0x66C | 0x2212 => T::CS,
        0x25 | 0x24 | 0x23 | 0xB0 | 0x66A | 0x2030 | 0x20AC | 0xA3 | 0xA5 => T::ET,
        0x200C | 0x200D | 0xFEFF => T::ON,
        0x200E => T::L,
        0x200F => T::R,
        0x0591..=0x05BD | 0x05BF | 0x05C1..=0x05C2 | 0x05C4..=0x05C5 | 0x05C7 => T::NSM,
        0x0610..=0x061A | 0x064B..=0x065F | 0x0670 | 0x06D6..=0x06DC | 0x06DF..=0x06E4 | 0x06E7..=0x06E8
        | 0x06EA..=0x06ED | 0x08D3..=0x08FF | 0xFE70..=0xFE7F => T::NSM,
        0x0300..=0x036F | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF | 0x20D0..=0x20FF | 0xFE20..=0xFE2F => T::NSM,
        0x0590..=0x08FF | 0xFB1D..=0xFDFF | 0xFE70..=0xFEFE | 0x10800..=0x10FFF | 0x1E800..=0x1EFFF => T::R,
        _ if c.is_whitespace() => T::WS,
        _ if c.is_alphabetic() => T::L,
        _ => T::ON,
    }
}

fn unit_type(s: &str) -> T {
    let mut first = None;
    for c in s.chars() {
        let t = char_type(c);
        if t != T::NSM {
            return t;
        }
        first.get_or_insert(t);
    }
    first.unwrap_or(T::ON)
}

/// True when `c` is a right-to-left letter (Hebrew, Arabic script, presentation forms).
pub fn is_rtl_char(c: char) -> bool {
    char_type(c) == T::R
}

/// True when the text contains at least one right-to-left letter.
pub fn has_rtl(s: &str) -> bool {
    s.chars().any(is_rtl_char)
}

/// More right-to-left letters than left-to-right ones.
pub fn is_predominantly_rtl(s: &str) -> bool {
    let (mut r, mut l) = (0usize, 0usize);
    for c in s.chars() {
        match char_type(c) {
            T::R => r += 1,
            T::L => l += 1,
            _ => {}
        }
    }
    r > 0 && r >= l
}

fn form_entry(c: char) -> Option<&'static (u32, &'static str, u8)> {
    let u = c as u32;
    if !((0xFB50..=0xFDFF).contains(&u) || (0xFE70..=0xFEFE).contains(&u)) {
        return None;
    }
    ARABIC_FORMS.binary_search_by_key(&u, |e| e.0).ok().map(|i| &ARABIC_FORMS[i])
}

/// NFKC-normalize Arabic presentation forms (U+FB50–U+FDFF, U+FE70–U+FEFE) to base letters.
/// Everything else (including ة and Persian letters) is left as it is.
pub fn normalize_forms(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match form_entry(c) {
            Some(e) => out.push_str(e.1),
            None => out.push(c),
        }
    }
    out
}

/// Vote on whether a glyph sequence that contains Arabic presentation forms is stored in
/// logical order (positive) or visual order (negative), from the positional forms at word edges:
/// in logical order a word starts with an initial/isolated form and ends with a final/isolated one.
fn logical_order_vote(units: &[String]) -> i32 {
    let forms: Vec<Option<u8>> = units
        .iter()
        .map(|u| {
            let c = u.chars().next()?;
            let e = form_entry(c)?;
            let base = e.1.chars().next()?;
            if char_type(base) == T::NSM { None } else { Some(e.2) }
        })
        .collect();
    let mut vote = 0;
    let mut i = 0;
    while i < units.len() {
        if unit_type(&units[i]) != T::R {
            i += 1;
            continue;
        }
        let start = i;
        while i < units.len() && matches!(unit_type(&units[i]), T::R | T::NSM) {
            i += 1;
        }
        let word: Vec<u8> = forms[start..i].iter().flatten().copied().collect();
        if word.len() >= 2 {
            let (first, last) = (word[0], word[word.len() - 1]);
            // 1 isolated, 2 final, 3 initial, 4 medial
            if first == 3 || last == 2 {
                vote += 1;
            }
            if first == 2 || last == 3 {
                vote -= 1;
            }
        }
    }
    vote
}

/// Group glyph units into clusters: a combining mark stays with the glyph before it.
fn clusters(units: &[String]) -> Vec<(T, String)> {
    let mut out: Vec<(T, String)> = Vec::with_capacity(units.len());
    for u in units {
        if u.is_empty() {
            continue;
        }
        let t = unit_type(u);
        if t == T::NSM
            && let Some(last) = out.last_mut()
        {
            last.1.push_str(u);
            continue;
        }
        out.push((t, u.clone()));
    }
    // W5: a number terminator next to a digit belongs to the number
    let n = out.len();
    for i in 0..n {
        if out[i].0 == T::ET {
            let near_digit = (i > 0 && out[i - 1].0 == T::EN) || (i + 1 < n && out[i + 1].0 == T::EN);
            out[i].0 = if near_digit { T::EN } else { T::ON };
        }
    }
    out
}

fn is_neutral(t: T) -> bool {
    matches!(t, T::WS | T::ON | T::CS | T::NSM | T::ET)
}

/// Reorder visual-order clusters of a right-to-left paragraph into logical order.
/// Maximal left-to-right runs (Latin words with the neutrals between them, numbers with their
/// separators) keep their internal order; everything else is reversed. The operation is its own
/// inverse, so it also converts a logical-order sequence into visual order.
fn reorder_rtl(items: &[(T, String)]) -> Vec<(T, String)> {
    let n = items.len();
    let mut segments: Vec<std::ops::Range<usize>> = Vec::new();
    let mut i = 0;
    while i < n {
        let t = items[i].0;
        if t == T::L || t == T::EN {
            let mut has_l = t == T::L;
            let mut end = i;
            let mut j = i + 1;
            loop {
                if j < n && matches!(items[j].0, T::L | T::EN) {
                    has_l |= items[j].0 == T::L;
                    end = j;
                    j += 1;
                    continue;
                }
                let mut k = j;
                while k < n && is_neutral(items[k].0) {
                    k += 1;
                }
                if k > j && k < n && matches!(items[k].0, T::L | T::EN) {
                    let join = if has_l || items[k].0 == T::L {
                        true
                    } else {
                        // digit … digit: only through one number separator ("12:30", "3.5", "1,234")
                        k - j == 1 && items[j].0 == T::CS
                    };
                    if join {
                        has_l |= items[k].0 == T::L;
                        end = k;
                        j = k + 1;
                        continue;
                    }
                }
                break;
            }
            segments.push(i..end + 1);
            i = end + 1;
        } else {
            segments.push(i..i + 1);
            i += 1;
        }
    }
    segments.iter().rev().flat_map(|r| items[r.clone()].iter().cloned()).collect()
}

/// Reorder visual-order clusters of a left-to-right paragraph: only the embedded right-to-left
/// stretches (from the first to the last right-to-left letter, with the neutrals and numbers
/// between them) are reordered.
fn reorder_ltr(items: &[(T, String)]) -> Vec<(T, String)> {
    let n = items.len();
    let mut out = Vec::with_capacity(n);
    let mut i = 0;
    while i < n {
        if items[i].0 != T::R {
            out.push(items[i].clone());
            i += 1;
            continue;
        }
        let mut end = i;
        let mut k = i + 1;
        while k < n {
            match items[k].0 {
                T::R => {
                    end = k;
                    k += 1;
                }
                T::L => break,
                _ => k += 1,
            }
        }
        let seg = reorder_rtl(&items[i..end + 1]);
        let s: String = seg.iter().map(|x| x.1.as_str()).collect();
        out.push((T::R, fix_mirroring(&s)));
        i = end + 1;
    }
    out
}

const PAIRS: &[(char, char)] = &[('(', ')'), ('[', ']'), ('{', '}'), ('«', '»'), ('‹', '›')];

fn goes_negative(s: &str, open: char, close: char) -> bool {
    let mut depth = 0i32;
    for c in s.chars() {
        if c == open {
            depth += 1;
        } else if c == close {
            depth -= 1;
            if depth < 0 {
                return true;
            }
        }
    }
    false
}

/// Brackets in right-to-left text: if the ToUnicode map reports the glyph *shape* (")" drawn
/// for a logical "("), the logical text ends up with closing brackets before opening ones.
/// Swap each bracket pair whose nesting only becomes valid when swapped.
pub fn fix_mirroring(s: &str) -> String {
    let mut cur = s.to_string();
    for &(o, c) in PAIRS {
        if !cur.contains(o) && !cur.contains(c) {
            continue;
        }
        if goes_negative(&cur, o, c) {
            let swapped: String = cur
                .chars()
                .map(|x| if x == o { c } else if x == c { o } else { x })
                .collect();
            if !goes_negative(&swapped, o, c) {
                cur = swapped;
            }
        }
    }
    cur
}

fn reorder_items(items: &[(T, String)]) -> (Vec<(T, String)>, bool) {
    let (mut r, mut l) = (0usize, 0usize);
    for it in items {
        match it.0 {
            T::R => r += 1,
            T::L => l += 1,
            _ => {}
        }
    }
    if r == 0 {
        return (items.to_vec(), false);
    }
    if r >= l { (reorder_rtl(items), true) } else { (reorder_ltr(items), false) }
}

/// Convert glyph units in visual (painting, left-to-right) order into logical text.
/// Each unit is the Unicode text of one glyph (a ligature glyph may map to several characters,
/// which stay in their mapped order).
pub fn visual_to_logical(units: &[String]) -> String {
    let items = clusters(units);
    let (ordered, rtl) = reorder_items(&items);
    let s: String = ordered.iter().map(|x| x.1.as_str()).collect();
    let s = if rtl { fix_mirroring(&s) } else { s };
    normalize_forms(&s)
}

/// Like [`visual_to_logical`], for one string: each `char` is one glyph unit.
pub fn visual_str_to_logical(s: &str) -> String {
    let units: Vec<String> = s.chars().map(|c| c.to_string()).collect();
    visual_to_logical(&units)
}

/// Bring one fragment into visual order: fragments whose presentation forms show that they are
/// already stored in logical order are converted (the reordering is its own inverse).
fn to_visual(units: &[String]) -> Vec<String> {
    if !units.iter().any(|u| u.chars().any(is_rtl_char)) || logical_order_vote(units) <= 0 {
        return units.to_vec();
    }
    let items = clusters(units);
    let (ordered, _) = reorder_items(&items);
    ordered.into_iter().map(|x| x.1).collect()
}

/// Logical text of one fragment (one text-showing operator) on its own.
pub fn fragment_text(units: &[String]) -> String {
    visual_to_logical(&to_visual(units))
}

/// A piece of text painted by one text-showing operator, in page coordinates.
#[derive(Clone, Debug)]
pub struct Fragment {
    /// Left edge (start of the first glyph).
    pub x0: f32,
    /// Right edge (estimated from the font's glyph widths).
    pub x1: f32,
    /// Baseline.
    pub y: f32,
    /// Effective font size (Tf size × text/CTM scale), used for tolerances.
    pub size: f32,
    /// Font resource name.
    pub font: String,
    /// Font size as given to `Tf`.
    pub font_size: f32,
    /// Glyph units in painting order (left to right).
    pub units: Vec<String>,
    /// Glyphs whose code has no Unicode mapping (shown as U+FFFD in `units`).
    pub unmapped: usize,
}

/// One line of text in logical order.
#[derive(Clone, Debug)]
pub struct Line {
    pub x: f32,
    pub y: f32,
    pub x1: f32,
    /// Largest `Tf` size in the line.
    pub font_size: f32,
    /// Largest effective size in the line.
    pub size: f32,
    pub fonts: Vec<String>,
    pub text: String,
    pub unmapped: usize,
    pub rtl: bool,
}

fn collapse_ws(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut prev_space = false;
    for c in s.chars() {
        if c.is_whitespace() {
            if !prev_space {
                out.push(' ');
            }
            prev_space = true;
        } else {
            out.push(c);
            prev_space = false;
        }
    }
    out.trim().to_string()
}

/// Merge fragments on the same baseline (same y within a tolerance) into lines, in reading order
/// (top to bottom; within a line the fragments are joined left to right in visual order and the
/// whole line is then converted to logical order, so right-to-left lines read right to left).
/// Fragments separated by a wide horizontal gap (columns) become separate lines.
pub fn assemble_lines(frags: &[Fragment]) -> Vec<Line> {
    let mut idx: Vec<usize> = (0..frags.len()).filter(|&i| !frags[i].units.is_empty()).collect();
    idx.sort_by(|&a, &b| frags[b].y.partial_cmp(&frags[a].y).unwrap_or(std::cmp::Ordering::Equal));
    let mut groups: Vec<Vec<usize>> = Vec::new();
    for i in idx {
        let f = &frags[i];
        if let Some(g) = groups.last_mut() {
            let g0 = &frags[g[0]];
            let tol = (0.4 * g0.size.min(f.size)).max(0.5);
            if (g0.y - f.y).abs() <= tol {
                g.push(i);
                continue;
            }
        }
        groups.push(vec![i]);
    }

    let mut lines = Vec::new();
    for mut g in groups {
        g.sort_by(|&a, &b| frags[a].x0.partial_cmp(&frags[b].x0).unwrap_or(std::cmp::Ordering::Equal));
        // split into chunks at column-sized gaps
        let mut chunks: Vec<Vec<usize>> = Vec::new();
        for i in g {
            if let Some(c) = chunks.last_mut() {
                let p = &frags[*c.last().unwrap()];
                let f = &frags[i];
                let gap = f.x0 - p.x1;
                if gap <= 3.0 * p.size.max(f.size).max(1.0) {
                    c.push(i);
                    continue;
                }
            }
            chunks.push(vec![i]);
        }
        let mut line_chunks: Vec<Line> = chunks.iter().map(|c| build_line(frags, c)).collect();
        let total: String = line_chunks.iter().map(|l| l.text.as_str()).collect::<Vec<_>>().join(" ");
        if is_predominantly_rtl(&total) {
            line_chunks.reverse();
        }
        lines.extend(line_chunks);
    }
    lines
}

fn build_line(frags: &[Fragment], chunk: &[usize]) -> Line {
    let mut units: Vec<String> = Vec::new();
    let mut fonts: Vec<String> = Vec::new();
    let mut prev: Option<&Fragment> = None;
    let mut unmapped = 0;
    let (mut font_size, mut size) = (0f32, 0f32);
    for &i in chunk {
        let f = &frags[i];
        let vis = to_visual(&f.units);
        if let Some(p) = prev {
            let gap = f.x0 - p.x1;
            let p_ws = units.last().map(|u| u.chars().all(char::is_whitespace)).unwrap_or(true);
            let f_ws = vis.first().map(|u| u.chars().all(char::is_whitespace)).unwrap_or(true);
            if gap > 0.2 * p.size.max(f.size).max(0.5) && !p_ws && !f_ws {
                units.push(" ".into());
            }
        }
        units.extend(vis);
        if !fonts.contains(&f.font) {
            fonts.push(f.font.clone());
        }
        unmapped += f.unmapped;
        font_size = font_size.max(f.font_size);
        size = size.max(f.size);
        prev = Some(f);
    }
    let first = &frags[chunk[0]];
    let x1 = chunk.iter().map(|&i| frags[i].x1).fold(first.x1, f32::max);
    let text = collapse_ws(&visual_to_logical(&units));
    let rtl = is_predominantly_rtl(&text);
    Line { x: first.x0, y: first.y, x1, font_size, size, fonts, text, unmapped, rtl }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rev(s: &str) -> String {
        s.chars().rev().collect()
    }

    #[test]
    fn reversed_persian_words() {
        assert_eq!(visual_str_to_logical("یتخرد رادومن و یموهفم هشقن"), "نقشه مفهومی و نمودار درختی");
        assert_eq!(visual_str_to_logical("مهدزای تسیز"), "زیست یازدهم");
        assert_eq!(visual_str_to_logical("نیماپود :یبصع لقان"), "ناقل عصبی: دوپامین");
        assert_eq!(visual_str_to_logical(")نوسکا( هسآ"), "آسه (اکسون)");
        assert_eq!(visual_str_to_logical("50"), "50");
    }

    #[test]
    fn numbers_and_latin_stay_ltr() {
        assert_eq!(visual_str_to_logical(&format!("50 {}", rev("صفحه"))), "صفحه 50");
        assert_eq!(visual_str_to_logical(&format!("12:30 {}", rev("ساعت"))), "ساعت 12:30");
        assert_eq!(visual_str_to_logical(&format!("{} PDF Knife {}", rev("است"), rev("ابزار"))), "ابزار PDF Knife است");
        assert_eq!(visual_str_to_logical("Hello PDF Knife page 1"), "Hello PDF Knife page 1");
        assert_eq!(visual_str_to_logical(&format!("34 12 {}", rev("اعداد"))), "اعداد 12 34");
        assert_eq!(visual_str_to_logical(&format!("25% {}", rev("تخفیف"))), "تخفیف 25%");
    }

    #[test]
    fn rtl_inside_ltr_line() {
        assert_eq!(visual_str_to_logical(&format!("The title is: {} (end)", rev("نقشه مفهومی"))), "The title is: نقشه مفهومی (end)");
    }

    #[test]
    fn mirrored_brackets_by_shape() {
        // glyph-shape mapping: visual "(" on the left is the logical closing bracket
        assert_eq!(visual_str_to_logical("(نوسکا) هسآ"), "آسه (اکسون)");
        assert_eq!(fix_mirroring("آسه (اکسون)"), "آسه (اکسون)");
    }

    #[test]
    fn presentation_forms() {
        // "سلام" as presentation forms in visual order: meem-final, alef-final, lam-initial... (reversed)
        let logical = ['\u{FEB3}', '\u{FEFC}', '\u{FEE1}']; // seen initial, lam-alef final, meem isolated
        let visual: Vec<String> = logical.iter().rev().map(|c| c.to_string()).collect();
        assert_eq!(visual_to_logical(&visual), "سلام");
        assert_eq!(fragment_text(&visual), "سلام");
        // already logical → recognized by the positional forms and kept
        let logical_units: Vec<String> = logical.iter().map(|c| c.to_string()).collect();
        assert_eq!(fragment_text(&logical_units), "سلام");
        assert_eq!(normalize_forms("\u{FE93}"), "ة");
        assert_eq!(normalize_forms("\u{FBFC}\u{FB8E}"), "یک");
    }

    #[test]
    fn line_assembly_right_to_left() {
        let mk = |x0: f32, x1: f32, t: &str| Fragment {
            x0,
            x1,
            y: 500.0,
            size: 11.0,
            font: "C2_0".into(),
            font_size: 1.0,
            units: t.chars().map(|c| c.to_string()).collect(),
            unmapped: 0,
        };
        // visual: "یتخرد رادومن" (left) … "و یموهفم هشقن" (right), painted right part first
        let frags = vec![mk(120.0, 200.0, "و یموهفم هشقن"), mk(50.0, 117.0, "یتخرد رادومن")];
        let lines = assemble_lines(&frags);
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].text, "نقشه مفهومی و نمودار درختی");
        assert!(lines[0].rtl);
    }
}
