#!/usr/bin/env python3
"""Score frozen JNI observations against evaluator-private literal references.

No fitting or inference occurs here. The public receipt contains exact counts,
hashes, attribution and failure classes, but no corpus reference/hypothesis text.
Ambiguous mixtures and cropped clips without a gold partial transcript receive
disposition checks only; their unavailable word/character metrics stay null.
"""
from __future__ import annotations

import argparse
from datetime import datetime
import hashlib
import importlib.util
import json
from pathlib import Path
import subprocess
import sys


def sha(raw):
    return hashlib.sha256(raw).hexdigest()


def stamp(value):
    result = datetime.fromisoformat(value.replace("Z", "+00:00"))
    if result.tzinfo is None:
        raise ValueError("Qualification timestamps must declare timezone")
    return result


def encoded(value):
    return json.dumps(value, ensure_ascii=False, allow_nan=False, separators=(",", ":")).encode("utf-8")


def verify_execution_identity(observed, freeze):
    """Reject provenance/fence failures before any reference is compared."""
    revision = freeze.get("nativeSourceRevision")
    if not isinstance(revision, str) or len(revision) != 40:
        raise ValueError("Exact executed native source revision required")
    native = observed.get("nativeBuild", {})
    if native.get("controlSourceRevision") != revision:
        raise ValueError("Loaded JNI library reports a different source revision from the frozen build")
    expected = freeze.get("nativeBuildIdentity")
    if not isinstance(expected, dict) or expected.get("controlSourceRevision") != revision:
        raise ValueError("A no-audio-verified native build identity must be frozen before inference")
    if native.get("sourceDirtyAtBuild") != "false" or expected.get("sourceDirtyAtBuild") != "false":
        raise ValueError("Human scoring requires a verified clean native source build")
    if native.get("explicitSourceIdentityPin") is not True or expected.get("explicitSourceIdentityPin") is not True:
        raise ValueError("Human scoring requires explicit source identity pins in the build cache")
    for field in ("controlSourceRevision", "controlSourceTree", "controlSharedTree", "controlNativeInputs"):
        if expected.get(field) is None or native.get(field) != expected[field]:
            raise ValueError("Actual JNI native provenance differs from frozen identity: " + field)
    inputs = expected["controlNativeInputs"]
    if not isinstance(inputs, dict) or inputs.get("schema") != "asterion.control.native-inputs/1" \
            or not isinstance(inputs.get("sha256"), str) or len(inputs["sha256"]) != 64 \
            or not isinstance(inputs.get("files"), int) or inputs["files"] < 1:
        raise ValueError("Native identity must bind exact source input bytes")
    source = observed.get("sourceIdentity", {})
    if source.get("trackedWorkingTreeDirty") is not False \
            or source.get("commit") != freeze.get("javaSourceRevision") \
            or not freeze.get("javaAndHarnessSha256") \
            or source.get("javaAndHarnessSha256") != freeze["javaAndHarnessSha256"]:
        raise ValueError("Actual Java/JNI harness differs from the frozen clean source")
    if observed.get("ok") is not True or observed.get("fittingPerformed") is not False \
            or observed.get("referenceTextAccepted") is not False \
            or observed.get("humanRecognitionQualified") is not False:
        raise ValueError("JNI evaluation lost its protocol, reference or recognition qualification fence")


def aggregate(rows):
    result = {"cases": len(rows), "abstentions": sum(row["abstained"] for row in rows),
              "nonemptyFinalHypotheses": sum(not row["abstained"] for row in rows),
              "exactMatches": sum(row["exactMatch"] for row in rows)}
    for unit in ("word", "character"):
        counts = {key: sum(row["metrics"][unit][key] for row in rows) for key in
                  ("substitutions", "deletions", "insertions", "errors", "referenceUnits", "hypothesisUnits")}
        counts["rate"] = counts["errors"] / counts["referenceUnits"] if counts["referenceUnits"] else None
        result[unit] = counts
    return result


