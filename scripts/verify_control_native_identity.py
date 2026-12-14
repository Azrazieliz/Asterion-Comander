#!/usr/bin/env python3
"""Verify native CLI and actual JNI build identity against committed source.

The probe admits no audio, model or expected transcript. A file hash alone does
not establish compiled source identity, and a CLI is not a proxy for a library.
Both outputs must independently report this clean checkout's revision, tree and
the same hash of actual native source input bytes before qualification begins.
"""
import argparse
import hashlib
import json
import os
import platform
from pathlib import Path
import shutil
import subprocess
import tempfile
import sys
sys.dont_write_bytecode = True
from control_host_artifacts import host_library_name, stage_artifact

ROOT = Path(__file__).resolve().parents[1]
SCHEMA = "asterion.control.native-inputs/1"
# ABI contract exposed by the pinned shared/asterion-files/native/src/host.rs.
NATIVE_ABI = 1


def expected_host():
    os_name = {"linux": "linux", "win32": "windows", "darwin": "macos"}.get(sys.platform)
    machine = platform.machine().lower()
    arch = {"amd64": "x86_64", "x86_64": "x86_64", "arm64": "aarch64", "aarch64": "aarch64",
            "i386": "x86", "i486": "x86", "i586": "x86", "i686": "x86", "x86": "x86",
            "armv7l": "arm", "armv6l": "arm", "arm": "arm",
            "riscv64": "riscv64", "s390x": "s390x", "ppc64le": "powerpc64",
            "ppc64": "powerpc64"}.get(machine)
    if os_name is None or arch is None:
        raise ValueError(f"Unverified host identity: {sys.platform}/{machine}")
    return {"os": os_name, "architecture": arch}


