#!/usr/bin/env python3
"""Translate missing catalog texts (core/i18n/keys.json → core/i18n/fa.json) with Google Gemini.

    python3 core/i18n/extract.py          # refresh keys.json
    python3 core/i18n/translate.py        # translate what is missing, validate, merge

The API key is NOT handled here: requests carry the header `x-goog-api-key` with the value of
$GEMINI_API_KEY_HEADER (default "dummy", for an environment that injects the real key on the
wire). Every translation is checked programmatically (placeholders in the same order, `{{ }}`
escapes, line breaks, leading/trailing whitespace, option names, PDF names, emoji); a text that
fails is re-requested on its own, and is left out (reported) if it still fails.
"""
import json, os, re, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
MODEL = os.environ.get('GEMINI_MODEL', 'gemini-3.5-flash-lite')
URL = f'https://generativelanguage.googleapis.com/v1beta/models/{MODEL}:generateContent'
KEY_HEADER = os.environ.get('GEMINI_API_KEY_HEADER', 'dummy')
BATCH = 30

GLOSSARY = """annotation=حاشیه‌نویسی, bookmark=نشانک, outline (bookmark tree)=فهرست نشانک‌ها, page=صفحه,
watermark=واترمارک, operator=عملگر, operand=عملوند, content stream=جریان محتوا, stream=جریان,
resource=منبع, object=شیء, font=قلم, glyph=نویسه, image=تصویر, form (AcroForm)=فرم, field=فیلد,
signature=امضا, metadata=فراداده, dictionary (PDF)=دیکشنری, encryption=رمزگذاری, password=گذرواژه,
permissions=مجوزها, opacity=شفافیت, transparent=شفاف, rotation=چرخش,
input=ورودی, output=خروجی, file=فایل, path=مسیر, range=بازه, index=اندیس, offset=آفست,
byte(s)=بایت, heading=سرفصل, chapter=فصل, section=بخش, text run=قطعهٔ متن, block=بلوک,
candidate=مورد, pass=دور, dry run / preview=پیش‌نمایش, rolled back=برگشت‌خورده,
verification=راستی‌آزمایی, body (main text)=متن اصلی, Smart Auto Remove=حذف خودکار هوشمند,
report=گزارش, analysis=تحلیل, error=خطا, default=پیش‌فرض, option=گزینه, argument=آرگومان,
command/subcommand=فرمان, usage=استفاده, help=راهنما"""

PROMPT = """You translate the user-facing messages of a PDF command-line tool (pdf-knife) from English
into Persian (Farsi) for Iranian users. Rules:
- Terse, natural, technical Persian; standard Persian punctuation (، ؛ ؟) only where it reads
  naturally; use ZWNJ (U+200C) correctly (e.g. می‌شود، صفحه‌ها). Persian digits are NOT used:
  keep every number exactly as written.
- Keep EXACTLY and in the same order: format placeholders such as {{}}, {{:?}}, {{:.2}}, {{:<10}},
  {{name}}, {{0}}; escaped braces {{{{ and }}}}; %s %d; every line break (\\n) and the leading and trailing
  spaces of the text; tree/box-drawing characters (├─ └─ │), emoji (✅ ❌ ⚠️ 🔍 📄 …), arrows, bullets.
- Never translate: command-line options (--pages, -o …), subcommand names, PDF names and keys
  (/Subtype, /ToUnicode, MediaBox, AcroForm, BDC, Tj, SMask, Type0 …), PDF operators, file
  names, code, JSON keys, units like pt/KB/B, "U+FFFD", "R" in object references ("{{}} {{}} R").
- Keep aligned label columns: if the English has "Label   : {{}}", write "برچسب : {{}}" (keep the colon).
- Bracketed tags like "[annotation watermark]" are translated inside the brackets.
- Use these terms consistently: {glossary}
Every text contains English words that MUST be translated (labels like Pages, Objects, Encrypted,\nContents, Action, Type, Position, Size are translated too); only the PDF key/option names themselves stay.\nNever return the English text unchanged.\nReturn ONLY a JSON object mapping each input id to its Persian translation (same ids).

Input (id → English):
{items}"""

# labels that are PDF keys/names only: may stay English
PDF_NAMES = {'BaseFont', 'CIDSystem', 'Subtype', 'XObject', 'DescendantFont', 'Encoding', 'EncodingDict',
             'BaseEncoding', 'Rect', 'URI', 'Type', 'ToUnicode', 'MediaBox', 'CropBox', 'Rotate', 'Filter',
             'ColorSpace', 'R', 'ID', 'CharRange', 'Widths', 'Differences', 'DW', 'W', 'Type0', 'SMask',
             'PDF', 'Info', 'Catalog', 'Root', 'Trailer', 'AcroForm', 'Annots'}

PH = re.compile(r'\{\{|\}\}|\{[^{}]*\}')


def placeholders(s):
    return [m.group(0) for m in PH.finditer(s)]


