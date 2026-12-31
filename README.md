# 🔪 PDF Knife for Android

**Full Android port of [zeromoul/pdf-knife](https://github.com/zeromoul/pdf-knife) — the PDF Swiss army knife.**

[![Android](https://github.com/Ahuracode/pdf-knife-android/actions/workflows/android.yml/badge.svg)](https://github.com/Ahuracode/pdf-knife-android/actions/workflows/android.yml)
**⬇️ Download the APK: [Releases](https://github.com/Ahuracode/pdf-knife-android/releases/latest)**

[English](#english) · [فارسی](#فارسی)

---

## English

PDF Knife is a precise PDF surgery tool: smart watermark removal, sanitizing, structure analysis,
content-stream editing, page operations and more. This app runs the **original Rust code of
pdf-knife unchanged** on your phone and gives every command a native Material 3 form.

### Credit

* Original tool: **[pdf-knife](https://github.com/zeromoul/pdf-knife) by molin** — MIT License © 2026 molin.
  Ported with the author's permission.
* Android port: **Ahura ([@Ahuracode](https://github.com/Ahuracode))**.
* PDF engine: [lopdf](https://github.com/J-F-Liu/lopdf).

### Nothing left out

All **27 commands**, all **166 command options** and the global `--password` option are available —
see **[FEATURES.md](FEATURES.md)** for the full CLI-option → Android-control checklist.
Completeness is enforced by a test: CI fails if any clap argument of the original is missing from the app.

| Group | Commands |
|---|---|
| Smart one-click | `remove-watermark` (all 8 detectors `--annot --text --curve --path --trace --form --image --pattern`, `--opacity-threshold`, `--keyword`, `--dry-run`, `--stream-search`, `--search-resource-streams`, `--res-del`, `--res-skip`, page selection), `sanitize` (all 7 switches), `analyze` |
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
* UI in English and Persian (RTL). Android 7.0+ (API 24), arm64-v8a / armeabi-v7a / x86_64.

> Reports printed by the core (e.g. `analyze`, `doc-info`) keep the original tool's wording (Chinese),
> exactly as the CLI prints them.

### How it works

```
core/            original pdf-knife (vendored, MIT © molin) + tiny lib refactor, see core/UPSTREAM.md
android-bridge/  Rust cdylib (JNI): run(args[], logPath) → original clap parser, stdout/stderr captured
spec/            single source of truth for the UI → generates ToolSpecs.kt, strings (en/fa), FEATURES.md
app/             Kotlin + Jetpack Compose + Material 3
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
cargo test --workspace -- --nocapture   # CLI coverage + bridge smoke tests
```

After editing `spec/spec.py` run `python3 spec/generate.py`. CI (`.github/workflows/android.yml`)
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
این برنامه **کد اصلی Rust ابزار pdf-knife را بدون تغییر** روی گوشی اجرا می‌کند و برای هر فرمان یک فرم بومی Material 3 دارد.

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

> گزارش‌هایی که هسته تولید می‌کند (مثل `analyze`) همان متن ابزار اصلی (چینی) را دارند، دقیقاً مثل خروجی خط فرمان.

### ساخت

پیش‌نیازها: JDK 17، Android SDK و NDK، Rust و cargo-ndk. دستورها در بخش انگلیسی «Build» آمده‌اند.
GitHub Actions در هر push فایل APK می‌سازد و برای برچسب‌های `v*` یک Release منتشر می‌کند.

### مجوز

MIT — فایل [LICENSE](LICENSE). حق نشر اصلی © 2026 molin (در `core/LICENSE` حفظ شده)؛ نسخه اندروید © 2026 اهورا (Ahuracode).

</div>
