#!/usr/bin/env python3
"""Collect every English text of the core that needs a Persian translation.

Sources: the first literal of every `tr!(…)` in core/src, literals passed to `i18n::t("…")`
in core/src and android-bridge/src, and all clap help texts (dumped by the
`i18n::tests::dump_help_texts` test). Writes core/i18n/keys.json and prints the texts that
are missing from core/i18n/fa.json (exit code 1 when any is missing, with --check)."""
import json, os, re, subprocess, sys, tempfile
HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, HERE)
from rustlit import find_calls

def rust_files(d):
    for dp, _, fs in os.walk(d):
        for f in fs:
            if f.endswith('.rs'):
                yield os.path.join(dp, f)

def main():
    keys = set()
    for f in list(rust_files(os.path.join(ROOT, 'core', 'src'))) + list(rust_files(os.path.join(ROOT, 'android-bridge', 'src'))):
        src = open(f, encoding='utf-8').read()
        for k in find_calls(src, ('tr!(', 'i18n::t(')):
            keys.add(k)
    with tempfile.NamedTemporaryFile(suffix='.json', delete=False) as tf:
        dump = tf.name
    env = dict(os.environ, PDFKNIFE_I18N_DUMP=dump, PDFKNIFE_I18N_MISSING_OK='1')
    subprocess.run(['cargo', 'test', '-q', '-p', 'pdf-knife', '--lib', 'dump_help_texts'], cwd=ROOT, env=env, check=True,
                   stdout=subprocess.DEVNULL)
    keys.update(json.load(open(dump, encoding='utf-8')))
    os.unlink(dump)
    keys = sorted(k for k in keys if k.strip())
    json.dump(keys, open(os.path.join(HERE, 'keys.json'), 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
    cat = json.load(open(os.path.join(HERE, 'fa.json'), encoding='utf-8'))['strings']
    missing = [k for k in keys if k not in cat]
    unused = [k for k in cat if k not in keys]
    print(f'{len(keys)} texts, {len(missing)} missing, {len(unused)} unused in fa.json')
    for k in missing:
        print('MISSING', json.dumps(k, ensure_ascii=False))
    if '--check' in sys.argv and missing:
        sys.exit(1)

if __name__ == '__main__':
    main()
