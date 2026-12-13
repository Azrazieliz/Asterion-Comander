#!/usr/bin/env python3
"""Fit and evaluate the unaccepted native acoustic producer from explicit evidence.

No acquisition, download, permission creation, resampling, automatic alignment,
production activation, platform speech or outside intelligence is performed.
Expected evaluation text stays in this Python evaluator, outside the PCM session.
"""
from __future__ import annotations

import argparse
import array
from collections import Counter, defaultdict
from dataclasses import dataclass
from datetime import datetime, timezone
import hashlib
import json
import os
from pathlib import Path
import queue
import struct
import subprocess
import sys
import tempfile
import threading
import time
import unicodedata

MANIFEST_SCHEMA = "asterion.control.acoustic-evidence-manifest/1"
PERMISSION_SCHEMA = "asterion.control.acoustic-evidence-permissions/1"
ALIGNMENT_SCHEMA = "asterion.control.acoustic-frame-labels/1"
ARTIFACT_SCHEMA = "asterion.control.acoustic-symbol-statistics/1"
MECHANISM = "asterion.native.logmel-diagonal-symbol-distance/1"
PURPOSE = "development_evaluation"
FRAME = 320
RATE = 16000
MAX_WINDOW = 128000
MAX_REQUEST = 1048576
MAX_ARTIFACT = 524288
MAX_CASES = 512
MAX_TOTAL_PCM_BYTES = 64 * 1024 * 1024
CATEGORIES = {"speech", "silence", "unsupported_speech", "ambiguity", "noise", "truncated"}
ROOT = Path(__file__).resolve().parents[1]


class EvidenceError(ValueError):
    pass


def fail(message: str) -> None:
    raise EvidenceError(message)


def encoded(value) -> bytes:
    return json.dumps(value, ensure_ascii=False, allow_nan=False, separators=(",", ":")).encode("utf-8")


