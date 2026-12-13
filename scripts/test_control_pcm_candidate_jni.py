#!/usr/bin/env python3
"""Engineering-only qualification of the input-only Java/JNI evaluation harness."""
import argparse
import copy
import importlib.util
import json
from pathlib import Path
import shutil
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location("pcm_candidate_runner", ROOT / "scripts/run_control_pcm_candidate_jni.py")
runner = importlib.util.module_from_spec(spec)
spec.loader.exec_module(runner)


def all_keys(value):
    if isinstance(value, dict):
        return set(value) | set().union(*(all_keys(v) for v in value.values()))
    if isinstance(value, list):
        return set().union(*(all_keys(v) for v in value))
    return set()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--library", type=Path, required=True)
    parser.add_argument("--library-sha256", required=True)
    parser.add_argument("--json-jar", type=Path, required=True)
    parser.add_argument("--work", type=Path, required=True, help="fresh engineering artifact directory outside Git")
    parser.add_argument("--report", type=Path, required=True, help="fresh corpus-free test receipt")
    args = parser.parse_args()
    work = runner.outside_git(args.work / "probe").parent
    if work.exists() or args.report.exists():
        parser.error("Choose fresh engineering work and receipt paths")
    library, jar = args.library.resolve(strict=True), args.json_jar.resolve(strict=True)
    if runner.sha(library) != args.library_sha256:
        parser.error("Selected native library hash differs")
    work.mkdir(parents=True)
    java = shutil.which("java")
    classes = work / "classes"
    classes.mkdir()
    sources = [ROOT / "android/app/src/main/java/com/asterion/control" / f for f in runner.PRODUCT_SOURCES]
    sources += [ROOT / "tests/native_control" / f for f in ["ControlPcmCandidateJni.java", "ControlPcmCandidateHarnessTest.java", "ControlAcousticScorerJniTest.java"]]
    compiler = [java, "-XX:-UsePerfData", "-m", "jdk.compiler/com.sun.tools.javac.Main", "-source", "17", "-target", "17",
                "-encoding", "UTF-8", "-cp", str(jar), "-d", str(classes), *map(str, sources)]
    subprocess.run(compiler, check=True, cwd=ROOT)
    command = [java, "--enable-native-access=ALL-UNNAMED", "-XX:-UsePerfData", "-Djava.library.path=" + str(library.parent),
               "-cp", str(classes) + ":" + str(jar), "com.asterion.control.ControlPcmCandidateHarnessTest", str(work / "fixtures"), "native-fixtures"]
    run = subprocess.run(command, capture_output=True, text=True, timeout=120, check=True, cwd=ROOT)
    unit = json.loads(run.stdout.strip().splitlines()[-1])
    manifest_path = work / "fixtures/input-only.json"
    manifest = json.loads(manifest_path.read_text())
    checks = 0

    def check(value, why):
        nonlocal checks
        checks += 1
        if not value:
            raise AssertionError(why)

    def rejected(operation):
        nonlocal checks
        try:
            operation()
        except ValueError:
            checks += 1
            return
        raise AssertionError("Expected strict Python admission refusal")

    check(runner.validate_manifest(manifest) == manifest, "Valid input-only manifest changed")
    for field in ["reference", "transcript", "expected", "metadata"]:
        bad = copy.deepcopy(manifest)
        bad["cases"][0][field] = "FORBIDDEN-REFERENCE-SENTINEL"
        rejected(lambda: runner.validate_manifest(bad))
    bad = copy.deepcopy(manifest)
    bad["reference"] = "FORBIDDEN-REFERENCE-SENTINEL"
    rejected(lambda: runner.validate_manifest(bad))
    bad = copy.deepcopy(manifest)
    bad["cases"][0]["truncated"] = "true"
    rejected(lambda: runner.validate_manifest(bad))
    bad = copy.deepcopy(manifest)
    bad["cases"].append(bad["cases"][0])
    rejected(lambda: runner.validate_manifest(bad))
    rejected(lambda: runner.strict_json(b'{"same":1,"same":2}'))
    rejected(lambda: runner.strict_json(b'{"bad":NaN}'))
    rejected(lambda: runner.outside_git(ROOT / "forbidden-private-report.json"))

    pins = json.loads((work / "fixtures/engineering-fixture-pins.json").read_text())
    private, public = work / "candidates-private.json", work / "execution-public.json"
    evaluation = [sys.executable, str(ROOT / "scripts/run_control_pcm_candidate_jni.py"),
                  "--library", str(library), "--library-sha256", args.library_sha256, "--json-jar", str(jar),
                  "--artifact", str(work / "fixtures/engineering-artifact.json"), "--artifact-sha256", pins["artifactSha256"],
                  "--manifest", str(manifest_path), "--chunk-samples", "641", "--report", str(private), "--receipt", str(public)]
    evaluated = subprocess.run(evaluation, capture_output=True, text=True, timeout=180, check=True, cwd=ROOT)
    result, receipt = json.loads(private.read_text()), json.loads(public.read_text())
    check(result["ok"] and len(result["cases"]) == 6, "A negative case disappeared or fence failed")
    check(result["artifactSha256"] == pins["artifactSha256"] and result["librarySha256"] == args.library_sha256, "Selected bytes changed")
    check(result["startedAtUtc"].endswith("Z") and result["completedAtUtc"].endswith("Z"), "Missing exact UTC execution bounds")
    by_id = {row["id"]: row for row in result["cases"]}
    fresh = by_id["engineering-fresh-order"]
    check(fresh["outcome"] == "completed" and fresh["candidate"]["finalHypothesis"] == "éba", "Fresh engineering order was not derived from original PCM")
    check(fresh["candidate"]["evidenceKind"] == "synthetic_engineering", "Fixture became human evidence")
    check(fresh["timing"]["nativeFirstPartialMicros"] is not None and fresh["timing"]["firstPartialObservedNanos"] is not None, "Missing real native/host partial clocks")
    check(fresh["trace"][0]["firstSample"] == 0 and fresh["trace"][-1]["endSample"] == fresh["sourceSamples"], "Sample clock endpoints changed")
    check(all(a["endSample"] == b["firstSample"] for a, b in zip(fresh["trace"], fresh["trace"][1:])), "Chunk clock gap")
    for case in result["cases"]:
        if case["recognition"] is not None:
            check(case["recognition"]["transcript"] is None and not case["recognition"]["acquired"] and not case["recognition"]["finalSegment"], "Candidate became Recognition")
    for name in ["engineering-silence", "engineering-truncated"]:
        case = by_id[name]
        check(case["outcome"] == "completed" and case["candidate"]["finalHypothesis"] is None and case["candidate"]["abstention"], "Controlled negative did not abstain")
    for name in ["engineering-fr-binding-refusal", "engineering-hash-refusal", "engineering-rate-refusal"]:
        case = by_id[name]
        check(case["outcome"] == "refused" and case["error"] and case["candidate"] is None, "Admission negative not retained as refused observation")
    check(by_id["engineering-fr-binding-refusal"]["pcmSha256"] == fresh["pcmSha256"], "Language refusal lost original PCM identity")
    check(private.stat().st_mode & 0o777 == 0o600, "Private candidate report permissions differ")
    forbidden = {"candidate", "finalHypothesis", "partialHypothesis", "transcript", "reference", "wavPath", "id", "error"}
    check(not (all_keys(receipt) & forbidden), "Corpus-bearing field escaped into public receipt")
    check("éba" not in public.read_text() and "éba" not in evaluated.stdout, "Candidate text escaped private output")
    bad = copy.deepcopy(manifest)
    bad["cases"][0]["transcript"] = "FORBIDDEN-REFERENCE-SENTINEL"
    bad_path = work / "forbidden-input.json"
    bad_path.write_text(json.dumps(bad))
    invalid = evaluation.copy()
    invalid[invalid.index("--manifest") + 1] = str(bad_path)
    invalid[invalid.index("--report") + 1] = str(work / "must-not-exist.json")
    invalid[invalid.index("--receipt") + 1] = str(work / "must-not-exist-receipt.json")
    denied = subprocess.run(invalid, capture_output=True, text=True, timeout=10, cwd=ROOT)
    check(denied.returncode != 0 and not (work / "must-not-exist.json").exists(), "Reference-bearing input reached evaluation")
    check("FORBIDDEN-REFERENCE-SENTINEL" not in denied.stdout + denied.stderr, "Rejected input text escaped diagnostics")
    report = {"schema": "asterion.control.pcm-harness-qualification/1", "ok": True,
              "javaAdmissionChecks": unit["checks"], "pythonAndActualJniChecks": checks,
              "sourceRevision": subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip(),
              "sourceSha256": {str(p.relative_to(ROOT)): runner.sha(p) for p in sources + [Path(__file__).resolve(), ROOT / "scripts/run_control_pcm_candidate_jni.py"]},
              "librarySha256": args.library_sha256, "fixtureBoundary": "existing synthetic oscillator fitter and independently ordered PCM; zero human recordings",
              "humanRecognitionQualified": False, "actualJniExecution": receipt, "privateEngineeringReportSha256": runner.sha(private),
              "commands": {"compiler": compiler, "javaAdmissionsAndFixtures": command, "actualJniRunner": evaluation},
              "referenceInputsAccepted": False, "physicalAudio": False, "androidExecuted": False}
    runner.write_json(args.report.resolve(), report)
    print(json.dumps({"ok": True, "javaAdmissionChecks": unit["checks"], "pythonAndActualJniChecks": checks,
                      "report": str(args.report), "humanRecordings": 0}, indent=2))


if __name__ == "__main__":
    main()
