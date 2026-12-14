"""Isolated admission/restart races, independent of live owner processes."""
import asyncio
import unittest
from asterion_remote.restart_guard import RestartGate, RestartAdmission


class RestartGuardTest(unittest.TestCase):
    def test_active_request_blocks_then_exact_drain_closes(self):
        gate=RestartGate()
        receipts=[]
        with gate.activity() as admitted:
            self.assertTrue(admitted)
            self.assertFalse(gate.drain("a",lambda:[],receipts.append)["ready"])
        self.assertTrue(gate.drain("a",lambda:[],receipts.append)["ready"])
        with gate.activity() as admitted:self.assertFalse(admitted)
        self.assertFalse(gate.drain("b",lambda:[],receipts.append)["ready"])
        self.assertFalse(gate.release("b",receipts.append))
        self.assertTrue(gate.release("a",receipts.append))
        self.assertEqual(receipts,["a",None])
        with gate.activity() as admitted:self.assertTrue(admitted)

    def test_unresolved_or_failed_receipt_never_grants_restart(self):
        gate=RestartGate()
        self.assertFalse(gate.drain("a",lambda:["job"],lambda _:None)["ready"])
        def fail(_):raise OSError()
        self.assertFalse(gate.drain("b",lambda:[],fail)["ready"])
        with gate.activity() as admitted:self.assertTrue(admitted)

    def test_release_persistence_failure_stays_closed(self):
        gate=RestartGate()
        gate.drain("a",lambda:[],lambda _:None)
        def fail(_):raise OSError()
        with self.assertRaises(OSError):gate.release("a",fail)
        with gate.activity() as admitted:self.assertFalse(admitted)

    def test_middleware_http_and_websocket_closed(self):
        gate=RestartGate()
        gate.drain("a",lambda:[],lambda _:None)
        async def original(scope,receive,send):
            raise AssertionError("closed admission reached application")
        async def run(kind):
            messages=[]
            async def send(value):messages.append(value)
            await RestartAdmission(original,gate=gate)({"type":kind,"path":"/mutation"},None,send)
            return messages
        self.assertEqual(asyncio.run(run("http"))[0]["status"],503)
        self.assertEqual(asyncio.run(run("websocket"))[0]["code"],1013)
