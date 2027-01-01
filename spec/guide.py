# -*- coding: utf-8 -*-
"""
Content of the in-app help ("راهنما") and docs/GUIDE_FA.md / docs/GUIDE_EN.md.

`python3 spec/generate.py` combines this file with spec/spec.py (every command and option)
and writes:
  app/src/main/assets/guide/fa.md, app/src/main/assets/guide/en.md   (in-app, anchors as {#id})
  docs/GUIDE_FA.md, docs/GUIDE_EN.md                                  (GitHub, anchors as <a id>)
The generator fails if any command or option of the CLI has no explanation here.

Markdown subset understood by the in-app renderer:
  # / ## / ### headings (optional trailing {#anchor}), paragraphs, "- " bullets,
  "1. " numbered items, "> " notes (rendered as a highlighted box), ``` code fences,
  inline `code` and **bold**.
"""

# ─────────────────────────────────────────────────────────── shared options ──
# Explanations used for an option id in every command that has it (unless overridden below).
COMMON = {
    "input": dict(
        fa="فایل PDF که می‌خواهید روی آن کار کنید. اگر در صفحه اصلی یک «PDF فعلی» انتخاب کرده باشید، این‌جا به‌طور خودکار پر می‌شود؛ با دکمه «انتخاب/تغییر» می‌توانید فایل دیگری بدهید.",
        en="The PDF to work on. If you picked a “current PDF” on the home screen it is filled in automatically; use Choose/Change to pick another file."),
    "input_pdf": dict(
        fa="فایل PDF مبدأ.", en="The source PDF."),
    "output": dict(
        fa="نام فایل خروجی. فایل پس از اجرا ساخته می‌شود؛ سپس در کارت نتیجه دکمه «ذخیره» را بزنید تا محل ذخیره را انتخاب کنید (یا «اشتراک‌گذاری» / «استفاده به‌عنوان PDF فعلی»). فایل اصلی هرگز تغییر نمی‌کند.",
        en="Name of the output file. It is created when you run; then tap Save on the result card to choose where to store it (or Share / Use as current PDF). The original file is never modified."),
    "output_pdf": dict(
        fa="نام فایل PDF خروجی (مثل بقیه ابزارها پس از اجرا با «ذخیره» نگهداری می‌شود).",
        en="Name of the output PDF (saved with Save after the run, like every tool)."),
    "page": dict(
        fa="شماره صفحه‌ای که بررسی/ویرایش می‌شود، از ۱. پیش‌فرض ۱. اگر «محدوده صفحات» یا «همه صفحات» را پر کنید، این گزینه نادیده گرفته می‌شود.",
        en="Page number to work on, starting at 1 (default 1). Ignored when Page range or All pages is used."),
    "pages": dict(
        fa="چند صفحه با یک عبارت، مثل `1,3,5-8` (صفحه ۱ و ۳ و ۵ تا ۸). با «همه صفحات» هم‌زمان قابل استفاده نیست. شماره‌های تکراری و ترتیب اهمیتی ندارند.",
        en="Several pages in one expression, e.g. `1,3,5-8`. Cannot be combined with All pages. Duplicates and order do not matter."),
    "all_pages": dict(
        fa="همه صفحات سند پردازش می‌شوند. با «محدوده صفحات» هم‌زمان نه.",
        en="Process every page of the document. Not together with Page range."),
    "password": dict(
        fa="گذرواژه باز کردن PDF رمزدار (User password). برای فایل‌های بدون رمز خالی بگذارید. در گزارش‌ها همیشه به‌صورت •••• ذخیره می‌شود.",
        en="Open password of an encrypted PDF (user password). Leave empty for unencrypted files. Always stored as •••• in the logs."),
    "lang": dict(
        fa="زبان پیام‌ها و گزارش‌های هسته: `fa` فارسی، `en` انگلیسی. خالی = زبان برنامه (پیش‌فرض فارسی؛ اگر زبان برنامه English باشد انگلیسی). در خط فرمان: `--lang fa|en` یا متغیر محیطی `PDFKNIFE_LANG`.",
        en="Language of the core's messages and reports: `fa` Persian, `en` English. Empty = the app language (Persian by default; English when the app language is English). On the command line: `--lang fa|en` or the `PDFKNIFE_LANG` environment variable."),
}

# ───────────────────────────────────────────────────────── per-command text ──
# intro: extra paragraphs after the short description; warn: a caution box;
# opts: explanation per option id; examples: list of (title, body-markdown).
TOOLS = {}


def tool(cmd, fa_intro="", en_intro="", fa_warn="", en_warn="", opts=None, fa_examples=(), en_examples=()):
    TOOLS[cmd] = dict(fa_intro=fa_intro, en_intro=en_intro, fa_warn=fa_warn, en_warn=en_warn,
                      opts=opts or {}, fa_examples=list(fa_examples), en_examples=list(en_examples))


def o(fa, en):
    return dict(fa=fa, en=en)


SURGICAL_WARN_FA = ("ابزار پیشرفته: این دستور مستقیماً ساختار داخلی PDF را تغییر می‌دهد و هیچ کنترلی روی "
                    "درستی نتیجه انجام نمی‌دهد. همیشه روی یک کپی کار کنید (برنامه فایل اصلی را تغییر نمی‌دهد) و "
                    "خروجی را با یک نمایشگر PDF بررسی کنید.")
SURGICAL_WARN_EN = ("Advanced tool: it edits the PDF's internal structure directly and does not check that the "
                    "result still makes sense. Work on a copy (the app never changes the original) and check the "
                    "output in a PDF viewer.")

# ---------------------------------------------------------------- smart ------
tool("auto-clean",
     fa_intro=("نسخه خط فرمانِ حالت **حذف خودکار هوشمند** (دکمه بزرگ صفحه اصلی). همه صفحات تحلیل می‌شوند، عناصر تکراری و "
               "واترمارک‌مانند با یک موتور تصمیم‌گیری امتیاز می‌گیرند (بخش «الگوریتم حذف خودکار» را ببینید)، موارد «پیشنهادی» "
               "حذف می‌شوند، خروجی دوباره تحلیل می‌شود و اگر چیزی ماند با راهبرد دیگری تکرار می‌شود. در پایان تعداد صفحات، "
               "سالم بودن فایل و دست‌نخوردن متن اصلی بررسی می‌شود.\n\n"
               "> این دستور در نسخه اصلی pdf-knife نیست و به نسخه اندروید اضافه شده است."),
     en_intro=("Command-line form of the **Smart Auto Remove** mode (the big button on the home screen). Every page is analyzed, "
               "repeated and watermark-like elements are scored by a decision engine (see “Smart Auto Remove algorithm”), the "
               "recommended ones are removed, the output is re-analyzed and anything left is retried with another strategy. "
               "Finally page count, file integrity and body text are verified.\n\n"
               "> This command is an Android-port addition; it does not exist in upstream pdf-knife."),
     opts={
         "input": o("PDF موردنظر (همه صفحات تحلیل می‌شوند).", "The PDF (all pages are analyzed)."),
         "output": o("نام PDF تمیز. اگر داده نشود `<نام>_clean.pdf` کنار ورودی. در پیش‌نمایش یا وقتی چیزی انتخاب نشده، فایلی ساخته نمی‌شود.",
                     "Name of the cleaned PDF; default `<name>_clean.pdf` next to the input. Nothing is written in dry-run mode or when nothing is selected."),
         "dry_run": o("فقط تحلیل و فهرست موارد (با شناسه C01، C02 …، اطمینان و دلایل)؛ فایلی نوشته نمی‌شود.",
                      "Only analyze and list candidates (ids C01, C02 …, confidence and reasons); writes nothing."),
         "threshold": o("عنصری «تکراری» است که دست‌کم روی این سهم از صفحات (و حداقل ۲ صفحه) دیده شود. پیش‌فرض ۰٫۶. کمترش کنید اگر برند فقط روی نیمی از صفحات است.",
                        "An element is “repeated” when it appears on at least this share of pages (and at least 2). Default 0.6. Lower it if the branding is only on half the pages."),
         "band": o("ارتفاع نوار بالا و پایین صفحه که سرصفحه/پاصفحه حساب می‌شود، به‌صورت سهم از ارتفاع صفحه. پیش‌فرض ۰٫۱۲ (۱۲٪).",
                   "Height of the top and bottom band treated as header/footer, as a share of page height. Default 0.12 (12%)."),
         "tolerance": o("حداکثر جابه‌جایی (پوینت) بین تکرارهای یک عنصر تا هنوز یک گروه حساب شوند (ε در خوشه‌بندی DBSCAN). پیش‌فرض ۱۲.",
                        "Maximum drift in points between repeats of one element (DBSCAN ε). Default 12."),
         "max_passes": o("حداکثر دورهای «حذف ← تحلیل دوباره». پیش‌فرض ۵.", "Maximum remove → re-analyze passes. Default 5."),
         "beam_width": o("تعداد حالت‌هایی که جستجوی پرتویی (beam search) روی راهبردهای حذف نگه می‌دارد. پیش‌فرض ۳.",
                         "Number of states the beam search over removal strategies keeps. Default 3."),
         "include_page_numbers": o("شماره صفحه‌ها (که از صفحه‌ای به صفحه دیگر فرق دارند) به‌طور پیش‌فرض نگه داشته می‌شوند؛ با این کلید آن‌ها هم پیشنهاد حذف می‌شوند.",
                                   "Page numbers (which change per page) are kept by default; with this switch they are recommended for removal too."),
         "select": o("کدام موارد حذف شوند: شناسه‌ها مثل `C01,C03`، یا `recommended` (پیش‌فرض: فقط «حذف خودکار»)، یا `all` (حذف خودکار + «بپرس»). شناسه‌ها را از پیش‌نمایش بگیرید؛ با تغییر تنظیمات ممکن است عوض شوند.",
                     "Which candidates to remove: ids like `C01,C03`, `recommended` (default: the auto band) or `all` (auto + ask). Take ids from a dry run; they can change when settings change."),
         "exclude": o("شناسه‌هایی که هرگز حذف نشوند، حتی اگر پیشنهادی باشند.", "Ids never to remove, even when recommended."),
         "keyword": o("نام برند یا کلمه‌هایی که اگر در متن یک عنصر باشند، شاهدی برای واترمارک بودن آن است (هر ردیف یکی). خالی = فهرست داخلی (watermark، draft، confidential …).",
                      "Brand names or words whose presence in an element's text is evidence for a watermark (one per row). Empty = built-in list (watermark, draft, confidential …)."),
         "auto_threshold": o("حداقل اطمینان برای گروه «حذف خودکار». پیش‌فرض ۰٫۷۰.", "Minimum confidence for the auto-remove band. Default 0.70."),
         "ask_threshold": o("حداقل اطمینان برای گروه «بپرس» (پایین‌تر = «نگه‌دار»). پیش‌فرض ۰٫۴۵.", "Minimum confidence for the ask band (below = keep). Default 0.45."),
         "report": o("گزارش Markdown فارسی/انگلیسی: موارد، اطمینان و دلایل، حذف‌شده‌ها در هر صفحه، دورها و نتیجه راستی‌آزمایی.",
                     "Persian/English Markdown report: candidates, confidence and reasons, removals per page, passes and verification."),
         "json": o("گزارش ماشینی JSON (همه ویژگی‌ها، سهم هر ویژگی، کادرها، نتیجه) — برنامه برای نمایش نتایج از آن استفاده می‌کند.",
                   "Machine-readable JSON report (all features, contributions, boxes, result) — used by the app's result screens."),
     },
     fa_examples=[
         ("فقط دیدن موارد", "```\npdf-knife auto-clean book.pdf --dry-run\n```"),
         ("حذف موارد پیشنهادی با گزارش", "```\npdf-knife auto-clean book.pdf -o clean.pdf --report report.md\n```"),
         ("حذف C01 و C03 به‌علاوه شماره صفحه‌ها", "```\npdf-knife auto-clean book.pdf -o clean.pdf --select C01,C03 --include-page-numbers\n```"),
     ],
     en_examples=[
         ("Only list candidates", "```\npdf-knife auto-clean book.pdf --dry-run\n```"),
         ("Remove the recommended ones with a report", "```\npdf-knife auto-clean book.pdf -o clean.pdf --report report.md\n```"),
         ("Remove C01 and C03 plus page numbers", "```\npdf-knife auto-clean book.pdf -o clean.pdf --select C01,C03 --include-page-numbers\n```"),
     ])

