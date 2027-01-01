//! Output language of the core: Persian (default) or English.
//!
//! * Every user-facing message is written in English in the source as `tr!("…", args)`; the
//!   `tr!` macro (crate `pdf-knife-i18n`) looks the Persian text up in `core/i18n/fa.json` at
//!   compile time and picks the language at run time (see [`is_fa`]).
//! * `--help` texts (clap doc comments) are translated at run time by [`localize_command`].
//! * Selected with `--lang fa|en` (any position) or the environment variable `PDFKNIFE_LANG`;
//!   the flag wins. Default: Persian.
//! * Never translated: JSON keys/values written by `--json`, numbers, file paths, option names,
//!   PDF names/operators, and text extracted from the PDF itself.
//!
//! Persian strings are printed in logical order; display (RTL) is left to the terminal / app.

use std::collections::HashMap;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    Fa,
    En,
}

impl Lang {
    pub fn parse(s: &str) -> Option<Lang> {
        match s.trim().to_ascii_lowercase().as_str() {
            "fa" | "fa-ir" | "fa_ir" | "per" | "fas" | "persian" | "farsi" => Some(Lang::Fa),
            "en" | "en-us" | "en_us" | "en-gb" | "eng" | "english" | "c" | "posix" => Some(Lang::En),
            _ => None,
        }
    }
    pub fn code(self) -> &'static str {
        match self {
            Lang::Fa => "fa",
            Lang::En => "en",
        }
    }
}

/// Environment variable selecting the output language (`fa` / `en`).
pub const LANG_ENV: &str = "PDFKNIFE_LANG";

static LANG: AtomicU8 = AtomicU8::new(0); // 0 = fa, 1 = en

pub fn set_lang(l: Lang) {
    LANG.store(if l == Lang::En { 1 } else { 0 }, Ordering::Relaxed);
}

pub fn lang() -> Lang {
    if LANG.load(Ordering::Relaxed) == 1 { Lang::En } else { Lang::Fa }
}

/// True when messages are printed in Persian (the default).
#[inline]
pub fn is_fa() -> bool {
    LANG.load(Ordering::Relaxed) == 0
}

/// Language requested by `--lang X` / `--lang=X` in `args`, else by `PDFKNIFE_LANG`, else Persian.
/// An unknown value falls back to the default here; clap then rejects it with an error.
pub fn lang_from_args<T: AsRef<std::ffi::OsStr>>(args: &[T]) -> Lang {
    let mut found = None;
    let mut it = args.iter().skip(1).map(|a| a.as_ref().to_string_lossy().to_string());
    while let Some(a) = it.next() {
        if a == "--" {
            break;
        }
        if a == "--lang" {
            if let Some(v) = it.next() {
                found = Lang::parse(&v).or(found);
            }
        } else if let Some(v) = a.strip_prefix("--lang=") {
            found = Lang::parse(v).or(found);
        }
    }
    found
        .or_else(|| std::env::var(LANG_ENV).ok().and_then(|v| Lang::parse(&v)))
        .unwrap_or(Lang::Fa)
}

const CATALOG_JSON: &str = include_str!("../i18n/fa.json");

fn catalog() -> &'static HashMap<String, String> {
    static CAT: OnceLock<HashMap<String, String>> = OnceLock::new();
    CAT.get_or_init(|| {
        let v: serde_json::Value = serde_json::from_str(CATALOG_JSON).expect("core/i18n/fa.json is valid JSON");
        v["strings"]
            .as_object()
            .map(|o| o.iter().filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string()))).collect())
            .unwrap_or_default()
    })
}

/// Persian translation of an English catalog text, if there is one.
pub fn fa(en: &str) -> Option<&'static str> {
    catalog().get(en).map(|s| s.as_str())
}

/// Run-time lookup: `en` translated into the current language (English text when not in the
/// catalog). Used for texts that are not literals at the call site (clap help, the JNI bridge).
pub fn t(en: &str) -> String {
    if is_fa() { fa(en).unwrap_or(en).to_string() } else { en.to_string() }
}

// ----------------------------------------------------------------------------- clap (--help)

fn fa_template() -> String {
    format!("{{before-help}}{{about-with-newline}}\n{}: {{usage}}\n\n{{all-args}}{{after-help}}", t("Usage"))
}

fn tr_styled(s: Option<&clap::builder::StyledStr>) -> Option<String> {
    s.map(|s| t(&s.to_string()))
}

