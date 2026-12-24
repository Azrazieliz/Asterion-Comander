"""Exercise child process inputs only. No SDK, shell, license, or build step."""
from pathlib import Path, PureWindowsPath
import sys
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))
import build_control_native as native


class CargoStagingTest(unittest.TestCase):
    def test_explicit_offline_cli_reaches_the_builder_without_defaulting_ndk_to_offline(self):
        for flags in ([], ["--offline"]):
            with patch.object(native, "build", return_value={}) as build, patch("builtins.print"):
                native.main(["out", "--abis", "arm64-v8a", "x86_64", *flags])
            build.assert_called_once_with(Path("out"), ["arm64-v8a", "x86_64"],
                                          offline=bool(flags))

    def test_ambient_output_roots_never_share_compiled_work_across_locks(self):
        inherited = {
            "CARGO_HOME": "existing-cache",
            "CARGO_TARGET_DIR": "shared-target",
            "CARGO_BUILD_TARGET_DIR": "other-target",
            "CARGO_BUILD_BUILD_DIR": "shared-intermediates",
            "ASTERION_EXPECTED_SOURCE_REVISION": "host-revision",
        }
        for stage in (Path("private stage"), PureWindowsPath("C:/private stage")):
            with self.subTest(stage=stage):
                original = inherited.copy()
                aar, control = native.cargo_stage_environments(inherited, stage)
                self.assertEqual(inherited, original)
                self.assertEqual(aar["ASTERION_EXPECTED_SOURCE_REVISION"], "")
                self.assertEqual(control["ASTERION_EXPECTED_SOURCE_REVISION"], "host-revision")
                for child, target in ((aar, (stage / "wp09-target").as_posix()),
                                      (control, str(stage / "cargo-target"))):
                    self.assertEqual(child["CARGO_HOME"], "existing-cache")
                    for key in ("CARGO_TARGET_DIR", "CARGO_BUILD_TARGET_DIR", "CARGO_BUILD_BUILD_DIR"):
                        self.assertEqual(child[key], target)

    def test_low_memory_release_is_process_local_and_staged(self):
        settings = {"CARGO_BUILD_JOBS": "6", "CARGO_PROFILE_RELEASE_LTO": "thin",
                    "TEMP": "original-temp", "TMP": "original-tmp", "TMPDIR": "original-tmpdir"}
        original = settings.copy()
        stage = PureWindowsPath("D:/native build")
        aar, control = native.cargo_stage_environments(settings, stage, low_memory=True)
        for child in (aar, control):
            self.assertEqual({k: child[k] for k in native.LOW_MEMORY_RELEASE}, native.LOW_MEMORY_RELEASE)
            for key in ("TEMP", "TMP", "TMPDIR"):
                self.assertEqual(child[key], (stage / "compiler-temp").as_posix())
            self.assertIn("--release", self.command(child))
        self.assertEqual(settings, original)
        default, _ = native.cargo_stage_environments(settings, stage)
        self.assertEqual(default["CARGO_BUILD_JOBS"], "6")
        self.assertEqual(default["TEMP"], "original-temp")
        with patch.object(native, "build", return_value={}) as build, patch("builtins.print"):
            native.main(["out", "--low-memory"])
        build.assert_called_once_with(Path("out"), ["arm64-v8a"], offline=False, low_memory=True)

    def test_explicit_and_inherited_offline_modes_apply_to_both_builds(self):
        for requested, phone, prior in ((True, False, "false"), (False, True, "false"),
                                        (False, False, "true")):
            with self.subTest(requested=requested, phone=phone, inherited=prior):
                original = {"CARGO_NET_OFFLINE": prior, "RUSTUP_AUTO_INSTALL": "1",
                            "CARGO_REGISTRY_TOKEN": "fixture",
                            "CARGO_REGISTRIES_LOCAL_TOKEN": "fixture"}
                parent = original.copy()
                aar, control = native.cargo_stage_environments(
                    parent, Path("stage"), offline=requested, phone=phone)
                for child in (aar, control):
                    self.assertEqual(child["CARGO_NET_OFFLINE"], "true")
                    self.assertEqual(child["RUSTUP_AUTO_INSTALL"], "0")
                    self.assertNotIn("CARGO_REGISTRY_TOKEN", child)
                    self.assertNotIn("CARGO_REGISTRIES_LOCAL_TOKEN", child)
                self.assertEqual(original, parent)
                self.assertIn("--offline", self.command(control))

    def test_online_ndk_remains_available_without_rewriting_cargo_settings(self):
        for settings in ({}, {"CARGO_NET_OFFLINE": "false", "RUSTUP_AUTO_INSTALL": "0"}):
            aar, control = native.cargo_stage_environments(settings, Path("stage"))
            for child in (aar, control):
                for key in ("CARGO_NET_OFFLINE", "RUSTUP_AUTO_INSTALL"):
                    self.assertEqual(child.get(key), settings.get(key))
            self.assertNotIn("--offline", self.command(control))

    def command(self, control):
        triple = "aarch64-linux-android"
        with patch.object(native.subprocess, "run") as intercepted:
            native.run(native.control_build_command(triple, control), control)
        intercepted.assert_called_once()
        args, kwargs = intercepted.call_args
        self.assertEqual(kwargs["env"], control)
        self.assertTrue(kwargs["check"])
        self.assertEqual(args[0][:2], ["cargo", "build"])
        self.assertIn("--locked", args[0])
        self.assertEqual(args[0][args[0].index("--target") + 1], triple)
        self.assertEqual(Path(args[0][args[0].index("--manifest-path") + 1]),
                         native.ROOT / "native/control-intelligence/Cargo.toml")
        return args[0]
