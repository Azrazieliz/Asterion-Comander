#!/usr/bin/env python3
"""Permission-checked, resumable development-only temporal acoustic learning.

The existing whole-utterance source adapter remains authoritative. Each shard
must pass its exact grant, original FLAC, PCM, transcript and work-map gates.
This runner cannot open an evaluation partition or publish accepted recognition.
"""
from __future__ import annotations
import argparse
from collections import defaultdict, deque
import json
import math
from pathlib import Path
import subprocess
import tempfile
import time
import sys

import control_acoustic_evidence as common
from acquire_control_speech_evidence import ensure_outside_checkout
from control_sequence_evidence import prepare, native_evidence

SCHEMA = "asterion.control.temporal-learning-plan/1"
SCHEDULER = "sha256-ranked-speaker-work-round-robin-bounded-batches/1"
OLD_EXCLUSION_PIN = "580c1a6cfecadae31cc2c6f263d7f594d326b68e0890faeb4c09c8d53b5e65d6"
OLD_EXCLUSIONS = common.ROOT / "reports/control-completion/qualification/human-speech-evaluation-exclusions.json"
DIMS = ("speakerIds", "chapterIds", "librivoxProjectIds", "gutenbergBookIds",
        "sourceSha256", "pcmSha256", "sourceRoots", "clipIds")
PARTITION_FIELDS = ("speakerId", "sourceGroup", "chapterId", "librivoxProjectId",
                    "gutenbergBookId", "sourceSha256", "pcmSha256", "sourceRoot", "id")

def read_json(path, pin=None, limit=4 * 1024 * 1024):
    return common.parse_json(common.read_pinned(path, pin, {}, limit))

def ranked(seed, epoch, domain, value):
    return common.sha(common.encoded([SCHEDULER, seed, epoch, domain, value]))

def batches(rows, seed, epoch, batch_size, frame_budget):
    """Shuffle within work, alternate works within speaker and speakers overall."""
    by_speaker = defaultdict(lambda: defaultdict(list))
    for row in rows:
        by_speaker[row["speakerId"]][row["sourceGroup"]].append(row)
    queues = {}
    for speaker, works in by_speaker.items():
        ordered = sorted(works, key=lambda x: ranked(seed, epoch, "work:" + speaker, x))
        work_queues = {work: deque(sorted(works[work], key=lambda x: ranked(seed, epoch, "clip", x["id"])))
                       for work in ordered}
        out = deque()
        while any(work_queues.values()):
            for work in ordered:
                if work_queues[work]:
                    out.append(work_queues[work].popleft())
        queues[speaker] = out
    speakers = sorted(queues, key=lambda x: ranked(seed, epoch, "speaker", x))
    current, frames = [], 0
    while any(queues.values()):
        for speaker in speakers:
            if not queues[speaker]:
                continue
            row = queues[speaker].popleft()
            extent = (row["endSample"] - row["startSample"] + 319) // 320
            if extent > frame_budget:
                common.fail("One original utterance exceeds the declared batch frame budget")
            if current and (len(current) == batch_size or frames + extent > frame_budget):
                yield current
                current, frames = [], 0
            current.append(row)
            frames += extent
    if current:
        yield current

def exact_fresh_exclusions(path, pin):
    old = read_json(OLD_EXCLUSIONS, OLD_EXCLUSION_PIN)
    new = read_json(path, pin, 1024 * 1024)
    if new.get("schema") != old["schema"] or new.get("dataset") != old["dataset"] or new.get("datasetRevision") != old["datasetRevision"]:
        common.fail("Unsupported evaluator exclusions profile")
    if (new.get("sealedManifestSha256") == old["sealedManifestSha256"]
            or not new.get("noReferencesOrAudioPaths") or not new.get("freezeRequiredBeforeInputRelease")
            or not isinstance(new.get("sealedAtUtc"), str) or new["sealedAtUtc"] <= old["sealedAtUtc"]):
        common.fail("A genuinely new evaluator-controlled seal is required before fitting")
    common.hash_value(new.get("sealedManifestSha256"), "new evaluator seal")
    for dim in DIMS:
        values = new.get(dim)
        if not isinstance(values, list) or not all(isinstance(v, str) for v in values) or not set(old[dim]) <= set(values):
            common.fail("Historical exclusions cannot be removed: " + dim)
    for dim in ("speakerIds", "sourceSha256", "pcmSha256", "sourceRoots"):
        if not set(new[dim]) - set(old[dim]):
            common.fail("Fresh independent identities missing: " + dim)
    # This proves supplied exclusion continuity, not independence of the
    # evaluator process. Separate evaluator custody remains a human obligation.
    return new

