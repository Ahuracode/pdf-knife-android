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

## Port fixes (found by the 0.2.0 functional audit, see `../AUDIT.md`)

Apart from the four fixes below, all files in `src/cmd/` and `src/util.rs` are identical to upstream.
Every change is marked with an `Android-port fix` comment. On inputs that do not trigger these bugs
the output is byte-identical to the upstream binary (verified in CI on 126 of 150 audit cases; the
remaining 24 differ only because of these fixes).

| # | Bug in upstream | Fix | Files |
|---|---|---|---|
| F1 | Numeric operands/values were read with lopdf `as_f32()`, which only accepts *Real* objects. Integer operands — `/F1 12 Tf`, `72 700 Td`, `/ca 0`, an integer `cm` rotation — were silently treated as 0 / default: `text-info` printed every position as (0,0) and size 12, `inspect`/`auto-outline --detect-headings` could not see font sizes, opacity `0` and integer rotation matrices escaped watermark detection. | `as_f32()` → `as_float()` (Integer or Real). | analyze.rs, obj_view.rs, text.rs, watermark.rs |
| F2 | lopdf 0.39 `Stream::decompressed_content()` fails on a stream without `/Filter` (uncompressed). Commands errored with `missing required dictionary key "Filter"` (`obj --stream`, `list-res --show-stream`, `list-ops/patch-op/insert-op --xobject`, `extract-image` of raw images, `font-info --cmap`) and detectors silently skipped such streams (form-content watermark check, `--search-resource-streams`, ToUnicode maps, `sanitize --flatten-forms` appearances). | `DecodedContent::decompressed_content_or_raw()` in util.rs: unfiltered streams return their bytes as-is. | util.rs + 6 cmd files |
| F3 | `sanitize` in its default "everything" mode removed `/Annots` **before** flattening forms, so flattening found no widgets and filled-in form values were lost. | Flatten/remove forms first, then remove annotations. | document.rs |
| F4 | `patch-op`/`insert-op` on an object or Form XObject replaced the stream bytes without updating `/Length`; when the new content was not re-compressed on save the output object was corrupt (read back as a plain dictionary). | `Stream::set_plain_content()` (updates `/Length`). | content.rs |

## Port fixes in 0.3.1

| # | Change | Files |
|---|---|---|
| F5 | All user-visible output (messages, reports, `--help`) is English instead of Chinese. `auto-outline --title-prefix` defaults to `Page` and titles are `<prefix> N` (the old `第` prefix still gives `第 N 页`). Detection keyword lists keep their Chinese entries and gain Persian ones. Code comments were left as in upstream. | cli.rs, util.rs, all cmd files |
| F6 | Text extraction gives logical reading order for right-to-left scripts (visual-order glyph runs reversed, numbers/Latin kept LTR, brackets fixed, Arabic presentation forms normalized), merges fragments of one line, tracks text/CTM matrices and glyph widths, and reports glyphs without a Unicode mapping (U+FFFD + count) using embedded TrueType cmap/post and `/Differences` glyph names as fallbacks. | new `src/text_order/`, new `cmd/fontmap.rs`, text.rs, analyze.rs, document.rs, auto/interp.rs (via `decode_bytes_with_cmap`) |

Because of F5 the functional parity check compares exit status and produced files only.

## 0.3.2: Persian output

F5 extended: the output language is Persian by default and English with `--lang en` / `PDFKNIFE_LANG=en`
(`core/src/i18n.rs`, `core/i18n/`). Messages are `tr!("English", …)` calls; the Persian catalog is
`core/i18n/fa.json`. `auto-outline --title-prefix` has no fixed default any more: `صفحه` (fa) / `Page` (en).

Known upstream behaviours that were **not** changed (documented in the in-app guide): `remove-watermark` does not look
inside a `q…Q` block that spans more than 200 operators; `list-res --query` matches resource names only;
`outline --depth` counts from 0; `del-res` only works when `/Resources` is a direct dictionary of the page;
`auto-outline` ignores short lines above y = 740 as running headers.
