#!/usr/bin/env python3
"""Synthetic whole-utterance provenance tests; no human recognition claims."""
import copy
import hashlib
import json
from pathlib import Path
import shutil
import struct
import subprocess
import sys
import tempfile
import unittest
import wave

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts"))
import control_sequence_evidence as sequence
import control_acoustic_evidence as common
import acquire_control_speech_evidence as acquisition


@unittest.skipUnless(shutil.which("ffmpeg"), "existing lossless codec unavailable")
class SequenceEvidenceTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.root = Path(self.temporary.name)
        pcm = b"".join(struct.pack("<h", ((i * 43) % 12000) - 6000) for i in range(3200))
        with wave.open(str(self.root / "audio.wav"), "wb") as writer:
            writer.setparams((1, 2, 16000, 0, "NONE", "not compressed"))
            writer.writeframes(pcm)
        subprocess.run([shutil.which("ffmpeg"), "-v", "error", "-nostdin", "-n", "-i", str(self.root / "audio.wav"),
                        "-c:a", "flac", str(self.root / "original.flac")], check=True, capture_output=True)
        (self.root / "transcript.txt").write_bytes(b"AB")
        item = {"id": "engineering-utterance-a", "sourceRoot": "synthetic-engineering:source-a",
                "sourceSha256": common.file_sha(self.root / "original.flac"), "pcmSha256": common.sha(pcm),
                "audioPath": "audio.wav", "audioSha256": common.file_sha(self.root / "audio.wav"),
                "originalPath": "original.flac", "transcriptPath": "transcript.txt", "transcriptSha256": common.sha(b"AB"),
                "speakerId": "synthetic-generator-a", "sourceGroup": "synthetic-group-a", "chapterId": "engineering-chapter-a",
                "librivoxProjectId": "not-a-real-project", "gutenbergBookId": "not-a-real-book", "permissionId": "engineering-grant-a",
                "startSample": 0, "endSample": 3200, "labelKind": "utterance_text"}
        self.manifest = {"schema": acquisition.MANIFEST_SCHEMA, "language": "en", "purpose": "fit", "evidenceKind": "synthetic_engineering",
                         "dataset": "local-synthetic-engineering", "datasetRevision": "engineering-v1", "labelKind": "utterance_text",
                         "sampleRate": 16000, "frameSamples": 320, "evaluatorExclusionsSha256": "1" * 64,
                         "sealedEvaluationManifestSha256": "2" * 64, "cases": [item], "vocabulary": ["", "A", "B"],
                         "vocabularyOrigin": "literal fit utterance symbols only; no development or evaluation text"}
        grant = {key: item[key] for key in ["sourceRoot", "sourceSha256", "pcmSha256", "speakerId", "sourceGroup", "startSample", "endSample", "transcriptSha256", "labelKind"]}
        grant.update({"id": item["permissionId"], "authority": "local synthetic test author; no human grant", "explicitAuthorization": True,
                      "license": "synthetic engineering only", "dataset": self.manifest["dataset"], "datasetRevision": self.manifest["datasetRevision"],
                      "evidenceKind": "synthetic_engineering", "permittedUses": ["fit"]})
        self.permissions = {"schema": acquisition.PERMISSION_SCHEMA, "authorizationCommit": "synthetic engineering only",
                            "authorizationDocumentSha256": "3" * 64, "license": "synthetic engineering only", "grants": [grant]}

    def tearDown(self):
        self.temporary.cleanup()

    def prepared(self):
        (self.root / "manifest.json").write_bytes(common.encoded(self.manifest))
        (self.root / "permissions.json").write_bytes(common.encoded(self.permissions))
        return sequence.prepare(self.root / "manifest.json", self.root / "permissions.json", "fit")

    def test_exact_whole_original_admitted_without_frame_labels(self):
        prepared = self.prepared()
        self.assertEqual(prepared.cases[0].labels, [])
        evidence = sequence.native_evidence(prepared.cases[0], "synthetic_engineering")
        self.assertEqual(evidence["sourceSha256"], common.file_sha(self.root / "original.flac"))
        self.assertNotEqual(evidence["sourceSha256"], self.manifest["cases"][0]["audioSha256"])
        self.assertEqual(evidence["labelKind"], "utterance_text")
        self.assertNotIn("alignmentSha256", evidence)

    def test_no_implicit_source_trim(self):
        self.manifest["cases"][0]["startSample"] = 320
        self.permissions["grants"][0]["startSample"] = 320
        with self.assertRaises(common.EvidenceError):
            self.prepared()

    def test_boolean_cannot_impersonate_original_sample_zero(self):
        self.manifest["cases"][0]["startSample"] = False
        self.permissions["grants"][0]["startSample"] = False
        with self.assertRaises(common.EvidenceError):
            self.prepared()

    def test_changed_text_cannot_fit(self):
        (self.root / "transcript.txt").write_bytes(b"BA")
        with self.assertRaises(common.EvidenceError):
            self.prepared()

    def test_changed_pcm_cannot_fit_even_if_wrapper_pin_updated(self):
        raw = bytearray((self.root / "audio.wav").read_bytes())
        raw[-1] ^= 1
        (self.root / "audio.wav").write_bytes(raw)
        self.manifest["cases"][0]["audioSha256"] = common.sha(raw)
        with self.assertRaises(common.EvidenceError):
            self.prepared()

    def test_extra_vocabulary_symbol_is_not_fit_derived(self):
        self.manifest["vocabulary"].append("Z")
        with self.assertRaises(common.EvidenceError):
            self.prepared()

    def test_eval_authority_cannot_be_used_for_fit(self):
        self.permissions["grants"][0]["permittedUses"] = ["evaluation"]
        with self.assertRaises(common.EvidenceError):
            self.prepared()

    def test_repeated_original_is_not_new_evidence(self):
        duplicate = copy.deepcopy(self.manifest["cases"][0])
        duplicate["id"] = "different-id-same-recording"
        self.manifest["cases"].append(duplicate)
        with self.assertRaises(common.EvidenceError):
            self.prepared()

    def test_human_kind_cannot_be_invented_from_engineering(self):
        self.manifest["evidenceKind"] = "human"
        self.permissions["grants"][0]["evidenceKind"] = "human"
        with self.assertRaises(common.EvidenceError):
            self.prepared()

    def test_fit_transport_does_not_expand_voice_boundary(self):
        with self.assertRaises(common.EvidenceError):
            common.Kernel(Path(sys.executable), "--voice-host", 1, 4 * common.MAX_REQUEST)


if __name__ == "__main__":
    unittest.main()