def sha(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def file_sha(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for part in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(part)
    return digest.hexdigest()


def object_pairs(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            fail("Duplicate JSON key: " + key)
        result[key] = value
    return result


def parse_json(raw: bytes):
    try:
        return json.loads(raw.decode("utf-8"), object_pairs_hook=object_pairs,
                          parse_constant=lambda value: fail("Nonfinite JSON number: " + value))
    except (UnicodeError, json.JSONDecodeError) as error:
        fail("Invalid strict UTF-8 JSON: " + str(error))


def keys(value, required: set[str], optional: set[str] = frozenset()) -> None:
    if not isinstance(value, dict) or set(value) - required - optional or required - set(value):
        fail("Object fields do not match the declared evidence schema")


def identifier(value, name: str) -> str:
    if not isinstance(value, str) or not value.strip() or len(value.encode("utf-8")) > 512 \
            or any(unicodedata.category(c) in {"Cc", "Cs"} for c in value):
        fail("Bounded exact identifier required: " + name)
    return value


def hash_value(value, name: str) -> str:
    if not isinstance(value, str) or len(value) != 64 or any(c not in "0123456789abcdef" for c in value):
        fail("Lowercase SHA-256 required: " + name)
    return value


def integer(value, name: str, minimum: int = 0, maximum: int = 2**63 - 1) -> int:
    if type(value) is not int or not minimum <= value <= maximum:
        fail("Exact bounded integer required: " + name)
    return value


def read_pinned(path: Path, expected: str | None, snapshots: dict[Path, str], limit: int) -> bytes:
    path = path.resolve(strict=True)
    if not path.is_file() or path.stat().st_size > limit:
        fail("Input is not a bounded regular file: " + str(path))
    raw = path.read_bytes()
    actual = sha(raw)
    if expected is not None and actual != hash_value(expected, str(path)):
        fail("Input changed or hash does not match: " + str(path))
    if path in snapshots and snapshots[path] != actual:
        fail("Input changed during admission: " + str(path))
    snapshots[path] = actual
    return raw


def local_path(base: Path, value) -> Path:
    if not isinstance(value, str) or not value or "\0" in value:
        fail("Explicit local file path required")
    return (base / value).resolve(strict=True)


def pcm_values(raw: bytes) -> list[int]:
    values = array.array("h")
    values.frombytes(raw)
    if sys.byteorder != "little":
        values.byteswap()
    return values.tolist()


@dataclass(frozen=True)
class Wav:
    path: Path
    digest: str
    data_offset: int
    samples: int


def inspect_wav(path: Path, expected: str, snapshots: dict[Path, str]) -> Wav:
    """Strict RIFF PCM16 admission; metadata is skipped, audio is never converted."""
    path = path.resolve(strict=True)
    if not path.is_file() or path.stat().st_size > 512 * 1024 * 1024:
        fail("WAV must be a regular file no larger than 512 MiB")
    before = path.stat()
    digest = file_sha(path)
    if digest != hash_value(expected, "sourceSha256"):
        fail("Original WAV hash mismatch: " + str(path))
    fmt = None
    data = None
    with path.open("rb") as stream:
        header = stream.read(12)
        if len(header) != 12 or header[:4] != b"RIFF" or header[8:] != b"WAVE":
            fail("Only an exact little-endian RIFF/WAVE PCM source is supported")
        extent = struct.unpack_from("<I", header, 4)[0] + 8
        if extent != before.st_size:
            fail("RIFF extent differs from actual bytes; no trailing or truncated source is admitted")
        chunks = 0
        while stream.tell() < extent:
            chunks += 1
            if chunks > 4096:
                fail("WAV chunk budget exceeded")
            chunk = stream.read(8)
            if len(chunk) != 8:
                fail("Truncated WAV chunk header")
            name, length = chunk[:4], struct.unpack_from("<I", chunk, 4)[0]
            begin = stream.tell()
            end = begin + length + (length & 1)
            if end > extent:
                fail("WAV chunk extends beyond original source")
            if name == b"fmt ":
                if fmt is not None or length not in {16, 18}:
                    fail("One supported PCM format chunk is required")
                fmt = stream.read(length)
                codec, channels, rate, byte_rate, alignment, bits = struct.unpack_from("<HHIIHH", fmt)
                if (codec, channels, rate, byte_rate, alignment, bits) != (1, 1, RATE, RATE * 2, 2, 16) \
                        or (length == 18 and fmt[16:] != b"\0\0"):
                    fail("Source must already be original 16000 Hz mono signed PCM16; conversion is not implicit")
            elif name == b"data":
                if data is not None or length == 0 or length % 2:
                    fail("One nonempty whole-sample PCM data chunk is required")
                data = (begin, length // 2)
            stream.seek(end)
    after = path.stat()
    if (before.st_dev, before.st_ino, before.st_size, before.st_mtime_ns) != \
            (after.st_dev, after.st_ino, after.st_size, after.st_mtime_ns):
        fail("Original WAV changed during admission")
    if fmt is None or data is None:
        fail("WAV source lacks its format or audio data")
    if path in snapshots and snapshots[path] != digest:
        fail("Original source was rebound to different bytes")
    snapshots[path] = digest
    return Wav(path, digest, *data)


def collapse(labels: list[int], vocabulary: list[str]) -> str:
    result, previous = [], None
    for label in labels:
        if label != 0 and label != previous:
            result.append(vocabulary[label])
        previous = label
    return "".join(result)


def vocabulary_valid(vocabulary) -> list[str]:
    if not isinstance(vocabulary, list) or not 2 <= len(vocabulary) <= 256 or vocabulary[0] != "" \
            or any(not isinstance(s, str) or len(s) != 1 or unicodedata.category(s) in {"Cc", "Cs"}
                   for s in vocabulary[1:]) or len(set(vocabulary)) != len(vocabulary):
        fail("Vocabulary must contain one empty CTC blank followed by unique Unicode scalars, not phones or words")
    return vocabulary


@dataclass(frozen=True)
class Case:
    item: dict
    pcm: bytes
    transcript: str
    labels: list[int] | None
    native_alignment_sha256: str | None
    source_samples: int


@dataclass
class Prepared:
    manifest: dict
    permissions: dict
    cases: list[Case]
    snapshots: dict[Path, str]
    manifest_sha256: str
    permissions_sha256: str


def prepare(manifest_path: Path, permissions_path: Path, purpose: str) -> Prepared:
    snapshots: dict[Path, str] = {}
    manifest_path = manifest_path.resolve(strict=True)
    permissions_path = permissions_path.resolve(strict=True)
    manifest_raw = read_pinned(manifest_path, None, snapshots, 4 * 1024 * 1024)
    permission_raw = read_pinned(permissions_path, None, snapshots, 4 * 1024 * 1024)
    manifest, permissions = parse_json(manifest_raw), parse_json(permission_raw)
    keys(manifest, {"schema", "purpose", "language", "evidenceKind", "frontendSha256", "cases"}, {"vocabulary"})
    if manifest["schema"] != MANIFEST_SCHEMA or manifest["purpose"] != purpose \
            or manifest["language"] not in {"en", "fr"} \
            or manifest["evidenceKind"] not in {"human", "synthetic_engineering"}:
        fail("Unsupported evidence manifest schema, purpose, language or kind")
    hash_value(manifest["frontendSha256"], "frontendSha256")
    vocabulary = vocabulary_valid(manifest.get("vocabulary")) if purpose == "fit" else None
    if purpose == "evaluation" and "vocabulary" in manifest:
        fail("Evaluation vocabulary comes only from the pinned candidate artifact")
    keys(permissions, {"schema", "grants"})
    if permissions["schema"] != PERMISSION_SCHEMA or not isinstance(permissions["grants"], list):
        fail("Explicit versioned permission grants are required")
    grants = {}
    for grant in permissions["grants"]:
        keys(grant, {"id", "authority", "explicitAuthorization", "sourceRoot", "sourceSha256", "sourceGroup",
                     "speakerId", "evidenceKind", "permittedUses", "windows"})
        identifier(grant["id"], "permission id")
        identifier(grant["authority"], "permission authority")
        for field in ("sourceRoot", "sourceGroup", "speakerId"):
            identifier(grant[field], field)
        hash_value(grant["sourceSha256"], "permission sourceSha256")
        if grant["id"] in grants or grant["explicitAuthorization"] is not True \
                or grant["evidenceKind"] not in {"human", "synthetic_engineering"} \
                or not isinstance(grant["permittedUses"], list) or not grant["permittedUses"] \
                or any(use not in {"fit", "evaluation"} for use in grant["permittedUses"]) \
                or not isinstance(grant["windows"], list) or not grant["windows"]:
            fail("Duplicate, implicit, malformed or unsupported evidence authorization")
        for window in grant["windows"]:
            keys(window, {"startSample", "endSample", "transcriptSha256", "alignmentSha256"})
            start = integer(window["startSample"], "grant startSample")
            integer(window["endSample"], "grant endSample", start + 1)
            hash_value(window["transcriptSha256"], "grant transcriptSha256")
            if window["alignmentSha256"] is not None:
                hash_value(window["alignmentSha256"], "grant alignmentSha256")
        grants[grant["id"]] = grant
    if not isinstance(manifest["cases"], list) or not 1 <= len(manifest["cases"]) <= MAX_CASES:
        fail("A bounded nonempty evidence case list is required")
    result, ids, pcm_hashes, intervals, source_identities, audio_cache = [], set(), set(), defaultdict(list), {}, {}
    total_bytes = 0
    for item in manifest["cases"]:
        common = {"id", "audioPath", "sourceRoot", "sourceSha256", "sourceGroup", "speakerId", "permissionId",
                  "startSample", "endSample", "pcmSha256", "transcriptPath", "transcriptSha256"}
        extra = {"alignmentPath", "alignmentSha256"} if purpose == "fit" else \
                {"category", "spokenLanguage", "expectedDisposition", "truncated"}
        keys(item, common | extra)
        for field in ("id", "sourceRoot", "sourceGroup", "speakerId", "permissionId"):
            identifier(item[field], field)
        if item["id"] in ids:
            fail("Duplicate evidence id")
        ids.add(item["id"])
        for field in ("sourceSha256", "pcmSha256", "transcriptSha256"):
            hash_value(item[field], field)
        start = integer(item["startSample"], "startSample")
        end = integer(item["endSample"], "endSample", start + 1, start + MAX_WINDOW)
        if start % FRAME or (purpose == "fit" and end % FRAME):
            fail("Explicit source windows must start on the declared 320-sample clock; fit windows must end there too")
        grant = grants.get(item["permissionId"])
        if grant is None or purpose not in grant["permittedUses"] \
                or grant["evidenceKind"] != manifest["evidenceKind"] \
                or any(grant[field] != item[field] for field in ("sourceRoot", "sourceSha256", "sourceGroup", "speakerId")):
            fail("No exact explicit authorization for this original source, speaker, group, kind and purpose")
        authorized_window = {"startSample": start, "endSample": end, "transcriptSha256": item["transcriptSha256"],
                             "alignmentSha256": item.get("alignmentSha256")}
        if authorized_window not in grant["windows"]:
            fail("Window, literal transcription or alignment is outside the exact permission grant")
        identity = (item["sourceRoot"], item["sourceGroup"], item["speakerId"])
        if item["sourceSha256"] in source_identities and source_identities[item["sourceSha256"]] != identity:
            fail("One original source cannot be relabeled as different speakers or source groups")
        source_identities[item["sourceSha256"]] = identity
        if any(start < b and a < end for a, b in intervals[item["sourceSha256"]]):
            fail("Overlapping windows from the same original source are not independent fitting/evaluation cases")
        intervals[item["sourceSha256"]].append((start, end))
        path = local_path(manifest_path.parent, item["audioPath"])
        if path not in audio_cache:
            audio_cache[path] = inspect_wav(path, item["sourceSha256"], snapshots)
        audio = audio_cache[path]
        if audio.digest != item["sourceSha256"] or end > audio.samples:
            fail("Audio source pin or requested original sample bounds disagree")
        with audio.path.open("rb") as stream:
            stream.seek(audio.data_offset + start * 2)
            pcm = stream.read((end - start) * 2)
        if len(pcm) != (end - start) * 2 or sha(pcm) != item["pcmSha256"]:
            fail("Exact authorized PCM window bytes do not match")
        if item["pcmSha256"] in pcm_hashes:
            fail("Duplicate PCM bytes cannot count as additional evidence")
        pcm_hashes.add(item["pcmSha256"])
        total_bytes += len(pcm)
        if total_bytes > MAX_TOTAL_PCM_BYTES:
            fail("Evidence working set exceeds the 64 MiB PCM admission budget")
        text_raw = read_pinned(local_path(manifest_path.parent, item["transcriptPath"]),
                               item["transcriptSha256"], snapshots, 16384)
        try:
            transcript = text_raw.decode("utf-8")
        except UnicodeError:
            fail("Transcriptions must be exact UTF-8 text")
        labels, native_alignment = None, None
        if purpose == "fit":
            if any(unicodedata.category(c) in {"Cc", "Cs"} for c in transcript):
                fail("Fit transcript contains control or non-scalar characters unsupported by the vocabulary")
            alignment = parse_json(read_pinned(local_path(manifest_path.parent, item["alignmentPath"]),
                                              item["alignmentSha256"], snapshots, 65536))
            keys(alignment, {"schema", "sampleRate", "frameSamples", "hopSamples", "frameOriginSample",
                             "vocabularySha256", "transcriptSha256", "labels"})
            if alignment["schema"] != ALIGNMENT_SCHEMA or any(type(alignment[key]) is not int for key in
                    ("sampleRate", "frameSamples", "hopSamples", "frameOriginSample")) \
                    or (alignment["sampleRate"], alignment["frameSamples"], alignment["hopSamples"], alignment["frameOriginSample"]) \
                        != (RATE, FRAME, FRAME, start) \
                    or alignment["vocabularySha256"] != sha(encoded(vocabulary)) \
                    or alignment["transcriptSha256"] != item["transcriptSha256"]:
                fail("Alignment front end, scalar vocabulary, transcript or source clock is incompatible")
            labels = alignment["labels"]
            if not isinstance(labels, list) or len(labels) != (end - start) // FRAME:
                fail("One explicit scalar-CTC label is required per complete acoustic frame")
            for label in labels:
                integer(label, "frame label", 0, len(vocabulary) - 1)
            if collapse(labels, vocabulary) != transcript:
                fail("Aligned scalar labels do not collapse to the exact authorized literal transcript")
            native_alignment = sha(encoded(labels))
        else:
            if item["category"] not in CATEGORIES or item["spokenLanguage"] not in {"en", "fr", "other", "none", "unknown"} \
                    or item["expectedDisposition"] not in {"transcript", "abstain"} \
                    or type(item["truncated"]) is not bool or item["truncated"] != (item["category"] == "truncated"):
                fail("Evaluation category, language, expected disposition and truncation must be explicit")
            if item["category"] == "speech" and (not transcript or item["expectedDisposition"] != "transcript"):
                fail("Ordinary speech evaluation requires a nonempty independent reference transcript")
            if item["category"] == "speech" and item["spokenLanguage"] != manifest["language"]:
                fail("Ordinary speech must be evaluated under its separately pinned language artifact")
            if item["category"] != "speech" and item["expectedDisposition"] != "abstain":
                fail("Negative acoustic categories must explicitly expect abstention")
            if item["category"] in {"silence", "noise"} and transcript:
                fail("Silence/noise references must explicitly contain zero spoken text")
            if item["category"] in {"silence", "noise"} and item["spokenLanguage"] != "none":
                fail("Silence/noise have no spoken language; they cannot enter language accuracy totals")
        result.append(Case(item, pcm, transcript, labels, native_alignment, audio.samples))
    if purpose == "fit":
        counts = Counter(label for case in result for label in case.labels)
        if any(counts[i] < 2 for i in range(len(vocabulary))):
            fail("Fit corpus must include at least two aligned frames for blank and every vocabulary scalar; this is only coverage, not competence")
    prepared = Prepared(manifest, permissions, result, snapshots, sha(manifest_raw), sha(permission_raw))
    verify_unchanged(prepared)
    return prepared


def verify_unchanged(prepared: Prepared) -> None:
    for path, digest in prepared.snapshots.items():
        if file_sha(path) != digest:
            fail("Admitted evidence or authorization changed: " + str(path))


class Kernel:
    """One actual native process with bounded line transport and per-call timeout."""
    def __init__(self, path: Path, boundary: str | None = "--voice-host", timeout: float = 120,
                 max_request: int = MAX_REQUEST):
        if max_request != MAX_REQUEST and (boundary != "--acoustic-fit-host" or max_request != 4 * MAX_REQUEST):
            fail("Only the dedicated native acoustic fit boundary permits a 4 MiB request")
        self.path, self.timeout = path.resolve(strict=True), timeout
        self.max_request = max_request
        self.digest = file_sha(self.path)
        self.stderr = tempfile.TemporaryFile()
        self.process = subprocess.Popen([str(self.path), *([boundary] if boundary else [])], stdin=subprocess.PIPE,
                                        stdout=subprocess.PIPE, stderr=self.stderr)
        self.responses = queue.Queue()
        self.closed = False
        def read():
            try:
                while True:
                    line = self.process.stdout.readline(2 * MAX_REQUEST + 1)
                    if not line:
                        self.responses.put(EvidenceError("Native kernel closed before its response")); return
                    if len(line) > 2 * MAX_REQUEST or not line.endswith(b"\n"):
                        self.responses.put(EvidenceError("Native response exceeds the bounded line transport")); return
                    self.responses.put(line)
            except BaseException as error:
                self.responses.put(error)
        self.reader = threading.Thread(target=read, daemon=True)
        self.reader.start()

    def call(self, request: dict) -> dict:
        payload = encoded(request)
        if len(payload) > self.max_request:
            fail("Native request exceeds its exact boundary cap; no implicit evidence trimming or relabeling is permitted")
        if self.closed:
            fail("Native process is already closed")
        started = time.monotonic()
        write_errors = []
        def write():
            try:
                self.process.stdin.write(payload + b"\n"); self.process.stdin.flush()
            except BaseException as error:
                write_errors.append(error)
        writer = threading.Thread(target=write, daemon=True)
        writer.start(); writer.join(self.timeout)
        if writer.is_alive():
            # Kill before closing BufferedWriter: a blocked writer thread may
            # hold its lock, so closing the pipe first could wait forever.
            self.process.kill()
            writer.join(2)
            self.close(); fail("Native request write timed out")
        if write_errors:
            fail("Native request write failed: " + str(write_errors[0]))
        try:
            response = self.responses.get(timeout=max(0.001, self.timeout - (time.monotonic() - started)))
        except queue.Empty:
            self.close(); fail("Native computation timed out")
        if isinstance(response, BaseException):
            fail(str(response))
        envelope = parse_json(response)
        if not isinstance(envelope, dict) or envelope.get("ok") is not True or not isinstance(envelope.get("result"), dict):
            fail("Native request rejected: " + str(envelope.get("error") if isinstance(envelope, dict) else envelope))
        return envelope["result"]

    def peak_rss(self) -> int | None:
        try:
            for line in Path(f"/proc/{self.process.pid}/status").read_text().splitlines():
                if line.startswith("VmHWM:"):
                    return int(line.split()[1])
        except (OSError, ValueError):
            pass
        return None

    def close(self) -> None:
        if self.closed:
            return
        self.closed = True
        try:
            self.process.stdin.close()
        except (BrokenPipeError, OSError):
            pass
        try:
            self.process.wait(timeout=2)
        except subprocess.TimeoutExpired:
            self.process.kill(); self.process.wait(timeout=2)
        self.process.stdout.close(); self.stderr.close()

    def __enter__(self):
        return self

    def __exit__(self, *_):
        self.close()


def binding(text: str) -> dict:
    return {"artifactJson": text, "artifactSha256": sha(text.encode("utf-8")), "purpose": PURPOSE}


def profile_check(profile: dict, prepared: Prepared) -> None:
    if profile.get("mechanism") != MECHANISM or profile.get("frontendSha256") != prepared.manifest["frontendSha256"] \
            or profile.get("recognitionAcquired") is not False:
        fail("Pinned evidence does not match the native scorer mechanism/front-end version or acceptance state")
    front = profile.get("frontend", {})
    if (front.get("sampleRate"), front.get("channels"), front.get("frameSamples"), front.get("hopSamples"),
            front.get("labelKind"), front.get("frameOrigin")) != \
            (RATE, 1, FRAME, FRAME, "unicode-scalar-ctc", "first-observed-analysis-sample"):
        fail("Native acoustic clock/label contract is unsupported")


def artifact_check(text: str, expected: str, prepared: Prepared) -> dict:
    raw = text.encode("utf-8")
    if len(raw) > MAX_ARTIFACT or sha(raw) != hash_value(expected, "artifactSha256"):
        fail("Candidate artifact byte pin or bound is invalid")
    artifact = parse_json(raw)
    if not isinstance(artifact, dict) or artifact.get("schema") != ARTIFACT_SCHEMA or artifact.get("mechanism") != MECHANISM \
            or artifact.get("language") != prepared.manifest["language"] \
            or artifact.get("frontendSha256") != prepared.manifest["frontendSha256"] \
            or artifact.get("state") != "fitted_unaccepted" or not isinstance(artifact.get("evidence"), list) \
            or not artifact["evidence"] or len(artifact["evidence"]) > MAX_CASES:
        fail("A compatible fitted_unaccepted candidate with explicit fit evidence is required")
    vocabulary_valid(artifact.get("vocabulary"))
    for fit in artifact["evidence"]:
        for key in ("sourceRoot", "sourceGroup", "speakerId", "permissionId", "id"):
            identifier(fit.get(key), "artifact fit " + key)
        for key in ("sourceSha256", "pcmSha256", "transcriptSha256", "alignmentSha256"):
            hash_value(fit.get(key), "artifact fit " + key)
        if fit.get("permittedUse") != "fit" or fit.get("kind") != prepared.manifest["evidenceKind"]:
            fail("Candidate evidence purpose/kind cannot be relabeled for evaluation")
    return artifact


def independent(artifact: dict, prepared: Prepared) -> None:
    """Check every case against all fit evidence before any evaluation PCM runs."""
    fields = ("sourceRoot", "sourceSha256", "pcmSha256", "sourceGroup", "speakerId")
    for case in prepared.cases:
        for fit in artifact["evidence"]:
            for field in fields:
                if case.item[field] == fit[field]:
                    fail(f"E_EVIDENCE_LEAKAGE: evaluation {case.item['id']} overlaps fit {field}")


def edit_counts(reference: list[str], hypothesis: list[str]) -> dict:
    """Exact Levenshtein S/D/I; deterministic ties prefer substitution, deletion, insertion."""
    if len(reference) * len(hypothesis) > 16_000_000:
        fail("Exact edit-distance working set exceeds the declared evaluator bound")
    previous = [(i, 0, 0, i) for i in range(len(hypothesis) + 1)]
    for i, wanted in enumerate(reference, 1):
        row = [(i, 0, i, 0)]
        for j, actual in enumerate(hypothesis, 1):
            if wanted == actual:
                row.append(previous[j - 1]); continue
            cost, s, d, ins = previous[j - 1]
            options = [(cost + 1, s + 1, d, ins)]
            cost, s, d, ins = previous[j]
            options.append((cost + 1, s, d + 1, ins))
            cost, s, d, ins = row[j - 1]
            options.append((cost + 1, s, d, ins + 1))
            row.append(min(enumerate(options), key=lambda x: (x[1][0], x[0]))[1])
        previous = row
    cost, s, d, ins = previous[-1]
    return {"substitutions": s, "deletions": d, "insertions": ins, "errors": cost,
            "referenceUnits": len(reference), "hypothesisUnits": len(hypothesis),
            "rate": cost / len(reference) if reference else None,
            "scoredRate": bool(reference), "zeroReferenceReason": None if reference else "no_reference_units"}


def error_metrics(reference: str, hypothesis: str | None) -> dict:
    if hypothesis is not None and not isinstance(hypothesis, str):
        fail("Native final hypothesis must be a string or explicit null")
    actual = hypothesis or ""
    return {"abstained": hypothesis is None, "word": edit_counts(reference.split(), actual.split()),
            "character": edit_counts(list(reference), list(actual)),
            "normalization": "none; exact Unicode scalars including whitespace/punctuation; words use Unicode-whitespace splitting",
            "abstentionTreatment": "empty hypothesis; every nonempty reference unit is a deletion, never a zero-error success"}


def write_new(path: Path, value, *, raw: bool = False) -> str:
    data = value if raw else (json.dumps(value, indent=2, ensure_ascii=False, allow_nan=False) + "\n").encode("utf-8")
    with path.open("xb") as stream:
        stream.write(data); stream.flush(); os.fsync(stream.fileno())
    return sha(data)


def identity(kernel_path: Path, prepared: Prepared) -> dict:
    with Kernel(kernel_path, None, 30) as kernel:
        build = kernel.call({"operation": "foundation.inspect"})
    def git(*args):
        try:
            return subprocess.check_output(["git", *args], cwd=ROOT, text=True, stderr=subprocess.DEVNULL).strip()
        except (subprocess.CalledProcessError, FileNotFoundError):
            return None
    native_paths = [ROOT / "native/control-intelligence/src/voice/scorer.rs", ROOT / "native/control-intelligence/src/voice/session.rs"]
    return {"kernelSha256": file_sha(kernel_path), "toolSha256": file_sha(Path(__file__)),
            "manifestSha256": prepared.manifest_sha256, "permissionsSha256": prepared.permissions_sha256,
            "workingSourceCommit": git("rev-parse", "HEAD"), "workingSourceTree": git("rev-parse", "HEAD^{tree}"),
            "workingTreeDirty": bool(git("status", "--porcelain")),
            "nativeBuild": {key: build.get(key) for key in ("controlSourceRevision", "sourceDirtyAtBuild", "host")},
            "workingNativeSourceSha256": {str(p.relative_to(ROOT)): file_sha(p) for p in native_paths if p.is_file()},
            "sourceScope": "compiled identity comes from nativeBuild; working source hashes are not substituted for build provenance",
            "inputFiles": [{"path": str(p), "sha256": digest} for p, digest in prepared.snapshots.items()]}


def native_evidence(case: Case, start_frame: int, end_frame: int, vocabulary: list[str]) -> tuple[dict, str]:
    labels = case.labels[start_frame:end_frame]
    raw = case.pcm[start_frame * FRAME * 2:end_frame * FRAME * 2]
    transcript = collapse(labels, vocabulary)
    item = case.item
    start = item["startSample"] + start_frame * FRAME
    end = item["startSample"] + end_frame * FRAME
    evidence_id = item["id"] + f"#frames={start_frame}..{end_frame}"
    identifier(evidence_id, "derived fit evidence id")
    evidence = {"id": evidence_id, "sourceRoot": item["sourceRoot"], "sourceSha256": item["sourceSha256"],
                "pcmSha256": sha(raw), "transcriptSha256": sha(transcript.encode("utf-8")),
                "alignmentSha256": sha(encoded(labels)), "speakerId": item["speakerId"],
                "sourceGroup": item["sourceGroup"], "permissionId": item["permissionId"],
                "permittedUse": "fit", "kind": "", "startSample": start, "endSample": end}
    return {"evidence": evidence, "pcm": pcm_values(raw), "labels": labels, "transcript": transcript}, transcript


def fit(prepared: Prepared, kernel_path: Path, out: Path) -> dict:
    source = identity(kernel_path, prepared)
    out.mkdir(parents=True, exist_ok=False)
    checkpoints, previous, seen_pcm, seen_ids = [], None, set(), set()
    try:
        with Kernel(kernel_path) as kernel:
            profile = kernel.call({"operation": "voice.scorer.profile"}); profile_check(profile, prepared)
            for case in prepared.cases:
                frame = 0
                fragments = []
                while frame < len(case.labels):
                    # A split may occur only at an explicitly aligned transition
                    # that preserves whole-window CTC collapse when concatenated.
                    candidates = [end for end in range(frame + 1, len(case.labels) + 1)
                                  if end == len(case.labels) or case.labels[end - 1] == 0
                                  or case.labels[end] == 0 or case.labels[end - 1] != case.labels[end]]
                    request = None
                    for end in reversed(candidates):
                        recording, fragment = native_evidence(case, frame, end, prepared.manifest["vocabulary"])
                        recording["evidence"]["kind"] = prepared.manifest["evidenceKind"]
                        candidate = {"operation": "voice.scorer.fit", "fit": {
                            "language": prepared.manifest["language"], "vocabulary": prepared.manifest["vocabulary"],
                            "recording": recording, "prior": binding(previous) if previous is not None else None}}
                        if len(encoded(candidate)) <= MAX_REQUEST:
                            request = candidate; break
                    if request is None:
                        fail("No permission-preserving aligned split fits 1 MiB; provide smaller explicit windows or a separate candidate")
                    evidence = request["fit"]["recording"]["evidence"]
                    if evidence["pcmSha256"] in seen_pcm or evidence["id"] in seen_ids:
                        fail("Derived chunk duplicates PCM or an existing evidence id; splitting never waives replay protection")
                    seen_pcm.add(evidence["pcmSha256"]); seen_ids.add(evidence["id"])
                    started = time.perf_counter()
                    result = kernel.call(request)
                    elapsed = time.perf_counter() - started
                    previous = result.get("artifactJson")
                    if not isinstance(previous, str) or len(previous.encode("utf-8")) > MAX_ARTIFACT \
                            or sha(previous.encode("utf-8")) != result.get("artifactSha256") \
                            or result.get("state") not in {"accumulating_unaccepted", "fitted_unaccepted"} \
                            or result.get("recognitionAcquired") is not False or result.get("fitSources") != len(checkpoints) + 1:
                        fail("Native fit returned inconsistent artifact identity, coverage or acceptance state")
                    number = len(checkpoints) + 1
                    artifact_name = f"checkpoint-{number:04d}.json"
                    write_new(out / artifact_name, previous.encode("utf-8"), raw=True)
                    checkpoint = {"index": number, "caseId": case.item["id"], "artifact": artifact_name,
                                  "artifactSha256": result["artifactSha256"], "state": result["state"],
                                  "parentArtifactSha256": checkpoints[-1]["artifactSha256"] if checkpoints else None,
                                  "requestBytes": len(encoded(request)), "fitWallSeconds": elapsed,
                                  "originalWindow": {k: case.item[k] for k in ("startSample", "endSample", "pcmSha256", "transcriptSha256", "alignmentSha256")},
                                  "nativeEvidence": evidence, "derivedTranscriptSha256": sha(fragment.encode("utf-8")),
                                  "derivedFromExplicitAlignment": True, "purpose": PURPOSE}
                    write_new(out / f"checkpoint-{number:04d}.receipt.json", checkpoint)
                    checkpoints.append(checkpoint); fragments.append(fragment); frame = end
                if "".join(fragments) != case.transcript:
                    fail("Incremental fit fragments did not preserve the exact whole-window transcript")
            artifact = artifact_check(previous, sha(previous.encode("utf-8")), prepared)
            verify_unchanged(prepared)
            if file_sha(kernel_path) != source["kernelSha256"]:
                fail("Kernel binary changed during fitting")
            artifact_sha = write_new(out / "candidate.json", previous.encode("utf-8"), raw=True)
            receipt = {"schema": "asterion.control.acoustic-fit-receipt/1", "completedAtUtc": datetime.now(timezone.utc).isoformat(),
                       "ok": True, "language": prepared.manifest["language"], "evidenceKind": prepared.manifest["evidenceKind"],
                       "state": artifact["state"], "purpose": PURPOSE, "artifact": "candidate.json", "artifactSha256": artifact_sha,
                       "sourceIdentity": source, "frontend": profile, "checkpoints": checkpoints,
                       "originalSources": len({c.item["sourceSha256"] for c in prepared.cases}),
                       "speakers": len({c.item["speakerId"] for c in prepared.cases}), "nativePeakRssKiB": kernel.peak_rss(),
                       "memoryScope": "native process VmHWM on Linux when available, excludes Python; not a device result",
                       "recognitionAcquired": False, "humanAsrQualification": False, "androidExecuted": False,
                       "permissionBoundary": "exact supplied attestations verified; the tool neither creates permission nor authenticates legal ownership"}
            write_new(out / "fit-receipt.json", receipt)
            return receipt
    except BaseException as error:
        write_new(out / "failure.json", {"ok": False, "stage": "fit", "error": str(error), "sourceIdentity": source,
                                       "completedCheckpoints": len(checkpoints), "productionActivation": False})
        raise


def run_case(kernel: Kernel, case: Case, artifact_text: str, language: str) -> dict:
    started = time.perf_counter()
    opened = kernel.call({"operation": "voice.open", "sampleRate": RATE, "channels": 1, "frameMs": 20,
                          "language": language, "recognitionCandidate": binding(artifact_text)})
    session = {"handle": opened.get("handle"), "epoch": opened.get("epoch")}
    first_partial = None
    try:
        for offset in range(0, len(case.pcm) // 2, 16384):
            raw = case.pcm[offset * 2:(offset + 16384) * 2]
            response = kernel.call({"operation": "voice.input", **session, "firstSample": offset, "pcm": pcm_values(raw)})
            candidate = response.get("recognitionCandidate")
            if isinstance(candidate, dict) and candidate.get("partialHypothesis") and first_partial is None:
                first_partial = (time.perf_counter() - started) * 1000
        final = kernel.call({"operation": "voice.finish", **session, "truncated": case.item["truncated"]})
        elapsed = time.perf_counter() - started
        candidate = final.get("recognitionCandidate")
        if not isinstance(candidate, dict) or candidate.get("artifactSha256") != sha(artifact_text.encode("utf-8")) \
                or candidate.get("purpose") != PURPOSE or candidate.get("language") != language \
                or candidate.get("finished") is not True or candidate.get("recognitionAcquired") is not False \
                or final.get("recognitionAcquired") is not False or final.get("transcript") is not None:
            fail("Native evaluation result lost its candidate/source/acceptance binding")
        hypothesis = candidate.get("finalHypothesis")
        metrics = error_metrics(case.transcript, hypothesis)
        correct = metrics["abstained"] if case.item["expectedDisposition"] == "abstain" else \
                  (not metrics["abstained"] and hypothesis == case.transcript)
        duration = len(case.pcm) / 2 / RATE
        return {"id": case.item["id"], "category": case.item["category"], "spokenLanguage": case.item["spokenLanguage"],
                "expectedDisposition": case.item["expectedDisposition"], "reference": case.transcript, "hypothesis": hypothesis,
                "abstention": candidate.get("abstention"), "dispositionAndExactTextPassed": correct, "metrics": metrics,
                "evidence": {k: v for k, v in case.item.items() if not k.endswith("Path")},
                "clock": {"sampleRate": RATE, "sessionFirstSample": 0, "sessionClockOriginSourceSample": case.item["startSample"],
                          "sourceEndSample": case.item["endSample"], "samplesFed": len(case.pcm) // 2,
                          "mapping": "originalSourceSample = sessionSample + explicitly_authorized_window_start",
                          "resampled": False, "padding": False, "implicitTrimming": False},
                "timing": {"sessionProcessingWallSeconds": elapsed, "firstPartialObservedMs": first_partial,
                           "nativeFirstPartialMicros": final.get("firstPartialMicros"), "audioDurationSeconds": duration,
                           "processingRealTimeFactor": elapsed / duration, "scope": "native host process and Python pipe transport; no audio-device playback"},
                "candidateReceipt": candidate, "expectedTextSuppliedToNative": False}
    finally:
        kernel.call({"operation": "voice.close", **session})


def aggregate(cases: list[dict]) -> dict:
    result = {"cases": len(cases), "abstentions": sum(row["metrics"]["abstained"] for row in cases),
              "dispositionAndExactTextPassed": sum(row["dispositionAndExactTextPassed"] for row in cases)}
    for unit in ("word", "character"):
        counts = {key: sum(row["metrics"][unit][key] for row in cases) for key in
                  ("substitutions", "deletions", "insertions", "errors", "referenceUnits", "hypothesisUnits")}
        counts["rate"] = counts["errors"] / counts["referenceUnits"] if counts["referenceUnits"] else None
        counts["scoredRate"] = bool(counts["referenceUnits"])
        result[unit] = counts
    return result


def evaluate(prepared: Prepared, kernel_path: Path, artifact_path: Path, artifact_sha: str, out: Path) -> dict:
    artifact_raw = read_pinned(artifact_path, artifact_sha, prepared.snapshots, MAX_ARTIFACT)
    artifact_text = artifact_raw.decode("utf-8")
    artifact = artifact_check(artifact_text, artifact_sha, prepared)
    independent(artifact, prepared)
    source = identity(kernel_path, prepared)
    out.mkdir(parents=True, exist_ok=False)
    cases = []
    try:
        startup = time.perf_counter()
        with Kernel(kernel_path) as kernel:
            profile = kernel.call({"operation": "voice.scorer.profile"}); profile_check(profile, prepared)
            startup_seconds = time.perf_counter() - startup
            for index, case in enumerate(prepared.cases):
                row = run_case(kernel, case, artifact_text, prepared.manifest["language"])
                row["timing"]["processOrder"] = "first_case_in_process" if index == 0 else "subsequent_case_in_process"
                write_new(out / f"case-{index + 1:04d}.json", row)
                cases.append(row)
            verify_unchanged(prepared)
            if file_sha(kernel_path) != source["kernelSha256"]:
                fail("Kernel binary changed during evaluation")
            groups = {}
            for category in sorted(CATEGORIES):
                rows = [row for row in cases if row["category"] == category]
                groups[category] = {"cases": len(rows), "abstentions": sum(row["metrics"]["abstained"] for row in rows),
                                    "dispositionAndExactTextPassed": sum(row["dispositionAndExactTextPassed"] for row in rows),
                                    "bySpokenLanguage": {lang: aggregate([row for row in rows if row["spokenLanguage"] == lang])
                                                         for lang in sorted({row["spokenLanguage"] for row in rows})}}
            primary = [row for row in cases if row["spokenLanguage"] == prepared.manifest["language"]]
            report = {"schema": "asterion.control.acoustic-evaluation-receipt/1", "completedAtUtc": datetime.now(timezone.utc).isoformat(),
                      "ok": True, "language": prepared.manifest["language"], "evidenceKind": prepared.manifest["evidenceKind"],
                      "purpose": PURPOSE, "state": "fitted_unaccepted", "sourceIdentity": source, "artifactSha256": artifact_sha,
                      "frontend": profile, "cases": cases, "totals": aggregate(primary), "categories": groups,
                      "totalsScope": "only references whose declared spokenLanguage equals this artifact language; other languages and non-speech remain separate",
                      "allCaseDispositionCounts": {"cases": len(cases), "abstentions": sum(row["metrics"]["abstained"] for row in cases),
                                                   "passed": sum(row["dispositionAndExactTextPassed"] for row in cases)},
                      "spokenLanguages": {lang: aggregate([row for row in cases if row["spokenLanguage"] == lang])
                                          for lang in sorted({row["spokenLanguage"] for row in cases})},
                      "heldBackOriginalSources": len({c.item["sourceSha256"] for c in prepared.cases}),
                      "heldBackSourceGroups": len({c.item["sourceGroup"] for c in prepared.cases}),
                      "heldBackSpeakers": len({c.item["speakerId"] for c in prepared.cases}),
                      "independenceFieldsChecked": ["original source SHA256", "source root", "source group", "speaker id", "exact PCM SHA256"],
                      "partitionCheckBeforePcmExecution": True, "kernelStartupAndProfileSeconds": startup_seconds,
                      "nativePeakRssKiB": kernel.peak_rss(), "memoryScope": "native process VmHWM on Linux when available, excludes Python",
                      "missingNegativeCategories": sorted(CATEGORIES - {"speech"} - {row["category"] for row in cases}),
                      "evidenceBoundary": "actual native --voice-host PCM path; no Java/JNI acquisition or physical device",
                      "humanSpeechEvidenceExercised": prepared.manifest["evidenceKind"] == "human",
                      "expectedTextSuppliedToNative": False, "recognitionAcquired": False, "humanAsrQualification": False,
                      "androidExecuted": False, "physicalPlayback": False, "englishFrenchResultsPooled": False}
            write_new(out / "evaluation-receipt.json", report)
            return report
    except BaseException as error:
        write_new(out / "failure.json", {"ok": False, "stage": "evaluation", "error": str(error), "sourceIdentity": source,
                                       "artifactSha256": artifact_sha, "completedCases": len(cases), "humanAsrQualification": False})
        raise


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    for name in ("fit", "evaluate"):
        sub = commands.add_parser(name)
        sub.add_argument("--manifest", type=Path, required=True)
        sub.add_argument("--permissions", type=Path, required=True)
        sub.add_argument("--kernel", type=Path, required=True)
        sub.add_argument("--output-dir", type=Path, required=True)
        if name == "evaluate":
            sub.add_argument("--artifact", type=Path, required=True)
            sub.add_argument("--artifact-sha256", required=True)
    args = parser.parse_args(argv)
    try:
        if args.output_dir.exists():
            fail("Refusing to overwrite an existing output/checkpoint directory")
        kernel = args.kernel.resolve(strict=True)
        prepared = prepare(args.manifest, args.permissions, "fit" if args.command == "fit" else "evaluation")
        report = fit(prepared, kernel, args.output_dir) if args.command == "fit" else \
                 evaluate(prepared, kernel, args.artifact, args.artifact_sha256, args.output_dir)
        print(json.dumps({"ok": True, "command": args.command, "output": str(args.output_dir),
                          "language": report["language"], "state": report["state"],
                          "artifactSha256": report["artifactSha256"], "humanAsrQualification": False}))
        return 0
    except (EvidenceError, OSError, UnicodeError) as error:
        print(json.dumps({"ok": False, "error": str(error), "humanAsrQualification": False}), file=sys.stderr)
        return 2


if __name__ == "__main__":
    raise SystemExit(main())
