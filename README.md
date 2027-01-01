<div align="center">

# 🔪 PDF Knife for Android

**The PDF Swiss army knife in your pocket — a full Android port of [zeromoul/pdf-knife](https://github.com/zeromoul/pdf-knife).**<br>
Smart watermark removal · sanitizing · structure analysis · content-stream surgery · page tools — offline, in Persian and English.

[![Release](https://img.shields.io/github/v/release/Ahuracode/pdf-knife-android?label=release&logo=github)](https://github.com/Ahuracode/pdf-knife-android/releases/latest)
[![CI](https://github.com/Ahuracode/pdf-knife-android/actions/workflows/android.yml/badge.svg)](https://github.com/Ahuracode/pdf-knife-android/actions/workflows/android.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Android 7.0+](https://img.shields.io/badge/Android-7.0%2B%20(API%2024)-3DDC84?logo=android&logoColor=white)](app/build.gradle.kts)
[![Rust core](https://img.shields.io/badge/core-Rust-orange?logo=rust)](core/)

**[⬇️ Download the APK](https://github.com/Ahuracode/pdf-knife-android/releases/latest)** · [English](#english) · [فارسی](#فارسی) · [Changelog](CHANGELOG.md) · [Guide](docs/GUIDE_EN.md) · [راهنما](docs/GUIDE_FA.md)

</div>

<table>
  <tr>
    <td align="center" width="33%"><img src="docs/screenshots/01-home.png" width="230" alt="Home screen"><br><sub>Home — current PDF, Smart Auto Remove, tools</sub></td>
    <td align="center" width="33%"><img src="docs/screenshots/03-tool-options.png" width="230" alt="Tool options"><br><sub>A tool's options (remove-watermark)</sub></td>
    <td align="center" width="33%"><img src="docs/screenshots/04-result-text-info.png" width="230" alt="Persian PDF text"><br><sub>Persian PDF text in logical order, Persian report</sub></td>
  </tr>
  <tr>
    <td align="center" width="33%"><img src="docs/screenshots/05-report-analyze.png" width="230" alt="Structure report"><br><sub>Structure report (analyze), full view</sub></td>
    <td align="center" width="33%"><img src="docs/screenshots/06-auto-setup.png" width="230" alt="Smart Auto Remove"><br><sub>Smart Auto Remove — start</sub></td>
    <td align="center" width="33%"><img src="docs/screenshots/07-auto-results.png" width="230" alt="Smart Auto Remove results"><br><sub>Smart Auto Remove — results with reasons</sub></td>
  </tr>
  <tr>
    <td align="center" width="33%"><img src="docs/screenshots/08-logs.png" width="230" alt="Logs"><br><sub>Logs with filters</sub></td>
    <td align="center" width="33%"><img src="docs/screenshots/09-settings.png" width="230" alt="Settings"><br><sub>Settings (language, verbose logs)</sub></td>
    <td align="center" width="33%"><img src="docs/screenshots/10-guide.png" width="230" alt="Guide"><br><sub>Built-in searchable guide</sub></td>
  </tr>
</table>

<sub>Real screenshots, taken automatically on the Android 11 (API 30) emulator in CI by
[`ScreenshotTest.kt`](app/src/androidTest/java/com/ahuracode/pdfknife/ScreenshotTest.kt) (Persian UI, Pixel 4 profile).</sub>

---

## English

PDF Knife runs the **original Rust code of pdf-knife** (plus small, documented fixes) on your phone and gives
every command a native Material 3 form. Nothing is uploaded — everything happens on the device.

### ✨ Features

| | Feature | What you get |
|---|---|---|
| 🪄 | **Smart Auto Remove** (`auto-clean`) | One button: analyzes every page, finds repeated headers/footers/logos/brand bars and watermarks (opaque or transparent), shows confidence and reasons, removes them in verified passes and proves the body text was not touched. |
| 💧 | **Watermark removal** | 8 detectors (annotation, text, curve, path, trace, form, image, pattern), opacity threshold, keywords, dry run, content-stream search, image-resource removal by index. |
| 🧼 | **Sanitize** | Remove permissions, flatten or delete forms, actions, signatures, annotations, metadata. |
| 🔍 | **Diagnostics** | Structure report, resources, images, annotations, fonts/ToUnicode, document info, outline, object browser, hex view, text with positions, deep inspection, page boxes. |
| 🛠️ | **Surgical tools** | Extract/import content streams, list/delete/patch/insert operators, regex replace, delete resources, extract images, set object keys. |
| 📑 | **Organize** | Merge (per-file page ranges), delete/rotate/keep/reorder pages, page boxes, automatic bookmarks. |
| 🇮🇷 | **Persian first** | Persian UI (RTL) and, since 0.3.2, **Persian core reports, errors and `--help`**; Persian PDF text is shown in logical (right-to-left) order. English everywhere with one setting. |
| 📖 | **Guide & logs** | Searchable Persian/English guide for every command and option; persistent logs with filters and Markdown export. |
| ✅ | **Nothing left out** | All 27 upstream commands and 166 options plus the global `--password` (and the port's `--lang`, `auto-clean`) — enforced by a CI test ([FEATURES.md](FEATURES.md)). |

### 🚀 Quick start

1. Download `pdf-knife-<version>.apk` from **[Releases](https://github.com/Ahuracode/pdf-knife-android/releases/latest)**
   (signed with a debug key, installs directly; allow “install unknown apps”). Android 7.0+ (API 24); arm64-v8a, armeabi-v7a, x86_64.
2. Open the app, tap **Choose** on the *Current PDF* card (or share a PDF to PDF Knife).
3. Tap **Start** on the *Smart Auto Remove* card, or pick any tool, set its options and tap **Run**.
4. On the result card: **Save**, **Share** or **Use as current PDF** to chain tools.

### 💻 Command-line examples

The app shows the equivalent command for every form; the same core runs on a desktop:

```sh
pdf-knife auto-clean in.pdf -o clean.pdf --report report.md      # Smart Auto Remove
pdf-knife remove-watermark -i in.pdf -o out.pdf --dry-run         # preview what would be removed
pdf-knife sanitize -i in.pdf -o out.pdf --remove-perms --remove-sigs
pdf-knife text-info in.pdf --all-pages                            # text + positions, RTL-aware
pdf-knife analyze in.pdf --lang en                                # English report instead of Persian
```

Output language: Persian by default; `--lang en` (anywhere on the line) or `PDFKNIFE_LANG=en` for English.
JSON reports, numbers, paths and option names are never translated.

### ❓ FAQ and limits

* **Some characters show as `�` / “[نگاشت‌نشده: N …]”.** The font in the PDF has no Unicode mapping for those glyphs
  (no ToUnicode, no usable glyph names). The text cannot be recovered from the file — it needs **OCR**.
* **A watermark was not removed.** Watermarks baked into a scanned image cannot be removed; try *analyze → dry run*,
  *All pages*, a higher opacity threshold, content-stream search or image removal by index (see the guide).
* **Which parts stay English in a Persian report?** JSON reports, engine identifiers in `auto-clean` lines, messages
  from the PDF library (e.g. decryption errors) and clap's `Usage:` line.
* **Is it tested on phones?** The app is tested with Rust/JVM tests and instrumented tests on an Android 11 emulator in
  CI; see [AUDIT.md](AUDIT.md).

### 🧩 How it works

```
core/            original pdf-knife (MIT © molin) + lib refactor + documented fixes (core/UPSTREAM.md)
                 src/cmd/auto/: Smart Auto Remove · src/i18n.rs + i18n/: Persian/English output (tr! catalog)
android-bridge/  Rust cdylib (JNI): run(args[], logPath) → original clap parser; output captured, panics caught
spec/            single source of truth → ToolSpecs.kt, strings (en/fa), FEATURES.md, guides
app/             Kotlin + Jetpack Compose + Material 3; JVM tests + instrumented tests (emulator)
```

Build: JDK 17, Android SDK + NDK, Rust stable and [cargo-ndk](https://github.com/bbqsrc/cargo-ndk):

```bash
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 -P 24 -o app/src/main/jniLibs build --release -p pdfknife-android-bridge
./gradlew assembleDebug
cargo test --workspace -- --nocapture --test-threads=1
```

After editing `spec/*.py` run `python3 spec/generate.py`; after changing core messages see
[core/i18n/README.md](core/i18n/README.md). CI builds APKs on every push and publishes a Release for tags `v*`.

### 🙏 Credit & license

* Original tool: **[pdf-knife](https://github.com/zeromoul/pdf-knife) by molin** — MIT © 2026 molin. Ported with the author's permission.
* Android port: **Ahura ([@Ahuracode](https://github.com/Ahuracode))** · PDF engine: [lopdf](https://github.com/J-F-Liu/lopdf).
* MIT — see [LICENSE](LICENSE) (original copyright kept in `core/LICENSE`). Full history: [CHANGELOG.md](CHANGELOG.md).

---

<div dir="rtl">

## فارسی

**PDF Knife** نسخهٔ کامل اندرویدی ابزار [pdf-knife](https://github.com/zeromoul/pdf-knife) است: **کد اصلی Rust** (با چند اصلاح کوچک و مستند) روی گوشی اجرا می‌شود و هر فرمان یک فرم بومی Material 3 دارد. هیچ فایلی به جایی فرستاده نمی‌شود.

### ✨ قابلیت‌ها

| | قابلیت | توضیح |
|---|---|---|
| 🪄 | **حذف خودکار هوشمند** (`auto-clean`) | با یک دکمه همهٔ صفحه‌ها تحلیل، سرصفحه/پاصفحه/لوگو/نوار برند و واترمارک‌های تکراری پیدا، با میزان اطمینان و دلیل نمایش داده و در دورهای راستی‌آزمایی‌شده حذف می‌شوند؛ دست‌نخوردن متن اصلی بررسی می‌شود. |
| 💧 | **حذف واترمارک** | ۸ نوع تشخیص، آستانهٔ شفافیت، کلیدواژه، پیش‌نمایش، جستجو در جریان محتوا، حذف منابع تصویری بر اساس شماره. |
| 🧼 | **پاک‌سازی** | حذف مجوزها، تخت‌سازی یا حذف فرم‌ها، کنش‌ها، امضاها، حاشیه‌نویسی‌ها و فراداده. |
| 🔍 | **عیب‌یابی** | گزارش ساختار، منابع، تصاویر، حاشیه‌نویسی‌ها، قلم‌ها، اطلاعات سند، نشانک‌ها، مرورگر اشیاء، نمای هگز، متن با موقعیت، بازرسی عمیق، کادرهای صفحه. |
| 🛠️ | **ابزارهای جراحی** | استخراج/درون‌ریزی جریان محتوا، فهرست/حذف/اصلاح/درج عملگرها، جایگزینی با Regex، حذف منبع، استخراج تصویر، تغییر کلید شیء. |
| 📑 | **سازمان‌دهی** | ادغام (با بازهٔ صفحه برای هر فایل)، حذف/چرخش/نگه‌داشتن/بازچینی صفحات، کادرهای صفحه، ساخت خودکار نشانک. |
| 🇮🇷 | **فارسی در اولویت** | رابط فارسی راست‌به‌چپ و از نسخهٔ 0.3.2 **گزارش‌ها، خطاها و `--help` هسته هم فارسی**؛ متن فارسی PDF به ترتیب درست. با یک تنظیم همه‌چیز انگلیسی می‌شود. |
| 📖 | **راهنما و گزارش‌ها** | راهنمای کامل و قابل جستجو برای هر فرمان و گزینه؛ گزارش (لاگ) دائمی با فیلتر و خروجی Markdown. |
| ✅ | **هیچ چیز جا نیفتاده** | هر ۲۷ فرمان و ۱۶۶ گزینهٔ نسخهٔ اصلی به‌علاوهٔ `--password` (و `--lang` و `auto-clean` نسخهٔ اندروید) — با آزمون خودکار در CI ([FEATURES.md](FEATURES.md)). |

### 🚀 شروع سریع

1. فایل `pdf-knife-<نسخه>.apk` را از **[Releases](https://github.com/Ahuracode/pdf-knife-android/releases/latest)** دریافت و نصب کنید (اجازهٔ «نصب برنامه‌های ناشناس» لازم است). اندروید 7 به بالا (API 24).
2. در کارت «PDF فعلی» روی **انتخاب** بزنید (یا PDF را از برنامهٔ دیگری با «اشتراک‌گذاری» بفرستید).
3. در کارت «حذف خودکار هوشمند» **شروع** را بزنید، یا یک ابزار را باز کنید، گزینه‌ها را تنظیم و **اجرا** را بزنید.
4. روی کارت نتیجه: **ذخیره**، **اشتراک‌گذاری** یا **استفاده به‌عنوان PDF فعلی**.

### 💻 نمونهٔ خط فرمان

<div dir="ltr">

```sh
pdf-knife auto-clean in.pdf -o clean.pdf --report report.md
pdf-knife remove-watermark -i in.pdf -o out.pdf --dry-run
pdf-knife analyze in.pdf            # گزارش فارسی (پیش‌فرض)
pdf-knife analyze in.pdf --lang en  # گزارش انگلیسی
```

</div>

زبان خروجی هسته به‌طور پیش‌فرض فارسی است؛ با `--lang en` یا متغیر محیطی `PDFKNIFE_LANG=en` انگلیسی می‌شود. گزارش‌های JSON، اعداد، مسیرها و نام گزینه‌ها ترجمه نمی‌شوند.

### ❓ پرسش‌های متداول و محدودیت‌ها

* **بعضی نویسه‌ها به‌شکل `�` و با «[نگاشت‌نشده: N …]» نمایش داده می‌شوند.** قلمِ داخل PDF برای این نویسه‌ها نگاشت یونیکد ندارد؛ متن آن‌ها از خود فایل قابل بازیابی نیست و **OCR** لازم است.
* **واترمارک حذف نشد.** واترمارکی که جزئی از تصویر اسکن‌شده است حذف‌شدنی نیست؛ مسیر «تحلیل ← پیش‌نمایش»، «همهٔ صفحات»، آستانهٔ شفافیت بالاتر یا جستجو در جریان محتوا را امتحان کنید (راهنما را ببینید).
* **چه بخش‌هایی در گزارش فارسی انگلیسی می‌ماند؟** گزارش‌های JSON، شناسه‌های موتور در خطوط `auto-clean`، پیام‌های کتابخانهٔ PDF (مثل خطای رمزگشایی) و سطر `Usage:` خود clap.
* **روی گوشی واقعی آزموده شده؟** آزمون‌ها روی شبیه‌ساز اندروید 11 در CI و آزمون‌های Rust/JVM اجرا می‌شوند ([AUDIT.md](AUDIT.md)).

### 🧩 ساخت از کد

پیش‌نیازها: JDK 17، Android SDK و NDK، Rust و cargo-ndk — دستورها در بخش انگلیسی «How it works» آمده‌اند. GitHub Actions در هر push فایل APK می‌سازد، آزمون‌ها را روی شبیه‌ساز اندروید 11 اجرا می‌کند و برای برچسب‌های `v*` یک Release منتشر می‌کند. ترجمهٔ پیام‌های هسته: [core/i18n/README.md](core/i18n/README.md).

### 🙏 اعتبار و مجوز

* ابزار اصلی: **[pdf-knife](https://github.com/zeromoul/pdf-knife) ساختهٔ molin** — مجوز MIT © 2026 molin؛ با اجازهٔ نویسنده.
* نسخهٔ اندروید: **اهورا ([@Ahuracode](https://github.com/Ahuracode))** · موتور PDF: [lopdf](https://github.com/J-F-Liu/lopdf).
* مجوز MIT — [LICENSE](LICENSE). تاریخچهٔ تغییرات: [CHANGELOG.md](CHANGELOG.md) · راهنمای کامل: [docs/GUIDE_FA.md](docs/GUIDE_FA.md).

</div>
