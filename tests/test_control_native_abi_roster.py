"""Owner native package member coverage. In-memory ZIPs, not device or signing evidence."""
import hashlib
import io
from pathlib import Path
import sys
import unittest
from zipfile import ZipFile

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))
import control_native_delivery as delivery

ROSTERS = (("arm64-v8a",), ("x86_64",), ("arm64-v8a", "x86_64"))
# The pinned dependencies ship native code beyond the ABIs built by Control.
TOR = {"arm64-v8a", "armeabi-v7a", "x86_64"}
WIREGUARD = TOR | {"x86"}


def members(abis, *, filtered=True, extra=None):
    data = io.BytesIO()
    files = []
    with ZipFile(data, "w") as archive:
        for abi in abis:
            for library in ("libcontrol_intelligence.so", "libasterion_accel.so"):
                payload = (abi + library).encode()
                archive.writestr(f"lib/{abi}/{library}", payload)
                files.append({"path": f"jniLibs/{abi}/{library}",
                              "sha256": hashlib.sha256(payload).hexdigest()})
        for library, supported in (("libtor.so", TOR), ("libwg.so", WIREGUARD)):
            for abi in sorted(supported):
                if not filtered or abi in abis:
                    archive.writestr(f"lib/{abi}/{library}", b"dependency")
        if extra:
            archive.writestr(extra, b"extra")
        archive.writestr("assets/lib/x86/libunrelated.so", b"not an ABI")
    with ZipFile(data) as archive:
        delivery.verify_native_members(archive, files)


class NativeAbiRosterTest(unittest.TestCase):
    def test_dependency_only_abi_rejected_even_when_all_staged_hashes_match(self):
        for abis in ROSTERS:
            with self.subTest(abis=abis), self.assertRaisesRegex(ValueError, "ABI roster"):
                members(abis, filtered=False)

    def test_exact_native_abi_roster_keeps_third_party_libraries(self):
        for abis in ROSTERS:
            with self.subTest(abis=abis):
                members(abis)

    def test_foreign_abi_rejected_even_if_generally_supported_by_control(self):
        with self.assertRaisesRegex(ValueError, "unsupported x86_64"):
            members(("arm64-v8a",), extra="lib/x86_64/libtor.so")

    def test_unrecorded_runtime_not_treated_as_an_ordinary_dependency(self):
        for library in ("libasterion_store.so", "libQnnSystem.so", "libc++_shared.so"):
            with self.subTest(library=library), self.assertRaisesRegex(ValueError, "unrecorded native"):
                members(("arm64-v8a",), extra="lib/arm64-v8a/" + library)

    def test_owner_rejects_missing_or_fixture_only_wp09_receipts(self):
        for receipt in ({}, {"qualificationFixtures": False},
                        {"qualificationFixtures": True}, {"qualificationFixtures": None}):
            with self.subTest(receipt=receipt), self.assertRaises(ValueError):
                delivery.verify_owner_stage_profile({"host": "ndk"}, receipt, ["x86_64"])

    def test_abi_receipt_must_be_the_same_bytes_used_for_the_plan(self):
        from unittest.mock import Mock
        receipt = Mock(spec_set=["read_bytes"])
        raw = b'{"abis":["arm64-v8a"]}'
        digest = hashlib.sha256(raw).hexdigest()
        receipt.read_bytes.return_value = raw
        self.assertEqual(delivery.load_json(receipt, expected_sha256=digest)["abis"], ["arm64-v8a"])
        receipt.read_bytes.return_value = b'{"abis":["x86_64"]}'
        with self.assertRaisesRegex(ValueError, "stage changed"):
            delivery.load_json(receipt, expected_sha256=digest)

    def test_staged_control_runtime_must_cover_the_verified_roster(self):
        data = io.BytesIO()
        with ZipFile(data, "w") as archive:
            archive.writestr("lib/x86_64/libwg.so", b"dependency")
        with ZipFile(data) as archive, self.assertRaisesRegex(ValueError, "Control library ABI roster"):
            delivery.verify_native_members(archive, [], staged_abis=["x86_64"])

    def test_implicit_repeat_verification_uses_installed_ndk_readelf(self):
        import os
        from tempfile import TemporaryDirectory
        from unittest.mock import patch
        with TemporaryDirectory() as tmp, patch.dict(os.environ, {"ANDROID_NDK_HOME": tmp,
                "ANDROID_NDK_HOST": "windows-x86_64"}), patch.object(delivery.platform, "system", return_value="Windows"):
            tool = Path(tmp) / "toolchains/llvm/prebuilt/windows-x86_64/bin/llvm-readelf.exe"
            tool.parent.mkdir(parents=True)
            tool.touch(mode=0o700)
            self.assertEqual(delivery.select_readelf(None, "ndk"), str(tool))
            self.assertEqual(delivery.select_readelf("explicit", "ndk"), "explicit")
