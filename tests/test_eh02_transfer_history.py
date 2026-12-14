import os
import tempfile
import unittest
from unittest.mock import patch
from asterion_remote import session_journal as j,transfer_history as h

class HistoryTest(unittest.TestCase):
    def setUp(self):
        tmp=tempfile.TemporaryDirectory();self.addCleanup(tmp.cleanup)
        env=patch.dict(os.environ,{"ASTERION_DIAGNOSTIC_ROOT":tmp.name})
        env.start();self.addCleanup(env.stop)
        self.pair="a"*64;self.other="b"*64
    def add(self,i,stamp,pair=None):
        ident=f"{i:032x}"
        j.save_transfer_receipt({"id":ident,"direction":"pc_to_phone","pairing_key":pair or self.pair,
            "state":"transferring","size":2**32,"bytes_sent":2**31+1,
            "created_at":stamp,"updated_at":stamp,"android_name":"fixture.bin","source_key":"c"*64})
        return ident
    def test_scoped_pagination_exact_integer_progress(self):
        one=self.add(1,1);two=self.add(2,2);three=self.add(3,2)
        foreign=self.add(4,3,self.other)
        page=h.recent(self.pair,2)
        self.assertEqual([r["id"] for r in page["items"]],[three,two])
        self.assertEqual(page["items"][0]["bytes_sent"],2**31+1)
        self.assertEqual(page["items"][0]["state"],"retained_nonterminal")
        self.assertNotIn("source_key",page["items"][0])
        self.assertEqual(h.recent(self.pair,2,page["next_before"])["items"][0]["id"],one)
        with self.assertRaises(ValueError):h.recent(self.pair,2,foreign)
    def test_batch_and_stop_in_same_paged_history(self):
        self.add(1,1)
        ident="f"*32
        j.reserve_transfer_batch({"id":ident,"state":"transferring","direction":"pc_to_phone",
            "pairing_key":self.pair,"size":10,"created_at":2,"updated_at":2,
            "children":[{"id":"d"*32,"name":"fixture.bin","size":10,"bytes_sent":0}]})
        j.request_transfer_batch_stop(ident)
        top=h.recent(self.pair,1)["items"][0]
        self.assertEqual(top["kind"],"batch");self.assertTrue(top["stop_requested"])
        self.assertTrue(top["requires_exact_review"])
    def test_reject_invalid_bounds(self):
        for limit in (True,0,51):
            with self.assertRaises(ValueError):h.recent(self.pair,limit)
        with self.assertRaises(ValueError):h.recent("invalid")
        with self.assertRaises(ValueError):h.recent(self.pair,20,"invalid")

if __name__=="__main__":unittest.main()
