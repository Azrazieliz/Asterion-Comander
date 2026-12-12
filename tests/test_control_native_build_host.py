import os
import pathlib
import sys
import tempfile
import unittest
import zipfile
from unittest.mock import patch

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "scripts"))
import build_control_native as native


class FirstBuildStep(Exception):
    pass


class NativeBuildHostTest(unittest.TestCase):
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
