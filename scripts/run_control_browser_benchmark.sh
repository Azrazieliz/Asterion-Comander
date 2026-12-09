#!/usr/bin/env bash
# Called only by the explicit no-release emulator benchmark workflow.
set -euo pipefail
output=evidence/browser-public-benchmark
mkdir -p "$output"
receipt="$output/control-browser-turtlecute.json"
runner=com.asterion.control.test/com.asterion.control.BrowserPublicBenchmarkProbe
{
  printf 'repository_head=%s\n' "$(git rev-parse HEAD)"
  printf 'app_variant=isolated_debug\n'
  printf 'requested_url=https://adblock.turtlecute.org/\n'
  printf 'emulator_api=%s\n' "$(adb shell getprop ro.build.version.sdk | tr -d '\r')"
  printf 'emulator_private_dns_mode=%s\n' "$(adb shell settings get global private_dns_mode | tr -d '\r')"
} > "$output/environment.txt"
adb install android/app/build/outputs/apk/debug/app-debug.apk
adb install android/app/build/outputs/apk/androidTest/debug/app-debug-androidTest.apk
set +e
timeout 400 adb shell am instrument -w -r -e isolated_public_benchmark true "$runner" \
  > "$output/instrumentation.txt" 2>&1
instrument=$?
set -e
cat "$output/instrumentation.txt"
if ! adb exec-out run-as com.asterion.control cat files/control-browser-turtlecute.json > "$receipt"; then
  rm -f "$receipt"
fi
for png in control-browser-shield-off.png control-browser-shield-on.png; do
  if ! adb exec-out run-as com.asterion.control cat "files/$png" > "$output/$png" 2>/dev/null; then
    rm -f "$output/$png"
  fi
done
if [[ -s "$receipt" ]]; then
  python scripts/analyze_control_browser_benchmark.py "$receipt"
fi
(( instrument == 0 ))
test -s "$receipt"
grep -Fx 'INSTRUMENTATION_CODE: -1' "$output/instrumentation.txt"
