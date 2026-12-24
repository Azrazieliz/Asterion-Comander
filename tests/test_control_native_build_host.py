import os
import pathlib
import sys
import tempfile
import unittest
import zipfile
from unittest.mock import patch

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "scripts"))
import build_control_native as native
import control_native_delivery as delivery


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

    def test_delivery_requires_callable_authenticated_continuation(self):
        # A normal invocation can work while restoring a retained native task
        # fails at the separate JNI entry point. Exercise the actual parser,
        # using only inert llvm-readelf output, never a package or SDK.
        required = "Java_com_asterion_control_NativeControlKernel_invokeAuthenticatedContinuation"
        previous = [
            "Java_com_asterion_control_NativeControlKernel_invoke",
            "ast_abi_version",
            "Java_org_asterion_runtime_NativePackage_open0",
            "Java_org_asterion_runtime_NativePackage_request0",
            "Java_org_asterion_runtime_NativeAcceleration_initialize0",
            "Java_com_asterion_control_ElysiumCharacter_renderSelected",
            "Java_com_asterion_control_ElysiumCharacter_cancel",
        ]
        symbols = "".join(f" {i}: 00000100 100 FUNC GLOBAL DEFAULT 12 {name}\n"
                          for i, name in enumerate(previous, 1))

        def verify(extra):
            with patch.object(delivery.subprocess, "check_output",
                              side_effect=["  Machine: AArch64", "", symbols + extra]):
                return delivery.inspect_elf(pathlib.Path("libcontrol_intelligence.so"),
                                            "arm64-v8a", "fixture-readelf")

        for row in ("", "FUNC GLOBAL DEFAULT UND", "OBJECT GLOBAL DEFAULT 12",
                    "FUNC LOCAL DEFAULT 12", "FUNC GLOBAL HIDDEN 12"):
            with self.subTest(row=row), self.assertRaisesRegex(ValueError, required):
                verify(f" 8: 00000100 100 {row} {required}" if row else "")
        self.assertEqual(verify(f" 8: 00000100 100 FUNC GLOBAL DEFAULT 12 {required}"), [])

    def test_android_delivery_requires_both_elysium_jni_exports(self):
        language_runtime = [
            "Java_com_asterion_control_NativeControlKernel_invoke",
            "Java_com_asterion_control_NativeControlKernel_invokeAuthenticatedContinuation",
            "ast_abi_version",
            "Java_org_asterion_runtime_NativePackage_open0",
            "Java_org_asterion_runtime_NativePackage_request0",
            "Java_org_asterion_runtime_NativeAcceleration_initialize0",
        ]
        render = "Java_com_asterion_control_ElysiumCharacter_renderSelected"
        cancel = "Java_com_asterion_control_ElysiumCharacter_cancel"
        library = pathlib.Path("libcontrol_intelligence.so")

        def verify(rows):
            names = [
                f" {i}: 0000000000000100 100 FUNC GLOBAL DEFAULT {section} {name}"
                for i, (name, section) in enumerate(rows)
            ]
            with patch.object(delivery.subprocess, "check_output",
                              side_effect=["  Machine: AArch64", "", "\n".join(names)]):
                return delivery.inspect_elf(library, "arm64-v8a", "fixture-readelf")

        previous = [(symbol, 12) for symbol in language_runtime]
        with self.assertRaisesRegex(ValueError, render):
            verify(previous + [(cancel, 12)])
        with self.assertRaisesRegex(ValueError, cancel):
            verify(previous + [(render, 12), (cancel, "UND")])
        self.assertEqual(verify(previous + [(render, 12), (cancel, 12)]), [])

    def test_windows_host_linker_uses_msvc_not_shell_path(self):
        with tempfile.TemporaryDirectory() as scratch:
            root = pathlib.Path(scratch)
            msvc = root / "MSVC"
            actual = msvc / "bin/Hostx64/x64/link.exe"
            actual.parent.mkdir(parents=True)
            actual.touch()
            env = {"VCToolsInstallDir": str(msvc), "MSYS2_ENV_CONV_EXCL": "ANDROID_NDK_HOME"}
            with patch.object(native.shutil, "which", return_value="/usr/bin/link"):
                native.bind_windows_rust_host_linker(env, "AMD64")
            key = "CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER"
            self.assertEqual(env[key], actual.resolve().as_posix())
            self.assertEqual(env["MSYS2_ENV_CONV_EXCL"], f"ANDROID_NDK_HOME;{key}")
            native.bind_windows_rust_host_linker(env, "AMD64")
            self.assertEqual(env["MSYS2_ENV_CONV_EXCL"], f"ANDROID_NDK_HOME;{key}")
            with self.assertRaisesRegex(ValueError, "MSVC host linker"):
                native.bind_windows_rust_host_linker({key: "/usr/bin/link"}, "AMD64")
            with self.assertRaisesRegex(ValueError, "MSVC host linker"):
                native.bind_windows_rust_host_linker({}, "AMD64")
            arm = msvc / "bin/Hostarm64/arm64/link.exe"
            arm.parent.mkdir(parents=True)
            arm.touch()
            arm_env = {"VCToolsInstallDir": str(msvc), "MSYS2_ENV_CONV_EXCL": "*"}
            native.bind_windows_rust_host_linker(arm_env, "ARM64")
            self.assertEqual(arm_env["CARGO_TARGET_AARCH64_PC_WINDOWS_MSVC_LINKER"], arm.resolve().as_posix())
            self.assertEqual(arm_env["MSYS2_ENV_CONV_EXCL"], "*")

    def test_windows_uses_installed_ndk_tag_and_preserves_license_gate(self):
        with tempfile.TemporaryDirectory() as scratch:
            root = pathlib.Path(scratch)
            ndk = root / "Installed NDK"
            binary_dir = ndk / "toolchains/llvm/prebuilt/windows-x86_64/bin"
            binary_dir.mkdir(parents=True)
            (binary_dir / "llvm-readelf.exe").touch()
            msvc = root / "MSVC"
            linker = msvc / "bin/Hostx64/x64/link.exe"
            linker.parent.mkdir(parents=True)
            linker.touch()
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
                patch.object(native, "run", side_effect=stop_before_running),
                patch.dict(os.environ, {"ANDROID_NDK_HOME": str(ndk), "VCToolsInstallDir": str(msvc)}, clear=True),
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
                self.assertEqual(env["CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER"], linker.resolve().as_posix())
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
            msvc = root / "MSVC"
            linker = msvc / "bin/Hostx64/x64/link.exe"
            linker.parent.mkdir(parents=True)
            linker.touch()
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
                patch("platform.machine", return_value="AMD64"),
                patch.object(native.shutil, "which", side_effect=lambda command: command),
                patch.object(native, "verify_foundation", return_value={}),
                patch.object(native, "source_inventory", return_value=[]),
                patch.object(native, "run", side_effect=stop_before_running),
                patch.dict(os.environ, {
                    "ANDROID_NDK_HOME": str(ndk),
                    "ANDROID_NDK_HOST": "windows-fixture",
                    "VCToolsInstallDir": str(msvc),
                    "ASTERION_QAIRT_LOCAL_LICENSE_ACK": "1",
                }, clear=True),
            ):
                with self.assertRaises(FirstBuildStep):
                    native.build(root / "output", ["arm64-v8a"])
                args, env = captured[0]
                self.assertEqual(args[0], "cargo")
                self.assertEqual(env["CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER"], linker.resolve().as_posix())
                self.assertEqual(env["CC_aarch64_linux_android"], str(binary_dir / "aarch64-linux-android29-clang.cmd"))
                self.assertEqual(env["CXX_aarch64_linux_android"], str(binary_dir / "aarch64-linux-android29-clang++.cmd"))
                self.assertEqual(env["AR_aarch64_linux_android"], str(binary_dir / "llvm-ar.exe"))
                self.assertEqual(env["CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER"], env["CC_aarch64_linux_android"])
                self.assertFalse((root / "output").exists())
