"""Exercise exact JNI continuations and encrypted tasks under changed grants."""
from pathlib import Path
import os
import shutil
import subprocess
import pytest

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / "android/app/src/main/java/com/asterion/control"


def test_native_cursor_resource_renewal_and_evidence_boundary(tmp_path):
    javac = os.environ.get("JAVAC") or shutil.which("javac")
    java = os.environ.get("JAVA") or shutil.which("java")
    jar = os.environ.get("CONTROL_JSON_JAR")
    library = Path(os.environ.get("CONTROL_NATIVE_LIBRARY", ROOT / "native/control-intelligence/target/debug/libcontrol_intelligence.so"))
    if not javac or not java or not jar or not Path(jar).is_file() or not library.is_file():
        pytest.skip("JDK, CONTROL_JSON_JAR and actual native shared library required")
    sources = [SRC / f"{name}.java" for name in (
        "ControlCognitiveTasks","AssistantMemorySearch","ProjectSourceIndex","ProjectSourceText","ControlTaskIdentity", "ControlAttentionPolicy", "ControlNativeCognition", "ControlCorpusAcquisition","ControlRepositoryAcquisition","ControlLanguageTrial","ControlProjectKnowledge",
        "ControlCognitiveStore", "ControlAffect", "NativeControlKernel")]
    sources.append(ROOT / "tests/native_control/ControlCognitiveResourceRenewalTest.java")
    subprocess.run([javac, "-J-XX:-UsePerfData", "-encoding", "UTF-8", "-cp", jar, "-d", str(tmp_path),
                    *(str(path) for path in sources)], check=True, capture_output=True, text=True, timeout=60)
    result = subprocess.run([java, "--enable-native-access=ALL-UNNAMED", "-XX:-UsePerfData",
                             "-Djava.library.path=" + str(library.resolve().parent),
                             "-cp", str(tmp_path) + os.pathsep + jar,
                             "com.asterion.control.ControlCognitiveResourceRenewalTest"],
                            check=True, capture_output=True, text=True, timeout=90)
    assert '"ok":true' in result.stdout and '"actualNativeKernel":true' in result.stdout
