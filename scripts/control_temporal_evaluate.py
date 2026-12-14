#!/usr/bin/env python3
"""Evaluator-controlled PCM-only scoring of a frozen temporal candidate.

Run only in independent evaluator custody. No fit operation, tuning, candidate
selection or acceptance signing is available. Pins prove identity, not custody.
The current corpus adapter admits original English LibriSpeech only.
"""
from __future__ import annotations
import argparse
from collections import defaultdict
from pathlib import Path
import json
import subprocess
import tempfile
import sys
import control_acoustic_evidence as common
from acquire_control_speech_evidence import ensure_outside_checkout
from control_sequence_evidence import prepare
from control_temporal_evidence import exact_fresh_exclusions, invoke, read_json, OLD_EXCLUSIONS, OLD_EXCLUSION_PIN, PARTITION_FIELDS
from control_temporal_freeze import SCHEMA, check_policy, IDENTITIES
import control_temporal_confidence as confidence

SEAL = "asterion.control.temporal-evaluator-seal/1"
CASE_FIELDS = (*IDENTITIES, "audioSha256", "permissionId", "labelKind", "category", "spokenLanguage", "expectedDisposition", "truncated")
EXCLUSION_FIELDS = {"speakerId": "speakerIds", "chapterId": "chapterIds", "librivoxProjectId": "librivoxProjectIds",
                    "gutenbergBookId": "gutenbergBookIds", "sourceSha256": "sourceSha256", "pcmSha256": "pcmSha256",
                    "sourceRoot": "sourceRoots", "id": "clipIds"}
METRICS = ("substitutions", "deletions", "insertions", "errors", "referenceUnits", "hypothesisUnits")


def totals(cases):
    result = {}
    for key in ("word", "character"):
        t = {field: sum(row["metrics"][key][field] for row in cases) for field in METRICS}
        t["rate"] = t["errors"] / t["referenceUnits"] if t["referenceUnits"] else None
        result[key] = t
    result.update({"cases": len(cases), "exactMatches": sum(row["exactMatch"] for row in cases),
                   "coverage": sum(row["covered"] for row in cases) / len(cases) if cases else None})
    return result


