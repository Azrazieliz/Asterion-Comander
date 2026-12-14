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
import stat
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


def verify_committed_checkout(root, revision, scopes, expected_sha256=None):
    """Check actual regular-file bytes against the exact committed Git blobs.

    Git status alone trusts assume-unchanged/skip-worktree and filemode policy.
    Hashing the committed source scopes neither changes the index nor interprets
    any evaluator/fixture contents. Generated build outputs are not source.
    """
    root = Path(root).resolve(strict=True)
    def git(*args):
        return subprocess.check_output(["git", *args], cwd=root)
    object_format = git("rev-parse", "--show-object-format").decode().strip()
    if object_format not in ("sha1", "sha256"):
        raise ValueError("Unsupported Git object format: " + object_format)
    entries = git("ls-tree", "-rz", "--full-tree", revision, "--", *scopes).split(b"\0")
    names = set()
    checked_bytes = 0
    selected_hashes = {}
    for entry in entries:
        if not entry:
            continue
        metadata, raw_name = entry.split(b"\t", 1)
        mode, kind, expected = metadata.decode("ascii").split()
        name = raw_name.decode("utf-8")
        if kind != "blob" or mode not in ("100644", "100755") or name in names:
            raise ValueError("Unsupported committed source entry: " + name)
        names.add(name)
        path = root / name
        try:
            initial = path.lstat()
            resolved = path.resolve(strict=True)
        except FileNotFoundError as error:
            raise ValueError("Missing committed source: " + name) from error
        if not stat.S_ISREG(initial.st_mode) or resolved != path:
            raise ValueError("Nonregular or redirected committed source: " + name)
        # Windows does not expose a POSIX executable permission bit.
        if os.name != "nt" and (mode == "100755") != bool(initial.st_mode & 0o111):
            raise ValueError("Committed source mode changed: " + name)
        digest = hashlib.new(object_format)
        selected = hashlib.sha256() if expected_sha256 is not None else None
        digest.update(b"blob " + str(initial.st_size).encode("ascii") + b"\0")
        def identity(info):
            return (info.st_dev, info.st_ino, info.st_mode, info.st_size, info.st_mtime_ns, info.st_ctime_ns)
        size = 0
        with path.open("rb") as stream:
            if identity(os.fstat(stream.fileno())) != identity(initial):
                raise ValueError("Committed source changed during open: " + name)
            for chunk in iter(lambda: stream.read(1024 * 1024), b""):
                digest.update(chunk)
                if selected is not None:
                    selected.update(chunk)
                size += len(chunk)
            if identity(os.fstat(stream.fileno())) != identity(initial):
                raise ValueError("Committed source changed during read: " + name)
        if (identity(path.lstat()) != identity(initial) or path.resolve(strict=True) != path
                or size != initial.st_size or digest.hexdigest() != expected):
            raise ValueError("Committed source bytes changed: " + name)
        checked_bytes += size
        if selected is not None:
            selected_hashes[name] = selected.hexdigest()
    if expected_sha256 is not None and selected_hashes != expected_sha256:
        raise ValueError("Selected source hashes do not match committed checkout")
    for scope in scopes:
        if not any(name == scope or name.startswith(scope.rstrip("/") + "/") for name in names):
            raise ValueError("Missing committed source scope: " + scope)
    return {"schema": "asterion.control.committed-checkout/1", "files": len(names),
            "bytes": checked_bytes, "gitObjectFormat": object_format,
            "posixExecutableModesChecked": os.name != "nt", "scopes": list(scopes)}


