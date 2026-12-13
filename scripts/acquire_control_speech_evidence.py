#!/usr/bin/env python3
"""Bounded owner-authorized LibriSpeech fit/development acquisition.

This program retrieves raw paired speech only. It never reads test references,
fits a model, creates frame labels, resamples, trims, or activates recognition.
Corpus audio and utterances belong in the explicit private output directory,
outside the repository. Public receipts contain hashes and attribution only.
"""
from __future__ import annotations

import argparse
from datetime import datetime, timezone
import hashlib
import json
from pathlib import Path
import re
import shutil
import subprocess
import sys
import time
import urllib.error
import urllib.parse
import urllib.request
import wave

from control_acoustic_evidence import EvidenceError, encoded, fail, file_sha, hash_value, integer, keys, parse_json, sha

ROOT = Path(__file__).resolve().parents[1]
AUTHORIZATION = "002701ec12f24a37ae6bcbccf5bfd87094381eb6"
AUTHORIZATION_SHA = "69d9aad766f781d37bc1b7bbbfa4ee0ae3c5723b84f6d88ac0dd6dcb0a1b8320"
DATASET = "openslr/librispeech_asr"
REVISION = "71cacbfb7e2354c4226d01e70d77d5fca3d04ba1"
ATTRIBUTION = "LibriSpeech: Vassil Panayotov, Daniel Povey, Guoguo Chen, Sanjeev Khudanpur; OpenSLR SLR12; source recordings from LibriVox."
LICENSE = "https://creativecommons.org/licenses/by/4.0/"
MAX_RETRIEVAL = 32 * 1024 * 1024
MAX_ASSET = 2 * 1024 * 1024
MAX_SAMPLES = 480000
PLAN_SCHEMA = "asterion.control.librispeech-acquisition-plan/1"
MANIFEST_SCHEMA = "asterion.control.acoustic-utterance-manifest/1"
PERMISSION_SCHEMA = "asterion.control.acoustic-utterance-permissions/1"


def now():
    return datetime.now(timezone.utc).isoformat()


def ensure_outside_checkout(path: Path):
    destination = path.resolve()
    if any((parent / ".git").exists() for parent in [destination, *destination.parents]):
        fail("Human corpus audio, references and hypothesis reports must remain outside source checkouts")


def write_json(path: Path, value):
    with path.open("xb") as stream:
        stream.write(encoded(value) + b"\n")


def pinned_json(path: Path, expected: str):
    raw = path.read_bytes()
    if len(raw) > 4 * 1024 * 1024 or sha(raw) != hash_value(expected, str(path)):
        fail("Pinned bounded metadata changed: " + str(path))
    return parse_json(raw)


class Fetcher:
    def __init__(self, budget: int):
        self.budget = budget
        self.received = 0
        self.requests = []

    def get(self, url: str, limit: int, expected_revision: str | None = None):
        parsed = urllib.parse.urlparse(url)
        if parsed.scheme != "https" or parsed.hostname not in {"datasets-server.huggingface.co", "huggingface.co"}:
            fail("Only the approved public HTTPS publisher distribution is permitted")
        record = {"url": url, "startedAtUtc": now(), "receivedBytes": 0}
        self.requests.append(record)
        start = time.monotonic()
        try:
            request = urllib.request.Request(url, headers={"User-Agent": "Asterion-Control-bounded-evidence/1", "Cache-Control": "no-cache"})
            with urllib.request.urlopen(request, timeout=30) as response:
                final = urllib.parse.urlparse(response.geturl())
                if final.scheme != "https" or final.hostname not in {"datasets-server.huggingface.co", "huggingface.co"}:
                    fail("Unexpected asset redirect; no alternate route attempted")
                record.update({"status": response.status, "finalUrl": response.geturl(),
                               "revision": response.headers.get("x-revision"),
                               "etag": response.headers.get("etag"),
                               "contentType": response.headers.get("Content-Type")})
                if response.status != 200:
                    fail("Expected a complete ordinary public item response")
                if expected_revision and response.headers.get("x-revision") != expected_revision:
                    fail("Dataset viewer revision is absent or changed")
                declared = response.headers.get("Content-Length")
                if declared and (not declared.isdecimal() or int(declared) > min(limit, self.budget - self.received)):
                    fail("Declared response exceeds per-item or campaign acquisition budget")
                body = bytearray()
                while True:
                    remaining = min(limit - len(body), self.budget - self.received)
                    if remaining <= 0:
                        fail("Response reached byte cap; no additional network byte requested")
                    part = response.read(min(65536, remaining))
                    if not part:
                        break
                    body.extend(part)
                    record["receivedBytes"] += len(part)
                    self.received += len(part)
                    if time.monotonic() - start > 90:
                        fail("Bounded acquisition response exceeded wall-time limit")
                if declared and len(body) != int(declared):
                    fail("Incomplete public asset response")
                record["sha256"] = sha(body)
                return bytes(body)
        except Exception as error:
            record["error"] = str(error)
            raise
        finally:
            record["elapsedSeconds"] = time.monotonic() - start