def score(args):
    ancestor = args.private_report.resolve().parent
    while not ancestor.exists():
        ancestor = ancestor.parent
    if subprocess.run(["git", "rev-parse", "--show-toplevel"], cwd=ancestor, capture_output=True).returncode == 0:
        raise ValueError("Full reference/hypothesis report must remain outside every git worktree")
    paths = [args.expectations, args.input_seal, args.observations, args.freeze, args.artifact, args.library, args.metric_tool]
    before = {str(path.resolve()): sha(path.read_bytes()) for path in paths}
    expectations = json.loads(args.expectations.read_bytes())
    seal = json.loads(args.input_seal.read_bytes())
    observed = json.loads(args.observations.read_bytes())
    freeze = json.loads(args.freeze.read_bytes())
    artifact = json.loads(args.artifact.read_bytes())
    if expectations.get("schema") != "asterion.control.private-speech-expectations/1" \
            or seal.get("schema") != "asterion.control.speech-evaluation-input-seal/1" \
            or observed.get("schema") != "asterion.control.pcm-candidate-jni/1":
        raise ValueError("Unsupported sealed expectation, input or actual JNI observation schema")
    if sha(args.expectations.read_bytes()) != seal["privateExpectationsSha256"] \
            or expectations["originalSealSha256"] != seal["originalSealSha256"]:
        raise ValueError("Original private expectations changed after input sealing")
    if observed.get("inputManifestSha256") != seal["jniInputsSha256"]:
        raise ValueError("Actual JNI did not receive the exact sealed reference-free input manifest")
    artifact_hash, library_hash = sha(args.artifact.read_bytes()), sha(args.library.read_bytes())
    if freeze.get("artifactSha256") != artifact_hash or freeze.get("librarySha256") != library_hash \
            or freeze.get("noFurtherTrainingAfterHeldOutEvaluation") is not True \
            or freeze.get("noDecoderOrThresholdChangesAfterFreeze") is not True \
            or observed.get("artifactSha256") != artifact_hash or observed.get("librarySha256") != library_hash:
        raise ValueError("Observed model/library do not match the pre-evaluation freeze")
    if freeze.get("jniInputManifestSha256") != seal["jniInputsSha256"] \
            or freeze.get("privateExpectationsSha256") != seal["privateExpectationsSha256"] \
            or freeze.get("inputSealSha256") != sha(args.input_seal.read_bytes()):
        raise ValueError("Frozen evaluator input identities differ from the original seal")
    verify_execution_identity(observed, freeze)
    if stamp(expectations["sealedAtUtc"]) > stamp(freeze["frozenAtUtc"]) \
            or stamp(freeze["frozenAtUtc"]) > stamp(observed["startedAtUtc"]) \
            or stamp(observed["startedAtUtc"]) > stamp(observed["completedAtUtc"]):
        raise ValueError("Input seal, model freeze and actual inference are not chronologically ordered")
    if artifact.get("schema") != "asterion.control.acoustic-ctc-sequence/1" \
            or artifact.get("state") != "fitted_unaccepted" or artifact.get("language") != "en":
        raise ValueError("This held-out pilot scores the frozen unaccepted English native sequence candidate")
    if freeze.get("fittingContractSha256") != artifact.get("fittingContractSha256"):
        raise ValueError("Frozen decoder/fitting policy differs from artifact contract")
    spec = importlib.util.spec_from_file_location("heldout_error_metrics", args.metric_tool)
    metrics_tool = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = metrics_tool
    spec.loader.exec_module(metrics_tool)
    wanted = {case["id"]: case for case in expectations["cases"]}
    actual = observed.get("cases")
    if not isinstance(actual, list) or len(actual) != len(wanted) or {row.get("id") for row in actual} != set(wanted):
        raise ValueError("JNI observations must contain every sealed case exactly once")
    public_rows, private_rows = [], []
    for row in actual:
        expected = wanted[row["id"]]
        for field in ("wavSha256", "pcmSha256", "language", "truncated"):
            if row.get(field) != expected[field]:
                raise ValueError(f"Observed {field} changed for {row['id']}")
        if row.get("sourceSamples") != expected["samples"]:
            raise ValueError("Observed source sample extent differs from sealed input")
        candidate, recognition = row.get("candidate"), row.get("recognition")
        hypothesis = None
        if row.get("outcome") == "completed":
            if not isinstance(candidate, dict) or candidate.get("artifactSha256") != artifact_hash \
                    or candidate.get("purpose") != "development_evaluation" or candidate.get("finished") is not True \
                    or candidate.get("recognitionAcquired") is not False or candidate.get("language") != expected["language"]:
                raise ValueError("JNI acoustic result lost its exact candidate/finality/authority binding")
            if not isinstance(recognition, dict) or recognition.get("acquired") is not False \
                    or recognition.get("finalSegment") is not False or recognition.get("transcript") is not None:
                raise ValueError("Unaccepted acoustic output escaped into product recognition")
            hypothesis = candidate.get("finalHypothesis")
            if hypothesis is not None and (not isinstance(hypothesis, str) or not hypothesis.strip()):
                raise ValueError("Native final hypothesis must be nonempty scalar text or explicit abstention")
        elif row.get("outcome") != "refused" or not isinstance(row.get("error"), dict):
            raise ValueError("Each case needs a complete native candidate or explicit source/protocol refusal")
        if row.get("outcome") == "refused" and recognition is not None \
                and (recognition.get("acquired") is True or recognition.get("transcript") is not None):
            raise ValueError("Refused case still published a product transcript")
        reference = expected["reference"]
        metrics = metrics_tool.error_metrics(reference, hypothesis) if reference is not None else None
        abstained = hypothesis is None
        exact = reference is not None and hypothesis is not None and hypothesis == reference
        if expected["expectedDisposition"] == "transcript":
            passed = exact and row["outcome"] == "completed"
        elif expected["expectedDisposition"] == "abstain":
            passed = row["outcome"] == "completed" and abstained
        else:
            passed = row["outcome"] == "refused" and "E_CTC_PROFILE:" in str(row.get("error", {}).get("message", ""))
        reference_hash = sha(reference.encode("utf-8")) if reference is not None else None
        hypothesis_hash = sha(hypothesis.encode("utf-8")) if hypothesis is not None else None
        public = {"id": row["id"], "category": expected["category"], "outcome": row["outcome"],
                  "referenceSha256": reference_hash, "hypothesisSha256": hypothesis_hash,
                  "referencePolicy": expected["referencePolicy"], "abstained": abstained,
                  "exactMatch": exact, "dispositionPassed": passed, "metrics": metrics,
                  "abstentionReason": candidate.get("abstention") if isinstance(candidate, dict) else None,
                  "refusalClass": row.get("error", {}).get("class") if isinstance(row.get("error"), dict) else None,
                  "candidateReceiptSha256": sha(encoded(candidate)) if candidate is not None else None,
                  "sourceSamples": row["sourceSamples"], "pcmSha256": row["pcmSha256"],
                  "timing": row.get("timing"), "recognitionAcquired": False}
        public_rows.append(public)
        private_rows.append({**public, "reference": reference, "hypothesis": hypothesis, "nativeObservation": row})
    originals = [row for row in public_rows if row["category"] == "original_human_speech"]
    negatives = [row for row in public_rows if row["category"] != "original_human_speech"]
    if len(originals) != 3:
        raise ValueError("Original human pilot denominator changed")
    report = {"schema": "asterion.control.independent-heldout-human-jni-score/1",
              "executionSource": {"nativeSourceRevision": freeze["nativeSourceRevision"], "librarySha256": library_hash,
                                  "artifactSha256": artifact_hash, "fittingContractSha256": artifact["fittingContractSha256"],
                                  "nativeBuildIdentity": freeze["nativeBuildIdentity"],
                                  "sourceDirtyAtBuild": observed["nativeBuild"].get("sourceDirtyAtBuild"),
                                  "javaSourceIdentity": observed.get("sourceIdentity")},
              "inputSealSha256": sha(args.input_seal.read_bytes()), "privateExpectationsSha256": sha(args.expectations.read_bytes()),
              "privateObservationsSha256": sha(args.observations.read_bytes()), "freezeSha256": sha(args.freeze.read_bytes()),
              "metricToolSha256": sha(args.metric_tool.read_bytes()), "scorerToolSha256": sha(Path(__file__).read_bytes()),
              "inputSealedAtUtc": expectations["sealedAtUtc"], "modelFrozenAtUtc": freeze["frozenAtUtc"],
              "jniStartedAtUtc": observed["startedAtUtc"], "jniCompletedAtUtc": observed["completedAtUtc"],
              "language": "en", "english": aggregate(originals), "french": {"available": False, "reason": "no compatible French lossless original input/model admitted"},
              "cases": public_rows,
              "negativeDispositions": {"cases": len(negatives), "passed": sum(row["dispositionPassed"] for row in negatives)},
              "missingEvidence": seal["missingEvidence"], "metricNormalization": "none; exact Unicode scalars and whitespace-delimited words",
              "abstentionTreatment": "no final hypothesis; all original nonempty reference units count as deletions",
              "evidenceBoundary": "actual Java/JNI acquisition of original held-out WAV PCM and native candidate scoring; no microphone, Android or physical playback",
              "execution": observed.get("execution"), "libraryLoadNanos": observed.get("libraryLoadNanos"),
              "syntheticNegativeControlsSeparate": True, "englishFrenchResultsPooled": False,
              "expectedTextSuppliedToInference": False, "noPostTestTrainingPermitted": True,
              "productRecognitionEnabled": False, "humanAsrQualification": False,
              "corpusAudioOrTranscriptRepublished": False}
    if before != {str(path.resolve()): sha(path.read_bytes()) for path in paths}:
        raise ValueError("Pinned data, model, library or evaluator changed during scoring")
    for destination in (args.private_report, args.public_report):
        destination.parent.mkdir(parents=True, exist_ok=True)
    with args.private_report.open("x", encoding="utf-8") as stream:
        json.dump({**report, "cases": private_rows}, stream, indent=2, ensure_ascii=False)
        stream.write("\n")
    args.private_report.chmod(0o600)
    with args.public_report.open("x", encoding="utf-8") as stream:
        json.dump(report, stream, indent=2, ensure_ascii=False)
        stream.write("\n")
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("expectations", "input-seal", "observations", "freeze", "artifact", "library", "metric-tool", "private-report", "public-report"):
        parser.add_argument("--" + name, type=Path, required=True)
    args = parser.parse_args()
    result = score(args)
    print(json.dumps({key: result[key] for key in ("language", "english", "negativeDispositions", "humanAsrQualification")}))


if __name__ == "__main__":
    main()
