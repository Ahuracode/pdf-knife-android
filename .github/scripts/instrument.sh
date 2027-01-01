#!/usr/bin/env bash
# Install the debug APK + its instrumented-test APK on the running emulator and run every
# androidTest (AppUiTest, AutoUiTest, PersianRtlTest, ScreenshotTest). Fails unless the runner reports "OK (N tests)".
set -u
mkdir -p emulator-results
adb wait-for-device
adb shell settings put global window_animation_scale 0
adb shell settings put global transition_animation_scale 0
adb shell settings put global animator_duration_scale 0
adb install -r -t apk/app-debug.apk || exit 1
adb install -r -t apk/app-debug-androidTest.apk || exit 1
adb logcat -c || true
adb shell am instrument -w -r com.ahuracode.pdfknife.test/androidx.test.runner.AndroidJUnitRunner \
  > emulator-results/instrument-raw.txt 2>&1
adb logcat -d > emulator-results/logcat.txt 2>&1 || true
# README screenshots written by ScreenshotTest (debuggable APK → run-as can read its files)
mkdir -p emulator-results/screenshots
for f in $(adb shell run-as com.ahuracode.pdfknife ls files/screenshots 2>/dev/null | tr -d '\r'); do
  adb exec-out run-as com.ahuracode.pdfknife cat "files/screenshots/$f" > "emulator-results/screenshots/$f"
done
ls -la emulator-results/screenshots || true
python3 - <<'PY'
import re
raw = open("emulator-results/instrument-raw.txt", encoding="utf-8", errors="replace").read()
tests, cur = [], {}
for line in raw.splitlines():
    m = re.match(r"INSTRUMENTATION_STATUS: (class|test)=(.*)", line)
    if m:
        cur[m.group(1)] = m.group(2)
    m = re.match(r"INSTRUMENTATION_STATUS_CODE: (-?\d+)", line)
    if m and "test" in cur:
        code = int(m.group(1))
        if code != 1:  # 1 = started
            tests.append((cur.get("class", "").split(".")[-1], cur["test"], {0: "PASS", -2: "FAIL", -1: "ERROR", -3: "IGNORED", -4: "ASSUMPTION"}.get(code, str(code))))
        cur = {k: v for k, v in cur.items() if k == "class"} if code == 1 else {}
lines = ["| Test class | Test | Result |", "|---|---|---|"] + [f"| {c} | {t} | {r} |" for c, t, r in tests]
open("emulator-results/summary.md", "w").write("\n".join(lines) + "\n")
print("\n".join(lines))
PY
cat emulator-results/instrument-raw.txt | grep -E "^(OK|FAILURES|Tests run|INSTRUMENTATION_RESULT|INSTRUMENTATION_CODE)" || true
if grep -q "FAILURES!!!" emulator-results/instrument-raw.txt || ! grep -qE "^OK \([0-9]+ tests?\)" emulator-results/instrument-raw.txt; then
  echo "::error::instrumented tests failed"
  grep -A 30 "INSTRUMENTATION_STATUS: stack=" emulator-results/instrument-raw.txt | head -200
  exit 1
fi
