"""Read-only repair review on temporary receipts; no process launch."""
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch
from fastapi import HTTPException
from asterion_remote import recovery as r

class RepairReviewTest(unittest.TestCase):
    def setUp(self):
        tmp=tempfile.TemporaryDirectory();self.addCleanup(tmp.cleanup)
        self.root=Path(tmp.name)
        for key,value in (("STATE",self.root),("REPORT",self.root/"full-repair.json")):
            ctx=patch.object(r,key,value);ctx.start();self.addCleanup(ctx.stop)
        self.row={"id":"a"*32,"mode":"auto","phase":"verified","updated":1000,
            "steps":{},"ok":True,"predecessor_id":None,"revision":2,"safe_to_escalate":True}
        r._remember(self.row)
    def test_candidate_does_not_replace_corrupt_pointer(self):
        r.REPORT.write_bytes(b"corrupt")
        with patch.object(r.time,"time",return_value=1020):
            candidate=r.recovery_reconcile_candidate()
        self.assertEqual(candidate["id"],self.row["id"])
        self.assertEqual(candidate["pointer_state"],"reconciliation_required")
        self.assertEqual(candidate["observation_age_ms"],20000)
        self.assertFalse(candidate["mutation_performed"])
        self.assertEqual(r.REPORT.read_bytes(),b"corrupt")
    def test_age_is_from_original_receipt_and_optional(self):
        r._write(self.row)
        with patch.object(r.time,"time",return_value=1030):
            self.assertEqual(r.recovery_status(self.row["id"]),self.row)
            self.assertEqual(r.recovery_status(self.row["id"],True)["observation_age_ms"],30000)
        with patch.object(r.time,"time",return_value=999):
            self.assertIsNone(r.recovery_status(self.row["id"],True)["observation_age_ms"])
    def test_disconnected_history_refuses_candidate(self):
        r._remember(dict(self.row,id="b"*32))
        with self.assertRaises(HTTPException):r.recovery_reconcile_candidate()

if __name__=="__main__":unittest.main()
