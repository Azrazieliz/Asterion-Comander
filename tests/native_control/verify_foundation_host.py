"""Development host verification with isolated test keys. No device, service or capture."""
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
        "LawSearch", "ClaimGraph", "CognitiveResult", "CognitivePresentation", "NativeCognition", "CognitiveStore",
        "AcceptedMechanisms", "CognitiveTasks", "Affect", "AttentionPolicy")]
    cases = ["LawSearch", "ClaimGraph", "AcceptedMechanisms", "CognitiveTasks", "ReasoningContinuation",
             "CognitiveStore", "ConversationPresentation", "CognitiveIncrementalStore", "CognitiveStorePaging"]
    sources += [HERE / f"Control{name}Test.java" for name in cases]
    with tempfile.TemporaryDirectory() as work:
        subprocess.run(["javac", "-encoding", "UTF-8", "-cp", jar, "-d", work, *sources], check=True)
        def check(name, *args, heap="256m"):
            subprocess.run(["java", "-Xmx" + heap, "-Djava.io.tmpdir=" + work, "-cp", os.pathsep.join((work, jar)),
                            "com.asterion.control.Control" + name + "Test", *args], check=True)

        for case in cases[:-2]:
            check(case)
        check("CognitiveIncrementalStore", Path(work) / "incremental")
        for phase in ("seed", "bounded", "mixed", "lexical", "legacy", "retention", "compact"):
            folder = "large" if phase in ("seed", "bounded") else phase
            check("CognitiveStorePaging", phase, Path(work) / folder, heap="12m" if phase == "bounded" else "256m")

if __name__ == "__main__":
    run()
