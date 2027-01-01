# -*- coding: utf-8 -*-
"""
Single source of truth for the PDF Knife Android UI.

Every subcommand and every argument of the original pdf-knife CLI
(core/src/cli.rs, copied from zeromoul/pdf-knife src/main.rs) is described here.
`python3 spec/generate.py` turns this into:
  * spec/tools.json                       (read by the Rust coverage test)
  * app/src/main/java/.../ToolSpecs.kt     (form definitions)
  * app/src/main/res/values*/tool_strings.xml (English + Persian labels)
  * FEATURES.md                            (CLI option -> Android control checklist)

Argument kinds (how they are rendered and turned into argv):
  in_file      file picker (SAF), copied to cache          positional -> path | flag -> --flag=path
  in_files     multi-file picker with reorder (merge)      positional paths
  out_file     required output: file-name field; written to cache, then "Save" (SAF CreateDocument)
  out_file_opt optional output: switch + file-name field
  int / float  number field                                --flag=value   (blank -> omitted -> CLI default)
  text         text field (optional `choices` = suggestions dropdown)
  switch       on/off switch                               --flag
  list         repeatable values, one row per value        --flag=v1 --flag=v2 ... (clap Append)
  fixed        exactly N numbers in one row                --flag a b [c d]
"""

GROUPS = [
    ("smart", "Smart one-click", "پردازش هوشمند یک‌کلیکی",
     ["auto-clean", "remove-watermark", "sanitize", "analyze"]),
    ("diag", "Diagnostics", "ابزارهای تشخیص و تحلیل",
     ["list-res", "list-images", "list-annots", "font-info", "doc-info", "outline", "obj",
      "hex-view", "text-info", "inspect", "page-info"]),
    ("surgical", "Surgical tools", "ابزارهای جراحی دقیق",
     ["extract", "import", "list-ops", "delete-ops", "replace", "patch-op", "insert-op",
      "del-res", "extract-image", "set-obj"]),
    ("organize", "Document organization", "سازمان‌دهی سند",
     ["merge", "page-op", "page-info", "auto-outline"]),
]


def A(id, kind, en, fa, **kw):
    d = dict(id=id, kind=kind, en=en, fa=fa)
    d.update(kw)
    if not d.get("positional") and "flag" not in d:
        d["flag"] = "--" + id.replace("_", "-")
    return d


# common building blocks -----------------------------------------------------
def IN(id="input", positional=True, **kw):
    return A(id, "in_file", "Input PDF", "PDF ورودی", positional=positional, required=True,
             mime="application/pdf", **kw)


def OUT(id="output", positional=True, ext="pdf", default="output.pdf", en="Output PDF file name",
        fa="نام فایل PDF خروجی", **kw):
    return A(id, "out_file", en, fa, positional=positional, required=True, ext=ext,
             default=default, **kw)


def PAGE(default=1):
    return A("page", "int", "Page number (from 1)", "شماره صفحه (از ۱)", default=str(default),
             short="-p", help_en="Default: 1", help_fa="پیش‌فرض: ۱")


PAGES = lambda: A("pages", "text", "Page range, e.g. 1,3,5-8", "محدوده صفحات، مثل 1,3,5-8",
                  help_en="Overrides Page; not together with All pages",
                  help_fa="به‌جای «شماره صفحه»؛ همراه با «همه صفحات» نه")
ALL = lambda: A("all_pages", "switch", "All pages", "همه صفحات")

TOOLS = []


def T(cmd, en, fa, den, dfa, args):
    TOOLS.append(dict(cmd=cmd, en=en, fa=fa, den=den, dfa=dfa, args=args))


