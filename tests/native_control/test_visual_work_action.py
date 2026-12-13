"""Focused JVM checks of the actual transient Work interpretation action.

Compile the unchanged Activity ownership/action/lifecycle blocks, the actual
Observation mailbox and the actual presentation helper. Android widgets,
capture leases and runtime execution are controlled doubles. This is host
verification of ownership/cancellation/presentation, not an Android build or
qualification of visual competence.
"""
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
from unittest import SkipTest

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / "android/app/src/main/java/com/asterion/control"


def test_transient_visual_work_action(tmp_path):
    java = os.environ.get("JAVA") or shutil.which("java")
    jar = os.environ.get("CONTROL_JSON_JAR") or os.environ.get("ASTERION_JSON_JAR")
    if not java or not jar or not Path(jar).is_file():
        raise SkipTest("JDK and CONTROL_JSON_JAR required")
    javac = os.environ.get("JAVAC") or shutil.which("javac")
    compiler = [javac] if javac else [java, "-m", "jdk.compiler/com.sun.tools.javac.Main"]
    code = (SRC / "ControlCognitionActivity.java").read_text()
    overlay = (SRC / "ElysiumOverlayService.java").read_text()

    def block(source, start, end):
        at = source.index(start)
        return source[at:source.index(end, at)]

    actual = {
        "OWNERS": block(code, "    static final class WorkLinks {", "    record PendingExport("),
        "RECEIPT": block(code, "    private static long receipt(", "    private static boolean terminal("),
        "ACTION": block(code, "    private void visualWorkActions(", "    private void observeScreen("),
        "LIFECYCLE": block(code, "    @Override protected void onResume()", "    @Override protected void onSaveInstanceState(")
        + block(code, "    @Override protected void onDestroy()", "    private int dp("),
        "SELECT": block(code, "    private void select(", "    private void renderTabs("),
        "PREVIEW": block(code, "    record EvidencePreview(", "    private void showEvidence("),
        "PRETTY": block(code, "    private static String pretty(", "    private static String trim("),
        "OBSERVATION": block(overlay, "    static final class Observation {", "    static String observationMessage("),
    }
    # These are integration connections; execution below tests the actual
    # extracted methods rather than replacing their bodies with fixture logic.
    assert "visualWorkActions(actions,index,snapshot);" in code
    assert "if(!searchOnly)invalidateVisualWork(captured);" in code
    template = Path(__file__).with_name("ControlVisualWorkTest.java.in").read_text()
    for name, source in actual.items():
        template = template.replace("/* ACTUAL_" + name + " */", source)
    host = tmp_path / "ControlCognitionActivity.java"
    host.write_text(template)
    # The host can expose jdk.compiler without the optional ct.sym archive.
    # Source/target still check the application's Java 17 language level.
    subprocess.run([*compiler, "-source", "17", "-target", "17", "-Xlint:-options", "-encoding", "UTF-8", "-cp", jar,
                    "-d", str(tmp_path), str(host), str(SRC / "ControlVisualWorkPreview.java")],
                   check=True, timeout=60)
    result = subprocess.run([java, "-cp", str(tmp_path) + os.pathsep + jar,
                             "com.asterion.control.ControlCognitionActivity"],
                            check=True, text=True, capture_output=True, timeout=60)
    print(result.stdout.strip())
    assert "visual work fixtures passed:" in result.stdout


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(prefix="control-visual-work-") as temporary:
        test_transient_visual_work_action(Path(temporary))
