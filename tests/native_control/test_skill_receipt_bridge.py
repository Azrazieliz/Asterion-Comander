"""Cross-language service-skill receipt contract, using a fake read service."""
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[2]
TESTS = ROOT / "tests/native_control"
SRC = ROOT / "android/app/src/main/java/com/asterion/control"
def run_bridge(tmp, jar, javac, java):
    tmp = Path(tmp)
    stub = tmp / "ControlReviewedEvidence.java"
    stub.write_text('''package com.asterion.control;
final class ControlReviewedEvidence {
    static String sha(String v) throws Exception {
        byte[] b = java.security.MessageDigest.getInstance("SHA-256").digest(v.getBytes(java.nio.charset.StandardCharsets.UTF_8));
        return String.format(java.util.Locale.ROOT, "%064x", new java.math.BigInteger(1, b));
    }
}
''', encoding="utf-8")
    vectors = tmp / "vectors"
    subprocess.run([sys.executable, str(TESTS / "service_skill_receipt_fixture.py"), str(vectors)], cwd=ROOT, check=True, timeout=120)
    files = sorted(vectors.glob("*.json"))
    assert len(files) == 5
    subprocess.run([javac, "-J-Xmx64m", "--release", "17", "-encoding", "UTF-8", "-cp", str(jar), "-d", str(tmp),
                    str(stub), str(SRC / "ControlSkillReceipt.java"), str(TESTS / "ControlSkillReceiptBridge.java")], check=True, timeout=120)
    cp = str(tmp) + os.pathsep + str(jar)
    subprocess.run([java, "-Xmx64m", "-cp", cp, "com.asterion.control.ControlSkillReceiptBridge", *map(str, files)], check=True, timeout=120)
def prerequisites():
    javac = os.environ.get("JAVAC") or shutil.which("javac")
    java = os.environ.get("JAVA") or shutil.which("java")
    jar = os.environ.get("CONTROL_JSON_JAR")
    return javac, java, jar
def test_python_receipts_match_java_validator(tmp_path):
    import pytest
    javac, java, jar = prerequisites()
    if not javac or not java or not jar or not Path(jar).is_file():
        pytest.skip("JDK and CONTROL_JSON_JAR required")
    run_bridge(tmp_path, jar, javac, java)
if __name__ == "__main__":
    javac, java, jar = prerequisites()
    if not javac or not java or not jar or not Path(jar).is_file():
        raise SystemExit("JDK and CONTROL_JSON_JAR required")
    with tempfile.TemporaryDirectory(prefix="skill-receipt-bridge-") as tmp:
        run_bridge(tmp, jar, javac, java)