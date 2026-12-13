#!/usr/bin/env python3
"""Execute real product acoustic fitter/scorer Java/JNI with engineering signals only."""
import argparse
import hashlib
import json
from pathlib import Path
import resource
import shutil
import subprocess
import tempfile
import time

ROOT = Path(__file__).resolve().parents[1]
SOURCES = ["NativeControlKernel.java", "NativeVoiceKernelEngine.java", "NativeVoiceRuntime.java", "NativeVoicePlayback.java"]


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--library", type=Path, required=True)
    p.add_argument("--json-jar", type=Path, required=True)
    p.add_argument("--report", type=Path, required=True)
    a = p.parse_args()
    if a.report.exists():
        p.error("Receipt exists; choose a fresh path")
    library = a.library.resolve(strict=True)
    jar = a.json_jar.resolve(strict=True)
    java = shutil.which("java")
    if not java or library.name != "libcontrol_intelligence.so":
        p.error("Installed Java and exact production library required")
    sources = [ROOT / "android/app/src/main/java/com/asterion/control" / f for f in SOURCES]
    sources.append(ROOT / "tests/native_control/ControlAcousticScorerJniTest.java")
    native = list((ROOT / "native/control-intelligence/src/voice").glob("*.rs")) + [ROOT / "native/control-intelligence/src/lib.rs"]
    hashes = {str(f.relative_to(ROOT)): sha(f) for f in sources + native}
    library_hash = sha(library)
    git = lambda *args: subprocess.check_output(["git", *args], cwd=ROOT, text=True).strip()
    before = {"commit": git("rev-parse", "HEAD"), "tree": git("rev-parse", "HEAD^{tree}"),
              "workingTreeDirty": bool(git("status", "--porcelain")), "sourceSha256": hashes,
              "librarySha256": library_hash, "jsonJarSha256": sha(jar)}
    with tempfile.TemporaryDirectory(prefix="control-acoustic-jni-") as temp:
        compiler = [java, "-XX:-UsePerfData", "-m", "jdk.compiler/com.sun.tools.javac.Main", "-source", "17", "-target", "17",
                    "-encoding", "UTF-8", "-cp", str(jar), "-d", temp, *map(str, sources)]
        subprocess.run(compiler, cwd=ROOT, check=True)
        command = [java, "--enable-native-access=ALL-UNNAMED", "-XX:-UsePerfData", "-Djava.library.path=" + str(library.parent),
                   "-cp", temp + ":" + str(jar), "com.asterion.control.ControlAcousticScorerJniTest"]
        started = time.monotonic()
        run = subprocess.run(command, cwd=ROOT, capture_output=True, text=True, timeout=60)
        elapsed = time.monotonic() - started
        if run.returncode:
            raise RuntimeError(run.stdout + "\n" + run.stderr)
        result = json.loads(run.stdout.strip().splitlines()[-1])
    if hashes != {str(f.relative_to(ROOT)): sha(f) for f in sources + native} or sha(library) != library_hash:
        raise RuntimeError("Executed source/library changed during verification")
    result.update(sourceIdentity=before, execution={"compiler": compiler, "command": command,
        "wallSeconds": elapsed, "peakCompilerAndJvmChildRssKiB": resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss,
        "memoryScope": "peak of compiler/JVM children, not isolated native or device memory", "stderr": run.stderr})
    a.report.parent.mkdir(parents=True, exist_ok=True)
    with a.report.open("x", encoding="utf-8") as out:
        json.dump(result, out, ensure_ascii=False, indent=2)
        out.write("\n")
    print(json.dumps({"ok": result["ok"], "checks": result["checks"], "report": str(a.report),
                      "humanRecognitionQualified": False}, indent=2))


if __name__ == "__main__":
    main()