def sha(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def source_identity(root=ROOT):
    def git(*args):
        return subprocess.check_output(["git", *args], cwd=root, text=True).strip()
    native = root / "native/control-intelligence"
    paths = list((native / "src").rglob("*.rs"))
    paths += [native / name for name in ("build.rs", "Cargo.toml", "Cargo.lock", "wp09-integration.json")]
    paths += [root / "docs/control-native-intelligence" / name for name in ("OWNER_REQUIREMENTS.md", "DESIGN_CLARIFICATIONS.md")]
    h = hashlib.sha256(SCHEMA.encode() + b"\0")
    rows = []
    for path in sorted(paths, key=lambda p: p.relative_to(root).as_posix()):
        name = path.relative_to(root).as_posix().encode("utf-8")
        data = path.read_bytes()
        h.update(len(name).to_bytes(8, "little")); h.update(name)
        h.update(len(data).to_bytes(8, "little")); h.update(data)
        rows.append({"path": name.decode(), "sha256": hashlib.sha256(data).hexdigest()})
    integration = json.loads((native / "wp09-integration.json").read_text(encoding="utf-8"))
    return {"controlSourceRevision": git("rev-parse", "HEAD"), "controlSourceTree": git("rev-parse", "HEAD^{tree}"),
            "wp09Revision": integration["upstreamRevision"], "wp09Tree": integration["upstreamTree"],
            "nativeAbi": NATIVE_ABI, "host": expected_host(),
            "controlSharedTree": git("rev-parse", "HEAD:shared/asterion-files"),
            "explicitSourceIdentityPin": True,
            "sourceDirtyAtBuild": "true" if git("status", "--porcelain", "--untracked-files=normal") else "false",
            "controlNativeInputs": {"schema": SCHEMA, "sha256": h.hexdigest(), "files": len(paths)}, "inputs": rows}


def mismatches(observed, expected):
    errors = []
    for key in ("controlSourceRevision", "controlSourceTree", "controlSharedTree", "sourceDirtyAtBuild",
                "explicitSourceIdentityPin", "wp09Revision", "wp09Tree", "nativeAbi", "host"):
        actual = observed.get(key)
        if type(actual) is not type(expected[key]) or actual != expected[key]:
            errors.append({"field": key, "expected": expected[key], "observed": actual})
    fields = observed.get("controlNativeInputs")
    for key, value in expected["controlNativeInputs"].items():
        actual = fields.get(key) if isinstance(fields, dict) else None
        if type(actual) is not type(value) or actual != value:
            errors.append({"field": "controlNativeInputs." + key, "expected": value, "observed": actual})
    return errors


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--kernel", type=Path, required=True)
    parser.add_argument("--library", type=Path, required=True)
    parser.add_argument("--json-jar", type=Path, required=True)
    parser.add_argument("--receipt", type=Path, required=True, help="fresh path outside this checkout while checking clean source")
    args = parser.parse_args(argv)
    expected = source_identity()
    if expected["sourceDirtyAtBuild"] != "false":
        parser.error("Commit or isolate source changes before qualifying compiled identity")
    if args.receipt.exists():
        parser.error("Receipt already exists; preserve earlier evidence")
    java = shutil.which("java")
    if not java:
        parser.error("Existing Java compiler/runtime modules are required")
    paths = [args.kernel.resolve(strict=True), args.library.resolve(strict=True), args.json_jar.resolve(strict=True)]
    before = {str(p): sha(p) for p in paths}
    native_input = json.dumps({"operation": "foundation.inspect"}) + "\n"
    run = subprocess.run([str(paths[0])], input=native_input, text=True, capture_output=True, check=True, timeout=30)
    envelope = json.loads(run.stdout.strip())
    if envelope.get("ok") is not True:
        raise ValueError("Native CLI identity refused")
    cli = envelope["result"]
    with tempfile.TemporaryDirectory(prefix="control-identity-") as temporary:
        tmp = Path(temporary)
        libdir = tmp / "lib"; libdir.mkdir()
        selected = stage_artifact(paths[1], libdir / host_library_name())
        dependency = stage_artifact(paths[2], tmp / "json-java.jar")
        if selected.sha256 != before[str(paths[1])] or dependency.sha256 != before[str(paths[2])]:
            raise ValueError("Library or JSON dependency changed during immutable probe preparation")
        sources = [ROOT / "android/app/src/main/java/com/asterion/control/NativeControlKernel.java",
                   ROOT / "tests/native_control/ControlNativeBuildIdentityProbe.java"]
        subprocess.run([java, "-XX:-UsePerfData", "-m", "jdk.compiler/com.sun.tools.javac.Main", "--release", "17", "-encoding", "UTF-8",
                        "-cp", str(dependency.staged), "-d", str(tmp), *map(str, sources)], check=True, capture_output=True, timeout=30)
        result = subprocess.run([java, "--enable-native-access=ALL-UNNAMED", "-XX:-UsePerfData", "-Djava.library.path=" + str(libdir),
                                 "-cp", str(tmp) + os.pathsep + str(dependency.staged), "com.asterion.control.ControlNativeBuildIdentityProbe"],
                                check=True, capture_output=True, text=True, timeout=30)
        jni = json.loads(result.stdout.strip())
        if not selected.unchanged() or not dependency.unchanged():
            raise ValueError("Staged JNI library or JSON dependency changed during probe")
    if expected != source_identity() or before != {str(p): sha(p) for p in paths}:
        raise ValueError("Source or selected native artifact changed during identity verification")
    cli_errors, jni_errors = mismatches(cli, expected), mismatches(jni, expected)
    report = {"schema": "asterion.control.native-build-identity/1", "ok": not cli_errors and not jni_errors,
              "expected": expected, "kernelSha256": before[str(paths[0])], "librarySha256": before[str(paths[1])],
              "jsonJarSha256": before[str(paths[2])], "cli": {"observed": cli, "mismatches": cli_errors},
              "actualJni": {"observed": jni, "mismatches": jni_errors}, "sourceAndArtifactsUnchanged": True,
              "audioModelOrTranscriptInputs": False, "androidExecuted": False, "physicalDevice": False}
    args.receipt.parent.mkdir(parents=True, exist_ok=True)
    with args.receipt.open("x", encoding="utf-8") as stream:
        json.dump(report, stream, indent=2); stream.write("\n")
    print(json.dumps({"ok": report["ok"], "cliMismatches": cli_errors, "jniMismatches": jni_errors,
                      "receipt": str(args.receipt)}, indent=2))
    return 0 if report["ok"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