def invoke(binary, args, timeout):
    p = subprocess.run([str(binary), *map(str, args)], capture_output=True, timeout=timeout)
    if p.returncode:
        common.fail("Native temporal operation refused: " + p.stderr.decode("utf-8", "replace")[:2000])
    if len(p.stdout) > 1024 * 1024:
        common.fail("Native response exceeds local receipt bound")
    value = common.parse_json(p.stdout)
    if value.get("recognitionAcquired") is not False:
        common.fail("Development learner cannot acquire product recognition")
    return value

def scan(plan, base, exclusions, work_map):
    metadata = {"fit": [], "development": []}
    dimensions = {purpose: {field: set() for field in PARTITION_FIELDS} for purpose in metadata}
    vocabulary = set()
    shards = {}
    for purpose in metadata:
        entries = plan[purpose]
        if not isinstance(entries, list) or not 1 <= len(entries) <= 1024:
            common.fail("Nonempty bounded shard list required: " + purpose)
        for index, shard in enumerate(entries):
            common.keys(shard, {"manifest", "permissions", "manifestSha256", "permissionsSha256"})
            mf = common.local_path(base, shard["manifest"])
            grants = common.local_path(base, shard["permissions"])
            prepared = prepare(mf, grants, purpose, exclusions, work_map, plan["workMapSha256"])
            if (prepared.manifest_sha256 != shard["manifestSha256"] or prepared.permissions_sha256 != shard["permissionsSha256"]
                    or prepared.manifest["language"] != plan["language"]
                    or prepared.manifest["evidenceKind"] != "human"
                    or prepared.manifest["evaluatorExclusionsSha256"] != plan["exclusionsSha256"]):
                common.fail("Shard identity, evidence kind, language or evaluation seal changed")
            key = (purpose, index)
            shards[key] = (mf, grants)
            if purpose == "fit":
                vocabulary.update(prepared.manifest["vocabulary"][1:])
            for case in prepared.cases:
                item = dict(case.item)
                for field in ("id", "sourceSha256", "pcmSha256", "sourceRoot"):
                    if item[field] in dimensions[purpose][field]:
                        common.fail("Duplicate original across shards: " + field)
                for field in PARTITION_FIELDS:
                    dimensions[purpose][field].add(item[field])
                if purpose == "development" and (item["category"] != "speech" or item["truncated"]):
                    common.fail("This development checkpoint selector admits ordinary human speech only")
                item["shard"] = key
                metadata[purpose].append(item)
            common.verify_unchanged(prepared)
    for field in PARTITION_FIELDS:
        if dimensions["fit"][field] & dimensions["development"][field]:
            common.fail("Fit and development partitions overlap: " + field)
    if len(metadata["development"]) > 10000:
        common.fail("Development reporting resource bound exceeded")
    if len(metadata["fit"]) > 50000:
        common.fail("Declared native lineage resource bound exceeded")
    if not 1 <= len(vocabulary) <= 95:
        common.fail("Fit-only global Unicode inventory exceeds the current native contract")
    return metadata, shards, [""] + sorted(vocabulary)

class ShardReader:
    def __init__(self, plan, shards, exclusions, work_map):
        self.plan, self.shards, self.exclusions, self.work_map = plan, shards, exclusions, work_map
        self.key = None
        self.prepared = None
        self.cases = {}
    def get(self, row):
        key = row["shard"]
        if self.key != key:
            if self.prepared is not None:
                common.verify_unchanged(self.prepared)
            mf, grants = self.shards[key]
            self.prepared = prepare(mf, grants, key[0], self.exclusions, self.work_map, self.plan["workMapSha256"])
            expected = self.plan[key[0]][key[1]]
            if (self.prepared.manifest_sha256, self.prepared.permissions_sha256) != (expected["manifestSha256"], expected["permissionsSha256"]):
                common.fail("Evidence shard changed since schedule construction")
            self.key = key
            self.cases = {case.item["id"]: case for case in self.prepared.cases}
        case = self.cases[row["id"]]
        for field in PARTITION_FIELDS + ("endSample", "startSample", "transcriptSha256"):
            if case.item[field] != row[field]:
                common.fail("Scheduled original changed before execution")
        return case
    def close(self):
        if self.prepared is not None:
            common.verify_unchanged(self.prepared)

