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

    def reject(self, control, wp09, reason, *, abis=(), staged=None):
        # Deliberately omit Control binaries: even good receipt identities
        # must proceed to the next independent failure, never pass a delivery.
        files = []
        staged = dict(staged or {})
        if wp09 is not None:
            staged["assets/asterion/wp09-dependency-build-receipt.json"] = json.dumps(wp09).encode()
        for name, contents in staged.items():
            path = self.stage / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(contents)
            files.append({"path": path.relative_to(self.stage).as_posix(), "bytes": len(contents),
                          "sha256": hashlib.sha256(contents).hexdigest()})
        manifest = {"schema": "asterion.control.native-delivery/1", "foundation": {"fixture": True},
                    "sources": [], "generalIntelligenceQualified": False, "deviceQualified": False,
                    "sourceBuilt": True, "build": control, "files": files, "abis": abis}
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

    @staticmethod
    def row(abi, name, data):
        return {"abi": abi, "name": name, "bytes": len(data), "sha256": hashlib.sha256(data).hexdigest()}

    def test_retained_library_must_match_the_aar_even_if_outer_hash_matches(self):
        abi = "x86_64"
        store = self.row(abi, "libasterion_store.so", b"standalone only")
        accel = self.row(abi, "libasterion_accel.so", b"fixture")
        stage = {"jniLibs/x86_64/libasterion_accel.so": b"fixture"}
        cases = (None, [], [accel], [store], [store, accel, accel],
                 [dict(store, sha256=""), accel], [dict(store, bytes=0), accel],
                 [store, dict(accel, bytes=123)], [store, dict(accel, abi="arm64-v8a")],
                 [store, dict(accel, sha256=store["sha256"])])
        for rows in cases:
            with self.subTest(rows=rows):
                self.reject(self.control, dict(self.wp09, libraryReceipts=rows),
                            "WP09 library", abis=[abi], staged=stage)
        # The standalone store is deliberately NOT copied into the unified stage.
        self.reject(self.control, dict(self.wp09, libraryReceipts=[store, accel]),
                    "one unified WP09/Control registry", abis=[abi], staged=stage)

    def test_undeclared_abi_tree_is_not_covered_by_a_different_abi_receipt(self):
        abi = "x86_64"
        rows = [self.row(abi, "libasterion_store.so", b"standalone only"),
                self.row(abi, "libasterion_accel.so", b"fixture")]
        stage = {"jniLibs/x86_64/libasterion_accel.so": b"fixture",
                 "jniLibs/arm64-v8a/libasterion_accel.so": b"fixture"}
        self.reject(self.control, dict(self.wp09, libraryReceipts=rows),
                    "WP09 library", abis=[abi], staged=stage)

    def test_arm_dsp_manifest_must_match_the_original_aar_receipt(self):
        abi = "arm64-v8a"
        rows = [self.row(abi, "libasterion_store.so", b"standalone only"),
                self.row(abi, "libasterion_accel.so", b"fixture")]
        stage = {"jniLibs/arm64-v8a/libasterion_accel.so": b"fixture",
                 "assets/asterion/qairt/v81/manifest.json": b"{}"}
        digest = hashlib.sha256(b"{}").hexdigest()
        for value in (None, hashlib.sha256(b"old").hexdigest(), digest):
            with self.subTest(value=value):
                receipt = dict(self.wp09, libraryReceipts=rows, qairtDspManifestSha256=value)
                reason = "one unified WP09/Control registry" if value == digest else "WP09 DSP"
                self.reject(self.control, receipt, reason, abis=[abi], staged=stage)

    def test_x86_only_receipt_cannot_claim_arm_dsp(self):
        abi = "x86_64"
        rows = [self.row(abi, "libasterion_store.so", b"standalone only"),
                self.row(abi, "libasterion_accel.so", b"fixture")]
        receipt = dict(self.wp09, libraryReceipts=rows, qairtDspManifestSha256="a" * 64)
        self.reject(self.control, receipt, "WP09 DSP", abis=[abi],
                    staged={"jniLibs/x86_64/libasterion_accel.so": b"fixture"})

    def test_both_abi_mappings_preserve_the_optional_shared_library(self):
        # Pure metadata only: no JNI, vendor library, or package is generated.
        abis = ["arm64-v8a", "x86_64"]
        rows = []
        files = {"assets/asterion/qairt/v81/manifest.json": {"sha256": "a" * 64}}
        for abi in abis:
            rows.append(self.row(abi, "libasterion_store.so", b"standalone only"))
            files[f"jniLibs/{abi}/libcontrol_intelligence.so"] = {"bytes": 12, "sha256": "c" * 64}
            names = {"libasterion_accel.so"}
            if abi == "arm64-v8a":
                names.update(delivery.REQUIRED_QAIRT | {"libc++_shared.so"})
            for name in sorted(names):
                row = self.row(abi, name, (abi + name).encode())
                rows.append(row)
                files[f"jniLibs/{abi}/{name}"] = {"bytes": row["bytes"], "sha256": row["sha256"]}
        receipt = {"libraryReceipts": list(reversed(rows)), "qairtDspManifestSha256": "a" * 64}
        delivery.verify_wp09_inputs(receipt, abis, files)
        files.pop("jniLibs/arm64-v8a/libc++_shared.so")
        with self.assertRaisesRegex(ValueError, "WP09 library"):
            delivery.verify_wp09_inputs(receipt, abis, files)
