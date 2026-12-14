"""Inert byte fixtures: these tests prove staging integrity, not JNI loading."""
import pathlib
import sys
import tempfile
import unittest
from unittest.mock import patch

ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts"))
from control_host_artifacts import host_library_name, stage_artifact


class HostArtifactTest(unittest.TestCase):
    def test_platform_names(self):
        self.assertEqual(host_library_name("linux"), "libcontrol_intelligence.so")
        self.assertEqual(host_library_name("darwin"), "libcontrol_intelligence.dylib")
        self.assertEqual(host_library_name("win32"), "control_intelligence.dll")
        with self.assertRaises(ValueError):
            host_library_name("unknown")

    def test_selects_exact_artifact_not_same_directory_decoy(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            original = root / "renamed-input"
            original.write_bytes(b"selected bytes")
            (root / host_library_name()).write_bytes(b"unselected bytes")
            isolated = root / "isolated"
            isolated.mkdir()
            staged = stage_artifact(original, isolated / host_library_name())
            self.assertEqual(staged.staged.read_bytes(), b"selected bytes")
            self.assertTrue(staged.unchanged())
            self.assertEqual(list(isolated.iterdir()), [staged.staged])
            original.write_bytes(b"changed")
            self.assertFalse(staged.unchanged())

    def test_rejects_replacement_and_detects_staged_mutation(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            original, destination = root / "original.jar", root / "selected.jar"
            original.write_bytes(b"jar fixture")
            staged = stage_artifact(original, destination)
            with self.assertRaises(FileExistsError):
                stage_artifact(original, destination)
            destination.write_bytes(b"unexpected bytes")
            self.assertFalse(staged.unchanged())
            destination.unlink()
            self.assertFalse(staged.unchanged())

    def test_copy_time_source_change_refused(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            original, destination = root / "original", root / "selected"
            original.write_bytes(b"initial")
            def changing_copy(incoming, outgoing):
                outgoing.write(incoming.read())
                original.write_bytes(b"changed during copy")
            with patch("control_host_artifacts.shutil.copyfileobj", changing_copy):
                with self.assertRaises(ValueError):
                    stage_artifact(original, destination)


if __name__ == "__main__":
    unittest.main()
