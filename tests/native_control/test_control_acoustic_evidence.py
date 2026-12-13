#!/usr/bin/env python3
"""Synthetic engineering verification only; this file supplies no human data/grants."""
from __future__ import annotations

import argparse
import hashlib
import importlib.util
import json
import math
import os
from pathlib import Path
import struct
import sys
import tempfile
import time
import unittest
import wave

ROOT = Path(__file__).resolve().parents[2]
SPEC = importlib.util.spec_from_file_location("control_acoustic_evidence", ROOT / "scripts/control_acoustic_evidence.py")
tool = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = tool
SPEC.loader.exec_module(tool)


def store(path: Path, value, raw=False):
    data = value if raw else tool.encoded(value)
    path.write_bytes(data)
    return tool.sha(data)


def signal(labels, scale=8000, unknown=False, noise=False):
    result = []
    state = 179
    for frame, symbol in enumerate(labels):
        for sample in range(tool.FRAME):
            if noise:
                state = (state * 1664525 + 1013904223) & 0xFFFFFFFF
                value = int((state / 2**32 * 2 - 1) * 5000)
            elif symbol == 0:
                value = 0
            else:
                frequency = 7000 if unknown else {1: 500, 2: 1500, 3: 3000}[symbol]
                value = int(math.sin((frame * tool.FRAME + sample) * frequency * math.tau / tool.RATE) * scale)
            result.append(value)
    return struct.pack("<" + "h" * len(result), *result)


class Corpus:
    def __init__(self, base: Path, profile_sha="1" * 64, language="en"):
        self.base = base
        base.mkdir(parents=True, exist_ok=True)
        self.profile_sha = profile_sha
        self.language = language
        self.vocabulary = ["", "a", "b", "é"]
        self.fit_cases, self.eval_cases, self.grants = [], [], []

    def add(self, name, labels, *, purpose="fit", category="speech", reference=None,
            spoken_language=None, source_root=None, source_group=None, speaker=None,
            pcm=None, start=0, suffix=b"", rate=16000, channels=1):
        raw = signal(labels) if pcm is None else pcm
        audio = self.base / f"{name}.wav"
        with wave.open(str(audio), "wb") as writer:
            writer.setnchannels(channels); writer.setsampwidth(2); writer.setframerate(rate)
            writer.writeframes(b"\0" * (start * 2) + raw + suffix)
        transcript = tool.collapse(labels, self.vocabulary) if reference is None else reference
        text = self.base / f"{name}.txt"
        text_sha = store(text, transcript.encode("utf-8"), True)
        item = {"id": name, "audioPath": audio.name, "sourceRoot": source_root or "original-synthetic:" + name,
                "sourceSha256": tool.file_sha(audio), "sourceGroup": source_group or "source-group:" + name,
                "speakerId": speaker or "synthetic-oscillator:" + name, "permissionId": "engineering-author:" + name,
                "startSample": start, "endSample": start + len(raw) // 2, "pcmSha256": tool.sha(raw),
                "transcriptPath": text.name, "transcriptSha256": text_sha}
        alignment_sha = None
        if purpose == "fit":
            alignment = {"schema": tool.ALIGNMENT_SCHEMA, "sampleRate": tool.RATE, "frameSamples": tool.FRAME,
                         "hopSamples": tool.FRAME, "frameOriginSample": start,
                         "vocabularySha256": tool.sha(tool.encoded(self.vocabulary)),
                         "transcriptSha256": text_sha, "labels": labels}
            path = self.base / f"{name}.alignment.json"
            alignment_sha = store(path, alignment)
            item.update(alignmentPath=path.name, alignmentSha256=alignment_sha)
            self.fit_cases.append(item)
        else:
            item.update(category=category, spokenLanguage=spoken_language or
                        ("none" if category in {"silence", "noise"} else self.language),
                        expectedDisposition="transcript" if category == "speech" else "abstain",
                        truncated=category == "truncated")
            self.eval_cases.append(item)
        self.grants.append({"id": item["permissionId"], "authority": "This test authors only its original synthetic engineering oscillator bytes.",
                            "explicitAuthorization": True, "sourceRoot": item["sourceRoot"], "sourceSha256": item["sourceSha256"],
                            "sourceGroup": item["sourceGroup"], "speakerId": item["speakerId"], "evidenceKind": "synthetic_engineering",
                            "permittedUses": [purpose], "windows": [{"startSample": start, "endSample": item["endSample"],
                            "transcriptSha256": text_sha, "alignmentSha256": alignment_sha}]})
        return item

    def write(self, purpose):
        path = self.base / f"{purpose}.manifest.json"
        value = {"schema": tool.MANIFEST_SCHEMA, "purpose": purpose, "language": self.language,
                 "evidenceKind": "synthetic_engineering", "frontendSha256": self.profile_sha,
                 "cases": self.fit_cases if purpose == "fit" else self.eval_cases}
        if purpose == "fit":
            value["vocabulary"] = self.vocabulary
        store(path, value)
        grants = self.base / "permissions.json"
        store(grants, {"schema": tool.PERMISSION_SCHEMA, "grants": self.grants})
        return path, grants


