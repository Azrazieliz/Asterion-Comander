#!/usr/bin/env python3
"""Acquire and seal a bounded evaluator-owned LibriSpeech test-clean pilot.

This command downloads only public publisher rows and their individual FLAC
assets. It never trains, recognizes, creates frame labels, resamples, trims,
normalizes text, or publishes corpus material. References and WAV paths remain
inside the evaluator directory until a separately recorded model freeze.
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
import urllib.parse
import urllib.request
import wave


DATASET = "openslr/librispeech_asr"
OWNER_GRANT = "002701ec12f24a37ae6bcbccf5bfd87094381eb6"
OWNER_GRANT_DOCUMENT_SHA256 = "69d9aad766f781d37bc1b7bbbfa4ee0ae3c5723b84f6d88ac0dd6dcb0a1b8320"
REVISION = "71cacbfb7e2354c4226d01e70d77d5fca3d04ba1"
ALLOWED_HOSTS = {"huggingface.co", "datasets-server.huggingface.co"}


def sha(raw):
    return hashlib.sha256(raw).hexdigest()


def write(path: Path, raw: bytes):
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("xb") as stream:
        stream.write(raw)
    path.chmod(0o600)


def write_json(path, value):
    write(path, (json.dumps(value, indent=2, ensure_ascii=False) + "\n").encode("utf-8"))


class Fetcher:
    def __init__(self, budget, prior_bytes):
        self.budget, self.received = budget, prior_bytes
        self.requests = []

    def get(self, url, limit):
        parsed = urllib.parse.urlsplit(url)
        if parsed.scheme != "https" or parsed.hostname not in ALLOWED_HOSTS or parsed.username or parsed.password:
            raise ValueError("Only the ordinary public publisher item route is admitted")
        remaining = self.budget - self.received
        bound = min(remaining, limit)
        if bound <= 0:
            raise ValueError("Evaluator acquisition byte budget exhausted")
        with urllib.request.urlopen(url, timeout=20) as response:
            if urllib.parse.urlsplit(response.url).hostname not in ALLOWED_HOSTS:
                raise ValueError("Unexpected publisher-route redirect")
            headers = {key.lower(): value for key, value in response.headers.items()}
            length = headers.get("content-length")
            if length is not None and int(length) > bound:
                raise ValueError("Response exceeds the remaining acquisition bound")
            body = bytearray()
            while True:
                available = bound - len(body)
                if available == 0:
                    if length is not None and len(body) == int(length):
                        break
                    raise ValueError("Bounded response ended without a verified complete extent")
                chunk = response.read(min(65536, available))
                if not chunk:
                    break
                body.extend(chunk)
                self.received += len(chunk)
            raw = bytes(body)
            if length is not None and len(raw) != int(length):
                raise ValueError("Publisher response is incomplete")
        # Signed public transport query strings are held only in the sealed row
        # response. The durable provenance route is revision/row pinned.
        safe_url = urllib.parse.urlunsplit((parsed.scheme, parsed.netloc, parsed.path,
                                         parsed.query if parsed.path == "/rows" else "", ""))
        self.requests.append({"url": safe_url, "bytes": len(raw), "sha256": sha(raw),
                              "revisionHeader": headers.get("x-revision"),
                              "repoCommitHeader": headers.get("x-repo-commit"),
                              "etag": headers.get("etag"), "status": response.status})
        return raw, headers


def flac_format(raw):
    if len(raw) < 42 or raw[:4] != b"fLaC" or raw[4] & 127 != 0 or int.from_bytes(raw[5:8], "big") != 34:
        raise ValueError("Original asset lacks the required FLAC STREAMINFO")
    packed = int.from_bytes(raw[18:26], "big")
    rate = (packed >> 44) & ((1 << 20) - 1)
    channels = ((packed >> 41) & 7) + 1
    bits = ((packed >> 36) & 31) + 1
    samples = packed & ((1 << 36) - 1)
    if (rate, channels, bits) != (16000, 1, 16) or samples <= 0:
        raise ValueError("Original FLAC must already be 16000 Hz mono PCM16")
    return samples, raw[26:42].hex()


def acquire(args):
    if args.revision != REVISION:
        raise ValueError("This pilot is pinned to the reviewed publisher dataset revision")
    if not 0 <= args.prior_retrieval_bytes < args.max_bytes <= 10 * 1024 * 1024:
        raise ValueError("Evaluator budget must remain within its reserved 10 MiB")
    if len(set(args.row_offsets)) != len(args.row_offsets) or not 1 <= len(args.row_offsets) <= 8:
        raise ValueError("One to eight unique deterministic publisher row anchors required")
    if not 1 <= args.candidates_per_anchor <= 12 or not 0 < args.max_seconds <= 8:
        raise ValueError("Bounded candidate search and whole-clip duration required")
    metadata_raw = args.metadata_map.read_bytes()
    if sha(metadata_raw) != args.metadata_map_sha256:
        raise ValueError("Official chapter/work metadata map changed")
    metadata = json.loads(metadata_raw)
    if metadata.get("schema") != "asterion.control.librispeech-chapter-work-map/1":
        raise ValueError("Unsupported official chapter/work metadata schema")
    if args.output_dir.exists() or args.public_receipt.exists():
        raise ValueError("Refusing to overwrite an existing acquisition or seal")
    ancestor = args.output_dir.resolve()
    while not ancestor.exists():
        ancestor = ancestor.parent
    if subprocess.run(["git", "rev-parse", "--show-toplevel"], cwd=ancestor, capture_output=True).returncode == 0:
        raise ValueError("Corpus-bearing evaluator output must remain outside any git worktree")
    authorization = subprocess.check_output(["git", "show", OWNER_GRANT + ":AGENTS.md"], cwd=Path(__file__).resolve().parents[1])
    if sha(authorization) != OWNER_GRANT_DOCUMENT_SHA256:
        raise ValueError("Exact owner authorization is missing or changed")
    ffmpeg = shutil.which("ffmpeg")
    if not ffmpeg:
        raise ValueError("Existing ffmpeg is required for lossless FLAC unpacking")
    args.output_dir.mkdir(parents=True, mode=0o700)
    args.output_dir.chmod(0o700)
    fetch = Fetcher(args.max_bytes, args.prior_retrieval_bytes)
    repository_url = f"https://huggingface.co/api/datasets/{DATASET}/revision/{args.revision}"
    repository_raw, _ = fetch.get(repository_url, 128 * 1024)
    repository = json.loads(repository_raw)
    if repository.get("sha") != args.revision or repository.get("private") or repository.get("gated") \
            or "cc-by-4.0" not in repository.get("cardData", {}).get("license", []):
        raise ValueError("Public dataset revision/license/access status disagrees with authorization")
    write(args.output_dir / "publisher-repository.json", repository_raw)
    cases, inputs, skipped = [], [], []
    speakers, works, projects = set(), set(), set()
    for anchor in args.row_offsets:
        url = "https://datasets-server.huggingface.co/rows?" + urllib.parse.urlencode({
            "dataset": DATASET, "config": "clean", "split": "test", "offset": anchor,
            "length": args.candidates_per_anchor, "revision": args.revision})
        rows_raw, headers = fetch.get(url, 256 * 1024)
        if headers.get("x-revision") != args.revision:
            raise ValueError("Publisher row service returned a different dataset revision")
        write(args.output_dir / "publisher-rows" / f"anchor-{anchor}.json", rows_raw)
        page = json.loads(rows_raw)
        selected = False
        for entry in page.get("rows", []):
            row, index = entry.get("row", {}), entry.get("row_idx")
            clip = row.get("id", "")
            if not isinstance(index, int) or not anchor <= index < anchor + args.candidates_per_anchor \
                    or not re.fullmatch(r"\d+-\d+-\d+", clip):
                raise ValueError("Publisher clip/row identity is malformed")
            speaker, chapter = str(row.get("speaker_id")), str(row.get("chapter_id"))
            chapter_info = metadata["mapping"].get(chapter)
            if chapter_info is None or chapter_info["speakerId"] != speaker or chapter_info["subset"] != "test-clean" \
                    or clip.split("-")[:2] != [speaker, chapter]:
                raise ValueError("Official speaker/chapter/split mapping disagrees with selected row")
            book, project = chapter_info["gutenbergBookId"], chapter_info["librivoxProjectId"]
            if not book.isdigit() or int(book) <= 0 or not project.isdigit() or int(project) <= 0:
                raise ValueError("A pinned source work is required; chapter is not substituted for work")
            if speaker in speakers or book in works or project in projects:
                skipped.append({"clipId": clip, "reason": "speaker_or_work_already_selected"})
                continue
            audio = row.get("audio")
            if not isinstance(audio, list) or len(audio) != 1 or audio[0].get("type") != "audio/flac":
                raise ValueError("One original lossless FLAC asset is required")
            asset = audio[0]["src"]
            expected_path = f"/cached-assets/{DATASET}/--/{args.revision}/--/clean/test/{index}/audio/audio.flac"
            if urllib.parse.urlsplit(asset).path != expected_path:
                raise ValueError("Audio asset is not pinned to the selected dataset row and revision")
            flac_raw, _ = fetch.get(asset, 2 * 1024 * 1024)
            samples, original_md5 = flac_format(flac_raw)
            if samples > args.max_seconds * 16000:
                skipped.append({"clipId": clip, "reason": "whole_clip_above_predeclared_duration_bound", "samples": samples,
                                "originalFlacSha256": sha(flac_raw)})
                continue
            flac_path = args.output_dir / "audio" / f"{clip}.flac"
            write(flac_path, flac_raw)
            decoded = subprocess.run([ffmpeg, "-v", "error", "-nostdin", "-i", str(flac_path), "-map", "0:a:0",
                                      "-vn", "-acodec", "pcm_s16le", "-f", "s16le", "pipe:1"],
                                     capture_output=True, timeout=30, check=True).stdout
            if len(decoded) != samples * 2 or original_md5 == "0" * 32 \
                    or hashlib.md5(decoded).hexdigest() != original_md5:
                raise ValueError("Lossless FLAC PCM16 reconstruction did not match original STREAMINFO MD5")
            wav_path = args.output_dir / "audio" / f"{clip}.wav"
            with wave.open(str(wav_path), "wb") as writer:
                writer.setparams((1, 2, 16000, samples, "NONE", "not compressed"))
                writer.writeframes(decoded)
            wav_path.chmod(0o600)
            reference = row.get("text")
            if not isinstance(reference, str) or not reference or "\0" in reference:
                raise ValueError("An exact nonempty publisher utterance label is required")
            reference_raw = reference.encode("utf-8")
            reference_path = args.output_dir / "references" / f"{clip}.txt"
            write(reference_path, reference_raw)
            common = {"clipId": clip, "rowIndex": index, "publisherSplit": "test-clean", "speakerId": speaker,
                      "chapterId": chapter, "gutenbergBookId": book, "librivoxProjectId": project,
                      "samples": samples, "sampleRate": 16000, "channels": 1, "bitsPerSample": 16,
                      "originalFlacSha256": sha(flac_raw), "originalPcmMd5": original_md5,
                      "pcmSha256": sha(decoded), "wavSha256": sha(wav_path.read_bytes()),
                      "referenceSha256": sha(reference_raw), "rowResponseSha256": sha(rows_raw),
                      "originalAudioUrl": f"https://datasets-server.huggingface.co{expected_path}"}
            cases.append({**common, "referencePath": str(reference_path.resolve()),
                          "inputPath": str(wav_path.resolve()), "reference": reference})
            inputs.append({**common, "inputPath": str(wav_path.resolve())})
            speakers.add(speaker); works.add(book); projects.add(project)
            selected = True
            break
        if not selected:
            raise ValueError(f"No admissible whole clip at deterministic anchor {anchor}; do not select by transcript")
    command = [ffmpeg, "-version"]
    codec = subprocess.check_output(command, text=True).splitlines()[0]
    common = {"dataset": DATASET, "datasetRevision": args.revision, "configuration": "clean", "split": "test",
              "language": "en", "license": "CC BY 4.0", "licenseUrl": "https://creativecommons.org/licenses/by/4.0/",
              "attribution": "LibriSpeech by Vassil Panayotov, Guoguo Chen, Daniel Povey and Sanjeev Khudanpur; OpenSLR SLR12; source recordings from LibriVox",
              "ownerAuthorizationCommit": OWNER_GRANT, "ownerAuthorizationPath": "AGENTS.md",
              "ownerAuthorizationDocumentSha256": OWNER_GRANT_DOCUMENT_SHA256,
              "chapterWorkMapSha256": args.metadata_map_sha256,
              "selectionPolicy": {"rowAnchors": args.row_offsets, "candidatesPerAnchor": args.candidates_per_anchor,
                                  "maximumWholeClipSeconds": args.max_seconds, "firstEligibleInPublisherRowOrder": True,
                                  "uniqueSpeakersAndSourceWorks": True, "referenceTextUsedForSelection": False},
              "decode": {"codec": codec, "sampleConversion": "lossless FLAC PCM16 to canonical WAV",
                         "streamInfoMd5Verified": True, "resampled": False, "trimmed": False, "padded": False,
                         "normalizedReferenceText": False, "goldFrameLabels": False}}
    sealed = {"schema": "asterion.control.sealed-human-speech-evaluation/1", **common,
              "sealedAtUtc": datetime.now(timezone.utc).isoformat(), "cases": cases,
              "expectedTextPassedToInference": False, "modelFrozen": False}
    write_json(args.output_dir / "sealed-evaluation.json", sealed)
    write_json(args.output_dir / "inputs-for-frozen-model.json", {"schema": "asterion.control.held-out-pcm-inputs/1", **common, "cases": inputs})
    file_pins = {str(p.relative_to(args.output_dir)): sha(p.read_bytes())
                 for p in sorted(args.output_dir.rglob("*")) if p.is_file()}
    public = {"schema": "asterion.control.human-evaluation-seal-receipt/1", **common,
              "sealedAtUtc": sealed["sealedAtUtc"], "sealedManifestSha256": file_pins["sealed-evaluation.json"],
              "filePinsSha256": sha(json.dumps(file_pins, sort_keys=True, separators=(",", ":")).encode()),
              "files": len(file_pins), "clips": len(cases), "speakers": sorted(speakers),
              "gutenbergBooks": sorted(works), "librivoxProjects": sorted(projects),
              "inputAndReferenceStillHeldByEvaluator": True, "noCorpusAudioOrTextPublished": True,
              "cases": [{k: v for k, v in case.items() if k not in {"reference", "referencePath", "inputPath"}} for case in cases],
              "skipped": skipped, "retrieval": {"reservedBudgetBytes": args.max_bytes,
                                                "previousExploratoryAndOfficialMetadataBytes": args.prior_retrieval_bytes,
                                                "totalReceivedBodyBytes": fetch.received, "requests": fetch.requests},
              "humanAsrQualification": False}
    write_json(args.output_dir / "file-pins.json", file_pins)
    write_json(args.output_dir / "seal-receipt.json", public)
    write_json(args.public_receipt, public)
    return public


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--revision", default=REVISION)
    parser.add_argument("--metadata-map", type=Path, required=True)
    parser.add_argument("--metadata-map-sha256", required=True)
    parser.add_argument("--output-dir", type=Path, required=True)
    parser.add_argument("--public-receipt", type=Path, required=True)
    parser.add_argument("--row-offsets", nargs="+", type=int, default=[0, 1000, 2000])
    parser.add_argument("--candidates-per-anchor", type=int, default=6)
    parser.add_argument("--max-seconds", type=float, default=8)
    parser.add_argument("--max-bytes", type=int, default=10 * 1024 * 1024)
    parser.add_argument("--prior-retrieval-bytes", type=int, default=0)
    args = parser.parse_args()
    public = acquire(args)
    print(json.dumps({key: public[key] for key in ("clips", "speakers", "gutenbergBooks", "sealedManifestSha256", "sealedAtUtc")}))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