def develop(binary, checkpoint, manifest, rows, reader, private_dir, timeout):
    totals = {"word": defaultdict(int), "character": defaultdict(int)}
    cases = []
    for row in rows:
        case = reader.get(row)
        with tempfile.TemporaryDirectory(dir=private_dir) as d:
            pcm = Path(d) / "observed.pcm"
            common.write_new(pcm, case.pcm, raw=True)
            result = invoke(binary, ["infer", checkpoint / "inference.bin", manifest["inferenceSha256"], pcm, 2048], timeout)
        if (result.get("pcmSha256") != row["pcmSha256"] or result.get("artifactSha256") != manifest["inferenceSha256"]
                or result.get("language") != reader.plan["language"] or result.get("observedSamples") != row["endSample"]
                or result.get("state") != "fitted_unaccepted"):
            common.fail("Development execution changed the pinned input/model")
        final = result.get("finalHypothesis")
        exact = common.error_metrics(case.transcript, final)
        best = common.error_metrics(case.transcript, result.get("bestHypothesis"))
        for key in totals:
            for field in ("substitutions", "deletions", "insertions", "errors", "referenceUnits", "hypothesisUnits"):
                totals[key][field] += exact[key][field]
        cases.append({"id": row["id"], "speakerId": row["speakerId"], "sourceGroup": row["sourceGroup"],
                      "pcmSha256": row["pcmSha256"], "exact": exact, "bestPathDiagnosticsOnly": best,
                      "exactMatch": final is not None and final == case.transcript, "covered": bool(final),
                      "abstention": result.get("abstention"), "meanBlankPosterior": result.get("meanBlankPosterior"),
                      "sequenceLogMargin": result.get("sequenceLogMargin"), "elapsedMicros": result.get("elapsedMicros"),
                      "observedSamples": result["observedSamples"]})
    for key in totals:
        t = totals[key]
        t["rate"] = t["errors"] / t["referenceUnits"] if t["referenceUnits"] else None
    return {"schema": "asterion.control.temporal-development/1", "language": reader.plan["language"],
            "artifactSha256": manifest["inferenceSha256"], "updates": manifest["updates"],
            "cases": cases, "word": dict(totals["word"]), "character": dict(totals["character"]),
            "coverage": sum(c["covered"] for c in cases) / len(cases), "exactMatches": sum(c["exactMatch"] for c in cases),
            "classification": "development-only; not independent evaluation", "recognitionAcquired": False}

EVIDENCE_IDENTITY_FIELDS = ("id", "sourceSha256", "pcmSha256", "transcriptSha256", "speakerId",
                            "sourceGroup", "sourceRoot", "permissionId", "startSample", "endSample")


def evidence_matches(evidence, expected):
    return set(evidence) == set(expected) and all(
        all(record.get(field) == expected[id_].get(field) for field in EVIDENCE_IDENTITY_FIELDS)
        and record.get("kind") == "human" and record.get("permittedUse") == "fit"
        and record.get("labelKind") == "utterance_text" for id_, record in evidence.items())


def make_spec(plan, vocabulary):
    return {"language": plan["language"], "vocabulary": vocabulary, "hidden": plan["hidden"],
            "seed": plan["seed"], "beamWidth": plan["beamWidth"], "maximumTokens": plan["maximumTokens"],
            "minimumSequenceMargin": plan["minimumSequenceMargin"]}


def schedule_batches(plan, metadata):
    """One epoch in memory at a time; do not retain epochs x corpus rows."""
    for epoch in range(plan["epochs"]):
        iterator = iter(batches(metadata["fit"], plan["seed"], epoch, plan["batchSize"], plan["frameBudget"]))
        previous = next(iterator, None)
        if previous is None:
            common.fail("Empty scheduled epoch")
        for batch in iterator:
            yield epoch, previous, False
            previous = batch
        yield epoch, previous, True


