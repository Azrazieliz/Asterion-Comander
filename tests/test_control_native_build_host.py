import os
import pathlib
import platform
import re
import shutil
import subprocess
import sys
import tempfile
import unittest
import zipfile
from unittest.mock import patch

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "scripts"))
import build_control_native as native
import control_native_delivery as delivery


def wp09_production_exports():
    # Derive the expected names independently from the actual production SDK.
    # Qualification-only methods live in android/tests and are excluded.
    src = pathlib.Path(__file__).resolve().parents[1] / "shared/asterion-files/native/android/src"
    return sorted(
        f"Java_org_asterion_runtime_{path.stem}_{method}"
        for path in src.rglob("*.java")
        for method in re.findall(r"\bstatic\s+native\s+\S+\s+(\w+)\s*\(", path.read_text(encoding="utf-8"))
    )


def control_production_exports():
    # The unified runtime has exactly two JNI owners. OnDeviceLlm belongs
    # to the separate, mutually exclusive legacy build, not this delivery.
    src = pathlib.Path(__file__).resolve().parents[1] / "android/app/src/main/java/com/asterion/control"
    return sorted(
        f"Java_com_asterion_control_{owner}_{method}"
        for owner in ("NativeControlKernel", "ElysiumCharacter")
        for method in re.findall(r"\bstatic\s+native\s+\S+\s+(\w+)\s*\(",
                                 (src / (owner + ".java")).read_text(encoding="utf-8"))
    )


def elf_header(machine):
    return f"  Machine: {machine}\n  LOAD 0x004000 0x004000 0x004000 0x40 0x40 R E 0x4000\n"


class FirstBuildStep(Exception):
    pass


