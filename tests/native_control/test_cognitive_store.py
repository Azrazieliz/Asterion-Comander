"""Run actual Java cognition lifecycle with a real org.json implementation."""
from pathlib import Path
import os
import shutil
import subprocess
import pytest

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / "android/app/src/main/java/com/asterion/control"


def test_encrypted_cognition_grounding_deletion_recovery_and_affect(tmp_path):
    javac = os.environ.get("JAVAC") or shutil.which("javac")
    java = os.environ.get("JAVA") or shutil.which("java")
    jar = os.environ.get("CONTROL_JSON_JAR")
    if not javac or not java or not jar or not Path(jar).is_file():
        pytest.skip("JDK and CONTROL_JSON_JAR (real org.json runtime) required")
    subprocess.run([javac, "-encoding", "UTF-8", "-cp", jar, "-d", str(tmp_path),
                    str(SRC / "ControlCognitiveStore.java"), str(SRC / "ControlAcceptedMechanisms.java"), str(SRC / "ControlAffect.java"),
                    str(SRC / "ControlCognitiveResult.java"), str(SRC / "ControlCognitivePresentation.java"),
                    str(ROOT / "tests/native_control/ControlCognitiveStoreTest.java")],
                   check=True, capture_output=True, text=True, timeout=60)
    result = subprocess.run([java, "-cp", str(tmp_path) + os.pathsep + jar,
                             "com.asterion.control.ControlCognitiveStoreTest"],
                            check=True, capture_output=True, text=True, timeout=60)
    assert "cognitive memory/world/affect behavior assertions passed" in result.stdout
