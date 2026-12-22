"""Isolated journal tests; no phone, owner files, worker or network."""
import os
import tempfile
import unittest
from unittest.mock import patch
from asterion_remote import session_journal as j

class BatchStopTest(unittest.TestCase):
    def setUp(self):
        self.temp=tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.env=patch.dict(os.environ,{"ASTERION_DIAGNOSTIC_ROOT":self.temp.name})
        self.env.start();self.addCleanup(self.env.stop)
        self.parent="a"*32;self.child="b"*32;self.other="c"*32
        self.record={"id":self.parent,"state":"transferring","kind":"batch",
            "direction":"pc_to_phone","pairing_key":"d"*64,"size":20,
            "created_at":1.0,"updated_at":1.0,"children":[
            {"id":k,"name":k,"source_key":"e"*64,"size":10,"state":"dispatching","verified":False}
            for k in (self.child,self.other)]}
        self.rev,_,_=j.reserve_transfer_batch(self.record)
    def row(self,k):
        return {"id":k,"state":"queued","batch_parent_id":self.parent,
            "direction":"pc_to_phone","pairing_key":"d"*64,"source_key":"e"*64,
            "android_name":k,"size":10,"bytes_sent":0,"created_at":1.0,"updated_at":1.0}
    def test_stop_is_independent_of_worker_revision_and_monotonic(self):
        row=self.row(self.child);j.save_transfer_receipt(row)
        retained=j.request_transfer_batch_stop(self.parent)
        self.assertEqual(retained["children"],[self.child])
        self.assertTrue(j.get_transfer_receipt(self.child)["stop_requested"])
        self.assertTrue(j.read_transfer_batch(self.parent)[1]["stop_requested"])
        self.assertEqual(j.update_transfer_batch(self.record,self.rev),self.rev+1)
        self.assertTrue(j.read_transfer_batch(self.parent)[1]["stop_requested"])
        self.assertTrue(j.save_transfer_receipt(dict(row,state="copying",bytes_sent=1))["stop_requested"])
        with self.assertRaises(j.BatchStopConflict):j.save_transfer_receipt(self.row(self.other))
        self.assertIsNone(j.get_transfer_receipt(self.other))
        direct=self.row(self.other);direct.pop("batch_parent_id")
        with self.assertRaises(j.BatchStopConflict):j.save_transfer_receipt(direct)
        self.assertIsNone(j.get_transfer_receipt(self.other))
    def test_wrong_manifest_or_pairing_cannot_bind(self):
        with self.assertRaises(ValueError):j.save_transfer_receipt(dict(self.row(self.child),source_key="f"*64))
        with self.assertRaises(ValueError):j.save_transfer_receipt(dict(self.row(self.child),pairing_key="f"*64))
    def test_completed_child_not_reclassified(self):
        j.save_transfer_receipt(dict(self.row(self.child),state="completed",bytes_sent=10))
        j.request_transfer_batch_stop(self.parent)
        self.assertEqual(j.get_transfer_receipt(self.child)["state"],"completed")

if __name__=="__main__":unittest.main()
