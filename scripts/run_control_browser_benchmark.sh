#!/usr/bin/env bash
# Called only by the explicit no-release emulator benchmark workflow.
set -euo pipefail
output=evidence/browser-public-benchmark
mkdir -p "$output"
receipt="$output/control-browser-turtlecute.json"
runner=com.asterion.control.test/com.asterion.control.BrowserPublicBenchmarkProbe
apk=android/app/build/outputs/apk/androidTest/debug/app-debug-androidTest.apk
sdk="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-/usr/local/lib/android/sdk}}"
aapt="$(find "$sdk/build-tools" -type f -name aapt -print | sort -V | tail -n 1)"
test -x "$aapt"
"$aapt" dump xmltree "$apk" AndroidManifest.xml > "$output/test-apk-manifest.txt"
python - "$output/test-apk-manifest.txt" <<'PY'
import re, sys
from pathlib import Path
manifest = Path(sys.argv[1]).read_text()
root = re.search(r'^\s*A: package="([^"]+)"', manifest, re.M)
assert root and root[1] == 'com.asterion.control.test', 'Unexpected Android test APK id'
entries = []
for block in re.split(r'^\s*E: ', manifest, flags=re.M)[1:]:
    if block.startswith('instrumentation '):
        entries.append(dict(re.findall(r'^\s*A: android:(\w+)\([^\n=]+\)="([^"]*)"', block, re.M)))
assert any(entry.get('name') == 'com.asterion.control.BrowserPublicBenchmarkProbe' and
           entry.get('targetPackage') == 'com.asterion.control' and
           entry.get('targetProcesses') == 'com.asterion.control:asterion_browser' for entry in entries), (
    'Benchmark runner and exact browser process missing from compiled Android test manifest', entries)
PY
{
  printf 'repository_head=%s\n' "$(git rev-parse HEAD)"
  printf 'app_variant=isolated_debug\n'
  printf 'requested_url=https://adblock.turtlecute.org/\n'
  printf 'emulator_api=%s\n' "$(adb shell getprop ro.build.version.sdk | tr -d '\r')"
  printf 'emulator_private_dns_mode=%s\n' "$(adb shell settings get global private_dns_mode | tr -d '\r')"
} > "$output/environment.txt"
adb install android/app/build/outputs/apk/debug/app-debug.apk
adb install "$apk"
adb shell pm list instrumentation | tr -d '\r' > "$output/installed-instrumentation.txt"
grep -Fx "instrumentation:$runner (target=com.asterion.control)" "$output/installed-instrumentation.txt"
set +e
timeout 400 adb shell am instrument -w -r -e isolated_public_benchmark true -e extended_sites true "$runner" \
  > "$output/instrumentation.txt" 2>&1
instrument=$?
set -e
cat "$output/instrumentation.txt"
# `adb exec-out` can surface remote cat failures as bytes, not exit status.
# Retain a receipt only after an exit-status-preserving shell read and schema check.
if adb shell -T run-as com.asterion.control cat files/control-browser-turtlecute.json \
    > "$receipt.tmp" 2> "$output/receipt-retrieval.txt"; then
  if python - "$receipt.tmp" <<'PY' >> "$output/receipt-retrieval.txt" 2>&1
import json, sys
from pathlib import Path
receipt = json.loads(Path(sys.argv[1]).read_bytes())
assert isinstance(receipt, dict) and receipt.get('schema') == 1, 'Invalid benchmark receipt schema'
assert receipt.get('url') == 'https://adblock.turtlecute.org/', 'Wrong benchmark receipt URL'
assert receipt.get('engine') == 'Asterion Control BrowserActivity', 'Wrong benchmark engine'
assert receipt.get('target_process') == 'com.asterion.control:asterion_browser', 'Wrong benchmark process'
assert isinstance(receipt.get('status'), str), 'Benchmark outcome absent'
PY
  then
    mv "$receipt.tmp" "$receipt"
  fi
fi
rm -f "$receipt.tmp"
if [[ -s "$receipt" ]]; then
  for png in control-browser-shield-off.png control-browser-shield-on.png; do
    if ! adb shell -T run-as com.asterion.control cat "files/$png" > "$output/$png" 2>/dev/null; then
      rm -f "$output/$png"
    fi
  done
  python - "$receipt" <<'PY'
import json, sys
from pathlib import Path
p = Path(sys.argv[1])
receipt = json.loads(p.read_bytes())
print('Public browser benchmark:', receipt.get('status'))
for key in ('shield_off', 'shield_on'):
    side = receipt.get(key) or {}
    site = side.get('site') or {}
    filters = side.get('filters_at_end') or {}
    tab = side.get('tab') or {}
    print(key, json.dumps({
        'status': side.get('status'),
        'site_version': site.get('version'),
        'metrics': site.get('metrics'),
        'cosmetic': site.get('cosmetic'),
        'scripts': site.get('scripts'),
        'hosts': [{k: group[k] for k in ('label', 'blocked', 'not_blocked', 'unknown')} for group in site.get('categories', [])],
        'intercepted_requests': tab.get('intercepted_requests'),
        'main_frame_failure': tab.get('main_frame_failure'),
        'full_subscriptions': filters.get('subscriptions_loaded'),
        'filters_sha256': filters.get('sha256'),
        'filter_update_error': filters.get('update_error'),
    }, ensure_ascii=True))
PY
  python scripts/analyze_control_browser_benchmark.py "$receipt"
  python - "$receipt" <<'PY'
import json,sys
d=json.load(open(sys.argv[1]))
for site in d.get('independent_public_sites',[]):
    print("INDEPENDENT",site.get('name'),json.dumps(site,ensure_ascii=True))
PY
  for site in adblock-tester can-you-block-it-banners can-you-block-it-popunder; do
    for side in off on; do
      png="independent-$site-$side.png"
      if ! adb shell -T run-as com.asterion.control cat "files/$png" > "$output/$png" 2>/dev/null; then
        rm -f "$output/$png"
      fi
    done
  done
else
  echo 'No valid Android Control benchmark receipt; see instrumentation and receipt-retrieval logs.' >&2
fi
(( instrument == 0 ))
test -s "$receipt"
grep -Fx 'INSTRUMENTATION_CODE: -1' "$output/instrumentation.txt"
