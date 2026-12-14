"""Focused real-JNI development / encrypted Work / presentation integration."""
import os
from pathlib import Path
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[2]


def run_checks(directory):
    jar = os.environ["CONTROL_JSON_JAR"]
    library = os.environ["CONTROL_NATIVE_LIBRARY_DIR"]
    app = ROOT / "android/app/src/main/java/com/asterion/control"
    suite = ROOT / "tests/native_control"
    sources = [app / name for name in (
        "ControlAttentionPolicy.java", "ControlCognitiveTasks.java",
        "ControlCognitiveStore.java", "ControlAcceptedMechanisms.java", "ControlAffect.java", "ControlClaimGraph.java", "ControlNativeCognition.java",
        "NativeControlKernel.java", "ControlCognitivePresentation.java",
    )]
    sources += [suite / "ControlCognitiveTasksTest.java", suite / "ControlDevelopmentJniTest.java"]
    subprocess.run(["java", "-m", "jdk.compiler/com.sun.tools.javac.Main", "-encoding", "UTF-8",
                    "-cp", jar, "-d", str(directory), *map(str, sources)], check=True)
    subprocess.run(["java", f"-Djava.library.path={library}", "-cp", str(directory) + os.pathsep + jar,
                    "com.asterion.control.ControlDevelopmentJniTest"], check=True, timeout=180)


def test_development_jni(tmp_path):
    run_checks(tmp_path)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(prefix="control-development-jni-") as directory:
        run_checks(directory)
