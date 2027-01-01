# Smart Auto Remove — algorithm / الگوریتم حذف خودکار هوشمند

Code: `core/src/cmd/auto/` (`interp.rs` → `engine.rs` → `apply.rs`, entry `mod.rs`), CLI `pdf-knife auto-clean`,
tests `android-bridge/tests/auto_clean.rs`, app `app/src/main/java/com/ahuracode/pdfknife/auto/`.

<div dir="rtl">

## خلاصه فارسی

حذف خودکار هوشمند با چند قاعده ثابت تصمیم نمی‌گیرد؛ یک خط لوله هشت‌مرحله‌ای است:

1. **تفسیر محتوا** — جریان محتوای هر صفحه با پشته وضعیت گرافیکی (CTM، شفافیت ca/CA، رنگ، ماتریس متن، فونت) اجرا می‌شود. برای هر عملگر رسم، کادر واقعی روی صفحه حساب می‌شود؛ Form XObjectها به‌صورت بازگشتی تفسیر می‌شوند (کادر محتوای واقعی، نه /BBox که اغلب کل صفحه است)، متن با ToUnicode رمزگشایی می‌شود.
2. **بلوک‌بندی** — صفحه به واحدهای قابل حذف تقسیم می‌شود: گروه q…Q، شیء متن BT…ET، مسیر، Do، تصویر درون‌خطی، بخش Artifact/Watermark. ظرف‌های متن اصلی (BDC مثل `/PlacedPDF` و گروه‌های q…Q با ناحیه برش بزرگ و محتوای زیاد) شکافته می‌شوند و بلوک‌های داخلشان «درون ناحیه برش متن اصلی» علامت می‌خورند.
3. **خوشه‌بندی بدون نظارت** — بلوک‌ها با هش ساختاری (عملگرها، منابع حل‌شده با هش محتوا، رشته‌ها؛ بدون مختصات) گروه می‌شوند و هر گروه با **DBSCAN** (ε = تلرانس، پیش‌فرض ۱۲ پوینت، minPts = ۲) روی مرکز و اندازه کادر تفکیک می‌شود؛ پس تکرارهایی با جابه‌جایی کم یک خوشه‌اند و تکرارهای دور از هم جدا. متن‌های متغیر در نوار بالا/پایین بر اساس «جایگاه» (همان فونت و اندازه، همان ارتفاع) خوشه می‌شوند تا شماره صفحه و عنوان جاری شناخته شوند.
4. **بردار ویژگی ۲۰تایی** برای هر خوشه (جدول پایین).
5. **مدل احتمالاتی** — P = σ(b + Σ wᵢ·fᵢ)، وزن‌ها لگاریتم نسبت درست‌نمایی به سبک بیز ساده؛ سهم هر ویژگی (wᵢ·fᵢ) همان «دلایل» در برنامه است.
6. **تصمیم چندمعیاره** — TOPSIS روی ۶ معیار با وزن‌های AHP (بردار ویژه اصلی ماتریس مقایسه زوجی، CR = ۰٫۰۱۰ < ۰٫۱).
7. **سه گروه** — اطمینان = ۰٫۷۵·P + ۰٫۲۵·C؛ وتوی ایمنی برای محتوای متغیر، درون ناحیه برش یا ناحیه بزرگ مات (مگر برچسب صریح واترمارک). ≥۰٫۷۰ «حذف خودکار»، ≥۰٫۴۵ «بپرس»، کمتر «نگه‌دار».
8. **جستجوی پرتویی راهبرد حذف + چند دور + راستی‌آزمایی** — تابع هدف J = شواهد حذف‌شده − ۱۰·آسیب به متن اصلی − هزینه؛ هر حالت با آسیب برگشت داده می‌شود؛ پس از هر دور خروجی دوباره تحلیل می‌شود (حداکثر ۵ دور)؛ در پایان تعداد صفحات، سالم بودن فایل، مقایسه چندمجموعه‌ای متن و بلوک‌های متن اصلی و (در برنامه) مقایسه پیکسلی بیرون از نواحی حذف‌شده.

