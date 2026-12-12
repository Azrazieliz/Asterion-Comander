"""Isolated fixture tests. No compiler, Android SDK or licensed dependency is used."""
import contextlib
import io
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))
import check_control_android_cargo as check


class AndroidCargoMetadataTest(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        self.root = Path(scratch.name)
        self.drivers = ["shared/asterion-files/native", "native/control-intelligence"]
        for driver in self.drivers:
            path = self.root / driver
            path.mkdir(parents=True)
            (path / "Cargo.toml").write_text("manifest " + driver)
            (path / "Cargo.lock").write_text("lock " + driver)
        self.calls = []

    def metadata(self, args, **kwargs):
        self.assertEqual(args[1], "metadata")
        self.assertIn("--frozen", args)
        self.assertNotIn("--no-deps", args)
        self.assertEqual(kwargs["env"]["CARGO_NET_OFFLINE"], "true")
        self.assertEqual(kwargs["env"]["RUSTUP_AUTO_INSTALL"], "0")
        path = Path(args[args.index("--manifest-path") + 1])
        target = args[args.index("--filter-platform") + 1]
        self.calls.append((path.parent.relative_to(self.root).as_posix(), target))
        value = {"version": 1, "resolve": {"root": "local", "nodes": [{"id": "local"}]},
                 "packages": [{"id": "local", "manifest_path": str(path)}]}
        return subprocess.CompletedProcess(args, 0, stdout=json.dumps(value), stderr="")

    def invoke(self, runner, *args):
        output = io.StringIO()
        with patch.object(check, "ROOT", self.root), patch.object(
                check.subprocess, "run", side_effect=runner), contextlib.redirect_stdout(output):
            status = check.main(list(args))
        return status, json.loads(output.getvalue())

    def test_control_success_cannot_mask_unresolved_aar_lock(self):
        def partial(args, **kwargs):
            result = self.metadata(args, **kwargs)
            if self.calls[-1][0] == self.drivers[0]:
                result.returncode = 101
                result.stderr = "error: no matching package named `minifb` found\nprivate machine path"
            return result
        status, report = self.invoke(partial, "--abis", "arm64-v8a", "x86_64")
        self.assertNotEqual(status, 0)
        self.assertFalse(report["allMetadataResolved"])
        self.assertCountEqual(self.calls, [(driver, target) for driver in self.drivers
                                        for target in ("aarch64-linux-android", "x86_64-linux-android")])
        self.assertEqual([x.get("package") for x in report["results"] if not x["resolved"]],
                         ["minifb", "minifb"])
        self.assertEqual(sum(r["resolved"] for r in report["results"]), 2)
        self.assertNotIn("private machine path", json.dumps(report))

    def test_two_roots_resolve_without_implying_a_build(self):
        status, report = self.invoke(self.metadata)
        self.assertEqual(status, 0)
        self.assertTrue(report["allMetadataResolved"])
        self.assertFalse(report["nativeCompiled"])
        self.assertFalse(report["apkBuilt"])
        self.assertEqual(len({x["lockSha256"] for x in report["results"]}), 2)
        self.assertEqual([x["nodeCount"] for x in report["results"]], [1, 1])

    def test_wrong_manifest_or_absent_graph_is_not_success(self):
        def wrong(args, **kwargs):
            result = self.metadata(args, **kwargs)
            data = json.loads(result.stdout)
            if len(self.calls) == 1:
                data["packages"][0]["manifest_path"] = str(self.root / "other/Cargo.toml")
            else:
                data["resolve"] = None
            result.stdout = json.dumps(data)
            return result
        status, report = self.invoke(wrong)
        self.assertNotEqual(status, 0)
        self.assertFalse(any(x["resolved"] for x in report["results"]))

    def test_changed_lock_invalidates_the_combined_receipt(self):
        def changed(args, **kwargs):
            result = self.metadata(args, **kwargs)
            if len(self.calls) == 2:
                (self.root / self.drivers[0] / "Cargo.lock").write_text("changed")
            return result
        status, report = self.invoke(changed)
        self.assertNotEqual(status, 0)
        self.assertFalse(report["allMetadataResolved"])
        self.assertFalse(report["inputsUnchanged"])
        self.assertTrue(all(x["reason"] == "cargo-inputs-changed" and not x["resolved"]
                            for x in report["results"]))

    def test_unavailable_cargo_is_not_a_resolver_claim(self):
        status, report = self.invoke(FileNotFoundError("private compiler path"))
        self.assertNotEqual(status, 0)
        self.assertEqual([x.get("reason") for x in report["results"]], ["cargo-unavailable"] * 2)
        self.assertNotIn("private compiler path", json.dumps(report))

    def test_missing_aar_lock_never_generates_a_replacement(self):
        lock = self.root / self.drivers[0] / "Cargo.lock"
        lock.rename(lock.with_suffix(".missing"))
        status, report = self.invoke(self.metadata)
        self.assertNotEqual(status, 0)
        self.assertFalse(lock.exists())
        self.assertEqual(self.calls, [(self.drivers[1], "aarch64-linux-android")])
        self.assertIn("missing-cargo-input", [x.get("reason") for x in report["results"]])
