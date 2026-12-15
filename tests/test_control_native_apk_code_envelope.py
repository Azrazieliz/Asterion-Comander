"""Final verifier tests with inert ZIP data; no real manifest, APK or signer."""
from contextlib import redirect_stdout
import hashlib
import io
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
import control_owner_native_abi_plan as selection
import control_self_source as self_source

INERT_NATIVE = b"fixture contents; never a shared library"
FILES_ACTIVITY = "com.asterion.control.ControlFilesActivity"
FILES_WORKSPACE = f"""    E: activity
      A: android:name(0x01010003)="{FILES_ACTIVITY}"
      A: android:exported(0x01010010)=false
"""
FINAL_TREE = """E: manifest
{uses_sdk}  E: application
    A: android:extractNativeLibs=true
{has_code}{app_enabled}{files_workspace}    E: uses-native-library
      A: android:name="libcdsprpc.so"
      A: android:required=false
    E: uses-native-library
      A: android:name="libadsprpc.so"
      A: android:required=false
"""


def dex_envelope(version=39, *, class_count=1, class_offset=None, endian=0x12345678,
                 define_files=True, padding=0, leb_width=1):
    # Inert identity tables only; deliberately no executable methods or APK signing.
    header_size = 0x78 if version == 41 else 0x70
    descriptors = (b"Lcom/asterion/control/ControlFilesActivity;", b"Lneutral/OtherActivity;")
    strings, types, definitions = header_size, header_size + 8, header_size + 16
    data_offset = definitions + 32
    data = bytearray(data_offset)
    data[:8] = f"dex\n{version:03d}\0".encode("ascii")
    struct.pack_into("<II", data, 56, len(descriptors), strings)
    struct.pack_into("<II", data, 64, len(descriptors), types)
    struct.pack_into("<II", data, 96, class_count, definitions if class_offset is None else class_offset)
    struct.pack_into("<I", data, definitions, 0 if define_files else 1)
    data.extend(b" " * padding)
    for i, descriptor in enumerate(descriptors):
        struct.pack_into("<I", data, strings + 4*i, len(data))
        struct.pack_into("<I", data, types + 4*i, i)
        uleb = bytes([len(descriptor)]) if leb_width == 1 else (
            bytes([len(descriptor) | 0x80]) + b"\x80" * (leb_width-2) + b"\0")
        data.extend(uleb + descriptor + b"\0")
    data.extend(b"\0" * ((-len(data)) % 4))
    struct.pack_into("<III", data, 32, len(data), header_size, endian)
    if version == 41:
        # Standalone v041: container length and header-at-zero, with the old
        # data_size/data_off fields unused and left at zero.
        struct.pack_into("<II", data, 112, len(data), 0)
    else:
        struct.pack_into("<II", data, 104, len(data)-data_offset, data_offset)
    return bytes(data)


