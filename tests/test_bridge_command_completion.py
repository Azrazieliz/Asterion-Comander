"""Private relay must not certify or discard managed jobs on unreliable evidence."""
import unittest
from pathlib import Path
from unittest.mock import patch
from urllib.error import HTTPError

from asterion_remote import github_bridge_git as bridge

JOB_ID = "a" * 32
COMMAND_ID = "command-acceptance-check"
RECEIPT_PATH = Path("results") / (COMMAND_ID + ".json")


class CommandCompletionTest(unittest.TestCase):
    def observe(self, payload=None, *, failure=None):
        accepted = {"id": COMMAND_ID, "status": "accepted", "ok": True,
                    "result": {"id": JOB_ID}}
        with patch.object(bridge, "run", return_value=payload, side_effect=failure) as read, \
                patch.object(bridge, "write_result", return_value=True) as write:
            changed = bridge.reconcile_jobs("test", [(RECEIPT_PATH, accepted)], publish_now=False)
        read.assert_called_once_with({"op": "pc_job_status", "params": {"job_id": JOB_ID}}, "test")
        return changed, write.call_args.args[1] if write.called else None

    def test_completion_requires_matching_native_job_and_integer_exit_code(self):
        for wrong in (
            {"id": "b" * 32, "status": "finished", "exit_code": 0},
            {"status": "finished", "exit_code": 0},
            {"id": JOB_ID, "status": "finished", "exit_code": False},
            {"id": JOB_ID, "status": "finished", "exit_code": None},
        ):
            with self.subTest(wrong=wrong):
                changed, receipt = self.observe(wrong)
                self.assertEqual(changed, [])
                self.assertIsNone(receipt)

        for code, expected in ((0, "complete"), (1, "error")):
            changed, receipt = self.observe({"id": JOB_ID, "status": "finished", "exit_code": code})
            self.assertEqual(changed, [RECEIPT_PATH])
            self.assertEqual(receipt["status"], expected)
            self.assertEqual(receipt["result"]["exit_code"], code)

    def test_spurious_404_text_does_not_discard_accepted_job(self):
        self.assertEqual(self.observe(failure=TimeoutError("route 404 read timed out")), ([], None))
        _, receipt = self.observe(failure=HTTPError("http://127.0.0.1", 404, "Unknown job", {}, None))
        self.assertEqual(receipt["status"], "uncertain")