tool("remove-watermark",
     fa_intro=("مهم‌ترین ابزار برنامه. هشت نوع آشکارساز دارد (بخش «انواع هشت‌گانه واترمارک» را ببینید). "
               "اگر هیچ‌کدام از کلیدهای نوع روشن نباشد **و** از «جستجو در جریان محتوا» یا «حذف/نگه‌داشتن منابع تصویری» "
               "استفاده نکنید، هر هشت نوع با هم بررسی می‌شوند. به محض اینکه یکی از کلیدهای نوع را روشن کنید، فقط همان نوع‌ها اجرا می‌شوند.\n\n"
               "> توجه: اگر فقط «جستجو در جریان محتوا» یا «حذف منابع تصویری» را پر کنید، آشکارسازهای خودکار خاموش می‌مانند؛ "
               "برای ترکیب، کلید نوع موردنظر را هم روشن کنید.\n\n"
               "به‌طور پیش‌فرض فقط **صفحه ۱** پردازش می‌شود؛ برای کل سند «همه صفحات» را روشن کنید. "
               "واترمارک‌های فرم (AcroForm) در سطح کل سند حذف می‌شوند، صرف‌نظر از صفحه انتخابی."),
     en_intro=("The main tool. It has eight detectors (see “The eight watermark types”). With no type switch on **and** "
               "no stream search / resource index option, all eight run. As soon as you turn on a type switch, only the "
               "selected types run.\n\n"
               "> Note: if you only fill Content-stream search or the image-resource index options, the automatic "
               "detectors stay off; turn on the type switches you want as well.\n\n"
               "By default only **page 1** is processed; turn on All pages for the whole document. Form (AcroForm) "
               "watermarks are removed document-wide regardless of the selected pages."),
     opts={
         "input": o("PDF دارای واترمارک.", "The watermarked PDF."),
         "output": o("نام PDF تمیز خروجی (پیش‌فرض `clean.pdf`). در حالت پیش‌نمایش (dry-run) فایلی ساخته نمی‌شود.",
                     "Name of the cleaned PDF (default `clean.pdf`). Not written in dry-run mode."),
         "annot": o("حاشیه‌نویسی‌هایی که واترمارک هستند حذف می‌شوند: زیرنوع Watermark و Stamp، مهرهای الکترونیکی (Seal)، "
                    "FreeText چاپی-پنهان، فیلدهای خصوصی مثل QB_WM_MODEL، و هر حاشیه‌نویسی که متن/عنوانش یکی از «کلیدواژه‌ها» را داشته باشد. "
                    "یادداشت‌های عادی و لینک‌ها دست نمی‌خورند.",
                    "Removes annotations that are watermarks: Watermark and Stamp subtypes, electronic seals, print-only hidden "
                    "FreeText, private markers such as QB_WM_MODEL, and annotations whose contents/title contain a keyword. "
                    "Ordinary notes and links are kept."),
         "text": o("متن‌هایی که داخل یک بلوک q…Q با یکی از این نشانه‌ها کشیده شده‌اند: شفافیت کمتر از آستانه، ماتریس متن یا مختصات چرخیده "
                   "(مثلاً متن مورب «CONFIDENTIAL»)، یا حالت نمایش نامرئی Tr 7. همچنین بلوک‌های علامت‌گذاری‌شده "
                   "`/Artifact <</Subtype /Watermark>>` که متن دارند.",
                   "Text drawn inside a q…Q block with low opacity, a rotated text matrix or CTM (e.g. diagonal “CONFIDENTIAL”), "
                   "or invisible render mode Tr 7; also `/Artifact <</Subtype /Watermark>>` marked content that contains text."),
         "curve": o("نقش‌ونگارهای تزئینی ساخته‌شده از منحنی‌های بزیه (عملگرهای c/v/y) که پر یا خط‌کشی شده‌اند، وقتی کم‌رنگ باشند یا حداقل ۸ قطعه منحنی داشته باشند.",
                    "Decorative patterns made of Bézier curves (c/v/y) that are filled or stroked, when low-opacity or with at least 8 curve segments."),
         "path": o("مستطیل‌ها و چندضلعی‌های پرشده یا خط‌دار (re/m/l) بدون منحنی و بدون متن که با شفافیت کمتر از آستانه کشیده شده‌اند.",
                   "Filled/stroked rectangles and polygons (re/m/l) without curves or text, drawn below the opacity threshold."),
         "trace": o("لایه‌های «رد» یا لکه: بلوک‌هایی که فقط وضعیت گرافیکی بسیار کم‌رنگ (شفافیت زیر ۰٫۳) و جابه‌جایی مختصات دارند و چیزی رسم نمی‌کنند.",
                    "“Trace” layers: blocks that only set a very-low-opacity graphics state (below 0.3) and a transform, painting nothing."),
         "form": o("فیلدهای فرم AcroForm (و ویجت آن‌ها روی صفحه) که نام یا راهنمای فیلدشان یکی از کلیدواژه‌ها را دارد. اگر کلیدواژه‌ای ندهید، فهرست داخلی "
                   "(watermark، draft، confidential، واترمارک و معادل‌های چینی آن‌ها …) استفاده می‌شود. این مورد در کل سند اعمال می‌شود.",
                   "AcroForm fields (and their widgets) whose name or tooltip contains a keyword. Without keywords the built-in list "
                   "(watermark, draft, confidential, واترمارک and their Chinese equivalents …) is used. Applies to the whole document."),
         "image": o("تصاویری که کانال آلفا (SMask) یا ImageMask دارند و در یک بلوک q…Q با Do کشیده شده‌اند — رایج‌ترین شکل لوگو/مهر نیمه‌شفاف. تصاویر عادی (بدون شفافیت) حفظ می‌شوند.",
                    "Images with an alpha channel (SMask) or ImageMask drawn with Do inside a q…Q block — the usual semi-transparent logo/seal. Ordinary images are kept."),
         "pattern": o("Form XObjectهایی که نشانه واترمارک دارند: نشانگر PieceInfo/Private /Watermark (واترمارک‌های Acrobat)، لایه اختیاری (OCG) با نام Watermark، "
                      "نام Watermark، یا محتوای دارای کلمه‌های واترمارک با شفافیت کم.",
                      "Form XObjects with watermark traits: PieceInfo /Private /Watermark (Acrobat watermarks), an optional-content layer named "
                      "Watermark, a /Name containing watermark, or watermark words in low-opacity content."),
         "opacity_threshold": o("مرز تشخیص «کم‌رنگ». هر لایه‌ای که شفافیتش (ca/CA) **کمتر** از این عدد باشد واترمارک احتمالی است. پیش‌فرض ۰٫۸. "
                                "عدد کوچک‌تر = محتاط‌تر (مثلاً ۰٫۵ یعنی فقط لایه‌های زیر ۵۰٪)؛ ۱٫۰ = هر چیزی که کاملاً مات نیست.",
                                "Where “faint” starts: any layer whose opacity (ca/CA) is **below** this value is a watermark candidate. Default 0.8. "
                                "Smaller = more conservative (0.5 = only layers under 50%); 1.0 = anything not fully opaque."),
         "keyword": o("هر ردیف یک کلیدواژه (بدون حساسیت به حروف بزرگ/کوچک). برای حاشیه‌نویسی‌ها با متن و عنوان مقایسه می‌شود و برای فرم‌ها با نام فیلد. "
                      "اگر خالی بماند: حاشیه‌نویسی‌ها فقط با قواعد نوع بررسی می‌شوند و فرم‌ها از فهرست داخلی استفاده می‌کنند.",
                      "One keyword per row (case-insensitive). Compared with annotation contents/title and form field names. If empty, annotations are "
                      "judged by type rules only and forms use the built-in list."),
         "dry_run": o("فقط گزارش می‌دهد چه چیزهایی حذف **خواهد شد** (با برچسب «[preview]») و هیچ فایلی نمی‌نویسد. همیشه اول این را امتحان کنید.",
                      "Only reports what **would** be removed (lines tagged “[preview]”) and writes no file. Always try this first."),
         "stream_search": o("حذف دستی: بلوک q…Q یا BT…ET که شامل الگو باشد پاک می‌شود. چند الگو را با `|` جدا کنید. سه قالب: "
                            "(۱) بایت‌های هگز متن مثل `226409A0` (بایت‌های رشته Tj/TJ)، (۲) همان با پیشوند `0x`، "
                            "(۳) الگوی عملگر مثل `/Image5 Do` یا `/KSPX* Do` با * و ? به‌عنوان wildcard. "
                            "بایت‌های هگز را از «نمای هگز» یا «فهرست عملگرها» پیدا کنید.",
                            "Manual removal: the q…Q or BT…ET block containing a match is deleted. Separate patterns with `|`. Three forms: "
                            "(1) hex bytes of text, e.g. `226409A0` (bytes of a Tj/TJ string), (2) the same with a `0x` prefix, "
                            "(3) an operator pattern like `/Image5 Do` or `/KSPX* Do` with * and ? wildcards. Find the bytes with Hex view or List operators."),
         "search_resource_streams": o("الگوها را درون Form XObjectها هم جستجو می‌کند؛ اگر یافت شد، فراخوانی Do آن فرم از صفحه حذف می‌شود. فقط همراه «جستجو در جریان محتوا» معنا دارد.",
                                      "Also searches inside Form XObjects; on a match the page's Do call of that form is removed. Only meaningful with Content-stream search."),
         "res_del": o("حذف تصاویر صفحه بر اساس ترتیبشان (به ترتیب شماره شیء). `1,3-4` = اول، سوم و چهارم؛ `-1` = آخری؛ `-1-3` = سه تای آخر. "
                      "هم منبع و هم فراخوانی Do آن حذف می‌شود. برای تصاویری مفید است که واترمارک هستند ولی شفافیت ندارند (اغلب آخرین تصویر اضافه‌شده).",
                      "Delete page images by position (ordered by object number). `1,3-4` = 1st, 3rd, 4th; `-1` = last; `-1-3` = last three. "
                      "Both the resource and its Do call are removed. Useful for opaque image watermarks (often the last image added)."),
         "res_skip": o("تصاویری که نباید حذف شوند، با همان قالب. اگر «حذف منابع تصویری» خالی باشد، **همه** تصاویر صفحه جز این‌ها حذف می‌شوند (مثلاً `-1` یعنی همه جز آخری).",
                       "Images to keep, same format. If “Delete image resources” is empty, **all** images on the page except these are deleted (e.g. `-1` keeps only the last)."),
     },
     fa_examples=[
         ("حذف همه انواع از کل سند", "روی «همه صفحات» بزنید و اجرا کنید.\n```\npdf-knife remove-watermark -i a.pdf -o b.pdf --all-pages\n```"),
         ("فقط واترمارک‌های حاشیه‌نویسی و تصویری", "کلیدهای «واترمارک حاشیه‌نویسی» و «واترمارک تصویری» را روشن کنید.\n```\npdf-knife remove-watermark -i a.pdf -o b.pdf --annot --image\n```"),
         ("فقط مواردی که کلمه «محرمانه» دارند", "در «کلیدواژه‌ها» یک ردیف «محرمانه» اضافه کنید و «واترمارک حاشیه‌نویسی»/«فرم» را روشن کنید."),
         ("پیش‌نمایش قبل از حذف", "«پیش‌نمایش» را روشن کنید، گزارش را بخوانید، سپس خاموش کنید و دوباره اجرا کنید."),
         ("حذف متنی که با هیچ آشکارسازی پیدا نمی‌شود", "با «نمای هگز» بایت‌های متن را پیدا کنید و در «جستجو در جریان محتوا» بنویسید، مثل `226409A018411C5F`."),
     ],
     en_examples=[
         ("Remove every type from the whole document", "Turn on All pages and run.\n```\npdf-knife remove-watermark -i a.pdf -o b.pdf --all-pages\n```"),
         ("Only annotation and image watermarks", "Turn on the annotation and image switches.\n```\npdf-knife remove-watermark -i a.pdf -o b.pdf --annot --image\n```"),
         ("Preview first", "Turn on Dry run, read the report, then turn it off and run again."),
         ("Text no detector finds", "Find its bytes with Hex view and enter them in Content-stream search, e.g. `226409A018411C5F`."),
     ])

