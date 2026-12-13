#!/usr/bin/env python3
"""Synthetic codec and fail-closed admission tests, never human ASR evidence."""
import copy
import hashlib
import importlib.util
import io
import json
from pathlib import Path
import shutil
import struct
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch
import wave

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts"))
import acquire_control_speech_evidence as acquisition


class SpeechAcquisitionTests(unittest.TestCase):
    def setUp(self):
        self.plan = {"schema": acquisition.PLAN_SCHEMA, "dataset": acquisition.DATASET,
                     "datasetRevision": acquisition.REVISION, "config": "clean", "split": "train.100",
                     "language": "en", "fitRows": [0, 10000, 20000], "developmentRows": [25000],
                     "authorizationCommit": acquisition.AUTHORIZATION}

    def test_explicit_training_only_plan(self):
        parsed = acquisition.parse_plan(self.plan)
        self.assertEqual(parsed, {0: "fit", 10000: "fit", 20000: "fit", 25000: "development"})
        for field, value in [("split", "test"), ("datasetRevision", "0" * 40), ("language", "fr")]:
            broken = copy.deepcopy(self.plan)
            broken[field] = value
            with self.assertRaises(acquisition.EvidenceError):
                acquisition.parse_plan(broken)

    def test_overlap_duplicate_and_bulk_refused(self):
        for fits, devs in [([0, 0], []), ([0], [0]), (list(range(25)), []), ([0], list(range(1, 6)))]:
            broken = copy.deepcopy(self.plan)
            broken["fitRows"], broken["developmentRows"] = fits, devs
            with self.assertRaises(acquisition.EvidenceError):
                acquisition.parse_plan(broken)

    def test_human_outputs_refuse_any_checkout_ancestor(self):
        with self.assertRaises(acquisition.EvidenceError):
            acquisition.ensure_outside_checkout(ROOT / "reports" / "must-not-contain-corpus")
        with tempfile.TemporaryDirectory() as temporary:
            private = Path(temporary)
            acquisition.ensure_outside_checkout(private / "new-corpus")
            (private / ".git").write_text("gitdir: example\n")
            with self.assertRaises(acquisition.EvidenceError):
                acquisition.ensure_outside_checkout(private / "new-evaluation")

    def test_each_evaluator_identity_dimension_excluded(self):
        row = {"speaker_id": 10, "chapter_id": 20, "id": "10-20-0001"}
        work = {"librivoxProjectId": "30", "gutenbergBookId": "40"}
        for field, value in [("speakerIds", "10"), ("chapterIds", "20"), ("librivoxProjectIds", "30"),
                             ("gutenbergBookIds", "40"), ("clipIds", "10-20-0001")]:
            with self.assertRaises(acquisition.EvidenceError):
                acquisition.excluded(row, work, {field: [value]})

    def test_original_flac_stream_constraints(self):
        def fake(rate=16000, channels=1, bits=16, count=640, signature=b"1" * 16):
            packed = (rate << 44) | ((channels - 1) << 41) | ((bits - 1) << 36) | count
            return b"fLaC\x80\x00\x00\x22" + b"\x00" * 10 + packed.to_bytes(8, "big") + signature
        self.assertEqual(acquisition.flac_info(fake())["samples"], 640)
        for raw in [fake(rate=8000), fake(channels=2), fake(bits=24), fake(count=480001), fake(signature=b"\0" * 16), b"not flac"]:
            with self.assertRaises(acquisition.EvidenceError):
                acquisition.flac_info(raw)

    def test_asset_is_bound_to_exact_selected_row(self):
        url = "https://datasets-server.huggingface.co/cached-assets/" + acquisition.DATASET + "/--/" + acquisition.REVISION + "/--/clean/train.100/12/audio/audio.flac?public-signed-query"
        row = {"audio": [{"type": "audio/flac", "src": url}]}
        self.assertEqual(acquisition.asset_url(row, 12), url)
        with self.assertRaises(acquisition.EvidenceError):
            acquisition.asset_url(row, 13)

    @unittest.skipUnless(shutil.which("ffmpeg"), "existing ffmpeg unavailable")
    def test_lossless_synthetic_codec_roundtrip_and_md5_failure(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            pcm = b"".join(struct.pack("<h", (i * 43 % 13000) - 6500) for i in range(641))
            with wave.open(str(root / "input.wav"), "wb") as writer:
                writer.setparams((1, 2, 16000, 0, "NONE", "not compressed"))
                writer.writeframes(pcm)
            subprocess.run([shutil.which("ffmpeg"), "-v", "error", "-nostdin", "-n", "-i", str(root / "input.wav"),
                            "-c:a", "flac", str(root / "original.flac")], check=True, capture_output=True)
            original = (root / "original.flac").read_bytes()
            info, digest, command = acquisition.decode_lossless(shutil.which("ffmpeg"), root / "original.flac", original, root / "output.wav")
            self.assertEqual(info["samples"], 641)
            self.assertEqual(digest, hashlib.sha256(pcm).hexdigest())
            self.assertNotIn("-ar", command)
            self.assertNotIn("-ac", command)
            with wave.open(str(root / "output.wav"), "rb") as reader:
                self.assertEqual(reader.readframes(reader.getnframes()), pcm)
            corrupted_header = bytearray(original)
            corrupted_header[26] ^= 1
            with self.assertRaises(acquisition.EvidenceError):
                acquisition.decode_lossless(shutil.which("ffmpeg"), root / "original.flac", bytes(corrupted_header), root / "wrong.wav")

    def test_public_host_and_revision_boundaries(self):
        fetcher = acquisition.Fetcher(10)
        with self.assertRaises(acquisition.EvidenceError):
            fetcher.get("https://example.com/audio.flac", 100)
        class Response(io.BytesIO):
            status = 200
            headers = {"Content-Length": "3", "x-revision": "wrong"}
            def geturl(self):
                return "https://datasets-server.huggingface.co/rows"
        with patch.object(acquisition.urllib.request, "urlopen", return_value=Response(b"abc")):
            with self.assertRaises(acquisition.EvidenceError):
                fetcher.get("https://datasets-server.huggingface.co/rows", 10, acquisition.REVISION)
        self.assertEqual(fetcher.received, 0)

    def test_failed_download_bytes_still_count(self):
        class Response(io.BytesIO):
            status = 200
            headers = {}
            def geturl(self):
                return "https://datasets-server.huggingface.co/cached-assets/item"
        fetcher = acquisition.Fetcher(5)
        with patch.object(acquisition.urllib.request, "urlopen", return_value=Response(b"123456")):
            with self.assertRaises(acquisition.EvidenceError):
                fetcher.get("https://datasets-server.huggingface.co/cached-assets/item", 100)
        self.assertEqual(fetcher.received, 5)
        self.assertEqual(fetcher.requests[0]["receivedBytes"], 5)


if __name__ == "__main__":
    unittest.main()
