//! pdf-knife as a library (Android port). Original work: https://github.com/zeromoul/pdf-knife
//! MIT License © 2026 molin.

pub mod cli;
mod cmd;
pub mod text_order;
mod util;

pub use cli::{Cli, Commands, execute, run_from_args};

/// Smart Auto Remove engine (`auto-clean`), exposed for tests.
pub use cmd::auto;
