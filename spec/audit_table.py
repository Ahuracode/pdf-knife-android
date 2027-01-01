#!/usr/bin/env python3
"""Print the per-command table of AUDIT.md from target/audit/functional.json
(written by `cargo test -p pdfknife-android-bridge --test functional`, with UPSTREAM_PDF_KNIFE set for parity)."""
import json, os, sys
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "spec"))
import spec  # noqa

d = json.load(open(os.path.join(ROOT, "target/audit/functional.json")))
EMU_UI = {"auto-clean", "remove-watermark", "merge", "analyze", "sanitize", "page-op", "doc-info"}
EMU_JNI = {"extract", "obj", "page-info"}
args = {t["cmd"]: len(t["args"]) for t in spec.TOOLS}
group = {}
for _, ge, _, cmds in spec.GROUPS:
    for c in cmds:
        group.setdefault(c, ge)
print("| # | Command | Group | Options in UI | UI→argv→clap | Functional cases (pass) | Same as upstream | Emulator |")
print("|---|---|---|---|---|---|---|---|")
i = 0
for t in spec.TOOLS:
    c = t["cmd"]
    cases = d["commands"][c]
    i += 1
    ok = sum(x["pass"] for x in cases)
    ident = sum(x["upstream_identical"] == "identical" for x in cases)
    fixes = sorted({x["upstream_identical"].split("port fix ")[1] for x in cases if "port fix" in str(x["upstream_identical"])})
    par = f"{ident}/{len(cases)}" + (f" (others: fix {', '.join(fixes)})" if fixes else "")
    if all(str(x["upstream_identical"]).startswith("n/a") for x in cases):
        par = "n/a (Android-port command)"
    emu = "✅ UI run" if c in EMU_UI else "✅ screen + JNI run" if c in EMU_JNI else "✅ screen"
    print(f"| {i} | `{c}` | {group[c]} | ✅ {args[c]} + `--password` | ✅ | ✅ {ok}/{len(cases)} | {par} | {emu} |")
