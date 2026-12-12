"""Exercise the language summary used on work cards and the result sheet."""
import os
from pathlib import Path
import shutil
import subprocess

import pytest

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / "android/app/src/main/java/com/asterion/control"


def test_language_work_preview_separates_receipts_from_qualification(tmp_path):
    javac = os.environ.get("JAVAC") or shutil.which("javac")
    java = os.environ.get("JAVA") or shutil.which("java")
    jar = os.environ.get("CONTROL_JSON_JAR")
    if not javac or not java or not jar or not Path(jar).is_file():
        pytest.skip("JDK and CONTROL_JSON_JAR required")
    subprocess.run([javac, "--release", "17", "-encoding", "UTF-8", "-cp", jar, "-d", str(tmp_path),
                    str(SRC / "ControlLanguageWorkPreview.java"),
                    str(Path(__file__).with_name("ControlLanguageWorkPreviewTest.java"))],
                   check=True, timeout=60)
    result = subprocess.run([java, "-cp", str(tmp_path) + os.pathsep + jar,
                             "com.asterion.control.ControlLanguageWorkPreviewTest"],
                            check=True, stdout=subprocess.PIPE, text=True, timeout=60)
    assert "language work preview fixtures passed" in result.stdout
