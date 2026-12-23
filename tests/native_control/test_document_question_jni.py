"""Actual Control JNI document question through the transient host/source renderer."""
import os
from pathlib import Path
import shutil
import subprocess
import pytest

ROOT=Path(__file__).resolve().parents[2]
SRC=ROOT/"android/app/src/main/java/com/asterion/control"

def test_selected_document_native_question(tmp_path):
    javac=os.environ.get("JAVAC") or shutil.which("javac")
    java=os.environ.get("JAVA") or shutil.which("java")
    jar=os.environ.get("CONTROL_JSON_JAR")
    library=Path(os.environ.get("CONTROL_NATIVE_LIBRARY",ROOT/"native/control-intelligence/target/debug/libcontrol_intelligence.so"))
    if not javac or not java or not jar or not Path(jar).is_file() or not library.is_file():
        pytest.skip("JDK, JSON and actual native shared library required")
    files=[SRC/(name+".java") for name in ("ControlCognitiveTasks","AssistantMemorySearch","ProjectSourceIndex","ProjectSourceText","ControlTaskIdentity","ControlAttentionPolicy",
        "ControlNativeCognition","ControlCorpusAcquisition","ControlRepositoryAcquisition","ControlLanguageTrial","ControlProjectKnowledge","ControlCognitiveStore","ControlAffect","NativeControlKernel","DocumentLookup","DocumentEvidence","SourceStructureLookup")]
    files.append(ROOT/"tests/native_control/ControlDocumentQuestionJniTest.java")
    subprocess.run([javac,"--release","17","-encoding","UTF-8","-cp",jar,"-d",str(tmp_path),*map(str,files)],
                   check=True,capture_output=True,text=True,timeout=60)
    result=subprocess.run([java,"--enable-native-access=ALL-UNNAMED","-Djava.library.path="+str(library.resolve().parent),
                           "-cp",str(tmp_path)+os.pathsep+jar,"com.asterion.control.ControlDocumentQuestionJniTest"],
                          check=True,capture_output=True,text=True,timeout=120)
    assert "Actual native document question and source readback passed" in result.stdout
