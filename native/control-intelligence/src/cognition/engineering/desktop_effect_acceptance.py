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
    def test_original_consecutive_background_state_histories(self):
        evidence=PLAN.get("actualIndependentBackgroundStateHistoryEvaluation")
        if not evidence:
            self.skipTest("original separate history evidence not supplied")
        field=evidence["originalInferredStateField"]
        for history in evidence["originalIndependentHistories"]:
            with tempfile.TemporaryDirectory() as d:
                db=Path(d)/"jobs.sqlite"
                current_initialized=False
                for step in history["steps"]:
                    journal=Journal(db)
                    request=dict(step["originalRequestInput"])
                    if not current_initialized: request[field]=history["initialState"]
                    prepared=journal.prepare(request)
                    self.assertEqual(prepared["input"],step["completeRequestInputWithPriorState"])
                    self.assertEqual(prepared["request"],step["independentExpectedRequest"])
                    job=journal.enqueue(prepared,prepared["approvalDigest"])
                    def transport(actual):
                        self.assertEqual(actual,step["independentExpectedRequest"])
                        return step["originalServiceResponse"]
                    finished=journal.execute_one(transport)
                    if step["independentExpectedRejection"]:
                        self.assertEqual(finished["state"],"failed")
                    else:
                        self.assertEqual(finished["state"],"completed")
                        self.assertEqual(finished["result"],step["independentExpectedOutput"])
                        current_initialized=True
                    self.assertEqual(Journal(db).snapshot(job),finished)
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
