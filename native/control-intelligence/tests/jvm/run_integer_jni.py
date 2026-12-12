#!/usr/bin/env python3
"""Optional host-only integer semantics oracle (JDK 17+ and org.json).

Pass --library, --json-jar, --javac and --java from trusted local builds.
Use --expected-revision REV --require-clean for a pinned clean-build check.
No input source, generated patch, network access or Android SDK is needed.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile


HERE = Path(__file__).resolve().parent
BRIDGE = HERE.parents[3] / "android/app/src/main/java/com/asterion/control/NativeControlKernel.java"

# Explicit compilation allowlist. Re-pin after reviewing any changes, including
# the JNI wrapper. Normalize only Git's platform newline conversion.
PINS = {
    "NativeControlKernel.java": "90427f4fa9b2c9254e4bad4eb6582b8763cb24a6a075401c4cab6eb032ec8b96",
    "ScheduleMath.java": "adffcab212e3bc4af7e6836ef727997a0d93855b3defe8c2b20ce35cf67cdc19",
    "Equivalent.java": "6f00bc262dfc82e11ee2579865ecadc69918d4620e353f39ce26dc5fe8bbbcd2",
    "BoundaryChange.java": "a3ceddef4817dd45a7985cf656b3b7000e67aff0ab6639bfeb2e9e4e3e345b1f",
    "IntegerSemanticProbe.java": "56c38225709a66afa410780ba06f43c47d351aaecf6f6acaf1bec2cd726c825b",
}


def sha256(path):
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def stage_sources(folder):
    for name, pin in PINS.items():
        path = BRIDGE if name == BRIDGE.name else HERE / name
        source = path.read_bytes().replace(b"\r\n", b"\n")
        if hashlib.sha256(source).hexdigest() != pin:
            raise ValueError(f"{name}: unreviewed source, refusing to compile")
        (folder / name).write_bytes(source)


def run(args):
    library = args.library.resolve(strict=True)
    jar = args.json_jar.resolve(strict=True)
    javac = args.javac.resolve(strict=True)
    java = args.java.resolve(strict=True)
    expected_name = {"darwin": "libcontrol_intelligence.dylib", "win32": "control_intelligence.dll"}
    if library.name != expected_name.get(sys.platform, "libcontrol_intelligence.so"):
        raise ValueError("Expected the host Control JNI library")
    if os.pathsep in str(jar) or os.pathsep in str(library.parent):
        raise ValueError("A path contains a class/library path separator")
    inputs = {"library": library, "org.json": jar, "java": java, "javac": javac, "runner": Path(__file__)}
    hashes = {key: sha256(path) for key, path in inputs.items()}
    env = os.environ.copy()
    for key in ("CLASSPATH", "JAVA_TOOL_OPTIONS", "_JAVA_OPTIONS", "JDK_JAVA_OPTIONS", "JDK_JAVAC_OPTIONS"):
        env.pop(key, None)
    with tempfile.TemporaryDirectory(prefix="control-integer-jni-") as directory:
        folder = Path(directory)
        stage_sources(folder)
        (folder / "empty").mkdir()
        (folder / "classes").mkdir()
        subprocess.run(
            [str(javac), "-J-XX:-UsePerfData", "--release", "17", "-encoding", "UTF-8",
             "-proc:none", "-implicit:none", "-sourcepath", "empty", "-cp", str(jar),
             "-d", "classes", *PINS],
            cwd=folder, env=env, check=True,
        )
        result = subprocess.run(
            [str(java), "--enable-native-access=ALL-UNNAMED", "-XX:-UsePerfData",
             "-Djava.library.path=" + str(library.parent), "-cp", os.pathsep.join(("classes", str(jar))),
             "com.asterion.control.IntegerSemanticProbe", args.expected_revision or "",
             str(args.require_clean).lower()],
            cwd=folder, env=env, check=True, stdout=subprocess.PIPE,
        )
        if any(sha256(folder / name) != pin for name, pin in PINS.items()):
            raise ValueError("Source changed during the test")
        receipt = json.loads(result.stdout)
    if any(sha256(path) != hashes[key] for key, path in inputs.items()):
        raise ValueError("Host test inputs changed during the test")
    receipt.update(sha256=hashes, sourceSha256LF=PINS)
    print(json.dumps(receipt, sort_keys=True))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for argument in ("--library", "--json-jar", "--javac", "--java"):
        parser.add_argument(argument, type=Path, required=True)
    parser.add_argument("--expected-revision")
    parser.add_argument("--require-clean", action="store_true")
    options = parser.parse_args()
    if options.expected_revision is not None and not re.fullmatch("[0-9a-f]{40}", options.expected_revision):
        parser.error("--expected-revision requires a full lowercase Git SHA")
    run(options)
