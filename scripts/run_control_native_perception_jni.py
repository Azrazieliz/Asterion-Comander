#!/usr/bin/env python3
"""Run actual native pixel geometry through Control's production Java/JNI bridge.

Uses installed tooling and independently authored inert RGB fixtures. Never
captures a screen, provisions Android, or presents host callbacks as OS grants.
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
    "tests/native_control/ControlNativePerceptionJniTest.java",
]


def digest(path: Path) -> str:
    result = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            result.update(chunk)
    return result.hexdigest()


def git(*args: str) -> str:
    return subprocess.check_output(["git", *args], cwd=ROOT, text=True).strip()


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--library", type=Path, required=True)
    parser.add_argument("--json-jar", type=Path, required=True)
    parser.add_argument("--java", default=shutil.which("java"))
    parser.add_argument("--report", type=Path)
    args = parser.parse_args()
    if not args.java:
        parser.error("An already installed JDK with the compiler module is required")
    library = args.library.resolve(strict=True)
    jar = args.json_jar.resolve(strict=True)
    if library.name != "libcontrol_intelligence.so":
        parser.error("Use the exact built Control native shared library")
    native = ["native/control-intelligence/src/lib.rs", *[
        str(path.relative_to(ROOT)) for path in sorted((ROOT / "native/control-intelligence/src/perception").glob("*.rs"))]]
    identity = {"commit": git("rev-parse", "HEAD"), "tree": git("rev-parse", "HEAD^{tree}"),
                "workingTreeDirty": bool(git("status", "--porcelain")),
                "javaSourceSha256": {name: digest(ROOT / name) for name in SOURCES},
                "nativeSourceSha256": {name: digest(ROOT / name) for name in native},
                "librarySha256": digest(library), "jsonJarSha256": digest(jar),
                "sourceSnapshotScope": "working-tree sources; nativeBuild separately identifies compiled library provenance"}
    with tempfile.TemporaryDirectory(prefix="control-native-perception-jni-") as temporary:
        compile_command = [args.java, "-XX:-UsePerfData", "-m", "jdk.compiler/com.sun.tools.javac.Main",
                           "-source", "17", "-target", "17", "-encoding", "UTF-8", "-cp", str(jar),
                           "-d", temporary, *(str(ROOT / name) for name in SOURCES)]
        subprocess.run(compile_command, cwd=ROOT, check=True, timeout=60)
        command = [args.java, "--enable-native-access=ALL-UNNAMED", "-XX:-UsePerfData",
                   "-Djava.library.path=" + str(library.parent), "-cp", temporary + ":" + str(jar),
                   "com.asterion.control.ControlNativePerceptionJniTest"]
        before = resource.getrusage(resource.RUSAGE_CHILDREN)
        start = time.monotonic()
        result = subprocess.run(command, cwd=ROOT, text=True, capture_output=True, timeout=60)
        elapsed = time.monotonic() - start
        after = resource.getrusage(resource.RUSAGE_CHILDREN)
        if result.returncode:
            raise RuntimeError(f"Actual perception JNI failed ({result.returncode})\n{result.stdout}\n{result.stderr}")
        receipt = json.loads(result.stdout.strip().splitlines()[-1])
        if not receipt.get("ok"):
            raise RuntimeError("Actual perception JNI returned a failed receipt")
        for category in ("javaSourceSha256", "nativeSourceSha256"):
            for name, expected in identity[category].items():
                if digest(ROOT / name) != expected:
                    raise RuntimeError("Source changed during verification: " + name)
        if digest(library) != identity["librarySha256"]:
            raise RuntimeError("Native library changed during verification")
        receipt.update(sourceIdentity=identity, execution={
            "java": args.java, "javaSourceTarget": 17, "wallSeconds": elapsed,
            "jvmUserCpuSeconds": after.ru_utime-before.ru_utime,
            "jvmSystemCpuSeconds": after.ru_stime-before.ru_stime,
            "peakChildRssKiBCompilerAndJvm": after.ru_maxrss,
            "peakRssScope": "maximum across compiler and JVM children; not isolated native-engine memory",
            "stderr": result.stderr.strip(),
        })
        encoded = json.dumps(receipt, indent=2, ensure_ascii=False) + "\n"
        if args.report:
            args.report.parent.mkdir(parents=True, exist_ok=True)
            args.report.write_text(encoded, encoding="utf-8")
        print(encoded, end="")


if __name__ == "__main__":
    main()
