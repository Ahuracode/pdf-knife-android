# Changelog

## 0.3.1 (2027-01-01)

### English

* **Right-to-left text in logical order (core fix F6).** PDF text painted in visual order (typical for OCR'd
  scans and many Persian/Arabic producers) is converted to logical reading order:
  * text fragments on the same baseline are merged into one line, right to left for right-to-left lines
    (positions now use the text matrix, CTM, font widths `/W` `/DW` `/Widths`, `Tc` `Tw` `Tz` and `TJ` kerning);
  * right-to-left runs are reversed, digits and Latin runs stay left-to-right (`12:30`, `25%`, `PDF 2`),
    combining marks stay on their letter, ligature glyphs keep their mapped order;
  * mirrored brackets `() [] {} «» ‹›` are corrected when the ToUnicode map gives glyph shapes;
  * Arabic presentation forms (U+FB50–U+FDFF, U+FE70–U+FEFE) are normalized to base letters (NFKC on those
    ranges); fragments already stored in logical order are recognized from their positional forms;
  * used by `text-info` (one line per text line, `[RTL]` marker, effective font size), `inspect --text`,
    `analyze`, `auto-outline --detect-headings` and the text features / keywords of `auto-clean`.
* **Unmapped glyphs:** shown as U+FFFD and counted (`[unmapped: N glyph(s)]` plus a per-font reason) instead of `?`.
  Codes missing from `/ToUnicode` are looked up in an embedded TrueType font (`cmap` inverted, `post` glyph names,
  `/CIDToGIDMap`) and in `/Encoding /Differences` glyph names (`uniXXXX`, `uXXXX`, common names).
* **English instead of Chinese (F5):** every message, report and `--help` text of the core is English (the
  upstream tool printed Chinese). The app UI is unchanged (Persian / English). `auto-outline` default title prefix
  is `Page` ("Page 1"; the old `第` prefix still gives "第 1 页"). Persian watermark keywords (`واترمارک`,
  `پیش‌نویس`, `محرمانه`) and the Persian TOC heading `فهرست` are recognized.
* **App:** report views (result card, full output, logs) isolate Persian text with Unicode FSI/PDI and use
  per-line text direction, so Persian page text is laid out right to left inside left-to-right reports.
* Tests: Persian fixture (`persian.pdf`, generated in `android-bridge/tests/common`), `persian_rtl.rs`,
  unit tests for the reordering and font fallbacks, 3 new functional cases (160), a no-Chinese-output check on
  every functional case and every `--help`, JVM `BidiTextTest`, instrumented `PersianRtlTest.persianPdfTextIsLogical`.
  Upstream parity now compares exit status and produced files (output text is English now).

Not fixable: glyphs of fonts that carry no Unicode information at all (no ToUnicode, no usable glyph names,
CFF/Type1 programs without a Unicode cmap) — they are reported as unmapped; recognizing them would need OCR.

### فارسی

* **متن راست‌به‌چپ به ترتیب درست:** متنی که در PDF به ترتیب دیداری ذخیره شده (مثل لایه متنی OCR در صفحه‌های اسکن‌شده)
  اکنون به ترتیب منطقی خوانده می‌شود: قطعه‌های یک سطر ادغام و از راست به چپ چیده می‌شوند، اعداد و کلمات لاتین
  چپ‌به‌راست می‌مانند، پرانتزها اصلاح می‌شوند و شکل‌های نمایشی عربی به حروف پایه تبدیل می‌شوند
  (ة در فارسی همان ة می‌ماند). «تحلیل ساختار»، «اطلاعات متن»، «بازرسی»، «ساخت نشانک» و «حذف خودکار هوشمند» از این متن استفاده می‌کنند.
* **نویسه‌های بدون نگاشت:** به‌جای «?» با � نمایش داده و شمارش می‌شوند (`[unmapped: N]`) و علت هر فونت گفته می‌شود؛
  در صورت امکان از فونت TrueType جاسازی‌شده و نام گلیف‌ها بازیابی می‌شوند.
* **پایان خروجی چینی:** همه پیام‌ها و راهنمای `--help` هسته انگلیسی است؛ رابط برنامه فارسی/انگلیسی می‌ماند.
  پیشوند پیش‌فرض نشانک‌ها «Page» است.
* **نمایش:** در نمای گزارش‌ها متن فارسی با FSI/PDI جدا می‌شود تا درون گزارش انگلیسی از راست به چپ نمایش داده شود.
* این نسخه روی گوشی واقعی آزموده نشده است؛ آزمون‌ها روی شبیه‌ساز CI و آزمون‌های Rust/JVM اجرا می‌شوند.

## 0.3.0

Smart Auto Remove (حذف خودکار هوشمند) — see README.

## 0.2.0

Persian guide, advanced logs, functional audit, core fixes F1–F4 — see AUDIT.md.
