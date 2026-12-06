"""Real-output evaluation accounting; no training, download or cloud provider."""
from contextlib import closing
import json
import os
import sqlite3
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

from asterion_remote import model_evaluation as ev


class ModelEvaluationTests(unittest.TestCase):
    def setUp(self):
        self.tmp=tempfile.TemporaryDirectory()
        self.env=patch.dict(os.environ,{"ASTERION_MODEL_EVAL_ROOT":self.tmp.name})
        self.env.start()
        self.root=Path(self.tmp.name)
        self.data=self.root/"holdout.jsonl"

    def tearDown(self):
        self.env.stop()
        self.tmp.cleanup()

    def write(self,rows):
        self.data.write_text("".join(json.dumps(x)+"\n" for x in rows),
                             encoding="utf-8")
        return self.data

    def case(self,ident,expected,mode="exact",category="reasoning",**kw):
        return {"id":ident,"split":"holdout","category":category,
                "mode":mode,"prompt":f"Solve the distinct reference problem {ident}",
                "expected":expected,**kw}

    def provider(self,prompt,request_id):
        self.assertTrue(request_id.startswith("eval-"))
        return {"message_id":"genuine-local-req-001",
                "content":"Actual local response"}

    def test_empty_invalid_and_duplicate_are_not_passed(self):
        self.data.write_text("")
        with self.assertRaises(ValueError):
            ev.inspect(self.data)
        a=self.case("case-00001","Actual local response")
        self.write([a,a])
        with self.assertRaises(ValueError):
            ev.inspect(self.data)
        self.write([{**a,"split":"train"}])
        with self.assertRaises(ValueError):
            ev.inspect(self.data)

    def test_batch_executes_provider_and_persists_real_scores(self):
        self.write([self.case("case-00001","Actual local response"),
                    self.case("case-00002","incorrect expected")])
        first=ev.run_batch(self.data,"model-a",self.provider,batch_limit=1)
        self.assertEqual(first["assessed"],1)
        self.assertEqual(first["passed"],1)
        self.assertEqual(first["remaining"],1)
        second=ev.run_batch(self.data,"model-a",self.provider,batch_limit=1)
        self.assertEqual(second["passed"],1)
        self.assertEqual(second["failed"],1)
        self.assertEqual(second["verified_accuracy"],.5)
        self.assertTrue(second["fully_evaluated"])
        self.assertFalse(second["model_weights_trained"])
        again=ev.run_batch(self.data,"model-a",self.provider,batch_limit=1)
        self.assertEqual(again["assessed"],2)

    def test_case_id_or_split_change_does_not_create_new_evidence(self):
        case=self.case("case-00001","Actual local response")
        repeated={**case,"id":"case-00002","split":"stress","prompt":case["prompt"]+"\r\n"}
        self.write([case,repeated])
        with self.assertRaisesRegex(ValueError,"duplicate_evaluation_prompt"):
            ev.inspect(self.data)

    def test_separate_holdout_and_stress_counts_without_training_provenance(self):
        rows=[self.case("case-00001","Actual local response"),
              self.case("case-00002","Actual local response",split="stress")]
        self.write(rows)
        with self.subTest("inventory does not claim training isolation"):
            self.assertIsNone(ev.inspect(self.data)["contains_training_cases"])
        outcome=ev.run_batch(self.data,"separate-splits",self.provider)
        self.assertEqual(outcome["assessed_by_split"],{"holdout":1,"stress":1})
        self.assertFalse(outcome["training_overlap_checked"])

    def test_json_subset_and_numeric_tolerance(self):
        rows=[self.case("case-00003",{"ok":True},"json_subset",
                        prompt="Return a JSON result"),
              self.case("case-00004","1.25","numeric",tolerance="0.02")]
        self.write(rows)
        def provider(prompt,ident):
            return {"content":
                    '{"ok":true,"extra":"unused"}'
                    if "JSON" in prompt else "1.26"}
        outcome=ev.run_batch(self.data,"model-b",provider)
        self.assertEqual(outcome["passed"],2)

    def test_json_subset_keeps_booleans_distinct_from_numbers_at_every_depth(self):
        examples = [
            ({"enabled": True}, {"enabled": 1}, False),
            ({"enabled": 0}, {"enabled": False}, False),
            ({"values": [0, {"enabled": True}]}, {"values": [0, {"enabled": 1}]}, False),
            ({"values": [{"n": 2}]}, {"values": [{"n": 2, "extra": 1}]}, False),
            ({"values": [1, 2]}, {"values": [2, 1]}, False),
            ({"meta": {"enabled": False, "values": [1]}},
             {"meta": {"enabled": False, "values": [1.0], "extra": 2}}, True),
        ]
        for expected, observed, passes in examples:
            with self.subTest(expected=expected, observed=observed):
                verdict, _ = ev._score(self.case("typed-json", expected, "json_subset"), json.dumps(observed), None)
                self.assertEqual(verdict, "passed" if passes else "failed")

    def test_legacy_json_subset_receipt_is_preserved_and_excluded_until_rescored(self):
        self.write([self.case("legacy-json", {"enabled": True}, "json_subset"),
                    self.case("existing-text", "text")])
        original = ev.run_batch(self.data, "legacy-model", lambda prompt, _: {
            "content": '{"enabled":true}' if "legacy-json" in prompt else "text"})
        self.assertEqual(original["passed"], 2)
        with closing(sqlite3.connect(self.root / "evaluation.sqlite3")) as connection, connection:
            legacy = connection.execute("SELECT evidence_sha256 FROM evaluations WHERE case_id='legacy-json'").fetchone()[0]
            connection.execute("PRAGMA user_version=0")
        self.assertEqual(ev.summary(self.data, "legacy-model")["remaining"], 1)
        observed = []

        def regrade(prompt, request):
            observed.append(prompt)
            return {"content": '{"enabled":1}'}

        result = ev.run_batch(self.data, "legacy-model", regrade)
        self.assertEqual(observed, ["Solve the distinct reference problem legacy-json"])
        self.assertEqual((result["passed"], result["failed"]), (1, 1))
        with closing(sqlite3.connect(self.root / "evaluation.sqlite3")) as connection:
            archived = connection.execute("SELECT evidence_sha256 FROM legacy_json_subset_evaluations").fetchall()
        self.assertEqual(archived, [(legacy,)])

    def test_external_tests_require_a_real_judge_evidence(self):
        self.write([self.case("case-00005",{"compile":"passed"},
                              "external",category="coding")])
        no=ev.run_batch(self.data,"model-c",self.provider)
        self.assertEqual(no["assessed"],0)
        self.assertEqual(no["remaining"],1)
        def judge(case,reply):
            self.assertEqual(case["category"],"coding")
            return {"passed":True,"evidence_sha256":"a"*64}
        yes=ev.run_batch(self.data,"model-c",self.provider,
                         external_judge=judge)
        self.assertEqual(yes["passed"],1)
        self.assertTrue(yes["fully_evaluated"])

    def test_no_fake_success_when_model_is_unavailable(self):
        self.write([self.case("case-00006","Actual local response")])
        def broken(prompt,ident):
            raise ConnectionError("local model not installed")
        out=ev.run_batch(self.data,"model-d",broken)
        self.assertEqual(out["passed"],0)
        self.assertEqual(out["model_errors"],1)
        self.assertEqual(out["assessed"],0)
        self.assertEqual(out["remaining"],1)
        self.assertEqual(out["unattempted"],0)
        self.assertFalse(out["fully_evaluated"])
        self.assertIsNone(out["verified_accuracy"])
        recovered=ev.run_batch(self.data,"model-d",self.provider)
        self.assertEqual((recovered["passed"], recovered["model_errors"]), (1, 0))

    def test_dataset_must_be_owner_approved_local_path(self):
        with tempfile.TemporaryDirectory() as outside:
            foreign=Path(outside)/"other.jsonl"
            foreign.write_text('{"id":"case-other"}\n')
            with self.assertRaises(ValueError):
                ev.inspect(foreign)

    def test_evaluations_are_revision_isolated(self):
        self.write([self.case("case-00007","Actual local response")])
        first=ev.run_batch(self.data,"revision-a",self.provider)
        second=ev.run_batch(self.data,"revision-b",lambda p,i:
                {"content":"bad answer"})
        self.assertEqual(first["passed"],1)
        self.assertEqual(second["failed"],1)
        self.assertEqual(ev.summary(self.data,"revision-a")["passed"],1)

    def test_interrupted_batch_keeps_completed_case_and_skips_it_on_resume(self):
        self.write([self.case("case-00001","Actual local response"),
                    self.case("case-00002","Actual local response"),
                    self.case("case-00003","Actual local response")])
        calls=[]
        def interrupted(prompt,ident):
            calls.append(ident)
            if len(calls)==2:
                raise KeyboardInterrupt()
            return {"content":"Actual local response"}
        with self.assertRaises(KeyboardInterrupt):
            ev.run_batch(self.data,"resume-revision",interrupted)
        partial=ev.summary(self.data,"resume-revision")
        self.assertEqual(partial["passed"],1)
        self.assertEqual(partial["remaining"],2)
        resumed=[]
        def complete(prompt,ident):
            resumed.append(ident)
            return {"content":"Actual local response"}
        final=ev.run_batch(self.data,"resume-revision",complete)
        self.assertEqual(final["passed"],3)
        self.assertEqual(len(resumed),2)
        self.assertNotIn(calls[0],resumed)
        self.assertIn(calls[1],resumed)

    def test_changed_suite_during_generation_does_not_claim_new_suite(self):
        row=self.case("case-00001","Actual local response")
        self.write([row])
        original=self.data.read_bytes()
        def changed(prompt,ident):
            self.write([self.case("case-00002","Different")])
            return {"content":"Actual local response"}
        with self.assertRaisesRegex(RuntimeError,"changed_during_run"):
            ev.run_batch(self.data,"revision-change",changed)
        self.assertEqual(ev.summary(self.data,"revision-change")["assessed"],0)
        self.data.write_bytes(original)
        self.assertEqual(ev.summary(self.data,"revision-change")["passed"],1)

    def test_large_streamed_evaluation_runs_in_bounded_batches(self):
        self.write([self.case("case-%05d"%i,"Actual local response")
                    for i in range(500)])
        self.assertEqual(ev.inspect(self.data)["total_cases"],500)
        out=ev.run_batch(self.data,"revision-c",self.provider,batch_limit=100)
        self.assertEqual(out["assessed"],100)
        for _ in range(4):
            out=ev.run_batch(self.data,"revision-c",self.provider,batch_limit=100)
        self.assertEqual(out["passed"],500)
        self.assertTrue(out["fully_evaluated"])


    def test_exact_execution_identity_rejects_relabelled_or_stale_response(self):
        identity={"base_sha256":"a"*64,"adapter_sha256":"b"*64,
                  "runtime_sha256":"c"*64,"configuration_sha256":"d"*64}
        revision=ev.execution_revision(identity)
        self.write([self.case("bound-case","Actual local response")])
        with self.assertRaisesRegex(ValueError,"requires_execution_identity"):
            ev.run_batch(self.data,revision,self.provider)
        wrong={**identity,"base_sha256":"e"*64}
        def substituted(prompt,request):
            return {"content":"Actual local response","execution_identity":wrong,
                    "request_id":request,"execution_receipt_sha256":"f"*64}
        denied=ev.run_batch(self.data,revision,substituted,execution_identity=identity)
        self.assertEqual((denied["assessed"],denied["identity_bound_assessed"],denied["model_errors"]),(0,0,1))
        def stale(prompt,request):
            return {"content":"Actual local response","execution_identity":identity,
                    "request_id":"old-request","execution_receipt_sha256":"f"*64}
        denied=ev.run_batch(self.data,revision,stale,execution_identity=identity)
        self.assertEqual((denied["assessed"],denied["model_errors"]),(0,1))
        def exact(prompt,request):
            return {"content":"Actual local response","execution_identity":identity,
                    "request_id":request,"execution_receipt_sha256":"f"*64}
        result=ev.run_batch(self.data,revision,exact,execution_identity=identity)
        self.assertEqual((result["passed"],result["identity_bound_assessed"]),(1,1))
        self.assertEqual(result["identity_bound_by_split"],{"holdout":1})
        with closing(sqlite3.connect(self.root/"evaluation.sqlite3")) as db:
            row=db.execute("SELECT identity_json,response,execution_receipt_sha256 FROM evaluation_execution").fetchone()
            self.assertEqual(json.loads(row[0]),identity)
            self.assertEqual(row[1:],("Actual local response","f"*64))
        self.assertNotEqual(revision,ev.execution_revision(wrong))
        self.assertNotEqual(revision,ev.execution_revision({**identity,"adapter_sha256":""}))

    def test_unbound_historical_evaluation_does_not_count_as_exact_execution(self):
        self.write([self.case("old-evidence","Actual local response")])
        report=ev.run_batch(self.data,"legacy-label",self.provider)
        self.assertEqual(report["passed"],1)
        self.assertFalse(report["execution_identity_bound"])
        self.assertEqual(report["identity_bound_assessed"],0)

    def test_execution_receipts_are_bound_to_actual_variant_and_configuration(self):
        identity={"base_sha256":"a"*64,"adapter_sha256":"",
                  "runtime_sha256":"c"*64,"configuration_sha256":"d"*64}
        self.write([self.case("config-change","Actual local response")])
        with self.assertRaisesRegex(ValueError,"revision_execution_mismatch"):
            ev.run_batch(self.data,ev.execution_revision(identity),self.provider,
                         execution_identity={**identity,"configuration_sha256":"f"*64})
        with self.assertRaisesRegex(ValueError,"invalid_evaluation_execution_identity"):
            ev.execution_revision({**identity,"runtime_sha256":"runtime-name"})


if __name__=="__main__":
    unittest.main()