LABELS = [0, 0, 1, 1, 1, 0, 0, 2, 2, 2, 0, 0, 3, 3, 3, 0, 0]


class AdmissionTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory(prefix="acoustic-evidence-tests-")
        self.base = Path(self.temporary.name)
        self.corpus = Corpus(self.base)

    def tearDown(self):
        self.temporary.cleanup()

    def admitted(self, purpose="fit"):
        manifest, grants = self.corpus.write(purpose)
        return tool.prepare(manifest, grants, purpose)

    def test_exact_explicit_window_retains_original_and_native_hashes(self):
        row = self.corpus.add("window", LABELS, start=640)
        prepared = self.admitted()
        case = prepared.cases[0]
        self.assertEqual(case.item["startSample"], 640)
        self.assertEqual(case.native_alignment_sha256, tool.sha(tool.encoded(LABELS)))
        self.assertEqual(case.item["alignmentSha256"], row["alignmentSha256"])
        self.assertNotEqual(case.native_alignment_sha256, row["alignmentSha256"])
        self.assertEqual(case.transcript, "abé")

    def test_transport_only_grant_cannot_become_fit_authority(self):
        self.corpus.add("window", LABELS)
        self.corpus.grants[0]["permittedUses"] = ["evaluation"]
        with self.assertRaisesRegex(tool.EvidenceError, "authorization"):
            self.admitted()

    def test_changed_transcript_and_wrong_alignment_clock_refuse(self):
        row = self.corpus.add("window", LABELS)
        paths = self.corpus.write("fit")
        (self.base / row["transcriptPath"]).write_text("replacement")
        with self.assertRaisesRegex(tool.EvidenceError, "hash"):
            tool.prepare(*paths, "fit")
        (self.base / row["transcriptPath"]).write_text("abé")
        alignment_path = self.base / row["alignmentPath"]
        alignment = json.loads(alignment_path.read_text())
        alignment["hopSamples"] = 160
        row["alignmentSha256"] = store(alignment_path, alignment)
        self.corpus.grants[0]["windows"][0]["alignmentSha256"] = row["alignmentSha256"]
        with self.assertRaisesRegex(tool.EvidenceError, "clock"):
            self.admitted()

    def test_nonmono_wrong_rate_and_trailing_wav_refuse_without_conversion(self):
        for name, channels, rate in [("stereo", 2, 16000), ("other-clock", 1, 44100)]:
            other = Corpus(self.base / name)
            other.add(name, LABELS, channels=channels, rate=rate)
            with self.assertRaisesRegex(tool.EvidenceError, "16000 Hz mono"):
                tool.prepare(*other.write("fit"), "fit")
        self.corpus.add("trailing", LABELS)
        path = self.base / "trailing.wav"
        with path.open("ab") as stream:
            stream.write(b"trailing")
        digest = tool.file_sha(path)
        self.corpus.fit_cases[0]["sourceSha256"] = digest
        self.corpus.grants[0]["sourceSha256"] = digest
        with self.assertRaisesRegex(tool.EvidenceError, "RIFF extent"):
            self.admitted()

    def test_duplicate_pcm_does_not_gain_new_authority_from_another_name(self):
        self.corpus.add("first", LABELS)
        self.corpus.add("second", LABELS, suffix=b"\0\0")
        with self.assertRaisesRegex(tool.EvidenceError, "Duplicate PCM"):
            self.admitted()

    def test_evaluation_never_accepts_alignment_or_literal_native_text_fields(self):
        self.corpus.add("eval", LABELS, purpose="evaluation")
        self.corpus.eval_cases[0]["suppliedTranscript"] = "abé"
        with self.assertRaisesRegex(tool.EvidenceError, "schema"):
            self.admitted("evaluation")

    def test_missing_symbol_coverage_cannot_publish_fitted_candidate(self):
        self.corpus.add("coverage", [0, 0, 1, 1, 1])
        with self.assertRaisesRegex(tool.EvidenceError, "at least two"):
            self.admitted()

    def test_admitted_file_mutation_is_detected_before_final_publication(self):
        self.corpus.add("window", LABELS)
        prepared = self.admitted()
        (self.base / "window.txt").write_text("different")
        with self.assertRaisesRegex(tool.EvidenceError, "changed"):
            tool.verify_unchanged(prepared)

    @unittest.skipUnless(os.name == "posix", "Executable shebang timeout probe needs a POSIX host")
    def test_nonreading_child_write_timeout_terminates_without_pipe_lock_deadlock(self):
        child = self.base / "nonreading-kernel"
        child.write_text("#!/usr/bin/env python3\nimport time\ntime.sleep(10)\n")
        child.chmod(0o700)
        started = time.monotonic()
        with tool.Kernel(child, None, timeout=0.1) as kernel:
            with self.assertRaisesRegex(tool.EvidenceError, "write timed out"):
                kernel.call({"bounded": "x" * 262144})
        self.assertLess(time.monotonic() - started, 3)


