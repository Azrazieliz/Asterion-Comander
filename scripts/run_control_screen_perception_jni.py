#!/usr/bin/env python3
"""Exercise production screen observation -> native JNI with generated JPEGs.

Uses retained explicit Android boundary doubles and actual native computation.
No screen capture, sensor, SDK provisioning or device operation is performed.
"""
import argparse
import ast
import hashlib
import json
import os
from pathlib import Path
import resource
import shutil
import subprocess
import tempfile
import time

ROOT = Path(__file__).resolve().parents[1]
SOURCES = ["android/app/src/main/java/com/asterion/control/NativeControlKernel.java",
           "android/app/src/main/java/com/asterion/control/NativeObservationTransport.java",
           "android/app/src/main/java/com/asterion/control/ControlScreenContext.java",
           "android/app/src/main/java/com/asterion/control/PhoneDisplayPolicy.java",
           "tests/native_control/ControlScreenNativeObservationJniTest.java"]
FIXTURES = "tests/native_control/test_control_screen_context.py"


def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--library", type=Path, required=True)
    parser.add_argument("--json-jar", type=Path, required=True)
    parser.add_argument("--java", default=shutil.which("java"))
    parser.add_argument("--report", type=Path)
    args = parser.parse_args()
    library = args.library.resolve(strict=True)
    jar = args.json_jar.resolve(strict=True)
    if not args.java or library.name != "libcontrol_intelligence.so":
        parser.error("Existing Java compiler module and exact Control shared library are required")
    hashes = {name: sha(ROOT / name) for name in [*SOURCES, FIXTURES]}
    identity = {"commit": subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip(),
                "workingTreeDirty": bool(subprocess.check_output(["git", "status", "--porcelain"], cwd=ROOT, text=True).strip()),
                "sourceSha256": hashes, "librarySha256": sha(library), "jsonJarSha256": sha(jar),
                "scope": "working-tree Java and retained Android double sources; nativeBuild identifies compiled library epoch"}
    tree = ast.parse((ROOT / FIXTURES).read_text(encoding="utf-8"))
    host = next(ast.literal_eval(node.value) for node in tree.body if isinstance(node, ast.Assign)
                and any(isinstance(target, ast.Name) and target.id == "HOST" for target in node.targets))
    with tempfile.TemporaryDirectory(prefix="control-screen-native-jni-") as temporary:
        sources = [ROOT / name for name in SOURCES]
        for name, code in host.items():
            if name == "com/asterion/control/NativeControlKernel.java":
                continue  # The native boundary is REAL in this harness.
            target = Path(temporary) / name
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_text(code, encoding="utf-8")
            sources.append(target)
        subprocess.run([args.java, "-XX:-UsePerfData", "-m", "jdk.compiler/com.sun.tools.javac.Main",
                        "-source", "17", "-target", "17", "-cp", str(jar), "-d", temporary, *map(str, sources)],
                       check=True, timeout=60)
        command = [args.java, "--enable-native-access=ALL-UNNAMED", "-XX:-UsePerfData", "-Djava.awt.headless=true",
                   "-Djava.library.path=" + str(library.parent), "-cp", temporary + os.pathsep + str(jar),
                   "com.asterion.control.ControlScreenNativeObservationJniTest"]
        before = resource.getrusage(resource.RUSAGE_CHILDREN)
        start = time.monotonic()
        result = subprocess.run(command, cwd=ROOT, text=True, capture_output=True, timeout=60)
        wall = time.monotonic() - start
        after = resource.getrusage(resource.RUSAGE_CHILDREN)
        if result.returncode:
            raise RuntimeError(f"Actual screen/native JNI failed ({result.returncode})\n{result.stdout}\n{result.stderr}")
        receipt = json.loads(result.stdout.strip().splitlines()[-1])
        if not receipt.get("ok"):
            raise RuntimeError("Screen/native JNI returned a failed receipt")
        for name, digest in hashes.items():
            if sha(ROOT / name) != digest:
                raise RuntimeError("Source changed during execution: " + name)
        if sha(library) != identity["librarySha256"]:
            raise RuntimeError("Native library changed during execution")
        receipt.update(sourceIdentity=identity, execution={"wallSeconds": wall,
            "jvmUserCpuSeconds": after.ru_utime-before.ru_utime, "jvmSystemCpuSeconds": after.ru_stime-before.ru_stime,
            "peakChildRssKiBCompilerAndJvm": after.ru_maxrss,
            "peakRssScope": "maximum across compiler/JVM children, not isolated native-engine memory", "stderr": result.stderr.strip()})
        encoded = json.dumps(receipt, indent=2, ensure_ascii=False) + "\n"
        if args.report:
            args.report.parent.mkdir(parents=True, exist_ok=True)
            args.report.write_text(encoded, encoding="utf-8")
        print(encoded, end="")


if __name__ == "__main__":
    main()