def check(en, fa):
    """Return a list of problems (empty = ok)."""
    p = []
    a, b = placeholders(en), placeholders(fa)
    named = all(re.match(r'\{[A-Za-z_]', x) for x in a if x not in ('{{', '}}'))
    if (sorted(a) != sorted(b)) if named else (a != b):
        p.append(f'placeholders {a} != {b}')
    for tok in ['\n', '\t', '%s', '%d']:
        if en.count(tok) != fa.count(tok):
            p.append(f'count of {tok!r} differs')
    lead = lambda s: re.match(r'[\s]*', s).group(0)
    trail = lambda s: re.search(r'[\s]*$', s).group(0)
    if lead(en) != lead(fa):
        p.append('leading whitespace differs')
    if trail(en) != trail(fa):
        p.append('trailing whitespace differs')
    for tok in set(re.findall(r'(?<![\w-])--?[a-z][a-z0-9-]*', en)):
        if tok not in fa:
            p.append(f'option {tok} missing')
    for tok in set(re.findall(r'(?<![\w/])/[A-Z][A-Za-z0-9]*', en)):
        if tok not in fa:
            p.append(f'PDF name {tok} missing')
    for ch in set(re.findall(r'[\u2500-\u257f\u2700-\u27bf\U0001F300-\U0001FAFF\u2600-\u26ff✅❌]', en)):
        if ch not in fa:
            p.append(f'symbol {ch} missing')
    words = set(re.findall(r'[A-Za-z][A-Za-z0-9]*', re.sub(r'\{[^}]*\}', '', en)))
    only_pdf_names = words <= PDF_NAMES
    if not re.search(r'[\u0600-\u06FF]', fa) and not only_pdf_names and re.search(r'[A-Za-z]{3,}', re.sub(r'\{[^}]*\}', '', en)):
        p.append('no Persian text')
    if re.search(r'[\u4e00-\u9fff]', fa):
        p.append('contains Chinese')
    return p


def gemini(items):
    prompt = PROMPT.format(glossary=GLOSSARY, items=json.dumps(items, ensure_ascii=False, indent=1))
    body = json.dumps({
        'contents': [{'role': 'user', 'parts': [{'text': prompt}]}],
        'generationConfig': {'responseMimeType': 'application/json', 'temperature': 0.2},
    })
    delay = 5
    for attempt in range(8):
        r = subprocess.run(['curl', '-sS', '-m', '180', '-X', 'POST', URL, '-H', f'x-goog-api-key: {KEY_HEADER}',
                            '-H', 'Content-Type: application/json', '-w', '\n%{http_code}', '--data-binary', '@-'],
                           input=body, capture_output=True, text=True)
        out, _, code = r.stdout.rpartition('\n')
        if code == '200':
            try:
                j = json.loads(out)
                text = ''.join(p.get('text', '') for p in j['candidates'][0]['content']['parts'] if not p.get('thought'))
                return json.loads(text)
            except Exception as e:  # malformed answer: retry
                print(f'  bad answer ({e}); retry', file=sys.stderr)
        elif code in ('429', '500', '502', '503', '504', '000'):
            print(f'  HTTP {code}; backing off {delay}s', file=sys.stderr)
        else:
            raise SystemExit(f'Gemini HTTP {code}: {out[:300]}')
        time.sleep(delay)
        delay = min(delay * 2, 120)
    raise SystemExit('Gemini: still failing after retries (rate limit?)')


def main():
    keys = json.load(open(os.path.join(HERE, 'keys.json'), encoding='utf-8'))
    path = os.path.join(HERE, 'fa.json')
    doc = json.load(open(path, encoding='utf-8'))
    cat = doc.setdefault('strings', {})
    todo = [k for k in keys if k not in cat]
    print(f'{len(todo)} text(s) to translate with {MODEL}')
    failed = {}
    for i in range(0, len(todo), BATCH):
        chunk = todo[i:i + BATCH]
        res = gemini({str(n): k for n, k in enumerate(chunk)})
        for n, en in enumerate(chunk):
            fa = res.get(str(n))
            probs = check(en, fa) if isinstance(fa, str) else ['missing in answer']
            if probs:
                failed[en] = probs
            else:
                cat[en] = fa
        print(f'  {min(i + BATCH, len(todo))}/{len(todo)}, {len(failed)} to retry', flush=True)
        save(doc, path)
        time.sleep(float(os.environ.get('GEMINI_PAUSE', '8')))
    for attempt in range(2):
        for en in list(failed):
            res = gemini({'0': en})
            fa = res.get('0')
            probs = check(en, fa) if isinstance(fa, str) else ['missing in answer']
            if probs:
                failed[en] = probs
            else:
                cat[en] = fa
                del failed[en]
        save(doc, path)
    for en, p in failed.items():
        print('FAILED', json.dumps(en, ensure_ascii=False), p)
    print(f'done: {len(cat)} in catalog, {len(failed)} failed')


def save(doc, path):
    items = sorted(doc['strings'].items())
    doc['strings'].clear()
    doc['strings'].update(items)
    with open(path, 'w', encoding='utf-8') as f:
        json.dump(doc, f, ensure_ascii=False, indent=1)
        f.write('\n')


if __name__ == '__main__':
    if len(sys.argv) > 1 and sys.argv[1] == '--check':
        doc = json.load(open(os.path.join(HERE, 'fa.json'), encoding='utf-8'))
        bad = {k: check(k, v) for k, v in doc['strings'].items() if check(k, v)}
        for k, v in bad.items():
            print(json.dumps(k, ensure_ascii=False), v)
        sys.exit(1 if bad else 0)
    main()