class NativeApkCodeEnvelopeTest(unittest.TestCase):
    def verify_inert_package(self, *, dex=None, has_code=None, secondary=False,
                             secondary_dex=None, secondary_name="classes2.dex",
                             native_api=29, min_sdk="29", sdk_namespace="android", duplicate_sdk=False,
                             sdk_attribute_id="0x0101020c", source_case="exact",
                             stage_abis=("arm64-v8a",), extra_native=(), owner_target_sdk=None, badged_sdk=35,
                             change_during_signer_check=False, version_code=999,
                             files_workspace=FILES_WORKSPACE, app_enabled=""):
        with tempfile.TemporaryDirectory() as work:
            root = Path(work)
            stage = root / "inert-stage"
            stage.mkdir()
            entries = [{"path": f"jniLibs/{abi}/libcontrol_intelligence.so",
                        "bytes": len(INERT_NATIVE), "sha256": hashlib.sha256(INERT_NATIVE).hexdigest()}
                       for abi in stage_abis]
            (stage / delivery.MANIFEST).write_text(json.dumps({"files": entries}), encoding="utf-8")
            checkout = root / "source-checkout"
            names = ["native/control-intelligence/src/lib.rs",
                     "android/app/src/main/java/com/asterion/control/ControlCognitionActivity.java",
                     "android/app/src/nativeFiles/java/com/asterion/control/ControlFilesActivity.java",
                     "shared/asterion-files/native/src/lib.rs", "shared/asterion-files/asterion/__init__.py",
                     "docs/control-native-intelligence/OWNER_REQUIREMENTS.md",
                     "docs/control-native-intelligence/DESIGN_CLARIFICATIONS.md",
                     "docs/control-native-intelligence/REQUIREMENTS.json",
                     "native/control-intelligence/wp09-integration.json"]
            for name in names:
                path = checkout / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(f"inert fixture: {name}\n", encoding="utf-8")
            output = root / "generated"
            with patch.object(self_source, "ROOT", checkout):
                self_source.build(output)
            if source_case == "stale":
                (checkout / names[1]).write_text("new locally approved source\n", encoding="utf-8")
            index_asset = output / "control/self-source-index.json"
            archive_asset = output / "control/self-source.zip"
            if source_case in ("changed-archive", "reordered"):
                altered_archive = root / "changed.zip"
                with zipfile.ZipFile(archive_asset) as original, zipfile.ZipFile(altered_archive, "w") as changed:
                    members = original.infolist()
                    if source_case == "reordered":
                        members.reverse()
                    for member in members:
                        data = original.read(member)
                        if source_case == "changed-archive" and member.filename == names[1]:
                            data = b"_" + data[1:]  # Same length, unequal exact source.
                        changed.writestr(member.filename, data)
                archive_asset = altered_archive
            if source_case in ("reordered", "wrong-index-identity"):
                index = json.loads(index_asset.read_bytes())
                if source_case == "reordered":
                    index = self_source.source_index(list(reversed(index["sources"])))
                else:
                    index["identity"] = "0" * 64
                index_asset.write_bytes((json.dumps(index, indent=2) + "\n").replace("\n", "\r\n").encode())
            package = root / "fixture.zip"
            with zipfile.ZipFile(package, "w") as archive:
                for abi in stage_abis:
                    archive.writestr(f"lib/{abi}/libcontrol_intelligence.so", INERT_NATIVE)
                for name in extra_native:
                    archive.writestr(name, b"inert dependency path fixture")
                if source_case != "missing-index":
                    archive.write(index_asset, "assets/control/self-source-index.json")
                if source_case != "missing-archive":
                    archive.write(archive_asset, "assets/control/self-source.zip")
                if dex is not None:
                    archive.writestr("classes.dex", dex, compress_type=zipfile.ZIP_DEFLATED)
                if secondary or secondary_dex is not None:
                    archive.writestr(secondary_name, secondary_dex if secondary_dex is not None else dex_envelope(),
                                     compress_type=zipfile.ZIP_DEFLATED)
            code = "" if has_code is None else f"    A: android:hasCode={has_code}\n"
            sdk = "" if min_sdk is None else (
                f"  E: uses-sdk\n    A: {sdk_namespace}:minSdkVersion({sdk_attribute_id})={min_sdk}\n")
            tree = FINAL_TREE.format(has_code=code, uses_sdk=sdk * (2 if duplicate_sdk else 1),
                                     files_workspace=files_workspace, app_enabled=app_enabled)
            digest = delivery.sha(stage / delivery.MANIFEST)

            def android_tool_output(_tool, _command, action, *_args):
                return f"targetSdkVersion:'{badged_sdk}'\n" if action == "badging" else tree

            def check_identity(*_args):
                if change_during_signer_check:
                    with zipfile.ZipFile(package, "a") as changed:
                        changed.writestr("assets/other.txt", "added after identity check")
                return "inert test"

            with (patch.object(delivery, "verify_stage", return_value={"fixture": True, "nativeApi": native_api,
                                                                     "deliverySha256": digest,
                                                                     "abis": list(stage_abis),
                                                                     "deviceExecutionPerformed": False}),
                  patch.object(release_pack, "_verify_owner_apk_identity", side_effect=check_identity),
                  patch.object(release_pack, "_tool_output", side_effect=android_tool_output),
                  patch.object(self_source, "ROOT", checkout)):
                if owner_target_sdk is None:
                    return delivery.verify_apk(package, stage, "never-used", "aapt2", version_code, "1.0.0")
                out = io.StringIO()
                with redirect_stdout(out):
                    selection.main(("verify-apk", str(package), str(stage), "--expect-delivery-sha256", digest,
                                    "--apksigner", "never-used", "--aapt", "aapt2", "--version-code", str(version_code),
                                    "--version-name", "1.0.0", "--min-sdk", "29",
                                    "--target-sdk", str(owner_target_sdk)))
                report = json.loads(out.getvalue())
                self.assertEqual(report["apkSha256"], delivery.sha(package))
                return report

    def test_native_owner_upgrade_cannot_reuse_donor_or_maintenance_versions(self):
        import control_owner_maintenance as maintenance

        self.assertEqual((maintenance.DONOR_CODE, maintenance.TARGET_CODE), (942, 943))
        for code in (941, maintenance.DONOR_CODE, maintenance.TARGET_CODE,
                     True, 944.0, "944", 1_000_000_000):
            with self.subTest(code=code), self.assertRaisesRegex(ValueError, "versionCode"):
                self.verify_inert_package(dex=dex_envelope(), version_code=code)
        for code in (944, 999_999_999):
            with self.subTest(code=code):
                receipt = self.verify_inert_package(dex=dex_envelope(), owner_target_sdk=35, version_code=code)
                self.assertTrue(receipt["apkVerified"])
                self.assertFalse(receipt["deviceExecutionPerformed"])

    def test_owner_apk_refuses_missing_or_disabled_files_workspace(self):
        for tree, app_enabled in [
            ("", ""),
            (FILES_WORKSPACE + "      A: android:enabled(0x0101000e)=false\n", ""),
            (FILES_WORKSPACE + "      A: android:enabled(0x0101000e)=@0x7f020011\n", ""),
            (FILES_WORKSPACE, "    A: android:enabled(0x0101000e)=false\n"),
        ]:
            with self.subTest(tree=tree, app_enabled=app_enabled), self.assertRaisesRegex(ValueError, "Files workspace"):
                self.verify_inert_package(dex=dex_envelope(), files_workspace=tree, app_enabled=app_enabled)

    def test_owner_apk_refuses_published_or_ambiguous_files_workspace(self):
        for tree in (
            FILES_WORKSPACE.replace("=false", "=true"),
            FILES_WORKSPACE.replace("=false", "=@0x7f020011"),
            FILES_WORKSPACE.replace("      A: android:exported(0x01010010)=false\n", ""),
            FILES_WORKSPACE.replace("0x01010010", "0x01010011"),
            FILES_WORKSPACE.replace("0x01010003", "0x01010004"),
            FILES_WORKSPACE + FILES_WORKSPACE,
            FILES_WORKSPACE + FILES_WORKSPACE.replace(FILES_ACTIVITY, ".ControlFilesActivity"),
        ):
            with self.subTest(tree=tree), self.assertRaisesRegex(ValueError, "Files workspace"):
                self.verify_inert_package(dex=dex_envelope(), files_workspace=tree)

    def test_owner_apk_refuses_files_workspace_alias_or_implicit_dispatch(self):
        alias = f"""    E: activity-alias
      A: android:name(0x01010003)="com.asterion.control.FilesAlias"
      A: android:targetActivity(0x01010202)="{FILES_ACTIVITY}"
      A: android:exported(0x01010010)=true
"""
        chooser = "      E: intent-filter\n        E: action\n"
        for extra in (alias, alias.replace("0x01010202", "0x01010201"), chooser):
            with self.subTest(extra=extra), self.assertRaisesRegex(ValueError, "Files workspace"):
                self.verify_inert_package(dex=dex_envelope(), files_workspace=FILES_WORKSPACE + extra)

    def test_owner_apk_accepts_one_enabled_private_files_workspace(self):
        for tree in (FILES_WORKSPACE,
                     FILES_WORKSPACE.replace("android:", "http://schemas.android.com/apk/res/android:").replace(
                         "=false", "=(type 0x12)0x0") + "      A: android:enabled(0x0101000e)=(type 0x12)0xffffffff\n",
                     FILES_WORKSPACE.replace(FILES_ACTIVITY, ".ControlFilesActivity") + "      A: android:enabled(0x0101000e)=true\n",
                     FILES_WORKSPACE + """    E: activity-alias
      A: android:name(0x01010003)="com.asterion.control.OtherAlias"
      A: android:targetActivity(0x01010202)="com.asterion.control.OtherActivity"
      A: android:exported(0x01010010)=false
"""):
            with self.subTest(tree=tree):
                receipt = self.verify_inert_package(
                    dex=dex_envelope(), files_workspace=tree, owner_target_sdk=35)
                self.assertTrue(receipt["apkVerified"])
                self.assertTrue(receipt["apkPrivateFilesWorkspaceManifestVerified"])
                self.assertFalse(receipt["deviceExecutionPerformed"])

    def test_native_owner_receipt_checks_the_manifest_target_for_the_verified_archive(self):
        report = self.verify_inert_package(dex=dex_envelope(), owner_target_sdk=35)
        self.assertEqual(report["apkTargetSdkVersion"], 35)
        self.assertEqual(report["apkMinSdkVersion"], 29)
        self.assertFalse(report["deviceExecutionPerformed"])
        with self.assertRaisesRegex(ValueError, "targetSdkVersion 34.*targetSdk 35"):
            self.verify_inert_package(dex=dex_envelope(), owner_target_sdk=35, badged_sdk=34)

    def test_native_owner_receipt_refuses_changed_install_api_floor(self):
        # An intact native ABI library's API is not the Java app floor.
        self.assertEqual(self.verify_inert_package(dex=dex_envelope(), owner_target_sdk=35,
                                                  native_api=26)["apkMinSdkVersion"], 29)
        for native_api, packaged in ((26, 28), (29, 30)):
            with self.subTest(native_api=native_api, packaged=packaged), self.assertRaisesRegex(
                    ValueError, f"minSdkVersion {packaged}.*minSdk 29"):
                self.verify_inert_package(dex=dex_envelope(), owner_target_sdk=35,
                                          native_api=native_api, min_sdk=str(packaged))

    def test_owner_verifier_refuses_abi_advertised_by_a_dependency_alone(self):
        for abi, name in (("x86_64", "libtor.so"), ("armeabi-v7a", "libtor.so"), ("x86", "libwg-go.so")):
            with self.subTest(abi=abi, name=name), self.assertRaisesRegex(ValueError, "ABI.*" + abi):
                self.verify_inert_package(dex=dex_envelope(), extra_native=(f"lib/{abi}/{name}",))

    def test_owner_receipt_reports_exact_verified_package_abis(self):
        for abis in (("arm64-v8a",), ("arm64-v8a", "x86_64")):
            paths = tuple(f"lib/{abi}/libtor.so" for abi in abis) + ("assets/lib/x86/libtor.so",)
            with self.subTest(abis=abis):
                result = self.verify_inert_package(dex=dex_envelope(), stage_abis=abis, extra_native=paths)
                self.assertEqual(result["apkNativeAbis"], sorted(abis))
                self.assertFalse(result["deviceExecutionPerformed"])

    def test_owner_verifier_refuses_stale_bundled_checkout_even_with_consistent_old_assets(self):
        with self.assertRaisesRegex(ValueError, "self-source.*checked-out source"):
            self.verify_inert_package(dex=dex_envelope(), source_case="stale")

    def test_owner_verifier_requires_both_bundled_source_assets_and_exact_nested_bytes(self):
        for case in ("missing-index", "missing-archive", "changed-archive", "wrong-index-identity"):
            with self.subTest(case=case), self.assertRaisesRegex(ValueError, "self-source"):
                self.verify_inert_package(dex=dex_envelope(), source_case=case)
        report = self.verify_inert_package(dex=dex_envelope())
        self.assertEqual(report["bundledSelfSource"]["files"], 9)
        self.assertRegex(report["bundledSelfSource"]["identity"], r"^[a-f0-9]{64}$")
        self.assertFalse(report["deviceExecutionPerformed"])

    def test_package_source_check_respects_valid_build_host_order(self):
        exact = self.verify_inert_package(dex=dex_envelope())["bundledSelfSource"]
        reordered = self.verify_inert_package(dex=dex_envelope(), source_case="reordered")["bundledSelfSource"]
        self.assertEqual((exact["files"], exact["sourceBytes"]), (reordered["files"], reordered["sourceBytes"]))
        self.assertNotEqual(exact["identity"], reordered["identity"])

    def test_owner_verifier_rejects_native_api_above_packaged_minimum(self):
        for minimum in ("29", "(type 0x10)0x1d", '(type 0x10)0x1d (Raw: "35")'):
            with self.subTest(minimum=minimum), self.assertRaisesRegex(
                    ValueError, "Native.*API 35.*minSdkVersion 29"):
                self.verify_inert_package(dex=dex_envelope(), native_api=35, min_sdk=minimum)

    def test_owner_verifier_reads_only_one_compiled_android_minimum(self):
        for options in ({"min_sdk": None}, {"min_sdk": '"AndroidPreview"'}, {"min_sdk": "@0x7f020123"},
                        {"min_sdk": "(type 0x12)0xffffffff"}, {"min_sdk": "0"},
                        {"sdk_namespace": "unrelated"}, {"duplicate_sdk": True},
                        {"sdk_attribute_id": "0x01010000"}):
            with self.subTest(options=options), self.assertRaisesRegex(ValueError, "minSdkVersion"):
                self.verify_inert_package(dex=dex_envelope(), **options)

    def test_owner_verifier_cannot_claim_compatibility_without_stage_api(self):
        for native_api in (None, "29", True, 0):
            with self.subTest(native_api=native_api), self.assertRaisesRegex(ValueError, "native API"):
                self.verify_inert_package(dex=dex_envelope(), native_api=native_api)

    def test_owner_receipt_binds_packaged_min_sdk_to_verified_native_api(self):
        forms = (
            (29, "29", "android"),
            (26, "(type 0x10)0x1d", "android"),
            (29, "0x0000001d", "http://schemas.android.com/apk/res/android"),
        )
        for native_api, min_sdk, namespace in forms:
            with self.subTest(native_api=native_api, min_sdk=min_sdk):
                receipt = self.verify_inert_package(dex=dex_envelope(), native_api=native_api,
                                                   min_sdk=min_sdk, sdk_namespace=namespace)
                self.assertEqual(receipt["apkMinSdkVersion"], 29)
                self.assertEqual(receipt["nativeApi"], native_api)
                self.assertFalse(receipt["deviceExecutionPerformed"])

    def test_owner_verifier_does_not_accept_missing_primary_application_dex(self):
        for secondary in (False, True):
            with self.subTest(secondary=secondary), self.assertRaisesRegex(ValueError, "classes.dex"):
                self.verify_inert_package(secondary=secondary)

    def test_manifest_cannot_disable_the_apps_managed_code(self):
        for value in ("false", "(type 0x12)0x0", "@0x7f020123"):
            with self.subTest(value=value), self.assertRaisesRegex(ValueError, "hasCode"):
                self.verify_inert_package(dex=dex_envelope(), has_code=value)

    def test_apk_rejects_standalone_experimental_dex_for_owner_api_29(self):
        standalone = dex_envelope(41)
        self.assertEqual(struct.unpack_from("<IIII", standalone, 104), (0, 0, len(standalone), 0))
        for options in ({"dex": standalone},
                        {"dex": dex_envelope(define_files=False), "secondary_dex": standalone}):
            with self.subTest(multidex="secondary_dex" in options):
                with self.assertRaisesRegex(ValueError, "DEX 041 is experimental.*API 29"):
                    self.verify_inert_package(**options)

    def test_native_apk_bytes_cannot_change_after_signer_check(self):
        with self.assertRaisesRegex(ValueError, "APK changed"):
            self.verify_inert_package(dex=dex_envelope(), change_during_signer_check=True)

    def test_verified_owner_stage_requires_exact_wp09_native_api(self):
        for api in (26, 29, 37):
            shared = {"sdkLicenseLocalPackagingAcknowledged": True, "qualificationFixtures": False,
                      "profile": "ndk", "nativeApi": api, "androidJavaPlatformSha256": "a" * 64}
            host = {"host": "ndk", "api": api, "androidJavaPlatformSha256": "a" * 64}
            delivery.verify_owner_stage_profile(host, shared, ["arm64-v8a"])
            for bad in (None, True, 29.0, "29", 25, 38, api + 1):
                for left, right in ((host, dict(shared, nativeApi=bad)), (dict(host, api=bad), shared),
                                    (dict(host, api=bad), dict(shared, nativeApi=bad))):
                    if type(bad) is int and 26 <= bad <= 37 and left["api"] == right["nativeApi"]:
                        continue
                    with self.subTest(api=api, control=left, wp09=right), self.assertRaisesRegex(ValueError, "native API"):
                        delivery.verify_owner_stage_profile(left, right, ["arm64-v8a"])

    def test_files_workspace_must_be_defined_not_just_written_in_manifest_or_types(self):
        with self.assertRaisesRegex(ValueError, "defined Files workspace activity"):
            self.verify_inert_package(dex=dex_envelope(define_files=False))

    def test_files_workspace_may_be_defined_in_a_canonical_secondary_dex(self):
        report = self.verify_inert_package(dex=dex_envelope(define_files=False),
                                           secondary_dex=dex_envelope())
        self.assertEqual(report["apkPrivateFilesWorkspaceClassDefinedIn"], "classes2.dex")
        self.assertFalse(report["deviceExecutionPerformed"])

    def test_files_workspace_definition_cannot_be_duplicated_or_hidden_in_noncanonical_dex(self):
        with self.assertRaisesRegex(ValueError, "defined Files workspace activity"):
            self.verify_inert_package(dex=dex_envelope(), secondary_dex=dex_envelope())
        with self.assertRaisesRegex(ValueError, "defined Files workspace activity"):
            self.verify_inert_package(dex=dex_envelope(define_files=False),
                                      secondary_dex=dex_envelope(), secondary_name="classes02.dex")
        with self.assertRaisesRegex(ValueError, "canonical DEX sequence"):
            self.verify_inert_package(dex=dex_envelope(define_files=False),
                                      secondary_dex=dex_envelope(), secondary_name="classes3.dex")

    def test_files_workspace_lookup_bounds_class_indices_and_compressed_chunk_boundaries(self):
        for width in (1, 5):
            with self.subTest(width=width), patch.object(delivery, "DEX_IDENTITY_CHUNK", 7):
                report = self.verify_inert_package(dex=dex_envelope(padding=13, leb_width=width))
                self.assertEqual(report["apkPrivateFilesWorkspaceClassDefinedIn"], "classes.dex")
        payload = bytearray(dex_envelope())
        definitions = struct.unpack_from("<I", payload, 100)[0]
        struct.pack_into("<I", payload, definitions, 2)
        with self.assertRaisesRegex(ValueError, "DEX class definition index"):
            self.verify_inert_package(dex=payload)
        payload = bytearray(dex_envelope())
        strings = struct.unpack_from("<I", payload, 60)[0]
        struct.pack_into("<I", payload, strings, 8)
        with self.assertRaisesRegex(ValueError, "DEX class string offset"):
            self.verify_inert_package(dex=payload)
        with patch.object(delivery, "DEX_IDENTITY_MAX_BYTES", 16):
            with self.assertRaisesRegex(ValueError, "bounded owner verification extent"):
                self.verify_inert_package(dex=dex_envelope())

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
                self.assertEqual(result["primaryDexEnvelope"]["version"], version)
                self.assertEqual(result["primaryDexEnvelope"]["declaredClasses"], 1)
                self.assertFalse(result["deviceExecutionPerformed"])


if __name__ == "__main__":
    unittest.main()
