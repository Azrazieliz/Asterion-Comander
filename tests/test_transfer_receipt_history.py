"""Owner receipt history and exact forward worker admission. No real transfers."""
import hashlib
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest
from unittest.mock import patch

from fastapi import HTTPException
from asterion_remote import native_transfer as t,session_journal as journal

ROOT=Path(__file__).resolve().parents[1]
SRC=ROOT/"android/app/src/main/java/com/asterion/control"


class ForwardScopeTests(unittest.TestCase):
    def setUp(self):
        self.temp=tempfile.TemporaryDirectory();self.addCleanup(self.temp.cleanup)
        self.root=Path(self.temp.name)
        self.source=self.root/"file.txt";self.source.write_bytes(b"fixture exact bytes")
        self.phone={"token":"p"*48,"base_url":"http://127.0.0.1:8765"}
        self.worker=hashlib.sha256(b"w"*48).hexdigest();self.key="a"*32
        self.addCleanup(t._jobs.clear);self.addCleanup(t._cancels.clear);self.addCleanup(t._active_sources.clear)
        t._jobs.clear();t._cancels.clear();t._active_sources.clear()
        for p in (patch.dict(os.environ,{"ASTERION_DIAGNOSTIC_ROOT":str(self.root/"journal")}),
                  patch.object(t.folder_operations,"prepared_bundle_binding",return_value=None),
                  patch.object(t._workers,"submit",return_value=None)):
            p.start();self.addCleanup(p.stop)
        self.req=t.TransferRequest(pc_path=str(self.source),request_id=self.key,
            scope_pin=t._forward_scope_pin(self.key,t._pairing_key(self.phone),self.worker))

    def test_exact_capture_and_replacement_before_admission(self):
        replacement={**self.phone,"token":"q"*48}
        with patch.object(t,"phone_pairing",return_value=replacement):
            with self.assertRaises(HTTPException):t.start_transfer(self.req,lambda _:self.fail("wrong scope must not read path"),worker_key=self.worker)
        self.assertIsNone(journal.get_transfer_receipt(self.key))
        for sequence in ([self.phone,replacement],[self.phone,self.phone,replacement]):
            with patch.object(t,"phone_pairing",side_effect=sequence):
                with self.assertRaises(HTTPException):t.start_transfer(self.req,Path,worker_key=self.worker)
            self.assertIsNone(journal.get_transfer_receipt(self.key))
        self.assertEqual(t._workers.submit.call_count,0)

    def test_durable_exact_worker_receipt_recovery_no_replay(self):
        with patch.object(t,"phone_pairing",return_value=self.phone):
            first=t.start_transfer(self.req,Path,worker_key=self.worker)
            self.assertEqual(first["id"],self.key)
            self.assertEqual(t._workers.submit.call_count,1)
            self.assertEqual(journal.get_transfer_receipt(self.key)["admission_worker_key"],self.worker)
            # Same ID is readback, not a second start.
            self.assertEqual(t.start_transfer(self.req,Path,worker_key=self.worker)["id"],self.key)
            self.assertEqual(t._workers.submit.call_count,1)
            with self.assertRaises(HTTPException):t.verify_resolved_receive_pair(self.key,"f"*64)
            with self.assertRaises(HTTPException):t.cancel_transfer(self.key,worker_key="f"*64)
            record=journal.get_transfer_receipt(self.key)
            # A process restart leaves an original partial transfer, not a new job.
            interrupted=dict(record,state="outcome_unknown",sha256=hashlib.sha256(self.source.read_bytes()).hexdigest(),
                phone_transfer_id="original-phone-id",bytes_sent=2)
            journal.save_transfer_receipt(interrupted)
            t._jobs.clear();t._cancels.clear();t._active_sources.clear()
            t.verify_resolved_receive_pair(self.key,self.worker)
            with self.assertRaises(HTTPException):t.resume_transfer(self.key,t.ResumeTransferRequest(pc_path=str(self.source)),Path,worker_key="f"*64)
            other=self.root/"different.txt";other.write_bytes(self.source.read_bytes())
            with self.assertRaises(HTTPException):t.resume_transfer(self.key,t.ResumeTransferRequest(pc_path=str(other)),Path,worker_key=self.worker)
            self.assertEqual(t._workers.submit.call_count,1)
            result=t.resume_transfer(self.key,t.ResumeTransferRequest(pc_path=str(self.source)),Path,worker_key=self.worker)
            self.assertTrue(result["resuming"])
            self.assertEqual(result["id"],self.key)
            self.assertEqual(t._workers.submit.call_count,2)
            self.assertEqual(journal.get_transfer_receipt(self.key)["admission_worker_key"],self.worker)
            altered={**journal.get_transfer_receipt(self.key),"admission_worker_key":"f"*64}
            with self.assertRaises(ValueError):journal.save_transfer_receipt(altered)

    def test_legacy_forward_admission_remains_compatible(self):
        with patch.object(t,"phone_pairing",return_value=self.phone):
            old=t.TransferRequest(pc_path=str(self.source),request_id=self.key)
            self.assertEqual(t.start_transfer(old,Path)["id"],self.key)
            self.assertNotIn("admission_worker_key",journal.get_transfer_receipt(self.key))
            t.verify_resolved_receive_pair(self.key,None)

    def test_known_batch_child_receipt_reuses_original_parent_scope(self):
        row={"batch_parent_id":"b"*32,"pairing_key":t._pairing_key(self.phone)}
        parent={"worker_key":self.worker,"pairing_key":row["pairing_key"]}
        with patch.object(journal,"read_transfer_batch",return_value=(0,parent)),patch.object(t,"phone_pairing",return_value=self.phone):
            t._require_resolved_receive_pair(row,self.worker)
            with self.assertRaises(HTTPException):t._require_resolved_receive_pair(row,"f"*64)
        with patch.object(journal,"read_transfer_batch",return_value=None):
            with self.assertRaises(HTTPException):t._require_resolved_receive_pair(row,self.worker)


