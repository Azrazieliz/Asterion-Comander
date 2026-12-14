"""Offline Git receipt convergence: no worker, network, or native operations."""
import ast
import json
import os
import subprocess
import tempfile
import unittest
from pathlib import Path

from asterion_remote.bridge_receipt_history import (
    NAME, TERMINAL, ReceiptHistory, ReceiptConflict, compatible, read_receipt, digest,
)

# Import only the exact production receipt-convergence functions. Importing
# the whole worker would also load native dispatch and platform dependencies.
SOURCE = Path(__file__).resolve().parents[1] / "asterion_remote" / "github_bridge_git.py"
NAMES = {"git", "_compact_unpublished_receipts", "_read_upstream_receipt", "verify_upstream_receipts"}


class OfflineReceiptConvergence(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name) / "fixture"
        self.root.mkdir()
        self.history = ReceiptHistory(self.root)
        env = dict(ROOT=self.root, NAME=NAME, TERMINAL_RECEIPTS=TERMINAL,
                   receipt_history=lambda: self.history, ReceiptConflict=ReceiptConflict,
                   compatible=compatible, read_receipt=read_receipt, digest=digest,
                   Path=Path, os=os, subprocess=subprocess, json=json,
                   __package__="asterion_remote")
        tree = ast.parse(SOURCE.read_text(encoding="utf-8"))
        functions = [node for node in tree.body if isinstance(node, ast.FunctionDef) and node.name in NAMES]
        self.assertEqual({node.name for node in functions}, NAMES)
        exec(compile(ast.Module(body=functions, type_ignores=[]), str(SOURCE), "exec"), env)
        self.git = env["git"]
        self.compact = env["_compact_unpublished_receipts"]
        self.git("init", "-q")
        self.git("config", "user.name", "Offline fixture")
        self.git("config", "user.email", "fixture@example.invalid")
        self.git("config", "commit.gpgsign", "false")
        (self.root / "results").mkdir()
        self.write("old", "complete")
        self.commit("base")
        self.base = self.git("rev-parse", "HEAD")
        self.history.scan()

    def write(self, ident, status, native="1" * 32):
        row = dict(id=ident, status=status, bridge_fingerprint="a" * 64,
                   operation="fixture", result={"id": native})
        (self.root / "results" / (ident + ".json")).write_text(json.dumps(row), encoding="utf-8")
        return row

    def commit(self, label):
        self.git("add", "results")
        self.git("commit", "-q", "-m", label)

    def divergent(self, upstream):
        self.write("local", "complete")
        self.commit("local receipt")
        local = self.git("rev-parse", "HEAD")
        self.history.scan()
        self.git("checkout", "-q", "--detach", self.base)
        upstream()
        self.commit("upstream receipt")
        remote = self.git("rev-parse", "HEAD")
        self.git("update-ref", "refs/remotes/origin/main", remote)
        self.git("checkout", "-q", "--detach", local)
        return local, remote

    def test_unrelated_terminal_conflict_retains_head_and_receipt(self):
        local, _ = self.divergent(lambda: self.write("old", "error"))
        with self.assertRaises(ReceiptConflict):
            self.compact()
        self.assertEqual(self.git("rev-parse", "HEAD"), local)
        self.assertEqual(read_receipt(self.root / "results/old.json")["status"], "complete")
        self.assertEqual(self.git("rev-parse", "refs/asterion-recovery/unpublished-" + local[:16]), local)

    def test_compatible_divergence_preserves_both_receipts(self):
        local, remote = self.divergent(lambda: self.write("remote", "complete"))
        self.assertEqual(self.compact(), 1)
        self.assertEqual(self.git("rev-parse", "HEAD^"), remote)
        self.assertTrue((self.root / "results/local.json").is_file())
        self.assertTrue((self.root / "results/remote.json").is_file())
        self.assertEqual(self.history.blocked(["local", "remote"]), {"local", "remote"})
        self.assertEqual(self.git("rev-parse", "refs/asterion-recovery/unpublished-" + local[:16]), local)

    def test_terminal_binding_and_prospective_check(self):
        marker = self.write("pending", "running")
        self.history.observe(marker)
        terminal = dict(marker, status="complete", result={"id": "2" * 32})
        with self.assertRaises(ReceiptConflict):
            self.history.check(terminal)
        self.history.check(dict(marker, status="complete"))
        self.history.observe(dict(marker, status="accepted"))
        self.assertEqual(self.history.blocked(["pending"]), {"pending"})

    @unittest.skipIf(os.name == "nt", "symbolic-link fixture needs local OS support")
    def test_nonregular_upstream_receipt_rejected(self):
        def bad():
            (self.root / "results/alias.json").symlink_to("old.json")
        local, _ = self.divergent(bad)
        with self.assertRaises(ReceiptConflict):
            self.compact()
        self.assertEqual(self.git("rev-parse", "HEAD"), local)
        self.assertFalse((self.root / "results/alias.json").exists())


if __name__ == "__main__":
    unittest.main()