</div>

## 1. Content interpreter (`interp.rs`)

Every page content stream is executed with a graphics-state stack (`q`/`Q`, `cm`, `gs` → `ca`/`CA`/SMask,
colour operators incl. `scn` with ICC/CMYK → RGB, text state `Tf Tc Tw Tz TL Ts`, text matrices `Tm Td TD T* ' "`).
For every painting operator the interpreter records its **page-space bounding box**, opacity, fill colour,
rotation angle, decoded text (ToUnicode via the core's CMap parser), raw string bytes and font base name:

* text: glyph advances from `/Widths` (simple fonts) or 0.55 em (Type0), box from −0.22 to +0.8 em through
  `Tm × CTM`; rotation = `atan2(b, a)` of the text rendering matrix;
* paths: all construction points through the CTM; `W n` records a clip box;
* images / inline images: the unit square through the CTM;
* Form XObjects: interpreted recursively (cached per object, depth ≤ 8) — the bbox of what the form
  **actually paints**, intersected with its `/BBox` (InDesign often sets `/BBox` to the whole page), its texts,
  fonts, minimum opacity, dominant colour and a content hash that includes nested resources;
* marked content: `/Artifact` with `/Subtype /Watermark` (or `/Type /Watermark`), `/Watermark` tags, `/OC`
  with an OCG/OCMD whose name contains a watermark word; `/Artifact /Pagination` (header/footer/page number).

### Blocks

The page is segmented (bracket matching for `q/Q`, `BT/ET`, `BDC|BMC/EMC`) into removable blocks: a
top-level `q…Q` group, a `BT…ET` text object, a path painted at top level, an XObject `Do`, an inline image,
a shading, or an artifact/watermark marked-content section. **Containers** are descended into instead of
becoming blocks: non-artifact marked content (e.g. `/PlacedPDF`) and `q…Q` groups that set a clip in their
first operators and hold ≥ 12 painting operators; their children get `inside_body_clip = 1`.
Each block gets a **structure hash** (operators, non-positional operands, strings, resolved resource hashes —
no translations) and an **exact hash** (everything).

## 2. Clustering

1. Group blocks of all pages by structure hash.
2. Inside each group run **DBSCAN** on `(cx, cy, w, h)` with Chebyshev distance, ε = `--tolerance` (12 pt),
   minPts = 2 (noise points become singleton clusters) — repeats drifting a few points merge, far repeats stay apart.
3. **Slot clustering** for text in the header/footer band that is not already a multi-page cluster: key
   = (fonts, glyph height, page-number-like?), DBSCAN on `cy` only. Slots with ≥ 2 pages and ≥ 2 distinct
   strings become `page_number` or `running_text` candidates.

Clusters on a single page are only kept when they carry strong evidence (tag, OCG, stamp, transparency with
rotation/pattern/area, or a URL/keyword in the band).

## 3. Features (f ∈ [0, 1])

| # | Feature | Definition | Weight wᵢ |
|---|---|---|---|
| 0 | coverage | pages with the element / total pages | +1.2 |
| 1 | repeated | 1 if ≥ 2 pages and coverage ≥ `--threshold` (0.6) | +1.0 |
| 2 | position_consistency | repeated · exp(−σ(centre)/ε) | +0.8 |
| 3 | header_footer_band | share of the bbox height inside the top/bottom `--band` (12 %) | +2.0 |
| 4 | area_share | bbox area / page area (used by #18) | 0 |
| 5 | transparency | 1 − minimum opacity | +3.0 |
| 6 | rotation | \|sin 2θ\| (diagonal = 1, 0°/90° = 0) | +2.5 |
| 7 | artifact_tag | 1 Artifact/Watermark, 0.6 Pagination artifact | +5.0 |
| 8 | ocg_watermark_layer | optional-content layer named like a watermark | +4.5 |
| 9 | identical_stream | repeated · share of occurrences with the modal exact hash | +0.8 |
| 10 | text_pattern | URL / e-mail / @handle / phone / keyword (built-in or `--keyword`) in text or XObject name | +2.2 |
| 11 | color_contrast | \|saturation − median body saturation\| | +0.8 |
| 12 | font_differs | share of the element's fonts used for < 3 % of the rest of the text | +0.8 |
| 13 | draw_order_extreme | max(0, 1 − 4·min(order, 1 − order)) | +0.6 |
| 14 | inside_body_clip | share of occurrences inside a body container | −3.5 |
| 15 | varies_per_page | slot clusters: (distinct − 1)/(n − 1) | −4.0 |
| 16 | annotation_stamp | Watermark/Stamp annotation (or FreeText with a keyword) | +4.5 |
| 17 | page_number | slot of page-number-like strings | +3.0 with `--include-page-numbers`, else −6.0 |
| 18 | large_opaque_area | area > 40 %, opaque, not rotated, not tagged | −2.5 |
| 19 | soft_mask | drawn with an SMask / image with SMask | +0.5 |

Bias b = −4.0. The weights are log-likelihood ratios ln P(f | decoration) / P(f | body) in the spirit of a
naive-Bayes classifier. They are **expert priors tuned on the synthetic fixture set** (not learned from a large
labelled corpus); the tests pin the behaviour that matters (see §8).

## 4. Probabilistic model

P = σ(b + Σ wᵢ fᵢ). The list of contributions wᵢ fᵢ sorted by magnitude is kept with every candidate and
shown in the app and reports as the **reasons** (e.g. `text_pattern +2.20, header_footer_band +2.00, coverage +1.13`).

## 5. AHP-weighted TOPSIS

Six criteria per candidate:

| Criterion | Value |
|---|---|
| repetition | coverage · (½ + ½·consistency) · (½ + ½·identity) (single-page: coverage) |
| location | header_footer_band |
| content_pattern | max(text_pattern, annotation_stamp, page_number if enabled) |
| style_anomaly | max(transparency, rotation (×½ unless faint/pattern), artifact, OCG, ½·soft_mask) |
| distinctness | mean(color_contrast, font_differs, draw_order_extreme) |
| body_safety | 1 − max(inside_body_clip, varies_per_page, large_opaque_area, page number when disabled) |

AHP pairwise matrix (Saaty scale):

|  | rep | loc | pat | style | dist | safety |
|---|---|---|---|---|---|---|
| repetition | 1 | 2 | 2 | 1 | 4 | 1/2 |
| location | 1/2 | 1 | 1 | 1/2 | 3 | 1/3 |
| content_pattern | 1/2 | 1 | 1 | 1/2 | 3 | 1/3 |
| style_anomaly | 1 | 2 | 2 | 1 | 4 | 1/2 |
| distinctness | 1/4 | 1/3 | 1/3 | 1/4 | 1 | 1/5 |
| body_safety | 2 | 3 | 3 | 2 | 5 | 1 |

Principal eigenvector (power iteration): **w = (0.198, 0.111, 0.111, 0.198, 0.047, 0.335)**, λmax ≈ 6.06,
CI = (λmax − 6)/5, RI = 1.24, **CR = 0.010** (< 0.1, asserted by a test).

TOPSIS uses absolute reference points (ideal = all criteria 1, anti-ideal = all 0), so a document with a
single candidate is scored the same way as one with many: C = D⁻ / (D⁺ + D⁻) with weighted Euclidean distances.

## 6. Decision bands

confidence = 0.75·P + 0.25·C.
**Safety veto:** if body_safety < 0.35 and the element has no explicit watermark tag/OCG/stamp, confidence is
capped below the ask threshold (reason shown: `varies_per_page`, `inside_body_clip`, `large_opaque_area`,
`page_numbers_off`).

| Band | Confidence | App |
|---|---|---|
| auto (recommended) | ≥ 0.70 (`--auto-threshold`) | pre-selected |
| ask | ≥ 0.45 (`--ask-threshold`) | shown, not selected |
| keep | < 0.45 | hidden (“Show kept items”); keep items below 0.25 that are not slots are not listed |

## 7. Removal: beam search, passes, rollback (`apply.rs`)

Strategies (cheapest first):

| Strategy | Core equivalent | Applicable |
|---|---|---|
| drop-block | `delete-ops` on the block range | balanced `q…Q`, `BDC…EMC`, `Do`, path; `BT…ET` only if it sets no graphics state that outlives `ET` |
| strip-paint | — | delete `Tj/TJ/Do/sh/BI`, turn `S/f/B…` into `n`, `'`/`"` into `T*`: all state operators kept |
| empty-xobject | `del-res`-like | the Form XObject is used by no non-candidate block on any page |
| remove-annotation | `remove-watermark --annot` | annotation candidates |
| core-stream-search | `remove-watermark --stream-search "/Fm0 Do|…hex…" --pages …` | always |
| core-detectors | `remove-watermark` (8 detectors) with `--opacity-threshold` 0.8 → 0.5 → 0.3 | faint / rotated / tagged / soft-masked candidates |

After every expansion the affected document is **re-analysed**; occurrences are located by structure hash +
position (indices shift after edits). Objective

J = evidence_removed / occurrences − 10 · (body blocks changed + body text runs changed) − 0.02 · cost.

The body signature is the multiset of exact hashes and raw text runs of all blocks that belong to no selected
candidate. Expansions with damage > 0 are **rolled back**; a strategy that removes every occurrence without
damage stops the search for that candidate (greedy); otherwise up to `--beam-width` (3) states survive.
After a pass the whole output is verified again (damage or page-count change → the pass is rolled back),
then re-analysed; candidates with occurrences left are retried in the next pass with strategies not tried yet
(up to `--max-passes`, 5).

**Final verification:** page count before = after; the written file re-opens; body blocks and body text runs
unchanged (multiset difference = 0); the Unicode text of every page differs only by strings of the removed
candidates; remaining occurrences per candidate. The app additionally renders every page of input and output
with Android `PdfRenderer` (360 px wide) and counts pixels that changed outside the removed boxes (+4 px):
the check passes when no page has more than 0.2 % changed pixels outside those regions.

## 8. Evidence (tests)

* `android-bridge/tests/auto_clean.rs` — AHP CR < 0.1 and weight order, TOPSIS bounds/monotonicity, DBSCAN
  drift grouping; fixtures: **brand footer** (InDesign-like `Fm0`/`Fm1` forms + URL text on pages 2-8, with
  `/PlacedPDF` clipped body, per-page titles, page numbers and a drifting decorative tab) → exactly the 3 brand
  candidates recommended, all others kept, removal in 1 pass, body intact; **repeated logo + diagonal
  transparent “CONFIDENTIAL”**; **Artifact watermark + Stamp annotation + transparent “SAMPLE”** (note
  annotation kept); **control** file and **per-page varying body** → no recommended/ask candidate, nothing written;
  page numbers removed only with `--include-page-numbers`; `--select`/`--exclude`; a strategy that would delete
  the clipped body (core stream search on a body string) is detected as damage.
* `android-bridge/tests/functional.rs` — 6 `auto-clean` CLI cases incl. encrypted input and all options.
* `app/src/androidTest/.../AutoUiTest.kt` — the whole flow through the UI on an emulator.
* Real-world check (not committed, copyrighted): a 16-page InDesign biology booklet whose footer is opaque
  branding (`/Fm0` purple/yellow bar + logo, `WWW.…COM` text, `/Fm1` brand name + logos): exactly the three
  footer elements on pages 2-16 recommended and removed in one pass (45 blocks), body text unchanged, rendered
  pixels changed only in the bottom 5 % of each page.

## 9. Limits

* Weights are expert priors, not trained on a large corpus; unusual layouts can land in “ask”.
* Text extents are estimated (widths from `/Widths`, 0.55 em for CID fonts); shading extents are unknown.
* A watermark baked into a scanned page image cannot be separated from the page.
* Candidate IDs (C01 …) depend on the settings; take them from a dry run with the same settings.

