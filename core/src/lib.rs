//! pdf-knife as a library (Android port). Original work: https://github.com/zeromoul/pdf-knife
//! MIT License © 2026 molin.

#[macro_use]
extern crate pdf_knife_i18n;

pub mod cli;
pub mod i18n;
mod cmd;
pub mod text_order;
mod util;

pub use cli::{Cli, Commands, execute, run_from_args};

/// Smart Auto Remove engine (`auto-clean`), exposed for tests.
pub use cmd::auto;

// The catalog is compiled into the `tr!` expansions; this makes cargo rebuild when it changes.
const _CATALOG: &str = include_str!("../i18n/fa.json");