def evaluate(a):
    for path in (a.freeze_dir, a.evaluator_plan, a.output_dir):
        ensure_outside_checkout(path)
    frozen = read_json(a.freeze_dir / "frozen.json", a.frozen_sha256)
    if frozen.get("schema") != SCHEMA or frozen.get("state") != "frozen_evaluation_candidate":
        common.fail("Exact frozen candidate required")
    candidate = frozen["candidate"]
    if candidate["language"] != "en" or common.file_sha(a.learner) != frozen["learnerSha256"]:
        common.fail("Exact evaluator executable and supported English source required")
    profile = invoke(a.learner, ["profile"], a.timeout)
    if profile != frozen["nativeProfile"]:
        common.fail("Frozen native source and numerical contract changed")
    inference = a.freeze_dir / "inference.bin"
    if invoke(a.learner, ["describe", inference, candidate["artifactSha256"]], a.timeout) != candidate:
        common.fail("Frozen inference, vocabulary, evidence or mechanism changed")
    verified = invoke(a.learner, ["verify-calibration", a.freeze_dir/"base-inference.bin", frozen["baseArtifactSha256"],
                                  inference, candidate["artifactSha256"]], a.timeout)
    pins = frozen["calibrationPins"]
    for name in ("fit-development-identities.json","calibration-identities.json","calibration-evidence.json","calibration-policy.json",
                 "gate.json","selection.json","calibration-replay.json"):
        common.read_pinned(a.freeze_dir/name, pins[name], {}, 64*1024*1024)
    cal_receipt = read_json(a.freeze_dir/"calibration-evidence.json", pins["calibration-evidence.json"], 16*1024*1024)
    cal_policy = read_json(a.freeze_dir/"calibration-policy.json", pins["calibration-policy.json"])
    selection = confidence.select(cal_receipt, cal_policy, pins["calibration-evidence.json"], pins["calibration-policy.json"])
    if (verified.get("gate") != selection["gate"] or selection != read_json(a.freeze_dir/"selection.json", pins["selection.json"], 16*1024*1024)
            or selection["gate"] != read_json(a.freeze_dir/"gate.json", pins["gate.json"])
            or cal_receipt["fitDevelopmentIdentitySha256"] != frozen["fitDevelopmentIdentitySha256"]
            or cal_receipt["exclusionsSha256"] != frozen["exclusionsSha256"]
            or cal_receipt["nativeInputsSha256"] != profile["nativeInputsSha256"]
            or cal_receipt["artifactSha256"] != frozen["baseArtifactSha256"]):
        common.fail("Frozen development gate or receipt cannot be reproduced")
    replay = read_json(a.freeze_dir/"calibration-replay.json", pins["calibration-replay.json"])
    if (replay["artifactSha256"] != candidate["artifactSha256"] or replay["matchesSelection"] is not True
            or set(replay["actualAcceptedCaseIds"]) != set(selection["acceptedCaseIds"])):
        common.fail("Frozen native calibration replay missing or inconsistent")
    common.read_pinned(a.freeze_dir/"calibrated-development.json", frozen["calibratedDevelopmentSha256"], {}, 64*1024*1024)
    common.read_pinned(a.freeze_dir / "evidence.json", candidate["evidenceSha256"], {}, 64 * 1024 * 1024)
    common.read_pinned(a.freeze_dir / "checkpoint-manifest.json", frozen["checkpointManifestSha256"], {}, 64 * 1024)
    policy = read_json(a.freeze_dir / "policy.json", frozen["policySha256"]); check_policy(policy, candidate["language"])
    exclusions = exact_fresh_exclusions(a.freeze_dir / "exclusions.json", frozen["exclusionsSha256"])
    old = read_json(OLD_EXCLUSIONS, OLD_EXCLUSION_PIN)
    partitions = read_json(a.freeze_dir / "fit-development-identities.json", frozen["fitDevelopmentIdentitySha256"], 64 * 1024 * 1024)
    disallowed = {field: {row[field] for purpose in ("fit", "development") for row in partitions[purpose]} for field in PARTITION_FIELDS}
    calibrated = read_json(a.freeze_dir/"calibration-identities.json", pins["calibration-identities.json"], 64*1024*1024)
    if ({r["id"] for r in calibrated} != {r["id"] for r in cal_receipt["cases"]} or len(calibrated)!=len(cal_receipt["cases"])):
        common.fail("Calibration identity coverage changed")
    for row in calibrated:
        if any(row[field] in disallowed[field] for field in PARTITION_FIELDS):
            common.fail("Frozen calibration overlaps fit/development")
    for field in PARTITION_FIELDS:
        disallowed[field].update(r[field] for r in calibrated)
    plan = read_json(a.evaluator_plan, a.evaluator_plan_sha256)
    common.keys(plan, {"schema", "frozenSha256", "sealedIdentityManifest", "sealedIdentityManifestSha256", "shards"})
    if (plan["schema"] != "asterion.control.temporal-evaluator-plan/1" or plan["frozenSha256"] != a.frozen_sha256
            or plan["sealedIdentityManifestSha256"] != frozen["sealedEvaluationManifestSha256"]):
        common.fail("Evaluator must use the exact previously sealed identity manifest")
    base = a.evaluator_plan.resolve().parent
    seal = read_json(common.local_path(base, plan["sealedIdentityManifest"]), plan["sealedIdentityManifestSha256"])
    common.keys(seal, {"schema", "dataset", "datasetRevision", "language", "cases"})
    if (seal["schema"], seal["dataset"], seal["datasetRevision"], seal["language"]) != (
            SEAL, exclusions["dataset"], exclusions["datasetRevision"], candidate["language"]):
        common.fail("Evaluator seal contract differs")
    expected = {}
    for row in seal["cases"]:
        common.keys(row, set(CASE_FIELDS))
        if row["id"] in expected or any(row[field] in disallowed[field] for field in PARTITION_FIELDS):
            common.fail("Evaluation identity overlaps fitting/development or duplicates a case")
        for field, exclusion in EXCLUSION_FIELDS.items():
            if row[field] in old[exclusion] or row[field] not in exclusions[exclusion]:
                common.fail("Historical evaluation reuse or previously unsealed new source")
        expected[row["id"]] = row
    if not expected or len(expected) > 10000:
        common.fail("Bounded nonempty sealed evaluator cases required")
    seen = set()
    seen_original = {field: set() for field in ("sourceSha256", "pcmSha256", "sourceRoot")}
    # Validate all identities, permissions, source bytes and exclusion dimensions
    # before any inference. Reopen exact pinned shards under evaluator custody.
    shards = []
    for shard in plan["shards"]:
        common.keys(shard, {"manifest", "permissions", "manifestSha256", "permissionsSha256"})
        mf = common.local_path(base, shard["manifest"]); grants = common.local_path(base, shard["permissions"])
        prepared = prepare(mf, grants, "evaluation")
        if (prepared.manifest_sha256 != shard["manifestSha256"] or prepared.permissions_sha256 != shard["permissionsSha256"]
                or prepared.manifest["language"] != candidate["language"] or prepared.manifest["evidenceKind"] != "human"
                or prepared.manifest["sealedEvaluationManifestSha256"] != frozen["sealedEvaluationManifestSha256"]
                or prepared.manifest["evaluatorExclusionsSha256"] != frozen["exclusionsSha256"]):
            common.fail("Evaluator source, permission or seal differs")
        for case in prepared.cases:
            row = case.item
            if row["category"] == "unsupported_speech":
                common.fail("The English-only source adapter cannot attest genuine unsupported-language human speech; separate source admission required")
            if row["id"] in seen or row["id"] not in expected or {field: row[field] for field in CASE_FIELDS} != expected[row["id"]]:
                common.fail("Evaluator input differs from pre-fit sealed identity")
            seen.add(row["id"])
            for field, values in seen_original.items():
                if row[field] in values: common.fail("Duplicate original in evaluator shards")
                values.add(row[field])
        common.verify_unchanged(prepared); shards.append((mf, grants, shard))
    if seen != set(expected): common.fail("Evaluator cases do not exactly cover the sealed manifest")
    a.output_dir.mkdir(parents=True, exist_ok=False)
    cases = []
    for mf, grants, shard in shards:
        prepared = prepare(mf, grants, "evaluation")
        if (prepared.manifest_sha256, prepared.permissions_sha256) != (shard["manifestSha256"], shard["permissionsSha256"]):
            common.fail("Evaluator shard changed before scoring")
        for case in prepared.cases:
            row = case.item
            with tempfile.TemporaryDirectory(dir=a.output_dir) as d:
                pcm = Path(d) / "observed.pcm"
                common.write_new(pcm, case.pcm, raw=True)
                result = invoke(a.learner, ["infer", inference, candidate["artifactSha256"], pcm, 2048,
                                            "truncated" if row["truncated"] else "complete"], a.timeout)
            if (result["pcmSha256"] != row["pcmSha256"] or result["artifactSha256"] != candidate["artifactSha256"]
                    or result["observedSamples"] != row["endSample"] or result["state"] != "fitted_unaccepted"):
                common.fail("Native inference changed the frozen artifact or original PCM")
            hypothesis = result.get("finalHypothesis")
            cases.append({"id": row["id"], "speakerId": row["speakerId"], "sourceGroup": row["sourceGroup"],
                          "category": row["category"], "spokenLanguage": row["spokenLanguage"],
                          "referenceSha256": row["transcriptSha256"],
                          "hypothesisSha256": common.sha(hypothesis.encode("utf-8")) if hypothesis is not None else None,
                          "metrics": common.error_metrics(case.transcript, hypothesis),
                          "covered": bool(hypothesis and hypothesis.strip()), "exactMatch": hypothesis is not None and hypothesis == case.transcript,
                          "abstention": result.get("abstention"), "elapsedMicros": result["elapsedMicros"],
                          "realTimeFactor": result["elapsedMicros"] / (row["endSample"] / 16000 * 1000000),
                          "meanBlankPosterior": result.get("meanBlankPosterior"), "sequenceLogMargin": result.get("sequenceLogMargin")})
        common.verify_unchanged(prepared)
    positive = [c for c in cases if c["category"] == "speech" and c["spokenLanguage"] == candidate["language"]]
    negative = [c for c in cases if c["category"] != "speech"]
    aggregate = totals(positive)
    groups = {speaker: totals([c for c in positive if c["speakerId"] == speaker]) for speaker in sorted({c["speakerId"] for c in positive})}
    negative_rate = sum(c["covered"] for c in negative) / len(negative) if negative else None
    negative_categories = {c["category"] for c in negative}
    missing = sorted(set(policy["requiredNegativeCategories"]) - negative_categories)
    targets_pass = (len(positive) >= policy["minimumSpeechCases"] and len(groups) >= policy["minimumSpeakers"]
                    and len({c["sourceGroup"] for c in positive}) >= policy["minimumWorks"]
                    and aggregate["word"]["rate"] is not None and aggregate["word"]["rate"] <= policy["maximumWer"]
                    and aggregate["character"]["rate"] is not None and aggregate["character"]["rate"] <= policy["maximumCer"]
                    and aggregate["coverage"] >= policy["minimumCoverage"] and len(negative) >= policy["minimumNegativeCases"]
                    and negative_rate is not None and negative_rate <= policy["maximumNegativeFalseAcceptance"] and not missing
                    and any(c["category"]=="unsupported_speech" for c in negative))
    report = {"schema": "asterion.control.temporal-evaluation-receipt/1", "frozenSha256": a.frozen_sha256,
              "artifactSha256": candidate["artifactSha256"], "policySha256": frozen["policySha256"],
              "sealedEvaluationManifestSha256": frozen["sealedEvaluationManifestSha256"], "language": candidate["language"],
              "cases": cases, "ordinarySpeech": aggregate, "bySpeaker": groups, "negativeCases": len(negative),
              "negativeFalseAcceptanceRate": negative_rate, "missingNegativeCategories": missing, "genuineUnsupportedHumanSpeechAvailable":False,
              "prespecifiedTargetsPassed": targets_pass,
              "scope": "standalone native PCM executable; no JNI, physical device, first partial latency or peak memory qualification",
              "independence": "exact identity disjointness checked; separate evaluator custody and authority must be attested externally",
              "state": "evaluated_unaccepted", "recognitionAcquired": False, "productionActivation": False}
    return {"reportSha256": common.write_new(a.output_dir / "evaluation.json", report), "report": report}


def main():
    p = argparse.ArgumentParser(description=__doc__)
    for name in ("freeze-dir", "evaluator-plan", "learner", "output-dir"):
        p.add_argument("--" + name, required=True, type=Path)
    for name in ("frozen-sha256", "evaluator-plan-sha256"):
        p.add_argument("--" + name, required=True)
    p.add_argument("--timeout", type=float, default=1800)
    try:
        a = p.parse_args(); a.learner = a.learner.resolve(strict=True); print(json.dumps(evaluate(a)))
    except (ValueError, OSError, KeyError, TypeError, subprocess.SubprocessError) as error:
        print(json.dumps({"error": str(error), "recognitionAcquired": False}), file=sys.stderr); return 2
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
