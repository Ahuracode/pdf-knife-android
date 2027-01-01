# AUDIT — PDF Knife for Android 0.3.2

<div dir="rtl">

## خلاصه (فارسی)

این سند نتیجه بازبینی کامل نسخه اندروید در برابر ابزار اصلی [zeromoul/pdf-knife](https://github.com/zeromoul/pdf-knife) است: آیا **همه** قابلیت‌ها وجود دارند و آیا **واقعاً کار می‌کنند**.

- **کامل بودن:** هر ۲۷ دستور و هر ۱۶۶ گزینه به‌علاوه گزینه سراسری `--password` در رابط کاربری هستند. یک آزمون JVM همه ۱۹۳ مقدار را از فرم‌های واقعی برنامه پر می‌کند، خط فرمان را با `ArgBuilder` خود برنامه می‌سازد و آزمون Rust هر خط فرمان را با تعریف clap اصلی تجزیه و مقدار هر گزینه را مقایسه می‌کند (۱۹۳ از ۱۹۳ ✅).
- **کارکرد:** ۱۵۱ مورد آزمون، هر ۲۷ دستور را از طریق همان ورودی JNI که برنامه صدا می‌زند روی PDFهای آزمایشی ساخته‌شده (متن، واترمارک متنی چرخیده و کم‌رنگ، `/Artifact /Watermark`، حاشیه‌نویسی Watermark/Stamp، تصویر با SMask، فرم با نام کلیدواژه، فهرست نشانک، فایل رمزدار، چندصفحه‌ای) اجرا می‌کنند و **اثر** را در فایل خروجی بررسی می‌کنند (واترمارک واقعاً حذف شده، تعداد صفحات، چرخش، قابل خواندن بودن خروجی با lopdf و…). نتیجه: **۱۵۱ از ۱۵۱ موفق**.
- **برابری با نسخه اصلی:** همه موارد با باینری ساخته‌شده از سورس دست‌نخورده نسخه اصلی هم اجرا شدند: **۱۲۶ مورد کاملاً یکسان** (متن خروجی و همه فایل‌های تولیدی بایت‌به‌بایت) و ۲۵ مورد فقط به‌دلیل چهار اصلاح باگ زیر متفاوت‌اند (در نسخه اصلی خطا می‌دهند یا نتیجه نادرست دارند).
- **روی دستگاه:** آزمون‌های instrumented روی شبیه‌ساز اندروید ۱۱ (API 30، x86_64) در CI: اجرای برنامه، باز شدن صفحه هر ۲۷ ابزار، اجرای واقعی از طریق رابط کاربری و JNI برای حذف واترمارک، ادغام، تحلیل، پاک‌سازی، عملیات صفحه و اطلاعات سند، ثبت گزارش و خروجی Markdown، پوشاندن گذرواژه، راهنما، و نمایش راست‌به‌چپ فارسی.
- **حذف خودکار هوشمند (۰٫۳٫۰):** دستور تازه `auto-clean` با ۱۶ گزینه هم در همه این آزمون‌ها هست (۲۱۰ از ۲۱۰ مقدار فرم ← clap؛ ۱۵۷ از ۱۵۷ مورد عملکردی)، به‌علاوه ۱۱ آزمون موتور تصمیم‌گیری و یک آزمون کامل روی شبیه‌ساز — بخش «حذف خودکار هوشمند» را ببینید.
- **هیچ دستوری کار نکردنی باقی نمانده است.** چهار باگ در هسته پیدا و اصلاح شد (جدول «باگ‌ها»).
- **نسخه ۰٫۳٫۱:** متن فارسی PDF به ترتیب درست (راست‌به‌چپ) استخراج می‌شود و همه خروجی‌های هسته انگلیسی است (قبلاً چینی)؛ ۱۶۰ از ۱۶۰ مورد عملکردی، ۴ آزمون فارسی/راست‌به‌چپ و بررسی نبودِ متن چینی در همه خروجی‌ها.

</div>

## Summary (English)

- **Completeness:** all 27 commands, all 166 options and the global `--password` are in the UI. A JVM test fills **every** option of every real tool form, builds the argv with the app's own `ArgBuilder`, and a Rust test parses each argv with the original clap definition and compares every value: **193/193 ✅**.
- **Function:** 151 cases run all 27 commands through the JNI entry point used by the app (`pdfknife::run_captured`) on generated test PDFs and verify the **effect** on the output (watermark really gone, page counts, rotation, boxes, outline entries, output parses with lopdf…): **151/151 pass**.
- **Upstream parity:** every case is also run with a binary built from the untouched upstream source on identical inputs: **126 byte-identical** (captured text + every produced file); the other 25 differ only because of the 4 bug fixes below (upstream fails or produces a wrong result there).
- **On device:** instrumented tests on an Android 11 emulator (API 30, x86_64) in CI — see “On-device tests”.
- **Smart Auto Remove (0.3.0):** the new `auto-clean` command (16 options) is covered by all of the above (210/210 form values → clap, 157/157 functional cases), plus 11 decision-engine tests and a full emulator run — see “Smart Auto Remove”.
- **No command is left non-working.** Four core bugs were found and fixed.
- **0.3.2 (Persian output):** every functional case runs in Persian (default) and with `--lang=en`: no English message text in Persian output and vice versa, same exit status and same produced files; every `--help` in both languages; catalog coverage test for all help texts; language selection tests (`persian_rtl.rs::output_language_selection`).
- **0.3.1 (Persian text, English output):** 160/160 functional cases (3 new Persian cases) with a no-Chinese check on every output and every `--help`; 4 Persian RTL tests (`android-bridge/tests/persian_rtl.rs`) and 7 core unit tests; upstream parity 133 identical + 21 differing only by port fixes F1–F6 (exit status and produced files compared; output text is English since F5). See `CHANGELOG.md` and `core/UPSTREAM.md`.

## Method

| Layer | What | Where |
|---|---|---|
| Re-diff against upstream | Upstream `zeromoul/pdf-knife` @ `0f06fdbb` (still the latest commit on 2027-01-01). `core/src/cli.rs` = upstream `main.rs` (only `pub` + entry points); every subcommand/argument of clap ↔ `spec/spec.py` (kind, flag, positional, arity). | `android-bridge/tests/spec_coverage.rs` |
| UI → argv | Every option of every form filled like a user would (values with spaces, leading `-`, negatives, lists, fixed tuples, secret) → app `ArgBuilder` → original clap parser; each clap argument must receive exactly the typed value. | `app/src/test/…/ArgBuilderAllOptionsTest.kt` + `android-bridge/tests/ui_argv.rs` |
| Functional | 151 cases, all 27 commands, option combinations (each of the 8 watermark detectors alone, combined, `--dry-run`, opacity threshold both ways, keywords, 3 stream-search syntaxes + resource streams, `--res-del`/`--res-skip`, each sanitize flag, merge with shared/per-file `--pages`, page-op delete/rotate/keep/reorder, patch/insert by page/xobject/obj-id, regex replace, set-obj value kinds, extract/import round trip, extract-image JPEG + raw, page-info set-box/negative rect/set-rotate, outline depth, auto-outline every option, encrypted input + `--password`, expected-error cases). | `android-bridge/tests/functional.rs` |
| Upstream parity | Same cases through the pristine upstream binary (built in CI from the upstream commit); text output and produced files compared. | CI step “Functional audit with upstream parity” |
| Fixtures | Generated by code (no opaque binaries): `basic` (5 pages, Info, image, JPEG, rotated low-opacity text watermark), `watermarks` (all 8 kinds + `/Artifact /Watermark` + normal content that must survive + Watermark/Stamp/Text annotations + AcroForm keyword field), `secure` (OpenAction JS, page AA, URI link, signature, filled form, XMP, Perms), `outline`, `book` (headings), `encrypted` (RC4-128, user password), `raw` (uncompressed streams), `introt` (integer rotation). | `android-bridge/tests/common/mod.rs`, `cargo run --example make_fixtures` |
| On device | Emulator API 30 x86_64 (reactivecircus/android-emulator-runner), real APK + JNI. | `app/src/androidTest/`, `.github/scripts/instrument.sh` |

## Per-command results

| # | Command | Group | Options in UI | UI→argv→clap | Functional cases (pass) | Same as upstream | Emulator |
|---|---|---|---|---|---|---|---|
| 1 | `auto-clean` | Smart one-click | ✅ 16 + `--password` | ✅ | ✅ 6/6 | n/a (Android-port command) | ✅ UI run |
| 2 | `remove-watermark` | Smart one-click | ✅ 20 + `--password` | ✅ | ✅ 31/31 | 29/31 (others: fix F1, F2) | ✅ UI run |
| 3 | `sanitize` | Smart one-click | ✅ 9 + `--password` | ✅ | ✅ 10/10 | 7/10 (others: fix F2, F2+F3) | ✅ UI run |
| 4 | `analyze` | Smart one-click | ✅ 4 + `--password` | ✅ | ✅ 4/4 | 4/4 | ✅ UI run |
| 5 | `list-res` | Diagnostics | ✅ 7 + `--password` | ✅ | ✅ 6/6 | 4/6 (others: fix F2) | ✅ screen |
| 6 | `list-images` | Diagnostics | ✅ 4 + `--password` | ✅ | ✅ 3/3 | 3/3 | ✅ screen |
| 7 | `list-annots` | Diagnostics | ✅ 4 + `--password` | ✅ | ✅ 3/3 | 3/3 | ✅ screen |
| 8 | `font-info` | Diagnostics | ✅ 7 + `--password` | ✅ | ✅ 4/4 | 4/4 | ✅ screen |
| 9 | `doc-info` | Diagnostics | ✅ 1 + `--password` | ✅ | ✅ 3/3 | 3/3 | ✅ UI run |
| 10 | `outline` | Diagnostics | ✅ 2 + `--password` | ✅ | ✅ 3/3 | 3/3 | ✅ screen |
| 11 | `obj` | Diagnostics | ✅ 5 + `--password` | ✅ | ✅ 5/5 | 4/5 (others: fix F2) | ✅ screen + JNI run |
| 12 | `hex-view` | Diagnostics | ✅ 4 + `--password` | ✅ | ✅ 3/3 | 3/3 | ✅ screen |
| 13 | `text-info` | Diagnostics | ✅ 3 + `--password` | ✅ | ✅ 4/4 | 0/4 (others: fix F1) | ✅ screen |
| 14 | `inspect` | Diagnostics | ✅ 8 + `--password` | ✅ | ✅ 4/4 | 0/4 (others: fix F1) | ✅ screen |
| 15 | `page-info` | Diagnostics | ✅ 7 + `--password` | ✅ | ✅ 7/7 | 7/7 | ✅ screen + JNI run |
| 16 | `extract` | Surgical tools | ✅ 5 + `--password` | ✅ | ✅ 5/5 | 5/5 | ✅ screen + JNI run |
| 17 | `import` | Surgical tools | ✅ 5 + `--password` | ✅ | ✅ 2/2 | 2/2 | ✅ screen |
| 18 | `list-ops` | Surgical tools | ✅ 8 + `--password` | ✅ | ✅ 6/6 | 5/6 (others: fix F2) | ✅ screen |
| 19 | `delete-ops` | Surgical tools | ✅ 5 + `--password` | ✅ | ✅ 3/3 | 3/3 | ✅ screen |
| 20 | `replace` | Surgical tools | ✅ 6 + `--password` | ✅ | ✅ 4/4 | 4/4 | ✅ screen |
| 21 | `patch-op` | Surgical tools | ✅ 8 + `--password` | ✅ | ✅ 5/5 | 4/5 (others: fix F2+F4) | ✅ screen |
| 22 | `insert-op` | Surgical tools | ✅ 8 + `--password` | ✅ | ✅ 4/4 | 3/4 (others: fix F2+F4) | ✅ screen |
| 23 | `del-res` | Surgical tools | ✅ 5 + `--password` | ✅ | ✅ 2/2 | 2/2 | ✅ screen |
| 24 | `extract-image` | Surgical tools | ✅ 4 + `--password` | ✅ | ✅ 4/4 | 2/4 (others: fix F2) | ✅ screen |
| 25 | `set-obj` | Surgical tools | ✅ 5 + `--password` | ✅ | ✅ 5/5 | 5/5 | ✅ screen |
| 26 | `merge` | Document organization | ✅ 3 + `--password` | ✅ | ✅ 4/4 | 4/4 | ✅ UI run |
| 27 | `page-op` | Document organization | ✅ 6 + `--password` | ✅ | ✅ 7/7 | 7/7 | ✅ UI run |
| 28 | `auto-outline` | Document organization | ✅ 13 + `--password` | ✅ | ✅ 10/10 | 6/10 (others: fix F1) | ✅ screen |

*Options in UI* = subcommand options + the global password field present on every form. *Same as upstream* = identical captured text **and** identical output files vs. the pristine upstream binary.
Emulator: *UI run* = navigated, configured and run through the real UI and JNI, output verified; *screen + JNI run* = screen opened and the command run on-device through the JNI bridge (used to verify outputs); *screen* = the tool screen opens, form + `--help` present.

## Smart Auto Remove / حذف خودکار هوشمند (0.3.0)

<div dir="rtl">

حالت تازه «حذف خودکار هوشمند» (دستور `auto-clean`) این‌گونه آزموده شد:

- **موتور تصمیم‌گیری** (۱۱ آزمون Rust در `android-bridge/tests/auto_clean.rs`): سازگاری ماتریس AHP (CR = ۰٫۰۱۰)، یکنوایی TOPSIS، گروه‌بندی DBSCAN با جابه‌جایی کم؛ روی فایل‌های آزمایشی ساختگی: پاصفحه برند به سبک InDesign (دو Form XObject + متن URL روی صفحات ۲ تا ۸، با متن اصلی درون `/PlacedPDF`، عنوان متفاوت هر صفحه، شماره صفحه و زبانه تزئینی جابه‌جاشونده) ← دقیقاً ۳ مورد پیشنهادی و حذف در یک دور با متن اصلی دست‌نخورده؛ لوگوی تکراری + واترمارک مورب شفاف؛ واترمارک Artifact + مهر + متن شفاف تک‌صفحه‌ای (یادداشت عادی حفظ می‌شود)؛ فایل کنترل و فایل با متن متغیر ← **هیچ مورد پیشنهادی یا «بپرس»** (بدون مثبت کاذب)؛ شماره صفحه فقط با کلید مربوط؛ تشخیص آسیب راهبردی که متن اصلی را پاک کند.
- **خط فرمان**: ۶ مورد در ممیزی عملکردی (همراه فایل رمزدار و همه گزینه‌ها).
- **روی دستگاه**: آزمون `AutoUiTest` کل مسیر را از رابط کاربری اجرا می‌کند (جزئیات پایین).
- **فایل واقعی کاربر** (کتابچه ۱۶ صفحه‌ای InDesign، منتشر نمی‌شود): سه عنصر پاصفحه برند در صفحات ۲ تا ۱۶ (۴۵ بلوک) پیشنهاد و در یک دور حذف شدند، هیچ چیز دیگری پیشنهاد نشد، متن اصلی دست‌نخورده ماند و در رندر صفحات فقط ۵٪ پایینی صفحه تغییر کرد.

</div>

| Check | Where | Result |
|---|---|---|
| AHP consistency ratio < 0.1, weight order; TOPSIS bounds + monotonicity; DBSCAN drift grouping | `auto_clean.rs` | ✅ CR = 0.010 |
| Brand footer (InDesign-like `Fm0`/`Fm1` + URL text, pages 2-8) → exactly 3 recommended; titles, page numbers, drifting tab kept | `auto_clean.rs` | ✅ |
| Removal of the brand footer: 1 pass, body blocks/text runs changed = 0, page count 8 → 8, Markdown report | `auto_clean.rs`, `functional.rs` | ✅ |
| Repeated logo image + diagonal transparent “CONFIDENTIAL” | `auto_clean.rs` | ✅ |
| `/Artifact /Watermark` + Stamp annotation + transparent “SAMPLE” (note annotation kept) | `auto_clean.rs` | ✅ |
| Control file and per-page varying body → no recommended / ask candidate, nothing written | `auto_clean.rs`, `functional.rs` | ✅ |
| Page numbers only with `--include-page-numbers`; `--select` / `--exclude`; `--dry-run` | `auto_clean.rs`, `functional.rs` | ✅ |
| A strategy that deletes the clipped body is measured as damage (→ rollback) | `auto_clean.rs` | ✅ |
| Encrypted input with `--password`; invalid `--band` rejected; all 16 options | `functional.rs` | ✅ |
| Every UI option of the `auto-clean` form reaches clap | `ArgBuilderAllOptionsTest` + `ui_argv.rs` | ✅ |
| End-to-end through the UI on the emulator | `AutoUiTest` | see “On-device tests” |
| Real user PDF (16 pages, InDesign, opaque brand footer; not committed) | local run | ✅ 3 candidates × 15 pages removed, nothing else, body text identical (PyMuPDF text diff = only the 3 brand strings per page), pixel diff only in the bottom 5 % |

Algorithm: [docs/AUTO_ALGORITHM.md](docs/AUTO_ALGORITHM.md).

## Bugs found and fixed

| # | Where | Bug | Effect before | Fix |
|---|---|---|---|---|
| F1 | core (upstream) | Numeric values read with lopdf `as_f32()` (Real only). | Integer operands such as `12 Tf`, `72 700 Td`, `/ca 0`, `0 1 -1 0 x y cm` read as 0/default: `text-info` showed every position as (0,0) and size 12; `auto-outline --detect-headings` found no headings in typical PDFs; `inspect` wrong; integer-rotated or opacity-0 watermarks missed. | `as_float()` (Integer or Real). |
| F2 | core (upstream, lopdf 0.39) | `decompressed_content()` errors on a stream without `/Filter`. | `Error: missing required dictionary key "Filter"` from `obj --stream`, `list-res --show-stream`, `list-ops/patch-op/insert-op --xobject`, `extract-image` (raw), `font-info --cmap`; silent misses in watermark form-content check, `--search-resource-streams`, ToUnicode maps, `sanitize --flatten-forms`. | Unfiltered streams are returned as-is (`util::DecodedContent`). |
| F3 | core (upstream) | `sanitize` (default mode) removed annotations before flattening forms. | Filled-in form values lost instead of flattened. | Flatten/remove forms first. |
| F4 | core (upstream) | `patch-op`/`insert-op` on an object/XObject stream kept the old `/Length`. | Corrupt output object (read back as a dictionary) when the new stream was not re-compressed. | `set_plain_content()` updates `/Length`. |
| A1 | app | `list-res --query` labelled “keyword (name or type)” | Misleading: it only matches resource names. | Label + help + guide corrected. |
| A2 | app | Guide search kept the old scroll position | After opening the guide at a tool's section, a new search showed its results above the visible area (the result count was off-screen). | A new search scrolls to the top (found by the emulator test). |
| A3 | CI | Bridge tests ran with captured output in parallel | The process-wide stdout/stderr redirect of the bridge requires `--nocapture` and serial runs. | CI runs `--nocapture --test-threads=1`. |

All core fixes are marked `Android-port fix` in the source and listed in `core/UPSTREAM.md`.

## Known upstream behaviour (unchanged, documented in the guide)

- `remove-watermark` processes page 1 unless `--pages`/`--all-pages`; form watermarks are removed document-wide.
- Using only `--stream-search`/`--res-del`/`--res-skip` turns the 8 automatic detectors off.
- Content detectors skip `q…Q` blocks longer than 200 operators.
- Keywords affect annotations and form fields only.
- `list-res --query` matches resource names; `outline --depth` counts from 0; `del-res` needs a direct `/Resources` dictionary; `auto-outline` treats short lines above y = 740 as running headers; `replace` writes no file when nothing matches; `sanitize --remove-perms` only acts on encrypted files.
- Reports are printed in Chinese (as the original); the guide translates the common terms.

## On-device tests

Run in CI on every push (job “Instrumented tests”, Android 11 / API 30 x86_64 emulator, real debug APK with the
native library; run [53156349428](https://github.com/Ahuracode/pdf-knife-android/actions/runs/53156349428)): **OK (14 tests)**.

| Test class | Test | Result |
|---|---|---|
| AppUiTest | runsAreLoggedAndExportedAsMarkdown | PASS |
| AppUiTest | removeWatermarkThroughTheUi | PASS |
| AppUiTest | everyToolScreenAndEveryOtherScreenOpens | PASS |
| AppUiTest | analyzeThroughTheUi | PASS |
| AppUiTest | mergeThroughTheUi | PASS |
| AppUiTest | sanitizeThroughTheUi | PASS |
| AppUiTest | failedRunIsCaughtAndLoggedAsError | PASS |
| AppUiTest | cliHelpButtonRunsOriginalHelp | PASS |
| AppUiTest | passwordIsMaskedInLogs | PASS |
| AppUiTest | nativeLibraryLoadsAndCoreVersion | PASS |
| AppUiTest | pageOpThroughTheUiTyping | PASS |
| AppUiTest | helpOpensTheToolSectionAndSearches | PASS |
| AutoUiTest | smartAutoRemoveEndToEnd | PASS |
| PersianRtlTest | persianLocaleRendersRtl | PASS |

What they check:
- **App launch / native core:** `libpdfknife.so` loads, core version 0.3.0, home screen renders.
- **Every screen:** all 28 tool screens (27 upstream + `auto-clean`) open from their home-screen card (form, guide button and `--help` button present), plus Guide, Logs, Raw command, Settings.
- **End-to-end through the real UI + JNI** on the bundled `sample.pdf` / `watermarks.pdf` (generated fixtures):
  `remove-watermark --all-pages` (watermark text gone from all 5 pages, body text kept), `merge` (5 + 2 = 7 pages),
  `analyze`, `sanitize` (AcroForm removed), `page-op` (page typed into the form through the keyboard, delete + rotate → 4 pages, page 1 rotated 90°),
  `doc-info`; the original `--help` button.
- **Logs:** each run is logged with argv, input file + size, exit code and output; the Logs list and detail screen open; Markdown export
  contains the header, the fenced command and the metadata table; the password typed into a form is stored only as `••••`;
  a failing run (missing input) is caught, shown as failed and logged at ERROR level.
- **Smart Auto Remove (AutoUiTest, Persian UI):** home button → full analysis (analyze, doc-info, list-res, list-ops, text-info, page-info, outline, list-annots, list-images, font-info + `auto-clean --dry-run`, all exit 0) → exactly 3 recommended candidates on pages 2-8, pre-selected, with ≥ 3 reasons, confidence, thumbnail and a before/after preview rendered with `PdfRenderer` → untick + “select all recommended” → removal → report: verification passed (8 → 8 pages, body text intact), removals on pages 2-8, pixel check OK (no page with > 0.2 % changed pixels outside the removed boxes); brand strings gone from the output, body and titles kept; run logged, Markdown export contains the auto-run report.
- **Guide:** the tool's help button opens the guide at that tool's section; search shows results.
- **Persian / RTL:** with the in-app language set to فارسی the configuration and window are right-to-left, tool titles and the guide are Persian.

## Reproduce

```bash
cargo test --workspace -- --nocapture --test-threads=1                       # coverage, smoke, panic, functional (157), auto-clean engine
UPSTREAM_PDF_KNIFE=/path/to/upstream/pdf-knife \
  cargo test -p pdfknife-android-bridge --test functional -- --nocapture --test-threads=1   # + parity
./gradlew testDebugUnitTest                                                   # JVM: argv of every option, logs, guide
UI_ARGV_SAMPLES=$PWD/app/build/ui-argv/samples.json cargo test -p pdfknife-android-bridge --test ui_argv -- --nocapture
./gradlew connectedDebugAndroidTest                                           # device / emulator
python3 spec/audit_table.py                                                   # the table above
```