tool("sanitize",
     fa_intro=("برای آماده‌کردن یک PDF جهت انتشار یا بایگانی امن. اگر هیچ گزینه‌ای روشن نباشد **همه** مراحل اجرا می‌شوند. "
               "ترتیب اجرا: رفع رمزگذاری ← صاف‌کردن/حذف فرم‌ها ← حذف حاشیه‌نویسی‌ها ← حذف اکشن‌ها ← حذف امضاها ← پاک‌کردن فراداده.\n\n"
               "> این نسخه اندروید فرم‌ها را **قبل** از حذف حاشیه‌نویسی‌ها صاف می‌کند تا مقادیر پرشده در حالت «همه» از بین نروند (اصلاح نسبت به نسخه اصلی؛ AUDIT.md)."),
     en_intro=("Prepares a PDF for publishing or safe archiving. With no switch on, **every** step runs. Order: remove encryption → "
               "flatten/remove forms → remove annotations → remove actions → remove signatures → clean metadata.\n\n"
               "> The Android port flattens forms **before** removing annotations so filled-in values survive the default “everything” mode "
               "(a fix over the original; see AUDIT.md)."),
     fa_warn="امضاهای دیجیتال حذف‌شده قابل بازگشت نیستند و سند دیگر «امضاشده» حساب نمی‌شود.",
     en_warn="Removed digital signatures cannot be restored; the document is no longer signed.",
     opts={
         "remove_perms": o("دیکشنری Encrypt و Perms حذف می‌شود تا محدودیت‌های چاپ/کپی/ویرایش برداشته شوند. برای فایلی که گذرواژه باز کردن دارد، گذرواژه را در «گذرواژه سند» وارد کنید؛ خروجی بدون رمز خواهد بود.",
                           "Removes the Encrypt dictionary and Perms so print/copy/edit restrictions disappear. For a file with an open password enter it under Document password; the output is unencrypted."),
         "flatten_forms": o("ظاهر هر فیلد فرم (مقدار پرشده) به محتوای صفحه اضافه و سپس AcroForm حذف می‌شود؛ مقادیر دیده می‌شوند ولی دیگر قابل ویرایش نیستند.",
                            "Each field's appearance (its filled value) is merged into the page content, then AcroForm is removed: values stay visible but are no longer editable."),
         "remove_forms": o("AcroForm بدون صاف‌کردن حذف می‌شود (فیلدها دیگر تعاملی نیستند). اگر «صاف‌کردن» هم روشن باشد، صاف‌کردن اولویت دارد.",
                           "Removes AcroForm without flattening. If Flatten is also on, flattening wins."),
         "remove_actions": o("اکشن باز شدن سند (OpenAction)، تریگرهای AA صفحه و سند، و اکشن‌های URI/Launch/JavaScript لینک‌ها حذف می‌شوند.",
                             "Removes the document OpenAction, page/document AA triggers and URI/Launch/JavaScript actions of links."),
         "remove_sigs": o("فیلدهای امضای دیجیتال (/Sig) و پرچم SigFlags حذف می‌شوند.", "Removes digital-signature fields (/Sig) and SigFlags."),
         "remove_annots": o("آرایه Annots همه صفحات حذف می‌شود (یادداشت‌ها، لینک‌ها، مهرها، ویجت‌ها).", "Removes the Annots array of every page (notes, links, stamps, widgets)."),
         "clean_meta": o("دیکشنری Info (عنوان، نویسنده، تاریخ‌ها…) و جریان فراداده XMP حذف می‌شوند.", "Removes the Info dictionary (title, author, dates…) and the XMP metadata stream."),
     },
     fa_examples=[("پاک‌سازی کامل", "```\npdf-knife sanitize -i a.pdf -o b.pdf\n```"),
                  ("فقط برداشتن محدودیت و امضا", "«حذف رمزگذاری» و «حذف امضاها» را روشن کنید.\n```\npdf-knife sanitize -i a.pdf -o b.pdf --remove-perms --remove-sigs\n```")],
     en_examples=[("Full clean-up", "```\npdf-knife sanitize -i a.pdf -o b.pdf\n```"),
                  ("Only restrictions and signatures", "```\npdf-knife sanitize -i a.pdf -o b.pdf --remove-perms --remove-sigs\n```")])

tool("analyze",
     fa_intro="یک گزارش درختی از هر صفحه: بلوک‌های متن، تصاویر، حاشیه‌نویسی‌ها، فرم‌ها، وضعیت‌های گرافیکی و **سرنخ‌های واترمارک**. قبل از حذف واترمارک اجرا کنید تا بفهمید واترمارک از چه نوعی است.",
     en_intro="A tree report of each page: text blocks, images, annotations, forms, graphics states and **watermark hints**. Run it before removing a watermark to see what kind it is.",
     fa_examples=[("تحلیل کل سند", "```\npdf-knife analyze a.pdf --all-pages\n```")],
     en_examples=[("Analyze the whole document", "```\npdf-knife analyze a.pdf --all-pages\n```")])

# ---------------------------------------------------------------- diagnostics
tool("list-res",
     fa_intro="همه منابع صفحه (فونت‌ها، تصاویر، فرم‌ها، ExtGState، …) با شناسه شیء، زیرنوع و اندازه جریان.",
     en_intro="Every resource of the page (fonts, images, forms, ExtGState…) with object ID, subtype and stream size.",
     opts={
         "query": o("فقط منابعی که **نامشان** شامل این متن است (مثلاً `Im` برای تصاویر Im0، Im1 … یا `F` برای فونت‌ها).",
                    "Only resources whose **name** contains this text (e.g. `Im` for Im0, Im1… or `F` for fonts)."),
         "name": o("فقط منبعی با همین نام دقیق، مثل `Im0` یا `F1`.", "Only the resource with exactly this name, e.g. `Im0` or `F1`."),
         "show_stream": o("همراه «نام دقیق منبع»: محتوای جریان آن منبع (مثلاً محتوای یک Form XObject) چاپ می‌شود.",
                          "With Exact resource name: prints that resource's stream content (e.g. a Form XObject's operators)."),
     })
tool("list-images", fa_intro="ابعاد، فضای رنگ، فیلتر فشرده‌سازی، SMask و اندازه هر تصویر صفحه. نام منبع (مثل Im0) را برای «استخراج تصویر» و «حذف منبع» از این‌جا بردارید.",
     en_intro="Size, colour space, filter, SMask and byte size of each image. Take resource names (Im0…) from here for Extract image and Delete resource.")
tool("list-annots", fa_intro="فهرست همه حاشیه‌نویسی‌ها با زیرنوع، مختصات، پرچم‌ها و محتوا. برای فهمیدن اینکه واترمارک از نوع حاشیه‌نویسی است یا نه.",
     en_intro="All annotations with subtype, rectangle, flags and contents — tells you whether a watermark is an annotation.")
tool("font-info", fa_intro="رمزگذاری فونت‌ها، وجود ToUnicode و جدول عرض‌ها؛ برای فهمیدن علت متن به‌هم‌ریخته هنگام کپی/استخراج.",
     en_intro="Font encodings, ToUnicode presence and width tables — to diagnose garbled copied/extracted text.",
     opts={"name": o("فقط فونت با این نام منبع (مثل F1).", "Only the font with this resource name (e.g. F1)."),
           "cmap": o("محتوای CMap نوع ToUnicode (نگاشت کد به یونیکد) چاپ می‌شود.", "Prints the ToUnicode CMap (code → Unicode mapping)."),
           "widths": o("جدول Widths (عرض هر نویسه) چاپ می‌شود.", "Prints the Widths table.")})
tool("doc-info", fa_intro="نسخه PDF، تعداد صفحات و اشیا، وضعیت رمزگذاری، دیکشنری Info و خلاصه Catalog.",
     en_intro="PDF version, page and object counts, encryption, Info dictionary and a Catalog summary.")
tool("outline", fa_intro="درخت نشانک‌ها (بوکمارک‌ها) با شماره صفحه مقصد.", en_intro="The bookmark tree with target pages.",
     opts={"depth": o("حداکثر عمق نمایش؛ از ۰ شمرده می‌شود: `0` = فقط سطح اول، `1` = دو سطح. خالی = همه سطوح.",
                      "Maximum depth, counted from 0: `0` = top level only, `1` = two levels. Empty = all.")})
tool("obj", fa_intro="مرورگر خام اشیا. بدون هیچ گزینه، خلاصه‌ای از اشیا نمایش داده می‌شود.",
     en_intro="Raw object browser. With no option it prints an overview.",
     opts={"id": o("شماره شیء برای نمایش (عدد اول در `12 0 R`).", "Object number to show (the first number of `12 0 R`)."),
           "trailer": o("دیکشنری Trailer (ریشه، Info، Encrypt، ID).", "The trailer dictionary (Root, Info, Encrypt, ID)."),
           "catalog": o("شیء Catalog (ریشه سند).", "The Catalog (document root)."),
           "stream": o("برای اشیای جریانی، محتوای رمزگشایی‌شده هم چاپ شود.", "For stream objects also print the decoded content.")})
tool("hex-view", fa_intro="بایت‌های جریان محتوای صفحه به‌صورت هگز و متن. برای پیدا کردن بایت‌های یک متن خاص جهت «جستجو در جریان محتوا».",
     en_intro="Hex + text dump of the page content stream; use it to find the bytes of a text for Content-stream search.")
tool("text-info", fa_intro="هر قطعه متن با مختصات (X، Y)، فونت و اندازه. برای آزمودن اینکه استخراج متن درست کار می‌کند.",
     en_intro="Every text run with (X, Y), font and size — tests whether text extraction works.")
tool("inspect", fa_intro="گزارش ترکیبی بازرسی؛ اگر هیچ کلیدی روشن نباشد همه بررسی‌ها انجام می‌شود.",
     en_intro="Combined inspection report; with no switch on, all checks run.",
     opts={"annots": o("بررسی حاشیه‌نویسی‌ها.", "Check annotations."), "resources": o("بررسی منابع (منابع گم‌شده یا استفاده‌نشده).", "Check resources (missing/unused)."),
           "raw": o("خروجی خام اشکال‌زدایی (جزئیات داخلی).", "Raw debug output."), "text": o("بررسی متن و موقعیت‌ها.", "Check text and positions.")})
tool("page-info",
     fa_intro="همه کادرهای صفحه (MediaBox، CropBox، BleedBox، TrimBox، ArtBox) و چرخش را نشان می‌دهد. با «تنظیم کادر» یا «تنظیم چرخش» تغییر می‌دهد؛ در این حالت «ذخیره PDF تغییریافته» باید روشن باشد.",
     en_intro="Shows every page box and the rotation. With Set box or Set rotation it changes them; then Write modified PDF must be on.",
     opts={"set_box": o("کادری که تنظیم شود. MediaBox = اندازه کاغذ، CropBox = ناحیه نمایش/برش.", "Which box to set. MediaBox = paper size, CropBox = visible/cropped area."),
           "rect": o("چهار عدد: گوشه پایین-چپ (llx lly) و بالا-راست (urx ury) به واحد پوینت (۱/۷۲ اینچ). اعداد منفی مجازند. A4 = `0 0 595 842`.",
                     "Four numbers: lower-left (llx lly) and upper-right (urx ury) in points (1/72 in). Negative values allowed. A4 = `0 0 595 842`."),
           "output": o("برای تغییر کادر/چرخش لازم است: نام PDF خروجی.", "Required when setting a box/rotation: name of the output PDF."),
           "rotate": o("نمایش زاویه چرخش (همیشه هم نمایش داده می‌شود؛ برای سازگاری با نسخه اصلی).", "Show rotation (always shown anyway; kept for compatibility)."),
           "set_rotate": o("زاویه چرخش جدید صفحه: فقط 0، 90، 180 یا 270.", "New page rotation: 0, 90, 180 or 270 only.")})

