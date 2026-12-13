#!/usr/bin/env python3
"""Fit native CTC from authorized whole human utterances; evaluate PCM only.

No frame labels, text-at-inference, outside weights, trimming or resampling.
Acquisition grants, original FLAC, lossless WAV, literal text and every native
contract are hash-bound. Artifacts remain development-only fitted_unaccepted.
"""
from __future__ import annotations

import argparse
from datetime import datetime, timezone
import json
import math
from pathlib import Path
import subprocess
import sys
import time

import control_acoustic_evidence as common
from acquire_control_speech_evidence import MANIFEST_SCHEMA, PERMISSION_SCHEMA, AUTHORIZATION, AUTHORIZATION_SHA, DATASET, REVISION, LICENSE, flac_info, ensure_outside_checkout

ARTIFACT_SCHEMA = "asterion.control.acoustic-ctc-sequence/1"
MECHANISM = "asterion.native.causal-context-tanh-ctc/1"
MAX_SAMPLES = 480000
EVIDENCE_FIELDS = ("id", "sourceRoot", "sourceSha256", "pcmSha256", "transcriptSha256", "speakerId", "sourceGroup", "permissionId")


def native_evidence(case, kind):
    result = {key: case.item[key] for key in EVIDENCE_FIELDS}
    result.update({"permittedUse": "fit", "kind": kind, "startSample": 0,
                   "endSample": len(case.pcm) // 2, "labelKind": "utterance_text"})
    return result


def prepare(manifest_path: Path, permissions_path: Path, purpose: str, exclusions_path: Path | None = None,
            work_map_path: Path | None = None, work_map_sha256: str | None = None):
    snapshots = {}
    manifest_raw = common.read_pinned(manifest_path, None, snapshots, 4 * 1024 * 1024)
    grants_raw = common.read_pinned(permissions_path, None, snapshots, 4 * 1024 * 1024)
    manifest, permissions = common.parse_json(manifest_raw), common.parse_json(grants_raw)
    required = {"schema", "language", "purpose", "evidenceKind", "dataset", "datasetRevision", "labelKind", "sampleRate",
                "frameSamples", "evaluatorExclusionsSha256", "sealedEvaluationManifestSha256", "cases"}
    common.keys(manifest, required, {"vocabulary", "vocabularyOrigin"})
    if (manifest["schema"], manifest["purpose"], manifest["labelKind"], manifest["sampleRate"], manifest["frameSamples"]) != (
            MANIFEST_SCHEMA, purpose, "utterance_text", 16000, 320) or manifest["language"] not in {"en", "fr"} \
            or manifest["evidenceKind"] not in {"human", "synthetic_engineering"}:
        common.fail("Exact whole-utterance manifest purpose, language, provenance and native clock required")
    for field in ["evaluatorExclusionsSha256", "sealedEvaluationManifestSha256"]:
        common.hash_value(manifest[field], field)
    common.keys(permissions, {"schema", "authorizationCommit", "authorizationDocumentSha256", "license", "grants"})
    if permissions["schema"] != PERMISSION_SCHEMA:
        common.fail("Explicit utterance permission grants are required")
    if manifest["evidenceKind"] == "human":
        if permissions["authorizationCommit"] != AUTHORIZATION or permissions["authorizationDocumentSha256"] != AUTHORIZATION_SHA:
            common.fail("Human corpus fitting requires the exact published owner authorization")
        if (manifest["dataset"], manifest["datasetRevision"], manifest["language"], permissions["license"]) != (DATASET, REVISION, "en", LICENSE):
            common.fail("This human acquisition adapter currently admits only the pinned authorized English LibriSpeech distribution")
        authority = subprocess.run(["git", "show", AUTHORIZATION + ":AGENTS.md"], cwd=common.ROOT,
                                   check=True, capture_output=True).stdout
        if common.sha(authority) != AUTHORIZATION_SHA:
            common.fail("Owner authorization source does not match the pinned grant")
    exclusions, work_map = None, None
    if manifest["evidenceKind"] == "human" and purpose in {"fit", "development"}:
        if exclusions_path is None or work_map_path is None or work_map_sha256 is None:
            common.fail("Human fit/development requires the sealed evaluator exclusions and exact official work map")
        exclusions = common.parse_json(common.read_pinned(exclusions_path, manifest["evaluatorExclusionsSha256"], snapshots, 1024 * 1024))
        work_map = common.parse_json(common.read_pinned(work_map_path, work_map_sha256, snapshots, 4 * 1024 * 1024))
        if (exclusions.get("schema"), exclusions.get("dataset"), exclusions.get("datasetRevision"), exclusions.get("sealedManifestSha256")) != (
                "asterion.control.sealed-evaluation-exclusions/1", DATASET, REVISION, manifest["sealedEvaluationManifestSha256"]) \
                or not exclusions.get("sealedAtUtc") or not exclusions.get("freezeRequiredBeforeInputRelease"):
            common.fail("Evaluator source seal is absent or mismatched before fitting")
        if work_map.get("schema") != "asterion.control.librispeech-chapter-work-map/1":
            common.fail("Official source work mapping schema is unsupported")
        for field in ["speakerIds", "chapterIds", "librivoxProjectIds", "gutenbergBookIds", "sourceSha256", "pcmSha256", "sourceRoots"]:
            if not isinstance(exclusions.get(field), list) or not exclusions[field]:
                common.fail("Evaluator independence dimension is absent: " + field)
    if not isinstance(permissions["grants"], list) or not permissions["grants"]:
        common.fail("Nonempty explicit source grants required")
    grant_by_id = {}
    for grant in permissions["grants"]:
        common.keys(grant, {"id", "authority", "explicitAuthorization", "license", "dataset", "datasetRevision", "sourceRoot",
                           "sourceSha256", "pcmSha256", "speakerId", "sourceGroup", "evidenceKind", "permittedUses", "startSample",
                           "endSample", "transcriptSha256", "labelKind"})
        common.identifier(grant["id"], "permission id")
        if grant["id"] in grant_by_id or grant["explicitAuthorization"] is not True:
            common.fail("Duplicate or nonexplicit permission grant")
        grant_by_id[grant["id"]] = grant
    cases = manifest["cases"]
    if not isinstance(cases, list) or not 1 <= len(cases) <= 96:
        common.fail("Bounded nonempty utterance cases required")
    if purpose == "fit":
        common.vocabulary_valid(manifest.get("vocabulary"))
        if len(manifest["vocabulary"]) > 96 or manifest.get("vocabularyOrigin") != "literal fit utterance symbols only; no development or evaluation text":
            common.fail("Sequence vocabulary must be derived solely from this fit partition")
    elif "vocabulary" in manifest or "vocabularyOrigin" in manifest:
        common.fail("Development/evaluation text cannot supply an inference vocabulary")
    results, seen_ids, seen_source, seen_pcm, symbols = [], set(), set(), set(), set()
    root = manifest_path.resolve().parent
    original_total = 0
    for original_item in cases:
        item = dict(original_item)
        common.keys(item, {"id", "sourceRoot", "sourceSha256", "pcmSha256", "audioPath", "audioSha256", "originalPath", "transcriptPath",
                           "transcriptSha256", "speakerId", "sourceGroup", "chapterId", "librivoxProjectId", "gutenbergBookId", "permissionId",
                           "startSample", "endSample", "labelKind"},
                    {"category", "spokenLanguage", "expectedDisposition", "truncated"})
        for field in ["id", "sourceRoot", "speakerId", "sourceGroup", "chapterId", "librivoxProjectId", "gutenbergBookId", "permissionId"]:
            common.identifier(item[field], field)
        for field in ["sourceSha256", "pcmSha256", "audioSha256", "transcriptSha256"]:
            common.hash_value(item[field], field)
        if item["id"] in seen_ids or item["sourceSha256"] in seen_source or item["pcmSha256"] in seen_pcm:
            common.fail("Duplicate utterance, original source, or decoded PCM is forbidden")
        seen_ids.add(item["id"]); seen_source.add(item["sourceSha256"]); seen_pcm.add(item["pcmSha256"])
        if type(item["startSample"]) is not int or item["startSample"] != 0 or item["labelKind"] != "utterance_text":
            common.fail("Only the full original utterance starting at sample zero is admitted")
        if exclusions is not None:
            dimensions = {"speakerIds": "speakerId", "chapterIds": "chapterId", "librivoxProjectIds": "librivoxProjectId",
                          "gutenbergBookIds": "gutenbergBookId", "sourceSha256": "sourceSha256", "pcmSha256": "pcmSha256", "sourceRoots": "sourceRoot"}
            if any(item[value] in exclusions[key] for key, value in dimensions.items()):
                common.fail("Fit/development evidence overlaps sealed evaluation sources, speakers or works")
            mapped = work_map["mapping"].get(item["chapterId"])
            if not mapped or mapped.get("subset") != "train-clean-100" or any(mapped.get(field) != item[field] for field in ["speakerId", "librivoxProjectId", "gutenbergBookId"]) \
                    or item["sourceGroup"] != "gutenberg:" + item["gutenbergBookId"] \
                    or item["sourceRoot"] != DATASET + "@" + REVISION + ":clean/train.100:" + item["id"]:
                common.fail("Official training chapter, speaker, work or original source identity changed")
        count = common.integer(item["endSample"], "whole original sample count", 320, MAX_SAMPLES)
        grant = grant_by_id.get(item["permissionId"])
        if grant is None or not isinstance(grant["permittedUses"], list) or purpose not in grant["permittedUses"] \
                or set(grant["permittedUses"]) - {"fit", "development", "evaluation"}:
            common.fail("No explicit permission for this exact source and requested use")
        for field in ["sourceRoot", "sourceSha256", "pcmSha256", "speakerId", "sourceGroup", "startSample", "endSample", "transcriptSha256", "labelKind"]:
            if grant[field] != item[field]:
                common.fail("Source grant and whole utterance evidence disagree: " + field)
        for field in ["dataset", "datasetRevision", "evidenceKind"]:
            if grant[field] != manifest[field]:
                common.fail("Permission cannot be transferred across dataset revision or provenance")
        if manifest["evidenceKind"] == "human" and (grant["authority"] != "Owner AGENTS.md@" + AUTHORIZATION or grant["license"] != LICENSE):
            common.fail("Exact owner authority and attributed public source license required")
        original = common.read_pinned(common.local_path(root, item["originalPath"]), item["sourceSha256"], snapshots, 2 * 1024 * 1024)
        original_total += len(original)
        if original_total > 32 * 1024 * 1024:
            common.fail("Original utterance working set exceeds bounded pilot")
        info = flac_info(original)
        if info["samples"] != count:
            common.fail("Original FLAC and manifest sample extent disagree")
        wav = common.inspect_wav(common.local_path(root, item["audioPath"]), item["audioSha256"], snapshots)
        if wav.samples != count:
            common.fail("Lossless WAV wrapper changed original sample extent")
        with wav.path.open("rb") as stream:
            stream.seek(wav.data_offset)
            pcm = stream.read(count * 2)
        if common.sha(pcm) != item["pcmSha256"]:
            common.fail("Decoded PCM pin changed")
        import hashlib
        if hashlib.md5(pcm).hexdigest() != info["decodedPcmMd5"]:
            common.fail("WAV PCM is not the original FLAC lossless stream")
        text_raw = common.read_pinned(common.local_path(root, item["transcriptPath"]), item["transcriptSha256"], snapshots, 4096)
        transcript = text_raw.decode("utf-8", "strict")
        if any(0xD800 <= ord(char) <= 0xDFFF for char in transcript):
            common.fail("Transcript must contain valid Unicode scalars")
        if purpose == "fit":
            if not transcript or len(transcript) > 1024:
                common.fail("Bounded nonempty literal fit utterance required")
            symbols.update(transcript)
            if any(field in item for field in ["category", "spokenLanguage", "expectedDisposition", "truncated"]):
                common.fail("Fit evidence cannot be relabeled as an evaluation fixture")
        else:
            if purpose == "development" and not any(field in item for field in ["category", "spokenLanguage", "expectedDisposition", "truncated"]):
                item.update({"category": "speech", "spokenLanguage": manifest["language"], "expectedDisposition": "transcript", "truncated": False})
            if not {"category", "spokenLanguage", "expectedDisposition", "truncated"} <= set(item):
                common.fail("Evaluation category and disposition must be explicit")
            if item.get("category") not in common.CATEGORIES or item.get("spokenLanguage") not in {"en", "fr", "other", "none", "unknown"} \
                    or item.get("expectedDisposition") not in {"transcript", "abstain"} or type(item.get("truncated")) is not bool \
                    or item["truncated"] != (item["category"] == "truncated"):
                common.fail("Explicit supported evaluation category, language and truncation required")
            if item["category"] == "speech" and (not transcript or item["spokenLanguage"] != manifest["language"] or item["expectedDisposition"] != "transcript"):
                common.fail("Ordinary speech must retain its independent nonempty reference and separate language")
            if item["category"] != "speech" and item["expectedDisposition"] != "abstain":
                common.fail("Negative cases must explicitly expect abstention")
            if item["category"] in {"silence", "noise"} and (transcript or item["spokenLanguage"] != "none"):
                common.fail("Silence and noise contain no reference text or spoken language")
        results.append(common.Case(item, pcm, transcript, [], "", count))
    if purpose == "fit" and [""] + sorted(symbols) != manifest["vocabulary"]:
        common.fail("Fit vocabulary is not exactly the symbols from the declared fit utterances")
    prepared = common.Prepared(manifest, permissions, results, snapshots, common.sha(manifest_raw), common.sha(grants_raw))
    common.verify_unchanged(prepared)
    return prepared


def profile_check(profile, expected):
    if common.sha(common.encoded(profile)) != common.hash_value(expected, "native fitting contract"):
        common.fail("Native sequence fitting contract changed")
    front = profile.get("frontend", {})
    if profile.get("schema") != "asterion.control.ctc-sequence-fit/1" or profile.get("mechanism") != MECHANISM \
            or profile.get("alignment") != "log-domain-forward-backward-no-external-frame-labels" \
            or (front.get("sampleRate"), front.get("channels"), front.get("frameSamples"), front.get("hopSamples"), front.get("labelKind")) != (
                16000, 1, 320, 320, "unicode-scalar-ctc"):
        common.fail("Unsupported sequence objective, original PCM front end, clock or label inventory")


def artifact_check(text, digest, manifest, profile=None):
    raw = text.encode("utf-8")
    if len(raw) > common.MAX_ARTIFACT or common.sha(raw) != common.hash_value(digest, "artifact hash"):
        common.fail("Exact bounded sequence artifact hash is required")
    artifact = common.parse_json(raw)
    if artifact.get("schema") != ARTIFACT_SCHEMA or artifact.get("mechanism") != MECHANISM or artifact.get("state") != "fitted_unaccepted" \
            or artifact.get("language") != manifest["language"] or not artifact.get("evidence"):
        common.fail("Compatible fitted_unaccepted sequence candidate required")
    if profile is not None and (artifact.get("fittingContract") != profile or artifact.get("fittingContractSha256") != common.sha(common.encoded(profile))):
        common.fail("Model is not bound to the exercised native fitting contract")
    for obj, pin in [("frontend", "frontendSha256"), ("vocabulary", "vocabularySha256"), ("evidence", "evidenceSha256")]:
        if common.sha(common.encoded(artifact.get(obj))) != artifact.get(pin):
            common.fail("Candidate internal contract pin changed: " + pin)
    for evidence in artifact["evidence"]:
        if evidence.get("kind") != manifest["evidenceKind"] or evidence.get("permittedUse") != "fit" or evidence.get("labelKind") != "utterance_text":
            common.fail("Sequence provenance kind or fit authority cannot be relabeled")
    return artifact


def fit(prepared, kernel_path, out, profile_sha256, epochs, steps, learning_rate, timeout):
    if prepared.manifest["evidenceKind"] == "human":
        ensure_outside_checkout(out)
    common.integer(epochs, "fit epochs", 1, 128)
    common.integer(steps, "updates per utterance visit", 1, 16)
    if not math.isfinite(learning_rate) or not 0.0001 <= learning_rate <= 0.03:
        common.fail("Native learning rate must be in [0.0001,0.03]")
    source = common.identity(kernel_path, prepared)
    source["sequenceToolSha256"] = common.file_sha(Path(__file__))
    out.mkdir(parents=True, exist_ok=False)
    checkpoints, refused, previous, admitted = [], [], None, {}
    start = time.perf_counter()
    try:
        with common.Kernel(kernel_path, "--acoustic-fit-host", timeout, 4 * common.MAX_REQUEST) as kernel:
            profile = kernel.call({"operation": "voice.sequence.profile"})
            profile_check(profile, profile_sha256)
            for epoch in range(epochs):
                for case in prepared.cases:
                    if any(row["id"] == case.item["id"] for row in refused):
                        continue
                    evidence = native_evidence(case, prepared.manifest["evidenceKind"])
                    request = {"operation": "voice.sequence.fit", "fit": {"language": prepared.manifest["language"],
                               "vocabulary": prepared.manifest["vocabulary"], "recording": {"evidence": evidence,
                               "pcm": common.pcm_values(case.pcm), "transcript": case.transcript},
                               "prior": common.binding(previous) if previous is not None else None,
                               "steps": steps, "learningRate": learning_rate}}
                    visit_start = time.perf_counter()
                    try:
                        result = kernel.call(request)
                    except common.EvidenceError as error:
                        if not any(code in str(error) for code in ["E_CTC_TAIL:", "E_CTC_INPUT:", "E_CTC_ALIGNMENT:"]):
                            raise
                        refused.append({"id": case.item["id"], "epoch": epoch + 1, "reason": str(error), "evidence": evidence,
                                        "sourceMutated": False, "paddingTrimmingOrRelabeling": False})
                        common.write_new(out / f"refusal-{len(refused):04d}.json", refused[-1])
                        continue
                    text, digest = result.get("artifactJson"), result.get("artifactSha256")
                    if not isinstance(text, str) or result.get("recognitionAcquired") is not False or result.get("state") != "fitted_unaccepted":
                        common.fail("Native fit did not return an unaccepted bound candidate")
                    artifact = artifact_check(text, digest, prepared.manifest, profile)
                    admitted[case.item["id"]] = evidence
                    if artifact["evidence"] != list(admitted.values()) or artifact["vocabulary"] != prepared.manifest["vocabulary"]:
                        common.fail("Native iterative fit changed original evidence or the fit-only vocabulary")
                    sequence = len(checkpoints) + 1
                    artifact_file = f"checkpoint-{sequence:04d}.json"
                    common.write_new(out / artifact_file, text.encode("utf-8"), raw=True)
                    checkpoint = {"sequence": sequence, "epoch": epoch + 1, "id": case.item["id"], "artifactFile": artifact_file,
                                  "artifactSha256": digest, "parentArtifactSha256": common.sha(previous.encode("utf-8")) if previous else None,
                                  "originalEvidence": evidence, "requestBytes": len(common.encoded(request)),
                                  "elapsedSeconds": time.perf_counter() - visit_start, "fitSources": result.get("fitSources"),
                                  "updates": result.get("updates"), "nativeFitReceipt": result.get("fit")}
                    common.write_new(out / f"receipt-{sequence:04d}.json", checkpoint)
                    checkpoints.append(checkpoint)
                    previous = text
                if previous is None:
                    break
            common.verify_unchanged(prepared)
            if common.file_sha(kernel_path) != source["kernelSha256"]:
                common.fail("Kernel changed during fitting")
            digest = common.sha(previous.encode("utf-8")) if previous else None
            if previous:
                common.write_new(out / "candidate.json", previous.encode("utf-8"), raw=True)
            report = {"schema": "asterion.control.sequence-fit-receipt/1", "completedAtUtc": datetime.now(timezone.utc).isoformat(),
                      "status": "fitted_unaccepted" if previous else "no_compatible_fit_sources", "language": prepared.manifest["language"],
                      "evidenceKind": prepared.manifest["evidenceKind"], "purpose": common.PURPOSE, "sourceIdentity": source,
                      "artifactSha256": digest, "nativeFittingContract": profile, "nativeFittingContractSha256": profile_sha256,
                      "fitManifestSha256": prepared.manifest_sha256, "permissionsSha256": prepared.permissions_sha256,
                      "sealedEvaluationManifestSha256": prepared.manifest["sealedEvaluationManifestSha256"],
                      "evaluatorExclusionsSha256": prepared.manifest["evaluatorExclusionsSha256"],
                      "hyperparameters": {"epochs": epochs, "stepsPerVisit": steps, "learningRate": learning_rate,
                                          "visitOrder": "manifest order each epoch; no evaluator or development text"},
                      "plannedSources": len(prepared.cases), "admittedSources": len(admitted), "refusedSources": refused,
                      "admittedSpeakers": len({e["speakerId"] for e in admitted.values()}),
                      "admittedSourceWorks": len({e["sourceGroup"] for e in admitted.values()}), "checkpoints": checkpoints,
                      "elapsedSeconds": time.perf_counter() - start, "nativePeakRssKiB": kernel.peak_rss(),
                      "memoryScope": "actual native process VmHWM on Linux, excluding Python when available",
                      "alignmentQualityScope": "exact forward/backward posterior-mass proof only; no independent gold human frame timing",
                      "expectedTextSuppliedToRecognition": False, "uniformFrameLabelsUsed": False,
                      "recognitionAcquired": False, "humanAsrQualification": False, "productionActivation": False}
            common.write_new(out / "fit-receipt.json", report)
            return report
    except BaseException as error:
        common.write_new(out / "failure.json", {"error": str(error), "completedCheckpoints": len(checkpoints), "refusedSources": refused,
                                               "sourceIdentity": source, "productionActivation": False})
        raise


def evaluate(prepared, kernel_path, artifact_path, artifact_sha256, out):
    if prepared.manifest["evidenceKind"] == "human":
        ensure_outside_checkout(out)
    raw = common.read_pinned(artifact_path, artifact_sha256, prepared.snapshots, common.MAX_ARTIFACT)
    text = raw.decode("utf-8")
    artifact = artifact_check(text, artifact_sha256, prepared.manifest)
    common.independent(artifact, prepared)
    source = common.identity(kernel_path, prepared)
    source["sequenceToolSha256"] = common.file_sha(Path(__file__))
    out.mkdir(parents=True, exist_ok=False)
    rows = []
    try:
        with common.Kernel(kernel_path) as kernel:
            for index, case in enumerate(prepared.cases):
                row = common.run_case(kernel, case, text, prepared.manifest["language"])
                row["timing"]["processOrder"] = "first_case_in_process" if index == 0 else "subsequent_case_in_process"
                # The private evaluator retains literal references; repository receipts must redact both texts.
                common.write_new(out / f"case-{index + 1:04d}.json", row)
                rows.append(row)
            common.verify_unchanged(prepared)
            if common.file_sha(kernel_path) != source["kernelSha256"]:
                common.fail("Kernel changed during evaluation")
            languages = {language: common.aggregate([row for row in rows if row["spokenLanguage"] == language])
                         for language in sorted({row["spokenLanguage"] for row in rows})}
            report = {"schema": "asterion.control.sequence-evaluation-receipt/1", "completedAtUtc": datetime.now(timezone.utc).isoformat(),
                      "sourceIdentity": source, "artifactSha256": artifact_sha256, "language": prepared.manifest["language"],
                      "evidenceKind": prepared.manifest["evidenceKind"], "purpose": prepared.manifest["purpose"],
                      "state": "fitted_unaccepted", "cases": rows,
                      "totals": common.aggregate([row for row in rows if row["spokenLanguage"] == prepared.manifest["language"]]),
                      "totalsScope": "only references whose spokenLanguage equals the artifact language", "spokenLanguages": languages,
                      "categories": {category: {language: common.aggregate([row for row in rows if row["category"] == category and row["spokenLanguage"] == language])
                                                for language in sorted({row["spokenLanguage"] for row in rows if row["category"] == category})}
                                     for category in sorted(common.CATEGORIES)},
                      "missingNegativeCategories": sorted(common.CATEGORIES - {"speech"} - {row["category"] for row in rows}),
                      "independenceFieldsChecked": ["original source SHA256", "source root", "source work", "speaker id", "exact PCM SHA256"],
                      "partitionCheckBeforePcmExecution": True, "nativePeakRssKiB": kernel.peak_rss(),
                      "expectedTextSuppliedToNative": False, "englishFrenchResultsPooled": False,
                      "evidenceBoundary": "actual native --voice-host PCM path, no Java/JNI or physical device",
                      "recognitionAcquired": False, "humanAsrQualification": False, "productionActivation": False}
            common.write_new(out / "evaluation-receipt.json", report)
            return report
    except BaseException as error:
        common.write_new(out / "failure.json", {"error": str(error), "completedCases": len(rows), "sourceIdentity": source,
                                               "artifactSha256": artifact_sha256, "humanAsrQualification": False})
        raise


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    profile_command = commands.add_parser("profile")
    profile_command.add_argument("--kernel", type=Path, required=True)
    for action in ["fit", "develop", "evaluate"]:
        command = commands.add_parser(action)
        command.add_argument("--manifest", type=Path, required=True)
        command.add_argument("--permissions", type=Path, required=True)
        command.add_argument("--kernel", type=Path, required=True)
        command.add_argument("--output-dir", type=Path, required=True)
        if action in {"fit", "develop"}:
            command.add_argument("--exclusions", type=Path)
            command.add_argument("--work-map", type=Path)
            command.add_argument("--work-map-sha256")
        if action == "fit":
            command.add_argument("--profile-sha256", required=True)
            command.add_argument("--epochs", type=int, default=4)
            command.add_argument("--steps", type=int, default=4)
            command.add_argument("--learning-rate", type=float, default=0.003)
            command.add_argument("--request-timeout", type=float, default=120)
        else:
            command.add_argument("--artifact", type=Path, required=True)
            command.add_argument("--artifact-sha256", required=True)
    args = parser.parse_args(argv)
    try:
        kernel = args.kernel.resolve(strict=True)
        if args.command == "profile":
            with common.Kernel(kernel, "--acoustic-fit-host", 30, 4 * common.MAX_REQUEST) as process:
                profile = process.call({"operation": "voice.sequence.profile"})
            print(json.dumps({"profile": profile, "profileSha256": common.sha(common.encoded(profile)), "kernelSha256": common.file_sha(kernel)}))
            return 0
        if args.output_dir.exists():
            common.fail("Refusing to overwrite an existing output or fit checkpoint")
        purpose = {"fit": "fit", "develop": "development", "evaluate": "evaluation"}[args.command]
        prepared = prepare(args.manifest, args.permissions, purpose, getattr(args, "exclusions", None),
                           getattr(args, "work_map", None), getattr(args, "work_map_sha256", None))
        if args.command == "fit":
            report = fit(prepared, kernel, args.output_dir, args.profile_sha256, args.epochs, args.steps, args.learning_rate, args.request_timeout)
        else:
            report = evaluate(prepared, kernel, args.artifact, args.artifact_sha256, args.output_dir)
        print(json.dumps({"command": args.command, "output": str(args.output_dir), "artifactSha256": report["artifactSha256"],
                          "language": report["language"], "humanAsrQualification": False}))
        return 0
    except (common.EvidenceError, OSError, UnicodeError, subprocess.SubprocessError) as error:
        print(json.dumps({"error": str(error), "humanAsrQualification": False}), file=sys.stderr)
        return 2


if __name__ == "__main__":
    raise SystemExit(main())