def extension_base(plan, base, metadata, spec, profile, args):
    """Retain prior admitted partitions and model state. This pre-evaluation
    extension is intentionally restricted to the same unopened evaluator seal.
    The host must independently attest that the seal has not been released.
    """
    ext = plan.get("extension")
    if ext is None:
        return None, None, {}, 0, 0
    common.keys(ext, {"parentPlan", "parentPlanSha256", "parentCheckpoint", "parentCheckpointSha256"})
    old_path = common.local_path(base, ext["parentPlan"])
    old_dir = common.local_path(base, ext["parentCheckpoint"])
    ensure_outside_checkout(old_path); ensure_outside_checkout(old_dir)
    old_plan = read_json(old_path, ext["parentPlanSha256"])
    if (old_plan.get("schema") != SCHEMA or old_plan.get("scheduler") != SCHEDULER
            or old_plan.get("language") != plan["language"]
            or old_plan.get("learnerSha256") != plan["learnerSha256"]
            or old_plan.get("toolSha256") != plan["toolSha256"]
            or old_plan.get("exclusionsSha256") != plan["exclusionsSha256"]):
        common.fail("Plan extension requires the same verified learner, scheduler and unopened evaluator seal")
    old_meta, _, old_vocab = scan(old_plan, old_path.parent,
                                   common.local_path(old_path.parent, old_plan["exclusions"]),
                                   common.local_path(old_path.parent, old_plan["workMap"]))
    fields = (*PARTITION_FIELDS, *EVIDENCE_IDENTITY_FIELDS, "audioSha256", "labelKind")
    for purpose in ("fit", "development"):
        current = {row["id"]: row for row in metadata[purpose]}
        for prior in old_meta[purpose]:
            newer = current.get(prior["id"])
            if newer is None or any(prior.get(field) != newer.get(field) for field in fields):
                common.fail("Plan extension removed, relabeled, or altered previously admitted " + purpose + " evidence")
    if not set(old_vocab) <= set(spec["vocabulary"]):
        common.fail("Fit-only symbol extension cannot remove prior symbols")
    info = invoke(args.learner, ["inspect-checkpoint", old_dir, ext["parentCheckpointSha256"]], args.timeout)
    m = info["manifest"]
    if (m["planSha256"] != ext["parentPlanSha256"] or m["exclusionsSha256"] != plan["exclusionsSha256"]
            or m["nativeInputsSha256"] != profile["nativeInputsSha256"] or m["updates"] == 0
            or info["spec"] != make_spec(old_plan, old_vocab)):
        common.fail("Parent checkpoint is not the exact compatible fitted model from the prior plan")
    expected = {row["id"]: row for row in old_meta["fit"]}
    inherited = read_json(old_dir / "evidence.json", m["evidenceSha256"], 64 * 1024 * 1024)
    if not set(inherited) <= set(expected) or not evidence_matches(inherited, {id_: expected[id_] for id_ in inherited}):
        common.fail("Inherited native evidence is not an exact subset of the prior fitting partition")
    return old_dir, ext["parentCheckpointSha256"], inherited, m["updates"], m["visits"]


