"""Host adapter + real durable worker routing, with synthetic native slices."""
import os
from pathlib import Path
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[2]


def run_checks(directory):
    jar = os.environ["CONTROL_JSON_JAR"]
    app = ROOT / "android/app/src/main/java/com/asterion/control"
    tests = ROOT / "tests/native_control"
    sources = [app / name for name in (
        "ControlAttentionPolicy.java", "ControlCognitiveTasks.java",
        "ControlCognitiveStore.java", "ControlAcceptedMechanisms.java", "ControlAffect.java", "ControlClaimGraph.java", "ControlNativeCognition.java",
    )]
    sources += [tests / "ControlCognitiveTasksTest.java", tests / "ControlNewContinuationRoutingTest.java"]
    subprocess.run(["java", "-m", "jdk.compiler/com.sun.tools.javac.Main", "-encoding", "UTF-8",
                    "-cp", jar, "-d", str(directory), *map(str, sources)], check=True)
    subprocess.run(["java", "-cp", str(directory) + os.pathsep + jar,
                    "com.asterion.control.ControlNewContinuationRoutingTest"], check=True, timeout=60)


def test_new_native_continuation_routing(tmp_path):
    run_checks(tmp_path)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(prefix="control-native-routing-") as directory:
        run_checks(directory)
