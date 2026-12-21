"""Run production conversation rendering and work previews on synthetic evidence."""
import os
from pathlib import Path
import shutil
import subprocess

import pytest

from cognitive_host_sources import presentation_sources

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / "android/app/src/main/java/com/asterion/control"


def test_interaction_receipt_keeps_completion_evidence_and_retention_distinct(tmp_path):
    javac = os.environ.get("JAVAC") or shutil.which("javac")
    java = os.environ.get("JAVA") or shutil.which("java")
    jar = os.environ.get("CONTROL_JSON_JAR")
    if not javac or not java or not jar or not Path(jar).is_file():
        pytest.skip("JDK and CONTROL_JSON_JAR required")
    subprocess.run([javac, "--release", "17", "-encoding", "UTF-8", "-cp", jar, "-d", str(tmp_path),
                    *presentation_sources(tmp_path),
                    str(Path(__file__).with_name("ControlConversationPresentationTest.java"))],
                   check=True, timeout=60)
    result = subprocess.run([java, "-cp", str(tmp_path) + os.pathsep + jar,
                             "com.asterion.control.ControlConversationPresentationTest"],
                            check=True, stdout=subprocess.PIPE, text=True, timeout=60)
    assert "control_conversation_presentation_passed" in result.stdout
