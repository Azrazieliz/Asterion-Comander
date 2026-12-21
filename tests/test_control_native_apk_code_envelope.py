"""Final verifier tests with inert ZIP data; no real manifest, APK or signer."""
import hashlib
import json
from pathlib import Path
import struct
import sys
import tempfile
import unittest
from unittest.mock import Mock, patch
import zipfile

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))
import control_ai_release_pack as release_pack
import control_native_delivery as delivery
import control_network_package as network

INERT_NATIVE = b"fixture contents; never a shared library"
FINAL_TREE = """E: manifest
  E: application
    A: android:extractNativeLibs=true
{has_code}    E: uses-native-library
      A: android:name="libcdsprpc.so"
      A: android:required=false
    E: uses-native-library
      A: android:name="libadsprpc.so"
      A: android:required=false
"""


def dex_envelope(version=39, *, class_count=1, class_offset=None, endian=0x12345678):
    # Header/table extent only; the bytes are intentionally not loadable DEX.
    # No class or method body, no Android tooling, and no APK is signed.
    header_size = 0x78 if version == 41 else 0x70
    data = bytearray(header_size + 32)
    data[:8] = f"dex\n{version:03d}\0".encode("ascii")
    struct.pack_into("<III", data, 32, len(data), header_size, endian)
    struct.pack_into("<II", data, 96, class_count, header_size if class_offset is None else class_offset)
    if version == 41:
        struct.pack_into("<II", data, 112, len(data), 0)
    return bytes(data)


class NativeApkCodeEnvelopeTest(unittest.TestCase):
    def verify_inert_package(self, *, dex=None, has_code=None, secondary=False, omit=None, replace=None):
        with tempfile.TemporaryDirectory() as work:
            root = Path(work)
            stage = root / "inert-stage"
            stage.mkdir()
            entries = [{"path": "jniLibs/arm64-v8a/libcontrol_intelligence.so",
                        "bytes": len(INERT_NATIVE), "sha256": hashlib.sha256(INERT_NATIVE).hexdigest()}]
            (stage / delivery.MANIFEST).write_text(json.dumps({"files": entries}), encoding="utf-8")
            package = root / "fixture.zip"
            # Keep the production verifier path intact; only the bytes and corresponding
            # pins for the four otherwise-large dependencies are synthetic here.
            engines = {}
            with zipfile.ZipFile(package, "w") as archive:
                for engine, (coordinate, digest, pins) in network.ENGINES.items():
                    members = {}
                    for name in pins["arm64-v8a"]:
                        original = f"inert {name}".encode()
                        members[name] = len(original), hashlib.sha256(original).hexdigest()
                        if name != omit:
                            archive.writestr("lib/arm64-v8a/" + name,
                                             b"!" * len(original) if name == replace else original)
                    engines[engine] = (coordinate, digest, {"arm64-v8a": members})
                archive.writestr("lib/arm64-v8a/libcontrol_intelligence.so", INERT_NATIVE)
                if dex is not None:
                    archive.writestr("classes.dex", dex)
                if secondary:
                    archive.writestr("classes2.dex", dex_envelope())
            code = "" if has_code is None else f"    A: android:hasCode={has_code}\n"
            with (patch.object(network, "ENGINES", engines),
                  patch.object(delivery, "verify_stage", return_value={"fixture": True,
                                                                     "deviceExecutionPerformed": False,
                                                                     "abis": ["arm64-v8a"],
                                                                     "deliverySha256": delivery.sha(stage / delivery.MANIFEST)}),
                  patch.object(release_pack, "_verify_owner_apk_identity", return_value="inert test"),
                  patch.object(release_pack, "_tool_output", return_value=FINAL_TREE.format(has_code=code))):
                return delivery.verify_apk(package, stage, "never-used", "aapt2", 999, "1.0.0")

    def test_owner_verifier_refuses_missing_and_changed_privacy_engines(self):
        for name in ("libtor.so", "libwg-go.so", "libwg-quick.so", "libwg.so"):
            for change, error in (("omit", "Missing original"), ("replace", "Changed .* bytes")):
                with self.subTest(name=name, change=change), self.assertRaisesRegex(ValueError, error):
                    self.verify_inert_package(dex=dex_envelope(), **{change: name})

    def test_published_engine_pins_and_preservation_cover_all_owner_abis(self):
        gradle = (Path(__file__).resolve().parents[1] / "android/app/build.gradle").read_text()
        for coordinate,digest,abis in network.ENGINES.values():
            self.assertIn(f"implementation '{coordinate}'", gradle)
            self.assertRegex(digest, r"^[0-9a-f]{64}$")
            self.assertEqual(set(abis), {"arm64-v8a", "x86_64"})
            for name in abis["arm64-v8a"]:
                self.assertIn(f"'**/{name}'", gradle)

    def test_owner_verifier_does_not_accept_missing_primary_application_dex(self):
        for secondary in (False, True):
            with self.subTest(secondary=secondary), self.assertRaisesRegex(ValueError, "classes.dex"):
                self.verify_inert_package(secondary=secondary)

    def test_manifest_cannot_disable_the_apps_managed_code(self):
        for value in ("false", "(type 0x12)0x0", "@0x7f020123"):
            with self.subTest(value=value), self.assertRaisesRegex(ValueError, "hasCode"):
                self.verify_inert_package(dex=dex_envelope(), has_code=value)

    def test_apk_rejects_experimental_container_as_owner_primary_dex(self):
        with self.assertRaisesRegex(ValueError, "DEX"):
            self.verify_inert_package(dex=dex_envelope(41))

    def test_primary_dex_envelope_requires_a_nonempty_bounded_class_table(self):
        wrong_size = bytearray(dex_envelope())
        struct.pack_into("<I", wrong_size, 32, len(wrong_size) + 32)
        wrong_container = bytearray(dex_envelope(41))
        struct.pack_into("<I", wrong_container, 112, len(wrong_container) + 32)
        for payload in (b"", dex_envelope()[:8], dex_envelope()[:-1], wrong_size,
                        dex_envelope(42), wrong_container, dex_envelope(class_count=0),
                        dex_envelope(class_offset=10000), dex_envelope(endian=0x78563412)):
            with self.subTest(payload=bytes(payload[:8]), size=len(payload)), self.assertRaisesRegex(ValueError, "DEX"):
                self.verify_inert_package(dex=payload)

    def test_full_member_inventory_is_checked_before_reading_any_primary_dex(self):
        archive = Mock(spec_set=["infolist", "open"])
        archive.infolist.return_value = [zipfile.ZipInfo(name) for name in
                                        ("classes.dex", "assets/metadata", "assets/metadata")]
        with self.assertRaisesRegex(ValueError, "Duplicate"):
            delivery.verify_native_members(archive, [], require_app_code=True)
        archive.open.assert_not_called()

    def test_valid_fixture_envelope_and_default_code_flag_pass_this_bounded_check(self):
        for version, has_code in ((39, None), (40, "true"), (35, "(type 0x12)0xffffffff")):
            with self.subTest(version=version, has_code=has_code):
                result = self.verify_inert_package(dex=dex_envelope(version), has_code=has_code)
                self.assertTrue(result["apkVerified"])
                self.assertEqual(set(result["packagedNetworkEngines"]), {"tor", "wireguard"})
                self.assertEqual(result["primaryDexEnvelope"]["version"], version)
                self.assertEqual(result["primaryDexEnvelope"]["declaredClasses"], 1)
                self.assertFalse(result["deviceExecutionPerformed"])


if __name__ == "__main__":
    unittest.main()