# ---------------------------------------------------------------- smart ------
T("auto-clean", "Smart Auto Remove", "حذف خودکار هوشمند",
  "Analyze every page, find repeated headers/footers/logos/brand bars and watermarks with a scoring engine "
  "(clustering + probabilistic model + AHP-TOPSIS) and remove the selected ones in verified passes.",
  "تحلیل همه صفحات، یافتن سرصفحه/پاصفحه/لوگو/نوار برند تکراری و واترمارک‌ها با موتور امتیازدهی "
  "(خوشه‌بندی + مدل احتمالاتی + AHP-TOPSIS) و حذف موارد انتخاب‌شده در چند دور با راستی‌آزمایی.",
  [IN(),
   A("output", "out_file_opt", "Output PDF", "PDF خروجی", flag="--output", short="-o", ext="pdf", default="auto-clean.pdf"),
   A("dry_run", "switch", "Dry run (only list candidates)", "پیش‌نمایش (فقط فهرست موارد)"),
   A("threshold", "float", "Repeat threshold (share of pages, 0–1)", "آستانه تکرار (سهم صفحات، ۰ تا ۱)", default="0.6",
     help_en="Default 0.6 (and at least 2 pages)", help_fa="پیش‌فرض ۰٫۶ (و حداقل ۲ صفحه)"),
   A("band", "float", "Header/footer band (share of page height)", "نوار سرصفحه/پاصفحه (سهم ارتفاع صفحه)", default="0.12",
     help_en="Default 0.12 = top and bottom 12%", help_fa="پیش‌فرض ۰٫۱۲ = ۱۲٪ بالا و پایین"),
   A("tolerance", "float", "Position tolerance (pt)", "تلرانس موقعیت (پوینت)", default="12"),
   A("max_passes", "int", "Maximum passes", "حداکثر تعداد دور", default="5"),
   A("beam_width", "int", "Beam width", "پهنای پرتو جستجو", default="3"),
   A("include_page_numbers", "switch", "Also remove page numbers", "حذف شماره صفحه‌ها هم"),
   A("select", "text", "Candidates to remove", "مواردی که حذف شوند",
     help_en="IDs like C01,C03 · recommended (default) · all", help_fa="شناسه‌ها مثل C01,C03 · recommended (پیش‌فرض) · all"),
   A("exclude", "text", "Candidates never to remove", "مواردی که هرگز حذف نشوند", help_en="e.g. C02", help_fa="مثلاً C02"),
   A("keyword", "list", "Brand / watermark keywords", "کلیدواژه‌های برند/واترمارک"),
   A("auto_threshold", "float", "Auto-remove confidence", "اطمینان لازم برای حذف خودکار", default="0.7"),
   A("ask_threshold", "float", "“Ask” confidence", "اطمینان لازم برای «پرسیدن»", default="0.45"),
   A("report", "out_file_opt", "Markdown report", "گزارش Markdown", flag="--report", ext="md", default="auto-clean-report.md"),
   A("json", "out_file_opt", "JSON report", "گزارش JSON", flag="--json", ext="json", default="auto-clean.json"),
   ])

