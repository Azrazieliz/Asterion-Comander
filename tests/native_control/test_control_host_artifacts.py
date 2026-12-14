"""Inert host fixtures: artifact integrity and JNI loader selection, not Control cognition."""
import pathlib
import shutil
import subprocess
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

    @unittest.skipUnless(sys.platform.startswith("linux") and shutil.which("gcc") and shutil.which("javac") and shutil.which("java"),
                         "Requires installed Linux host C compiler and JDK")
    def test_actual_jvm_selects_staged_library_not_decoy(self):
        javac = pathlib.Path(shutil.which("javac")).resolve()
        java_home = javac.parent.parent
        if not (java_home / "include/jni.h").is_file():
            self.skipTest("Installed JDK JNI headers unavailable")
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            source = root / "LoaderProbe.java"
            source.write_text('public final class LoaderProbe { static { System.loadLibrary("control_intelligence"); } '
                              'private static native int value(); public static void main(String[] args) { '
                              'System.out.println(value()); } }', encoding="utf-8")
            subprocess.run([str(javac), "--release", "17", "-encoding", "UTF-8", "-d", str(root), str(source)],
                           check=True, timeout=30, capture_output=True)
            native = root / "probe.c"
            native.write_text('#include <jni.h>\nJNIEXPORT jint JNICALL Java_LoaderProbe_value(JNIEnv *env, jclass type) { return MARKER; }\n',
                              encoding="utf-8")
            selected = root / "renamed-input.so"
            decoy = root / host_library_name()
            for path, marker in ((selected, 17), (decoy, 99)):
                subprocess.run(["gcc", "-shared", "-fPIC", "-I" + str(java_home / "include"),
                                "-I" + str(java_home / "include/linux"), "-DMARKER=" + str(marker),
                                "-o", str(path), str(native)], check=True, timeout=30, capture_output=True)
            def run_loader(directory):
                result = subprocess.run([str(java_home / "bin/java"), "--enable-native-access=ALL-UNNAMED",
                                         "-Djava.library.path=" + str(directory), "-cp", str(root), "LoaderProbe"],
                                        check=True, timeout=30, capture_output=True, text=True)
                return result.stdout.strip()
            # Old directory-only loading ignores the selected filename.
            self.assertEqual(run_loader(root), "99")
            isolated = root / "isolated"
            isolated.mkdir()
            staged = stage_artifact(selected, isolated / host_library_name())
            self.assertEqual(run_loader(isolated), "17")
            self.assertTrue(staged.unchanged())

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