def parse_plan(plan):
    keys(plan, {"schema", "dataset", "datasetRevision", "config", "split", "language", "fitRows", "developmentRows", "authorizationCommit"})
    if (plan["schema"], plan["dataset"], plan["datasetRevision"], plan["config"], plan["split"], plan["language"], plan["authorizationCommit"]) != (
            PLAN_SCHEMA, DATASET, REVISION, "clean", "train.100", "en", AUTHORIZATION):
        fail("Plan does not name this explicitly authorized English clean-training source")
    fits, devs = plan["fitRows"], plan["developmentRows"]
    if not isinstance(fits, list) or not 1 <= len(fits) <= 24 or not isinstance(devs, list) or len(devs) > 4:
        fail("Pilot plan permits at most 24 fit and 4 development utterances")
    for row in fits + devs:
        integer(row, "publisher row index", 0, 28538)
    if len(set(fits + devs)) != len(fits + devs):
        fail("Repeated or overlapping fit/development row")
    return {row: "fit" if row in fits else "development" for row in sorted(fits + devs)}


def batches(indices):
    current = []
    for row in sorted(indices):
        if current and row != current[-1] + 1:
            yield current
            current = []
        current.append(row)
    if current:
        yield current


def flac_info(raw: bytes):
    if len(raw) < 42 or raw[:4] != b"fLaC" or raw[4] & 127 != 0 or int.from_bytes(raw[5:8], "big") != 34:
        fail("Original asset must begin with the mandatory FLAC STREAMINFO block")
    info = raw[8:42]
    packed = int.from_bytes(info[10:18], "big")
    rate, channels, bits, samples = packed >> 44, ((packed >> 41) & 7) + 1, ((packed >> 36) & 31) + 1, packed & ((1 << 36) - 1)
    if (rate, channels, bits) != (16000, 1, 16) or not 320 <= samples <= MAX_SAMPLES:
        fail("Original FLAC is not whole 16 kHz mono PCM16 within 30 seconds; no conversion or trim is allowed")
    if not any(info[18:34]):
        fail("Original FLAC lacks the decoded-PCM MD5 required for lossless verification")
    return {"sampleRate": rate, "channels": channels, "bitsPerSample": bits, "samples": samples,
            "decodedPcmMd5": info[18:34].hex()}


def decode_lossless(ffmpeg: str, source: Path, raw: bytes, destination: Path):
    info = flac_info(raw)
    pcm_path = destination.with_suffix(".pcm")
    command = [ffmpeg, "-v", "error", "-nostdin", "-n", "-i", str(source), "-map", "0:a:0", "-vn", "-c:a", "pcm_s16le", "-f", "s16le", str(pcm_path)]
    result = subprocess.run(command, capture_output=True, timeout=30)
    if result.returncode:
        fail("Lossless FLAC decode failed: " + result.stderr.decode("utf-8", "replace")[:1000])
    pcm = pcm_path.read_bytes()
    if len(pcm) != info["samples"] * 2 or hashlib.md5(pcm).hexdigest() != info["decodedPcmMd5"]:
        fail("Decoded PCM differs from original FLAC sample count or STREAMINFO MD5")
    with destination.open("xb") as output:
        with wave.open(output, "wb") as writer:
            writer.setnchannels(1)
            writer.setsampwidth(2)
            writer.setframerate(16000)
            writer.writeframes(pcm)
    pcm_path.unlink()
    return info, sha(pcm), command


