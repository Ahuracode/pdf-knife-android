# FEATURES — CLI → Android mapping

Complete inventory of the original [zeromoul/pdf-knife](https://github.com/zeromoul/pdf-knife) CLI (`core/src/cli.rs`, identical to upstream `src/main.rs` plus the Android-port subcommand `auto-clean`) and the Android control that exposes each option.

**28 subcommands (27 upstream + `auto-clean`), 182 subcommand arguments + 1 global option — all in the app (✅).**

This file is generated from `spec/spec.py` (the same file that generates the app's forms), and the Rust test `android-bridge/tests/spec_coverage.rs` fails CI if any clap argument of the original is missing from the spec (or the spec contains one that does not exist).

How a form becomes a command: the app builds the exact argument vector (`pdf-knife <cmd> …`) and hands it to the original clap parser through JNI, so defaults, validation, conflicts and behaviour are the upstream ones. Every tool screen also shows the equivalent command line, has a **Help** button that prints the original `--help`, and the **Raw command** screen accepts any free-form argument list.

Every command and option is also explained in the in-app **Guide** (Persian + English) — [docs/GUIDE_FA.md](docs/GUIDE_FA.md) · [docs/GUIDE_EN.md](docs/GUIDE_EN.md) — and verified to work by the functional audit in [AUDIT.md](AUDIT.md).

## App features beyond the CLI (0.3.1)

| Feature | Details | Status |
|---|---|---|
| Smart Auto Remove / حذف خودکار هوشمند | Prominent home-screen mode: pick a PDF (password supported) → full analysis of all pages with every core analysis tool (analyze, doc-info, list-res, list-ops, text-info, page-info, outline, list-annots, list-images, font-info) + the `auto-clean` decision engine (content interpreter, DBSCAN clustering of repeats, 20 features, logistic model, AHP-TOPSIS, auto/ask/keep bands) → Persian results screen (groups, coverage, confidence, top reasons, thumbnails, before/after preview, select) → iterative removal with beam search over strategies, re-analysis each pass, rollback on body damage → report screen (per-page removals, passes, verification of page count / integrity / body text / pixels outside removed regions), save/share, everything logged (Markdown export contains the report). See [docs/AUTO_ALGORITHM.md](docs/AUTO_ALGORITHM.md). | ✅ |
| Guide / راهنما | Complete searchable RTL Persian guide (+ English): intro, files, page ranges, passwords, watermark workflow, the 8 watermark types, opacity/keywords/dry-run, stream-search and res-del/res-skip syntax, every command and **every option** with examples, surgical-tool warnings, raw command, logs, FAQ. Opened from Home and from each tool (jumps to that tool). Generated from `spec/guide.py`; a test fails if any option is undocumented. | ✅ |
| Logs | Persistent log of every run: time, tool, full argv (password masked), input/output files + sizes, duration, exit code, captured output, errors/stack traces, app/core version, device/Android. Levels DEBUG/INFO/WARN/ERROR incl. app events, crashes and caught native panics (backtrace in verbose mode). Filters (level, tool, success/fail, date), search, detail view, delete/clear, retention setting. | ✅ |
| Markdown export | One entry, the filtered set or all entries → `.md` with metadata tables and fenced code blocks; Save (SAF) or Share. | ✅ |
| Settings | Language (system / فارسی / English), verbose logging, log retention. | ✅ |

<div dir="rtl">

**فارسی:** همه فرمان‌ها و گزینه‌ها در **راهنمای** درون برنامه (فارسی و انگلیسی) توضیح داده شده‌اند — [docs/GUIDE_FA.md](docs/GUIDE_FA.md). نسخه 0.2.0 همچنین **گزارش (لاگ) پیشرفته** دارد: ثبت دائمی هر اجرا با خط فرمان کامل (گذرواژه پوشیده)، فایل‌ها، مدت، کد خروج، خروجی و خطاها، اطلاعات دستگاه؛ فیلتر، جستجو، حذف، مدت نگهداری و **خروجی Markdown** (ذخیره یا اشتراک‌گذاری). درستی کارکرد همه فرمان‌ها در [AUDIT.md](AUDIT.md) آمده است.

</div>

## Global

| CLI option | Android control | Status |
|---|---|---|
| `--password` | Password field (in “Options” on every tool form, and usable in Raw command) | ✅ |
| `--lang` | Password field (in “Options” on every tool form, and usable in Raw command) | ✅ |
| `--help`, `--version` | **Help** button on every tool; Raw command (`--help`, `--version`) | ✅ |

## Smart one-click

### `auto-clean` — Smart Auto Remove

Analyze every page, find repeated headers/footers/logos/brand bars and watermarks with a scoring engine (clustering + probabilistic model + AHP-TOPSIS) and remove the selected ones in verified passes.

| CLI argument | Type / default | Android control | Status |
|---|---|---|---|
| `<INPUT>` (positional) | in_file, required | File picker (Storage Access Framework) — “Input PDF” | ✅ |
| `--output` / `-o` | out_file_opt, default `auto-clean.pdf` | Switch “write to file” + file-name field → Save / Share — “Output PDF” | ✅ |
| `--dry-run` | switch | Switch — “Dry run (only list candidates)” | ✅ |
| `--threshold` | float, default `0.6` | Number field (decimal) — “Repeat threshold (share of pages, 0–1)” | ✅ |
| `--band` | float, default `0.12` | Number field (decimal) — “Header/footer band (share of page height)” | ✅ |
| `--tolerance` | float, default `12` | Number field (decimal) — “Position tolerance (pt)” | ✅ |
| `--max-passes` | int, default `5` | Number field (integer) — “Maximum passes” | ✅ |
| `--beam-width` | int, default `3` | Number field (integer) — “Beam width” | ✅ |
| `--include-page-numbers` | switch | Switch — “Also remove page numbers” | ✅ |
| `--select` | text | Text field — “Candidates to remove” | ✅ |
| `--exclude` | text | Text field — “Candidates never to remove” | ✅ |
| `--keyword` | list | Repeatable value list (add / remove rows) — “Brand / watermark keywords” | ✅ |
| `--auto-threshold` | float, default `0.7` | Number field (decimal) — “Auto-remove confidence” | ✅ |
| `--ask-threshold` | float, default `0.45` | Number field (decimal) — ““Ask” confidence” | ✅ |
| `--report` | out_file_opt, default `auto-clean-report.md` | Switch “write to file” + file-name field → Save / Share — “Markdown report” | ✅ |
| `--json` | out_file_opt, default `auto-clean.json` | Switch “write to file” + file-name field → Save / Share — “JSON report” | ✅ |

### `remove-watermark` — Remove watermark

Detect and remove 8 kinds of watermarks (annotation, text, curve, path, trace, form, image, pattern). With no type switch on, all eight are detected.

| CLI argument | Type / default | Android control | Status |
|---|---|---|---|
| `--input` / `-i` | in_file, required | File picker (Storage Access Framework) — “Input PDF” | ✅ |
| `--output` / `-o` | out_file, required, default `clean.pdf` | Output file-name field → result saved via “Save” (SAF) / Share — “Output PDF file name” | ✅ |
| `--page` / `-p` | int, default `1` | Number field (integer) — “Page number (from 1)” | ✅ |
| `--pages` | text | Text field — “Page range, e.g. 1,3,5-8” | ✅ |
| `--all-pages` | switch | Switch — “All pages” | ✅ |
| `--annot` | switch | Switch — “Annotation watermarks (Watermark/Stamp/FreeText)” | ✅ |
| `--text` | switch | Switch — “Text watermarks (transparent / Tr 7 text in BT…ET)” | ✅ |
| `--curve` | switch | Switch — “Curve watermarks (Bézier c/v/y patterns)” | ✅ |
| `--path` | switch | Switch — “Path watermarks (low-opacity re/m/l fills)” | ✅ |
| `--trace` | switch | Switch — “Trace watermarks (very-low-opacity ExtGState layers)” | ✅ |
| `--form` | switch | Switch — “Form watermarks (AcroForm widgets with keyword names)” | ✅ |
| `--image` | switch | Switch — “Image watermarks (images with SMask or keyword names)” | ✅ |
| `--pattern` | switch | Switch — “Pattern watermarks (Form XObjects with watermark traits)” | ✅ |
| `--opacity-threshold` | float, default `0.8` | Number field (decimal) — “Opacity threshold (0.0–1.0)” | ✅ |
| `--keyword` | list | Repeatable value list (add / remove rows) — “Watermark keywords” | ✅ |
| `--dry-run` | switch | Switch — “Dry run (only report, don't write)” | ✅ |
| `--stream-search` | text | Text field — “Content-stream search patterns (| separated)” | ✅ |
| `--search-resource-streams` | switch | Switch — “Also search XObject resource streams” | ✅ |
| `--res-del` | text | Text field — “Delete image resources by index” | ✅ |
| `--res-skip` | text | Text field — “Keep (skip) image resources by index” | ✅ |

### `sanitize` — Sanitize

Remove permissions, flatten/remove forms, actions, signatures, annotations, metadata. With no switch on, everything runs.

| CLI argument | Type / default | Android control | Status |
|---|---|---|---|
| `--input` / `-i` | in_file, required | File picker (Storage Access Framework) — “Input PDF” | ✅ |
| `--output` / `-o` | out_file, required, default `sanitized.pdf` | Output file-name field → result saved via “Save” (SAF) / Share — “Output PDF file name” | ✅ |
| `--remove-perms` | switch | Switch — “Remove encryption / permission restrictions” | ✅ |
| `--flatten-forms` | switch | Switch — “Flatten AcroForm forms” | ✅ |
| `--remove-forms` | switch | Switch — “Remove AcroForm forms (flatten wins if both)” | ✅ |
| `--remove-actions` | switch | Switch — “Remove actions (AA / OpenAction / URI / Launch…)” | ✅ |
| `--remove-sigs` | switch | Switch — “Remove digital signatures” | ✅ |
| `--remove-annots` | switch | Switch — “Remove all annotations” | ✅ |
| `--clean-meta` | switch | Switch — “Clean metadata (Info / XMP / Perms)” | ✅ |

### `analyze` — Analyze structure

Tree report of page structure: text, images, annotations, forms, graphics states and watermark hints.

| CLI argument | Type / default | Android control | Status |
|---|---|---|---|
| `<INPUT>` (positional) | in_file, required | File picker (Storage Access Framework) — “Input PDF” | ✅ |
| `--page` / `-p` | int, default `1` | Number field (integer) — “Page number (from 1)” | ✅ |
| `--pages` | text | Text field — “Page range, e.g. 1,3,5-8” | ✅ |
| `--all-pages` | switch | Switch — “All pages” | ✅ |

## Diagnostics

### `list-res` — List resources

List the page's resource objects (fonts, images, graphics states…).

| CLI argument | Type / default | Android control | Status |
|---|---|---|---|
| `<INPUT>` (positional) | in_file, required | File picker (Storage Access Framework) — “Input PDF” | ✅ |
| `--page` / `-p` | int, default `1` | Number field (integer) — “Page number (from 1)” | ✅ |
| `--pages` | text | Text field — “Page range, e.g. 1,3,5-8” | ✅ |
| `--all-pages` | switch | Switch — “All pages” | ✅ |
| `--query` | text | Text field — “Filter: resource name contains” | ✅ |
| `--name` | text | Text field — “Exact resource name (e.g. Im0, F1)” | ✅ |
| `--show-stream` | switch | Switch — “Show resource stream summary” | ✅ |

### `list-images` — List images

Show image XObject details.

| CLI argument | Type / default | Android control | Status |
|---|---|---|---|
| `<INPUT>` (positional) | in_file, required | File picker (Storage Access Framework) — “Input PDF” | ✅ |
| `--page` / `-p` | int, default `1` | Number field (integer) — “Page number (from 1)” | ✅ |
| `--pages` | text | Text field — “Page range, e.g. 1,3,5-8” | ✅ |
| `--all-pages` | switch | Switch — “All pages” | ✅ |

### `list-annots` — List annotations

List all annotations.

| CLI argument | Type / default | Android control | Status |
|---|---|---|---|
| `<INPUT>` (positional) | in_file, required | File picker (Storage Access Framework) — “Input PDF” | ✅ |
| `--page` / `-p` | int, default `1` | Number field (integer) — “Page number (from 1)” | ✅ |
| `--pages` | text | Text field — “Page range, e.g. 1,3,5-8” | ✅ |
| `--all-pages` | switch | Switch — “All pages” | ✅ |

### `font-info` — Font info

Font encoding / ToUnicode analysis (diagnose garbled text).

| CLI argument | Type / default | Android control | Status |
|---|---|---|---|
| `<INPUT>` (positional) | in_file, required | File picker (Storage Access Framework) — “Input PDF” | ✅ |
| `--page` / `-p` | int, default `1` | Number field (integer) — “Page number (from 1)” | ✅ |
| `--pages` | text | Text field — “Page range, e.g. 1,3,5-8” | ✅ |
| `--all-pages` | switch | Switch — “All pages” | ✅ |
| `--name` | text | Text field — “Font resource name (e.g. F1)” | ✅ |
| `--cmap` | switch | Switch — “Show ToUnicode CMap summary” | ✅ |
| `--widths` | switch | Switch — “Show Widths table” | ✅ |

### `doc-info` — Document info

Version, encryption, metadata and permissions.

| CLI argument | Type / default | Android control | Status |
|---|---|---|---|
| `<INPUT>` (positional) | in_file, required | File picker (Storage Access Framework) — “Input PDF” | ✅ |

### `outline` — Outline (bookmarks)

View / navigate the bookmark outline.

| CLI argument | Type / default | Android control | Status |
|---|---|---|---|
| `<INPUT>` (positional) | in_file, required | File picker (Storage Access Framework) — “Input PDF” | ✅ |
| `--depth` | int | Number field (integer) — “Max depth (blank = all)” | ✅ |

### `obj` — Object browser

View the raw content of any object (object tree).

| CLI argument | Type / default | Android control | Status |
|---|---|---|---|
| `<INPUT>` (positional) | in_file, required | File picker (Storage Access Framework) — “Input PDF” | ✅ |
| `--id` | int | Number field (integer) — “Object ID” | ✅ |
| `--trailer` | switch | Switch — “Show trailer dictionary” | ✅ |
| `--catalog` | switch | Switch — “Show Catalog object” | ✅ |
| `--stream` | switch | Switch — “Also show stream content” | ✅ |

### `hex-view` — Hex view

Hex byte view of the content stream.

| CLI argument | Type / default | Android control | Status |
|---|---|---|---|
| `<INPUT>` (positional) | in_file, required | File picker (Storage Access Framework) — “Input PDF” | ✅ |
| `--page` / `-p` | int, default `1` | Number field (integer) — “Page number (from 1)” | ✅ |
| `--pages` | text | Text field — “Page range, e.g. 1,3,5-8” | ✅ |
| `--all-pages` | switch | Switch — “All pages” | ✅ |

### `text-info` — Text info

Page text with positions (X, Y) — test text extraction.

| CLI argument | Type / default | Android control | Status |
|---|---|---|---|
| `<INPUT>` (positional) | in_file, required | File picker (Storage Access Framework) — “Input PDF” | ✅ |
| `--page` / `-p` | int, default `1` | Number field (integer) — “Page number (from 1)” | ✅ |
| `--all-pages` | switch | Switch — “All pages” | ✅ |

### `inspect` — Deep inspect

Combined report of text, positions, annotations and resource issues.

| CLI argument | Type / default | Android control | Status |
|---|---|---|---|
| `<INPUT>` (positional) | in_file, required | File picker (Storage Access Framework) — “Input PDF” | ✅ |
| `--page` / `-p` | int, default `1` | Number field (integer) — “Page number (from 1)” | ✅ |
| `--pages` | text | Text field — “Page range, e.g. 1,3,5-8” | ✅ |
| `--all-pages` | switch | Switch — “All pages” | ✅ |
| `--annots` | switch | Switch — “Check annotations” | ✅ |
| `--resources` | switch | Switch — “Check resources” | ✅ |
| `--raw` | switch | Switch — “Raw debug output” | ✅ |
| `--text` | switch | Switch — “Check text” | ✅ |

### `page-info` — Page boxes & rotation

View all page boxes and rotation; optionally set a box (--set-box + --rect) or rotation (--set-rotate) and save.

| CLI argument | Type / default | Android control | Status |
|---|---|---|---|
| `<INPUT>` (positional) | in_file, required | File picker (Storage Access Framework) — “Input PDF” | ✅ |
| `--page` / `-p` | int, default `1` | Number field (integer) — “Page number (from 1)” | ✅ |
| `--set-box` | text | Text field with suggestions (MediaBox, CropBox, BleedBox, TrimBox, ArtBox) — “Set box” | ✅ |
| `--rect` | fixed ×4 | Row of 4 number fields — “Box rect: llx lly urx ury” | ✅ |
| `--output` / `-o` | out_file_opt, default `page-info.pdf` | Switch “write to file” + file-name field → Save / Share — “Write modified PDF (required when setting)” | ✅ |
| `--rotate` | switch | Switch — “Show rotation info” | ✅ |
| `--set-rotate` | int | Number field (integer) with suggestions (0, 90, 180, 270) — “Set rotation (0/90/180/270)” | ✅ |

## Surgical tools

### `extract` — Extract content stream

Extract a page's content stream. Without an output file it is shown as text.

| CLI argument | Type / default | Android control | Status |
|---|---|---|---|
| `<INPUT>` (positional) | in_file, required | File picker (Storage Access Framework) — “Input PDF” | ✅ |
| `--page` / `-p` | int, default `1` | Number field (integer) — “Page number (from 1)” | ✅ |
| `--pages` | text | Text field — “Page range, e.g. 1,3,5-8” | ✅ |
| `--all-pages` | switch | Switch — “All pages” | ✅ |
| `--output` / `-o` | out_file_opt, default `content.txt` | Switch “write to file” + file-name field → Save / Share — “Save raw stream to file (single page only)” | ✅ |

### `import` — Import content stream

Replace a page's content with a content-stream text file.

| CLI argument | Type / default | Android control | Status |
|---|---|---|---|
| `<INPUT_PDF>` (positional) | in_file, required | File picker (Storage Access Framework) — “Input PDF” | ✅ |
| `<OUTPUT_PDF>` (positional) | out_file, required, default `output.pdf` | Output file-name field → result saved via “Save” (SAF) / Share — “Output PDF file name” | ✅ |
| `--page` / `-p` | int, default `1` | Number field (integer) — “Page number (from 1)” | ✅ |
| `--stream-file` / `-s` | in_file, required | File picker (Storage Access Framework) — “Content-stream text file” | ✅ |
| `--strip-whitespace` | switch | Switch — “Strip blank lines before import” | ✅ |

### `list-ops` — List operators

List / filter page operators with categories, stats and byte offsets.

| CLI argument | Type / default | Android control | Status |
|---|---|---|---|
| `<INPUT>` (positional) | in_file, required | File picker (Storage Access Framework) — “Input PDF” | ✅ |
| `--page` / `-p` | int, default `1` | Number field (integer) — “Page number (from 1)” | ✅ |
| `--category` / `-c` | text | Text field with suggestions (gstate, special, path, paint, clip, textobj, textstate, textpos, textshow, type3, color, shading, inline, xobject, marked, compat) — “Category filter” | ✅ |
| `--op` | list | Repeatable value list (add / remove rows) — “Operators (e.g. Tj, TJ)” | ✅ |
| `--stats` | switch | Switch — “Operator statistics” | ✅ |
| `--offsets` | switch | Switch — “Byte offsets” | ✅ |
| `--xobject` | text | Text field — “Parse Form XObject (e.g. Fm0)” | ✅ |
| `--all-pages` | switch | Switch — “All pages” | ✅ |

### `delete-ops` — Delete operators

Delete page operators by index range.

| CLI argument | Type / default | Android control | Status |
|---|---|---|---|
| `<INPUT>` (positional) | in_file, required | File picker (Storage Access Framework) — “Input PDF” | ✅ |
| `<OUTPUT>` (positional) | out_file, required, default `output.pdf` | Output file-name field → result saved via “Save” (SAF) / Share — “Output PDF file name” | ✅ |
| `--page` / `-p` | int, default `1` | Number field (integer) — “Page number (from 1)” | ✅ |
| `--range` | fixed ×2 | Row of 2 number fields — “Range: start end” | ✅ |
| `--skip` | list | Repeatable value list (add / remove rows) — “Indices to skip (keep)” | ✅ |

### `replace` — Replace text in stream

Search and replace a string in the content stream (optionally regex).

| CLI argument | Type / default | Android control | Status |
|---|---|---|---|
| `<INPUT>` (positional) | in_file, required | File picker (Storage Access Framework) — “Input PDF” | ✅ |
| `<OUTPUT>` (positional) | out_file, required, default `output.pdf` | Output file-name field → result saved via “Save” (SAF) / Share — “Output PDF file name” | ✅ |
| `--page` / `-p` | int, default `1` | Number field (integer) — “Page number (from 1)” | ✅ |
| `--old` | text, required | Text field — “Old string” | ✅ |
| `--new` | text | Text field — “New string (blank = delete)” | ✅ |
| `--regex` / `-r` | switch | Switch — “Regex mode” | ✅ |

### `patch-op` — Patch operator

Change the operands of the operator at an index (text / color / position…).

| CLI argument | Type / default | Android control | Status |
|---|---|---|---|
| `--input` / `-i` | in_file, required | File picker (Storage Access Framework) — “Input PDF” | ✅ |
| `--output` / `-o` | out_file, required, default `output.pdf` | Output file-name field → result saved via “Save” (SAF) / Share — “Output PDF file name” | ✅ |
| `--page` / `-p` | int, default `1` | Number field (integer) — “Page number (from 1)” | ✅ |
| `--obj-id` | int | Number field (integer) — “Object ID (overrides page)” | ✅ |
| `--index` | int, required | Number field (integer) — “Operator index (from list-ops, 0-based)” | ✅ |
| `--operator` | text | Text field — “Verify operator name (e.g. rg, Td, Tj)” | ✅ |
| `--operands` | list | Repeatable value list (add / remove rows) — “New operands” | ✅ |
| `--xobject` | text | Text field — “Target Form XObject (e.g. Fm0)” | ✅ |

### `insert-op` — Insert operator

Insert a new operator at a position in the content stream.

| CLI argument | Type / default | Android control | Status |
|---|---|---|---|
| `--input` / `-i` | in_file, required | File picker (Storage Access Framework) — “Input PDF” | ✅ |
| `--output` / `-o` | out_file, required, default `output.pdf` | Output file-name field → result saved via “Save” (SAF) / Share — “Output PDF file name” | ✅ |
| `--page` / `-p` | int, default `1` | Number field (integer) — “Page number (from 1)” | ✅ |
| `--obj-id` | int | Number field (integer) — “Object ID (overrides page)” | ✅ |
| `--index` | int, required | Number field (integer) — “Insert before index (0 = start)” | ✅ |
| `--operator` | text, required | Text field — “Operator (e.g. rg, Td, Tj, cm)” | ✅ |
| `--operands` | list | Repeatable value list (add / remove rows) — “Operands” | ✅ |
| `--xobject` | text | Text field — “Target Form XObject (e.g. Fm0)” | ✅ |

### `del-res` — Delete resource

Remove a resource from the page.

| CLI argument | Type / default | Android control | Status |
|---|---|---|---|
| `<INPUT>` (positional) | in_file, required | File picker (Storage Access Framework) — “Input PDF” | ✅ |
| `<OUTPUT>` (positional) | out_file, required, default `output.pdf` | Output file-name field → result saved via “Save” (SAF) / Share — “Output PDF file name” | ✅ |
| `--page` / `-p` | int, default `1` | Number field (integer) — “Page number (from 1)” | ✅ |
| `--res-type` | text, required | Text field with suggestions (XObject, Font, ExtGState, ColorSpace, Pattern, Shading, Properties) — “Resource type” | ✅ |
| `--res-name` | text, required | Text field — “Resource name (e.g. F1, Im0)” | ✅ |

### `extract-image` — Extract image

Extract an image resource (JPEG streams are saved as-is, others decoded raw).

| CLI argument | Type / default | Android control | Status |
|---|---|---|---|
| `<INPUT>` (positional) | in_file, required | File picker (Storage Access Framework) — “Input PDF” | ✅ |
| `--page` / `-p` | int, default `1` | Number field (integer) — “Page number (from 1)” | ✅ |
| `--res-name` | text, required | Text field — “Resource name (e.g. Im0)” | ✅ |
| `--output` / `-o` | out_file, required, default `image.jpg` | Output file-name field → result saved via “Save” (SAF) / Share — “Output image file name” | ✅ |

### `set-obj` — Set object key

Directly modify a key of any object's dictionary.

| CLI argument | Type / default | Android control | Status |
|---|---|---|---|
| `<INPUT>` (positional) | in_file, required | File picker (Storage Access Framework) — “Input PDF” | ✅ |
| `<OUTPUT>` (positional) | out_file, required, default `output.pdf` | Output file-name field → result saved via “Save” (SAF) / Share — “Output PDF file name” | ✅ |
| `--id` | int, required | Number field (integer) — “Object ID” | ✅ |
| `--key` | text, required | Text field — “Key (without /)” | ✅ |
| `--value` | text, required | Text field — “Value” | ✅ |

## Document organization

### `merge` — Merge PDFs

Merge several PDFs in order. Page ranges: none = all pages; one = same range for all; N = one per file.

| CLI argument | Type / default | Android control | Status |
|---|---|---|---|
| `<INPUTS>` (positional) | in_files, required | Multi-file picker with reorder ▲▼ / remove — “Input PDFs (in order)” | ✅ |
| `--pages` | list | Repeatable value list (add / remove rows) — “Page ranges (e.g. 1,3,5-8)” | ✅ |
| `--output` / `-o` | out_file, required, default `merged.pdf` | Output file-name field → result saved via “Save” (SAF) / Share — “Output PDF file name” | ✅ |

### `page-op` — Page operations

Delete, rotate, keep a subset of, or reorder pages.

| CLI argument | Type / default | Android control | Status |
|---|---|---|---|
| `<INPUT>` (positional) | in_file, required | File picker (Storage Access Framework) — “Input PDF” | ✅ |
| `<OUTPUT>` (positional) | out_file, required, default `output.pdf` | Output file-name field → result saved via “Save” (SAF) / Share — “Output PDF file name” | ✅ |
| `--delete` | list | Repeatable value list (add / remove rows) — “Delete pages” | ✅ |
| `--rotate` | list | Repeatable value list (add / remove rows) — “Rotate rules page:angle (e.g. 1:90)” | ✅ |
| `--keep` | list | Repeatable value list (add / remove rows) — “Keep only these pages” | ✅ |
| `--reorder` | list | Repeatable value list (add / remove rows) — “New page order (e.g. 3, 1, 2)” | ✅ |

### `page-info` (setting boxes / rotation)
Same screen as in Diagnostics — see above.

### `auto-outline` — Auto outline

Generate bookmarks for a PDF without one (one per page, or from detected headings).

| CLI argument | Type / default | Android control | Status |
|---|---|---|---|
| `<INPUT>` (positional) | in_file, required | File picker (Storage Access Framework) — “Input PDF” | ✅ |
| `<OUTPUT>` (positional) | out_file, required, default `output.pdf` | Output file-name field → result saved via “Save” (SAF) / Share — “Output PDF file name” | ✅ |
| `--title-prefix` | text | Text field — “Title prefix” | ✅ |
| `--detect-headings` | switch | Switch — “Detect page headings as titles” | ✅ |
| `--hierarchical` | switch | Switch — “Hierarchical (chapter/section numbering)” | ✅ |
| `--preview-headings` | switch | Switch — “Preview headings only (no output)” | ✅ |
| `--min-font-size` | float, default `16` | Number field (decimal) — “Min heading font size” | ✅ |
| `--max-per-page` | int, default `1` | Number field (integer) — “Max headings per page” | ✅ |
| `--chapter-pattern` | text | Text field — “Level-1 regex” | ✅ |
| `--section-pattern` | text | Text field — “Level-2 regex” | ✅ |
| `--subsection-pattern` | text | Text field — “Level-3 regex” | ✅ |
| `--fallback-to-pages` | switch | Switch — “Fall back to one bookmark per page” | ✅ |
| `--force` | switch | Switch — “Force overwrite existing outline” | ✅ |

## Not ported

Nothing. Every subcommand, flag and option of the original is available.
