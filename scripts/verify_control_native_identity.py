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
from pathlib import Path
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
SCHEMA = "asterion.control.native-inputs/2"


def sha(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def source_identity(root=ROOT):
    def git(*args):
        return subprocess.check_output(["git", *args], cwd=root, text=True).strip()
    native = root / "native/control-intelligence"
    language = root / "native/control-language-structure"
    compiler = root / "native/control-source-compiler"
    perception = root / "native/control-perception-core"
    engineering = root / "native/control-engineering-core"
    semantic = root / "native/control-semantic-core"
    execution = root / "native/control-cognitive-execution-core"
    voice = root / "native/control-voice-core"
    workspace = root / "native/control-workspace-core"
    python_syntax = root / "native/control-python-syntax"
    # Every owned source or embedded asset is included, not just Rust files.
    # The tree pins the shared machinery separately. Do not follow symlinks.
    paths = [p for owned in (native, language) for directory in ("src", "assets")
             for p in (owned / directory).rglob("*") if p.is_file() and not p.is_symlink()]
    paths += [p for p in (compiler / "src").rglob("*") if p.is_file() and not p.is_symlink()]
    paths += [compiler / "Cargo.toml"]
    paths += [p for p in (perception / "src").rglob("*") if p.is_file() and not p.is_symlink()]
    paths += [perception / "Cargo.toml"]
    paths += [p for p in (engineering / "src").rglob("*") if p.is_file() and not p.is_symlink()]
    paths += [engineering / "Cargo.toml", engineering / "build.rs"]
    paths += [p for p in (semantic / "src").rglob("*") if p.is_file() and not p.is_symlink()]
    paths += [semantic / "Cargo.toml"]
    paths += [p for p in (execution / "src").rglob("*") if p.is_file() and not p.is_symlink()]
    paths += [execution / "Cargo.toml"]
    paths += [p for p in (voice / "src").rglob("*") if p.is_file() and not p.is_symlink()]
    paths += [voice / "Cargo.toml", voice / "build.rs"]
    paths += [p for p in (workspace / "src").rglob("*") if p.is_file() and not p.is_symlink()]
    paths += [workspace / "Cargo.toml", workspace / "build.rs"]
    paths += [p for p in (python_syntax / "src").rglob("*") if p.is_file() and not p.is_symlink()]
    paths += [python_syntax / "Cargo.toml"]
    paths += [language / name for name in ("Cargo.toml", "Cargo.lock")]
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
    return {"controlSourceRevision": git("rev-parse", "HEAD"), "controlSourceTree": git("rev-parse", "HEAD^{tree}"),
            "controlSharedTree": git("rev-parse", "HEAD:shared/asterion-files"),
            "explicitSourceIdentityPin": True,
            "sourceDirtyAtBuild": "true" if git("status", "--porcelain", "--untracked-files=normal") else "false",
            "controlNativeInputs": {"schema": SCHEMA, "sha256": h.hexdigest(), "files": len(paths)}, "inputs": rows}


def mismatches(observed, expected):
    errors = []
    for key in ("controlSourceRevision", "controlSourceTree", "controlSharedTree", "sourceDirtyAtBuild", "explicitSourceIdentityPin"):
        if observed.get(key) != expected[key]:
            errors.append({"field": key, "expected": expected[key], "observed": observed.get(key)})
    fields = observed.get("controlNativeInputs")
    for key, value in expected["controlNativeInputs"].items():
        actual = fields.get(key) if isinstance(fields, dict) else None
        if actual != value:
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
        selected = libdir / "libcontrol_intelligence.so"
        shutil.copyfile(paths[1], selected)
        if sha(selected) != before[str(paths[1])]:
            raise ValueError("Library changed during immutable probe preparation")
        sources = [ROOT / "android/app/src/main/java/com/asterion/control/NativeControlKernel.java",
                   ROOT / "tests/native_control/ControlNativeBuildIdentityProbe.java"]
        subprocess.run([java, "-XX:-UsePerfData", "-m", "jdk.compiler/com.sun.tools.javac.Main", "-source", "17", "-target", "17",
                        "-cp", str(paths[2]), "-d", str(tmp), *map(str, sources)], check=True, capture_output=True, timeout=30)
        result = subprocess.run([java, "--enable-native-access=ALL-UNNAMED", "-XX:-UsePerfData", "-Djava.library.path=" + str(libdir),
                                 "-cp", str(tmp) + os.pathsep + str(paths[2]), "com.asterion.control.ControlNativeBuildIdentityProbe"],
                                check=True, capture_output=True, text=True, timeout=30)
        jni = json.loads(result.stdout.strip())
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