T("remove-watermark", "Remove watermark", "حذف واترمارک",
  "Detect and remove 8 kinds of watermarks (annotation, text, curve, path, trace, form, image, pattern). "
  "With no type switch on, all eight are detected.",
  "تشخیص و حذف ۸ نوع واترمارک (حاشیه‌نویسی، متن، منحنی، مسیر، رد، فرم، تصویر، الگو). "
  "اگر هیچ نوعی انتخاب نشود، هر هشت نوع بررسی می‌شوند.",
  [IN(positional=False, flag="--input", short="-i"),
   OUT(positional=False, flag="--output", short="-o", default="clean.pdf"),
   PAGE(), PAGES(), ALL(),
   A("annot", "switch", "Annotation watermarks (Watermark/Stamp/FreeText)", "واترمارک حاشیه‌نویسی (Watermark/Stamp/FreeText)"),
   A("text", "switch", "Text watermarks (transparent / Tr 7 text in BT…ET)", "واترمارک متنی (متن شفاف/نامرئی در BT…ET)"),
   A("curve", "switch", "Curve watermarks (Bézier c/v/y patterns)", "واترمارک منحنی (الگوهای بزیه c/v/y)"),
   A("path", "switch", "Path watermarks (low-opacity re/m/l fills)", "واترمارک مسیر (پرشدگی کم‌رنگ re/m/l)"),
   A("trace", "switch", "Trace watermarks (very-low-opacity ExtGState layers)", "واترمارک رد (لایه‌های ExtGState بسیار کم‌رنگ)"),
   A("form", "switch", "Form watermarks (AcroForm widgets with keyword names)", "واترمارک فرم (فیلدهای AcroForm با نام کلیدواژه)"),
   A("image", "switch", "Image watermarks (images with SMask or keyword names)", "واترمارک تصویری (تصاویر دارای SMask یا نام کلیدواژه)"),
   A("pattern", "switch", "Pattern watermarks (Form XObjects with watermark traits)", "واترمارک الگو (Form XObject با ویژگی واترمارک)"),
   A("opacity_threshold", "float", "Opacity threshold (0.0–1.0)", "آستانه شفافیت (۰ تا ۱)", default="0.8",
     help_en="Layers below this opacity count as watermark. Default 0.8; lower = more conservative",
     help_fa="لایه‌های کم‌رنگ‌تر از این مقدار واترمارک حساب می‌شوند. پیش‌فرض ۰٫۸؛ کمتر = محتاط‌تر"),
   A("keyword", "list", "Watermark keywords", "کلیدواژه‌های واترمارک",
     help_en="One per row. Empty = built-in list (watermark, draft, confidential, واترمارک and Chinese equivalents …)",
     help_fa="هر ردیف یکی. خالی = فهرست داخلی (watermark، draft، confidential، …)"),
   A("dry_run", "switch", "Dry run (only report, don't write)", "پیش‌نمایش (فقط گزارش، بدون نوشتن فایل)"),
   A("stream_search", "text", "Content-stream search patterns (| separated)", "الگوهای جستجو در جریان محتوا (با | جدا کنید)",
     help_en="Hex bytes \"226409A0\", 0x-literal \"0x40BA…\" or operator pattern \"/Image5 Do\", \"/KSPX* Do\" (* ? wildcards)",
     help_fa="بایت هگز «226409A0»، لیترال 0x یا الگوی عملگر «/Image5 Do»، «/KSPX* Do» (با * و ?)"),
   A("search_resource_streams", "switch", "Also search XObject resource streams", "جستجو در جریان‌های منابع XObject هم"),
   A("res_del", "text", "Delete image resources by index", "حذف منابع تصویری بر اساس شماره",
     help_en="\"1,3-4\" = 1st,3rd,4th; \"-1-3\" = last three; \"-1\" = last one",
     help_fa="«1,3-4» = اول، سوم، چهارم؛ «-1-3» = سه تای آخر؛ «-1» = آخری"),
   A("res_skip", "text", "Keep (skip) image resources by index", "نگه‌داشتن منابع تصویری بر اساس شماره",
     help_en="Same format as above, e.g. \"-1\" keeps the last one",
     help_fa="همان قالب بالا؛ مثلاً «-1» آخری را نگه می‌دارد"),
   ])

T("sanitize", "Sanitize", "پاک‌سازی و ایمن‌سازی",
  "Remove permissions, flatten/remove forms, actions, signatures, annotations, metadata. With no switch on, everything runs.",
  "حذف محدودیت‌ها، صاف‌کردن/حذف فرم‌ها، اکشن‌ها، امضاها، حاشیه‌نویسی‌ها و فراداده. اگر هیچ گزینه‌ای انتخاب نشود، همه اجرا می‌شوند.",
  [IN(positional=False, flag="--input", short="-i"),
   OUT(positional=False, flag="--output", short="-o", default="sanitized.pdf"),
   A("remove_perms", "switch", "Remove encryption / permission restrictions", "حذف رمزگذاری و محدودیت‌های مجوز"),
   A("flatten_forms", "switch", "Flatten AcroForm forms", "صاف‌کردن (Flatten) فرم‌های AcroForm"),
   A("remove_forms", "switch", "Remove AcroForm forms (flatten wins if both)", "حذف فرم‌های AcroForm (در صورت انتخاب هر دو، صاف‌کردن اولویت دارد)"),
   A("remove_actions", "switch", "Remove actions (AA / OpenAction / URI / Launch…)", "حذف اکشن‌ها (AA / OpenAction / URI / Launch…)"),
   A("remove_sigs", "switch", "Remove digital signatures", "حذف امضاهای دیجیتال"),
   A("remove_annots", "switch", "Remove all annotations", "حذف همه حاشیه‌نویسی‌ها"),
   A("clean_meta", "switch", "Clean metadata (Info / XMP / Perms)", "پاک‌کردن فراداده (Info / XMP / Perms)"),
   ])

