import unittest
from asterion_remote.command_intents import *
from asterion_remote.durable_commands import fingerprint

class ScriptIntentTests(unittest.TestCase):
    def test_normalizes_defaults_and_different_arguments(self):
        one=script_binding("bridge-1",SCRIPT_RUN,{"script_id":"probe"})
        same=script_binding("bridge-1",SCRIPT_RUN,{"script_id":"probe","arguments":[],"cwd":"."})
        other=script_binding("bridge-1",SCRIPT_RUN,{"script_id":"probe","arguments":["other"]})
        self.assertEqual(one,same)
        self.assertEqual(one["id"],other["id"])
        self.assertNotEqual(one["request_fingerprint"],other["request_fingerprint"])
        with self.assertRaises(ValueError):
            script_binding("bridge-1",SCRIPT_RUN,{"script_id":"probe","request_id":"a"*32})
        with self.assertRaises(ValueError):
            script_binding("bridge-1",SCRIPT_RUN,{"script_id":"../probe"})

    def test_batch_checks_all_children_and_exact_ids(self):
        binding=script_binding("bridge-2",SCRIPT_BATCH,{"jobs":[{"script_id":"a"},{"script_id":"b"}],"mode":"sequential"})
        receipt={"kind":"command_batch","mode":"sequential","phase":"finished","stop_requested":False,
                 "jobs":[{"id":fingerprint({"batch":binding["id"],"ordinal":i})[:32],
                 "phase":"finished","exit_code":0,"stop_requested":False,"durable_contract":1} for i in range(2)]}
        self.assertEqual(batch_outcome(binding,receipt)[0],"complete")
        receipt["jobs"][1]["exit_code"]=False
        self.assertEqual(batch_outcome(binding,receipt)[0],"uncertain")
        receipt["jobs"][1]["exit_code"]=1
        receipt["phase"]="failed"
        self.assertEqual(batch_outcome(binding,receipt)[0],"error")
        receipt["jobs"][1]["id"]=receipt["jobs"][0]["id"]
        self.assertEqual(batch_outcome(binding,receipt)[0],"uncertain")

    def test_batch_ack_is_not_completion(self):
        binding=script_binding("bridge-3",SCRIPT_BATCH,{"jobs":[{"script_id":"a"}]})
        receipt={"kind":"command_batch","mode":"parallel","phase":"running","stop_requested":False,
                 "jobs":[{"id":fingerprint({"batch":binding["id"],"ordinal":0})[:32],
                 "phase":"running","exit_code":None,"stop_requested":False,"durable_contract":1}]}
        self.assertEqual(batch_outcome(binding,receipt)[0],"pending")
        receipt["phase"]="finished"
        self.assertEqual(batch_outcome(binding,receipt)[0],"uncertain")

if __name__=="__main__":unittest.main()