def fit(args):
    raw = common.read_pinned(args.plan, args.plan_sha256, {}, 4 * 1024 * 1024)
    plan = common.parse_json(raw)
    common.keys(plan, {"schema", "scheduler", "language", "fit", "development", "exclusions", "exclusionsSha256",
                       "workMap", "workMapSha256", "seed", "epochs", "batchSize", "frameBudget", "hidden",
                       "beamWidth", "maximumTokens", "minimumSequenceMargin", "learningRate", "epochDecay",
                       "learnerSha256", "toolSha256"}, {"extension"})
    if plan["schema"] != SCHEMA or plan["scheduler"] != SCHEDULER or plan["language"] != "en":
        common.fail("The current original-source adapter admits English only; French remains blocked pending its own adapter")
    if common.file_sha(Path(__file__)) != plan["toolSha256"] or common.file_sha(args.learner) != plan["learnerSha256"]:
        common.fail("Training plan must pin this exact scheduler and compiled learner")
    seed = common.integer(plan["seed"], "seed", 1, 2**63 - 1)
    epochs = common.integer(plan["epochs"], "epochs", 1, 128)
    size = common.integer(plan["batchSize"], "batch size", 1, 8)
    budget = common.integer(plan["frameBudget"], "frame budget", 1500, 6000)
    common.integer(plan["hidden"], "hidden", 16, 128)
    common.integer(plan["beamWidth"], "beam width", 2, 16)
    common.integer(plan["maximumTokens"], "max tokens", 1, 1024)
    for field, low, high in (("minimumSequenceMargin", 0, 50), ("learningRate", 0.00001, 0.03), ("epochDecay", 0.5, 1)):
        v = plan[field]
        if type(v) not in (int, float) or not math.isfinite(v) or not low <= v <= high:
            common.fail("Invalid plan numeric field: " + field)
    base = args.plan.resolve().parent
    exclusions = common.local_path(base, plan["exclusions"])
    work_map = common.local_path(base, plan["workMap"])
    exact_fresh_exclusions(exclusions, plan["exclusionsSha256"])
    profile = invoke(args.learner, ["profile"], args.timeout)
    if (profile.get("sourceDirty") != "false" or profile.get("explicitSourcePin") != "true"
            or profile.get("contract", {}).get("schema") != "asterion.control.acoustic-temporal-ctc/2"):
        common.fail("Compile with the existing explicit clean-source identity wrapper")
    revision = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=common.ROOT, text=True).strip()
    tree = subprocess.check_output(["git", "rev-parse", "HEAD^{tree}"], cwd=common.ROOT, text=True).strip()
    if revision != profile["buildRevision"] or tree != profile["buildTree"]:
        common.fail("Compiled learner does not match the clean checked-out source")
    metadata, shards, vocabulary = scan(plan, base, exclusions, work_map)
    spec = make_spec(plan, vocabulary)
    old_dir, old_pin, inherited, start_updates, start_visits = extension_base(plan, base, metadata, spec, profile, args)
    planned_updates = sum(1 for _ in schedule_batches(plan, metadata))
    if start_updates + planned_updates > 10_000_000:
        common.fail("Cumulative native optimizer update bound exceeded")
    schedule = iter(schedule_batches(plan, metadata))
    ensure_outside_checkout(args.output_dir)
    args.output_dir.mkdir(parents=True, exist_ok=False)
    reader = ShardReader(plan, shards, exclusions, work_map)
    best = None
    start = time.perf_counter()
    if args.resume:
        ensure_outside_checkout(args.resume)
        checkpoint = args.resume.resolve(strict=True)
        pin = args.resume_sha256
        manifest = read_json(checkpoint / "manifest.json", pin)
        cursor = common.integer(manifest["updates"] - start_updates, "resume plan-local updates", 0, planned_updates)
        visits = start_visits
        expected = dict(inherited)
        for _ in range(cursor):
            _, batch, _ = next(schedule)
            visits += len(batch)
            expected.update({row["id"]: row for row in batch})
        if (manifest["planSha256"] != args.plan_sha256 or manifest["exclusionsSha256"] != plan["exclusionsSha256"]
                or manifest["nativeInputsSha256"] != profile["nativeInputsSha256"] or manifest["visits"] != visits
                or manifest.get("planStartUpdates", 0) != start_updates or manifest.get("planStartVisits", 0) != start_visits):
            common.fail("Resume checkpoint does not match this exact schedule and native source")
        evidence = read_json(checkpoint / "evidence.json", manifest["evidenceSha256"], 64 * 1024 * 1024)
        if not evidence_matches(evidence, expected):
            common.fail("Resume lineage does not match inherited evidence and the completed schedule prefix")
        inspected = invoke(args.learner, ["inspect-checkpoint", checkpoint, pin], args.timeout)
        if inspected["spec"] != spec or inspected["manifest"]["updates"] != manifest["updates"]:
            common.fail("Resume tensor or vocabulary profile differs from the current plan")
    else:
        cursor = 0
        with tempfile.TemporaryDirectory(dir=args.output_dir) as d:
            spec_file = Path(d) / "spec.json"
            common.write_new(spec_file, spec)
            checkpoint = args.output_dir / "checkpoint-000000"
            if old_dir is not None:
                result = invoke(args.learner, ["extend", old_dir, old_pin, spec_file, args.plan_sha256,
                                                plan["exclusionsSha256"], checkpoint], args.timeout)
            else:
                result = invoke(args.learner, ["init", spec_file, args.plan_sha256, plan["exclusionsSha256"], checkpoint], args.timeout)
        manifest, pin = result["manifest"], result["manifestSha256"]
    if manifest.get("planStartUpdates", 0) != start_updates or manifest.get("planStartVisits", 0) != start_visits:
        common.fail("Checkpoint did not retain the exact plan-local offset")
    first_cursor = cursor
    fit_ids = {row["id"] for row in metadata["fit"]}
    def consider(report, checkpoint, pin):
        nonlocal best
        if manifest["updates"] <= start_updates:
            return
        admitted = read_json(checkpoint / "evidence.json", manifest["evidenceSha256"], 64 * 1024 * 1024)
        if set(admitted) != fit_ids:
            return
        rank = (report["word"]["rate"], report["character"]["rate"], -report["coverage"], str(checkpoint), pin)
        if best is None or rank[:3] < best[:3]:
            best = rank
    if manifest["updates"]:
        report = develop(args.learner, checkpoint, manifest, metadata["development"], reader, args.output_dir, args.timeout)
        common.write_new(args.output_dir / "development-resume.json", report)
        consider(report, checkpoint, pin)
    last_development_update = manifest["updates"] if manifest["updates"] else None
    while cursor < planned_updates and cursor - first_cursor < args.max_updates:
        epoch, batch, end_epoch = next(schedule)
        rows = []
        for row in batch:
            case = reader.get(row)
            rows.append({"evidence": native_evidence(case, "human"), "pcm": common.pcm_values(case.pcm),
                         "transcript": case.transcript})
        rate = max(0.00001, plan["learningRate"] * plan["epochDecay"] ** epoch)
        next_dir = args.output_dir / f"checkpoint-{cursor + 1:06d}"
        with tempfile.TemporaryDirectory(dir=args.output_dir) as d:
            batch_path = Path(d) / "authorized-batch.json"
            common.write_new(batch_path, rows)
            result = invoke(args.learner, ["fit", checkpoint, pin, batch_path, rate, next_dir], args.timeout)
        previous = pin
        checkpoint, manifest, pin = next_dir, result["manifest"], result["manifestSha256"]
        if (manifest["updates"] != start_updates + cursor + 1 or manifest["parentManifestSha256"] != previous
                or manifest["planSha256"] != args.plan_sha256 or common.file_sha(checkpoint / "manifest.json") != pin):
            common.fail("Native checkpoint lost schedule or parent identity")
        cursor += 1
        if end_epoch:
            report = develop(args.learner, checkpoint, manifest, metadata["development"], reader, args.output_dir, args.timeout)
            common.write_new(args.output_dir / f"development-epoch-{epoch + 1:04d}.json", report)
            consider(report, checkpoint, pin)
            last_development_update = manifest["updates"]
    if manifest["updates"] and last_development_update != manifest["updates"]:
        report = develop(args.learner, checkpoint, manifest, metadata["development"], reader, args.output_dir, args.timeout)
        common.write_new(args.output_dir / "development-interruption.json", report)
        consider(report, checkpoint, pin)
    reader.close()
    if common.file_sha(args.learner) != plan["learnerSha256"] or common.file_sha(args.plan) != args.plan_sha256:
        common.fail("Learner or plan changed during run")
    report = {"schema": SCHEMA, "planSha256": args.plan_sha256, "latestCheckpoint": str(checkpoint), "latestManifestSha256": pin,
              "latestInferenceSha256": manifest["inferenceSha256"], "completedUpdates": cursor, "plannedUpdates": planned_updates,
              "cumulativeUpdates": manifest["updates"], "cumulativeVisits": manifest["visits"],
              "planStartUpdates": start_updates, "planStartVisits": start_visits, "inheritedFitSources": len(inherited),
              "bestDevelopmentInThisRun": {"wordErrorRate": best[0], "characterErrorRate": best[1], "coverage": -best[2],
                                           "checkpoint": best[3], "manifestSha256": best[4]} if best else None,
              "nativeSource": profile, "fitSources": len(metadata["fit"]), "developmentSources": len(metadata["development"]),
              "elapsedSeconds": time.perf_counter() - start, "recognitionAcquired": False,
              "independentHumanQualification": False, "productionActivation": False}
    common.write_new(args.output_dir / "run-summary.json", report)
    return report

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--plan", type=Path, required=True)
    parser.add_argument("--plan-sha256", required=True)
    parser.add_argument("--learner", type=Path, required=True)
    parser.add_argument("--output-dir", type=Path, required=True)
    parser.add_argument("--resume", type=Path)
    parser.add_argument("--resume-sha256")
    parser.add_argument("--max-updates", type=int, default=1000000)
    parser.add_argument("--timeout", type=float, default=1800)
    args = parser.parse_args()
    if bool(args.resume) != bool(args.resume_sha256) or args.max_updates < 1 or not math.isfinite(args.timeout) or args.timeout <= 0:
        parser.error("Exact resume pin, positive update budget and finite timeout required")
    try:
        args.learner = args.learner.resolve(strict=True)
        print(json.dumps(fit(args), ensure_ascii=False, allow_nan=False))
    except (common.EvidenceError, OSError, UnicodeError, subprocess.SubprocessError, KeyError, TypeError) as error:
        print(json.dumps({"error": str(error), "recognitionAcquired": False}), file=sys.stderr)
        return 2
    return 0

if __name__ == "__main__":
    raise SystemExit(main())
