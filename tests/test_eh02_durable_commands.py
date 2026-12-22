"""Independent inert subprocesses, not owner services or devices."""
import gzip
import os
import subprocess
import sys
import time
from pathlib import Path
import tempfile
import unittest

from asterion_remote.durable_commands import DurableJobs, JobConflict, JobCapacity


class DurableCommandTest(unittest.TestCase):
    def setUp(self):
        self.directory=tempfile.TemporaryDirectory()
        self.addCleanup(self.directory.cleanup)
        self.root=Path(self.directory.name)
        self.store=DurableJobs(self.root)

    def spec(self,code):
        return {"kind":"argv","command":[sys.executable,"-c",code],"cwd":str(self.root)}

    def wait(self,key,batch=False):
        deadline=time.monotonic()+12
        while time.monotonic()<deadline:
            result=self.store.batch_status(key) if batch else self.store.status(key)
            if result["phase"] in ("finished","failed","cancelled","outcome_unknown"):
                return result
            time.sleep(.05)
        self.fail("No terminal receipt")

    def test_exact_reattach_conflict_and_reopen(self):
        key="a"*32
        spec=self.spec("import time; time.sleep(.3); print('durable')")
        self.store.submit(spec,key)
        self.store=DurableJobs(self.root)
        self.assertEqual(self.store.submit(spec,key)["id"],key)
        with self.assertRaises(JobConflict):
            self.store.submit(self.spec("print('different')"),key)
        result=self.wait(key)
        self.assertEqual(result["phase"],"finished")
        self.assertEqual(result["exit_code"],0)
        self.assertIn("durable",result["output"])

    def test_sequential_preserves_prefix_and_withdraws_successor(self):
        jobs=[self.spec("print('first')"),self.spec("raise SystemExit(7)"),
              self.spec("open('must-not-exist','w').close()")]
        result=self.store.submit_batch(jobs,"sequential","b"*32)
        result=self.wait(result["id"],True)
        self.assertEqual(result["phase"],"failed")
        self.assertEqual([x["phase"] for x in result["jobs"]],["finished","finished","cancelled"])
        self.assertEqual(result["jobs"][1]["exit_code"],7)
        self.assertFalse((self.root/"must-not-exist").exists())

    def test_parallel_reserves_slots_atomically(self):
        jobs=[self.spec("import time; time.sleep(.4)") for _ in range(4)]
        batch=self.store.submit_batch(jobs,"parallel","c"*32)
        with self.assertRaises(JobCapacity):
            self.store.submit(self.spec("print('not admitted')"))
        self.assertEqual(self.wait(batch["id"],True)["phase"],"finished")

    def test_stop_persisted_before_late_completion(self):
        job=self.store.submit(self.spec("import time; time.sleep(8)"),"d"*32)
        deadline=time.monotonic()+5
        while self.store.status(job["id"])["phase"]!="running" and time.monotonic()<deadline:
            time.sleep(.05)
        stopped=self.store.stop(job["id"])
        self.assertTrue(stopped["ok"])
        self.assertEqual(stopped["phase"],"cancelled")
        self.assertTrue(DurableJobs(self.root).status(job["id"])["stop_requested"])

    def test_sequential_batch_cannot_execute_replaced_saved_script(self):
        from asterion_remote.durable_commands import script_source_pin
        path=self.root/"saved.py";path.write_text("print('original revision')")
        spec={"kind":"argv","command":[sys.executable,str(path)],"cwd":str(self.root),
              "source_pin":script_source_pin(path)}
        batch=self.store.submit_batch([self.spec("import time; time.sleep(.5)"),spec],
                                      "sequential","1"*32)
        path.write_text("open('must-not-exist','w').close()")
        result=self.wait(batch["id"],True)
        self.assertEqual(result["phase"],"failed")
        self.assertEqual(result["jobs"][1]["phase"],"failed")
        self.assertFalse((self.root/"must-not-exist").exists())

    def test_saved_script_handle_guard_refuses_revision_drift(self):
        from asterion_remote.durable_commands import script_source_pin,script_execution_guard
        path=self.root/"held-script.py";path.write_text("print('held')",encoding="utf-8")
        pin=script_source_pin(path)
        with script_execution_guard(pin):
            self.assertEqual(script_source_pin(path),pin)
        path.write_text("print('changed')",encoding="utf-8")
        with self.assertRaises((ValueError,OSError)):
            with script_execution_guard(pin):
                self.fail("Changed script received an execution guard")

    @unittest.skipUnless(os.name=="nt","Win32 file sharing requires Windows")
    def test_windows_script_handle_denies_writers_and_renames_until_exit(self):
        from asterion_remote.durable_commands import script_source_pin,script_execution_guard
        path=self.root/"locked-script.py";path.write_text("print('owned')",encoding="utf-8")
        pin=script_source_pin(path)
        with script_execution_guard(pin):
            self.assertEqual(path.read_text(encoding="utf-8"),"print('owned')")
            with self.assertRaises(OSError):path.write_text("changed",encoding="utf-8")
            with self.assertRaises(OSError):path.rename(path.with_suffix(".removed"))
        path.write_text("print('after exit')",encoding="utf-8")
        self.assertNotEqual(script_source_pin(path),pin)

    def test_submitter_exit_does_not_destroy_completion_receipt(self):
        key="e"*32
        script=("from asterion_remote.durable_commands import DurableJobs;import os,sys;"
                "s=DurableJobs(sys.argv[1]);s.submit({'kind':'argv','command':[sys.executable,'-c',"
                "'import time;time.sleep(.4);print(42)'],'cwd':sys.argv[1]},sys.argv[2]);os._exit(0)")
        subprocess.run([sys.executable,"-c",script,str(self.root),key],check=True)
        result=self.wait(key)
        self.assertEqual(result["phase"],"finished")
        self.assertEqual(result["output"].strip(),"42")

    def test_compaction_preserves_full_log_tail_and_identity(self):
        key="f"*32
        spec=self.spec("print('archived output')")
        self.store.submit(spec,key)
        self.assertEqual(self.wait(key)["phase"],"finished")
        original=(self.store.logs/(key+".log")).read_bytes()
        result=self.store.compact_logs(time.time())
        self.assertEqual(result["archived"][0]["id"],key)
        self.assertFalse((self.store.logs/(key+".log")).exists())
        with gzip.open(self.store.logs/(key+".log.gz"),"rb") as stream:
            self.assertEqual(stream.read(),original)
        reopened=DurableJobs(self.root).submit(spec,key)
        self.assertEqual(reopened["phase"],"finished")
        self.assertIn("archived output",reopened["output"])
        self.assertTrue(reopened["log_archived"])

    def test_unadmitted_claim_after_crash_is_not_replayed(self):
        key="0"*32
        spec=self.spec("open('must-not-exist','w').close()")
        with self.store.transaction() as db:
            from asterion_remote.durable_commands import fingerprint
            self.store.insert(db,key,fingerprint(spec),spec,"recording")
        self.assertEqual(self.store.status(key)["phase"],"failed")
        self.assertFalse((self.root/"must-not-exist").exists())
        self.assertEqual(self.store.inventory()["reserved_slots"],0)


if __name__=="__main__":
    unittest.main()
