# 🔪 PDF Knife for Android

**Full Android port of [zeromoul/pdf-knife](https://github.com/zeromoul/pdf-knife) — the PDF Swiss army knife.**

[![Android](https://github.com/Ahuracode/pdf-knife-android/actions/workflows/android.yml/badge.svg)](https://github.com/Ahuracode/pdf-knife-android/actions/workflows/android.yml)
**⬇️ Download the APK: [Releases](https://github.com/Ahuracode/pdf-knife-android/releases/latest)**

[English](#english) · [فارسی](#فارسی)

---

## English

PDF Knife is a precise PDF surgery tool: smart watermark removal, sanitizing, structure analysis,
content-stream editing, page operations and more. This app runs the **original Rust code of
pdf-knife** on your phone (plus small, documented bug fixes) and gives every command a native Material 3 form.

**New in 0.2.0:** a complete built-in **guide** (Persian + English), **advanced logs** with Markdown export,
and an extensive **[functional audit](AUDIT.md)** — every command run on test PDFs, compared with the upstream binary,
and exercised on an Android emulator in CI.

### Credit

* Original tool: **[pdf-knife](https://github.com/zeromoul/pdf-knife) by molin** — MIT License © 2026 molin.
  Ported with the author's permission.
* Android port: **Ahura ([@Ahuracode](https://github.com/Ahuracode))**.
* PDF engine: [lopdf](https://github.com/J-F-Liu/lopdf).

### New in 0.3.1: Persian text and English reports

* **Persian / Arabic text in the right order.** PDFs (e.g. scanned pages with an OCR text layer) store
  right-to-left text in visual order, so it used to come out reversed ("یتخرد رادومن" instead of
  "نمودار درختی"). The core now rebuilds logical order: fragments on the same baseline are merged into one
  line (right to left), right-to-left runs are reversed while numbers and Latin stay left-to-right, brackets
  are fixed, Arabic presentation forms are normalized. Applies to `text-info`, `inspect`, `analyze`,
  `auto-outline` and the text used by Smart Auto Remove.
* **Unmapped glyphs are reported** (`[unmapped: N glyph(s)]`, shown as U+FFFD) instead of `?`; missing
  ToUnicode entries are filled from embedded TrueType fonts (cmap/post) and glyph names where possible.
* **No more Chinese output:** every message and `--help` of the core is English; the app UI stays Persian/English.
  `auto-outline` now names bookmarks "Page 1" by default.
* Report views lay out Persian page text right to left inside the left-to-right reports.
  Details: [CHANGELOG.md](CHANGELOG.md).

### New in 0.3.0: Smart Auto Remove (حذف خودکار هوشمند)

One big button on the home screen removes repeated headers, footers, logos, brand bars, stamps and watermarks —
opaque or transparent — from **all pages**, and proves that the body was not touched:

1. pick a PDF (password supported) → 2. full analysis of every page with every analysis tool of the core plus a
decision engine (content interpreter, DBSCAN clustering of repeats, 20-feature logistic model, AHP-weighted TOPSIS,
auto / ask / keep bands) → 3. Persian results screen with page coverage, confidence, the top reasons, thumbnails
and before/after previews → 4. iterative removal (beam search over removal strategies, re-analysis after each pass,
rollback of anything that changes the body) → 5. report: what was removed on each page, passes, verification of page
count, file integrity, body text and pixels outside the removed regions; save / share; everything logged.

Also on the command line: `pdf-knife auto-clean in.pdf -o out.pdf [--dry-run] [--report r.md] [--json r.json] …`.
Algorithm: **[docs/AUTO_ALGORITHM.md](docs/AUTO_ALGORITHM.md)**.

### Nothing left out

All **27 commands**, all **166 command options** and the global `--password` option are available (plus the port's own `auto-clean` with 16 options) —
see **[FEATURES.md](FEATURES.md)** for the full CLI-option → Android-control checklist.
Completeness is enforced by a test: CI fails if any clap argument of the original is missing from the app.

| Group | Commands |
|---|---|
| Smart one-click | `auto-clean` (Smart Auto Remove), `remove-watermark` (all 8 detectors `--annot --text --curve --path --trace --form --image --pattern`, `--opacity-threshold`, `--keyword`, `--dry-run`, `--stream-search`, `--search-resource-streams`, `--res-del`, `--res-skip`, page selection), `sanitize` (all 7 switches), `analyze` |
| Diagnostics | `list-res`, `list-images`, `list-annots`, `font-info`, `doc-info`, `outline`, `obj`, `hex-view`, `text-info`, `inspect`, `page-info` |
| Surgical tools | `extract`, `import`, `list-ops`, `delete-ops`, `replace` (regex), `patch-op`, `insert-op`, `del-res`, `extract-image`, `set-obj` |
| Document organization | `merge` (with per-file `--pages`), `page-op` (delete / rotate / keep / reorder), `page-info --set-box/--set-rotate`, `auto-outline` |

App features:

* One form per command — switches, number fields, text fields with suggestions, repeatable value lists,
  page ranges, multi-file picker with reordering for `merge`.
* Storage Access Framework for opening PDFs/other inputs and saving results (PDF, content streams, extracted images).
* “Current PDF”: pick once, it becomes the default input of every tool; chain tools with “Use as current PDF”.
  Also works with *Open with…* / *Share to* PDF Knife.
* Monospace, scrollable report viewer (wrap toggle, zoom) with copy / share / save report.
* Equivalent command line shown for every form; **Help** prints the original `--help`.
* **Raw command** screen: run any `pdf-knife …` argument list, insert input/output paths with buttons.
* Runs off the main thread with progress and clear error output (exit code + message).
* **Guide (راهنما)** — a complete, searchable, right-to-left Persian guide (English as second language):
  how to open/save files, every one of the 27 commands and **every option** in plain language with examples,
  the watermark workflow (analyze → dry run → remove → verify), the 8 watermark types, opacity threshold, keywords,
  stream-search and `--res-del`/`--res-skip` syntax, sanitize options, surgical tools (with warnings), page ranges,
  password-protected files, raw command, logs and FAQ/troubleshooting. Reachable from the home screen and from every
  tool (opens that tool's section); the original `--help` button is still there. Also on GitHub:
  **[docs/GUIDE_FA.md](docs/GUIDE_FA.md)** · [docs/GUIDE_EN.md](docs/GUIDE_EN.md).
* **Logs** — every run is stored persistently: time, tool, full command line (password masked), input/output
  files and sizes, duration, exit code, captured output, errors/stack traces, app/core version, device and Android
  version; levels DEBUG/INFO/WARN/ERROR incl. app events, app crashes and caught native panics (with backtrace in
  verbose mode). Filter by level/tool/success/date, full-text search, detail view, delete/clear, retention setting.
  **Export to Markdown** (one entry, the filtered set or everything) via Save (SAF) or the share sheet.
* Settings: language (system / فارسی / English), verbose logging, log retention.
* UI in English and Persian (RTL). Android 7.0+ (API 24), arm64-v8a / armeabi-v7a / x86_64.

> Reports printed by the core (e.g. `analyze`, `doc-info`) keep the original tool's wording (Chinese),
> exactly as the CLI prints them.

### How it works

```
core/            original pdf-knife (vendored, MIT © molin) + lib refactor + 4 bug fixes (core/UPSTREAM.md)
                 + src/cmd/auto/: Smart Auto Remove engine (auto-clean)
android-bridge/  Rust cdylib (JNI): run(args[], logPath) → original clap parser, stdout/stderr captured,
                 panics caught; tests/: spec coverage, functional audit (157 cases), auto-clean engine tests, UI-argv check
spec/            single source of truth → ToolSpecs.kt, strings (en/fa), FEATURES.md, guide (assets + docs/)
app/             Kotlin + Jetpack Compose + Material 3; src/test (JVM) + src/androidTest (emulator)
```

The app builds the exact argument vector (`pdf-knife <command> …`) from the form and passes it to the
original clap parser through JNI, so every flag, default and validation behaves exactly like the desktop CLI.
Files are copied into the app cache, processed by path, then saved wherever you choose.

### Build

Requirements: JDK 17, Android SDK, Android NDK, Rust (stable) and [cargo-ndk](https://github.com/bbqsrc/cargo-ndk).

```bash
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
cargo install cargo-ndk
export ANDROID_NDK_HOME=/path/to/android-sdk/ndk/<version>

# native libraries → app/src/main/jniLibs  (or: ./gradlew cargoNdkBuild)
cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 -P 24 -o app/src/main/jniLibs \
  build --release -p pdfknife-android-bridge

./gradlew assembleDebug        # app/build/outputs/apk/debug/app-debug.apk
cargo test --workspace -- --nocapture --test-threads=1   # coverage, smoke, functional audit
./gradlew testDebugUnitTest connectedDebugAndroidTest       # JVM + device tests
```

After editing `spec/spec.py` or `spec/guide.py` run `python3 spec/generate.py`. See [AUDIT.md](AUDIT.md) for the test strategy. CI (`.github/workflows/android.yml`)
builds the native libraries and APKs on every push and publishes a GitHub Release for tags `v*`.

The release APK is signed with a debug key so it installs directly; use your own key for store distribution.

### License

MIT — see [LICENSE](LICENSE). Original copyright © 2026 molin (kept in `core/LICENSE`);
Android port © 2026 Ahura (Ahuracode).

---

<div dir="rtl">

## فارسی

**PDF Knife** نسخه کامل اندروید ابزار [pdf-knife](https://github.com/zeromoul/pdf-knife) است؛ یک چاقوی سوئیسی برای جراحی دقیق فایل‌های PDF:
حذف هوشمند واترمارک، پاک‌سازی و ایمن‌سازی، تحلیل ساختار، ویرایش جریان محتوا، عملیات صفحه و بسیاری قابلیت دیگر.
این برنامه **کد اصلی Rust ابزار pdf-knife** را (با چهار اصلاح کوچک و مستند) روی گوشی اجرا می‌کند و برای هر فرمان یک فرم بومی Material 3 دارد.

**تازه‌های نسخه 0.3.1:** متن فارسی/عربی PDF دیگر **برعکس** نمایش داده نمی‌شود — قطعه‌های یک سطر به ترتیب درست
(راست‌به‌چپ) کنار هم قرار می‌گیرند، اعداد و کلمات لاتین چپ‌به‌راست می‌مانند، پرانتزها درست می‌شوند و
شکل‌های نمایشی عربی به حروف پایه تبدیل می‌شوند (مثلاً «نقشه مفهومی و نمودار درختی» به‌جای «یتخرد رادومن و یموهفم هشقن»).
نویسه‌هایی که فونت برایشان نگاشت یونیکد ندارد به‌جای «?» با شمارش `[unmapped: N]` گزارش می‌شوند.
همه پیام‌های هسته (که قبلاً **چینی** بود) اکنون انگلیسی است و رابط برنامه فارسی/انگلیسی می‌ماند. جزئیات: [CHANGELOG.md](CHANGELOG.md).

**تازه‌های نسخه 0.2.0:** **راهنمای کامل فارسی** درون برنامه، **سیستم گزارش (لاگ) پیشرفته** با خروجی Markdown،
و **[بازبینی کامل](AUDIT.md)** که هر ۲۷ فرمان را روی PDFهای آزمایشی اجرا، با نسخه اصلی مقایسه و روی شبیه‌ساز اندروید آزمایش می‌کند.

**⬇️ دانلود APK: [صفحه Releases](https://github.com/Ahuracode/pdf-knife-android/releases/latest)**

### اعتبار و سپاس

* ابزار اصلی: **[pdf-knife](https://github.com/zeromoul/pdf-knife) ساخته molin** — مجوز MIT © 2026 molin. این نسخه با اجازه نویسنده ساخته شده است.
* نسخه اندروید: **اهورا ([@Ahuracode](https://github.com/Ahuracode))**.
* موتور PDF: [lopdf](https://github.com/J-F-Liu/lopdf).

### هیچ چیز جا نیفتاده

هر **۲۷ فرمان**، هر **۱۶۶ گزینه** و گزینه سراسری `--password` در برنامه هست؛
فهرست کامل نگاشت «گزینه خط فرمان ← کنترل اندروید» در **[FEATURES.md](FEATURES.md)** آمده است.
یک آزمون خودکار تضمین می‌کند که اگر حتی یک گزینه از ابزار اصلی در برنامه نباشد، ساخت در CI شکست بخورد.

* **پردازش هوشمند یک‌کلیکی:** حذف واترمارک (هر ۸ نوع تشخیص، آستانه شفافیت، کلیدواژه‌ها، پیش‌نمایش، جستجوی جریان محتوا، حذف/نگه‌داشتن منابع تصویری بر اساس شماره)، پاک‌سازی (هر ۷ گزینه)، تحلیل ساختار
* **تشخیص و تحلیل:** منابع، تصاویر، حاشیه‌نویسی‌ها، اطلاعات فونت، اطلاعات سند، نشانک‌ها، مرورگر اشیا، نمای هگز، اطلاعات متن، بازرسی عمیق، کادرها و چرخش صفحه
* **ابزارهای جراحی:** استخراج/درون‌ریزی جریان محتوا، فهرست/حذف/اصلاح/درج عملگرها، جایگزینی (با Regex)، حذف منبع، استخراج تصویر، تغییر کلید شیء
* **سازمان‌دهی سند:** ادغام (با محدوده صفحه برای هر فایل)، حذف/چرخش/نگه‌داشتن/مرتب‌سازی صفحات، تنظیم کادر و چرخش، ساخت خودکار نشانک‌ها

قابلیت‌های برنامه: انتخاب و ذخیره فایل با Storage Access Framework، «PDF فعلی» برای همه ابزارها و زنجیره‌کردن ابزارها،
باز کردن PDF از برنامه‌های دیگر (Open with / Share)، نمایشگر گزارش تک‌فاصله با کپی/اشتراک/ذخیره، نمایش خط فرمان معادل،
دکمه «راهنما» (همان `--help` اصلی)، صفحه «فرمان خام» برای اجرای هر فرمان دلخواه، اجرا در پس‌زمینه با نمایش پیشرفت و خطا،
رابط کاربری انگلیسی و فارسی (راست‌به‌چپ)، اندروید ۷ به بالا.

* **راهنما:** راهنمای کامل، قابل جستجو و راست‌به‌چپ فارسی (و انگلیسی): باز کردن و ذخیره فایل، توضیح هر ۲۷ فرمان و **همه گزینه‌ها** به زبان ساده با مثال،
  سناریوی حذف واترمارک (تحلیل ← پیش‌نمایش ← حذف ← بررسی)، انواع هشت‌گانه واترمارک، آستانه شفافیت، کلیدواژه‌ها، قالب جستجو در جریان محتوا و res-del/res-skip،
  گزینه‌های پاک‌سازی، ابزارهای جراحی با هشدار، محدوده صفحات، فایل‌های رمزدار، فرمان خام، گزارش‌ها و پرسش‌های متداول.
  از صفحه اصلی و از هر ابزار (مستقیم به بخش همان ابزار) در دسترس است؛ دکمه `--help` اصلی هم سر جایش است.
  نسخه گیت‌هاب: **[docs/GUIDE_FA.md](docs/GUIDE_FA.md)**.
* **گزارش‌ها (لاگ):** هر اجرا با زمان، ابزار، خط فرمان کامل (گذرواژه پوشیده)، فایل‌های ورودی/خروجی و اندازه، مدت، کد خروج، خروجی کامل، خطا و ردپای پشته،
  نسخه برنامه و هسته، مدل دستگاه و نسخه اندروید ذخیره می‌شود؛ سطح‌های DEBUG/INFO/WARN/ERROR شامل رویدادهای برنامه، کرش‌ها و panic هسته.
  فیلتر سطح/ابزار/موفق‌ناموفق/تاریخ، جستجو، صفحه جزئیات، حذف، مدت نگهداری، حالت مفصل، و **خروجی Markdown** (یک مورد، موارد فیلترشده یا همه) با ذخیره یا اشتراک‌گذاری.
* **تنظیمات:** زبان (سیستم / فارسی / English)، گزارش مفصل، مدت نگهداری گزارش‌ها.

> گزارش‌هایی که هسته تولید می‌کند (مثل `analyze`) همان متن ابزار اصلی (چینی) را دارند، دقیقاً مثل خروجی خط فرمان.

### ساخت

پیش‌نیازها: JDK 17، Android SDK و NDK، Rust و cargo-ndk. دستورها در بخش انگلیسی «Build» آمده‌اند.
GitHub Actions در هر push فایل APK می‌سازد و برای برچسب‌های `v*` یک Release منتشر می‌کند.

### مجوز

MIT — فایل [LICENSE](LICENSE). حق نشر اصلی © 2026 molin (در `core/LICENSE` حفظ شده)؛ نسخه اندروید © 2026 اهورا (Ahuracode).

</div>
