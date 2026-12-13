#!/usr/bin/env python3
"""Freeze a development-selected candidate without accessing evaluator inputs."""
from __future__ import annotations
import argparse
from datetime import datetime, timezone
from pathlib import Path
import math
import subprocess
import sys
import json
import control_acoustic_evidence as common
from acquire_control_speech_evidence import ensure_outside_checkout
from control_temporal_evidence import exact_fresh_exclusions, invoke, read_json, scan, PARTITION_FIELDS, evidence_matches, make_spec, extension_base

SCHEMA = "asterion.control.temporal-frozen-candidate/1"
POLICY = "asterion.control.speech-evaluation-policy/1"
IDENTITIES = (*PARTITION_FIELDS, "transcriptSha256", "startSample", "endSample")


def check_policy(policy, language):
    common.keys(policy, {"schema", "language", "intendedScope", "developmentMaxWer", "developmentMinCoverage",
                         "minimumSpeechCases", "minimumSpeakers", "minimumWorks", "maximumWer", "maximumCer",
                         "minimumCoverage", "minimumNegativeCases", "maximumNegativeFalseAcceptance",
                         "requiredNegativeCategories"})
    if policy["schema"] != POLICY or policy["language"] != language or not isinstance(policy["intendedScope"], str) or not policy["intendedScope"]:
        common.fail("Explicit frozen language and scope policy required")
    for field in ("developmentMaxWer", "developmentMinCoverage", "maximumWer", "maximumCer",
                  "minimumCoverage", "maximumNegativeFalseAcceptance"):
        value = policy[field]
        if type(value) not in (int, float) or not math.isfinite(value) or not 0 <= value <= 1:
            common.fail("Invalid frozen policy rate: " + field)
    for field in ("minimumSpeechCases", "minimumSpeakers", "minimumWorks", "minimumNegativeCases"):
        common.integer(policy[field], field, 1, 100000)
    if not isinstance(policy["requiredNegativeCategories"], list) or not policy["requiredNegativeCategories"] or any(
            x not in common.CATEGORIES or x == "speech" for x in policy["requiredNegativeCategories"]):
        common.fail("Explicit negative-category requirements required")