def source_identity(root=ROOT):
    root = Path(root).resolve(strict=True)
    def git(*args):
        return subprocess.check_output(["git", *args], cwd=root, text=True).strip()
    if Path(git("rev-parse", "--show-toplevel")).resolve() != root:
        raise ValueError("Native identity requires the repository root")
    revision = git("rev-parse", "HEAD")
    tree = git("rev-parse", revision + "^{tree}")
    source_dirs = ["native/control-intelligence/src", "shared/asterion-files/native/src"]
    # With no exclude rules, ls-files --others includes ignored files. Target
    # directories outside the source roots remain allowed for ordinary builds.
    extras = subprocess.check_output(["git", "ls-files", "--others", "-z", "--", *source_dirs], cwd=root)
    if extras:
        raise ValueError("Uncommitted file in native source directory: " + extras.split(b"\0", 1)[0].decode("utf-8"))
    native = root / "native/control-intelligence"
    paths = list((native / "src").rglob("*.rs"))
    paths += [native / name for name in ("build.rs", "Cargo.toml", "Cargo.lock", "wp09-integration.json")]
    paths += [root / "docs/control-native-intelligence" / name for name in ("OWNER_REQUIREMENTS.md", "DESIGN_CLARIFICATIONS.md")]
    scopes = [source_dirs[0], "shared/asterion-files"] + [
        path.relative_to(root).as_posix() for path in paths if not path.is_relative_to(native / "src")]
    verified = verify_committed_checkout(root, revision, scopes)
    h = hashlib.sha256(SCHEMA.encode() + b"\0")
    rows = []
    for path in sorted(paths, key=lambda p: p.relative_to(root).as_posix()):
        name = path.relative_to(root).as_posix().encode("utf-8")
        data = path.read_bytes()
        h.update(len(name).to_bytes(8, "little")); h.update(name)
        h.update(len(data).to_bytes(8, "little")); h.update(data)
        rows.append({"path": name.decode(), "sha256": hashlib.sha256(data).hexdigest()})
    integration = json.loads((native / "wp09-integration.json").read_text(encoding="utf-8"))
    shared_tree = git("rev-parse", revision + ":shared/asterion-files")
    dirty = bool(git("status", "--porcelain", "--untracked-files=normal"))
    if git("rev-parse", "HEAD") != revision:
        raise ValueError("Repository HEAD changed during source verification")
    return {"controlSourceRevision": revision, "controlSourceTree": tree,
            "wp09Revision": integration["upstreamRevision"], "wp09Tree": integration["upstreamTree"],
            "nativeAbi": NATIVE_ABI, "host": expected_host(),
            "controlSharedTree": shared_tree,
            "explicitSourceIdentityPin": True,
            "sourceDirtyAtBuild": "true" if dirty else "false",
            "committedCheckout": verified,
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
        java_sources = {p.relative_to(ROOT).as_posix(): sha(p) for p in sources}
        java_checkout = verify_committed_checkout(ROOT, expected["controlSourceRevision"], sorted(java_sources), java_sources)
        subprocess.run([java, "-XX:-UsePerfData", "-m", "jdk.compiler/com.sun.tools.javac.Main", "--release", "17", "-encoding", "UTF-8",
                        "-cp", str(dependency.staged), "-d", str(tmp), *map(str, sources)], check=True, capture_output=True, timeout=30)
        result = subprocess.run([java, "--enable-native-access=ALL-UNNAMED", "-XX:-UsePerfData", "-Djava.library.path=" + str(libdir),
                                 "-cp", str(tmp) + os.pathsep + str(dependency.staged), "com.asterion.control.ControlNativeBuildIdentityProbe"],
                                check=True, capture_output=True, text=True, timeout=30)
        jni = json.loads(result.stdout.strip())
        if not selected.unchanged() or not dependency.unchanged():
            raise ValueError("Staged JNI library or JSON dependency changed during probe")
    verify_committed_checkout(ROOT, expected["controlSourceRevision"], sorted(java_sources), java_sources)
    if expected != source_identity() or before != {str(p): sha(p) for p in paths}:
        raise ValueError("Source or selected native artifact changed during identity verification")
    cli_errors, jni_errors = mismatches(cli, expected), mismatches(jni, expected)
    report = {"schema": "asterion.control.native-build-identity/1", "ok": not cli_errors and not jni_errors,
              "expected": expected, "kernelSha256": before[str(paths[0])], "librarySha256": before[str(paths[1])],
              "jsonJarSha256": before[str(paths[2])], "javaSourceFiles": java_sources,
              "javaCommittedCheckout": java_checkout, "cli": {"observed": cli, "mismatches": cli_errors},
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
