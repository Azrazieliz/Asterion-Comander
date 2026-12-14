"""Exercise authenticated source spans with independent real JVMs and org.json."""
from pathlib import Path
import os
import shutil
import subprocess

import pytest

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / "android/app/src/main/java/com/asterion/control"


def test_control_encrypted_source_paging_and_restart(tmp_path):
    javac = os.environ.get("JAVAC") or shutil.which("javac")
    java = os.environ.get("JAVA") or shutil.which("java")
    jar = os.environ.get("CONTROL_JSON_JAR") or os.environ.get("ASTERION_JSON_JAR")
    if not javac or not java or not jar or not Path(jar).is_file():
        pytest.skip("JDK and CONTROL_JSON_JAR (real org.json runtime) required")
    subprocess.run([javac, "-encoding", "UTF-8", "-cp", jar, "-d", str(tmp_path),
                    str(SRC / "ControlCognitiveStore.java"), str(SRC / "ControlAcceptedMechanisms.java"), str(SRC / "ControlAffect.java"),
                    str(Path(__file__).with_name("ControlCognitiveStorePagingTest.java"))],
                   check=True, timeout=60)

    def invoke(phase, directory, heap="256m"):
        subprocess.run([java, "-Xmx" + heap, "-cp", str(tmp_path) + os.pathsep + jar,
                        "com.asterion.control.ControlCognitiveStorePagingTest", phase,
                        str(tmp_path / directory)], check=True, timeout=90)

    invoke("seed", "large")
    invoke("bounded", "large", "12m")
    invoke("mixed", "mixed")
    invoke("lexical", "lexical")
    invoke("legacy", "legacy")
    invoke("retention", "retention")
    invoke("compact", "compact")
