"""Small host verification. No Android build, native service, keys or capture."""
import os
from pathlib import Path
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / "android/app/src/main/java/com/asterion/control"
HERE = Path(__file__).parent

def run():
    jar = os.environ["ASTERION_JSON_JAR"]
    sources = [SRC / f"Control{name}.java" for name in (
        "LawSearch", "ClaimGraph", "CognitivePresentation", "NativeCognition", "CognitiveStore",
        "AcceptedMechanisms", "CognitiveTasks", "Affect", "AttentionPolicy")]
    cases = ["LawSearch", "ClaimGraph", "AcceptedMechanisms", "CognitiveTasks", "ReasoningContinuation"]
    sources += [HERE / f"Control{name}Test.java" for name in cases]
    with tempfile.TemporaryDirectory() as work:
        subprocess.run(["javac", "-encoding", "UTF-8", "-cp", jar, "-d", work, *sources], check=True)
        for case in cases:
            subprocess.run(["java", "-Xmx256m", "-Djava.io.tmpdir=" + work, "-cp", os.pathsep.join((work, jar)),
                            "com.asterion.control.Control" + case + "Test"], check=True)

if __name__ == "__main__":
    run()
