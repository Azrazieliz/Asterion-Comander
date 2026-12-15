"""Verify staged receipts using inert JSON and host ELF fixtures, not Android or device builds."""
import hashlib
import json
from pathlib import Path
import platform
import shutil
import subprocess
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
        self.control = {"androidJavaPlatformSha256": "a" * 64, "locked": True, "host": "ndk", "api": 29,
                        "controlCargoLockSha256": hashlib.sha256(b"fixture-control").hexdigest()}
        self.wp09 = {"androidJavaPlatformSha256": "a" * 64,
                     "schema": "asterion.phone-native-build/1", "profile": "ndk", "nativeApi": 29,
                     "sdkLicenseLocalPackagingAcknowledged": True, "qualificationFixtures": False,
                     "cargoLockSha256": hashlib.sha256(b"fixture-wp09").hexdigest()}

    def reject(self, control, wp09, reason, *, abis=(), staged=None, owner=False, readelf="never-invoked"):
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
            delivery.verify_stage(self.stage, readelf=readelf, owner=owner)

    def java_input(self, contents):
        source = self.root / "shared/asterion-files/native/android/src/Bridge.java"
        source.parent.mkdir(parents=True)
        source.write_bytes(contents)
        return "java/Bridge.java"

    def test_windows_default_code_page_cannot_decode_workspace_arrow(self):
        # The real SDK uses U+2190. Its UTF-8 bytes contain 0x90, undefined
        # in Windows-1252; decoding the staged and source files must be explicit.
        contents = "// \u2190\n".encode("utf-8")
        name = self.java_input(contents)
        read = Path.read_text

        def windows_default(path, *args, **kwargs):
            if path.suffix == ".java" and not args:
                kwargs.setdefault("encoding", "cp1252")
            return read(path, *args, **kwargs)

        with patch.object(Path, "read_text", windows_default):
            self.reject(self.control, None, "WP09 Cargo.lock receipt is absent",
                        staged={name: contents})

    def test_receipt_cannot_mask_changed_sdk_newlines(self):
        code = b'System.loadLibrary("asterion_store");\n'
        name = self.java_input(code)
        changed = b'System.loadLibrary("control_intelligence");\r\n'
        self.reject(self.control, None, "Native Java SDK differs", staged={name: changed})

    def test_selected_ndk_is_visible_to_implicit_gradle_verification(self):
        # The builder passes its readelf directly; Gradle reopens the stage
        # without --readelf. Neither path can waive an absent SDK receipt.
        root = self.root / "installed toolchain"
        tool = root / "toolchains/llvm/prebuilt/linux-x86_64/bin/llvm-readelf"
        tool.parent.mkdir(parents=True)
        tool.write_bytes(b"inert executable marker")
        tool.chmod(0o700)
        env = {"ANDROID_NDK_HOME": str(root), "ANDROID_NDK_HOST": "linux-x86_64", "PATH": ""}
        absent = dict(self.wp09, sdkLicenseLocalPackagingAcknowledged=False)
        with (patch.dict("os.environ", env, clear=True),
              patch("platform.system", return_value="Linux"),
              patch.object(delivery.subprocess, "check_output", side_effect=AssertionError("unexpected tool"))):
            for owner in (False, True):
                self.reject(self.control, absent, "acknowledgement is missing",
                            abis=["arm64-v8a"], owner=owner, readelf=None)

    def test_readelf_precedence_platform_and_fallback(self):
        root = self.root / "ndk"
        tool = root / "toolchains/llvm/prebuilt/windows-x86_64/bin/llvm-readelf.exe"
        tool.parent.mkdir(parents=True)
        tool.write_bytes(b"inert executable marker")
        tool.chmod(0o700)
        env = {"ANDROID_NDK_HOME": str(root), "ANDROID_NDK_HOST": "windows-x86_64"}
        with (patch.dict("os.environ", env, clear=True) as settings,
              patch("platform.system", return_value="Windows"),
              patch.object(delivery.shutil, "which", return_value="system-llvm") as fallback):
            self.assertEqual(delivery.select_readelf("explicit", "ndk"), "explicit")
            self.assertEqual(delivery.select_readelf(None, "ndk"), str(tool))
            fallback.assert_not_called()
            self.assertEqual(delivery.select_readelf(None, "phone"), "system-llvm")
            for tag in ("", "windows-x86_64/.", "missing"):
                settings["ANDROID_NDK_HOST"] = tag
                self.assertEqual(delivery.select_readelf(None, "ndk"), "system-llvm")
            settings.update(env)
            with patch("os.access", return_value=False):
                self.assertEqual(delivery.select_readelf(None, "ndk"), "system-llvm")
            tool.unlink()
            tool.mkdir()
            fallback.side_effect = [None, "system-readelf"]
            self.assertEqual(delivery.select_readelf(None, "ndk"), "system-readelf")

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

    def test_wp09_and_control_must_pin_the_same_java_platform(self):
        for left, right in ((None, None), ("bad", "bad"), ("a" * 64, None),
                            ("a" * 64, "b" * 64), (7, 7)):
            with self.subTest(left=left, right=right):
                self.reject(dict(self.control, androidJavaPlatformSha256=left),
                            dict(self.wp09, androidJavaPlatformSha256=right),
                            "Java platform", abis=["x86_64"])

    def test_matching_locks_are_not_artifact_evidence(self):
        self.reject(self.control, self.wp09, "Actual native ABIs required")

    @staticmethod
    def row(abi, name, data, needed=()):
        return {"abi": abi, "name": name, "bytes": len(data), "sha256": hashlib.sha256(data).hexdigest(),
                "needed": list(needed)}

    def test_retained_dependency_receipt_must_match_real_elf(self):
        # Host-only inert ELF shape: exercise the real link and readelf without
        # running any library, Android SDK, signing tool, or APK builder.
        compiler, readelf = shutil.which("cc"), shutil.which("readelf")
        if sys.platform != "linux" or platform.machine() != "x86_64" or not compiler or not readelf:
            self.skipTest("requires Linux x86_64 cc and readelf")
        abi = "x86_64"
        jni = self.stage / "jniLibs" / abi
        jni.mkdir(parents=True)
        dependency = "libc++_shared.so"
        accelerator = "libasterion_accel.so"

        def link(name, source, *extra):
            subprocess.run([compiler, "-shared", "-fPIC", "-nostdlib", "-x", "c", "-",
                            "-Wl,-z,max-page-size=16384", "-Wl,-z,defs",
                            "-Wl,-soname," + name, *extra, "-o", str(jni / name)],
                           input=source, text=True, capture_output=True, check=True)

        link(dependency, "int inert_value(void) { return 7; }")
        link(accelerator, "extern int inert_value(void); int asterion_accel_dispatch_v1(void)"
                          " { return inert_value(); }", "-L" + str(jni), "-l:" + dependency)
        link("libcontrol_intelligence.so", "\n".join(f"int {name}(void) {{ return 0; }}"
                                                        for name in delivery.REQUIRED_EXPORTS))
        actual = subprocess.check_output([readelf, "-d", str(jni / accelerator)], text=True)
        self.assertIn(f"Shared library: [{dependency}]", actual)
        receipt_path = self.stage / "assets/asterion/wp09-dependency-build-receipt.json"
        receipt_path.parent.mkdir(parents=True)

        def verify(declared):
            rows = [
                self.row(abi, "libasterion_store.so", b"inert standalone receipt fixture"),
                self.row(abi, dependency, (jni / dependency).read_bytes()),
                dict(self.row(abi, accelerator, (jni / accelerator).read_bytes()), needed=declared),
            ]
            receipt_path.write_text(json.dumps(dict(self.wp09, libraryReceipts=rows)), encoding="utf-8")
            files = [{"path": p.relative_to(self.stage).as_posix(), "bytes": p.stat().st_size,
                      "sha256": delivery.sha(p)} for p in (receipt_path, *sorted(jni.iterdir()))]
            manifest = {"schema": "asterion.control.native-delivery/1", "foundation": {"fixture": True},
                        "sources": [], "generalIntelligenceQualified": False, "deviceQualified": False,
                        "sourceBuilt": True, "build": self.control, "files": files, "abis": [abi]}
            (self.stage / delivery.MANIFEST).write_text(json.dumps(manifest), encoding="utf-8")
            with (patch.object(delivery, "ROOT", self.root),
                  patch.object(delivery, "verify_foundation", return_value={"fixture": True}),
                  patch.object(delivery, "source_inventory", return_value=[])):
                return delivery.verify_stage(self.stage, readelf=readelf, owner=True)

        positive = verify([dependency])
        self.assertTrue(positive["compiledArtifactVerified"])
        self.assertTrue(positive["wp09RetainedNeededListsMatch"])
        from control_owner_native_abi_plan import owner_abi_plan
        self.assertEqual(owner_abi_plan(positive),
                         {"schema": "asterion.control.owner-native-abi-plan/1", "abiFilters": [abi],
                          "deliverySha256": positive["deliverySha256"]})
        # An interrupted/restored report can faithfully hash the old dependency
        # list, even when the real retained library has a different closure.
        with self.assertRaisesRegex(ValueError, "DT_NEEDED"):
            verify([])
        for malformed in (None, "libc++_shared.so", [""], [7]):
            with self.subTest(malformed=malformed), self.assertRaisesRegex(ValueError, "DT_NEEDED"):
                verify(malformed)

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

    def test_wp09_license_requires_an_explicit_boolean_receipt(self):
        # Synthetic metadata only. Never set the actual SDK environment.
        field = "sdkLicenseLocalPackagingAcknowledged"
        missing = {k: v for k, v in self.wp09.items() if k != field}
        for record in (missing, *({**self.wp09, field: v} for v in (False, 1, "true"))):
            with self.subTest(record=record):
                self.reject(self.control, record, "WP09 SDK", abis=["x86_64"])

    def test_host_and_android_api_must_match_both_build_roots(self):
        for control, receipt in (
                (self.control, dict(self.wp09, nativeApi=30)),
                (self.control, dict(self.wp09, nativeApi=29.0)),
                (dict(self.control, api=29.0), self.wp09),
                (dict(self.control, api=38), dict(self.wp09, nativeApi=38)),
                (self.control, dict(self.wp09, profile="phone")),
                (dict(self.control, host="phone"), dict(self.wp09, profile="phone")),
                (dict(self.control, host="other"), dict(self.wp09, profile="other"))):
            with self.subTest(control=control, receipt=receipt):
                self.reject(control, receipt, "WP09 build profile", abis=["x86_64"])

    def test_isolated_phone_fixture_cannot_be_an_owner_stage(self):
        control = dict(self.control, host="phone")
        receipt = dict(self.wp09, profile="phone", qualificationFixtures=True)
        # A legitimate isolated phone fixture should reach the subsequent
        # library gate. An owner package must reject it up front.
        self.reject(control, receipt, "WP09 library", abis=["arm64-v8a"])
        self.reject(control, receipt, "WP09 qualification", abis=["arm64-v8a"], owner=True)
        for mode in (None, 0, "false", True):
            self.reject(self.control, dict(self.wp09, qualificationFixtures=mode),
                        "WP09 qualification", abis=["x86_64"])

    def test_owner_release_stage_has_a_distinct_preflight(self):
        gradle = (Path(__file__).resolve().parents[1] / "android/app/build.gradle").read_text()
        owner = gradle.split("def verifyOwnerAiDelivery =", 1)[1].split("} else {", 1)[0]
        # Current release uses the stronger verified-stage + configured pin
        # wrapper. The source-only path must not be used for owner checks.
        self.assertIn("ownerNativeAbiTool.absolutePath, 'verify-stage', nativeDelivery.absolutePath] + ownerNativeStagePin", owner)
        self.assertNotIn("nativePackTool.absolutePath", owner)

    def test_final_apk_rechecks_owner_mode_before_reading_the_package(self):
        with patch.object(delivery, "verify_stage", side_effect=ValueError("stop before signing checks")) as check:
            with self.assertRaisesRegex(ValueError, "stop before signing checks"):
                delivery.verify_apk("inert.apk", self.stage, None, None, None, None)
            check.assert_called_once_with(self.stage, None, owner=True)
