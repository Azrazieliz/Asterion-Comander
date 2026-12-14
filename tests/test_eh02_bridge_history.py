import json
import tempfile
import unittest
from pathlib import Path
from asterion_remote.bridge_receipt_history import ReceiptHistory, ReceiptConflict, canonical


class HistoryTests(unittest.TestCase):
    def setUp(self):
        self.temp=tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root=Path(self.temp.name)/"repo"
        self.results=self.root/"results"
        self.results.mkdir(parents=True)
        self.history=ReceiptHistory(self.root)
        self.marker={"id":"job-001","status":"running","ok":False,
                     "bridge_fingerprint":"a"*64,"operation":"pc_command",
                     "result":{"id":"b"*32,"request_fingerprint":"c"*64}}

    def file(self, receipt, extension=".json"):
        path=self.results/(receipt["id"]+extension)
        path.write_text(canonical(receipt),encoding="utf-8")
        return path

    def test_terminal_tombstone_survives_remote_deletion_and_restart(self):
        terminal=dict(self.marker,status="complete",ok=True)
        path=self.file(terminal)
        self.history.scan()
        path.unlink()
        self.history=ReceiptHistory(self.root)
        self.assertIn(terminal["id"],self.history.blocked([terminal["id"]]))
        self.assertFalse(self.history.observe(self.marker,reserve=True))
        with self.assertRaises(ReceiptConflict):
            self.history.observe(dict(terminal,status="error",ok=False))

    def test_pending_promotes_exact_result_and_preserves_partial(self):
        self.file(self.marker)
        self.history.scan()
        terminal=dict(self.marker,status="complete",ok=True)
        self.file(terminal,".pending")
        broken=self.results/"job-002.pending"
        broken.write_text("{",encoding="utf-8")
        self.history.recover_pending()
        self.assertEqual(json.loads((self.results/"job-001.json").read_text()),terminal)
        self.assertFalse((self.results/"job-001.pending").exists())
        self.assertEqual(broken.read_text(),"{")

    def test_missing_unresolved_marker_restores_only_status_authority(self):
        path=self.file(self.marker)
        self.history.scan()
        path.unlink()
        self.history=ReceiptHistory(self.root)
        self.history.restore_unresolved()
        observed=self.history.scan()
        self.assertEqual(len(observed),1)
        self.assertEqual(observed[0][1]["result"],self.marker["result"])
        self.assertFalse(self.history.observe(self.marker,reserve=True))

    def test_conflicting_pending_terminal_is_never_promoted(self):
        final=dict(self.marker,status="complete",ok=True)
        self.file(final)
        self.history.scan()
        conflict=self.file(dict(final,status="error",ok=False),".pending")
        with self.assertRaises(ReceiptConflict):
            self.history.recover_pending()
        self.assertTrue(conflict.exists())
        self.assertEqual(json.loads((self.results/"job-001.json").read_text()),final)

    def test_missing_index_with_seal_never_reinitializes(self):
        self.history.db_path.unlink()
        with self.assertRaises(ReceiptConflict):
            ReceiptHistory(self.root)


if __name__=="__main__":
    unittest.main()
