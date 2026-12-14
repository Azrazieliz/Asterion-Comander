"""Exercise real encrypted incremental transactions; no Android or device use."""
from pathlib import Path
import os
import shutil
import subprocess
import pytest

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / "android/app/src/main/java/com/asterion/control"


def test_incremental_source_pages_and_recovery(tmp_path):
    java = os.environ.get("JAVA") or shutil.which("java")
    javac = os.environ.get("JAVAC") or shutil.which("javac")
    jar = os.environ.get("CONTROL_JSON_JAR") or os.environ.get("ASTERION_JSON_JAR")
    if not java or not jar or not Path(jar).is_file():
        pytest.skip("JDK compiler module and real org.json jar required")
    compiler = [javac] if javac else [java, "-m", "jdk.compiler/com.sun.tools.javac.Main"]
    subprocess.run(compiler + ["-encoding", "UTF-8", "-cp", jar, "-d", str(tmp_path),
        str(SRC / "ControlCognitiveStore.java"), str(SRC / "ControlAcceptedMechanisms.java"), str(SRC / "ControlAffect.java"),
        str(Path(__file__).with_name("ControlCognitiveIncrementalStoreTest.java"))],
        check=True, capture_output=True, text=True, timeout=60)
    observed = subprocess.run([java, "-cp", str(tmp_path) + os.pathsep + jar,
        "com.asterion.control.ControlCognitiveIncrementalStoreTest", str(tmp_path / "store")],
        check=True, capture_output=True, text=True, timeout=60)
    assert "incremental encrypted source persistence assertions passed" in observed.stdout
