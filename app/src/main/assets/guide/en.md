# PDF Knife — complete guide {#top}

All 27 commands plus Smart Auto Remove and every option, with examples and workflows.

## Introduction {#intro}

**PDF Knife** is a complete Android port of the [pdf-knife](https://github.com/zeromoul/pdf-knife) command-line tool by molin. The original Rust code runs inside the app, so all 27 commands and all 166 options behave exactly like the desktop tool (the Android port adds one more: **Smart Auto Remove**, `auto-clean`) — offline, nothing is uploaded.

Main uses:
- **Smart Auto Remove**: find and remove repeated headers/footers/logos/brand bars and watermarks in a few taps, with a report and verification.
- **Watermark removal** (eight kinds) with a precise report.
- **Sanitizing**: remove restrictions, flatten forms, remove actions, signatures, annotations and metadata.
- **Diagnostics**: page structure, resources, fonts, text, objects and bytes.
- **Surgical tools** for advanced users: edit content-stream operators directly.
- **Organizing**: merge, delete/rotate/reorder pages, page boxes, automatic bookmarks.

> Since 0.3.2 every core message, report, error and `--help` text is in **Persian** by default; with the app language set to English (or `--lang en`) the core speaks English. This guide explains every option.

## Quick start {#quick-start}

1. On the home screen tap **Choose** in the “Current PDF” card (or send a PDF to PDF Knife from another app with Share / Open with).
2. Pick a tool from the list (use the search box).
3. Set the options. The “Command line” card always shows the equivalent command.
4. Tap **Run**. The result card is green (success) or red (failure) and shows the text output.
5. If a file was produced, tap **Save** and choose where to store it, or **Share** / **Use as current PDF** to chain tools.

The **help** button (?) in every tool opens that tool's section of this guide; the **--help** button runs the original command-line help.

## Smart Auto Remove {#smart-auto}

The big **Smart Auto Remove** button on the home screen does everything in a few taps:

1. **Pick a PDF** (enter the password if it has one).
2. **Full analysis**: every analysis tool of the core runs on all pages (analyze, document info, resources, operators, text, page boxes, outline, annotations, images, fonts) and is logged; then the auto-remove engine finds repeated elements (headers, footers, logos, brand bars, stamps) and watermarks — transparent or opaque.
3. **Results screen**: candidates grouped by type with page coverage, **confidence**, **top reasons** (feature contributions), text preview, a thumbnail of the element and a **before/after** page preview. Recommended (auto) items are pre-selected; choose “ask” items yourself; “keep” items are hidden (show them with “Show kept items”).
4. **Iterative removal**: the selection is removed, the output is re-analyzed and anything left is retried with another strategy (up to 5 passes). Any pass that changes body text is rolled back.
5. **Final report**: what was removed on each page, passes and strategies, verification (page count, file integrity, body text, pixel comparison outside the removed regions); save or share the output. Everything is logged and the Markdown log export contains the full auto-run report.

> Page numbers are kept by default; turn on “Also remove page numbers”. Text that differs per page (such as chapter titles) is never recommended.

## Smart Auto Remove algorithm {#auto-algorithm}

Decisions are not simple fixed rules; a multi-stage engine makes them (full details in `docs/AUTO_ALGORITHM.md`):

1. **Content interpretation and blocks**: each page's content stream is executed with a graphics-state stack; for every operator the real page-space box (also inside Form XObjects), opacity, colour, angle, text and font are computed. The page is split into blocks: q…Q group, BT…ET text, path, Do, inline image, Artifact section. Groups with a large clip (e.g. InDesign `/PlacedPDF`) are body containers; their children are marked “inside the body clip”.
2. **Unsupervised clustering**: blocks are grouped by a structure hash (operators + resolved resources + strings, no coordinates), then split with **DBSCAN** over position/size (ε = tolerance) so repeats with small drift form one cluster. Varying text in the top/bottom band is clustered by slot (page numbers, running titles).
3. **Feature vector (20 features)**: page coverage, repeated, position consistency, header/footer band, area share, transparency, rotation, Artifact/Watermark tag, OCG watermark layer, identical stream hash, text pattern (URL, e-mail, @handle, phone, keyword), colour-saturation contrast with the body, font differing from body fonts, draw order (first/last), membership in the body clip, per-page variability, stamp annotation, page number, large opaque area, soft mask.
4. **Probabilistic model**: logistic score P = σ(b + Σ wᵢ·fᵢ) with log-likelihood-ratio (naive-Bayes-style) weights. The contributions wᵢ·fᵢ are the “reasons” shown.
5. **Multi-criteria decision**: TOPSIS over 6 criteria (repetition, location, content pattern, style anomaly, distinctness, body safety) with weights from an **AHP** pairwise-comparison matrix (principal eigenvector, consistency ratio < 0.1).
6. **Confidence and three bands**: confidence = 0.75·P + 0.25·TOPSIS, with a safety veto for varying content, content inside the body clip or large opaque areas. ≥ 0.70 auto-remove, ≥ 0.45 ask, otherwise keep.
7. **Removal-strategy search**: per candidate the strategies (drop block, strip painting operators, empty the XObject, remove annotation, core stream search, core detectors at three opacity thresholds) are tried by **beam search** and scored by J = evidence removed − 10·body damage − cost. Any state with damage is rolled back.
8. **Passes and verification**: after each pass the output is re-analyzed; leftovers are retried with untried strategies. Finally: page count, re-reading the file, multiset comparison of body text and body blocks, and in the app a pixel comparison outside the removed regions.

## Opening and saving files {#files}

- The app uses Android's Storage Access Framework and needs no storage permission. Picked files are copied into the app's cache; **the original is never modified**.
- **Current PDF**: pick once and it becomes the default input of every tool; each tool can still use its own file.
- Every output is first created in the cache. On the result card: **Save** (choose place and name), **Share**, **Use as current PDF**.
- Keep the text report with Copy, Share or Save report; “View full output” opens a full-screen view with wrapping and font size.
- Cached files are deleted after 24 hours — save what you need.

## Page numbers and ranges {#pages}

- Page numbers start at **1**.
- Most diagnostic tools have Page (one page, default 1), Page range and All pages. Range / All pages override Page; Range and All pages cannot be combined.
- Range format: numbers or dash ranges separated by commas: `1,3,5-8` = 1, 3, 5, 6, 7, 8.
- Operator indices (surgical tools) start at **0**.

## Password-protected files {#password}

- If a PDF has an open password, enter it in **Document password** under Options of any tool (`--password`).
- Merge uses the same password for all inputs.
- To create an unencrypted copy: Sanitize with “Remove encryption / permission restrictions” + the password.
- Files with only an owner password (restrictions) usually open without a password.
- Passwords are always masked as •••• in logs and Markdown exports and are never stored.

## Workflow: removing a watermark (analyze → remove → verify) {#wm-workflow}

1. **Analyze**: run Analyze structure on a watermarked page and look at the “Possible watermarks detected” hints. List annotations and List images help too.
2. **Preview**: run Remove watermark with **Dry run** on. Each `[preview]` line is a finding, with its type (e.g. `[text watermark]`) and operator indices.
3. **Remove**: turn Dry run off. If something wrong was found, enable only the right type switches or lower the opacity threshold. Turn on All pages for the whole document. Run.
4. **Verify**: tap “Use as current PDF” and run Analyze or a dry run again — you should see “no watermarks detected”. Also open the file in a PDF viewer.
5. If something remains, locate it with Hex view / List operators and use **Content-stream search** or **image resource index** removal.

## The eight watermark types {#wm-types}

- **1. Annotation** (`--annot`): a Watermark/Stamp/seal annotation on the page.
- **2. Text** (`--text`): diagonal or faint text like “CONFIDENTIAL” drawn in the page content, or invisible text (Tr 7).
- **3. Curve** (`--curve`): decorative guilloche-like Bézier patterns.
- **4. Path** (`--path`): faint rectangles or shapes (bands, translucent boxes).
- **5. Trace** (`--trace`): very faint layers (opacity below 0.3) with nothing visible.
- **6. Form** (`--form`): a form field with a watermark-like name showing the watermark text.
- **7. Image** (`--image`): a semi-transparent logo or seal image (SMask/ImageMask).
- **8. Pattern** (`--pattern`): a watermark made with a Form XObject — e.g. those added by Acrobat or virtual printers.

Content tagged with the standard `/Artifact <</Subtype /Watermark>>` marker is removed whenever a content detector runs.

## Opacity threshold, keywords and dry run {#wm-tuning}

- **Opacity threshold** (default 0.8): only layers more transparent than this count as faint. Lower it (0.5 or 0.3) if useful content got removed; raise it to 0.9–1.0 if a faint watermark is missed.
- **Keywords** matter for annotations and form fields (not for text inside the content stream). Comparison is case-insensitive.
- **Dry run** writes no file and tags findings with `[preview]` — the safe way to try settings.
- **Limit**: content detectors only judge q…Q blocks of at most 200 operators (so a whole page is never mistaken for a watermark). Remove a watermark drawn inside a bigger block with Content-stream search.

## Content-stream search {#stream-search}

When detectors find nothing you can say exactly what to remove. The block containing the match (q…Q, otherwise BT…ET) is deleted.

Forms (separate several with `|`):
- **Hex bytes**: `226409A018411C5F` — bytes of a Tj/TJ string (even length, no spaces). Find them with Hex view or List operators.
- **0x literal**: `0x40BAFAD0A1C8BABDB2CA`.
- **Operator pattern**: `/Image5 Do` or `/KSPX* Do`; `*` = any run, `?` = one character.
- Text that is not valid hex is searched as plain ASCII bytes (e.g. `DRAFT`).

With **Also search XObject resource streams**, form contents are searched too and the form's Do call is removed.

## Deleting image resources by index (res-del / res-skip) {#res-index}

Page images are ordered by object number (the image added last is last — often the watermark).
- `1` first image, `2,4` second and fourth, `1-3` first three.
- `-1` last image, `-2` second to last, `-1-3` last three.
- **Delete image resources** (`--res-del`) removes these; **Keep** (`--res-skip`) sets exceptions.
- Only Keep filled: every image except those is removed, e.g. `-1` keeps only the last.
- Both the resource and its Do call are removed. Run List images to see the order.

> Values start with a dash: fine in forms, but on the raw command screen write `--res-del=-1-3`.

## Surgical tools for advanced users {#surgical}

Extract/Import content stream, List/Delete/Patch/Insert operator, Replace, Delete resource and Set object key edit the PDF structure directly.

> Warning: no validation is done. One mistake (e.g. deleting BT without ET) can blank or break a page. The original stays safe, but check the output in a viewer.

Suggested workflow:
1. List operators (Stats or Category filter to find things fast) → index.
2. Patch operator with the Verify operator name check.
3. Use as current PDF and repeat (indices shift after inserting/deleting!).

# Command and option reference {#tools}

# Smart one-click {#group-smart}

## Smart Auto Remove — `auto-clean` {#auto-clean}

Analyze every page, find repeated headers/footers/logos/brand bars and watermarks with a scoring engine (clustering + probabilistic model + AHP-TOPSIS) and remove the selected ones in verified passes.

Command-line form of the **Smart Auto Remove** mode (the big button on the home screen). Every page is analyzed, repeated and watermark-like elements are scored by a decision engine (see “Smart Auto Remove algorithm”), the recommended ones are removed, the output is re-analyzed and anything left is retried with another strategy. Finally page count, file integrity and body text are verified.

> This command is an Android-port addition; it does not exist in upstream pdf-knife.

### Options

- **Input PDF** (positional, required): The PDF (all pages are analyzed).
- **Output PDF** (`--output` / `-o`, default `auto-clean.pdf`): Name of the cleaned PDF; default `<name>_clean.pdf` next to the input. Nothing is written in dry-run mode or when nothing is selected.
- **Dry run (only list candidates)** (`--dry-run`): Only analyze and list candidates (ids C01, C02 …, confidence and reasons); writes nothing.
- **Repeat threshold (share of pages, 0–1)** (`--threshold`, default `0.6`): An element is “repeated” when it appears on at least this share of pages (and at least 2). Default 0.6. Lower it if the branding is only on half the pages.
- **Header/footer band (share of page height)** (`--band`, default `0.12`): Height of the top and bottom band treated as header/footer, as a share of page height. Default 0.12 (12%).
- **Position tolerance (pt)** (`--tolerance`, default `12`): Maximum drift in points between repeats of one element (DBSCAN ε). Default 12.
- **Maximum passes** (`--max-passes`, default `5`): Maximum remove → re-analyze passes. Default 5.
- **Beam width** (`--beam-width`, default `3`): Number of states the beam search over removal strategies keeps. Default 3.
- **Also remove page numbers** (`--include-page-numbers`): Page numbers (which change per page) are kept by default; with this switch they are recommended for removal too.
- **Candidates to remove** (`--select`): Which candidates to remove: ids like `C01,C03`, `recommended` (default: the auto band) or `all` (auto + ask). Take ids from a dry run; they can change when settings change.
- **Candidates never to remove** (`--exclude`): Ids never to remove, even when recommended.
- **Brand / watermark keywords** (`--keyword`): Brand names or words whose presence in an element's text is evidence for a watermark (one per row). Empty = built-in list (watermark, draft, confidential …).
- **Auto-remove confidence** (`--auto-threshold`, default `0.7`): Minimum confidence for the auto-remove band. Default 0.70.
- **“Ask” confidence** (`--ask-threshold`, default `0.45`): Minimum confidence for the ask band (below = keep). Default 0.45.
- **Markdown report** (`--report`, default `auto-clean-report.md`): Persian/English Markdown report: candidates, confidence and reasons, removals per page, passes and verification.
- **JSON report** (`--json`, default `auto-clean.json`): Machine-readable JSON report (all features, contributions, boxes, result) — used by the app's result screens.
- **Document password (encrypted PDFs)** (`--password`): Open password of an encrypted PDF (user password). Leave empty for unencrypted files. Always stored as •••• in the logs.
- **Report language** (`--lang`, `fa` · `en`): Language of the core's messages and reports: `fa` Persian, `en` English. Empty = the app language (Persian by default; English when the app language is English). On the command line: `--lang fa|en` or the `PDFKNIFE_LANG` environment variable.

### Examples

**Only list candidates**

```
pdf-knife auto-clean book.pdf --dry-run
```

**Remove the recommended ones with a report**

```
pdf-knife auto-clean book.pdf -o clean.pdf --report report.md
```

**Remove C01 and C03 plus page numbers**

```
pdf-knife auto-clean book.pdf -o clean.pdf --select C01,C03 --include-page-numbers
```

Equivalent command line: `pdf-knife auto-clean --help`

## Remove watermark — `remove-watermark` {#remove-watermark}

Detect and remove 8 kinds of watermarks (annotation, text, curve, path, trace, form, image, pattern). With no type switch on, all eight are detected.

The main tool. It has eight detectors (see “The eight watermark types”). With no type switch on **and** no stream search / resource index option, all eight run. As soon as you turn on a type switch, only the selected types run.

> Note: if you only fill Content-stream search or the image-resource index options, the automatic detectors stay off; turn on the type switches you want as well.

By default only **page 1** is processed; turn on All pages for the whole document. Form (AcroForm) watermarks are removed document-wide regardless of the selected pages.

### Options

- **Input PDF** (`--input` / `-i`, required): The watermarked PDF.
- **Output PDF file name** (`--output` / `-o`, required, default `clean.pdf`): Name of the cleaned PDF (default `clean.pdf`). Not written in dry-run mode.
- **Page number (from 1)** (`--page` / `-p`, default `1`): Page number to work on, starting at 1 (default 1). Ignored when Page range or All pages is used.
- **Page range, e.g. 1,3,5-8** (`--pages`): Several pages in one expression, e.g. `1,3,5-8`. Cannot be combined with All pages. Duplicates and order do not matter.
- **All pages** (`--all-pages`): Process every page of the document. Not together with Page range.
- **Annotation watermarks (Watermark/Stamp/FreeText)** (`--annot`): Removes annotations that are watermarks: Watermark and Stamp subtypes, electronic seals, print-only hidden FreeText, private markers such as QB_WM_MODEL, and annotations whose contents/title contain a keyword. Ordinary notes and links are kept.
- **Text watermarks (transparent / Tr 7 text in BT…ET)** (`--text`): Text drawn inside a q…Q block with low opacity, a rotated text matrix or CTM (e.g. diagonal “CONFIDENTIAL”), or invisible render mode Tr 7; also `/Artifact <</Subtype /Watermark>>` marked content that contains text.
- **Curve watermarks (Bézier c/v/y patterns)** (`--curve`): Decorative patterns made of Bézier curves (c/v/y) that are filled or stroked, when low-opacity or with at least 8 curve segments.
- **Path watermarks (low-opacity re/m/l fills)** (`--path`): Filled/stroked rectangles and polygons (re/m/l) without curves or text, drawn below the opacity threshold.
- **Trace watermarks (very-low-opacity ExtGState layers)** (`--trace`): “Trace” layers: blocks that only set a very-low-opacity graphics state (below 0.3) and a transform, painting nothing.
- **Form watermarks (AcroForm widgets with keyword names)** (`--form`): AcroForm fields (and their widgets) whose name or tooltip contains a keyword. Without keywords the built-in list (watermark, draft, confidential, واترمارک and their Chinese equivalents …) is used. Applies to the whole document.
- **Image watermarks (images with SMask or keyword names)** (`--image`): Images with an alpha channel (SMask) or ImageMask drawn with Do inside a q…Q block — the usual semi-transparent logo/seal. Ordinary images are kept.
- **Pattern watermarks (Form XObjects with watermark traits)** (`--pattern`): Form XObjects with watermark traits: PieceInfo /Private /Watermark (Acrobat watermarks), an optional-content layer named Watermark, a /Name containing watermark, or watermark words in low-opacity content.
- **Opacity threshold (0.0–1.0)** (`--opacity-threshold`, default `0.8`): Where “faint” starts: any layer whose opacity (ca/CA) is **below** this value is a watermark candidate. Default 0.8. Smaller = more conservative (0.5 = only layers under 50%); 1.0 = anything not fully opaque.
- **Watermark keywords** (`--keyword`): One keyword per row (case-insensitive). Compared with annotation contents/title and form field names. If empty, annotations are judged by type rules only and forms use the built-in list.
- **Dry run (only report, don't write)** (`--dry-run`): Only reports what **would** be removed (lines tagged “[preview]”) and writes no file. Always try this first.
- **Content-stream search patterns (| separated)** (`--stream-search`): Manual removal: the q…Q or BT…ET block containing a match is deleted. Separate patterns with `|`. Three forms: (1) hex bytes of text, e.g. `226409A0` (bytes of a Tj/TJ string), (2) the same with a `0x` prefix, (3) an operator pattern like `/Image5 Do` or `/KSPX* Do` with * and ? wildcards. Find the bytes with Hex view or List operators.
- **Also search XObject resource streams** (`--search-resource-streams`): Also searches inside Form XObjects; on a match the page's Do call of that form is removed. Only meaningful with Content-stream search.
- **Delete image resources by index** (`--res-del`): Delete page images by position (ordered by object number). `1,3-4` = 1st, 3rd, 4th; `-1` = last; `-1-3` = last three. Both the resource and its Do call are removed. Useful for opaque image watermarks (often the last image added).
- **Keep (skip) image resources by index** (`--res-skip`): Images to keep, same format. If “Delete image resources” is empty, **all** images on the page except these are deleted (e.g. `-1` keeps only the last).
- **Document password (encrypted PDFs)** (`--password`): Open password of an encrypted PDF (user password). Leave empty for unencrypted files. Always stored as •••• in the logs.
- **Report language** (`--lang`, `fa` · `en`): Language of the core's messages and reports: `fa` Persian, `en` English. Empty = the app language (Persian by default; English when the app language is English). On the command line: `--lang fa|en` or the `PDFKNIFE_LANG` environment variable.

### Examples

**Remove every type from the whole document**

Turn on All pages and run.
```
pdf-knife remove-watermark -i a.pdf -o b.pdf --all-pages
```

**Only annotation and image watermarks**

Turn on the annotation and image switches.
```
pdf-knife remove-watermark -i a.pdf -o b.pdf --annot --image
```

**Preview first**

Turn on Dry run, read the report, then turn it off and run again.

**Text no detector finds**

Find its bytes with Hex view and enter them in Content-stream search, e.g. `226409A018411C5F`.

Equivalent command line: `pdf-knife remove-watermark --help`

## Sanitize — `sanitize` {#sanitize}

Remove permissions, flatten/remove forms, actions, signatures, annotations, metadata. With no switch on, everything runs.

Prepares a PDF for publishing or safe archiving. With no switch on, **every** step runs. Order: remove encryption → flatten/remove forms → remove annotations → remove actions → remove signatures → clean metadata.

> The Android port flattens forms **before** removing annotations so filled-in values survive the default “everything” mode (a fix over the original; see AUDIT.md).

> ⚠️ **Warning:** Removed digital signatures cannot be restored; the document is no longer signed.

### Options

- **Input PDF** (`--input` / `-i`, required): The PDF to work on. If you picked a “current PDF” on the home screen it is filled in automatically; use Choose/Change to pick another file.
- **Output PDF file name** (`--output` / `-o`, required, default `sanitized.pdf`): Name of the output file. It is created when you run; then tap Save on the result card to choose where to store it (or Share / Use as current PDF). The original file is never modified.
- **Remove encryption / permission restrictions** (`--remove-perms`): Removes the Encrypt dictionary and Perms so print/copy/edit restrictions disappear. For a file with an open password enter it under Document password; the output is unencrypted.
- **Flatten AcroForm forms** (`--flatten-forms`): Each field's appearance (its filled value) is merged into the page content, then AcroForm is removed: values stay visible but are no longer editable.
- **Remove AcroForm forms (flatten wins if both)** (`--remove-forms`): Removes AcroForm without flattening. If Flatten is also on, flattening wins.
- **Remove actions (AA / OpenAction / URI / Launch…)** (`--remove-actions`): Removes the document OpenAction, page/document AA triggers and URI/Launch/JavaScript actions of links.
- **Remove digital signatures** (`--remove-sigs`): Removes digital-signature fields (/Sig) and SigFlags.
- **Remove all annotations** (`--remove-annots`): Removes the Annots array of every page (notes, links, stamps, widgets).
- **Clean metadata (Info / XMP / Perms)** (`--clean-meta`): Removes the Info dictionary (title, author, dates…) and the XMP metadata stream.
- **Document password (encrypted PDFs)** (`--password`): Open password of an encrypted PDF (user password). Leave empty for unencrypted files. Always stored as •••• in the logs.
- **Report language** (`--lang`, `fa` · `en`): Language of the core's messages and reports: `fa` Persian, `en` English. Empty = the app language (Persian by default; English when the app language is English). On the command line: `--lang fa|en` or the `PDFKNIFE_LANG` environment variable.

### Examples

**Full clean-up**

```
pdf-knife sanitize -i a.pdf -o b.pdf
```

**Only restrictions and signatures**

```
pdf-knife sanitize -i a.pdf -o b.pdf --remove-perms --remove-sigs
```

Equivalent command line: `pdf-knife sanitize --help`

## Analyze structure — `analyze` {#analyze}

Tree report of page structure: text, images, annotations, forms, graphics states and watermark hints.

A tree report of each page: text blocks, images, annotations, forms, graphics states and **watermark hints**. Run it before removing a watermark to see what kind it is.

### Options

- **Input PDF** (positional, required): The PDF to work on. If you picked a “current PDF” on the home screen it is filled in automatically; use Choose/Change to pick another file.
- **Page number (from 1)** (`--page` / `-p`, default `1`): Page number to work on, starting at 1 (default 1). Ignored when Page range or All pages is used.
- **Page range, e.g. 1,3,5-8** (`--pages`): Several pages in one expression, e.g. `1,3,5-8`. Cannot be combined with All pages. Duplicates and order do not matter.
- **All pages** (`--all-pages`): Process every page of the document. Not together with Page range.
- **Document password (encrypted PDFs)** (`--password`): Open password of an encrypted PDF (user password). Leave empty for unencrypted files. Always stored as •••• in the logs.
- **Report language** (`--lang`, `fa` · `en`): Language of the core's messages and reports: `fa` Persian, `en` English. Empty = the app language (Persian by default; English when the app language is English). On the command line: `--lang fa|en` or the `PDFKNIFE_LANG` environment variable.

### Examples

**Analyze the whole document**

```
pdf-knife analyze a.pdf --all-pages
```

Equivalent command line: `pdf-knife analyze --help`

# Diagnostics {#group-diag}

## List resources — `list-res` {#list-res}

List the page's resource objects (fonts, images, graphics states…).

Every resource of the page (fonts, images, forms, ExtGState…) with object ID, subtype and stream size.

### Options

- **Input PDF** (positional, required): The PDF to work on. If you picked a “current PDF” on the home screen it is filled in automatically; use Choose/Change to pick another file.
- **Page number (from 1)** (`--page` / `-p`, default `1`): Page number to work on, starting at 1 (default 1). Ignored when Page range or All pages is used.
- **Page range, e.g. 1,3,5-8** (`--pages`): Several pages in one expression, e.g. `1,3,5-8`. Cannot be combined with All pages. Duplicates and order do not matter.
- **All pages** (`--all-pages`): Process every page of the document. Not together with Page range.
- **Filter: resource name contains** (`--query`): Only resources whose **name** contains this text (e.g. `Im` for Im0, Im1… or `F` for fonts).
- **Exact resource name (e.g. Im0, F1)** (`--name`): Only the resource with exactly this name, e.g. `Im0` or `F1`.
- **Show resource stream summary** (`--show-stream`): With Exact resource name: prints that resource's stream content (e.g. a Form XObject's operators).
- **Document password (encrypted PDFs)** (`--password`): Open password of an encrypted PDF (user password). Leave empty for unencrypted files. Always stored as •••• in the logs.
- **Report language** (`--lang`, `fa` · `en`): Language of the core's messages and reports: `fa` Persian, `en` English. Empty = the app language (Persian by default; English when the app language is English). On the command line: `--lang fa|en` or the `PDFKNIFE_LANG` environment variable.

Equivalent command line: `pdf-knife list-res --help`

## List images — `list-images` {#list-images}

Show image XObject details.

Size, colour space, filter, SMask and byte size of each image. Take resource names (Im0…) from here for Extract image and Delete resource.

### Options

- **Input PDF** (positional, required): The PDF to work on. If you picked a “current PDF” on the home screen it is filled in automatically; use Choose/Change to pick another file.
- **Page number (from 1)** (`--page` / `-p`, default `1`): Page number to work on, starting at 1 (default 1). Ignored when Page range or All pages is used.
- **Page range, e.g. 1,3,5-8** (`--pages`): Several pages in one expression, e.g. `1,3,5-8`. Cannot be combined with All pages. Duplicates and order do not matter.
- **All pages** (`--all-pages`): Process every page of the document. Not together with Page range.
- **Document password (encrypted PDFs)** (`--password`): Open password of an encrypted PDF (user password). Leave empty for unencrypted files. Always stored as •••• in the logs.
- **Report language** (`--lang`, `fa` · `en`): Language of the core's messages and reports: `fa` Persian, `en` English. Empty = the app language (Persian by default; English when the app language is English). On the command line: `--lang fa|en` or the `PDFKNIFE_LANG` environment variable.

Equivalent command line: `pdf-knife list-images --help`

## List annotations — `list-annots` {#list-annots}

List all annotations.

All annotations with subtype, rectangle, flags and contents — tells you whether a watermark is an annotation.

### Options

- **Input PDF** (positional, required): The PDF to work on. If you picked a “current PDF” on the home screen it is filled in automatically; use Choose/Change to pick another file.
- **Page number (from 1)** (`--page` / `-p`, default `1`): Page number to work on, starting at 1 (default 1). Ignored when Page range or All pages is used.
- **Page range, e.g. 1,3,5-8** (`--pages`): Several pages in one expression, e.g. `1,3,5-8`. Cannot be combined with All pages. Duplicates and order do not matter.
- **All pages** (`--all-pages`): Process every page of the document. Not together with Page range.
- **Document password (encrypted PDFs)** (`--password`): Open password of an encrypted PDF (user password). Leave empty for unencrypted files. Always stored as •••• in the logs.
- **Report language** (`--lang`, `fa` · `en`): Language of the core's messages and reports: `fa` Persian, `en` English. Empty = the app language (Persian by default; English when the app language is English). On the command line: `--lang fa|en` or the `PDFKNIFE_LANG` environment variable.

Equivalent command line: `pdf-knife list-annots --help`

## Font info — `font-info` {#font-info}

Font encoding / ToUnicode analysis (diagnose garbled text).

Font encodings, ToUnicode presence and width tables — to diagnose garbled copied/extracted text.

### Options

- **Input PDF** (positional, required): The PDF to work on. If you picked a “current PDF” on the home screen it is filled in automatically; use Choose/Change to pick another file.
- **Page number (from 1)** (`--page` / `-p`, default `1`): Page number to work on, starting at 1 (default 1). Ignored when Page range or All pages is used.
- **Page range, e.g. 1,3,5-8** (`--pages`): Several pages in one expression, e.g. `1,3,5-8`. Cannot be combined with All pages. Duplicates and order do not matter.
- **All pages** (`--all-pages`): Process every page of the document. Not together with Page range.
- **Font resource name (e.g. F1)** (`--name`): Only the font with this resource name (e.g. F1).
- **Show ToUnicode CMap summary** (`--cmap`): Prints the ToUnicode CMap (code → Unicode mapping).
- **Show Widths table** (`--widths`): Prints the Widths table.
- **Document password (encrypted PDFs)** (`--password`): Open password of an encrypted PDF (user password). Leave empty for unencrypted files. Always stored as •••• in the logs.
- **Report language** (`--lang`, `fa` · `en`): Language of the core's messages and reports: `fa` Persian, `en` English. Empty = the app language (Persian by default; English when the app language is English). On the command line: `--lang fa|en` or the `PDFKNIFE_LANG` environment variable.

Equivalent command line: `pdf-knife font-info --help`

## Document info — `doc-info` {#doc-info}

Version, encryption, metadata and permissions.

PDF version, page and object counts, encryption, Info dictionary and a Catalog summary.

### Options

- **Input PDF** (positional, required): The PDF to work on. If you picked a “current PDF” on the home screen it is filled in automatically; use Choose/Change to pick another file.
- **Document password (encrypted PDFs)** (`--password`): Open password of an encrypted PDF (user password). Leave empty for unencrypted files. Always stored as •••• in the logs.
- **Report language** (`--lang`, `fa` · `en`): Language of the core's messages and reports: `fa` Persian, `en` English. Empty = the app language (Persian by default; English when the app language is English). On the command line: `--lang fa|en` or the `PDFKNIFE_LANG` environment variable.

Equivalent command line: `pdf-knife doc-info --help`

## Outline (bookmarks) — `outline` {#outline}

View / navigate the bookmark outline.

The bookmark tree with target pages.

### Options

- **Input PDF** (positional, required): The PDF to work on. If you picked a “current PDF” on the home screen it is filled in automatically; use Choose/Change to pick another file.
- **Max depth (blank = all)** (`--depth`): Maximum depth, counted from 0: `0` = top level only, `1` = two levels. Empty = all.
- **Document password (encrypted PDFs)** (`--password`): Open password of an encrypted PDF (user password). Leave empty for unencrypted files. Always stored as •••• in the logs.
- **Report language** (`--lang`, `fa` · `en`): Language of the core's messages and reports: `fa` Persian, `en` English. Empty = the app language (Persian by default; English when the app language is English). On the command line: `--lang fa|en` or the `PDFKNIFE_LANG` environment variable.

Equivalent command line: `pdf-knife outline --help`

## Object browser — `obj` {#obj}

View the raw content of any object (object tree).

Raw object browser. With no option it prints an overview.

### Options

- **Input PDF** (positional, required): The PDF to work on. If you picked a “current PDF” on the home screen it is filled in automatically; use Choose/Change to pick another file.
- **Object ID** (`--id`): Object number to show (the first number of `12 0 R`).
- **Show trailer dictionary** (`--trailer`): The trailer dictionary (Root, Info, Encrypt, ID).
- **Show Catalog object** (`--catalog`): The Catalog (document root).
- **Also show stream content** (`--stream`): For stream objects also print the decoded content.
- **Document password (encrypted PDFs)** (`--password`): Open password of an encrypted PDF (user password). Leave empty for unencrypted files. Always stored as •••• in the logs.
- **Report language** (`--lang`, `fa` · `en`): Language of the core's messages and reports: `fa` Persian, `en` English. Empty = the app language (Persian by default; English when the app language is English). On the command line: `--lang fa|en` or the `PDFKNIFE_LANG` environment variable.

Equivalent command line: `pdf-knife obj --help`

## Hex view — `hex-view` {#hex-view}

Hex byte view of the content stream.

Hex + text dump of the page content stream; use it to find the bytes of a text for Content-stream search.

### Options

- **Input PDF** (positional, required): The PDF to work on. If you picked a “current PDF” on the home screen it is filled in automatically; use Choose/Change to pick another file.
- **Page number (from 1)** (`--page` / `-p`, default `1`): Page number to work on, starting at 1 (default 1). Ignored when Page range or All pages is used.
- **Page range, e.g. 1,3,5-8** (`--pages`): Several pages in one expression, e.g. `1,3,5-8`. Cannot be combined with All pages. Duplicates and order do not matter.
- **All pages** (`--all-pages`): Process every page of the document. Not together with Page range.
- **Document password (encrypted PDFs)** (`--password`): Open password of an encrypted PDF (user password). Leave empty for unencrypted files. Always stored as •••• in the logs.
- **Report language** (`--lang`, `fa` · `en`): Language of the core's messages and reports: `fa` Persian, `en` English. Empty = the app language (Persian by default; English when the app language is English). On the command line: `--lang fa|en` or the `PDFKNIFE_LANG` environment variable.

Equivalent command line: `pdf-knife hex-view --help`

## Text info — `text-info` {#text-info}

Page text with positions (X, Y) — test text extraction.

Every text run with (X, Y), font and size — tests whether text extraction works.

### Options

- **Input PDF** (positional, required): The PDF to work on. If you picked a “current PDF” on the home screen it is filled in automatically; use Choose/Change to pick another file.
- **Page number (from 1)** (`--page` / `-p`, default `1`): Page number to work on, starting at 1 (default 1). Ignored when Page range or All pages is used.
- **All pages** (`--all-pages`): Process every page of the document. Not together with Page range.
- **Document password (encrypted PDFs)** (`--password`): Open password of an encrypted PDF (user password). Leave empty for unencrypted files. Always stored as •••• in the logs.
- **Report language** (`--lang`, `fa` · `en`): Language of the core's messages and reports: `fa` Persian, `en` English. Empty = the app language (Persian by default; English when the app language is English). On the command line: `--lang fa|en` or the `PDFKNIFE_LANG` environment variable.

Equivalent command line: `pdf-knife text-info --help`

## Deep inspect — `inspect` {#inspect}

Combined report of text, positions, annotations and resource issues.

Combined inspection report; with no switch on, all checks run.

### Options

- **Input PDF** (positional, required): The PDF to work on. If you picked a “current PDF” on the home screen it is filled in automatically; use Choose/Change to pick another file.
- **Page number (from 1)** (`--page` / `-p`, default `1`): Page number to work on, starting at 1 (default 1). Ignored when Page range or All pages is used.
- **Page range, e.g. 1,3,5-8** (`--pages`): Several pages in one expression, e.g. `1,3,5-8`. Cannot be combined with All pages. Duplicates and order do not matter.
- **All pages** (`--all-pages`): Process every page of the document. Not together with Page range.
- **Check annotations** (`--annots`): Check annotations.
- **Check resources** (`--resources`): Check resources (missing/unused).
- **Raw debug output** (`--raw`): Raw debug output.
- **Check text** (`--text`): Check text and positions.
- **Document password (encrypted PDFs)** (`--password`): Open password of an encrypted PDF (user password). Leave empty for unencrypted files. Always stored as •••• in the logs.
- **Report language** (`--lang`, `fa` · `en`): Language of the core's messages and reports: `fa` Persian, `en` English. Empty = the app language (Persian by default; English when the app language is English). On the command line: `--lang fa|en` or the `PDFKNIFE_LANG` environment variable.

Equivalent command line: `pdf-knife inspect --help`

## Page boxes & rotation — `page-info` {#page-info}

View all page boxes and rotation; optionally set a box (--set-box + --rect) or rotation (--set-rotate) and save.

Shows every page box and the rotation. With Set box or Set rotation it changes them; then Write modified PDF must be on.

### Options

- **Input PDF** (positional, required): The PDF to work on. If you picked a “current PDF” on the home screen it is filled in automatically; use Choose/Change to pick another file.
- **Page number (from 1)** (`--page` / `-p`, default `1`): Page number to work on, starting at 1 (default 1). Ignored when Page range or All pages is used.
- **Set box** (`--set-box`, `MediaBox` · `CropBox` · `BleedBox` · `TrimBox` · `ArtBox`): Which box to set. MediaBox = paper size, CropBox = visible/cropped area.
- **Box rect: llx lly urx ury** (`--rect`): Four numbers: lower-left (llx lly) and upper-right (urx ury) in points (1/72 in). Negative values allowed. A4 = `0 0 595 842`.
- **Write modified PDF (required when setting)** (`--output` / `-o`, default `page-info.pdf`): Required when setting a box/rotation: name of the output PDF.
- **Show rotation info** (`--rotate`): Show rotation (always shown anyway; kept for compatibility).
- **Set rotation (0/90/180/270)** (`--set-rotate`, `0` · `90` · `180` · `270`): New page rotation: 0, 90, 180 or 270 only.
- **Document password (encrypted PDFs)** (`--password`): Open password of an encrypted PDF (user password). Leave empty for unencrypted files. Always stored as •••• in the logs.
- **Report language** (`--lang`, `fa` · `en`): Language of the core's messages and reports: `fa` Persian, `en` English. Empty = the app language (Persian by default; English when the app language is English). On the command line: `--lang fa|en` or the `PDFKNIFE_LANG` environment variable.

Equivalent command line: `pdf-knife page-info --help`

# Surgical tools {#group-surgical}

## Extract content stream — `extract` {#extract}

Extract a page's content stream. Without an output file it is shown as text.

The page's raw content stream. Without an output file it is shown on screen; with one (single page only) it is saved for editing and re-import.

### Options

- **Input PDF** (positional, required): The PDF to work on. If you picked a “current PDF” on the home screen it is filled in automatically; use Choose/Change to pick another file.
- **Page number (from 1)** (`--page` / `-p`, default `1`): Page number to work on, starting at 1 (default 1). Ignored when Page range or All pages is used.
- **Page range, e.g. 1,3,5-8** (`--pages`): Several pages in one expression, e.g. `1,3,5-8`. Cannot be combined with All pages. Duplicates and order do not matter.
- **All pages** (`--all-pages`): Process every page of the document. Not together with Page range.
- **Save raw stream to file (single page only)** (`--output` / `-o`, default `content.txt`): Save to a text file; not allowed together with several pages.
- **Document password (encrypted PDFs)** (`--password`): Open password of an encrypted PDF (user password). Leave empty for unencrypted files. Always stored as •••• in the logs.
- **Report language** (`--lang`, `fa` · `en`): Language of the core's messages and reports: `fa` Persian, `en` English. Empty = the app language (Persian by default; English when the app language is English). On the command line: `--lang fa|en` or the `PDFKNIFE_LANG` environment variable.

### Examples

**Extract → edit → import round trip**

1. Extract with output `content.txt`.
2. Save and edit it in a text editor.
3. Import it back into the same page.

Equivalent command line: `pdf-knife extract --help`

## Import content stream — `import` {#import}

Replace a page's content with a content-stream text file.

Replaces a page's content entirely with a content-stream text file.

> ⚠️ **Warning:** Advanced tool: it edits the PDF's internal structure directly and does not check that the result still makes sense. Work on a copy (the app never changes the original) and check the output in a PDF viewer.

### Options

- **Input PDF** (positional, required): The source PDF.
- **Output PDF file name** (positional, required, default `output.pdf`): Name of the output PDF (saved with Save after the run, like every tool).
- **Page number (from 1)** (`--page` / `-p`, default `1`): Page number to work on, starting at 1 (default 1). Ignored when Page range or All pages is used.
- **Content-stream text file** (`--stream-file` / `-s`, required): Text file with PDF operators (usually an edited Extract output).
- **Strip blank lines before import** (`--strip-whitespace`): Blank lines are removed before importing.
- **Document password (encrypted PDFs)** (`--password`): Open password of an encrypted PDF (user password). Leave empty for unencrypted files. Always stored as •••• in the logs.
- **Report language** (`--lang`, `fa` · `en`): Language of the core's messages and reports: `fa` Persian, `en` English. Empty = the app language (Persian by default; English when the app language is English). On the command line: `--lang fa|en` or the `PDFKNIFE_LANG` environment variable.

Equivalent command line: `pdf-knife import --help`

## List operators — `list-ops` {#list-ops}

List / filter page operators with categories, stats and byte offsets.

Every page operator with its index (from 0), category and operands — the indices used by Delete/Patch/Insert operator.

### Options

- **Input PDF** (positional, required): The PDF to work on. If you picked a “current PDF” on the home screen it is filled in automatically; use Choose/Change to pick another file.
- **Page number (from 1)** (`--page` / `-p`, default `1`): Page number to work on, starting at 1 (default 1). Ignored when Page range or All pages is used.
- **Category filter** (`--category` / `-c`, `gstate` · `special` · `path` · `paint` · `clip` · `textobj` · `textstate` · `textpos` · `textshow` · `type3` · `color` · `shading` · `inline` · `xobject` · `marked` · `compat`): Only one category: textshow, textpos, textstate, path, paint, color, gstate, xobject, marked… (pick from the list).
- **Operators (e.g. Tj, TJ)** (`--op`): Only these operators, one per row, e.g. `Tj` and `TJ`.
- **Operator statistics** (`--stats`): Count of each operator.
- **Byte offsets** (`--offsets`): Byte offset of each operator in the stream.
- **Parse Form XObject (e.g. Fm0)** (`--xobject`): List the operators inside a Form XObject (e.g. `Fm0`) instead of the page.
- **All pages** (`--all-pages`): Process every page of the document. Not together with Page range.
- **Document password (encrypted PDFs)** (`--password`): Open password of an encrypted PDF (user password). Leave empty for unencrypted files. Always stored as •••• in the logs.
- **Report language** (`--lang`, `fa` · `en`): Language of the core's messages and reports: `fa` Persian, `en` English. Empty = the app language (Persian by default; English when the app language is English). On the command line: `--lang fa|en` or the `PDFKNIFE_LANG` environment variable.

Equivalent command line: `pdf-knife list-ops --help`

## Delete operators — `delete-ops` {#delete-ops}

Delete page operators by index range.

Deletes the operators in an index range (indices from List operators).

> ⚠️ **Warning:** Advanced tool: it edits the PDF's internal structure directly and does not check that the result still makes sense. Work on a copy (the app never changes the original) and check the output in a PDF viewer. Deleting half of a pair (BT without ET, q without Q) breaks the page.

### Options

- **Input PDF** (positional, required): The PDF to work on. If you picked a “current PDF” on the home screen it is filled in automatically; use Choose/Change to pick another file.
- **Output PDF file name** (positional, required, default `output.pdf`): Name of the output file. It is created when you run; then tap Save on the result card to choose where to store it (or Share / Use as current PDF). The original file is never modified.
- **Page number (from 1)** (`--page` / `-p`, default `1`): Page number to work on, starting at 1 (default 1). Ignored when Page range or All pages is used.
- **Range: start end** (`--range`): Start and end index (inclusive), e.g. `10` and `20`.
- **Indices to skip (keep)** (`--skip`): Indices inside the range to keep, one per row.
- **Document password (encrypted PDFs)** (`--password`): Open password of an encrypted PDF (user password). Leave empty for unencrypted files. Always stored as •••• in the logs.
- **Report language** (`--lang`, `fa` · `en`): Language of the core's messages and reports: `fa` Persian, `en` English. Empty = the app language (Persian by default; English when the app language is English). On the command line: `--lang fa|en` or the `PDFKNIFE_LANG` environment variable.

Equivalent command line: `pdf-knife delete-ops --help`

## Replace text in stream — `replace` {#replace}

Search and replace a string in the content stream (optionally regex).

Searches and replaces inside the page's Tj/TJ strings. If nothing matches, no output file is written.

> ⚠️ **Warning:** Only text stored in a simple (ASCII/UTF-8) encoding matches; subset/CID fonts usually do not.

### Options

- **Input PDF** (positional, required): The PDF to work on. If you picked a “current PDF” on the home screen it is filled in automatically; use Choose/Change to pick another file.
- **Output PDF file name** (positional, required, default `output.pdf`): Name of the output file. It is created when you run; then tap Save on the result card to choose where to store it (or Share / Use as current PDF). The original file is never modified.
- **Page number (from 1)** (`--page` / `-p`, default `1`): Page number to work on, starting at 1 (default 1). Ignored when Page range or All pages is used.
- **Old string** (`--old`, required): Text to find (required). \n and \t escapes are supported.
- **New string (blank = delete)** (`--new`): Replacement; empty = delete the match.
- **Regex mode** (`--regex` / `-r`): Old string is a regular expression (e.g. `page \d+`); New may use `$1`.
- **Document password (encrypted PDFs)** (`--password`): Open password of an encrypted PDF (user password). Leave empty for unencrypted files. Always stored as •••• in the logs.
- **Report language** (`--lang`, `fa` · `en`): Language of the core's messages and reports: `fa` Persian, `en` English. Empty = the app language (Persian by default; English when the app language is English). On the command line: `--lang fa|en` or the `PDFKNIFE_LANG` environment variable.

Equivalent command line: `pdf-knife replace --help`

## Patch operator — `patch-op` {#patch-op}

Change the operands of the operator at an index (text / color / position…).

Changes the operands of the operator at an index: colour, position, font size or text.

> ⚠️ **Warning:** Advanced tool: it edits the PDF's internal structure directly and does not check that the result still makes sense. Work on a copy (the app never changes the original) and check the output in a PDF viewer.

### Options

- **Input PDF** (`--input` / `-i`, required): The PDF to work on. If you picked a “current PDF” on the home screen it is filled in automatically; use Choose/Change to pick another file.
- **Output PDF file name** (`--output` / `-o`, required, default `output.pdf`): Name of the output file. It is created when you run; then tap Save on the result card to choose where to store it (or Share / Use as current PDF). The original file is never modified.
- **Page number (from 1)** (`--page` / `-p`, default `1`): Page number to work on, starting at 1 (default 1). Ignored when Page range or All pages is used.
- **Object ID (overrides page)** (`--obj-id`): Number of a stream object to edit directly; overrides Page and Form XObject.
- **Operator index (from list-ops, 0-based)** (`--index`, required): Operator index from the first column of List operators (from 0).
- **Verify operator name (e.g. rg, Td, Tj)** (`--operator`): Safety check: the expected operator name (e.g. `rg`); if the index holds another operator the command stops.
- **New operands** (`--operands`): Operands in order, one per row: numbers `1` `0.5` `-10`, names `/F1`, text `Hello` (no parentheses), `true`/`false`, `null`.
- **Target Form XObject (e.g. Fm0)** (`--xobject`): Work inside this Form XObject (e.g. `Fm0`) instead of the page stream.
- **Document password (encrypted PDFs)** (`--password`): Open password of an encrypted PDF (user password). Leave empty for unencrypted files. Always stored as •••• in the logs.
- **Report language** (`--lang`, `fa` · `en`): Language of the core's messages and reports: `fa` Persian, `en` English. Empty = the app language (Persian by default; English when the app language is English). On the command line: `--lang fa|en` or the `PDFKNIFE_LANG` environment variable.

### Examples

**Make a colour red**

```
pdf-knife patch-op -i a.pdf -o b.pdf --index 42 --operator rg --operands 1 0 0
```

Equivalent command line: `pdf-knife patch-op --help`

## Insert operator — `insert-op` {#insert-op}

Insert a new operator at a position in the content stream.

Inserts a new operator before the given index (0 = start; beyond the end = append).

> ⚠️ **Warning:** Advanced tool: it edits the PDF's internal structure directly and does not check that the result still makes sense. Work on a copy (the app never changes the original) and check the output in a PDF viewer.

### Options

- **Input PDF** (`--input` / `-i`, required): The PDF to work on. If you picked a “current PDF” on the home screen it is filled in automatically; use Choose/Change to pick another file.
- **Output PDF file name** (`--output` / `-o`, required, default `output.pdf`): Name of the output file. It is created when you run; then tap Save on the result card to choose where to store it (or Share / Use as current PDF). The original file is never modified.
- **Page number (from 1)** (`--page` / `-p`, default `1`): Page number to work on, starting at 1 (default 1). Ignored when Page range or All pages is used.
- **Object ID (overrides page)** (`--obj-id`): Number of a stream object to edit directly; overrides Page and Form XObject.
- **Insert before index (0 = start)** (`--index`, required): Insert before this index.
- **Operator (e.g. rg, Td, Tj, cm)** (`--operator`, required): New operator, e.g. `rg` (colour), `cm` (transform), `Tj` (text), `w` (line width).
- **Operands** (`--operands`): Operands in order, one per row: numbers `1` `0.5` `-10`, names `/F1`, text `Hello` (no parentheses), `true`/`false`, `null`.
- **Target Form XObject (e.g. Fm0)** (`--xobject`): Work inside this Form XObject (e.g. `Fm0`) instead of the page stream.
- **Document password (encrypted PDFs)** (`--password`): Open password of an encrypted PDF (user password). Leave empty for unencrypted files. Always stored as •••• in the logs.
- **Report language** (`--lang`, `fa` · `en`): Language of the core's messages and reports: `fa` Persian, `en` English. Empty = the app language (Persian by default; English when the app language is English). On the command line: `--lang fa|en` or the `PDFKNIFE_LANG` environment variable.

Equivalent command line: `pdf-knife insert-op --help`

## Delete resource — `del-res` {#del-res}

Remove a resource from the page.

Removes a resource from the page's Resources dictionary (calls in the content stay).

> ⚠️ **Warning:** Advanced tool: it edits the PDF's internal structure directly and does not check that the result still makes sense. Work on a copy (the app never changes the original) and check the output in a PDF viewer. Works only when Resources is defined directly in the page (limitation of the original).

### Options

- **Input PDF** (positional, required): The PDF to work on. If you picked a “current PDF” on the home screen it is filled in automatically; use Choose/Change to pick another file.
- **Output PDF file name** (positional, required, default `output.pdf`): Name of the output file. It is created when you run; then tap Save on the result card to choose where to store it (or Share / Use as current PDF). The original file is never modified.
- **Page number (from 1)** (`--page` / `-p`, default `1`): Page number to work on, starting at 1 (default 1). Ignored when Page range or All pages is used.
- **Resource type** (`--res-type`, required, `XObject` · `Font` · `ExtGState` · `ColorSpace` · `Pattern` · `Shading` · `Properties`): Resource type: XObject, Font, ExtGState, ColorSpace, Pattern, Shading, Properties.
- **Resource name (e.g. F1, Im0)** (`--res-name`, required): Resource name, e.g. `Im0` or `F1` (from List resources).
- **Document password (encrypted PDFs)** (`--password`): Open password of an encrypted PDF (user password). Leave empty for unencrypted files. Always stored as •••• in the logs.
- **Report language** (`--lang`, `fa` · `en`): Language of the core's messages and reports: `fa` Persian, `en` English. Empty = the app language (Persian by default; English when the app language is English). On the command line: `--lang fa|en` or the `PDFKNIFE_LANG` environment variable.

Equivalent command line: `pdf-knife del-res --help`

## Extract image — `extract-image` {#extract-image}

Extract an image resource (JPEG streams are saved as-is, others decoded raw).

Extracts one image. JPEGs are saved byte-for-byte; others as decoded raw pixel bytes (no image header).

### Options

- **Input PDF** (positional, required): The PDF to work on. If you picked a “current PDF” on the home screen it is filled in automatically; use Choose/Change to pick another file.
- **Page number (from 1)** (`--page` / `-p`, default `1`): Page number to work on, starting at 1 (default 1). Ignored when Page range or All pages is used.
- **Resource name (e.g. Im0)** (`--res-name`, required): Image resource name, e.g. `Im0` (from List images).
- **Output image file name** (`--output` / `-o`, required, default `image.jpg`): Image file name; `.jpg` for JPEGs, e.g. `.raw` otherwise.
- **Document password (encrypted PDFs)** (`--password`): Open password of an encrypted PDF (user password). Leave empty for unencrypted files. Always stored as •••• in the logs.
- **Report language** (`--lang`, `fa` · `en`): Language of the core's messages and reports: `fa` Persian, `en` English. Empty = the app language (Persian by default; English when the app language is English). On the command line: `--lang fa|en` or the `PDFKNIFE_LANG` environment variable.

Equivalent command line: `pdf-knife extract-image --help`

## Set object key — `set-obj` {#set-obj}

Directly modify a key of any object's dictionary.

Sets or deletes a key in any object's dictionary.

> ⚠️ **Warning:** Advanced tool: it edits the PDF's internal structure directly and does not check that the result still makes sense. Work on a copy (the app never changes the original) and check the output in a PDF viewer.

### Options

- **Input PDF** (positional, required): The PDF to work on. If you picked a “current PDF” on the home screen it is filled in automatically; use Choose/Change to pick another file.
- **Output PDF file name** (positional, required, default `output.pdf`): Name of the output file. It is created when you run; then tap Save on the result card to choose where to store it (or Share / Use as current PDF). The original file is never modified.
- **Object ID** (`--id`, required): Object number (from Object browser).
- **Key (without /)** (`--key`, required): Key name without `/`, e.g. `Rotate`.
- **Value** (`--value`, required): Value: integer `90`, real `0.5`, `true`/`false`, name `/Name`, string `"text"` (with quotes), `null`, or `delete` to remove the key.
- **Document password (encrypted PDFs)** (`--password`): Open password of an encrypted PDF (user password). Leave empty for unencrypted files. Always stored as •••• in the logs.
- **Report language** (`--lang`, `fa` · `en`): Language of the core's messages and reports: `fa` Persian, `en` English. Empty = the app language (Persian by default; English when the app language is English). On the command line: `--lang fa|en` or the `PDFKNIFE_LANG` environment variable.

Equivalent command line: `pdf-knife set-obj --help`

# Document organization {#group-organize}

## Merge PDFs — `merge` {#merge}

Merge several PDFs in order. Page ranges: none = all pages; one = same range for all; N = one per file.

Merges several PDFs in list order into one file. Reorder with the up/down buttons.

### Options

- **Input PDFs (in order)** (positional, required): Input files in merge order. Add several at once with Add files.
- **Page ranges (e.g. 1,3,5-8)** (`--pages`): Rule: no rows = all pages of each file; **one** row = the same range for every file; **N** rows (N = number of files) = one range per file in order. Each row like `1,3,5-8`.
- **Output PDF file name** (`--output` / `-o`, required, default `merged.pdf`): Name of the output file. It is created when you run; then tap Save on the result card to choose where to store it (or Share / Use as current PDF). The original file is never modified.
- **Document password (encrypted PDFs)** (`--password`): Open password of an encrypted PDF (user password). Leave empty for unencrypted files. Always stored as •••• in the logs.
- **Report language** (`--lang`, `fa` · `en`): Language of the core's messages and reports: `fa` Persian, `en` English. Empty = the app language (Persian by default; English when the app language is English). On the command line: `--lang fa|en` or the `PDFKNIFE_LANG` environment variable.

### Examples

**Pages 1–2 of the first, 3 of the second, 5–7 of the third**

```
pdf-knife merge a.pdf b.pdf c.pdf --pages 1-2 3 5-7 -o out.pdf
```

Equivalent command line: `pdf-knife merge --help`

## Page operations — `page-op` {#page-op}

Delete, rotate, keep a subset of, or reorder pages.

Delete, rotate, keep or reorder pages. Order: **rotate** first (original numbers), then **delete/keep**, then **reorder** using the **new** numbering after deletion. Reorder must list every remaining page exactly once.

### Options

- **Input PDF** (positional, required): The PDF to work on. If you picked a “current PDF” on the home screen it is filled in automatically; use Choose/Change to pick another file.
- **Output PDF file name** (positional, required, default `output.pdf`): Name of the output file. It is created when you run; then tap Save on the result card to choose where to store it (or Share / Use as current PDF). The original file is never modified.
- **Delete pages** (`--delete`): Page numbers to delete, one per row.
- **Rotate rules page:angle (e.g. 1:90)** (`--rotate`): Rules `page:angle`, e.g. `1:90`; angle 0/90/180/270. One per row.
- **Keep only these pages** (`--keep`): Keep only these pages (others are deleted). When set, Delete is ignored.
- **New page order (e.g. 3, 1, 2)** (`--reorder`): New order of all pages, one number per row, e.g. `3`, `1`, `2`.
- **Document password (encrypted PDFs)** (`--password`): Open password of an encrypted PDF (user password). Leave empty for unencrypted files. Always stored as •••• in the logs.
- **Report language** (`--lang`, `fa` · `en`): Language of the core's messages and reports: `fa` Persian, `en` English. Empty = the app language (Persian by default; English when the app language is English). On the command line: `--lang fa|en` or the `PDFKNIFE_LANG` environment variable.

### Examples

**Reverse a 3-page document**

Reorder rows `3`, `2`, `1`.

Equivalent command line: `pdf-knife page-op --help`

- Page boxes & rotation (`page-info`) — described above under Diagnostics.

## Auto outline — `auto-outline` {#auto-outline}

Generate bookmarks for a PDF without one (one per page, or from detected headings).

Creates bookmarks for a PDF without an outline. Simple mode: one bookmark per page. With Detect headings a table-of-contents page is read first if present, otherwise the largest lines of each page become titles. Short lines near the top (y > 740) are treated as running headers.

### Options

- **Input PDF** (positional, required): The PDF to work on. If you picked a “current PDF” on the home screen it is filled in automatically; use Choose/Change to pick another file.
- **Output PDF file name** (positional, required, default `output.pdf`): Name of the output file. It is created when you run; then tap Save on the result card to choose where to store it (or Share / Use as current PDF). The original file is never modified.
- **Title prefix** (`--title-prefix`): Title prefix in one-bookmark-per-page mode. Default “Page” (→ “Page 1”); e.g. use `Chapter` or `صفحه`.
- **Detect page headings as titles** (`--detect-headings`): Detect real headings from the page text.
- **Hierarchical (chapter/section numbering)** (`--hierarchical`): Derive the level (chapter/section/subsection) from numbering (“Chapter 1”, “1.1”, “Section 2”) or font size to build a tree.
- **Preview headings only (no output)** (`--preview-headings`): Only print the detected titles and levels, write nothing (with Detect headings).
- **Min heading font size** (`--min-font-size`, default `16`): Minimum font size of a heading (default 16). Lower it if nothing is found.
- **Max headings per page** (`--max-per-page`, default `1`): Maximum headings taken per page (default 1).
- **Level-1 regex** (`--chapter-pattern`): Custom regex for level 1, e.g. `^Chapter`.
- **Level-2 regex** (`--section-pattern`): Custom regex for level 2, e.g. `^\d+\.\d+`.
- **Level-3 regex** (`--subsection-pattern`): Custom regex for level 3.
- **Fall back to one bookmark per page** (`--fallback-to-pages`): If no heading is found, make one bookmark per page instead of failing.
- **Force overwrite existing outline** (`--force`): Overwrite an existing outline (otherwise the command refuses).
- **Document password (encrypted PDFs)** (`--password`): Open password of an encrypted PDF (user password). Leave empty for unencrypted files. Always stored as •••• in the logs.
- **Report language** (`--lang`, `fa` · `en`): Language of the core's messages and reports: `fa` Persian, `en` English. Empty = the app language (Persian by default; English when the app language is English). On the command line: `--lang fa|en` or the `PDFKNIFE_LANG` environment variable.

Equivalent command line: `pdf-knife auto-outline --help`

# More {#more}

## Raw command {#raw}

The Raw command screen (wrench icon) runs any command exactly like a terminal.
- Type the arguments after `pdf-knife`, e.g. `analyze FILE --all-pages`.
- **Insert input file** puts a picked file's path in; **Insert output path** creates a writable path from a name; the current-PDF button inserts its path.
- Spaces separate arguments; use `"…"` or `'…'` for values with spaces; `\` escapes.
- Attach values starting with `-` using `=`: `--res-del=-1`.
- Files written to the output folder are listed under “Files written by commands” with Save/Share/Insert/Remove.
- `--help` and `--version` have shortcut buttons.

## Logs {#logs}

Every run of every tool (successful or not) is stored permanently: time, tool, full command line (password masked), input/output files with sizes, duration, exit code, full text output, error/stack trace, app and core versions, device and Android version.
- **Levels**: DEBUG (detail events, only with verbose logging), INFO (successful run, file saved), WARN (successful run with a warning, e.g. no output file), ERROR (failed run, core panic, app crash).
- **Exit codes**: 0 = success; 1 = command error (`Error:` message); 101 = panic in the Rust core (caught, the app does not crash); negative = JNI bridge error.
- **Logs screen** (home menu): filter by level, tool, success/failure and date; full-text search; tap an entry for details.
- **Markdown export**: one entry (details screen) or the filtered set / everything (Logs menu) as a `.md` file to **Save** or **Share**, with metadata tables and code blocks — ideal for bug reports.
- **Delete** single entries or Clear all.
- **Retention**: choose 7/30/90/365 days or forever in Settings; at most 2000 entries are kept.
- **Verbose logging** records DEBUG events, keeps more output and captures a native backtrace on core panics.

## Settings {#settings}

- **Language**: system default, Persian or English (on Android 13+ also via the system “App language” setting).
- **Verbose logging**: see Logs.
- **Log retention**.

## FAQ and troubleshooting {#faq}

**The run succeeded but there is no file to save.** — Dry run / Preview headings write nothing; Replace writes nothing when there is no match. Read the report.

**“page N is out of range”** — page number beyond the page count.

**“--all-pages and --pages cannot be used together”** — don't fill Page range and All pages together.

**Password / decryption error** — enter it in Document password.

**The watermark was not removed.** — follow analyze → dry run; remember All pages (default is page 1 only); raise the opacity threshold up to 1.0; use content-stream search or image index removal. Watermarks baked into scanned images cannot be removed by this tool.

**Normal content was removed.** — enable only the needed type switches and lower the threshold (e.g. 0.5).

**“no usable headings detected”** in Auto outline — lower the minimum heading font size or enable fallback to pages.

**“the document already has an outline”** — the document already has an outline; enable Force.

**Exit code 101 (panic)** — the core hit an internal error on this file; the app keeps working. Enable verbose logging, run again and send the Markdown log export.

**Reports** follow the app language since 0.3.2: Persian by default, English when the app language is English (0.3.1: English; before: Chinese). Persian/Arabic PDF text is shown in logical (right-to-left) order; glyphs the font gives no Unicode mapping for are shown as � and counted as “[unmapped: N …]” (OCR is needed to recover them).

## About and license {#license}

- Original: pdf-knife by **molin** — https://github.com/zeromoul/pdf-knife — MIT.
- Android port: Ahuracode — https://github.com/Ahuracode/pdf-knife-android — MIT.
- Four small core fixes (integer operands, uncompressed streams, sanitize order, stream length) are documented in AUDIT.md and core/UPSTREAM.md.