/// Every help text of the command tree (about, long about, after help, argument help), in
/// English, for the catalog check (`core/i18n/extract.py` and the `i18n` tests).
pub fn help_texts(cmd: &clap::Command) -> Vec<String> {
    fn walk(c: &clap::Command, out: &mut Vec<String>) {
        for s in [c.get_about(), c.get_long_about(), c.get_after_help(), c.get_after_long_help(), c.get_before_help()]
            .into_iter()
            .flatten()
        {
            out.push(s.to_string());
        }
        for a in c.get_arguments() {
            for s in [a.get_help(), a.get_long_help()].into_iter().flatten() {
                out.push(s.to_string());
            }
        }
        for s in c.get_subcommands() {
            walk(s, out);
        }
    }
    let mut c = cmd.clone();
    c.build();
    let mut out = vec![];
    walk(&c, &mut out);
    out.extend(CLAP_FIXED.iter().map(|s| s.to_string()));
    out.sort();
    out.dedup();
    out
}

/// Fixed texts used by [`localize_command`] / [`clap_error`] (so they are in the catalog).
const CLAP_FIXED: &[&str] = &[
    "Usage",
    "Options",
    "Arguments",
    "Commands",
    "default",
    "possible values",
    "error",
    "Run with --help for more information.",
    "unexpected argument",
    "invalid value",
    "missing required argument(s)",
    "the argument cannot be used together with",
    "the argument cannot be used more than once",
    "too many values",
    "too few values",
    "wrong number of values",
    "unknown subcommand",
    "a subcommand is required",
    "the argument needs a value",
    "invalid UTF-8",
    "invalid command line",
    "did you mean",
    "valid values",
    "Error",
    "Caused by",
];

/// Translate the help texts of the command tree into the current language (no-op for English).
pub fn localize_command(cmd: clap::Command) -> clap::Command {
    if !is_fa() {
        return cmd;
    }
    let mut cmd = cmd;
    cmd.build();
    localize_one(cmd)
}

fn localize_one(mut cmd: clap::Command) -> clap::Command {
    let about = tr_styled(cmd.get_about());
    let long_about = tr_styled(cmd.get_long_about());
    let after = tr_styled(cmd.get_after_help());
    let after_long = tr_styled(cmd.get_after_long_help());
    if let Some(s) = about {
        cmd = cmd.about(s);
    }
    if let Some(s) = long_about {
        cmd = cmd.long_about(s);
    }
    if let Some(s) = after {
        cmd = cmd.after_help(s);
    }
    if let Some(s) = after_long {
        cmd = cmd.after_long_help(s);
    }
    cmd = cmd.help_template(fa_template()).subcommand_help_heading(t("Commands"));

    let ids: Vec<String> = cmd.get_arguments().map(|a| a.get_id().to_string()).collect();
    for id in ids {
        cmd = cmd.mut_arg(id, |a| {
            let mut extra = String::new();
            let defaults: Vec<String> = a.get_default_values().iter().map(|v| v.to_string_lossy().to_string()).collect();
            let mut a = a;
            if !defaults.is_empty() && !a.is_hide_default_value_set() && a.get_action().takes_values() {
                extra.push_str(&format!(" [{}: {}]", t("default"), defaults.join(", ")));
                a = a.hide_default_value(true);
            }
            let pv: Vec<String> = a.get_possible_values().iter().filter(|p| !p.is_hide_set()).map(|p| p.get_name().to_string()).collect();
            if !pv.is_empty() && !a.is_hide_possible_values_set() && a.get_action().takes_values() {
                extra.push_str(&format!(" [{}: {}]", t("possible values"), pv.join(", ")));
                a = a.hide_possible_values(true);
            }
            let help = a.get_help().map(|h| t(&h.to_string()));
            let long_help = a.get_long_help().map(|h| t(&h.to_string()));
            if let Some(h) = help {
                a = a.help(format!("{h}{extra}"));
            } else if !extra.is_empty() {
                a = a.help(extra.trim_start().to_string());
            }
            if let Some(h) = long_help {
                a = a.long_help(format!("{h}{extra}"));
            }
            let heading = if a.is_positional() { t("Arguments") } else { t("Options") };
            a.help_heading(heading)
        });
    }
    let subs: Vec<String> = cmd.get_subcommands().map(|s| s.get_name().to_string()).collect();
    for s in subs {
        cmd = cmd.mut_subcommand(s, localize_one);
    }
    cmd
}