class HistoryIndexTests(unittest.TestCase):
    def test_actual_jvm_receipt_succession_and_exact_scope(self):
        if not shutil.which("javac") or not shutil.which("java"):self.skipTest("JVM toolchain unavailable")
        with tempfile.TemporaryDirectory() as temp:
            path=Path(temp);harness=path/"HistoryCheck.java"
            expected=t._forward_scope_pin("a"*32,hashlib.sha256(b"p"*48).hexdigest(),hashlib.sha256(b"w"*48).hexdigest())
            harness.write_text(r"""package com.asterion.control;
import java.util.*;
public class HistoryCheck {
 static void check(boolean value,String reason){if(!value)throw new AssertionError(reason);}
 public static void main(String[] args)throws Exception{
   String a="a".repeat(32),b="b".repeat(32),c="c".repeat(32),p="1".repeat(64),q="2".repeat(64);
   var one=TransferReceiptHistory.admit(a,null,p,"pc_to_phone",false,10,TransferReceiptHistory.fileLabel("C:\\private\\résumé.txt"));
   var two=TransferReceiptHistory.admit(b,null,p,"phone_to_pc",true,20,"2 selected files");
   var three=TransferReceiptHistory.admit(c,null,q,"phone_to_pc",false,30,"third.txt");
   check(one.label().equals("résumé.txt"),"leaf only, exact Unicode");
   check(!one.encoded().contains("private"),"no path retention");
   check(one.equals(TransferReceiptHistory.decode(a,one.encoded())),"restart decode exact");
   check(TransferReceiptHistory.admit(a,one.encoded(),p,"pc_to_phone",false,99,"different").equals(one),"original admission not overwritten");
   for(String pair:new String[]{q,p}){
      try{TransferReceiptHistory.admit(a,one.encoded(),pair,"phone_to_pc",false,99,"different");throw new AssertionError("scope changed");}catch(SecurityException expected){}
   }
   Map<String,Object> settings=new HashMap<>();
   for(var row:List.of(one,two,three)){
     settings.put(TransferReceiptHistory.key(row.id()),row.encoded());
     settings.put("phone_receive_pair_v1:"+row.id(),row.pair());
   }
   settings.put("last_transfer_id",c); // Later transfer must not hide earlier two.
   check(TransferReceiptHistory.forPair(settings,p).equals(List.of(two,one)),"earlier history visible original pair only");
   check(TransferReceiptHistory.forPair(settings,q).equals(List.of(three)),"other pairing segregated");
   settings.put("phone_receive_pair_v1:"+a,q);
   check(TransferReceiptHistory.forPair(settings,p).equals(List.of(two)),"mismatched durable pin invisible");
   check(TransferReceiptHistory.decode(a,"broken")==null,"malformed entry not admitted");
   check(TransferReceiptHistory.fileLabel("C:\\private\\").equals("File"),"no parent path leaked");
   check(TransferReceiptHistory.forwardScopePin(a,"p".repeat(48),"w".repeat(48)).equals("%s"),"actual Python and phone scope agree");
 }
}
"""%expected,encoding="utf-8")
            subprocess.run(["javac","-d",temp,str(SRC/"TransferReceiptHistory.java"),str(harness)],check=True,timeout=30)
            subprocess.run(["java","-cp",temp,"com.asterion.control.HistoryCheck"],check=True,timeout=20)

    def test_actual_source_only_read_then_explicit_resume(self):
        source=(SRC/"MainActivity.java").read_text()
        review=source[source.index("private void reviewHistoricalSingle("):source.index("private void reviewLastBatch(")]
        self.assertIn('pcTransferRequest("/api/v1/phone/transfers/"+entry.id(),"GET",null,binding)',review)
        self.assertNotIn('"POST"',review)
        self.assertIn("file.recoveryBound",review)
        self.assertIn("!transferReady()",review)
        self.assertIn("promptResumeTransfer()",review)
        self.assertIn("stageTransferHistory(edit,id,pair,direction,batch,label)",source)
        self.assertIn(".put(\"scope_pin\",scopePin),binding",source)
        self.assertIn("Original scope changed after dispatch; outcome unconfirmed",source)
        self.assertIn("historical==null?!id.equals(prefs.getString(\"last_batch_id\",\"\")):!historyCurrent(historical)",source)


if __name__=="__main__":unittest.main()
