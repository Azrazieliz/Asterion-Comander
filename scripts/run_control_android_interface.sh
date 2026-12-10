#!/usr/bin/env bash
# The emulator action launches each configured script line as its own shell.
# Keep the mode switch and its exact instrumentation exit gates in one file.
set -euo pipefail
if [[ "${RUN_PUBLIC_BROWSER_BENCHMARK:-false}" == "true" ]]; then
  exec bash scripts/run_control_browser_benchmark.sh
fi
mkdir -p evidence
adb install android/app/build/outputs/apk/debug/app-debug.apk
adb install android/app/build/outputs/apk/androidTest/debug/app-debug-androidTest.apk
adb shell am instrument -w -r com.asterion.control.test/com.asterion.control.AssistantInterfaceProbe > evidence/native-interface.txt
cat evidence/native-interface.txt
grep -Fx 'INSTRUMENTATION_RESULT: stream=native_interface_passed' evidence/native-interface.txt
grep -Fx 'INSTRUMENTATION_CODE: -1' evidence/native-interface.txt
