"""Compile and exercise actual Activity development controls on the host.

Only widget/executor/runtime boundaries are doubled. The production action,
dialog and async-delivery methods are inserted without editing their bodies.
A compile-only checked JSONException facade verifies Android's checked-error
boundary; execution uses the real org.json dependency, never the facade.
This is not an Android build, native competence gate or physical acceptance.
"""
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[2]
ACTIVITY = ROOT / "android/app/src/main/java/com/asterion/control/ControlCognitionActivity.java"


def run_checks(directory):
    directory = Path(directory)
    java = os.environ.get("JAVA") or shutil.which("java")
    jar = os.environ.get("CONTROL_JSON_JAR")
    if not java or not jar or not Path(jar).is_file():
        raise RuntimeError("JDK and CONTROL_JSON_JAR are required for host verification")
    source = ACTIVITY.read_text()

    def block(start, end):
        offset = source.index(start)
        return source[offset:source.index(end, offset)]

    actual = {
        "ACTIONS": block("    private void developmentAdvance(", "    private void dependencyAction("),
        "MEASUREMENTS": block("    private void measurementStudy(", "    private void advancedTask("),
        "DIALOG": block("    private AlertDialog taskDialog(", "    private void linearTask("),
        "PERFORM": block("    private void perform(", "    // This picker requests project retention"),
    }
    assert "developmentWorkActions(actions,task,snapshot);" in source
    template = Path(__file__).with_name("ControlDevelopmentWorkActionTest.java.in").read_text()
    for name, body in actual.items():
        template = template.replace("/* ACTUAL_" + name + " */", body)
    host = directory / "ControlCognitionActivity.java"
    host.write_text(template)
    exception = directory / "org/json/JSONException.java"
    exception.parent.mkdir(parents=True, exist_ok=True)
    exception.write_text("""package org.json;
public class JSONException extends Exception {
    public JSONException(String message){super(message);}
    public JSONException(Throwable cause){super(cause);}
    public JSONException(String message,Throwable cause){super(message,cause);}
}
""")
    compiler = [java, "-m", "jdk.compiler/com.sun.tools.javac.Main"]
    cognition = [str(ACTIVITY.parent / ("Control" + name + ".java")) for name in (
        "Affect", "AttentionPolicy", "CognitiveTasks", "CognitiveStore", "AcceptedMechanisms",
        "NativeCognition", "ClaimGraph", "LawSearch")]
    subprocess.run([*compiler, "-source", "17", "-target", "17", "-Xlint:-options", "-encoding", "UTF-8",
                    "-cp", jar, "-d", str(directory), str(exception), str(host), *cognition], check=True, timeout=60)
    # Exception inheritance affects checked Java compilation, not method
    # descriptors. The runtime must use the real parser and real exceptions.
    (directory / "org/json/JSONException.class").unlink()
    result = subprocess.run([java, "-cp", str(directory) + os.pathsep + jar,
                             "com.asterion.control.ControlCognitionActivity"],
                            check=True, text=True, capture_output=True, timeout=60)
    print(result.stdout.strip())
    assert "development Work action fixtures passed:" in result.stdout


def test_actual_development_work_actions(tmp_path):
    run_checks(tmp_path)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(prefix="control-development-actions-") as temporary:
        run_checks(temporary)