/// A clap parse error as a short Persian message (clap itself only speaks English).
pub fn clap_error(e: &clap::Error) -> String {
    use clap::error::{ContextKind, ContextValue, ErrorKind};
    if !is_fa() {
        return e.render().to_string().trim_end().to_string();
    }
    let what = match e.kind() {
        ErrorKind::UnknownArgument => "unexpected argument",
        ErrorKind::InvalidValue | ErrorKind::ValueValidation => "invalid value",
        ErrorKind::MissingRequiredArgument => "missing required argument(s)",
        ErrorKind::ArgumentConflict => "the argument cannot be used together with",
        ErrorKind::TooManyValues => "too many values",
        ErrorKind::TooFewValues => "too few values",
        ErrorKind::WrongNumberOfValues => "wrong number of values",
        ErrorKind::InvalidSubcommand => "unknown subcommand",
        ErrorKind::MissingSubcommand | ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand => "a subcommand is required",
        ErrorKind::NoEquals | ErrorKind::InvalidUtf8 => "invalid UTF-8",
        _ => "invalid command line",
    };
    let val = |k: ContextKind| -> Option<String> {
        e.get(k).map(|v| match v {
            ContextValue::String(s) => s.clone(),
            ContextValue::Strings(v) => v.join(", "),
            ContextValue::StyledStr(s) => s.to_string(),
            ContextValue::StyledStrs(v) => v.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(", "),
            ContextValue::Number(n) => n.to_string(),
            _ => String::new(),
        })
    };
    let mut parts = vec![];
    if let Some(v) = val(ContextKind::InvalidValue).filter(|s| !s.is_empty()) {
        parts.push(format!("'{v}'"));
    }
    if let Some(a) = val(ContextKind::InvalidArg).or_else(|| val(ContextKind::InvalidSubcommand)) {
        parts.push(a);
    }
    if let Some(p) = val(ContextKind::PriorArg) {
        parts.push(p);
    }
    let mut msg = t(what);
    if !parts.is_empty() {
        msg.push_str(": ");
        msg.push_str(&parts.join(" — "));
    }
    if let Some(v) = val(ContextKind::ValidValue) {
        msg.push_str(&format!("\n  {}: {v}", t("valid values")));
    }
    if let Some(s) = val(ContextKind::SuggestedArg).or_else(|| val(ContextKind::SuggestedSubcommand)) {
        msg.push_str(&format!("\n  {}: {s}", t("did you mean")));
    }
    if let Some(u) = val(ContextKind::Usage) {
        let u = u.trim().trim_start_matches("Usage:").trim();
        msg.push_str(&format!("\n\n{}: {u}", t("Usage")));
    }
    msg.push_str(&format!("\n\n{}", t("Run with --help for more information.")));
    msg
}

/// `Error: …` line for a failed command, in the current language (anyhow's chain included).
pub fn error_text(e: &anyhow::Error) -> String {
    let mut s = format!("{}: {}", t("Error"), e);
    let causes: Vec<String> = e.chain().skip(1).map(|c| c.to_string()).collect();
    if !causes.is_empty() {
        s.push_str(&format!("\n\n{}:", t("Caused by")));
        for (i, c) in causes.iter().enumerate() {
            s.push_str(&format!("\n    {i}: {c}"));
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lang_selection() {
        assert_eq!(lang_from_args(&["pdf-knife", "info", "a.pdf"]), Lang::Fa);
        assert_eq!(lang_from_args(&["pdf-knife", "--lang", "en", "info"]), Lang::En);
        assert_eq!(lang_from_args(&["pdf-knife", "info", "--lang=en"]), Lang::En);
        assert_eq!(lang_from_args(&["pdf-knife", "info", "--lang=fa"]), Lang::Fa);
        assert_eq!(lang_from_args(&["pdf-knife", "--", "--lang=en"]), Lang::Fa);
    }

    #[test]
    fn every_help_text_is_translated() {
        use clap::CommandFactory;
        let missing: Vec<String> =
            help_texts(&crate::cli::Cli::command()).into_iter().filter(|s| fa(s).is_none()).collect();
        assert!(missing.is_empty(), "help texts missing in core/i18n/fa.json: {missing:#?}");
    }

    /// `PDFKNIFE_I18N_DUMP=<file> cargo test -p pdf-knife dump_help_texts` writes every help text
    /// (used by core/i18n/extract.py).
    #[test]
    fn dump_help_texts() {
        use clap::CommandFactory;
        if let Ok(p) = std::env::var("PDFKNIFE_I18N_DUMP") {
            let v = help_texts(&crate::cli::Cli::command());
            std::fs::write(p, serde_json::to_string_pretty(&v).unwrap()).unwrap();
        }
    }
}
