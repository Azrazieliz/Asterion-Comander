"""Run actual Java candidate-revision policy against exact evidence fixtures."""
import os
from pathlib import Path
import subprocess
import pytest
from test_elysium_character import SRC


def test_exact_candidate_revision_policy(tmp_path):
    home = os.environ.get("ASTERION_JAVA_HOME")
    jar = os.environ.get("ASTERION_JSON_JAR")
    if not home or not jar:
        pytest.skip("Set ASTERION_JAVA_HOME and ASTERION_JSON_JAR")
    home = Path(home)
    files = [SRC / f"{name}.java" for name in ("NexusImprovementRevision", "NexusLibraryProtocol")]
    files.append(Path(__file__).with_name("NexusImprovementRevisionHost.java"))
    subprocess.run([home/"bin/javac", "--release", "17", "-cp", jar, "-d", tmp_path, *files], check=True)
    subprocess.run([home/"bin/java", "-cp", os.pathsep.join((str(tmp_path), jar)), "com.asterion.control.NexusImprovementRevisionHost"], check=True, timeout=100)
