#!/usr/bin/env python3
"""Evaluate hash-pinned, input-only original PCM through product Java/JNI.

Candidate text is written only to a private report outside every Git checkout.
An optional public receipt contains hashes, counts and execution scope, no corpus
text. References, transcription, fitting and audio conversion are not inputs.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import resource
import shutil
import subprocess
import tempfile
import time

ROOT = Path(__file__).resolve().parents[1]
INPUT_SCHEMA = "asterion.control.pcm-candidate-input/1"
PRODUCT_SOURCES = ["NativeControlKernel.java", "NativeVoiceKernelEngine.java", "NativeVoiceRuntime.java", "NativeVoicePlayback.java"]


def sha(path):
    with Path(path).open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def raw(path, maximum):
    with Path(path).open("rb") as stream:
        value = stream.read(maximum + 1)
    if len(value) > maximum:
        raise ValueError("File exceeds evaluation size bound")
    return value


def strict_json(data):
    def pairs(rows):
        result = {}
        for key, value in rows:
            if key in result:
                raise ValueError("Duplicate JSON field refused")
            result[key] = value
        return result

    def constant(_):
        raise ValueError("Nonfinite JSON value refused")

    return json.loads(data.decode("utf-8", errors="strict"), object_pairs_hook=pairs, parse_constant=constant)


def validate_manifest(value):
    if not isinstance(value, dict) or set(value) != {"schema", "cases"} or value["schema"] != INPUT_SCHEMA:
        raise ValueError("Unknown or incomplete input-only manifest schema")
    if not isinstance(value["cases"], list) or not 1 <= len(value["cases"]) <= 64:
        raise ValueError("Input-only manifest requires 1 to 64 cases")
    seen = set()
    required = {"id", "wavPath", "wavSha256", "language"}
    for row in value["cases"]:
        if not isinstance(row, dict) or not required <= set(row) <= required | {"truncated"}:
            raise ValueError("Unknown or missing case field; reference and transcript inputs are forbidden")
        if not isinstance(row["id"], str) or not re.fullmatch(r"[A-Za-z0-9._-]{1,80}", row["id"]) or row["id"] in seen:
            raise ValueError("Case identifiers must be unique opaque bounded identifiers")
        seen.add(row["id"])
        if not isinstance(row["wavPath"], str) or len(row["wavPath"]) > 4096 or not Path(row["wavPath"]).is_absolute():
            raise ValueError("Absolute local WAV paths required")
        if not isinstance(row["wavSha256"], str) or not re.fullmatch(r"[0-9a-f]{64}", row["wavSha256"]):
            raise ValueError("Exact original WAV SHA-256 required")
        if not isinstance(row["language"], str) or not re.fullmatch(r"[a-z]{2,3}(?:-[A-Za-z0-9]{2,8}){0,2}", row["language"]):
            raise ValueError("Explicit bounded language tag required")
        if "truncated" in row and type(row["truncated"]) is not bool:
            raise ValueError("truncated must be a boolean")
    return value


def outside_git(path):
    target = Path(path).resolve()
    ancestor = target.parent
    while not ancestor.exists():
        ancestor = ancestor.parent
    probe = subprocess.run(["git", "-C", str(ancestor), "rev-parse", "--show-toplevel"], capture_output=True, text=True)
    if probe.returncode == 0:
        raise ValueError("Full candidate report must be outside every Git checkout")
    if target.is_relative_to(ROOT):
        raise ValueError("Full candidate report must be outside the source checkout")
    return target


def write_json(path, value, private=False):
    path.parent.mkdir(parents=True, exist_ok=True)
    descriptor = os.open(path, os.O_CREAT | os.O_EXCL | os.O_WRONLY, 0o600 if private else 0o644)
    with os.fdopen(descriptor, "w", encoding="utf-8") as out:
        json.dump(value, out, ensure_ascii=False, indent=2, allow_nan=False)
        out.write("\n")


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--library", type=Path, required=True)
    parser.add_argument("--library-sha256", required=True)
    parser.add_argument("--json-jar", type=Path, required=True)
    parser.add_argument("--manifest", type=Path, required=True)
    parser.add_argument("--artifact", type=Path)
    parser.add_argument("--artifact-sha256")
    parser.add_argument("--chunk-samples", type=int, default=640)
    parser.add_argument("--report", type=Path, required=True, help="fresh private full-candidate output outside Git")
    parser.add_argument("--receipt", type=Path, help="optional fresh corpus-text-free public execution receipt")
    args = parser.parse_args(argv)
    try:
        report = outside_git(args.report)
        if report.exists() or args.receipt and args.receipt.exists():
            raise ValueError("Choose fresh output paths; existing evidence is never overwritten")
        if args.receipt and args.receipt.resolve() == report:
            raise ValueError("Public and private outputs must have distinct paths")
        if not 160 <= args.chunk_samples <= 32768:
            raise ValueError("Chunk size must be 160 to 32768 original samples")
        library, jar = args.library.resolve(strict=True), args.json_jar.resolve(strict=True)
        if not re.fullmatch(r"[0-9a-f]{64}", args.library_sha256) or sha(library) != args.library_sha256:
            raise ValueError("Exact selected native library hash differs")
        java = shutil.which("java")
        if not java:
            raise ValueError("Installed Java with compiler module required")
        manifest_bytes = raw(args.manifest, 1_048_576)
        manifest = validate_manifest(strict_json(manifest_bytes))
        if bool(args.artifact) != bool(args.artifact_sha256):
            raise ValueError("Artifact file and exact hash must be supplied together")
        artifact_bytes = None
        if args.artifact:
            artifact_bytes = raw(args.artifact, 524288)
            if not re.fullmatch(r"[0-9a-f]{64}", args.artifact_sha256) or hashlib.sha256(artifact_bytes).hexdigest() != args.artifact_sha256:
                raise ValueError("Exact selected artifact hash differs")
            artifact_bytes.decode("utf-8", errors="strict")
    except (ValueError, OSError) as problem:
        parser.error(str(problem))

    sources = [ROOT / "android/app/src/main/java/com/asterion/control" / name for name in PRODUCT_SOURCES]
    sources.append(ROOT / "tests/native_control/ControlPcmCandidateJni.java")
    observed = sources + [Path(__file__).resolve()]
    hashes = {str(path.relative_to(ROOT)): sha(path) for path in observed}
    git = lambda *options: subprocess.check_output(["git", *options], cwd=ROOT, text=True).strip()
    identity = {"commit": git("rev-parse", "HEAD"), "tree": git("rev-parse", "HEAD^{tree}"),
                "trackedWorkingTreeDirty": bool(git("status", "--porcelain", "--untracked-files=no")),
                "javaAndHarnessSha256": hashes, "librarySha256": args.library_sha256, "jsonJarSha256": sha(jar)}
    with tempfile.TemporaryDirectory(prefix="control-pcm-eval-") as temporary:
        temp = Path(temporary)
        libdir = temp / "lib"
        libdir.mkdir()
        pinned = libdir / "libcontrol_intelligence.so"
        shutil.copyfile(library, pinned)
        if sha(pinned) != args.library_sha256:
            raise RuntimeError("Selected library changed while pinning evaluation bytes")
        selected_manifest = temp / "input-only.json"
        selected_manifest.write_bytes(manifest_bytes)
        selected_artifact = temp / "artifact.json"
        if artifact_bytes is not None:
            selected_artifact.write_bytes(artifact_bytes)
        compiler = [java, "-XX:-UsePerfData", "-m", "jdk.compiler/com.sun.tools.javac.Main", "-source", "17", "-target", "17",
                    "-encoding", "UTF-8", "-cp", str(jar), "-d", str(temp), *map(str, sources)]
        subprocess.run(compiler, cwd=ROOT, check=True)
        command = [java, "--enable-native-access=ALL-UNNAMED", "-XX:-UsePerfData", "-Djava.library.path=" + str(libdir),
                   "-cp", str(temp) + os.pathsep + str(jar), "com.asterion.control.ControlPcmCandidateJni",
                   str(selected_manifest), str(selected_artifact) if artifact_bytes is not None else "-",
                   args.artifact_sha256 or "-", str(pinned), args.library_sha256, str(args.chunk_samples)]
        started = time.monotonic()
        run = subprocess.run(command, cwd=ROOT, capture_output=True, text=True, timeout=max(120, len(manifest["cases"]) * 45))
        elapsed = time.monotonic() - started
        if run.returncode:
            write_json(report, {"schema": "asterion.control.pcm-candidate-jni-failure/1", "ok": False,
                               "sourceIdentity": identity, "exitCode": run.returncode, "stdout": run.stdout, "stderr": run.stderr}, private=True)
            raise RuntimeError("Actual JNI evaluation failed; diagnostics are in the private report")
        result = strict_json(run.stdout.strip().splitlines()[-1].encode("utf-8"))
        if result.get("schema") != "asterion.control.pcm-candidate-jni/1" or result.get("librarySha256") != args.library_sha256:
            raise RuntimeError("Unexpected actual-JNI report binding")
    if hashes != {str(path.relative_to(ROOT)): sha(path) for path in observed}:
        raise RuntimeError("Executed Java/harness source changed during evaluation")
    result["sourceIdentity"] = identity
    result["execution"] = {"compiler": compiler, "command": command, "wallSeconds": elapsed,
                           "peakCompilerAndJvmChildRssKiB": resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss,
                           "memoryScope": "peak of compiler/JVM children, not isolated native or device memory", "stderr": run.stderr}
    write_json(report, result, private=True)
    groups = {}
    for case in result["cases"]:
        group = groups.setdefault(case["language"], {"cases": 0, "completed": 0, "refused": 0, "candidateFinals": 0, "abstentions": 0})
        group["cases"] += 1
        group[case["outcome"]] += 1
        candidate = case.get("candidate")
        if isinstance(candidate, dict) and candidate.get("finalHypothesis") is not None:
            group["candidateFinals"] += 1
        else:
            group["abstentions"] += 1
    receipt = {"schema": "asterion.control.pcm-candidate-jni-execution/1", "ok": result["ok"],
               "startedAtUtc": result["startedAtUtc"], "completedAtUtc": result["completedAtUtc"],
               "sourceIdentity": identity, "artifactSha256": result["artifactSha256"], "librarySha256": result["librarySha256"],
               "inputManifestSha256": result["inputManifestSha256"], "privateReportSha256": sha(report),
               "mode": result["mode"], "chunkSamples": result["chunkSamples"], "byDeclaredLanguage": groups,
               "timingScope": result["timingScope"], "wallSeconds": elapsed,
               "referenceTextAccepted": False, "fittingPerformed": False, "humanRecognitionQualified": False,
               "physicalAudio": False, "androidExecuted": False, "corpusTextIncluded": False}
    if args.receipt:
        write_json(args.receipt.resolve(), receipt)
    print(json.dumps({"ok": result["ok"], "cases": len(result["cases"]), "privateReport": str(report),
                      "publicReceipt": str(args.receipt) if args.receipt else None,
                      "humanRecognitionQualified": False, "corpusTextPrinted": False}, indent=2))
    if not result["ok"]:
        raise RuntimeError("Evaluation qualification fence failed; inspect private evidence")


if __name__ == "__main__":
    main()
