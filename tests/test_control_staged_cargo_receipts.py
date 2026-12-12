"""Verify the lock boundary with inert JSON. No compiled output, SDK or device."""
import hashlib
import json
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))
import control_native_delivery as delivery


class StagedCargoReceiptTest(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        self.root = Path(scratch.name)
        self.stage = self.root / "stage"
        self.stage.mkdir()
        for path, data in (("native/control-intelligence", b"fixture-control"),
                           ("shared/asterion-files/native", b"fixture-wp09")):
            folder = self.root / path
            folder.mkdir(parents=True)
            (folder / "Cargo.lock").write_bytes(data)
        self.control = {"locked": True, "controlCargoLockSha256": hashlib.sha256(b"fixture-control").hexdigest()}
        self.wp09 = {"schema": "asterion.phone-native-build/1",
                     "cargoLockSha256": hashlib.sha256(b"fixture-wp09").hexdigest()}

    def reject(self, control, wp09, reason):
        # Deliberately omit ABIs and binaries: even two good lock identities
        # must proceed to the next independent failure, never pass a delivery.
        files = []
        if wp09 is not None:
            path = self.stage / "assets/asterion/wp09-dependency-build-receipt.json"
            path.parent.mkdir(parents=True, exist_ok=True)
            contents = json.dumps(wp09).encode()
            path.write_bytes(contents)
            files.append({"path": path.relative_to(self.stage).as_posix(), "bytes": len(contents),
                          "sha256": hashlib.sha256(contents).hexdigest()})
        manifest = {"schema": "asterion.control.native-delivery/1", "foundation": {"fixture": True},
                    "sources": [], "generalIntelligenceQualified": False, "deviceQualified": False,
                    "sourceBuilt": True, "build": control, "files": files, "abis": []}
        (self.stage / delivery.MANIFEST).write_text(json.dumps(manifest))
        with (patch.object(delivery, "ROOT", self.root),
              patch.object(delivery, "verify_foundation", return_value={"fixture": True}),
              patch.object(delivery, "source_inventory", return_value=[]),
              self.assertRaisesRegex(ValueError, reason)):
            delivery.verify_stage(self.stage, readelf="never-invoked")

    def test_control_lock_must_be_present_locked_and_bound_to_its_own_root(self):
        for build in (None, {}, {"locked": True}, dict(self.control, locked=False),
                      dict(self.control, controlCargoLockSha256=self.wp09["cargoLockSha256"])):
            with self.subTest(build=build):
                self.reject(build, self.wp09, r"Control Cargo\.lock")

    def test_wp09_receipt_required_even_when_control_resolved(self):
        self.reject(self.control, None, r"WP09 Cargo\.lock")

    def test_aar_source_lock_is_independent_of_control_and_outer_file_hash(self):
        for receipt in ({}, dict(self.wp09, schema="unknown"),
                        dict(self.wp09, cargoLockSha256=self.control["controlCargoLockSha256"])):
            with self.subTest(receipt=receipt):
                self.reject(self.control, receipt, r"WP09 Cargo\.lock")

    def test_matching_locks_are_not_artifact_evidence(self):
        self.reject(self.control, self.wp09, "Actual native ABIs required")
