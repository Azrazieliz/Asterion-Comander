#!/usr/bin/env python3
"""Collect and replay development-only calibration on separate authorized shards.

The existing verified English adapter supplies source authority. It does NOT
admit genuine other-language human speech. No relabeling of English or
synthetic speech is permitted to satisfy a human unsupported-language gate.
"""
from pathlib import Path
import tempfile
import control_acoustic_evidence as common
from acquire_control_speech_evidence import ensure_outside_checkout
from control_sequence_evidence import prepare
from control_temporal_evidence import invoke, PARTITION_FIELDS, read_json
import control_temporal_confidence as confidence

PLAN = "asterion.control.temporal-calibration-plan/1"
IDENTITIES = (*PARTITION_FIELDS, "transcriptSha256", "startSample", "endSample")
EXCLUSION_FIELDS = dict(zip(PARTITION_FIELDS,
    ("speakerIds", "gutenbergBookIds", "chapterIds", "librivoxProjectIds",
     "gutenbergBookIds", "sourceSha256", "pcmSha256", "sourceRoots", "clipIds")))
# sourceGroup is a prefixed work identity, checked separately as such.
EXCLUSION_FIELDS.pop("sourceGroup")
EDIT_FIELDS = ("substitutions", "deletions", "insertions", "referenceUnits", "hypothesisUnits")


