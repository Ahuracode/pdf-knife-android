# Output language of the core (i18n)

The core prints Persian by default and English with `--lang en` (or `PDFKNIFE_LANG=en`).

* Messages are written in English in the source: `println!("{}", tr!("Page {} has no annotations.", n))`.
  `tr!` (crate `core/i18n-macros`) looks the text up in `fa.json` at compile time and expands to
  `if crate::i18n::is_fa() { format!("<fa>", …) } else { format!("<en>", …) }` — rustc checks the
  placeholders of both texts, and a text missing from the catalog is a compile error.
* `--help` texts (clap doc comments) are translated at run time (`core/src/i18n.rs`, `localize_command`);
  the unit test `every_help_text_is_translated` fails when one is missing.
* `fa.json` maps the exact English text to Persian. Do not translate JSON keys, numbers (ASCII digits),
  option names, PDF names/operators or placeholders.

Adding or changing a message:

```sh
python3 core/i18n/extract.py      # collect every tr!/help text → keys.json, list missing ones
python3 core/i18n/translate.py    # translate missing texts with Gemini, validate, merge into fa.json
python3 core/i18n/translate.py --check   # re-validate the whole catalog
```

`translate.py` sends the header `x-goog-api-key: $GEMINI_API_KEY_HEADER` (default `dummy`, for an
environment that injects the real key); it never reads or prints a key. Review new translations by hand.