# ---------------------------------------------------------------- surgical ---
tool("extract", fa_intro="جریان محتوای خام صفحه (فهرست عملگرهای رسم). بدون فایل خروجی روی صفحه نمایش داده می‌شود؛ با فایل خروجی (فقط تک‌صفحه) ذخیره می‌شود تا ویرایش و با «درون‌ریزی» برگردانده شود.",
     en_intro="The page's raw content stream. Without an output file it is shown on screen; with one (single page only) it is saved for editing and re-import.",
     opts={"output": o("ذخیره در فایل متنی؛ با چند صفحه هم‌زمان کار نمی‌کند (خطا می‌دهد).", "Save to a text file; not allowed together with several pages.")},
     fa_examples=[("چرخه استخراج ← ویرایش ← درون‌ریزی", "۱. «استخراج» با فایل خروجی `content.txt`.\n۲. فایل را ذخیره و با یک ویرایشگر متن تغییر دهید.\n۳. «درون‌ریزی» با همان صفحه و فایل ویرایش‌شده.")],
     en_examples=[("Extract → edit → import round trip", "1. Extract with output `content.txt`.\n2. Save and edit it in a text editor.\n3. Import it back into the same page.")])
tool("import", fa_intro="محتوای یک صفحه را کاملاً با یک فایل متنی جریان محتوا جایگزین می‌کند.", en_intro="Replaces a page's content entirely with a content-stream text file.",
     fa_warn=SURGICAL_WARN_FA, en_warn=SURGICAL_WARN_EN,
     opts={"stream_file": o("فایل متنی حاوی عملگرهای PDF (معمولاً خروجی ویرایش‌شده «استخراج»).", "Text file with PDF operators (usually an edited Extract output)."),
           "strip_whitespace": o("خطوط خالی پیش از درون‌ریزی حذف می‌شوند.", "Blank lines are removed before importing.")})
tool("list-ops", fa_intro="هر عملگر صفحه با شماره (از ۰)، دسته و عملوندها. شماره‌ها ورودی «حذف عملگرها»، «اصلاح عملگر» و «درج عملگر» هستند.",
     en_intro="Every page operator with its index (from 0), category and operands — the indices used by Delete/Patch/Insert operator.",
     opts={"category": o("فقط یک دسته: textshow (نمایش متن)، textpos، textstate، path، paint، color، gstate، xobject، marked، … (از فهرست انتخاب کنید).",
                         "Only one category: textshow, textpos, textstate, path, paint, color, gstate, xobject, marked… (pick from the list)."),
           "op": o("فقط این عملگرها؛ هر ردیف یکی، مثل `Tj` و `TJ`.", "Only these operators, one per row, e.g. `Tj` and `TJ`."),
           "stats": o("آمار تعداد هر عملگر.", "Count of each operator."), "offsets": o("آفست بایتی هر عملگر در جریان.", "Byte offset of each operator in the stream."),
           "xobject": o("به‌جای صفحه، عملگرهای درون یک Form XObject (مثل `Fm0`) را فهرست کن.", "List the operators inside a Form XObject (e.g. `Fm0`) instead of the page.")})
tool("delete-ops", fa_intro="عملگرهای یک بازه شماره را حذف می‌کند (شماره‌ها از «فهرست عملگرها»).", en_intro="Deletes the operators in an index range (indices from List operators).",
     fa_warn=SURGICAL_WARN_FA + " حذف نیمی از یک جفت (مثل BT بدون ET یا q بدون Q) صفحه را خراب می‌کند.",
     en_warn=SURGICAL_WARN_EN + " Deleting half of a pair (BT without ET, q without Q) breaks the page.",
     opts={"range": o("شماره شروع و پایان (هر دو شامل)، مثل `10` و `20`.", "Start and end index (inclusive), e.g. `10` and `20`."),
           "skip": o("شماره‌هایی داخل بازه که نباید حذف شوند؛ هر ردیف یکی.", "Indices inside the range to keep, one per row.")})
tool("replace", fa_intro="رشته‌ای را در متن‌های Tj/TJ صفحه جستجو و جایگزین می‌کند. اگر چیزی پیدا نشود، فایل خروجی ساخته نمی‌شود (پیام «No matching text found»).",
     en_intro="Searches and replaces inside the page's Tj/TJ strings. If nothing matches, no output file is written.",
     fa_warn="فقط متنی که با رمزگذاری ساده (ASCII/UTF-8) ذخیره شده پیدا می‌شود؛ متن فونت‌های زیرمجموعه/CID معمولاً قابل جستجو نیست.",
     en_warn="Only text stored in a simple (ASCII/UTF-8) encoding matches; subset/CID fonts usually do not.",
     opts={"old": o("متنی که جستجو می‌شود (الزامی). دنباله‌های \\n و \\t پشتیبانی می‌شوند.", "Text to find (required). \\n and \\t escapes are supported."),
           "new": o("متن جایگزین؛ خالی = حذف متن یافت‌شده.", "Replacement; empty = delete the match."),
           "regex": o("«رشته قدیمی» یک عبارت باقاعده است (مثل `page \\d+`) و در «رشته جدید» می‌توانید از `$1` استفاده کنید.",
                      "Old string is a regular expression (e.g. `page \\d+`); New may use `$1`.")})
PATCH_OPTS = {
    "obj_id": o("شماره یک شیء جریانی (مثلاً جریان محتوا یا یک فرم) که مستقیم ویرایش شود؛ بر «شماره صفحه» و «Form XObject» مقدم است.",
                "Number of a stream object to edit directly; overrides Page and Form XObject."),
    "operands": o("عملوندها به ترتیب، هر ردیف یکی: عدد `1` `0.5` `-10`، نام `/F1`، متن `Hello` (بدون پرانتز)، `true`/`false`، `null`.",
                  "Operands in order, one per row: numbers `1` `0.5` `-10`, names `/F1`, text `Hello` (no parentheses), `true`/`false`, `null`."),
    "xobject": o("به‌جای جریان صفحه، درون این Form XObject (مثل `Fm0`) کار کن.", "Work inside this Form XObject (e.g. `Fm0`) instead of the page stream."),
}
tool("patch-op", fa_intro="عملوندهای عملگری که شماره‌اش را دارید تغییر می‌دهد: رنگ، موقعیت، اندازه فونت یا متن.",
     en_intro="Changes the operands of the operator at an index: colour, position, font size or text.",
     fa_warn=SURGICAL_WARN_FA, en_warn=SURGICAL_WARN_EN,
     opts=dict(PATCH_OPTS, **{
         "index": o("شماره عملگر از ستون اول «فهرست عملگرها» (از ۰).", "Operator index from the first column of List operators (from 0)."),
         "operator": o("برای اطمینان: نام عملگر مورد انتظار (مثل `rg`). اگر در آن شماره عملگر دیگری باشد، کار متوقف می‌شود.",
                       "Safety check: the expected operator name (e.g. `rg`); if the index holds another operator the command stops.")}),
     fa_examples=[("قرمز کردن رنگ", "عملگر `rg` شماره ۴۲ را پیدا کنید؛ عملوندها: `1`، `0`، `0`.\n```\npdf-knife patch-op -i a.pdf -o b.pdf --index 42 --operator rg --operands 1 0 0\n```")],
     en_examples=[("Make a colour red", "```\npdf-knife patch-op -i a.pdf -o b.pdf --index 42 --operator rg --operands 1 0 0\n```")])
tool("insert-op", fa_intro="یک عملگر جدید پیش از شماره داده‌شده درج می‌کند (۰ = ابتدا؛ عدد بزرگ‌تر از تعداد = انتها).",
     en_intro="Inserts a new operator before the given index (0 = start; beyond the end = append).",
     fa_warn=SURGICAL_WARN_FA, en_warn=SURGICAL_WARN_EN,
     opts=dict(PATCH_OPTS, **{
         "index": o("محل درج: پیش از این شماره.", "Insert before this index."),
         "operator": o("نام عملگر جدید، مثل `rg` (رنگ)، `cm` (تبدیل)، `Tj` (متن)، `w` (ضخامت خط).", "New operator, e.g. `rg` (colour), `cm` (transform), `Tj` (text), `w` (line width).")}))
tool("del-res", fa_intro="یک منبع را از دیکشنری Resources صفحه حذف می‌کند (خود فراخوانی‌ها در محتوا باقی می‌مانند).",
     en_intro="Removes a resource from the page's Resources dictionary (calls in the content stay).",
     fa_warn=SURGICAL_WARN_FA + " این دستور فقط وقتی کار می‌کند که Resources مستقیم در خود صفحه تعریف شده باشد (محدودیت نسخه اصلی).",
     en_warn=SURGICAL_WARN_EN + " Works only when Resources is defined directly in the page (limitation of the original).",
     opts={"res_type": o("نوع منبع: XObject (تصویر/فرم)، Font، ExtGState، ColorSpace، Pattern، Shading، Properties.", "Resource type: XObject, Font, ExtGState, ColorSpace, Pattern, Shading, Properties."),
           "res_name": o("نام منبع، مثل `Im0` یا `F1` (از «فهرست منابع»).", "Resource name, e.g. `Im0` or `F1` (from List resources).")})
tool("extract-image", fa_intro="یک تصویر را از صفحه بیرون می‌کشد. تصاویر JPEG دقیقاً همان‌طور ذخیره می‌شوند؛ بقیه به‌صورت بایت‌های خام رمزگشایی‌شده (بدون سربرگ تصویر) ذخیره می‌شوند.",
     en_intro="Extracts one image. JPEGs are saved byte-for-byte; others as decoded raw pixel bytes (no image header).",
     opts={"res_name": o("نام منبع تصویر، مثل `Im0` (از «فهرست تصاویر»).", "Image resource name, e.g. `Im0` (from List images)."),
           "output": o("نام فایل تصویر؛ برای JPEG پسوند `.jpg`، برای بقیه مثلاً `.raw`.", "Image file name; `.jpg` for JPEGs, e.g. `.raw` otherwise.")})
tool("set-obj", fa_intro="یک کلید را در دیکشنری هر شیء تنظیم یا حذف می‌کند.", en_intro="Sets or deletes a key in any object's dictionary.",
     fa_warn=SURGICAL_WARN_FA, en_warn=SURGICAL_WARN_EN,
     opts={"id": o("شماره شیء (از «مرورگر اشیا»).", "Object number (from Object browser)."),
           "key": o("نام کلید بدون `/`، مثل `Rotate`.", "Key name without `/`, e.g. `Rotate`."),
           "value": o("مقدار: عدد صحیح `90`، اعشاری `0.5`، `true`/`false`، نام `/Name`، رشته `\"متن\"` (با گیومه)، `null`، یا `delete` برای حذف کلید.",
                      "Value: integer `90`, real `0.5`, `true`/`false`, name `/Name`, string `\"text\"` (with quotes), `null`, or `delete` to remove the key.")})

# ---------------------------------------------------------------- organize ---
tool("merge", fa_intro="چند PDF را به ترتیب فهرست در یک فایل ادغام می‌کند. ترتیب را با دکمه‌های بالا/پایین تغییر دهید.",
     en_intro="Merges several PDFs in list order into one file. Reorder with the up/down buttons.",
     opts={"inputs": o("فایل‌های ورودی به ترتیب ادغام. با «افزودن فایل‌ها» چند فایل را یک‌جا انتخاب کنید.", "Input files in merge order. Add several at once with Add files."),
           "pages": o("قاعده: بدون ردیف = همه صفحات هر فایل؛ **یک** ردیف = همان محدوده برای همه فایل‌ها؛ **N** ردیف (N = تعداد فایل‌ها) = محدوده هر فایل به ترتیب. هر ردیف مثل `1,3,5-8`.",
                       "Rule: no rows = all pages of each file; **one** row = the same range for every file; **N** rows (N = number of files) = one range per file in order. Each row like `1,3,5-8`.")},
     fa_examples=[("صفحات ۱–۲ از فایل اول، ۳ از دوم و ۵–۷ از سوم", "سه فایل اضافه کنید و سه ردیف بنویسید: `1-2`، `3`، `5-7`.\n```\npdf-knife merge a.pdf b.pdf c.pdf --pages 1-2 3 5-7 -o out.pdf\n```")],
     en_examples=[("Pages 1–2 of the first, 3 of the second, 5–7 of the third", "```\npdf-knife merge a.pdf b.pdf c.pdf --pages 1-2 3 5-7 -o out.pdf\n```")])