def excluded(row, work, exclusions):
    dimensions = {"speakerIds": str(row["speaker_id"]), "chapterIds": str(row["chapter_id"]),
                  "librivoxProjectIds": work["librivoxProjectId"], "gutenbergBookIds": work["gutenbergBookId"], "clipIds": row["id"]}
    if any(value in exclusions.get(name, []) for name, value in dimensions.items()):
        fail("Planned fit/development item overlaps the sealed evaluation partition")


def asset_url(row, index: int):
    sources = row.get("audio")
    if not isinstance(sources, list) or len(sources) != 1 or sources[0].get("type") != "audio/flac":
        fail("Exactly one original publisher FLAC asset is required")
    url = sources[0].get("src", "")
    required_path = "/cached-assets/" + DATASET + "/--/" + REVISION + "/--/clean/train.100/" + str(index) + "/audio/audio.flac"
    parsed = urllib.parse.urlparse(url)
    if parsed.scheme != "https" or parsed.hostname != "datasets-server.huggingface.co" or parsed.path != required_path:
        fail("Asset URL is not bound to the exact dataset revision, training row and original audio field")
    return url


def acquire(args):
    out = args.output_dir.resolve()
    ensure_outside_checkout(out)
    plan_raw = args.plan.read_bytes()
    plan = parse_json(plan_raw)
    partitions = parse_plan(plan)
    work_map = pinned_json(args.work_map, args.work_map_sha256)
    exclusions = pinned_json(args.exclusions, args.exclusions_sha256)
    if work_map.get("schema") != "asterion.control.librispeech-chapter-work-map/1" or work_map.get("license") != "CC BY4.0":
        fail("Required official chapter-to-work map is absent")
    if (exclusions.get("schema"), exclusions.get("dataset"), exclusions.get("datasetRevision"), exclusions.get("publisherSplit")) != (
            "asterion.control.sealed-evaluation-exclusions/1", DATASET, REVISION, "test-clean"):
        fail("Sealed matching publisher test-clean exclusions are required before acquisition")
    hash_value(exclusions.get("sealedManifestSha256"), "evaluation seal")
    if not exclusions.get("sealedAtUtc") or not exclusions.get("noReferencesOrAudioPaths") or not exclusions.get("freezeRequiredBeforeInputRelease"):
        fail("Evaluator exclusion metadata does not attest sealed references and freeze-before-release")
    for field in ["speakerIds", "chapterIds", "librivoxProjectIds", "gutenbergBookIds", "sourceSha256", "pcmSha256", "sourceRoots"]:
        if not isinstance(exclusions.get(field), list) or not exclusions[field]:
            fail("Sealed evaluator exclusion dimension missing: " + field)
    authorization = subprocess.run(["git", "show", AUTHORIZATION + ":AGENTS.md"], cwd=ROOT, capture_output=True, check=True).stdout
    if sha(authorization) != AUTHORIZATION_SHA:
        fail("Exact owner authorization is unavailable or changed")
    ffmpeg = shutil.which(args.ffmpeg)
    if not ffmpeg:
        fail("Existing ffmpeg lossless decoder is required; this tool does not install it")
    integer(args.max_download_bytes, "retrieval budget", 1, MAX_RETRIEVAL)
    out.mkdir(parents=True, exist_ok=False)
    fetcher = Fetcher(args.max_download_bytes)
    receipt = {"schema": "asterion.control.public-speech-acquisition-receipt/1", "startedAtUtc": now(),
               "authorizationCommit": AUTHORIZATION, "authorizationDocumentSha256": AUTHORIZATION_SHA,
               "toolSha256": file_sha(Path(__file__)), "planSha256": sha(plan_raw), "dataset": DATASET, "datasetRevision": REVISION,
               "language": "en", "publisherSplit": "train-clean-100", "attribution": ATTRIBUTION, "license": LICENSE,
               "officialDatasetUrl": "https://www.openslr.org/12/", "distributionUrl": "https://huggingface.co/datasets/" + DATASET,
               "workMapSha256": args.work_map_sha256, "evaluatorExclusionsSha256": args.exclusions_sha256,
               "sealedEvaluationManifestSha256": exclusions["sealedManifestSha256"], "evaluationSealedAtUtc": exclusions["sealedAtUtc"],
               "maxReceivedBytes": args.max_download_bytes, "ffmpegPath": ffmpeg, "ffmpegSha256": file_sha(Path(ffmpeg)),
               "ffmpegVersion": subprocess.run([ffmpeg, "-version"], capture_output=True, check=True).stdout.decode().splitlines()[0],
               "noFrameLabelsCreated": True, "noModelFit": True, "noPretrainedModel": True,
               "noResamplingOrTrimming": True, "noTestReferencesRead": True, "requests": fetcher.requests, "clips": []}
    try:
        selected = {}
        for batch in batches(partitions):
            url = "https://datasets-server.huggingface.co/rows?" + urllib.parse.urlencode({"dataset": DATASET, "config": "clean", "split": "train.100", "offset": batch[0], "length": len(batch)})
            raw = fetcher.get(url, 512 * 1024, REVISION)
            response = parse_json(raw)
            rows = response.get("rows")
            if not isinstance(rows, list) or [item.get("row_idx") for item in rows] != batch:
                fail("Dataset rows did not exactly match the deterministic plan")
            for item in rows:
                row = item["row"]
                clip = row.get("id", "")
                if not re.fullmatch(r"[0-9]+-[0-9]+-[0-9]+", clip) or clip.split("-")[:2] != [str(row.get("speaker_id")), str(row.get("chapter_id"))]:
                    fail("Publisher clip, speaker, and chapter identities disagree")
                work = work_map["mapping"].get(str(row["chapter_id"]))
                if not work or work.get("subset") != "train-clean-100" or work.get("speakerId") != str(row["speaker_id"]):
                    fail("Official chapter metadata does not confirm this training item")
                if any(not str(work.get(key, "")).isdecimal() or int(work[key]) <= 0 for key in ["librivoxProjectId", "gutenbergBookId"]):
                    fail("Exact LibriVox and Gutenberg work identities are required")
                excluded(row, work, exclusions)
                text = row.get("text")
                if not isinstance(text, str) or not text or len(text.encode("utf-8")) > 4096 or any(ord(char) < 32 or 0xD800 <= ord(char) <= 0xDFFF for char in text):
                    fail("Bounded literal publisher utterance is required")
                selected[item["row_idx"]] = (row, work)
        # All speaker/work partitions are checked before any audio is downloaded.
        for field in ["speakerId", "librivoxProjectId", "gutenbergBookId"]:
            fit_values = {work[field] for index, (_, work) in selected.items() if partitions[index] == "fit"}
            dev_values = {work[field] for index, (_, work) in selected.items() if partitions[index] == "development"}
            if fit_values & dev_values:
                fail("Fit/development speaker or source work partition overlaps")
            if len(fit_values) < 3:
                fail("Initial pilot requires at least three independent fit speakers and works")
        manifests = {purpose: {"schema": MANIFEST_SCHEMA, "language": "en", "purpose": purpose, "evidenceKind": "human",
                              "dataset": DATASET, "datasetRevision": REVISION, "labelKind": "utterance_text", "sampleRate": 16000,
                              "frameSamples": 320, "evaluatorExclusionsSha256": args.exclusions_sha256,
                              "sealedEvaluationManifestSha256": exclusions["sealedManifestSha256"], "cases": []}
                     for purpose in ["fit", "development"]}
        grants = {"schema": PERMISSION_SCHEMA, "authorizationCommit": AUTHORIZATION,
                  "authorizationDocumentSha256": AUTHORIZATION_SHA, "license": LICENSE, "grants": []}
        seen_source, seen_pcm = set(exclusions["sourceSha256"]), set(exclusions["pcmSha256"])
        fit_symbols = set()
        for index, (row, work) in sorted(selected.items()):
            purpose, clip = partitions[index], row["id"]
            url = asset_url(row, index)
            original = fetcher.get(url, MAX_ASSET)
            source_hash = sha(original)
            if source_hash in seen_source:
                fail("Original audio duplicates a prior or sealed source")
            clip_dir = out / purpose / clip
            clip_dir.mkdir(parents=True)
            flac_path, wav_path, text_path = clip_dir / "original.flac", clip_dir / "audio.wav", clip_dir / "transcript.txt"
            flac_path.write_bytes(original)
            info, pcm_hash, command = decode_lossless(ffmpeg, flac_path, original, wav_path)
            if pcm_hash in seen_pcm:
                fail("Decoded PCM duplicates a prior or sealed source")
            seen_source.add(source_hash)
            seen_pcm.add(pcm_hash)
            text_raw = row["text"].encode("utf-8")
            text_path.write_bytes(text_raw)
            source_root = DATASET + "@" + REVISION + ":clean/train.100:" + clip
            source_group = "gutenberg:" + work["gutenbergBookId"]
            grant_id = "owner-" + AUTHORIZATION[:12] + "-" + purpose + "-" + clip
            case = {"id": clip, "sourceRoot": source_root, "sourceSha256": source_hash, "pcmSha256": pcm_hash,
                    "audioPath": str(wav_path.relative_to(out)), "audioSha256": file_sha(wav_path),
                    "originalPath": str(flac_path.relative_to(out)), "transcriptPath": str(text_path.relative_to(out)),
                    "transcriptSha256": sha(text_raw), "speakerId": work["speakerId"], "sourceGroup": source_group,
                    "chapterId": str(row["chapter_id"]), "librivoxProjectId": work["librivoxProjectId"],
                    "gutenbergBookId": work["gutenbergBookId"], "permissionId": grant_id,
                    "startSample": 0, "endSample": info["samples"], "labelKind": "utterance_text"}
            manifests[purpose]["cases"].append(case)
            if purpose == "fit":
                fit_symbols.update(row["text"])
            grants["grants"].append({"id": grant_id, "authority": "Owner AGENTS.md@" + AUTHORIZATION,
                                     "explicitAuthorization": True, "license": LICENSE, "dataset": DATASET, "datasetRevision": REVISION,
                                     "sourceRoot": source_root, "sourceSha256": source_hash, "pcmSha256": pcm_hash,
                                     "speakerId": work["speakerId"], "sourceGroup": source_group, "evidenceKind": "human",
                                     "permittedUses": [purpose], "startSample": 0, "endSample": info["samples"],
                                     "transcriptSha256": sha(text_raw), "labelKind": "utterance_text"})
            public_case = {key: value for key, value in case.items() if key not in {"audioPath", "originalPath", "transcriptPath"}}
            public_case.update({"partition": purpose, "publisherRowIndex": index, "sourceUrl": url,
                                "originalBytes": len(original), "flacStreamInfo": info,
                                "decodeCommandTemplate": [arg.replace(str(out), "<PRIVATE_CORPUS>") for arg in command]})
            receipt["clips"].append(public_case)
        manifests["fit"]["vocabulary"] = [""] + sorted(fit_symbols)
        manifests["fit"]["vocabularyOrigin"] = "literal fit utterance symbols only; no development or evaluation text"
        for purpose, manifest in manifests.items():
            write_json(out / (purpose + "-manifest.json"), manifest)
        write_json(out / "permissions.json", grants)
        receipt["manifestSha256"] = {purpose: file_sha(out / (purpose + "-manifest.json")) for purpose in manifests}
        receipt["permissionsSha256"] = file_sha(out / "permissions.json")
        receipt["status"] = "acquired_unfitted_utterances"
    except Exception as error:
        receipt["status"] = "refused_or_incomplete"
        receipt["error"] = str(error)
        raise
    finally:
        receipt["finishedAtUtc"] = now()
        receipt["receivedBytes"] = fetcher.received
        write_json(out / "acquisition-receipt.json", receipt)
    return receipt


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--plan", type=Path, required=True)
    parser.add_argument("--work-map", type=Path, required=True)
    parser.add_argument("--work-map-sha256", required=True)
    parser.add_argument("--exclusions", type=Path, required=True)
    parser.add_argument("--exclusions-sha256", required=True)
    parser.add_argument("--output-dir", type=Path, required=True)
    parser.add_argument("--max-download-bytes", type=int, default=MAX_RETRIEVAL)
    parser.add_argument("--ffmpeg", default="ffmpeg")
    args = parser.parse_args(argv)
    try:
        result = acquire(args)
        print(json.dumps({key: result[key] for key in ["status", "receivedBytes", "manifestSha256", "permissionsSha256"]}))
        return 0
    except (EvidenceError, OSError, subprocess.SubprocessError, urllib.error.URLError, KeyError, TypeError) as error:
        print("acquisition refused: " + str(error), file=sys.stderr)
        return 2


if __name__ == "__main__":
    raise SystemExit(main())
