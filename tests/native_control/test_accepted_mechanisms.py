"""Compile the actual acceptance transaction logic with an isolated test authority."""
from pathlib import Path
import shutil
import subprocess

import pytest

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / "android/app/src/main/java/com/asterion/control"


def test_accepted_mechanism_authority(tmp_path):
    javac, java = shutil.which("javac"), shutil.which("java")
    if not javac or not java:
        pytest.skip("standalone JDK required")
    subprocess.run([javac, "-encoding", "UTF-8", "-d", str(tmp_path),
                    str(SRC / "ControlAcceptedMechanisms.java"),
                    str(Path(__file__).with_name("ControlAcceptedMechanismsTest.java"))], check=True)
    subprocess.run([java, "-cp", str(tmp_path), "com.asterion.control.ControlAcceptedMechanismsTest"], check=True)