tool("page-op", fa_intro=("حذف، چرخش، نگه‌داشتن یا بازچینی صفحات. ترتیب اجرا: ابتدا **چرخش** (با شماره‌های اصلی)، سپس **حذف/نگه‌داشتن**، "
                          "و در آخر **بازچینی** با شماره‌گذاری **جدید** پس از حذف. بازچینی باید همه صفحات باقی‌مانده را دقیقاً یک بار نام ببرد."),
     en_intro=("Delete, rotate, keep or reorder pages. Order: **rotate** first (original numbers), then **delete/keep**, then **reorder** "
               "using the **new** numbering after deletion. Reorder must list every remaining page exactly once."),
     opts={"delete": o("شماره صفحاتی که حذف شوند؛ هر ردیف یک عدد.", "Page numbers to delete, one per row."),
           "rotate": o("قاعده `صفحه:زاویه`، مثل `1:90`؛ زاویه 0/90/180/270. هر ردیف یک قاعده.", "Rules `page:angle`, e.g. `1:90`; angle 0/90/180/270. One per row."),
           "keep": o("فقط این صفحات بمانند (بقیه حذف). اگر پر باشد «حذف صفحات» نادیده گرفته می‌شود.", "Keep only these pages (others are deleted). When set, Delete is ignored."),
           "reorder": o("ترتیب جدید همه صفحات، هر ردیف یک شماره؛ مثلاً `3`، `1`، `2`.", "New order of all pages, one number per row, e.g. `3`, `1`, `2`.")},
     fa_examples=[("وارونه‌کردن ترتیب یک سند ۳ صفحه‌ای", "در «ترتیب جدید» ردیف‌های `3`، `2`، `1`.")],
     en_examples=[("Reverse a 3-page document", "Reorder rows `3`, `2`, `1`.")])
tool("auto-outline",
     fa_intro=("برای PDF بدون فهرست، نشانک می‌سازد. حالت ساده: یک نشانک برای هر صفحه («Page 1» یا با پیشوند دلخواه). "
               "با «تشخیص عنوان‌ها» ابتدا صفحه فهرست مطالب (اگر باشد) خوانده می‌شود و در غیر این صورت درشت‌ترین خطوط هر صفحه عنوان در نظر گرفته می‌شوند. "
               "خطوط بالای صفحه (y > 740) که کوتاه‌اند به‌عنوان سرصفحه کنار گذاشته می‌شوند."),
     en_intro=("Creates bookmarks for a PDF without an outline. Simple mode: one bookmark per page. With Detect headings a table-of-contents page is "
               "read first if present, otherwise the largest lines of each page become titles. Short lines near the top (y > 740) are treated as running headers."),
     opts={"title_prefix": o("پیشوند عنوان در حالت یک-نشانک-برای-هر-صفحه. پیش‌فرض «Page» (→ «Page 1»)؛ مثلاً «صفحه» بنویسید (→ «صفحه 1»).",
                             "Title prefix in one-bookmark-per-page mode. Default “Page” (→ “Page 1”); e.g. use `Chapter` or `صفحه`."),
           "detect_headings": o("عنوان‌های واقعی را از متن صفحات تشخیص بده.", "Detect real headings from the page text."),
           "hierarchical": o("سطح هر عنوان (فصل/بخش/زیربخش) را از شماره‌گذاری (مثل «Chapter 1»، «1.1»، «فصل ۱») یا اندازه قلم تعیین کن تا درخت چندسطحی ساخته شود.",
                             "Derive the level (chapter/section/subsection) from numbering (“Chapter 1”, “1.1”, “Section 2”) or font size to build a tree."),
           "preview_headings": o("فقط عنوان‌ها و سطح‌ها را نمایش بده و فایلی ننویس (همراه «تشخیص عنوان‌ها»).", "Only print the detected titles and levels, write nothing (with Detect headings)."),
           "min_font_size": o("حداقل اندازه قلم برای عنوان بودن (پیش‌فرض ۱۶). اگر عنوانی پیدا نشد کمترش کنید.", "Minimum font size of a heading (default 16). Lower it if nothing is found."),
           "max_per_page": o("حداکثر تعداد عنوان از هر صفحه (پیش‌فرض ۱).", "Maximum headings taken per page (default 1)."),
           "chapter_pattern": o("عبارت باقاعده سفارشی برای سطح ۱، مثل `^فصل`.", "Custom regex for level 1, e.g. `^Chapter`."),
           "section_pattern": o("عبارت باقاعده سطح ۲، مثل `^\\d+\\.\\d+`.", "Custom regex for level 2, e.g. `^\\d+\\.\\d+`."),
           "subsection_pattern": o("عبارت باقاعده سطح ۳.", "Custom regex for level 3."),
           "fallback_to_pages": o("اگر عنوانی پیدا نشد، به‌جای خطا یک نشانک برای هر صفحه بساز.", "If no heading is found, make one bookmark per page instead of failing."),
           "force": o("اگر سند از قبل فهرست دارد، آن را بازنویسی کن (بدون این گزینه خطا می‌دهد).", "Overwrite an existing outline (otherwise the command refuses).")})

