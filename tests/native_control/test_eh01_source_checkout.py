"""Disposable Git repositories only: prove checkout identity, not Rust compilation."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "scripts"))
from verify_control_native_identity import source_identity, verify_committed_checkout


class SourceCheckoutTest(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name).resolve()
        self.git("init", "-q")
        self.git("config", "user.name", "EH01 disposable source fixture")
        self.git("config", "user.email", "source-fixture@example.invalid")
        self.git("config", "commit.gpgsign", "false")
        self.git("config", "core.autocrlf", "false")
        self.native = "native/control-intelligence/"
        self.shared = "shared/asterion-files/native/src/"
        self.write(self.native + "src/lib.rs", "// control fixture\n")
        self.write(self.native + "build.rs", "// build fixture\n")
        self.write(self.native + "Cargo.toml", "# manifest fixture\n")
        self.write(self.native + "Cargo.lock", "# lock fixture\n")
        self.write(self.native + "wp09-integration.json", json.dumps({"upstreamRevision": "fixture", "upstreamTree": "fixture"}))
        for name in ("OWNER_REQUIREMENTS.md", "DESIGN_CLARIFICATIONS.md"):
            self.write("docs/control-native-intelligence/" + name, "fixture only\n")
        self.write(self.shared + "lib.rs", "// embedded fixture\n")
        self.write(".gitignore", "target/\nignored.rs\n")
        self.write("README.md", "fixture\n")
        self.java = "android/app/src/main/java/com/asterion/control/NativeControlKernel.java"
        self.write(self.java, "// inert Java source\n")
        self.git("add", ".")
        self.git("commit", "-qm", "Initial inert fixture")
        self.clean = source_identity(self.root)

    def git(self, *args):
        return subprocess.check_output(["git", *args], cwd=self.root, text=True).strip()

    def write(self, name, content):
        path = self.root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content, encoding="utf-8", newline="\n")
        return path

    def test_hidden_shared_change_refused(self):
        name = self.shared + "lib.rs"
        self.git("update-index", "--assume-unchanged", name)
        self.write(name, "// different shared bytes\n")
        self.assertEqual(self.git("status", "--porcelain"), "")
        with self.assertRaisesRegex(ValueError, "Committed source bytes changed"):
            source_identity(self.root)

    def test_skip_worktree_missing_source_refused(self):
        name = self.shared + "lib.rs"
        self.git("update-index", "--skip-worktree", name)
        (self.root / name).unlink()
        self.assertEqual(self.git("status", "--porcelain"), "")
        with self.assertRaisesRegex(ValueError, "Missing committed source"):
            source_identity(self.root)

    def test_hidden_control_change_refused(self):
        name = self.native + "src/lib.rs"
        self.git("update-index", "--assume-unchanged", name)
        self.write(name, "// different control bytes\n")
        self.assertEqual(self.git("status", "--porcelain"), "")
        with self.assertRaisesRegex(ValueError, "Committed source bytes changed"):
            source_identity(self.root)

    @unittest.skipIf(os.name == "nt", "Symbolic link creation is not uniformly available on Windows hosts")
    def test_same_bytes_symlink_refused(self):
        name = self.shared + "lib.rs"
        self.git("update-index", "--assume-unchanged", name)
        original = self.root / name
        copy = self.root / "target/lib.rs"
        copy.parent.mkdir()
        copy.write_bytes(original.read_bytes())
        original.unlink()
        original.symlink_to(copy)
        with self.assertRaisesRegex(ValueError, "Nonregular or redirected committed source"):
            source_identity(self.root)

    @unittest.skipIf(os.name == "nt", "POSIX executable mode only")
    def test_hidden_mode_change_refused(self):
        name = self.shared + "lib.rs"
        self.git("config", "core.filemode", "false")
        (self.root / name).chmod(0o755)
        self.assertEqual(self.git("status", "--porcelain"), "")
        with self.assertRaisesRegex(ValueError, "Committed source mode changed"):
            source_identity(self.root)

    def test_ignored_native_input_refused(self):
        self.write(self.native + "src/ignored.rs", "// ignored Control source\n")
        self.assertEqual(self.git("status", "--porcelain"), "")
        with self.assertRaisesRegex(ValueError, "Uncommitted file in native source directory"):
            source_identity(self.root)

    def test_ignored_shared_input_refused(self):
        self.write(self.shared + "ignored.rs", "// ignored shared source\n")
        self.assertEqual(self.git("status", "--porcelain"), "")
        with self.assertRaisesRegex(ValueError, "Uncommitted file in native source directory"):
            source_identity(self.root)

    def test_selected_java_bytes_bound_to_commit(self):
        expected = {self.java: hashlib.sha256((self.root / self.java).read_bytes()).hexdigest()}
        receipt = verify_committed_checkout(self.root, self.clean["controlSourceRevision"], [self.java], expected)
        self.assertEqual(receipt["files"], 1)
        self.git("update-index", "--assume-unchanged", self.java)
        self.write(self.java, "// hidden changed Java source\n")
        self.assertEqual(self.git("status", "--porcelain"), "")
        with self.assertRaisesRegex(ValueError, "Committed source bytes changed"):
            verify_committed_checkout(self.root, self.clean["controlSourceRevision"], [self.java], expected)

    def test_selected_java_hash_inventory_must_be_exact(self):
        expected = {self.java: "0" * 64}
        with self.assertRaisesRegex(ValueError, "Selected source hashes"):
            verify_committed_checkout(self.root, self.clean["controlSourceRevision"], [self.java], expected)
        with self.assertRaisesRegex(ValueError, "Selected source hashes"):
            verify_committed_checkout(self.root, self.clean["controlSourceRevision"], [self.java], {})

    def test_generated_target_permitted_and_unrelated_dirty_reported(self):
        self.write(self.native + "target/fixture", "generated\n")
        self.assertEqual(source_identity(self.root), self.clean)
        self.write("README.md", "edited fixture\n")
        self.assertEqual(source_identity(self.root)["sourceDirtyAtBuild"], "true")


if __name__ == "__main__":
    unittest.main()