def freeze(a):
    for p in (a.checkpoint, a.output_dir, a.plan, a.development_report):
        ensure_outside_checkout(p)
    plan_raw = common.read_pinned(a.plan, a.plan_sha256, {}, 4 * 1024 * 1024)
    plan = common.parse_json(plan_raw)
    if plan["language"] != "en":
        common.fail("French corpus admission is not implemented by this adapter")
    if common.file_sha(a.learner) != plan["learnerSha256"]:
        common.fail("Native executable differs from development learning plan")
    base = a.plan.resolve().parent
    exclusions_path = common.local_path(base, plan["exclusions"])
    work_map = common.local_path(base, plan["workMap"])
    exclusions = exact_fresh_exclusions(exclusions_path, plan["exclusionsSha256"])
    metadata, _, vocabulary = scan(plan, base, exclusions_path, work_map)
    profile = invoke(a.learner, ["profile"], a.timeout)
    spec = make_spec(plan, vocabulary)
    _, _, _, plan_start_updates, plan_start_visits = extension_base(plan, base, metadata, spec, profile, a)
    description = invoke(a.learner, ["describe", a.checkpoint / "inference.bin",
                                      read_json(a.checkpoint / "manifest.json", a.manifest_sha256)["inferenceSha256"]], a.timeout)
    manifest_raw = common.read_pinned(a.checkpoint / "manifest.json", a.manifest_sha256, {}, 64 * 1024)
    manifest = common.parse_json(manifest_raw)
    if (manifest["planSha256"] != a.plan_sha256 or manifest["exclusionsSha256"] != plan["exclusionsSha256"]
            or manifest["nativeInputsSha256"] != profile["nativeInputsSha256"]
            or description["nativeInputsSha256"] != profile["nativeInputsSha256"]
            or manifest["updates"] != description["trainingUpdates"] or manifest["updates"] <= manifest.get("planStartUpdates", 0)
            or manifest["evidenceSha256"] != description["evidenceSha256"] or description["language"] != plan["language"]
            or description["vocabularySha256"] != common.sha(common.encoded(vocabulary))
            or description["spec"] != spec or manifest.get("planStartUpdates", 0) != plan_start_updates
            or manifest.get("planStartVisits", 0) != plan_start_visits
            or profile["sourceDirty"] != "false" or profile["explicitSourcePin"] != "true"):
        common.fail("Fitted checkpoint, native source or plan identity changed")
    policy_raw = common.read_pinned(a.policy, a.policy_sha256, {}, 64 * 1024)
    policy = common.parse_json(policy_raw); check_policy(policy, plan["language"])
    report = read_json(a.development_report, a.development_report_sha256, 64 * 1024 * 1024)
    if (report.get("artifactSha256") != manifest["inferenceSha256"] or report.get("updates") != manifest["updates"]
            or report.get("language") != plan["language"] or report.get("recognitionAcquired") is not False
            or report.get("schema") != "asterion.control.temporal-development/1"
            or report["word"]["rate"] is None or report["word"]["rate"] > policy["developmentMaxWer"]
            or report["coverage"] < policy["developmentMinCoverage"]):
        common.fail("Do not expose a candidate that has not passed the prespecified development readiness gate")
    expected = {row["id"]: row for row in metadata["development"]}
    if len(report["cases"]) != len(expected) or {row["id"] for row in report["cases"]} != set(expected) or any(
            row["pcmSha256"] != expected[row["id"]]["pcmSha256"] for row in report["cases"]):
        common.fail("Development report must cover the exact declared development partition")
    evidence_raw = common.read_pinned(a.checkpoint / "evidence.json", manifest["evidenceSha256"], {}, 64 * 1024 * 1024)
    evidence = common.parse_json(evidence_raw)
    fits = {row["id"]: row for row in metadata["fit"]}
    if not evidence or not evidence_matches(evidence, fits):
        common.fail("Freeze requires complete exact fitting-plan evidence, including inherited sources")
    inference = common.read_pinned(a.checkpoint / "inference.bin", manifest["inferenceSha256"], {}, 1024 * 1024)
    identities = {purpose: [{field: row[field] for field in IDENTITIES} for row in rows] for purpose, rows in metadata.items()}
    a.output_dir.mkdir(parents=True, exist_ok=False)
    identity_pin = common.write_new(a.output_dir / "fit-development-identities.json", identities)
    common.write_new(a.output_dir / "inference.bin", inference, raw=True)
    common.write_new(a.output_dir / "evidence.json", evidence_raw, raw=True)
    common.write_new(a.output_dir / "policy.json", policy_raw, raw=True)
    common.write_new(a.output_dir / "checkpoint-manifest.json", manifest_raw, raw=True)
    common.write_new(a.output_dir / "exclusions.json", common.read_pinned(exclusions_path, plan["exclusionsSha256"], {}, 1024*1024), raw=True)
    record = {"schema": SCHEMA, "frozenAtUtc": datetime.now(timezone.utc).isoformat(),
              "candidate": description, "nativeProfile": profile, "learnerSha256": plan["learnerSha256"],
              "planSha256": a.plan_sha256, "checkpointManifestSha256": a.manifest_sha256,
              "developmentReportSha256": a.development_report_sha256, "policySha256": a.policy_sha256,
              "fitDevelopmentIdentitySha256": identity_pin, "exclusionsSha256": plan["exclusionsSha256"],
              "sealedEvaluationManifestSha256": exclusions["sealedManifestSha256"],
              "recognitionAcquired": False, "state": "frozen_evaluation_candidate",
              "independentHumanQualification": False, "productionActivation": False}
    pin = common.write_new(a.output_dir / "frozen.json", record)
    return {"frozenSha256": pin, "record": record}


def main():
    p = argparse.ArgumentParser(description=__doc__)
    for name in ("plan", "checkpoint", "learner", "policy", "development-report", "output-dir"):
        p.add_argument("--" + name, required=True, type=Path)
    for name in ("plan-sha256", "manifest-sha256", "policy-sha256", "development-report-sha256"):
        p.add_argument("--" + name, required=True)
    p.add_argument("--timeout", type=float, default=1800)
    try:
        a = p.parse_args(); a.learner = a.learner.resolve(strict=True); print(json.dumps(freeze(a)))
    except (common.EvidenceError, OSError, KeyError, TypeError, subprocess.SubprocessError) as error:
        print(json.dumps({"error": str(error), "recognitionAcquired": False}), file=sys.stderr); return 2
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
