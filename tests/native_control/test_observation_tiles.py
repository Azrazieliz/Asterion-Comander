"""Freshness, exact tile coverage and revocation without device capture."""
from pathlib import Path
import os
import shutil
import subprocess
import pytest

ROOT = Path(__file__).resolve().parents[2]


def test_tiled_observation_transport(tmp_path):
    java = os.environ.get("JAVA") or shutil.which("java")
    jar = os.environ.get("CONTROL_JSON_JAR")
    if not java or not jar:
        pytest.skip("Java compiler module and JSON jar required")
    compiler = [shutil.which("javac")] if shutil.which("javac") else [java, "-m", "jdk.compiler/com.sun.tools.javac.Main"]
    subprocess.run(compiler + ["-encoding", "UTF-8", "-cp", jar, "-d", str(tmp_path),
        str(ROOT / "android/app/src/main/java/com/asterion/control/NativeObservationTransport.java"),
        str(Path(__file__).with_name("NativeObservationTilesTest.java"))], check=True, capture_output=True, text=True, timeout=60)
    result = subprocess.run([java, "-cp", str(tmp_path)+os.pathsep+jar,
        "com.asterion.control.NativeObservationTilesTest"], check=True, capture_output=True, text=True, timeout=60)
    assert "Native tiled observation transport assertions passed" in result.stdout