class NativeBuildHostTest(unittest.TestCase):
    def test_windows_low_storage_blocks_before_build_writes(self):
        with tempfile.TemporaryDirectory() as scratch:
            root = pathlib.Path(scratch)
            output = root / "uncreated" / "delivery"
            for free in (13 * 1024**2, 1024**3 - 1):
                with (patch("platform.system", return_value="Windows"),
                      patch.object(native.shutil, "disk_usage", return_value=type("Usage", (), {"free": free})()) as probe,
                      patch.object(native, "verify_foundation") as source,
                      patch.object(native, "run") as run,
                      patch.dict(os.environ, {}, clear=True)):
                    with self.assertRaisesRegex(ValueError, "Not enough free space for the native build"):
                        native.build(output, ["arm64-v8a"])
                    self.assertEqual(probe.call_args_list[0].args, (root,))
                    source.assert_not_called()
                    run.assert_not_called()
                    self.assertFalse(output.parent.exists())

    def test_windows_unreadable_disk_does_not_start_a_build(self):
        with tempfile.TemporaryDirectory() as scratch:
            output = pathlib.Path(scratch) / "uncreated" / "delivery"
            with (patch("platform.system", return_value="Windows"),
                  patch.object(native.shutil, "disk_usage", side_effect=OSError("drive unavailable")),
                  patch.object(native, "verify_foundation") as source,
                  patch.dict(os.environ, {}, clear=True)):
                with self.assertRaisesRegex(ValueError, "Cannot verify free space for the native build"):
                    native.build(output, ["arm64-v8a"])
                source.assert_not_called()
                self.assertFalse(output.parent.exists())

    def test_windows_system_volume_blocks_build_staged_on_another_drive(self):
        with tempfile.TemporaryDirectory() as scratch:
            root = pathlib.Path(scratch)
            windows = root / "Windows"
            windows.mkdir()
            output = root / "uncreated" / "delivery"
            def disk(path):
                return type("Usage", (), {"free": 13 * 1024**2 if path == windows else 20 * 1024**3})()
            with (patch("platform.system", return_value="Windows"),
                  patch.object(native.shutil, "disk_usage", side_effect=disk),
                  patch.object(native, "verify_foundation") as source,
                  patch.dict(os.environ, {"SystemRoot": str(windows)}, clear=True)):
                with self.assertRaisesRegex(ValueError, "Windows system volume"):
                    native.build(output, ["arm64-v8a"])
                source.assert_not_called()
                self.assertFalse(output.parent.exists())

    def test_stage_real_wp09_java_as_exact_utf8_with_only_loader_rewritten(self):
        sdk = native.ROOT / "shared/asterion-files/native/android/src"
        with tempfile.TemporaryDirectory() as work:
            folder = pathlib.Path(work)
            native.stage_java_sdk(folder)
            sources = list(sdk.rglob("*.java"))
            self.assertTrue(sources)
            self.assertEqual(len(sources), len(list((folder / "java").rglob("*.java"))))
            for source in sources:
                staged = folder / "java" / source.relative_to(sdk)
                original = source.read_bytes()
                expected = original.replace(b'System.loadLibrary("asterion_store")',
                                            b'System.loadLibrary("control_intelligence")')
                self.assertEqual(staged.read_bytes(), expected, source.name)

    def test_java_adaptation_rejects_non_utf8_input(self):
        with tempfile.TemporaryDirectory() as work:
            source = pathlib.Path(work) / "Bad.java"
            source.write_bytes(b"// \x80")
            with self.assertRaises(UnicodeDecodeError):
                delivery.adapted_java_bytes(source)

    def test_delivery_requires_callable_authenticated_continuation(self):
        # A normal invocation can work while restoring a retained native task
        # fails at the separate JNI entry point. Exercise the actual parser,
        # using only inert llvm-readelf output, never a package or SDK.
        required = "Java_com_asterion_control_NativeControlKernel_invokeAuthenticatedContinuation"
        previous = ["ast_abi_version", *wp09_production_exports(),
                    *(name for name in control_production_exports() if name != required)]
        symbols = "".join(f" {i}: 00000100 100 FUNC GLOBAL DEFAULT 12 {name}\n"
                          for i, name in enumerate(previous, 1))

        def verify(extra):
            with patch.object(delivery.subprocess, "check_output",
                              side_effect=[elf_header("AArch64"), "", symbols + extra]):
                return delivery.inspect_elf(pathlib.Path("libcontrol_intelligence.so"),
                                            "arm64-v8a", "fixture-readelf")

        for row in ("", "FUNC GLOBAL DEFAULT UND", "FUNC GLOBAL DEFAULT 0", "FUNC GLOBAL DEFAULT ABS", "OBJECT GLOBAL DEFAULT 12",
                    "FUNC LOCAL DEFAULT 12", "FUNC GLOBAL HIDDEN 12"):
            with self.subTest(row=row), self.assertRaisesRegex(ValueError, required):
                verify(f" {len(previous) + 1}: 00000100 100 {row} {required}" if row else "")
        self.assertEqual(verify(f" {len(previous) + 1}: 00000100 100 FUNC GLOBAL DEFAULT 12 {required}"), [])

        for probe in ("Java_org_asterion_runtime_PhoneNativeAccelerationFixture_run0",
                      "Java_org_asterion_runtime_D26LearnedColdCacheQualification_accepted0"):
            with self.subTest(probe=probe), self.assertRaisesRegex(ValueError, "qualification"):
                verify(f" 24: 00000100 100 FUNC GLOBAL DEFAULT 12 {required}\n"
                       f" 25: 00000200 100 FUNC GLOBAL DEFAULT 12 {probe}")

    def test_actual_elf_stage_verifier_rejects_4k_load_segments(self):
        # Inert host-built ELF fixtures exercise actual linker/readelf bytes.
        # This is not an Android build or a claim that the fixture can run there.
        compiler, readelf = shutil.which("cc"), shutil.which("readelf")
        if sys.platform != "linux" or platform.machine() != "x86_64" or not compiler or not readelf:
            self.skipTest("requires Linux x86_64 cc and readelf")
        with tempfile.TemporaryDirectory() as work:
            libraries = {}
            for page_size in (4096, 16384):
                parent = pathlib.Path(work) / str(page_size)
                parent.mkdir()
                lib = parent / "libc++_shared.so"
                subprocess.run([compiler, "-x", "c", "-", "-shared", "-fPIC", "-nostdlib",
                                f"-Wl,-z,max-page-size={page_size}", "-o", str(lib)],
                               input="int asterion_page_fixture(void) { return 1; }", text=True,
                               stdout=subprocess.PIPE, stderr=subprocess.PIPE, check=True)
                libraries[page_size] = lib
            self.assertEqual(delivery.inspect_elf(libraries[16384], "x86_64", readelf), [])
            with self.assertRaisesRegex(ValueError, "16 KiB"):
                delivery.inspect_elf(libraries[4096], "x86_64", readelf)

    def test_staged_load_alignment_requires_every_segment_and_real_headers(self):
        path = pathlib.Path("libQnnHtp.so")
        aligned = elf_header("AArch64")
        self.assertIsNone(delivery.verify_load_page_alignment(aligned, path))
        controls = [
            ("Machine: AArch64", "Missing native ELF PT_LOAD"),
            (aligned + "  LOAD 0x004000", "Malformed native ELF PT_LOAD"),
            (aligned + "  LOAD 0x004000 0x005000 0x005000 0x40 0x40 R E 0x4000", "16 KiB"),
            (aligned + "  LOAD 0x006000 0x006000 0x006000 0x40 0x40 R E 0x6000", "16 KiB"),
            (aligned + "  LOAD 0x004000 0x004000 0x004000 0x40 0x40 R E 0x1000", "16 KiB"),
        ]
        for headers, problem in controls:
            with self.subTest(headers=headers), self.assertRaisesRegex(ValueError, problem):
                delivery.verify_load_page_alignment(headers, path)

    def test_android_delivery_requires_both_elysium_jni_exports(self):
        render = "Java_com_asterion_control_ElysiumCharacter_renderSelected"
        cancel = "Java_com_asterion_control_ElysiumCharacter_cancel"
        language_runtime = ["ast_abi_version", *wp09_production_exports(),
                            *(name for name in control_production_exports() if name not in (render, cancel))]
        library = pathlib.Path("libcontrol_intelligence.so")

        def verify(rows):
            names = [
                f" {i}: 0000000000000100 100 FUNC GLOBAL DEFAULT {section} {name}"
                for i, (name, section) in enumerate(rows)
            ]
            with patch.object(delivery.subprocess, "check_output",
                              side_effect=[elf_header("AArch64"), "", "\n".join(names)]):
                return delivery.inspect_elf(library, "arm64-v8a", "fixture-readelf")

        previous = [(symbol, 12) for symbol in language_runtime]
        with self.assertRaisesRegex(ValueError, render):
            verify(previous + [(cancel, 12)])
        with self.assertRaisesRegex(ValueError, cancel):
            verify(previous + [(render, 12), (cancel, "UND")])
        self.assertEqual(verify(previous + [(render, 12), (cancel, 12)]), [])

    def test_each_production_wp09_jni_method_needs_a_defined_export(self):
        expected = wp09_production_exports()
        self.assertIn("Java_org_asterion_runtime_NativePackage_close0", expected)
        control = ["ast_abi_version", *control_production_exports()]
        for abi, machine in (("arm64-v8a", "AArch64"), ("x86_64", "Advanced Micro Devices X86-64")):
            for omitted in expected:
                names = [name for name in control + expected if name != omitted]
                table = "".join(f"  {i}: 001000 100 FUNC GLOBAL DEFAULT 12 {name}\n"
                                for i, name in enumerate(names, 1))
                with (self.subTest(abi=abi, omitted=omitted),
                      patch.object(delivery.subprocess, "check_output",
                                   side_effect=[elf_header(machine), "", table]),
                      self.assertRaisesRegex(ValueError, omitted)):
                    delivery.inspect_elf(pathlib.Path("libcontrol_intelligence.so"), abi, "fixture-readelf")

    def test_android_verification_checks_every_control_host_method(self):
        actual = control_production_exports()
        mandatory = [
            "Java_com_asterion_control_NativeControlKernel_invoke",
            "Java_com_asterion_control_NativeControlKernel_invokeAuthenticatedContinuation",
            "Java_com_asterion_control_ElysiumCharacter_renderSelected",
            "Java_com_asterion_control_ElysiumCharacter_cancel",
        ]
        self.assertTrue(set(mandatory) <= set(actual))
        expected = ["ast_abi_version", *wp09_production_exports(), *actual]
        for abi, machine in (("arm64-v8a", "AArch64"), ("x86_64", "Advanced Micro Devices X86-64")):
            for omitted in [None, *actual]:
                table = "".join(f"  {i}: 001000 100 FUNC GLOBAL DEFAULT 12 {name}\n"
                                for i, name in enumerate(expected, 1) if name != omitted)
                with (self.subTest(abi=abi, omitted=omitted),
                      patch.object(delivery.subprocess, "check_output",
                                   side_effect=[elf_header(machine), "", table])):
                    lib = pathlib.Path("libcontrol_intelligence.so")
                    if omitted:
                        with self.assertRaisesRegex(ValueError, omitted):
                            delivery.inspect_elf(lib, abi, "fixture-readelf")
                    else:
                        self.assertEqual(delivery.inspect_elf(lib, abi, "fixture-readelf"), [])

    def test_android_delivery_binds_compile_time_owner_and_design_sources(self):
        # The production language bootstrap compiles these two documents in
        # with include_str! They must also be part of the Android stage.
        inventory = {row["path"]: row["sha256"] for row in delivery.source_inventory()}
        for name in ("OWNER_REQUIREMENTS.md", "DESIGN_CLARIFICATIONS.md"):
            relative = "docs/control-native-intelligence/" + name
            self.assertEqual(inventory.get(relative), delivery.sha(delivery.ROOT / relative))

    def test_implicit_readelf_resolution_uses_the_same_default_as_the_builder(self):
        with tempfile.TemporaryDirectory() as scratch:
            root = pathlib.Path(scratch) / "Android NDK"
            for system, tag, suffix in (("Windows", "windows-x86_64", ".exe"),
                                        ("Darwin", "darwin-x86_64", ""),
                                        ("Linux", "linux-x86_64", "")):
                tool = root / "toolchains/llvm/prebuilt" / tag / "bin" / ("llvm-readelf" + suffix)
                tool.parent.mkdir(parents=True)
                tool.write_bytes(b"fixture path; never executed")
                tool.chmod(0o700)
                with (self.subTest(system=system),
                      patch.dict(os.environ, {"ANDROID_NDK_HOME": str(root)}, clear=True),
                      patch("platform.system", return_value=system),
                      patch.object(delivery.shutil, "which", return_value=None)):
                    self.assertEqual(delivery.select_readelf(None, "ndk"), str(tool))
                    self.assertIsNone(delivery.select_readelf(None, "phone"))

    def test_accelerator_exports_must_match_qualification_mode(self):
        dispatch = "asterion_accel_dispatch_v1"
        probes = ["asterion_accel_fixture_arm_v1", "asterion_accel_fixture_observed_v1",
                  "asterion_accel_fixture_discard_caches_v1"]

        def verify(names, fixtures=False):
            table = "".join(f" {i}: 001000 100 FUNC GLOBAL DEFAULT 12 {name}\n"
                            for i, name in enumerate(names, 1))
            with patch.object(delivery.subprocess, "check_output", side_effect=[elf_header("AArch64"), "", table]):
                return delivery.inspect_elf(pathlib.Path("libasterion_accel.so"), "arm64-v8a",
                                            "fixture-readelf", fixtures=fixtures)

        self.assertEqual(verify([dispatch]), [])
        self.assertEqual(verify([dispatch] + probes, fixtures=True), [])
        with self.assertRaisesRegex(ValueError, dispatch):
            verify([])
        for probe in probes:
            with self.subTest(probe=probe), self.assertRaisesRegex(ValueError, "qualification"):
                verify([dispatch, probe])
            with self.subTest(missing=probe), self.assertRaisesRegex(ValueError, "qualification"):
                verify([dispatch] + [n for n in probes if n != probe], fixtures=True)

    def test_platform_selection_preserves_wp09_contract_and_explicit_override(self):
        # Selection only: no SDK installed, no jar used as a compiler input.
        root = pathlib.Path("/host/example-sdk")
        explicit = root / "platforms/android-37.0/android.jar"
        platform35 = root / "platforms/android-35/android.jar"
        for key in ("ANDROID_HOME", "ANDROID_SDK_ROOT"):
            self.assertEqual(native.wp09_platform_path({key: str(root)}), platform35)
        self.assertEqual(native.wp09_platform_path(
            {"ANDROID_HOME": str(root), "ANDROID_JAR": str(explicit)}), explicit)
        self.assertEqual(native.wp09_platform_path(
            {"HOME": str(root)}, phone=True), root / "asterion-probe-sdk/android.jar")
        self.assertEqual(native.wp09_platform_path(
            {"ANDROID_JAR": str(explicit)}, phone=True), explicit)

    def test_wp09_never_falls_through_to_another_platform_or_empty_archive(self):
        with tempfile.TemporaryDirectory() as work:
            root = pathlib.Path(work)
            explicit = root / "platforms/android-37.0/android.jar"
            explicit.parent.mkdir(parents=True)
            with zipfile.ZipFile(explicit, "w") as archive:
                archive.writestr("not-a-platform", b"unrelated jar")
            with self.assertRaisesRegex(ValueError, "android-35.*ANDROID_JAR"):
                native.wp09_java_platform({"ANDROID_HOME": work})
            with self.assertRaisesRegex(ValueError, "Android platform"):
                native.wp09_java_platform({"ANDROID_JAR": str(explicit)})
            explicit.write_bytes(b"")
            with self.assertRaisesRegex(ValueError, "Android platform"):
                native.wp09_java_platform({"ANDROID_JAR": str(explicit)})
            with self.assertRaisesRegex(ValueError, "ANDROID_JAR"):
                native.wp09_java_platform({})

    @staticmethod
    def inert_platform_jar(jar):
        jar.parent.mkdir(parents=True, exist_ok=True)
        with zipfile.ZipFile(jar, "w") as archive:
            for name in ("android/app/Activity.class", "android/view/View.class", "android/os/Build.class"):
                # Header markers only. Nobody compiles or loads this fixture.
                archive.writestr(name, bytes.fromhex("cafebabe") + bytes(32))

    def test_wp09_default_sdk_rejects_stale_package_revision_before_the_first_build(self):
        with tempfile.TemporaryDirectory() as work:
            root = pathlib.Path(work)
            jar = root / "sdk/platforms/android-35/android.jar"
            self.inert_platform_jar(jar)
            jar.with_name("source.properties").write_text(
                "Pkg.Revision=2\nAndroidVersion.ApiLevel=34\n", encoding="ascii")
            readelf = root / "ndk/toolchains/llvm/prebuilt/linux-x86_64/bin/llvm-readelf"
            readelf.parent.mkdir(parents=True)
            readelf.touch()
            # Synthetic environment. Absolutely no real tool starts, and the
            # test does not grant a license or install an SDK.
            settings = {"ANDROID_HOME": str(root / "sdk"), "ANDROID_NDK_HOME": str(root / "ndk"),
                        "ASTERION_QAIRT_LOCAL_LICENSE_ACK": "1"}
            with (patch.dict(os.environ, settings, clear=True),
                  patch("platform.system", return_value="Linux"),
                  patch.object(native.shutil, "which", side_effect=lambda command: command),
                  patch.object(native, "require_wp09_release8_jdk"),
                  patch.object(native, "verify_foundation", return_value={}),
                  patch.object(native, "source_inventory", return_value=[]),
                  patch.object(native, "run", side_effect=AssertionError("unexpected first build")) as run):
                with self.assertRaisesRegex(ValueError, "API 34.*revision 2.*API 35"):
                    native.build(root / "never-created", ["arm64-v8a"], offline=True)
                run.assert_not_called()
                self.assertFalse((root / "never-created").exists())
                # A matching implicit descriptor still proceeds to the same
                # offline boundary, intercepted before executing Bash.
                jar.with_name("source.properties").write_text(
                    "Pkg.Revision=2\nAndroidVersion.ApiLevel=35\n", encoding="ascii")
                with self.assertRaisesRegex(AssertionError, "unexpected first build"):
                    native.build(root / "never-created", ["arm64-v8a"], offline=True)
                first_command, first_env = run.call_args.args
                self.assertEqual(first_command[0], "bash")
                self.assertEqual(first_env["CARGO_NET_OFFLINE"], "true")
                self.assertEqual(first_env["RUSTUP_AUTO_INSTALL"], "0")
                self.assertEqual(first_env["ANDROID_JAR"], jar.resolve().as_posix())
                self.assertFalse((root / "never-created").exists())

    def test_implicit_platform_requires_canonical_installed_metadata_but_explicit_override_is_preserved(self):
        with tempfile.TemporaryDirectory() as work:
            root = pathlib.Path(work)
            jar = root / "platforms/android-35/android.jar"
            self.inert_platform_jar(jar)
            properties = jar.with_name("source.properties")
            implied = {"ANDROID_SDK_ROOT": work}
            with self.assertRaisesRegex(ValueError, "source.properties"):
                native.wp09_java_platform(implied)
            cases = (
                ("AndroidVersion.ApiLevel=35\n", "Pkg.Revision"),
                ("AndroidVersion.ApiLevel=35\nPkg.Revision=0\n", "Pkg.Revision"),
                ("AndroidVersion.ApiLevel=35\nPkg.Revision=2\nPkg.Revision=3\n", "duplicate.*Pkg.Revision"),
                ("AndroidVersion.ApiLevel=35\nAndroidVersion.ApiLevel=34\nPkg.Revision=2\n", "duplicate.*ApiLevel"),
                ("AndroidVersion.ApiLevel=35\nAndroidVersion.CodeName=Preview\nPkg.Revision=2\n", "preview"),
            )
            for text, reason in cases:
                with self.subTest(text=text):
                    properties.write_text(text, encoding="ascii")
                    with self.assertRaisesRegex(ValueError, reason):
                        native.wp09_java_platform(implied)
            properties.write_text(
                "# Installed platform fixture\nAndroidVersion.ApiLevel=35\nPkg.Revision=2\n", encoding="ascii")
            path, digest = native.wp09_java_platform(implied)
            self.assertEqual((path, digest), (jar.resolve(), delivery.sha(jar)))
            properties.unlink()
            self.assertEqual(native.wp09_java_platform({"ANDROID_JAR": str(jar)}), (path, digest))
            if os.name != "nt":
                # A correctly declared directory is still not the selected
                # platform if its android.jar points into a different cache.
                other = root / "different-platform/android.jar"
                self.inert_platform_jar(other)
                jar.unlink()
                jar.symlink_to(other)
                properties.write_text("Pkg.Revision=2\nAndroidVersion.ApiLevel=35\n", encoding="ascii")
                with self.assertRaisesRegex(ValueError, "resolves outside"):
                    native.wp09_java_platform(implied)
                self.assertEqual(native.wp09_java_platform({"ANDROID_JAR": str(jar)})[0], other.resolve())
            probe = root / "asterion-probe-sdk/android.jar"
            self.inert_platform_jar(probe)
            self.assertEqual(native.wp09_java_platform({"HOME": work}, phone=True)[0], probe.resolve())

    def test_wp09_build_refuses_a_selected_compiler_without_java8_signatures(self):
        # Preflight only: scratch paths stand in for coexisting installed
        # tools. Do not run any compiler, SDK, or licensed build in this test.
        with tempfile.TemporaryDirectory() as work:
            root = pathlib.Path(work)
            javac = root / "host-tools/bin/javac"
            jar = root / "jdk/bin/jar"
            for tool in (javac, jar):
                tool.parent.mkdir(parents=True, exist_ok=True)
                tool.write_text("test selection only; not an executable")
            tools = {"javac": str(javac), "jar": str(jar), "cargo": "cargo", "rustc": "rustc"}
            with (patch.dict(os.environ, {}, clear=True),
                  patch.object(native.shutil, "which", side_effect=tools.get),
                  patch.object(native, "verify_foundation", return_value={}),
                  patch.object(native, "source_inventory", return_value=[]),
                  patch.object(native, "run", side_effect=AssertionError("unexpected build"))):
                with self.assertRaisesRegex(ValueError, "Java 8 API signatures.*PATH"):
                    native.build(root / "output", ["arm64-v8a"])
                self.assertFalse((root / "output").exists())

    def test_wp09_preflight_checks_the_resolved_jdks_release_signatures(self):
        with tempfile.TemporaryDirectory() as work:
            jdk = pathlib.Path(work) / "approved JDK"
            javac, jar = jdk / "bin/javac", jdk / "bin/jar"
            javac.parent.mkdir(parents=True)
            for path in (javac, jar):
                path.write_bytes(b"fixture path; never executed")
            symbols = jdk / "lib/ct.sym"
            symbols.parent.mkdir()
            tools = {"javac": str(javac), "jar": str(jar)}
            with patch.object(native.shutil, "which", side_effect=tools.get):
                for release, symbol in (
                        ("B", bytes.fromhex("cafebabe") + bytes(32)),
                        ("8", bytes.fromhex("cafebabe")),
                        ("8", b"unrelated signature content padded out"),
                        ("879A", bytes.fromhex("cafebabe") + bytes(32))):
                    with self.subTest(release=release, size=len(symbol)):
                        with zipfile.ZipFile(symbols, "w") as archive:
                            archive.writestr(release + "/java.base/java/lang/Object.sig", symbol)
                        if release == "879A":
                            native.require_wp09_release8_jdk()
                        else:
                            with self.assertRaisesRegex(ValueError, "Java 8 API signatures"):
                                native.require_wp09_release8_jdk()

    def test_phone_profile_keeps_its_own_toolchain_selection_and_license_gate(self):
        with tempfile.TemporaryDirectory() as work:
            root = pathlib.Path(work)
            with (patch.dict(os.environ, {"ASTERION_ANDROID_HOST": "phone", "PREFIX": work}, clear=True),
                  patch("platform.system", return_value="Linux"),
                  patch.object(native.shutil, "which", side_effect=lambda command: command),
                  patch.object(native, "verify_foundation", return_value={}),
                  patch.object(native, "source_inventory", return_value=[]),
                  patch.object(native, "require_wp09_release8_jdk", side_effect=AssertionError("NDK gate")),
                  patch.object(native, "run", side_effect=AssertionError("unexpected build"))):
                with self.assertRaisesRegex(ValueError, "requires acknowledgment"):
                    native.build(root / "output", ["arm64-v8a"])
                self.assertFalse((root / "output").exists())

    def test_windows_uses_installed_ndk_tag_and_preserves_license_gate(self):
        with tempfile.TemporaryDirectory() as scratch:
            root = pathlib.Path(scratch)
            ndk = root / "Installed NDK"
            binary_dir = ndk / "toolchains/llvm/prebuilt/windows-x86_64/bin"
            binary_dir.mkdir(parents=True)
            (binary_dir / "llvm-readelf.exe").touch()
            captured = []

            def stop_before_running(args, env):
                captured.append((args, env))
                raise FirstBuildStep()

            with (
                patch.object(native.os, "uname", side_effect=AttributeError("Windows has no uname")),
                patch("platform.system", return_value="Windows"),
                patch("platform.machine", return_value="AMD64"),
                patch.object(native.shutil, "which", side_effect=lambda command: command),
                patch.object(native, "verify_foundation", return_value={}),
                patch.object(native, "source_inventory", return_value=[]),
                patch.object(native, "require_wp09_release8_jdk"),
                patch.object(native, "wp09_java_platform",
                             return_value=(root / "intercepted classpath", "a" * 64)),
                patch.object(native, "run", side_effect=stop_before_running),
                patch.dict(os.environ, {"ANDROID_NDK_HOME": str(ndk)}, clear=True),
            ):
                with self.assertRaisesRegex(ValueError, "requires acknowledgment"):
                    native.build(root / "output", ["arm64-v8a"])
                self.assertEqual(captured, [])
                # Fixture flag only. The runner is intercepted before any SDK use.
                os.environ["ASTERION_QAIRT_LOCAL_LICENSE_ACK"] = "1"
                with self.assertRaises(FirstBuildStep):
                    native.build(root / "output", ["arm64-v8a"])
                args, env = captured[0]
                self.assertEqual(env["ANDROID_NDK_HOST"], "windows-x86_64")
                self.assertEqual(env["ANDROID_JAR"], (root / "intercepted classpath").as_posix())
                self.assertEqual(args[0], "bash")
                self.assertEqual(args[-1], "arm64-v8a")
                self.assertFalse((root / "output").exists())

    def test_windows_cargo_uses_native_ndk_wrappers_without_packaging(self):
        with tempfile.TemporaryDirectory() as scratch:
            root = pathlib.Path(scratch)
            ndk = root / "Installed NDK"
            binary_dir = ndk / "toolchains/llvm/prebuilt/windows-fixture/bin"
            binary_dir.mkdir(parents=True)
            (binary_dir / "llvm-readelf.exe").touch()
            captured = []

            def stop_before_running(args, env):
                if args[0] == "bash":
                    dest = pathlib.Path(args[2])
                    dest.mkdir()
                    with zipfile.ZipFile(dest / "asterion-runtime.aar", "w") as archive:
                        archive.writestr("assets/asterion/native-build-receipt.json", "{}")
                else:
                    captured.append((args, env))
                    raise FirstBuildStep()

            with (
                patch("platform.system", return_value="Windows"),
                patch.object(native.shutil, "which", side_effect=lambda command: command),
                patch.object(native, "verify_foundation", return_value={}),
                patch.object(native, "source_inventory", return_value=[]),
                patch.object(native, "require_wp09_release8_jdk"),
                patch.object(native, "wp09_java_platform",
                             return_value=(root / "intercepted classpath", "a" * 64)),
                patch.object(native, "run", side_effect=stop_before_running),
                patch.dict(os.environ, {
                    "ANDROID_NDK_HOME": str(ndk),
                    "ANDROID_NDK_HOST": "windows-fixture",
                    "ASTERION_QAIRT_LOCAL_LICENSE_ACK": "1",
                }, clear=True),
            ):
                with self.assertRaises(FirstBuildStep):
                    native.build(root / "output", ["arm64-v8a"])
                args, env = captured[0]
                self.assertEqual(args[0], "cargo")
                self.assertEqual(env["CC_aarch64_linux_android"], str(binary_dir / "aarch64-linux-android29-clang.cmd"))
                self.assertEqual(env["CXX_aarch64_linux_android"], str(binary_dir / "aarch64-linux-android29-clang++.cmd"))
                self.assertEqual(env["AR_aarch64_linux_android"], str(binary_dir / "llvm-ar.exe"))
                self.assertEqual(env["CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER"], env["CC_aarch64_linux_android"])
                self.assertFalse((root / "output").exists())
