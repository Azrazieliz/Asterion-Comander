"""Original independently authored source-effect cases and separate durability laws.
Never performs real network requests; transport is an explicit fixture."""
import json, tempfile, unittest
from pathlib import Path
from desktop_effect_runtime import PLAN, build_request, next_state
from desktop_effect_jobs import Journal
CASES=PLAN["actualIndependentSourceEffectDataflowEvaluation"]
HISTORIES=PLAN["actualIndependentLifecycleNativeEvaluation"]

class OriginalWorkflowAcceptance(unittest.TestCase):
    def test_exact_original_request_and_output(self):
        for row in CASES:
            with self.subTest(request=row["requestInput"]), tempfile.TemporaryDirectory() as d:
                journal=Journal(Path(d)/"jobs.sqlite")
                prepared=journal.prepare(row["requestInput"])
                self.assertEqual(prepared["request"],row["independentExpectedRequest"])
                job=journal.enqueue(prepared,prepared["approvalDigest"])
                def transport(request):
                    self.assertEqual(request,row["independentExpectedRequest"])
                    return row["originalServiceResponse"]
                finished=journal.execute_one(transport)
                self.assertEqual(finished["id"],job)
                self.assertEqual(finished["state"],"completed")
                self.assertEqual(finished["result"],row["expected"])
                self.assertEqual(Journal(Path(d)/"jobs.sqlite").snapshot(job)["result"],row["expected"])
    def test_independent_lifecycle_histories(self):
        for history in HISTORIES:
            state="idle"
            for event,want in zip(history["events"],history["expected"]):
                state=next_state(state,event)
                self.assertEqual(state,want)
    def test_cancelled_job_cannot_execute(self):
        with tempfile.TemporaryDirectory() as d:
            journal=Journal(Path(d)/"jobs.sqlite")
            prepared=journal.prepare(CASES[0]["requestInput"])
            job=journal.enqueue(prepared,prepared["approvalDigest"])
            self.assertEqual(journal.cancel(job),"cancelled")
            self.assertIsNone(journal.execute_one(lambda _: self.fail("cancelled job reached transport")))
    def test_stale_worker_cannot_commit(self):
        with tempfile.TemporaryDirectory() as d:
            journal=Journal(Path(d)/"jobs.sqlite")
            prepared=journal.prepare(CASES[0]["requestInput"])
            job=journal.enqueue(prepared,prepared["approvalDigest"])
            claimed=journal.claim()
            journal.cancel(job)
            self.assertFalse(journal.finish(claimed,CASES[0]["expected"]))
            self.assertEqual(journal.snapshot(job)["state"],"cancelled")
if __name__=="__main__": unittest.main()
