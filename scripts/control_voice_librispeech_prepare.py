#!/usr/bin/env python3
"""Prepare exact, independently partitioned original LibriSpeech audio.

No pretrained weights, generated transcripts, label normalization, hidden
resampling, model activation, or scoring. The fit inventory contains only
fit audio/transcript paths and sealed held-out identities. The underlying
OpenSLR source is CC BY 4.0; the owner-admitted pinned source plan records
the official mirror revision, source digest, and deterministic selection.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
import wave

MAX_SAMPLES = 480_000
MAX_REFERENCE_BYTES = 6_000
IDENTITY = re.compile(r"^(\d+)-(\d+)-(\d+)$")


def sha_bytes(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def sha_file(path: Path) -> str:
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def seal_json(path: Path, value) -> str:
    with path.open("x", encoding="utf-8", newline="\n") as out:
        json.dump(value, out, ensure_ascii=False, separators=(",", ":"))
        out.write("\n")
        out.flush()
        os.fsync(out.fileno())
    return sha_file(path)


def source_file(root: Path, source: dict) -> Path:
    name = source["localFile"]
    if Path(name).name != name or not re.fullmatch(r"[a-z0-9.\-]+\.parquet", name):
        raise ValueError("Frozen source basename required")
    f = root / name
    if f.is_symlink() or f.resolve().parent != root or not f.is_file() or f.stat().st_size != source["bytes"]:
        raise ValueError(f"Original source extent changed: {name}")
    if not re.fullmatch(r"[a-f0-9]{64}", source["sourceSha256"]) or sha_file(f) != source["sourceSha256"]:
        raise ValueError(f"Original source digest changed: {name}")
    return f


def chapter_metadata(root: Path, plan: dict) -> dict:
    admission = plan.get("chapterMetadata")
    if not isinstance(admission, dict) or not re.fullmatch(r"[a-f0-9]{64}", admission.get("sha256", "")):
        raise ValueError("Exact original chapter, project, and Gutenberg book metadata required")
    files = []
    for field in ("file", "comparisonFile"):
        name = admission[field]
        if Path(name).name != name or name in ("", ".", ".."):
            raise ValueError("Exact metadata basename required")
        p = root / name
        if p.is_symlink() or p.resolve().parent != root or sha_file(p) != admission["sha256"]:
            raise ValueError("Original chapter metadata pin changed")
        files.append(p)
    if files[0] == files[1]:
        raise ValueError("Two separately acquired exact metadata copies required")
    mapping = {}
    for line in files[0].read_text(encoding="utf-8").splitlines():
        if not line.strip() or line.lstrip().startswith(";"):
            continue
        columns = [field.strip() for field in line.split("|", 7)]
        if len(columns) < 6 or not all(columns[i].isdigit() for i in (0,1,4,5)):
            raise ValueError("Original chapter metadata format changed")
        chapter, speaker, subset, project, book = columns[0], columns[1], columns[3], columns[4], columns[5]
        if chapter in mapping:
            raise ValueError("Duplicate original chapter identity")
        mapping[chapter] = (speaker, subset, project, book)
    if not mapping:
        raise ValueError("Original chapter metadata empty")
    return mapping


def selected_ids(parquet, speaker_limit: int, utterances_per_speaker: int) -> set[str]:
    """Metadata-only selection; never inspect waveform or reference labels."""
    if not isinstance(speaker_limit, int) or not isinstance(utterances_per_speaker, int) or min(speaker_limit, utterances_per_speaker) < 1:
        raise ValueError("Frozen positive cohort selection required")
    rows = {}
    seen = set()
    for batch in parquet.iter_batches(columns=["id", "speaker_id", "chapter_id"], batch_size=4096):
        for row in batch.to_pylist():
            identity = row["id"]
            match = IDENTITY.fullmatch(identity)
            if not match or identity in seen:
                raise ValueError("Duplicate or invalid original utterance identity")
            seen.add(identity)
            speaker, chapter, utterance = map(int, match.groups())
            if speaker != row["speaker_id"] or chapter != row["chapter_id"]:
                raise ValueError("Original audiobook metadata does not match utterance identity")
            rows.setdefault(speaker, []).append((chapter, utterance, identity))
    return {identity for speaker in sorted(rows)[:speaker_limit]
            for _, _, identity in sorted(rows[speaker])[:utterances_per_speaker]}


def flac_extent(raw: bytes) -> tuple[int, int, int, int]:
    if len(raw) < 42 or raw[:4] != b"fLaC" or raw[4] & 0x7f != 0 or int.from_bytes(raw[5:8], "big") != 34:
        raise ValueError("original FLAC STREAMINFO required")
    packed = int.from_bytes(raw[18:26], "big")
    return packed >> 44, ((packed >> 41) & 7) + 1, ((packed >> 36) & 31) + 1, packed & ((1 << 36) - 1)


def decode_flac(raw: bytes, ffmpeg: str) -> bytes:
    rate, channels, bits, samples = flac_extent(raw)
    if (rate, channels, bits) != (16000, 1, 16) or not 1 <= samples <= MAX_SAMPLES:
        raise ValueError("original recording exceeds exact native PCM profile or utterance extent")
    # No -ar, -ac, filter, normalization, or timestamp modification: decode
    # the original verified mono PCM16 FLAC into its lossless sample bytes.
    proc = subprocess.run([ffmpeg, "-nostdin", "-v", "error", "-f", "flac", "-i", "pipe:0",
                           "-map", "0:a:0", "-acodec", "pcm_s16le", "-f", "s16le", "pipe:1"],
                          input=raw, stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=30, check=False)
    if proc.returncode or len(proc.stdout) != samples * 2:
        raise ValueError("original FLAC lossless sample extent not reproduced")
    pcm = proc.stdout
    # The native acoustic front end explicitly refuses clipped source hops.
    # Preserve the physical rule; do not normalize or replace the recording.
    # Test actual aligned signed samples without allocating a new byte slice
    # for every frame. This preserves the PCM identity and clipping criterion.
    from array import array
    import sys
    sample_values=array("h");sample_values.frombytes(pcm)
    if sys.byteorder!="little":sample_values.byteswap()
    if min(sample_values)==-32768 or max(sample_values)==32767:
        raise ValueError("original recording contains a clipped PCM sample")
    return pcm


def write_wav(path: Path, pcm: bytes) -> None:
    with path.open("xb") as file, wave.open(file, "wb") as wav:
        wav.setnchannels(1)
        wav.setsampwidth(2)
        wav.setframerate(16000)
        wav.writeframes(pcm)


def prepare_partition(stage: Path, plan: dict, source: dict, parquet, ffmpeg: str, chapters: dict):
    partition = source["partition"]
    ids = selected_ids(parquet, source["speakerLimit"], source["utterancesPerSpeaker"])
    if not ids:
        raise ValueError(f"Frozen {partition} cohort is empty")
    directory = stage / partition
    directory.mkdir()
    raw_dir = directory / "original-flac"
    raw_dir.mkdir()
    accepted, refused = [], []
    found = set()
    # Read each source partition separately. Only the exact source preparation
    # stage sees held-out files; the fit inventory below exposes no held-out
    # audio or transcript paths to the fitting operator.
    for batch in parquet.iter_batches(columns=["id", "audio", "text"], batch_size=16):
        for row in batch.to_pylist():
            identity = row["id"]
            if identity not in ids:
                continue
            if identity in found:
                raise ValueError("Original utterance identity repeated during retrieval")
            found.add(identity)
            audio = row["audio"]
            raw = audio.get("bytes") if isinstance(audio, dict) else None
            if not isinstance(raw, bytes):
                raise ValueError("Exact embedded original audio bytes required")
            flac_pin = sha_bytes(raw)
            reference = row["text"]
            if not isinstance(reference, str):
                raise ValueError("Original text reference type changed")
            transcript = reference.encode("utf-8")
            speaker, chapter, _ = IDENTITY.fullmatch(identity).groups()
            entry = chapters.get(chapter)
            expected_subset = {"fit":"train-clean-100","calibration":"dev-clean","evaluation":"test-clean"}[partition]
            if entry is None or entry[:2] != (speaker, expected_subset):
                raise ValueError("Original utterance speaker or corpus subset differs from chapter metadata")
            _, subset, project, book = entry
            if (speaker in {"1580","6930","8455"} or book in {"108","2681","27067"} or
                    identity in {"6930-75918-0000","8455-210777-0028","1580-141083-0051"}):
                raise ValueError("Protected historical speech source intersects the frozen candidate cohort")
            # Match the native permanent-exclusion identity namespace rather
            # than inventing chapter-only aliases for the original works.
            base = {"id": identity, "partition": partition, "speakerId": speaker,
                    "sourceGroup": f"gutenberg:{book}", "librispeechChapterId": chapter,
                    "librivoxProjectId": project,"gutenbergBookId": book,"originalSubset": subset,
                    "originalFlacSha256": flac_pin, "originalTranscriptSha256": sha_bytes(transcript),
                    "sourceParquetSha256": source["sourceSha256"],"chapterMetadataSha256":plan["chapterMetadata"]["sha256"]}
            try:
                if not transcript or len(transcript) > MAX_REFERENCE_BYTES or any(ord(c) < 32 or 127 <= ord(c) <= 159 for c in reference):
                    raise ValueError("original reference exceeds exact native text extent")
                pcm = decode_flac(raw, ffmpeg)
            except ValueError as rejected:
                refused.append(base | {"reason": str(rejected)})
                continue
            # The exact original source remains immutable, alongside the
            # deterministic decoded PCM16 transport and untouched text bytes.
            flac_path, wav_path, text_path = raw_dir / (identity+".flac"), directory / (identity+".wav"), directory / (identity+".txt")
            flac_path.write_bytes(raw)
            write_wav(wav_path, pcm)
            text_path.write_bytes(transcript)
            pcm_pin = sha_bytes(pcm)
            source_root = f"openslr/librispeech_asr@{plan['sourceCommit']}:{source['sourceSha256']}:{identity}:{flac_pin}:{plan['chapterMetadata']['sha256']}"
            accepted.append(base | {"sourceRoot": source_root, "sourceSha256": sha_file(wav_path), "pcmSha256": pcm_pin,
                                    "sourcePcmSha256": pcm_pin, "transcriptSha256": sha_bytes(transcript),
                                    "permissionId": f"openslr:12:cc-by-4.0:{partition}:{identity}", "kind": "human",
                                    "samples": len(pcm)//2, "audioFile": str(wav_path.relative_to(stage)),
                                    "transcriptFile": str(text_path.relative_to(stage)),
                                    "originalFlacFile": str(flac_path.relative_to(stage))})
    if found != ids or len(accepted)+len(refused) != len(ids):
        raise ValueError("Selected source extent not completely accounted for")
    return sorted(accepted, key=lambda x: tuple(map(int, x["id"].split("-")))), sorted(refused, key=lambda x:x["id"])


def validate_partitions(rows: dict):
    identities = {partition: {field: {r[field] for r in records}
                                for field in ("id","speakerId","sourceGroup","librivoxProjectId","gutenbergBookId","originalFlacSha256","sourceSha256","pcmSha256")}
                  for partition, records in rows.items()}
    for partition, records in rows.items():
        if not records or len(identities[partition]["id"]) != len(records) or len(identities[partition]["pcmSha256"]) != len(records):
            raise ValueError(f"Empty or duplicate admitted {partition} recordings")
        for other in rows:
            if other <= partition:
                continue
            if any(identities[partition][key] & identities[other][key] for key in identities[partition]):
                raise ValueError("Fit, calibration and evaluation intersect in original source, speaker, work or PCM")
    if len(identities["fit"]["speakerId"]) < 2:
        raise ValueError("Independent fit speaker evidence required")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source-plan", type=Path, required=True)
    parser.add_argument("--plan-sha256", required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--ffmpeg", default="ffmpeg")
    parser.add_argument("--hidden", type=int, required=True)
    parser.add_argument("--learning-rate", type=float, required=True)
    parser.add_argument("--batch-size", type=int, required=True)
    parser.add_argument("--epochs", type=int, required=True)
    args = parser.parse_args()
    if not 16 <= args.hidden <= 128 or not 0 < args.learning_rate <= 0.1 or not 1 <= args.batch_size <= 4 or args.epochs < 1:
        parser.error("Explicit native physical fit profile required")
    import pyarrow.parquet as pq
    source_plan = args.source_plan.resolve(strict=True)
    if sha_file(source_plan) != args.plan_sha256:
        raise ValueError("Frozen original source plan digest changed")
    plan = json.loads(source_plan.read_text(encoding="utf-8"))
    if plan.get("schema") != "asterion.control.librispeech-original-cohort/1" or plan.get("license") != "CC BY 4.0" or plan.get("frozenBeforeAudioRetrieval") is not True:
        raise ValueError("Frozen licensed original LibriSpeech cohort required")
    if {r["partition"] for r in plan["sources"]} != {"fit","calibration","evaluation"} or len(plan["sources"]) != 3:
        raise ValueError("Three exact disjoint original partitions required")
    chapters = chapter_metadata(source_plan.parent, plan)
    output = args.output.resolve()
    if output.exists():
        raise ValueError("Independent new source cohort directory required")
    output.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=output.parent, prefix=".voice-source-") as temp:
        stage = Path(temp)
        rows, rejected = {}, {}
        for source in plan["sources"]:
            original = source_file(source_plan.parent, source)
            rows[source["partition"]], rejected[source["partition"]] = prepare_partition(stage, plan, source, pq.ParquetFile(original), args.ffmpeg, chapters)
        validate_partitions(rows)
        permissions = {"schema": "asterion.control.acoustic-permissions/1", "authorizedSources":[
            {"permissionId":r["permissionId"],"sourceRoot":r["sourceRoot"],"sourceSha256":r["sourceSha256"],"permittedUse":"fit"}
            for r in rows["fit"]]}
        permission_pin = seal_json(stage/"fit-permissions.json", permissions)
        fit = [{key:r[key] for key in ("id","audioFile","transcriptFile","sourceRoot","sourceSha256","transcriptSha256","speakerId","sourceGroup","permissionId","kind")}
               for r in rows["fit"]]
        excluded = [{key:r[key] for key in ("partition","id","sourceSha256","pcmSha256","sourcePcmSha256","speakerId","sourceGroup")}
                    for partition in ("calibration","evaluation") for r in rows[partition]]
        spec = {"language":"en","vocabulary":[],"hidden":args.hidden,"seed":0x4153544552494f4e,"beamWidth":8,
                "maximumTokens":1024,"minimumSequenceMargin":0.05}
        fit_inventory = {"schema":"asterion.control.temporal-fit-inventory/1","permissionManifestSha256":permission_pin,
                         "spec":spec,"fit":fit,"excluded":excluded,"learningRate":args.learning_rate,"batchSize":args.batch_size,"epochs":args.epochs}
        inventory_pin = seal_json(stage/"fit-inventory.json", fit_inventory)
        for partition in ("calibration","evaluation"):
            seal_json(stage/f"{partition}-source-evidence.json", {"schema":"asterion.control.native-original-acoustic-holdout/1","partition":partition,"rows":rows[partition]})
        seal_json(stage/"original-source-receipt.json", {"schema":"asterion.control.native-original-acoustic-source-receipt/1",
            "sourcePlanSha256":args.plan_sha256,"sourcePlan":plan,"admitted":rows,"refused":rejected,
            "fitInventorySha256":inventory_pin,"fitPermissionSha256":permission_pin,"normalizationPerformed":False,
            "externalWeights":False,"recognitionAcquired":False,"activationAuthorized":False})
        if output.exists():
            raise ValueError("Source cohort destination changed")
        stage.rename(output)
    print(json.dumps({"state":"original_source_cohort_prepared","fitInventorySha256":inventory_pin,
        "recordings":{k:len(v) for k,v in rows.items()},"refused":{k:len(v) for k,v in rejected.items()},
        "independentSelectionScored":False,"recognitionAcquired":False,"activationAuthorized":False}),flush=True)


if __name__ == "__main__":
    main()