# ──────────────────────────────────────────────────────────── guide chapters ──
# Free-form chapters. Each: (anchor, fa_title, en_title, fa_body, en_body). "{TOOLS}" marks where the
# per-command reference is inserted.
CHAPTERS = [
    ("intro", "معرفی", "Introduction",
     """**PDF Knife** («چاقوی PDF») نسخه کامل اندرویدی ابزار خط فرمان [pdf-knife](https://github.com/zeromoul/pdf-knife) اثر molin است. همان کد Rust اصلی داخل برنامه اجرا می‌شود؛ بنابراین هر ۲۷ دستور و هر ۱۶۶ گزینه دقیقاً مثل نسخه دسکتاپ کار می‌کنند — بدون اینترنت و بدون ارسال فایل به جایی. نسخه اندروید یک دستور بیشتر هم دارد: **حذف خودکار هوشمند** (`auto-clean`).

کاربردهای اصلی:
- **حذف خودکار هوشمند**: یافتن و حذف سرصفحه/پاصفحه/لوگو/نوار برند تکراری و واترمارک‌ها با چند لمس، با گزارش و راستی‌آزمایی.
- **حذف واترمارک** (هشت نوع مختلف) با گزارش دقیق از آنچه حذف شده.
- **پاک‌سازی و ایمن‌سازی**: برداشتن محدودیت‌ها، صاف‌کردن فرم‌ها، حذف اکشن‌ها، امضاها، حاشیه‌نویسی‌ها و فراداده.
- **عیب‌یابی**: دیدن ساختار داخلی صفحه، منابع، فونت‌ها، متن، اشیا و بایت‌ها.
- **جراحی دقیق** برای کاربران پیشرفته: ویرایش مستقیم عملگرهای جریان محتوا.
- **سازمان‌دهی**: ادغام، حذف/چرخش/بازچینی صفحات، کادرهای صفحه و ساخت خودکار نشانک.

> از نسخه 0.3.2 همهٔ پیام‌ها و گزارش‌های هسته، خطاها و راهنمای `--help` به **فارسی** است (در تنظیمات با زبان English، انگلیسی). این راهنما معنای هر گزینه را به فارسی توضیح می‌دهد.""",
     """**PDF Knife** is a complete Android port of the [pdf-knife](https://github.com/zeromoul/pdf-knife) command-line tool by molin. The original Rust code runs inside the app, so all 27 commands and all 166 options behave exactly like the desktop tool (the Android port adds one more: **Smart Auto Remove**, `auto-clean`) — offline, nothing is uploaded.

Main uses:
- **Smart Auto Remove**: find and remove repeated headers/footers/logos/brand bars and watermarks in a few taps, with a report and verification.
- **Watermark removal** (eight kinds) with a precise report.
- **Sanitizing**: remove restrictions, flatten forms, remove actions, signatures, annotations and metadata.
- **Diagnostics**: page structure, resources, fonts, text, objects and bytes.
- **Surgical tools** for advanced users: edit content-stream operators directly.
- **Organizing**: merge, delete/rotate/reorder pages, page boxes, automatic bookmarks.

> Since 0.3.2 every core message, report, error and `--help` text is in **Persian** by default; with the app language set to English (or `--lang en`) the core speaks English. This guide explains every option."""),
    ("quick-start", "شروع سریع", "Quick start",
     """1. در صفحه اصلی، در کارت «PDF فعلی» روی **انتخاب** بزنید و فایل را برگزینید (یا از برنامه دیگری PDF را با «اشتراک‌گذاری» یا «باز کردن با» به PDF Knife بفرستید).
2. ابزار موردنظر را از فهرست انتخاب کنید (کادر جستجو بالای فهرست کمک می‌کند).
3. گزینه‌ها را تنظیم کنید. کارت «خط فرمان» همیشه دستور معادل را نشان می‌دهد.
4. **اجرا** را بزنید. کارت نتیجه سبز (موفق) یا قرمز (ناموفق) است و خروجی متنی را نشان می‌دهد.
5. اگر فایلی ساخته شده، **ذخیره** را بزنید و محل ذخیره را انتخاب کنید، یا **اشتراک‌گذاری** / **استفاده به‌عنوان PDF فعلی** (برای زنجیره‌کردن ابزارها).

دکمه **راهنما** (آیکون ؟) در هر ابزار شما را مستقیم به بخش همان ابزار در این راهنما می‌برد و دکمه **‎--help‎** راهنمای اصلی خط فرمان همان دستور را اجرا می‌کند.""",
     """1. On the home screen tap **Choose** in the “Current PDF” card (or send a PDF to PDF Knife from another app with Share / Open with).
2. Pick a tool from the list (use the search box).
3. Set the options. The “Command line” card always shows the equivalent command.
4. Tap **Run**. The result card is green (success) or red (failure) and shows the text output.
5. If a file was produced, tap **Save** and choose where to store it, or **Share** / **Use as current PDF** to chain tools.

The **help** button (?) in every tool opens that tool's section of this guide; the **--help** button runs the original command-line help."""),
    ("smart-auto", "حذف خودکار هوشمند", "Smart Auto Remove",
     """دکمه بزرگ **حذف خودکار هوشمند** در صفحه اصلی، همه کار را با چند لمس انجام می‌دهد:

1. **انتخاب PDF** (اگر رمز دارد، گذرواژه را وارد کنید).
2. **تحلیل کامل**: همه ابزارهای تحلیل هسته روی همه صفحات اجرا می‌شوند (تحلیل ساختار، اطلاعات سند، منابع، عملگرها، متن، کادرها، فهرست، حاشیه‌نویسی‌ها، تصاویر، فونت‌ها) و نتیجه در گزارش‌ها ثبت می‌شود؛ سپس موتور حذف خودکار عناصر تکراری (سرصفحه، پاصفحه، لوگو، نوار برند، مهر) و واترمارک‌ها را پیدا می‌کند — چه شفاف باشند چه مات.
3. **صفحه نتایج**: موارد بر اساس نوع گروه‌بندی شده‌اند، با پوشش صفحات، **درصد اطمینان**، **دلایل اصلی** (سهم هر ویژگی)، پیش‌نمایش متن، تصویر کوچک عنصر و **پیش‌نمایش قبل/بعد** صفحه. موارد «پیشنهادی» (حذف خودکار) از قبل تیک خورده‌اند؛ موارد «بپرس» را خودتان انتخاب کنید؛ موارد «نگه‌دار» پنهان‌اند (با «نمایش موارد نگه‌داشته‌شده» دیده می‌شوند).
4. **حذف مرحله‌ای**: موارد انتخاب‌شده حذف می‌شوند، خروجی دوباره تحلیل می‌شود و اگر چیزی ماند، با راهبرد دیگری تکرار می‌شود (حداکثر ۵ دور). هر دوری که متن اصلی را تغییر دهد برگشت داده می‌شود.
5. **گزارش نهایی**: آنچه در هر صفحه حذف شد، دورها و راهبردها، راستی‌آزمایی (تعداد صفحات، سالم بودن فایل، متن اصلی، مقایسه پیکسلی بیرون از نواحی حذف‌شده)؛ ذخیره یا اشتراک‌گذاری خروجی. همه‌چیز در گزارش‌ها ثبت می‌شود و خروجی Markdown گزارش، گزارش کامل اجرای خودکار را هم دارد.

> شماره صفحه‌ها به‌طور پیش‌فرض حذف نمی‌شوند؛ کلید «حذف شماره صفحه‌ها هم» را روشن کنید. متن‌هایی که در هر صفحه فرق دارند (مثل عنوان فصل) هرگز پیشنهاد حذف نمی‌شوند.""",
     """The big **Smart Auto Remove** button on the home screen does everything in a few taps:

1. **Pick a PDF** (enter the password if it has one).
2. **Full analysis**: every analysis tool of the core runs on all pages (analyze, document info, resources, operators, text, page boxes, outline, annotations, images, fonts) and is logged; then the auto-remove engine finds repeated elements (headers, footers, logos, brand bars, stamps) and watermarks — transparent or opaque.
3. **Results screen**: candidates grouped by type with page coverage, **confidence**, **top reasons** (feature contributions), text preview, a thumbnail of the element and a **before/after** page preview. Recommended (auto) items are pre-selected; choose “ask” items yourself; “keep” items are hidden (show them with “Show kept items”).
4. **Iterative removal**: the selection is removed, the output is re-analyzed and anything left is retried with another strategy (up to 5 passes). Any pass that changes body text is rolled back.
5. **Final report**: what was removed on each page, passes and strategies, verification (page count, file integrity, body text, pixel comparison outside the removed regions); save or share the output. Everything is logged and the Markdown log export contains the full auto-run report.

> Page numbers are kept by default; turn on “Also remove page numbers”. Text that differs per page (such as chapter titles) is never recommended."""),
    ("auto-algorithm", "الگوریتم حذف خودکار", "Smart Auto Remove algorithm",
     """تصمیم‌گیری با قاعده‌های ثابت ساده انجام نمی‌شود؛ یک موتور چندمرحله‌ای است (جزئیات کامل در `docs/AUTO_ALGORITHM.md`):

1. **تفسیر محتوا و بلوک‌بندی**: جریان محتوای هر صفحه با پشته وضعیت گرافیکی اجرا می‌شود؛ برای هر عملگر کادر واقعی روی صفحه (حتی داخل Form XObjectها)، شفافیت، رنگ، زاویه، متن و فونت محاسبه می‌شود. صفحه به «بلوک» تقسیم می‌شود: گروه q…Q، متن BT…ET، مسیر، Do، تصویر درون‌خطی، بخش Artifact. گروه‌هایی که ناحیه برش بزرگ دارند (مثل `/PlacedPDF` در InDesign) ظرف متن اصلی‌اند و بلوک‌های داخلشان «درون ناحیه برش متن اصلی» علامت می‌خورند.
2. **خوشه‌بندی بدون نظارت**: بلوک‌ها با هش ساختاری (عملگرها + منابع حل‌شده + رشته‌ها، بدون مختصات) گروه و سپس با **DBSCAN** روی موقعیت/اندازه (ε = تلرانس) تفکیک می‌شوند تا تکرارهایی با جابه‌جایی کم یک خوشه شوند. متن‌های متغیر درون نوار بالا/پایین بر اساس «جایگاه» خوشه می‌شوند (شماره صفحه، عنوان جاری).
3. **بردار ویژگی (۲۰ ویژگی)**: پوشش صفحات، تکرار، ثبات موقعیت، قرار گرفتن در نوار سرصفحه/پاصفحه، سهم مساحت، شفافیت، زاویه چرخش، برچسب Artifact/Watermark، لایه OCG با نام واترمارک، یکسانی هش جریان، الگوی متن (URL، ایمیل، ‎@شناسه، تلفن، کلیدواژه)، تضاد اشباع رنگ با متن اصلی، فونت متفاوت با متن اصلی، ترتیب رسم (اول/آخر)، عضویت در ناحیه برش متن اصلی، تغییر محتوا بین صفحات، مهر/حاشیه‌نویسی، شماره صفحه، ناحیه بزرگ مات، SMask.
4. **مدل احتمالاتی**: امتیاز لجستیک P = σ(b + Σ wᵢ·fᵢ) با وزن‌های لگاریتم نسبت درست‌نمایی (سبک بیز ساده). سهم هر ویژگی wᵢ·fᵢ همان «دلایل» نمایش‌داده‌شده است.
5. **تصمیم چندمعیاره**: TOPSIS روی ۶ معیار (تکرار، مکان، الگوی محتوا، ناهنجاری ظاهری، متمایز بودن، ایمنی متن اصلی) با وزن‌هایی از ماتریس مقایسه زوجی **AHP** (بردار ویژه اصلی، نسبت سازگاری زیر ۰٫۱).
6. **اطمینان و سه گروه**: اطمینان = ۰٫۷۵·P + ۰٫۲۵·TOPSIS؛ با «وتوی ایمنی» برای محتوای متغیر، درون ناحیه برش یا ناحیه بزرگ مات. ≥۰٫۷۰ حذف خودکار، ≥۰٫۴۵ بپرس، کمتر نگه‌دار.
7. **جستجوی راهبرد حذف**: برای هر مورد راهبردها (حذف بلوک، حذف فقط عملگرهای رسم، خالی کردن XObject، حذف حاشیه‌نویسی، جستجوی جریان هسته، آشکارسازهای هسته با سه آستانه شفافیت) با **جستجوی پرتویی** امتحان می‌شوند و با تابع هدف J = شواهد حذف‌شده − ۱۰·آسیب به متن اصلی − هزینه امتیاز می‌گیرند. هر حالتی که آسیب داشته باشد برگشت داده می‌شود.
8. **چند دور و راستی‌آزمایی**: پس از هر دور، خروجی دوباره تحلیل می‌شود؛ موارد باقی‌مانده با راهبردهای امتحان‌نشده تکرار می‌شوند. در پایان: تعداد صفحات، بازخوانی فایل، مقایسه چندمجموعه‌ای متن و بلوک‌های متن اصلی، و در برنامه مقایسه پیکسلی بیرون از نواحی حذف‌شده.""",
     """Decisions are not simple fixed rules; a multi-stage engine makes them (full details in `docs/AUTO_ALGORITHM.md`):

1. **Content interpretation and blocks**: each page's content stream is executed with a graphics-state stack; for every operator the real page-space box (also inside Form XObjects), opacity, colour, angle, text and font are computed. The page is split into blocks: q…Q group, BT…ET text, path, Do, inline image, Artifact section. Groups with a large clip (e.g. InDesign `/PlacedPDF`) are body containers; their children are marked “inside the body clip”.
2. **Unsupervised clustering**: blocks are grouped by a structure hash (operators + resolved resources + strings, no coordinates), then split with **DBSCAN** over position/size (ε = tolerance) so repeats with small drift form one cluster. Varying text in the top/bottom band is clustered by slot (page numbers, running titles).
3. **Feature vector (20 features)**: page coverage, repeated, position consistency, header/footer band, area share, transparency, rotation, Artifact/Watermark tag, OCG watermark layer, identical stream hash, text pattern (URL, e-mail, @handle, phone, keyword), colour-saturation contrast with the body, font differing from body fonts, draw order (first/last), membership in the body clip, per-page variability, stamp annotation, page number, large opaque area, soft mask.
4. **Probabilistic model**: logistic score P = σ(b + Σ wᵢ·fᵢ) with log-likelihood-ratio (naive-Bayes-style) weights. The contributions wᵢ·fᵢ are the “reasons” shown.
5. **Multi-criteria decision**: TOPSIS over 6 criteria (repetition, location, content pattern, style anomaly, distinctness, body safety) with weights from an **AHP** pairwise-comparison matrix (principal eigenvector, consistency ratio < 0.1).
6. **Confidence and three bands**: confidence = 0.75·P + 0.25·TOPSIS, with a safety veto for varying content, content inside the body clip or large opaque areas. ≥ 0.70 auto-remove, ≥ 0.45 ask, otherwise keep.
7. **Removal-strategy search**: per candidate the strategies (drop block, strip painting operators, empty the XObject, remove annotation, core stream search, core detectors at three opacity thresholds) are tried by **beam search** and scored by J = evidence removed − 10·body damage − cost. Any state with damage is rolled back.
8. **Passes and verification**: after each pass the output is re-analyzed; leftovers are retried with untried strategies. Finally: page count, re-reading the file, multiset comparison of body text and body blocks, and in the app a pixel comparison outside the removed regions."""),
    ("files", "باز کردن و ذخیره فایل‌ها", "Opening and saving files",
     """- برنامه با «چارچوب دسترسی به فضای ذخیره‌سازی» اندروید (SAF) کار می‌کند و به هیچ مجوز دسترسی به حافظه نیاز ندارد. فایل انتخاب‌شده در حافظه موقت برنامه کپی می‌شود؛ **فایل اصلی هرگز تغییر نمی‌کند**.
- **PDF فعلی**: یک بار انتخاب کنید؛ ورودی پیش‌فرض همه ابزارها می‌شود. هر ابزار می‌تواند فایل جداگانه خودش را هم داشته باشد.
- خروجی هر اجرا ابتدا در پوشه موقت ساخته می‌شود. در کارت نتیجه: **ذخیره** (انتخاب محل و نام با پنجره سیستم)، **اشتراک‌گذاری** (ارسال به برنامه دیگر)، **استفاده به‌عنوان PDF فعلی**.
- گزارش متنی هر اجرا را با «کپی»، «اشتراک‌گذاری» یا «ذخیره گزارش» نگه دارید؛ «نمایش کامل خروجی» نمای تمام‌صفحه با شکستن خط و تغییر اندازه قلم دارد.
- فایل‌های موقت پس از ۲۴ ساعت خودکار پاک می‌شوند؛ خروجی‌های مهم را ذخیره کنید.""",
     """- The app uses Android's Storage Access Framework and needs no storage permission. Picked files are copied into the app's cache; **the original is never modified**.
- **Current PDF**: pick once and it becomes the default input of every tool; each tool can still use its own file.
- Every output is first created in the cache. On the result card: **Save** (choose place and name), **Share**, **Use as current PDF**.
- Keep the text report with Copy, Share or Save report; “View full output” opens a full-screen view with wrapping and font size.
- Cached files are deleted after 24 hours — save what you need."""),
    ("pages", "شماره صفحه و محدوده صفحات", "Page numbers and ranges",
     """- شماره صفحات از **۱** شروع می‌شود.
- اکثر ابزارهای تشخیص سه گزینه دارند: «شماره صفحه» (یک صفحه، پیش‌فرض ۱)، «محدوده صفحات» و «همه صفحات». محدوده یا همه صفحات بر شماره صفحه مقدم‌اند؛ محدوده و همه صفحات با هم مجاز نیستند.
- قالب محدوده: عدد یا بازه با خط تیره، جداشده با ویرگول: `1,3,5-8` یعنی ۱، ۳، ۵، ۶، ۷، ۸.
- شماره‌های عملگرها (در ابزارهای جراحی) از **۰** شروع می‌شوند، نه از ۱.""",
     """- Page numbers start at **1**.
- Most diagnostic tools have Page (one page, default 1), Page range and All pages. Range / All pages override Page; Range and All pages cannot be combined.
- Range format: numbers or dash ranges separated by commas: `1,3,5-8` = 1, 3, 5, 6, 7, 8.
- Operator indices (surgical tools) start at **0**."""),
    ("password", "فایل‌های رمزدار", "Password-protected files",
     """- اگر PDF گذرواژه باز کردن دارد، آن را در بخش «گزینه‌ها» در فیلد **گذرواژه سند** هر ابزار وارد کنید (معادل `--password`).
- برای ادغام، همان گذرواژه برای همه فایل‌ها استفاده می‌شود.
- برای ساختن نسخه بدون رمز: «پاک‌سازی» با «حذف رمزگذاری و محدودیت‌ها» + گذرواژه.
- فایل‌هایی که فقط «محدودیت» (گذرواژه مالک) دارند معمولاً بدون گذرواژه باز می‌شوند.
- گذرواژه در گزارش‌ها و خروجی Markdown همیشه با •••• پوشانده می‌شود و ذخیره نمی‌شود.""",
     """- If a PDF has an open password, enter it in **Document password** under Options of any tool (`--password`).
- Merge uses the same password for all inputs.
- To create an unencrypted copy: Sanitize with “Remove encryption / permission restrictions” + the password.
- Files with only an owner password (restrictions) usually open without a password.
- Passwords are always masked as •••• in logs and Markdown exports and are never stored."""),
    ("wm-workflow", "سناریو: حذف واترمارک (تحلیل ← حذف ← بررسی)", "Workflow: removing a watermark (analyze → remove → verify)",
     """1. **تحلیل**: «تحلیل ساختار» را روی صفحه‌ای که واترمارک دارد اجرا کنید. به بخش سرنخ‌های واترمارک (Possible watermarks detected) نگاه کنید. «فهرست حاشیه‌نویسی‌ها» و «فهرست تصاویر» هم کمک می‌کنند.
2. **پیش‌نمایش**: «حذف واترمارک» را با **پیش‌نمایش** روشن اجرا کنید. هر خط `[preview]` یک مورد پیدا شده است، با نوع (مثلاً `[text watermark]` = متنی) و شماره عملگرها.
3. **حذف**: پیش‌نمایش را خاموش کنید. اگر موارد اشتباهی پیدا شده بود، فقط کلیدهای نوع درست را روشن کنید یا «آستانه شفافیت» را کم کنید. برای کل سند «همه صفحات» را روشن کنید. اجرا کنید.
4. **بررسی**: «استفاده به‌عنوان PDF فعلی» را بزنید و دوباره «تحلیل ساختار» یا پیش‌نمایش حذف واترمارک را اجرا کنید — باید «(واترمارکی شناسایی نشد)» ببینید. فایل را با یک نمایشگر PDF هم باز کنید.
5. اگر هنوز چیزی مانده، با «نمای هگز»/«فهرست عملگرها» آن را پیدا کنید و از **جستجو در جریان محتوا** یا **حذف منابع تصویری** استفاده کنید.""",
     """1. **Analyze**: run Analyze structure on a watermarked page and look at the “Possible watermarks detected” hints. List annotations and List images help too.
2. **Preview**: run Remove watermark with **Dry run** on. Each `[preview]` line is a finding, with its type (e.g. `[text watermark]`) and operator indices.
3. **Remove**: turn Dry run off. If something wrong was found, enable only the right type switches or lower the opacity threshold. Turn on All pages for the whole document. Run.
4. **Verify**: tap “Use as current PDF” and run Analyze or a dry run again — you should see “no watermarks detected”. Also open the file in a PDF viewer.
5. If something remains, locate it with Hex view / List operators and use **Content-stream search** or **image resource index** removal."""),
    ("wm-types", "انواع هشت‌گانه واترمارک", "The eight watermark types",
     """- **۱. حاشیه‌نویسی** (`--annot`): واترمارک به‌صورت حاشیه‌نویسی Watermark/Stamp/مهر روی صفحه. با «حذف حاشیه‌نویسی» در اکثر نمایشگرها جابه‌جاشدنی است.
- **۲. متنی** (`--text`): متن مورب یا کم‌رنگ مثل «CONFIDENTIAL» که داخل محتوای صفحه رسم شده؛ یا متن نامرئی (Tr 7).
- **۳. منحنی** (`--curve`): نقش تزئینی/گیوشه از منحنی‌های بزیه.
- **۴. مسیر** (`--path`): مستطیل یا شکل کم‌رنگ (نوار، کادر رنگی نیمه‌شفاف).
- **۵. رد** (`--trace`): لایه‌های بسیار کم‌رنگ (شفافیت زیر ۰٫۳) بدون شکل قابل‌رؤیت.
- **۶. فرم** (`--form`): فیلد فرم با نام واترمارکی که متن واترمارک را نشان می‌دهد.
- **۷. تصویری** (`--image`): لوگو یا مهر تصویری نیمه‌شفاف (دارای SMask/ImageMask).
- **۸. الگو** (`--pattern`): واترمارک ساخته‌شده با Form XObject — مثلاً واترمارک‌هایی که Acrobat یا چاپگرهای مجازی اضافه می‌کنند.

همچنین هر محتوایی که با برچسب استاندارد `/Artifact <</Subtype /Watermark>>` علامت خورده باشد، هنگام اجرای هر آشکارساز محتوایی حذف می‌شود.""",
     """- **1. Annotation** (`--annot`): a Watermark/Stamp/seal annotation on the page.
- **2. Text** (`--text`): diagonal or faint text like “CONFIDENTIAL” drawn in the page content, or invisible text (Tr 7).
- **3. Curve** (`--curve`): decorative guilloche-like Bézier patterns.
- **4. Path** (`--path`): faint rectangles or shapes (bands, translucent boxes).
- **5. Trace** (`--trace`): very faint layers (opacity below 0.3) with nothing visible.
- **6. Form** (`--form`): a form field with a watermark-like name showing the watermark text.
- **7. Image** (`--image`): a semi-transparent logo or seal image (SMask/ImageMask).
- **8. Pattern** (`--pattern`): a watermark made with a Form XObject — e.g. those added by Acrobat or virtual printers.

Content tagged with the standard `/Artifact <</Subtype /Watermark>>` marker is removed whenever a content detector runs."""),
    ("wm-tuning", "آستانه شفافیت، کلیدواژه‌ها و پیش‌نمایش", "Opacity threshold, keywords and dry run",
     """- **آستانه شفافیت** (پیش‌فرض ۰٫۸): فقط لایه‌هایی که از این عدد شفاف‌ترند «کم‌رنگ» حساب می‌شوند. اگر محتوای عادی (مثلاً یک تصویر نیمه‌شفاف مفید) هم حذف شد، آن را کم کنید (۰٫۵ یا ۰٫۳). اگر واترمارک کم‌رنگی پیدا نشد، تا ۰٫۹–۱٫۰ زیاد کنید.
- **کلیدواژه‌ها**: برای حاشیه‌نویسی‌ها و فرم‌ها مهم‌اند (نه برای متن داخل محتوا). مثال: `CONFIDENTIAL`، `DRAFT`، «محرمانه»، «پیش‌نویس». مقایسه به حروف بزرگ/کوچک حساس نیست.
- **پیش‌نمایش (dry-run)**: هیچ فایلی نمی‌سازد؛ گزارش را با `[preview]` نشان می‌دهد. بی‌خطرترین راه برای آزمودن تنظیمات.
- **محدودیت**: آشکارسازهای محتوایی فقط بلوک‌های q…Q با حداکثر ۲۰۰ عملگر را بررسی می‌کنند (تا کل صفحه به اشتباه واترمارک تشخیص داده نشود). واترمارکی که داخل یک بلوک بزرگ‌تر کشیده شده باشد را با «جستجو در جریان محتوا» حذف کنید.""",
     """- **Opacity threshold** (default 0.8): only layers more transparent than this count as faint. Lower it (0.5 or 0.3) if useful content got removed; raise it to 0.9–1.0 if a faint watermark is missed.
- **Keywords** matter for annotations and form fields (not for text inside the content stream). Comparison is case-insensitive.
- **Dry run** writes no file and tags findings with `[preview]` — the safe way to try settings.
- **Limit**: content detectors only judge q…Q blocks of at most 200 operators (so a whole page is never mistaken for a watermark). Remove a watermark drawn inside a bigger block with Content-stream search."""),
    ("stream-search", "جستجو در جریان محتوا (stream-search)", "Content-stream search",
     """وقتی آشکارسازها چیزی پیدا نمی‌کنند، می‌توانید دقیقاً بگویید چه چیزی حذف شود. بلوکی که الگو را در بر دارد (q…Q، یا اگر نبود BT…ET) کامل حذف می‌شود.

قالب‌ها (چند الگو را با `|` جدا کنید):
- **بایت هگز**: `226409A018411C5F` — بایت‌های رشته متنی که در Tj/TJ آمده. در «نمای هگز» یا «فهرست عملگرها» رشته را پیدا کنید و بایت‌هایش را بنویسید (طول زوج، بدون فاصله).
- **لیترال 0x**: `0x40BAFAD0A1C8BABDB2CA` — همان، با پیشوند.
- **الگوی عملگر**: `/Image5 Do` (فراخوانی یک منبع خاص) یا `/KSPX* Do` (هر منبعی که نامش با KSPX شروع شود). `*` = هر چند نویسه، `?` = یک نویسه.
- اگر الگو هگز معتبر نباشد، همان متن به‌صورت بایت‌های ASCII جستجو می‌شود (مثلاً `DRAFT`).

با کلید **جستجو در جریان‌های منابع XObject** درون فرم‌ها هم جستجو می‌شود و فراخوانی Do آن فرم حذف می‌شود.

> در صفحه «فرمان خام» مقدار را با `=` بچسبانید: `--stream-search=/Im* Do` یا داخل گیومه.""",
     """When detectors find nothing you can say exactly what to remove. The block containing the match (q…Q, otherwise BT…ET) is deleted.

Forms (separate several with `|`):
- **Hex bytes**: `226409A018411C5F` — bytes of a Tj/TJ string (even length, no spaces). Find them with Hex view or List operators.
- **0x literal**: `0x40BAFAD0A1C8BABDB2CA`.
- **Operator pattern**: `/Image5 Do` or `/KSPX* Do`; `*` = any run, `?` = one character.
- Text that is not valid hex is searched as plain ASCII bytes (e.g. `DRAFT`).

With **Also search XObject resource streams**, form contents are searched too and the form's Do call is removed."""),
    ("res-index", "حذف منابع تصویری با شماره (res-del / res-skip)", "Deleting image resources by index (res-del / res-skip)",
     """تصاویر صفحه به ترتیب شماره شیء مرتب می‌شوند (تصویری که آخر به PDF اضافه شده، آخر است — واترمارک‌ها معمولاً همین‌اند).

- `1` اولین تصویر، `2,4` دومی و چهارمی، `1-3` سه تای اول.
- `-1` آخرین تصویر، `-2` یکی مانده به آخر، `-1-3` سه تای آخر.
- **حذف منابع تصویری** (`--res-del`) این‌ها را حذف می‌کند؛ **نگه‌داشتن** (`--res-skip`) استثناها را تعیین می‌کند.
- فقط «نگه‌داشتن» پر شود: همه تصاویر جز آن‌ها حذف می‌شوند. مثال: `-1` = همه جز آخری.
- هم منبع و هم فراخوانی Do حذف می‌شود. برای دیدن ترتیب، «فهرست تصاویر» را اجرا کنید.

> مقدار با خط تیره شروع می‌شود؛ در فرم‌ها مشکلی نیست، ولی در «فرمان خام» بنویسید `--res-del=-1-3`.""",
     """Page images are ordered by object number (the image added last is last — often the watermark).
- `1` first image, `2,4` second and fourth, `1-3` first three.
- `-1` last image, `-2` second to last, `-1-3` last three.
- **Delete image resources** (`--res-del`) removes these; **Keep** (`--res-skip`) sets exceptions.
- Only Keep filled: every image except those is removed, e.g. `-1` keeps only the last.
- Both the resource and its Do call are removed. Run List images to see the order.

> Values start with a dash: fine in forms, but on the raw command screen write `--res-del=-1-3`."""),
    ("surgical", "ابزارهای جراحی برای کاربران پیشرفته", "Surgical tools for advanced users",
     """ابزارهای «استخراج/درون‌ریزی جریان محتوا»، «فهرست/حذف/اصلاح/درج عملگر»، «جایگزینی»، «حذف منبع»، «تغییر کلید شیء» مستقیماً ساختار PDF را تغییر می‌دهند.

> هشدار: این ابزارها هیچ اعتبارسنجی انجام نمی‌دهند. یک اشتباه (مثلاً حذف BT بدون ET) می‌تواند صفحه را خالی یا خراب کند. فایل اصلی همیشه سالم می‌ماند، ولی خروجی را حتماً با یک نمایشگر بررسی کنید.

روش کار پیشنهادی:
1. «فهرست عملگرها» (با «آمار» یا «فیلتر دسته» برای پیدا کردن سریع) ← شماره عملگر.
2. «اصلاح عملگر» با «تأیید نام عملگر» برای اطمینان.
3. «استفاده به‌عنوان PDF فعلی» و تکرار برای تغییر بعدی (شماره‌ها پس از درج/حذف جابه‌جا می‌شوند!).""",
     """Extract/Import content stream, List/Delete/Patch/Insert operator, Replace, Delete resource and Set object key edit the PDF structure directly.

> Warning: no validation is done. One mistake (e.g. deleting BT without ET) can blank or break a page. The original stays safe, but check the output in a viewer.

Suggested workflow:
1. List operators (Stats or Category filter to find things fast) → index.
2. Patch operator with the Verify operator name check.
3. Use as current PDF and repeat (indices shift after inserting/deleting!)."""),
    ("tools", "مرجع کامل دستورها و گزینه‌ها", "Command and option reference", "{TOOLS}", "{TOOLS}"),
    ("raw", "فرمان خام", "Raw command",
     """صفحه «فرمان خام» (آیکون آچار) هر دستوری را دقیقاً مثل ترمینال اجرا می‌کند؛ برای کسانی که pdf-knife دسکتاپ را می‌شناسند یا دستور را از جایی کپی کرده‌اند.

- آرگومان‌ها را بعد از `pdf-knife` بنویسید، مثل `analyze FILE --all-pages`.
- **درج فایل ورودی**: فایلی را انتخاب کنید تا مسیرش در دستور قرار گیرد. **درج مسیر خروجی**: یک نام بدهید تا مسیر قابل‌نوشتن ساخته شود. دکمه نام «PDF فعلی» هم مسیر آن را درج می‌کند.
- فاصله آرگومان‌ها را جدا می‌کند؛ برای مقدار دارای فاصله از `"…"` یا `'…'` استفاده کنید؛ `\\` نویسه بعد را escape می‌کند.
- مقدارهایی که با `-` شروع می‌شوند را با `=` بچسبانید: `--res-del=-1`.
- فایل‌هایی که دستورها در پوشه خروجی می‌سازند زیر «فایل‌های ساخته‌شده» با دکمه‌های ذخیره/اشتراک/درج/حذف فهرست می‌شوند.
- `--help` و `--version` هم دکمه میان‌بر دارند.""",
     """The Raw command screen (wrench icon) runs any command exactly like a terminal.
- Type the arguments after `pdf-knife`, e.g. `analyze FILE --all-pages`.
- **Insert input file** puts a picked file's path in; **Insert output path** creates a writable path from a name; the current-PDF button inserts its path.
- Spaces separate arguments; use `"…"` or `'…'` for values with spaces; `\\` escapes.
- Attach values starting with `-` using `=`: `--res-del=-1`.
- Files written to the output folder are listed under “Files written by commands” with Save/Share/Insert/Remove.
- `--help` and `--version` have shortcut buttons."""),
    ("logs", "گزارش‌ها (لاگ‌ها)", "Logs",
     """هر اجرای هر ابزار (موفق یا ناموفق) به‌طور دائمی ثبت می‌شود: زمان، ابزار، خط فرمان کامل (گذرواژه پوشیده)، فایل‌های ورودی/خروجی و اندازه‌شان، مدت، کد خروج، کل خروجی متنی، خطا/ردپای پشته، نسخه برنامه و هسته، مدل دستگاه و نسخه اندروید.

- **سطح‌ها**: DEBUG (رویدادهای جزئی، فقط در حالت گزارش مفصل)، INFO (اجرای موفق، ذخیره فایل)، WARN (اجرای موفق با هشدار، مثلاً فایل خروجی ساخته نشد)، ERROR (اجرای ناموفق، panic هسته، کرش برنامه).
- **کد خروج**: ۰ = موفق؛ ۱ = خطای دستور (پیام `Error:`)؛ ۱۰۱ = panic در هسته Rust (گرفته می‌شود، برنامه کرش نمی‌کند)؛ منفی = خطای پل JNI.
- **صفحه گزارش‌ها** (از منوی صفحه اصلی): فیلتر سطح، ابزار، موفق/ناموفق و تاریخ؛ جستجو در همه متن‌ها؛ لمس هر مورد = جزئیات.
- **خروجی Markdown**: یک مورد (از صفحه جزئیات) یا مجموعه فیلترشده/همه (منوی صفحه گزارش‌ها) را به فایل `.md` **ذخیره** یا **اشتراک‌گذاری** کنید — با جدول مشخصات، بلوک کد برای فرمان و خروجی. برای گزارش اشکال عالی است.
- **حذف**: هر مورد را جدا یا همه را با «پاک کردن همه» حذف کنید.
- **نگهداری**: در «تنظیمات» مدت نگهداری (۷/۳۰/۹۰/۳۶۵ روز یا همیشه) را انتخاب کنید؛ حداکثر ۲۰۰۰ مورد نگه داشته می‌شود.
- **گزارش مفصل (verbose)**: رویدادهای DEBUG ثبت می‌شوند، خروجی بیشتری نگه داشته می‌شود و در صورت panic هسته، backtrace بومی هم ثبت می‌شود.""",
     """Every run of every tool (successful or not) is stored permanently: time, tool, full command line (password masked), input/output files with sizes, duration, exit code, full text output, error/stack trace, app and core versions, device and Android version.
- **Levels**: DEBUG (detail events, only with verbose logging), INFO (successful run, file saved), WARN (successful run with a warning, e.g. no output file), ERROR (failed run, core panic, app crash).
- **Exit codes**: 0 = success; 1 = command error (`Error:` message); 101 = panic in the Rust core (caught, the app does not crash); negative = JNI bridge error.
- **Logs screen** (home menu): filter by level, tool, success/failure and date; full-text search; tap an entry for details.
- **Markdown export**: one entry (details screen) or the filtered set / everything (Logs menu) as a `.md` file to **Save** or **Share**, with metadata tables and code blocks — ideal for bug reports.
- **Delete** single entries or Clear all.
- **Retention**: choose 7/30/90/365 days or forever in Settings; at most 2000 entries are kept.
- **Verbose logging** records DEBUG events, keeps more output and captures a native backtrace on core panics."""),
    ("settings", "تنظیمات", "Settings",
     """- **زبان**: پیش‌فرض سیستم، فارسی یا English. (در اندروید ۱۳ به بالا از تنظیمات سیستم «زبان برنامه» هم قابل تغییر است.)
- **گزارش مفصل**: توضیح در بخش «گزارش‌ها».
- **مدت نگهداری گزارش‌ها**.""",
     """- **Language**: system default, Persian or English (on Android 13+ also via the system “App language” setting).
- **Verbose logging**: see Logs.
- **Log retention**."""),
    ("faq", "پرسش‌های متداول و رفع اشکال", "FAQ and troubleshooting",
     """**اجرا موفق بود ولی فایلی برای ذخیره نیست.** — در «پیش‌نمایش» یا «فقط پیش‌نمایش عنوان‌ها» فایلی ساخته نمی‌شود. «جایگزینی» اگر چیزی پیدا نکند فایل نمی‌سازد. گزارش را بخوانید.

**«صفحهٔ N خارج از بازه است»** — شماره صفحه بزرگ‌تر از تعداد صفحات است.

**«گزینه‌های --all-pages و --pages را نمی‌توان به طور همزمان استفاده کرد»** — «محدوده صفحات» و «همه صفحات» را با هم پر نکنید.

**خطای گذرواژه / «decryption»** (پیام کتابخانهٔ PDF، انگلیسی) — گذرواژه را در «گذرواژه سند» وارد کنید.

**واترمارک حذف نشد.** — مسیر «تحلیل ← پیش‌نمایش» را بروید؛ «همه صفحات» را فراموش نکنید (پیش‌فرض فقط صفحه ۱)؛ آستانه شفافیت را تا ۱٫۰ بالا ببرید؛ از جستجو در جریان محتوا یا حذف منابع تصویری استفاده کنید. بعضی واترمارک‌ها جزئی از تصویر اسکن‌شده‌اند و با این ابزار قابل حذف نیستند.

**محتوای عادی هم حذف شد.** — فقط کلیدهای نوع لازم را روشن کنید و آستانه را پایین بیاورید (مثلاً ۰٫۵).

**«هیچ سرفصل قابل‌استفاده‌ای تشخیص داده نشد»** در ساخت نشانک — «حداقل اندازه قلم عنوان» را کم کنید یا «بازگشت به یک نشانک برای هر صفحه» را روشن کنید.

**«سند از قبل دارای یک فهرست نشانک‌ها است»** — سند از قبل فهرست دارد؛ «بازنویسی اجباری» را روشن کنید.

**کد خروج ۱۰۱ (panic)** — هسته روی این فایل به خطای داخلی خورد؛ برنامه سالم می‌ماند. «گزارش مفصل» را روشن کنید، دوباره اجرا کنید و گزارش Markdown را برای توسعه‌دهنده بفرستید.

**گزارش‌ها** از نسخه 0.3.2 به فارسی‌اند (0.3.1 انگلیسی، قبل از آن چینی)؛ اگر زبان برنامه را English بگذارید، هسته هم انگلیسی گزارش می‌دهد. متن فارسی PDF به ترتیب درست (راست‌به‌چپ) نمایش داده می‌شود؛ نویسه‌هایی که فونت برایشان نگاشت یونیکد ندارد به‌صورت � و با شمارش «[نگاشت‌نشده: N …]» گزارش می‌شوند (برای بازیابی متن آن‌ها OCR لازم است).""",
     """**The run succeeded but there is no file to save.** — Dry run / Preview headings write nothing; Replace writes nothing when there is no match. Read the report.

**“page N is out of range”** — page number beyond the page count.

**“--all-pages and --pages cannot be used together”** — don't fill Page range and All pages together.

**Password / decryption error** — enter it in Document password.

**The watermark was not removed.** — follow analyze → dry run; remember All pages (default is page 1 only); raise the opacity threshold up to 1.0; use content-stream search or image index removal. Watermarks baked into scanned images cannot be removed by this tool.

**Normal content was removed.** — enable only the needed type switches and lower the threshold (e.g. 0.5).

**“no usable headings detected”** in Auto outline — lower the minimum heading font size or enable fallback to pages.

**“the document already has an outline”** — the document already has an outline; enable Force.

**Exit code 101 (panic)** — the core hit an internal error on this file; the app keeps working. Enable verbose logging, run again and send the Markdown log export.

**Reports** follow the app language since 0.3.2: Persian by default, English when the app language is English (0.3.1: English; before: Chinese). Persian/Arabic PDF text is shown in logical (right-to-left) order; glyphs the font gives no Unicode mapping for are shown as � and counted as “[unmapped: N …]” (OCR is needed to recover them)."""),
    ("license", "درباره و مجوز", "About and license",
     """- نسخه اصلی: pdf-knife اثر **molin** — https://github.com/zeromoul/pdf-knife — مجوز MIT.
- نسخه اندروید: Ahuracode — https://github.com/Ahuracode/pdf-knife-android — مجوز MIT.
- چهار اصلاح کوچک در هسته (اعداد صحیح، جریان‌های فشرده‌نشده، ترتیب پاک‌سازی، طول جریان) در AUDIT.md و core/UPSTREAM.md مستند شده‌اند.""",
     """- Original: pdf-knife by **molin** — https://github.com/zeromoul/pdf-knife — MIT.
- Android port: Ahuracode — https://github.com/Ahuracode/pdf-knife-android — MIT.
- Four small core fixes (integer operands, uncompressed streams, sanitize order, stream length) are documented in AUDIT.md and core/UPSTREAM.md."""),
]