T("analyze", "Analyze structure", "تحلیل ساختار",
  "Tree report of page structure: text, images, annotations, forms, graphics states and watermark hints.",
  "گزارش درختی ساختار صفحه: متن، تصاویر، حاشیه‌نویسی، فرم‌ها، وضعیت‌های گرافیکی و سرنخ‌های واترمارک.",
  [IN(), PAGE(), PAGES(), ALL()])

# ---------------------------------------------------------------- diagnostics
T("list-res", "List resources", "فهرست منابع",
  "List the page's resource objects (fonts, images, graphics states…).",
  "فهرست اشیای منبع صفحه (فونت‌ها، تصاویر، وضعیت‌های گرافیکی…).",
  [IN(), PAGE(), PAGES(), ALL(),
   A("query", "text", "Filter: resource name contains", "فیلتر: نام منبع شامل این متن",
     help_en="e.g. Im (images Im0, Im1…) or F (fonts)", help_fa="مثلاً Im (تصاویر Im0، Im1…) یا F (فونت‌ها)"),
   A("name", "text", "Exact resource name (e.g. Im0, F1)", "نام دقیق منبع (مثل Im0، F1)"),
   A("show_stream", "switch", "Show resource stream summary", "نمایش خلاصه جریان منبع"),
   ])

T("list-images", "List images", "فهرست تصاویر", "Show image XObject details.", "نمایش جزئیات تصاویر XObject.",
  [IN(), PAGE(), PAGES(), ALL()])

T("list-annots", "List annotations", "فهرست حاشیه‌نویسی‌ها", "List all annotations.", "فهرست همه حاشیه‌نویسی‌ها.",
  [IN(), PAGE(), PAGES(), ALL()])

T("font-info", "Font info", "اطلاعات فونت",
  "Font encoding / ToUnicode analysis (diagnose garbled text).",
  "تحلیل رمزگذاری فونت و ToUnicode (تشخیص متن به‌هم‌ریخته).",
  [IN(), PAGE(), PAGES(), ALL(),
   A("name", "text", "Font resource name (e.g. F1)", "نام منبع فونت (مثل F1)"),
   A("cmap", "switch", "Show ToUnicode CMap summary", "نمایش خلاصه CMap ToUnicode"),
   A("widths", "switch", "Show Widths table", "نمایش جدول Widths"),
   ])

T("doc-info", "Document info", "اطلاعات سند",
  "Version, encryption, metadata and permissions.", "نسخه، رمزگذاری، فراداده و مجوزها.",
  [IN()])

T("outline", "Outline (bookmarks)", "فهرست نشانک‌ها",
  "View / navigate the bookmark outline.", "مشاهده و پیمایش فهرست نشانک‌ها (بوکمارک).",
  [IN(), A("depth", "int", "Max depth (blank = all)", "حداکثر عمق (خالی = همه)")])

T("obj", "Object browser", "مرورگر اشیا",
  "View the raw content of any object (object tree).", "مشاهده محتوای خام هر شیء (درخت اشیا).",
  [IN(), A("id", "int", "Object ID", "شناسه شیء"),
   A("trailer", "switch", "Show trailer dictionary", "نمایش دیکشنری Trailer"),
   A("catalog", "switch", "Show Catalog object", "نمایش شیء Catalog"),
   A("stream", "switch", "Also show stream content", "نمایش محتوای جریان هم"),
   ])

T("hex-view", "Hex view", "نمای هگز", "Hex byte view of the content stream.", "نمای بایتی هگزادسیمال جریان محتوا.",
  [IN(), PAGE(), PAGES(), ALL()])

T("text-info", "Text info", "اطلاعات متن",
  "Page text with positions (X, Y) — test text extraction.", "متن صفحه با موقعیت (X، Y) — آزمون استخراج متن.",
  [IN(), PAGE(), ALL()])

