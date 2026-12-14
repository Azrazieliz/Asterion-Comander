"""Isolated API receipt faults; subprocess launch is deliberately doubled."""
from pathlib import Path
from unittest.mock import patch
import tempfile
import unittest
from fastapi import HTTPException
from asterion_remote import recovery

class RepairOwnershipTests(unittest.TestCase):
    def setUp(self):
        self.temp=tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        root=Path(self.temp.name)
        self.root=root
        (root/"scripts").mkdir()
        (root/"scripts"/"control_full_repair.ps1").touch()
        for name,value in (("ROOT",root),("STATE",root),("REPORT",root/"full-repair.json")):
            ctx=patch.object(recovery,name,value);ctx.start();self.addCleanup(ctx.stop)
        ctx=patch.object(recovery.subprocess,"Popen");self.launch=ctx.start();self.addCleanup(ctx.stop)

    def test_exact_history_survives_corrupt_pointer(self):
        request=recovery.RepairRequest(request_id="a"*32)
        receipt=recovery.recovery_start(request)
        recovery.REPORT.write_text("{bad")
        self.assertEqual(recovery.recovery_status(receipt["id"]),receipt)
        self.assertEqual(recovery.recovery_start(request),receipt)
        with self.assertRaises(HTTPException):
            recovery.recovery_start(recovery.RepairRequest())
        self.launch.assert_called_once()

    def test_escalation_requires_exact_affirmative_terminal_predecessor(self):
        first=recovery.recovery_start(recovery.RepairRequest(request_id="b"*32))
        force=recovery.RepairRequest(mode="force",request_id="c"*32,predecessor_id=first["id"],confirm_escalation=True)
        with self.assertRaises(HTTPException):
            recovery.recovery_start(force)
        recovery._write({**first,"phase":"partial","revision":2,"safe_to_escalate":False})
        with self.assertRaises(HTTPException):
            recovery.recovery_start(force)
        recovery._write({**first,"phase":"link_verified","revision":3,"safe_to_escalate":True})
        self.assertEqual(recovery.recovery_start(force)["id"],force.request_id)
        self.assertEqual(self.launch.call_count,2)

    def test_missing_pointer_reconciliation_preserves_exact_chain(self):
        first=recovery.recovery_start(recovery.RepairRequest(request_id="d"*32))
        recovery._write({**first,"phase":"verified","ok":True,"revision":2})
        recovery.REPORT.write_text("corrupt")
        result=recovery.recovery_reconcile(recovery.RepairReconcile(expected_id=first["id"],confirm=True))
        self.assertEqual(result["phase"],"verified")
        self.assertEqual(len(list(self.root.glob("full-repair-preserved-*.json"))),1)

    def test_execution_lock_blocks_new_operation(self):
        with recovery.worker_process_lock(self.root/"repair-execution.lock"):
            with self.assertRaises(HTTPException):
                recovery.recovery_start(recovery.RepairRequest())
        self.launch.assert_not_called()
