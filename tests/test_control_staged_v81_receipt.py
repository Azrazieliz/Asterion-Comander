"""V81 identity only, using short text fixtures, no vendor binaries or tools."""
import hashlib
import json
from pathlib import Path
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))
import control_native_delivery as delivery


class V81ReceiptTest(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        self.path = Path(scratch.name) / "manifest.json"
        self.rows = []
        for name in ("libQnnHtpV81Skel.so", "libQnnHtpV81.so", "libQnnSystem.so"):
            text = ("fixture " + name).encode()
            (self.path.parent / name).write_bytes(text)
            self.rows.append({"name": name, "bytes": len(text), "sha256": hashlib.sha256(text).hexdigest()})

    def check(self, profile="ndk", **changes):
        data = {"schema": "asterion.qairt-dsp-assets/1", "architecture": "hexagon-v81",
                "sdk": "2.50.40.260831", "archiveSha256": None, "files": self.rows}
        self.path.write_text(json.dumps({**data, **changes}))
        delivery.verify_v81_dsp(self.path, profile)

    def test_exact_three_files_and_no_unlisted_neighbors(self):
        for rows in ([], self.rows[:2], self.rows[:2] + [self.rows[0]]):
            with self.subTest(rows=rows), self.assertRaises(ValueError):
                self.check(files=rows)
        (self.path.parent / "stale.txt").write_text("fixture")
        with self.assertRaises(ValueError):
            self.check()

    def test_sdk_pin_and_distinct_installed_vs_archive_provenance(self):
        self.check(files=list(reversed(self.rows)))
        self.check("phone", archiveSha256="e821833cff67b0c55a413c920658cf9132a92e06309b6c26900149fd1a8809da")
        for changes in ({"sdk": "other"}, {"archiveSha256": "a" * 64}, {"profile": "phone"}):
            with self.subTest(changes=changes), self.assertRaises(ValueError):
                self.check(**changes)

    def test_matching_inventory_still_requires_matching_bytes(self):
        (self.path.parent / self.rows[0]["name"]).write_bytes(b"x" * self.rows[0]["bytes"])
        with self.assertRaises(ValueError):
            self.check()