def collect_and_bind(a, plan, metadata, manifest, profile, exclusions_path, work_map, workdir, identity_pin):
    ensure_outside_checkout(a.calibration_plan)
    ensure_outside_checkout(a.calibration_policy)
    calibration = read_json(a.calibration_plan, a.calibration_plan_sha256)
    common.keys(calibration, {"schema", "language", "audioProfile", "exclusionsSha256", "shards"})
    if (calibration["schema"], calibration["language"], calibration["audioProfile"], calibration["exclusionsSha256"]) != (
            PLAN, "en", "pcm-s16le-mono-16000/1", manifest["exclusionsSha256"]):
        common.fail("Calibration source scope unsupported or evaluator seal differs")
    if not isinstance(calibration["shards"], list) or not 1 <= len(calibration["shards"]) <= 128:
        common.fail("Bounded nonempty calibration shard list required")
    base = a.calibration_plan.resolve().parent
    blocked = {field: {r[field] for p in ("fit", "development") for r in metadata[p]} for field in PARTITION_FIELDS}
    exclusions = read_json(exclusions_path, manifest["exclusionsSha256"])
    ids, originals, pcm_hashes, roots = set(), set(), set(), set()
    rows, shards = [], []
    for shard in calibration["shards"]:
        common.keys(shard, {"manifest", "permissions", "manifestSha256", "permissionsSha256"})
        mf = common.local_path(base, shard["manifest"]); grants = common.local_path(base, shard["permissions"])
        ensure_outside_checkout(mf); ensure_outside_checkout(grants)
        prepared = prepare(mf, grants, "development", exclusions_path, work_map, plan["workMapSha256"])
        kind = prepared.manifest["evidenceKind"]
        if (prepared.manifest_sha256 != shard["manifestSha256"] or prepared.permissions_sha256 != shard["permissionsSha256"]
                or prepared.manifest["language"] != "en"
                or prepared.manifest["evaluatorExclusionsSha256"] != manifest["exclusionsSha256"]
                or prepared.manifest["sealedEvaluationManifestSha256"] != exclusions["sealedManifestSha256"]):
            common.fail("Calibration source changed or differs from unopened evaluator seal")
        for case in prepared.cases:
            r = case.item
            if (r["id"] in ids or r["sourceSha256"] in originals or r["pcmSha256"] in pcm_hashes or r["sourceRoot"] in roots
                    or any(r[f] in blocked[f] for f in PARTITION_FIELDS)
                    or any(r[f] in exclusions[k] for f,k in EXCLUSION_FIELDS.items())
                    or r["sourceGroup"] in {"gutenberg:"+v for v in exclusions["gutenbergBookIds"]}):
                common.fail("Calibration overlaps fit, development, prior/new evaluator or another original")
            if kind == "human":
                if r["category"] != "speech" or r["spokenLanguage"] != "en" or r["truncated"]:
                    common.fail("The admitted English corpus cannot attest natural ambiguity or unsupported human language")
            elif kind != "synthetic_engineering" or r["category"] == "speech":
                common.fail("Only genuine human positives and separately classified engineering negatives are admitted")
            ids.add(r["id"]); originals.add(r["sourceSha256"]); pcm_hashes.add(r["pcmSha256"]); roots.add(r["sourceRoot"])
            rows.append({**{f:r[f] for f in IDENTITIES}, "category":r["category"], "evidenceKind":kind})
            if len(rows) > confidence.MAX_CASES:
                common.fail("Calibration case resource bound exceeded")
        common.verify_unchanged(prepared)
        shards.append((mf, grants, shard))
    common.write_new(workdir / "calibration-identities.json", rows)
    by_id = {r["id"]:r for r in rows}

    def run(inference, pin):
        results = []
        for mf, grants, shard in shards:
            prepared = prepare(mf, grants, "development", exclusions_path, work_map, plan["workMapSha256"])
            if prepared.manifest_sha256 != shard["manifestSha256"] or prepared.permissions_sha256 != shard["permissionsSha256"]:
                common.fail("Calibration shard changed after source admission")
            for case in prepared.cases:
                r = case.item; identity = by_id[r["id"]]
                if any(r[f] != identity[f] for f in IDENTITIES):
                    common.fail("Calibration recording identity changed")
                with tempfile.TemporaryDirectory(dir=workdir) as d:
                    pcm = Path(d) / "observed.pcm"
                    common.write_new(pcm, case.pcm, raw=True)
                    out = invoke(a.learner, ["infer", inference, pin, pcm, 2048,
                                              "truncated" if r["truncated"] else "complete"], a.timeout)
                if (out.get("artifactSha256") != pin or out.get("pcmSha256") != r["pcmSha256"]
                        or out.get("observedSamples") != r["endSample"] or out.get("state") != "fitted_unaccepted"
                        or out.get("audioProfile") != calibration["audioProfile"]):
                    common.fail("Calibration inference changed the pinned input or model")
                metrics = common.error_metrics(case.transcript, out.get("bestHypothesis"))
                results.append({**{f:identity[f] for f in ("id","speakerId","sourceGroup","sourceSha256","pcmSha256","category","evidenceKind")},
                    "candidateEligible":out["candidateEligible"], "decisionFeatures":out["decisionFeatures"],
                    "word":{f:metrics["word"][f] for f in EDIT_FIELDS},
                    "character":{f:metrics["character"][f] for f in EDIT_FIELDS},
                    "covered":bool(out.get("finalHypothesis")),
                    "finalEqualsBest":out.get("finalHypothesis") is None or out.get("finalHypothesis")==out.get("bestHypothesis")})
            common.verify_unchanged(prepared)
        return results

    base_inference = a.checkpoint / "inference.bin"
    before = run(base_inference, manifest["inferenceSha256"])
    receipt = {"schema":confidence.SCHEMA, "purpose":"development_calibration", "language":"en",
               "audioProfile":calibration["audioProfile"], "artifactSha256":manifest["inferenceSha256"],
               "manifestSha256":a.calibration_plan_sha256, "fitDevelopmentIdentitySha256":identity_pin,
               "exclusionsSha256":manifest["exclusionsSha256"], "nativeInputsSha256":profile["nativeInputsSha256"],
               "cases":[{k:v for k,v in r.items() if k not in ("covered","finalEqualsBest")} for r in before],
               "recognitionAcquired":False}
    receipt_pin = common.write_new(workdir / "calibration-evidence.json", receipt)
    policy_raw = common.read_pinned(a.calibration_policy, a.calibration_policy_sha256, {}, 64*1024)
    policy = common.parse_json(policy_raw)
    selection = confidence.select(receipt, policy, receipt_pin, a.calibration_policy_sha256)
    common.write_new(workdir / "calibration-policy.json", policy_raw, raw=True)
    gate_pin = common.write_new(workdir / "gate.json", selection["gate"])
    common.write_new(workdir / "selection.json", selection)
    artifact_dir = workdir / "artifact"
    bound = invoke(a.learner, ["calibrate", base_inference, manifest["inferenceSha256"],
                               workdir/"gate.json", gate_pin, artifact_dir], a.timeout)
    checked = invoke(a.learner, ["verify-calibration", base_inference, manifest["inferenceSha256"],
                                 artifact_dir/"inference.bin", bound["artifactSha256"]], a.timeout)
    if checked.get("gate") != selection["gate"] or checked.get("weightsUnchanged") is not True:
        common.fail("Calibration changed the fitted parameters or exact gate")
    replay = run(artifact_dir/"inference.bin", bound["artifactSha256"])
    def without_decision(r):
        return {k:v for k,v in r.items() if k not in ("covered","finalEqualsBest")}
    if ([without_decision(r) for r in before] != [without_decision(r) for r in replay]
            or {r["id"] for r in replay if r["covered"]} != set(selection["acceptedCaseIds"])
            or not all(r["finalEqualsBest"] for r in replay)):
        common.fail("Actual native gate replay differs from selected development outcomes")
    common.write_new(workdir/"calibration-replay.json", {"artifactSha256":bound["artifactSha256"],
                      "actualAcceptedCaseIds":[r["id"] for r in replay if r["covered"]],"matchesSelection":True,
                      "recognitionAcquired":False})
    return artifact_dir, bound["artifactSha256"]
