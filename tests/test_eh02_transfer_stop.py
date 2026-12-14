"""Isolated durable transfer Stop contract and replay boundaries."""
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch
from asterion_remote import session_journal as journal

class StopJournalTests(unittest.TestCase):
    def setUp(self):
        self.temp=tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        ctx=patch.object(journal,"_db_path",return_value=Path(self.temp.name)/"receipts.sqlite3")
        ctx.start();self.addCleanup(ctx.stop)
        self.row={"id":"a"*32,"direction":"phone_to_pc","state":"transferring",
            "bytes_sent":4,"size":8,"created_at":1,"updated_at":1,"pairing_key":"b"*64,
            "destination_key":"c"*64,"export_id":"d"*32}
        journal.save_transfer_receipt(self.row)

    def test_stop_survives_stale_worker_and_restart(self):
        stopped=journal.save_transfer_receipt(dict(self.row,stop_requested=True,stop_requested_at=2,updated_at=2))
        self.assertTrue(stopped["stop_requested"])
        later=journal.save_transfer_receipt(dict(self.row,bytes_sent=6,updated_at=3))
        self.assertTrue(later["stop_requested"])
        self.assertEqual(later["stop_requested_at"],2)
        with patch.object(journal,"_EPOCH","new-worker"):
            retained=journal.get_transfer_receipt(self.row["id"])
        self.assertTrue(retained["stop_requested"])
        self.assertEqual(retained["state"],"outcome_unknown")

    def test_lost_remote_cancel_claim_is_irreversible(self):
        journal.save_transfer_receipt(dict(self.row,stop_requested=True,remote_cancel_dispatched=True))
        retained=journal.save_transfer_receipt(dict(self.row,bytes_sent=5,remote_cancel_dispatched=False))
        self.assertTrue(retained["remote_cancel_dispatched"])
        self.assertTrue(retained["stop_requested"])

    def test_publication_admission_not_erased_by_late_stop(self):
        journal.save_transfer_receipt(dict(self.row,publication_pending=True,publication_admitted=True))
        retained=journal.save_transfer_receipt(dict(self.row,publication_pending=True,publication_admitted=False,stop_requested=True))
        self.assertTrue(retained["publication_admitted"])
        self.assertTrue(retained["stop_requested"])

    def test_cancelled_receipt_never_revives(self):
        terminal=journal.save_transfer_receipt(dict(self.row,state="cancelled",stop_requested=True))
        self.assertEqual(journal.save_transfer_receipt(dict(self.row,state="queued")),terminal)

if __name__=="__main__":unittest.main()
