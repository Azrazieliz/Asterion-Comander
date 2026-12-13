#!/usr/bin/env python3
"""Probe independently authored document rasters through real Control Java/JNI.

The input file contains only {cases: [{id, request}]} with RGB8 rasters and the
normal perception.layout source/query contract. Expected layouts are never sent
to Java or native code. A separate evaluator compares the resulting observations.
No device capture, Android installation or external model is involved.
"""
from __future__ import annotations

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
SOURCES = [
    "android/app/src/main/java/com/asterion/control/NativeControlKernel.java",
    "android/app/src/main/java/com/asterion/control/NativeObservationTransport.java",
    "tests/native_control/ControlDocumentJniProbe.java",
]


def digest(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def git(*args: str) -> str:
    return subprocess.check_output(["git", *args], cwd=ROOT, text=True).strip()


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--library", type=Path, required=True)
    parser.add_argument("--json-jar", type=Path, required=True)
    parser.add_argument("--inputs", type=Path, required=True)
    parser.add_argument("--java", default=shutil.which("java"))
    parser.add_argument("--report", type=Path, required=True)
    args = parser.parse_args()
    if not args.java:
        parser.error("An already installed JDK with the compiler module is required")
    library, jar, inputs = (p.resolve(strict=True) for p in (args.library, args.json_jar, args.inputs))
    if library.name != "libcontrol_intelligence.so":
        parser.error("Use the exact built Control native shared library")
    if args.report.exists():
        parser.error("Refusing to overwrite an existing execution receipt")
    native = ["native/control-intelligence/src/lib.rs", *[
        str(path.relative_to(ROOT)) for path in sorted((ROOT / "native/control-intelligence/src/perception").glob("*.rs"))]]
    identity = {"commit": git("rev-parse", "HEAD"), "parent": git("rev-parse", "HEAD^"),
                "tree": git("rev-parse", "HEAD^{tree}"), "workingTreeDirty": bool(git("status", "--porcelain")),
                "javaSourceSha256": {name: digest(ROOT / name) for name in SOURCES},
                "nativeSourceSha256": {name: digest(ROOT / name) for name in native},
                "librarySha256": digest(library), "jsonJarSha256": digest(jar), "inputsSha256": digest(inputs),
                "sourceSnapshotScope": "working-tree sources; nativeBuild identifies compiled library provenance"}
    with tempfile.TemporaryDirectory(prefix="control-document-jni-") as temporary:
        compile_command = [args.java, "-XX:-UsePerfData", "-m", "jdk.compiler/com.sun.tools.javac.Main",
                           "-source", "17", "-target", "17", "-encoding", "UTF-8", "-cp", str(jar),
                           "-d", temporary, *(str(ROOT / name) for name in SOURCES)]
        subprocess.run(compile_command, cwd=ROOT, check=True, timeout=60)
        command = [args.java, "--enable-native-access=ALL-UNNAMED", "-XX:-UsePerfData",
                   "-Djava.library.path=" + str(library.parent), "-cp", temporary + ":" + str(jar),
                   "com.asterion.control.ControlDocumentJniProbe", str(inputs)]
        before = resource.getrusage(resource.RUSAGE_CHILDREN)
        start = time.monotonic()
        result = subprocess.run(command, cwd=ROOT, text=True, capture_output=True, timeout=120)
        elapsed = time.monotonic() - start
        after = resource.getrusage(resource.RUSAGE_CHILDREN)
        if result.returncode:
            raise RuntimeError(f"Document JNI probe failed ({result.returncode})\n{result.stdout}\n{result.stderr}")
        receipt = json.loads(result.stdout.strip().splitlines()[-1])
        if not receipt.get("ok"):
            raise RuntimeError("Actual JNI transport checks failed")
        for category in ("javaSourceSha256", "nativeSourceSha256"):
            for name, expected in identity[category].items():
                if digest(ROOT / name) != expected:
                    raise RuntimeError("Source changed during verification: " + name)
        if digest(library) != identity["librarySha256"] or digest(inputs) != identity["inputsSha256"]:
            raise RuntimeError("Library or independent inputs changed during verification")
        receipt.update(sourceIdentity=identity, execution={
            "java": args.java, "javaSourceTarget": 17, "wallSeconds": elapsed,
            "jvmUserCpuSeconds": after.ru_utime-before.ru_utime,
            "jvmSystemCpuSeconds": after.ru_stime-before.ru_stime,
            "peakChildRssKiBCompilerAndJvm": after.ru_maxrss,
            "peakRssScope": "maximum across compiler and JVM children; not isolated native-engine memory",
            "compileCommand": compile_command, "runCommand": command, "stderr": result.stderr.strip(),
        })
        args.report.parent.mkdir(parents=True, exist_ok=True)
        with args.report.open("x", encoding="utf-8") as out:
            json.dump(receipt, out, indent=2, ensure_ascii=False)
            out.write("\n")
        print(json.dumps({"ok": True, "report": str(args.report), "transportChecks": receipt["transportChecks"],
                          "observations": len(receipt["observations"]), "independentEvaluation": "separate checker required"}))


if __name__ == "__main__":
    main()