T("inspect", "Deep inspect", "بازرسی عمیق",
  "Combined report of text, positions, annotations and resource issues.",
  "گزارش ترکیبی متن، موقعیت‌ها، حاشیه‌نویسی‌ها و مشکلات منابع.",
  [IN(), PAGE(), PAGES(), ALL(),
   A("annots", "switch", "Check annotations", "بررسی حاشیه‌نویسی‌ها"),
   A("resources", "switch", "Check resources", "بررسی منابع"),
   A("raw", "switch", "Raw debug output", "خروجی خام اشکال‌زدایی"),
   A("text", "switch", "Check text", "بررسی متن"),
   ])

T("page-info", "Page boxes & rotation", "کادرها و چرخش صفحه",
  "View all page boxes and rotation; optionally set a box (--set-box + --rect) or rotation (--set-rotate) and save.",
  "مشاهده همه کادرهای صفحه و چرخش؛ در صورت نیاز تنظیم یک کادر (set-box + rect) یا چرخش (set-rotate) و ذخیره.",
  [IN(), PAGE(),
   A("set_box", "text", "Set box", "تنظیم کادر", choices=["MediaBox", "CropBox", "BleedBox", "TrimBox", "ArtBox"]),
   A("rect", "fixed", "Box rect: llx lly urx ury", "مختصات کادر: llx lly urx ury", n=4, number="float"),
   A("output", "out_file_opt", "Write modified PDF (required when setting)", "ذخیره PDF تغییریافته (برای تنظیم لازم است)",
     flag="--output", short="-o", ext="pdf", default="page-info.pdf"),
   A("rotate", "switch", "Show rotation info", "نمایش اطلاعات چرخش"),
   A("set_rotate", "int", "Set rotation (0/90/180/270)", "تنظیم چرخش (۰/۹۰/۱۸۰/۲۷۰)", choices=["0", "90", "180", "270"]),
   ])

# ---------------------------------------------------------------- surgical ---
T("extract", "Extract content stream", "استخراج جریان محتوا",
  "Extract a page's content stream. Without an output file it is shown as text.",
  "استخراج جریان محتوای صفحه. بدون فایل خروجی، به‌صورت متن نمایش داده می‌شود.",
  [IN(), PAGE(), PAGES(), ALL(),
   A("output", "out_file_opt", "Save raw stream to file (single page only)", "ذخیره جریان خام در فایل (فقط تک‌صفحه)",
     flag="--output", short="-o", ext="txt", default="content.txt"),
   ])

T("import", "Import content stream", "درون‌ریزی جریان محتوا",
  "Replace a page's content with a content-stream text file.",
  "جایگزینی محتوای صفحه با یک فایل متنی جریان محتوا.",
  [IN("input_pdf"), OUT("output_pdf"), PAGE(),
   A("stream_file", "in_file", "Content-stream text file", "فایل متنی جریان محتوا", required=True, mime="*/*", short="-s"),
   A("strip_whitespace", "switch", "Strip blank lines before import", "حذف خطوط خالی پیش از درون‌ریزی"),
   ])

T("list-ops", "List operators", "فهرست عملگرها",
  "List / filter page operators with categories, stats and byte offsets.",
  "فهرست و فیلتر عملگرهای صفحه با دسته‌بندی، آمار و آفست بایتی.",
  [IN(), PAGE(),
   A("category", "text", "Category filter", "فیلتر دسته", short="-c",
     choices=["gstate", "special", "path", "paint", "clip", "textobj", "textstate", "textpos", "textshow", "type3", "color", "shading", "inline", "xobject", "marked", "compat"]),
   A("op", "list", "Operators (e.g. Tj, TJ)", "عملگرها (مثل Tj، TJ)"),
   A("stats", "switch", "Operator statistics", "آمار عملگرها"),
   A("offsets", "switch", "Byte offsets", "آفست بایتی"),
   A("xobject", "text", "Parse Form XObject (e.g. Fm0)", "تجزیه Form XObject (مثل Fm0)"),
   ALL(),
   ])

T("delete-ops", "Delete operators", "حذف عملگرها",
  "Delete page operators by index range.", "حذف عملگرهای صفحه بر اساس بازه شماره.",
  [IN(), OUT(), PAGE(),
   A("range", "fixed", "Range: start end", "بازه: شروع پایان", n=2, number="int"),
   A("skip", "list", "Indices to skip (keep)", "شماره‌هایی که حذف نشوند", number="int"),
   ])