def integration(kernel: Path, out: Path) -> dict:
    """Real native run, always separately identified as synthetic engineering."""
    out.mkdir(parents=True, exist_ok=False)
    with tool.Kernel(kernel) as process:
        profile = process.call({"operation": "voice.scorer.profile"})
    receipts = []
    for language in ("en", "fr"):
        corpus = Corpus(out / language / "evidence", profile["frontendSha256"], language)
        corpus.add("fit", LABELS)
        # Changed symbol order and source bytes, distinct author-defined synthetic
        # oscillator/source identities. This is not a human/speaker holdout.
        reverse = [0, 0, 3, 3, 3, 0, 0, 2, 2, 2, 0, 0, 1, 1, 1, 0, 0]
        corpus.add("heldout-order", reverse, purpose="evaluation", pcm=signal(reverse, scale=7900))
        corpus.add("silence", [0] * 5, purpose="evaluation", category="silence", reference="")
        corpus.add("unsupported", [1] * 5, purpose="evaluation", category="unsupported_speech", reference="z",
                   pcm=signal([1] * 5, unknown=True), spoken_language="other")
        corpus.add("noise", [1] * 7, purpose="evaluation", category="noise", reference="", pcm=signal([1] * 7, noise=True))
        corpus.add("truncated", [1] * 5, purpose="evaluation", category="truncated", reference="a",
                   pcm=signal([1] * 5)[:-2])
        fit_manifest, grants = corpus.write("fit")
        fit_dir = out / language / "fit"
        code = tool.main(["fit", "--manifest", str(fit_manifest), "--permissions", str(grants),
                          "--kernel", str(kernel), "--output-dir", str(fit_dir)])
        if code:
            raise AssertionError("Real synthetic native fit command failed")
        fit_report = json.loads((fit_dir / "fit-receipt.json").read_text())
        eval_manifest, grants = corpus.write("evaluation")
        eval_dir = out / language / "evaluation"
        code = tool.main(["evaluate", "--manifest", str(eval_manifest), "--permissions", str(grants),
                          "--kernel", str(kernel), "--artifact", str(fit_dir / "candidate.json"),
                          "--artifact-sha256", fit_report["artifactSha256"], "--output-dir", str(eval_dir)])
        if code:
            raise AssertionError("Real synthetic native evaluation command failed")
        actual = json.loads((eval_dir / "evaluation-receipt.json").read_text())
        rows = {row["id"]: row for row in actual["cases"]}
        if rows["heldout-order"]["hypothesis"] != "éba":
            raise AssertionError("Changed engineering signal order did not emerge from actual PCM")
        for name in ("silence", "unsupported", "noise", "truncated"):
            if not rows[name]["metrics"]["abstained"]:
                raise AssertionError("Engineering negative did not abstain: " + name)
        if rows["truncated"]["metrics"]["character"]["deletions"] != 1:
            raise AssertionError("Nonempty-reference abstention was not scored as a deletion")
        if actual["humanSpeechEvidenceExercised"] or actual["humanAsrQualification"]:
            raise AssertionError("Synthetic evidence was relabeled human")
        if actual["categories"]["silence"]["bySpokenLanguage"]["none"]["word"]["rate"] is not None:
            raise AssertionError("An empty-reference negative was given a false zero WER")
        receipts.append({"language": language, "fit": str(fit_dir / "fit-receipt.json"),
                         "evaluation": str(eval_dir / "evaluation-receipt.json"),
                         "fitArtifactSha256": fit_report["artifactSha256"], "observedHypothesis": rows["heldout-order"]["hypothesis"],
                         "negativeAbstentions": 4, "missingNegativeCategories": actual["missingNegativeCategories"]})
    summary = {"schema": "asterion.control.acoustic-tools-engineering/1", "ok": True,
               "kernelSha256": tool.file_sha(kernel), "toolSha256": tool.file_sha(ROOT / "scripts/control_acoustic_evidence.py"),
               "testSha256": tool.file_sha(Path(__file__)), "languages": receipts, "humanAsrQualification": False,
               "fixtureProvenance": "Original mathematical oscillator/noise engineering bytes authored by this test; synthetic-only grants, no human voices or protected recordings.",
               "missingScope": "Human ASR, independently acquired acoustic competence, Java/JNI acquisition and physical output are unqualified."}
    store(out / "engineering-receipt.json", json.loads(json.dumps(summary)))
    return summary


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--kernel", type=Path)
    parser.add_argument("--output-dir", type=Path)
    args = parser.parse_args()
    result = unittest.TextTestRunner(verbosity=2).run(unittest.defaultTestLoader.loadTestsFromTestCase(AdmissionTests))
    if not result.wasSuccessful():
        raise SystemExit(1)
    if args.kernel:
        if not args.output_dir:
            parser.error("--output-dir is required for retained engineering evidence")
        print(json.dumps(integration(args.kernel.resolve(strict=True), args.output_dir), indent=2))


if __name__ == "__main__":
    main()
