#!/usr/bin/env bash
# Keep the requested Gradle tasks, pinned dependencies and repositories.
# Retry only explicit Maven Central HTTP throttling; report all other failures.
set -u
set -o pipefail
delay="${GRADLE_MAVEN_RETRY_SECONDS:-30}"
if [[ ! "$delay" =~ ^([0-9]|[1-5][0-9]|60)$ ]]; then
  echo "Invalid Gradle Maven retry delay" >&2
  exit 2
fi
log="$(mktemp)" || exit 1
trap 'rm -f "$log"' EXIT
for attempt in 1 2 3; do
  if gradle --no-daemon --console=plain "$@" 2>&1 | tee "$log"; then
    exit 0
  else
    result=("${PIPESTATUS[@]}")
    if [[ "${result[1]}" != 0 ]]; then exit 1; fi
    code="${result[0]}"
  fi
  if ! grep -Eiq 'Could not (GET|HEAD).*https://repo\.maven\.apache\.org/(maven2/)[^ ]+.*(429|Too Many Requests)' "$log"; then
    exit "$code"
  fi
  if [ "$attempt" -eq 3 ]; then
    echo "Maven Central dependency rate limit persisted after three attempts" >&2
    exit "$code"
  fi
  sleep "$((attempt * delay))" || exit 1
done