T("replace", "Replace text in stream", "جایگزینی در جریان محتوا",
  "Search and replace a string in the content stream (optionally regex).",
  "جستجو و جایگزینی رشته در جریان محتوا (با امکان عبارت باقاعده).",
  [IN(), OUT(), PAGE(),
   A("old", "text", "Old string", "رشته قدیمی", required=True),
   A("new", "text", "New string (blank = delete)", "رشته جدید (خالی = حذف)", default="", allow_empty=True),
   A("regex", "switch", "Regex mode", "حالت عبارت باقاعده (Regex)", short="-r"),
   ])

T("patch-op", "Patch operator", "اصلاح عملگر",
  "Change the operands of the operator at an index (text / color / position…).",
  "تغییر عملوندهای عملگر در یک شماره مشخص (متن، رنگ، موقعیت…).",
  [IN(positional=False, flag="--input", short="-i"),
   OUT(positional=False, flag="--output", short="-o"),
   PAGE(),
   A("obj_id", "int", "Object ID (overrides page)", "شناسه شیء (بر صفحه مقدم است)"),
   A("index", "int", "Operator index (from list-ops, 0-based)", "شماره عملگر (از list-ops، از ۰)", required=True),
   A("operator", "text", "Verify operator name (e.g. rg, Td, Tj)", "تأیید نام عملگر (مثل rg، Td، Tj)"),
   A("operands", "list", "New operands", "عملوندهای جدید",
     help_en="Numbers 1 0.5 -10 · names /F1 · text Hello · true/false · null",
     help_fa="عدد 1 0.5 -10 · نام /F1 · متن Hello · true/false · null"),
   A("xobject", "text", "Target Form XObject (e.g. Fm0)", "Form XObject هدف (مثل Fm0)"),
   ])

T("insert-op", "Insert operator", "درج عملگر",
  "Insert a new operator at a position in the content stream.",
  "درج یک عملگر جدید در موقعیتی از جریان محتوا.",
  [IN(positional=False, flag="--input", short="-i"),
   OUT(positional=False, flag="--output", short="-o"),
   PAGE(),
   A("obj_id", "int", "Object ID (overrides page)", "شناسه شیء (بر صفحه مقدم است)"),
   A("index", "int", "Insert before index (0 = start)", "درج پیش از شماره (۰ = ابتدا)", required=True),
   A("operator", "text", "Operator (e.g. rg, Td, Tj, cm)", "عملگر (مثل rg، Td، Tj، cm)", required=True),
   A("operands", "list", "Operands", "عملوندها"),
   A("xobject", "text", "Target Form XObject (e.g. Fm0)", "Form XObject هدف (مثل Fm0)"),
   ])

T("del-res", "Delete resource", "حذف منبع", "Remove a resource from the page.", "حذف یک منبع از صفحه.",
  [IN(), OUT(), PAGE(),
   A("res_type", "text", "Resource type", "نوع منبع", required=True,
     choices=["XObject", "Font", "ExtGState", "ColorSpace", "Pattern", "Shading", "Properties"]),
   A("res_name", "text", "Resource name (e.g. F1, Im0)", "نام منبع (مثل F1، Im0)", required=True),
   ])

T("extract-image", "Extract image", "استخراج تصویر",
  "Extract an image resource (JPEG streams are saved as-is, others decoded raw).",
  "استخراج یک منبع تصویری (JPEG بدون تغییر، بقیه به‌صورت خام رمزگشایی‌شده).",
  [IN(), PAGE(),
   A("res_name", "text", "Resource name (e.g. Im0)", "نام منبع (مثل Im0)", required=True),
   OUT(positional=False, flag="--output", short="-o", ext="jpg", default="image.jpg",
       en="Output image file name", fa="نام فایل تصویر خروجی"),
   ])

T("set-obj", "Set object key", "تغییر کلید شیء",
  "Directly modify a key of any object's dictionary.", "تغییر مستقیم یک کلید در دیکشنری هر شیء.",
  [IN(), OUT(),
   A("id", "int", "Object ID", "شناسه شیء", required=True),
   A("key", "text", "Key (without /)", "کلید (بدون /)", required=True),
   A("value", "text", "Value", "مقدار", required=True,
     help_en="int / real / true|false / /Name / \"string\" / null / delete",
     help_fa="عدد صحیح / اعشاری / true|false / ‎/Name‎ / \"رشته\" / null / delete"),
   ])

