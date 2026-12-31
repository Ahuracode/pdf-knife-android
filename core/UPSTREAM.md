# Upstream

This directory is a vendored copy of **pdf-knife** by **molin**
— https://github.com/zeromoul/pdf-knife (MIT License © 2026 molin, see `LICENSE` here).

Snapshot: default branch `main` as of 2026-03-12 (latest upstream push at the time of the port).

Changes made for the Android port (behaviour of every command is unchanged):

* `src/main.rs` → its CLI definition and dispatcher moved verbatim into `src/cli.rs`;
  `Cli`/`Commands` made `pub`, `run()` became `pub fn execute(cli: Cli)`.
* Added `pub fn run_from_args(args)` in `src/cli.rs`: uses `Cli::try_parse_from` instead of
  `Cli::parse` so that a parse error / `--help` never calls `process::exit` inside the app.
* Added `src/lib.rs` (library target `pdf_knife`) and a thin `src/main.rs` that keeps the original
  binary working exactly as before (`cargo run -p pdf-knife -- …`).
* `Cargo.toml`: added the `[lib]` target; the release profile moved to the workspace root.

All files in `src/cmd/` and `src/util.rs` are byte-for-byte identical to upstream.
