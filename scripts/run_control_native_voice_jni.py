#!/usr/bin/env python3
"""Compile and execute the actual Control voice JNI path with a timed host PCM sink.

Uses installed JDK/JSON tooling only. No Android provisioning, physical audio,
external speech engine, acquisition, or recognition claim is performed.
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
JAVA_SOURCES = [
    "android/app/src/main/java/com/asterion/control/NativeControlKernel.java",
    "android/app/src/main/java/com/asterion/control/NativeVoiceKernelEngine.java",
    "android/app/src/main/java/com/asterion/control/NativeVoiceRuntime.java",
    "android/app/src/main/java/com/asterion/control/NativeVoicePlayback.java",
    "tests/native_control/ControlNativeVoiceJniTest.java",
]


def digest(path: Path) -> str:
    sha = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            sha.update(chunk)
    return sha.hexdigest()


def git(*args: str) -> str:
    return subprocess.check_output(["git", *args], cwd=ROOT, text=True).strip()


def run(library: Path, json_jar: Path, java: str, javac: str | None) -> dict:
    library = library.resolve(strict=True)
    json_jar = json_jar.resolve(strict=True)
    if library.name != "libcontrol_intelligence.so":
        raise ValueError("Exact built native Control shared library required")
    source_hashes = {name: digest(ROOT / name) for name in JAVA_SOURCES}
    native_sources = sorted((ROOT / "native/control-intelligence/src/voice").glob("*.rs"))
    native_hashes = {str(path.relative_to(ROOT)): digest(path) for path in native_sources}
    native_hashes["native/control-intelligence/src/lib.rs"] = digest(ROOT / "native/control-intelligence/src/lib.rs")
    fixtures = {str(path.relative_to(ROOT)): digest(path) for path in sorted(
        (ROOT / "native/control-intelligence/tests/fixtures/voice").glob("*.wav"))}
    before = {"commit": git("rev-parse", "HEAD"), "tree": git("rev-parse", "HEAD^{tree}"),
              "workingTreeDirty": bool(git("status", "--porcelain")),
              "nativeSourceSnapshotScope": "working-tree voice inputs; binary build provenance is reported separately by nativeBuild and librarySha256",
              "javaSourceSha256": source_hashes, "nativeSourceSha256": native_hashes,
              "fixtureSha256": fixtures, "librarySha256": digest(library),
              "jsonJarSha256": digest(json_jar)}
    with tempfile.TemporaryDirectory(prefix="control-native-voice-jni-") as temp:
        compiler = [javac] if javac else [java, "-XX:-UsePerfData", "-m", "jdk.compiler/com.sun.tools.javac.Main"]
        compile_command = [*compiler, "-source", "17", "-target", "17", "-encoding", "UTF-8",
                           "-cp", str(json_jar), "-d", temp, *(str(ROOT / name) for name in JAVA_SOURCES)]
        subprocess.run(compile_command, cwd=ROOT, check=True)
        execute_command = [java, "--enable-native-access=ALL-UNNAMED", "-XX:-UsePerfData",
                           "-Djava.library.path=" + str(library.parent), "-cp", temp + ":" + str(json_jar),
                           "com.asterion.control.ControlNativeVoiceJniTest", str(ROOT)]
        usage_before = resource.getrusage(resource.RUSAGE_CHILDREN)
        started = time.monotonic()
        completed = subprocess.run(execute_command, cwd=ROOT, text=True, capture_output=True, timeout=90)
        wall = time.monotonic() - started
        usage_after = resource.getrusage(resource.RUSAGE_CHILDREN)
        if completed.returncode:
            raise RuntimeError(f"Actual JNI harness failed ({completed.returncode})\n{completed.stdout}\n{completed.stderr}")
        result = json.loads(completed.stdout.strip().splitlines()[-1])
        if not result.get("ok"):
            raise RuntimeError("Actual JNI harness returned a failure receipt")
        for name, expected in source_hashes.items():
            if digest(ROOT / name) != expected:
                raise RuntimeError("Java source changed during execution: " + name)
        if digest(library) != before["librarySha256"]:
            raise RuntimeError("Native library changed during execution")
        result.update(sourceIdentity=before, execution={
            "compiler": compile_command[:len(compiler)], "java": java,
            "javaSourceTarget": 17, "wallSeconds": wall,
            "jvmUserCpuSeconds": usage_after.ru_utime - usage_before.ru_utime,
            "jvmSystemCpuSeconds": usage_after.ru_stime - usage_before.ru_stime,
            "peakChildRssKiBCompilerAndJvm": usage_after.ru_maxrss,
            "peakRssScope": "maximum across compiler and JVM children; not isolated native-engine memory",
            "stderr": completed.stderr.strip(),
        })
        return result


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--library", type=Path, required=True)
    parser.add_argument("--json-jar", type=Path, required=True)
    parser.add_argument("--java", default=shutil.which("java"), help="Installed Java launcher")
    parser.add_argument("--javac", help="Optional installed javac; otherwise use the installed JDK compiler module")
    parser.add_argument("--report", type=Path, help="Optional execution receipt destination")
    args = parser.parse_args()
    if not args.java:
        parser.error("An installed Java launcher is required")
    result = run(args.library, args.json_jar, args.java, args.javac)
    encoded = json.dumps(result, indent=2, ensure_ascii=False) + "\n"
    if args.report:
        args.report.parent.mkdir(parents=True, exist_ok=True)
        args.report.write_text(encoded, encoding="utf-8")
    print(encoded, end="")


if __name__ == "__main__":
    main()
