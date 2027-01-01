//! `tr!("English {} text", args…)` — localized `format!`.
//!
//! The first argument must be a string literal (the English source text, which is also the
//! catalog key). At compile time the Persian translation is looked up in
//! `<crate>/i18n/fa.json` and the macro expands to
//!
//! ```text
//! if crate::i18n::is_fa() { format!("<Persian>", args…) } else { format!("<English>", args…) }
//! ```
//!
//! so rustc checks the placeholders of both texts against the same arguments. A text that is
//! missing from the catalog is a compile error (run `python3 core/i18n/extract.py` and
//! translate it — see core/i18n/README.md).

use proc_macro::{Delimiter, Group, Ident, Literal, Punct, Spacing, Span, TokenStream, TokenTree};
use std::collections::HashMap;
use std::sync::OnceLock;

fn catalog() -> Result<&'static HashMap<String, String>, String> {
    static CAT: OnceLock<Result<HashMap<String, String>, String>> = OnceLock::new();
    CAT.get_or_init(|| {
        let dir = std::env::var("CARGO_MANIFEST_DIR").map_err(|e| e.to_string())?;
        let path = std::path::Path::new(&dir).join("i18n").join("fa.json");
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let v: serde_json::Value = serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
        let obj = v.get("strings").and_then(|s| s.as_object()).ok_or("fa.json: missing \"strings\" object")?;
        Ok(obj.iter().filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string()))).collect())
    })
    .as_ref()
    .map_err(|e| e.clone())
}

/// Value of a Rust string literal token (normal or raw, no byte/C strings).
pub(crate) fn unescape(src: &str) -> Option<String> {
    if let Some(rest) = src.strip_prefix('r') {
        let hashes = rest.chars().take_while(|&c| c == '#').count();
        let body = &rest[hashes..];
        let body = body.strip_prefix('"')?;
        let body = body.strip_suffix(&"#".repeat(hashes))?.strip_suffix('"')?;
        return Some(body.to_string());
    }
    let body = src.strip_prefix('"')?.strip_suffix('"')?;
    let mut out = String::new();
    let mut it = body.chars().peekable();
    while let Some(c) = it.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match it.next()? {
            'n' => out.push('\n'),
            't' => out.push('\t'),
            'r' => out.push('\r'),
            '0' => out.push('\0'),
            '\\' => out.push('\\'),
            '"' => out.push('"'),
            '\'' => out.push('\''),
            'x' => {
                let h: String = [it.next()?, it.next()?].iter().collect();
                out.push(u8::from_str_radix(&h, 16).ok()? as char);
            }
            'u' => {
                if it.next()? != '{' {
                    return None;
                }
                let mut h = String::new();
                loop {
                    match it.next()? {
                        '}' => break,
                        '_' => {}
                        d => h.push(d),
                    }
                }
                out.push(char::from_u32(u32::from_str_radix(&h, 16).ok()?)?);
            }
            '\n' => {
                while matches!(it.peek(), Some(' ' | '\t' | '\n' | '\r')) {
                    it.next();
                }
            }
            _ => return None,
        }
    }
    Some(out)
}

fn err(msg: &str, span: Span) -> TokenStream {
    let mut lit = Literal::string(msg);
    lit.set_span(span);
    let body: TokenStream = [TokenTree::Literal(lit)].into_iter().collect();
    [
        TokenTree::Ident(Ident::new("compile_error", span)),
        TokenTree::Punct(Punct::new('!', Spacing::Alone)),
        TokenTree::Group(Group::new(Delimiter::Parenthesis, body)),
    ]
    .into_iter()
    .collect()
}

fn format_call(lit: Literal, rest: &[TokenTree]) -> TokenStream {
    let mut args: Vec<TokenTree> = vec![TokenTree::Literal(lit)];
    args.extend(rest.iter().cloned());
    let mut v: TokenStream = "::std::format!".parse().unwrap();
    v.extend([TokenTree::Group(Group::new(Delimiter::Parenthesis, args.into_iter().collect()))]);
    v
}

/// Localized `format!`: `tr!("English {x} text", …)` → `String` in the current output language.
#[proc_macro]
pub fn tr(input: TokenStream) -> TokenStream {
    let toks: Vec<TokenTree> = input.into_iter().collect();
    let Some(TokenTree::Literal(en_lit)) = toks.first() else {
        return err("tr!: the first argument must be a string literal", Span::call_site());
    };
    let span = en_lit.span();
    let Some(en) = unescape(&en_lit.to_string()) else {
        return err("tr!: unsupported string literal", span);
    };
    let cat = match catalog() {
        Ok(c) => c,
        Err(e) => return err(&format!("tr!: cannot read the catalog: {e}"), span),
    };
    let fallback;
    let fa = match cat.get(&en) {
        Some(f) => f,
        // bootstrap only (core/i18n/extract.py): compile with the English text
        None if std::env::var_os("PDFKNIFE_I18N_MISSING_OK").is_some() => {
            fallback = en.clone();
            &fallback
        }
        None => return err(
            &format!("tr!: no Persian translation for {en:?} in core/i18n/fa.json (run core/i18n/extract.py + translate.py)"),
            span,
        ),
    };
    let mut fa_lit = Literal::string(fa);
    fa_lit.set_span(span);
    let rest = &toks[1..];
    // (if crate::i18n::is_fa() { ::std::format!(fa, rest) } else { ::std::format!(en, rest) })
    let mut out: TokenStream = "if crate::i18n::is_fa()".parse().unwrap();
    out.extend([
        TokenTree::Group(Group::new(Delimiter::Brace, format_call(fa_lit, rest))),
        TokenTree::Ident(Ident::new("else", Span::call_site())),
        TokenTree::Group(Group::new(Delimiter::Brace, format_call(en_lit.clone(), rest))),
    ]);
    [TokenTree::Group(Group::new(Delimiter::Parenthesis, out))].into_iter().collect()
}
