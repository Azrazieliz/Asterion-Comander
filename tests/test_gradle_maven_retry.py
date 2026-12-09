"""Exercise the actual retry wrapper; never invoke real Gradle or a network."""
import os
from pathlib import Path
import shutil
import subprocess

import pytest

SCRIPT=Path(__file__).resolve().parents[1]/"scripts"/"run_gradle_with_maven_retry.sh"


@pytest.mark.parametrize(("scenario","expected","attempts"),[
    ("transient-central",0,2),
    ("persistent-central",42,3),
    ("compiler",42,1),
    ("another-server",42,1),
])
def test_retry_preserves_tasks_and_never_treats_other_failures_as_throttle(tmp_path,scenario,expected,attempts):
    bash=shutil.which("bash")
    if os.name!="posix" or not bash:pytest.skip("POSIX CI wrapper test")
    stub=tmp_path/"gradle"
    stub.write_text("""#!/bin/sh
echo "$*" >> "$CALLS"
count=$(wc -l < "$CALLS")
if [ "$MODE" = transient-central ] && [ "$count" -gt 1 ]; then exit 0; fi
case "$MODE" in
  *central) echo "Could not GET 'https://repo.maven.apache.org/maven2/org/example/1.0/example.pom'. Received status code 429 from server: Too Many Requests";;
  compiler) echo "error: cannot find symbol";;
  another-server) echo "Could not GET 'https://example.invalid/build'. Received status code 429 from server: Too Many Requests";;
esac
exit 42
""")
    stub.chmod(0o755)
    calls=tmp_path/"calls.txt"
    result=subprocess.run([bash,str(SCRIPT),":app:assembleDebug",":app:assembleDebugAndroidTest"],
        env={**os.environ,"PATH":str(tmp_path)+os.pathsep+os.environ.get("PATH",""),
             "MODE":scenario,"CALLS":str(calls),"GRADLE_MAVEN_RETRY_SECONDS":"0"},
        capture_output=True,text=True,timeout=10)
    assert result.returncode==expected
    assert calls.read_text().splitlines()==[
        "--no-daemon --console=plain :app:assembleDebug :app:assembleDebugAndroidTest"]*attempts
    if scenario=="persistent-central":
        assert "persisted after three attempts" in result.stderr
