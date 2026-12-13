"""Focused JVM development checks for the exact public Nexus contract."""
import os
from pathlib import Path
import subprocess


def test_scoped_nexus_contract(tmp_path):
    root = Path(__file__).resolve().parents[2]
    jar = os.environ.get("CONTROL_JSON_JAR")
    if not jar:
        import pytest
        pytest.skip("Set CONTROL_JSON_JAR to an org.json host dependency")
    sources = [
        root / "android/app/src/main/java/com/asterion/control/NexusLibraryProtocol.java",
        root / "tests/native_control/NexusLibraryProtocolTest.java",
    ]
    subprocess.run(
        ["java", "-m", "jdk.compiler/com.sun.tools.javac.Main", "-encoding", "UTF-8",
         "-cp", jar, "-d", str(tmp_path), *map(str, sources)], check=True
    )
    subprocess.run(
        ["java", "-cp", str(tmp_path) + os.pathsep + jar,
         "com.asterion.control.NexusLibraryProtocolTest"], check=True
    )