# ---------------------------------------------------------------- organize ---
T("merge", "Merge PDFs", "ادغام PDFها",
  "Merge several PDFs in order. Page ranges: none = all pages; one = same range for all; N = one per file.",
  "ادغام چند PDF به‌ترتیب. محدوده صفحات: هیچ = همه صفحات؛ یکی = برای همه؛ N عدد = برای هر فایل یکی.",
  [A("inputs", "in_files", "Input PDFs (in order)", "PDFهای ورودی (به‌ترتیب)", positional=True, required=True, mime="application/pdf"),
   A("pages", "list", "Page ranges (e.g. 1,3,5-8)", "محدوده صفحات (مثل 1,3,5-8)"),
   OUT(positional=False, flag="--output", short="-o", default="merged.pdf"),
   ])

T("page-op", "Page operations", "عملیات صفحه",
  "Delete, rotate, keep a subset of, or reorder pages.", "حذف، چرخش، نگه‌داشتن زیرمجموعه یا مرتب‌سازی دوباره صفحات.",
  [IN(), OUT(),
   A("delete", "list", "Delete pages", "حذف صفحات", number="int"),
   A("rotate", "list", "Rotate rules page:angle (e.g. 1:90)", "قانون چرخش صفحه:زاویه (مثل 1:90)"),
   A("keep", "list", "Keep only these pages", "فقط این صفحات بمانند", number="int"),
   A("reorder", "list", "New page order (e.g. 3, 1, 2)", "ترتیب جدید صفحات (مثل 3، 1، 2)", number="int"),
   ])

T("auto-outline", "Auto outline", "ساخت خودکار نشانک‌ها",
  "Generate bookmarks for a PDF without one (one per page, or from detected headings).",
  "ساخت نشانک برای PDF بدون فهرست (یکی برای هر صفحه یا از روی عنوان‌های شناسایی‌شده).",
  [IN(), OUT(),
   A("title_prefix", "text", "Title prefix", "پیشوند عنوان",
     help_en="Empty = by report language: \"صفحه 1\" (Persian) / \"Page 1\" (English); e.g. use \"Chapter\"",
     help_fa="خالی = بسته به زبان گزارش: «صفحه 1» (فارسی) / «Page 1» (انگلیسی)؛ مثلاً «فصل» بنویسید"),
   A("detect_headings", "switch", "Detect page headings as titles", "تشخیص عنوان‌های صفحه به‌عنوان نشانک"),
   A("hierarchical", "switch", "Hierarchical (chapter/section numbering)", "سلسله‌مراتبی (شماره فصل/بخش)"),
   A("preview_headings", "switch", "Preview headings only (no output)", "فقط پیش‌نمایش عنوان‌ها (بدون خروجی)"),
   A("min_font_size", "float", "Min heading font size", "حداقل اندازه قلم عنوان", default="16"),
   A("max_per_page", "int", "Max headings per page", "حداکثر عنوان در هر صفحه", default="1"),
   A("chapter_pattern", "text", "Level-1 regex", "عبارت باقاعده سطح ۱"),
   A("section_pattern", "text", "Level-2 regex", "عبارت باقاعده سطح ۲"),
   A("subsection_pattern", "text", "Level-3 regex", "عبارت باقاعده سطح ۳"),
   A("fallback_to_pages", "switch", "Fall back to one bookmark per page", "بازگشت به یک نشانک برای هر صفحه"),
   A("force", "switch", "Force overwrite existing outline", "بازنویسی اجباری فهرست موجود"),
   ])

GLOBAL_ARGS = [
    A("password", "text", "Document password (encrypted PDFs)", "گذرواژه سند (PDF رمزدار)", secret=True),
    A("lang", "text", "Report language", "زبان گزارش", choices=["fa", "en"],
      help_en="fa = Persian, en = English. Empty = the app language (Persian unless the app is set to English)",
      help_fa="fa = فارسی، en = انگلیسی. خالی = زبان برنامه (فارسی، مگر اینکه برنامه روی English باشد)"),
]
