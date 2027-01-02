"""Actual host admission/idle gate tests, with no process restart or device use."""
import asyncio
import json
import os
from pathlib import Path
import tempfile
import threading
import time
import unittest
from unittest.mock import patch

import httpx
from fastapi import FastAPI
from asterion_remote import worker_restart_admission as barrier


class RestartFenceTests(unittest.TestCase):
    def gate(self):
        life={"value":True}
        gate=barrier.RestartAdmission(liveness=lambda owner:life["value"],
                                      worker_identity=lambda:barrier.ProcessIdentity(100,"400"))
        return gate,life

    def test_idle_lease_closes_http_websocket_and_background_admissions(self):
        gate,life=self.gate();owner=barrier.ProcessIdentity(200,"900");ticket="a"*32;scope="b"*64
        entered=threading.Event();resume=threading.Event();out={}
        def probe():
            entered.set();assert resume.wait(2)
            return []
        def take():out.update(gate.acquire(ticket,scope,owner,probe))
        thread=threading.Thread(target=take);thread.start()
        self.assertTrue(entered.wait(2))
        self.assertFalse(gate.enter("background_tick"))
        async def verify():
            app=FastAPI();app.add_middleware(barrier.WorkerAdmissionMiddleware,gate=gate)
            @app.post("/write")
            async def write():return {"ok":True}
            @app.get("/api/v1/health")
            async def health():return {"ok":True}
            async with httpx.AsyncClient(transport=httpx.ASGITransport(app=app),base_url="http://local") as client:
                self.assertEqual((await client.post("/write")).status_code,503)
                self.assertEqual((await client.get("/api/v1/health")).status_code,200)
            sent=[]
            async def sender(message):sent.append(message)
            async def forbidden(*args):raise AssertionError("Closed websocket entered")
            await barrier.WorkerAdmissionMiddleware(forbidden,gate=gate)({"type":"websocket","path":"/api/v1/stream/desktop"},None,sender)
            self.assertEqual(sent[0]["code"],1013)
        asyncio.run(verify())
        resume.set();thread.join(2)
        self.assertEqual(out["state"],"held")
        token=out["lease"]
        self.assertFalse(gate.commit(ticket,scope,owner,"c"*32,lambda:[])["ok"])
        self.assertEqual(gate.commit(ticket,scope,owner,token,lambda:[])["state"],"committed")
        self.assertFalse(gate.release(ticket,scope,owner,token)["ok"])
        self.assertFalse(gate.enter("worker_http"))
        life["value"]=None;gate._last_owner_check=0
        self.assertFalse(gate.enter("worker_http"))
        life["value"]=False;gate._last_owner_check=0
        self.assertFalse(gate.enter("worker_http"))
        self.assertEqual(gate.status(ticket)["finalizer"],"ended")
        # A finalizer that dies before commit can never have issued the stop.
        other,liveness=self.gate();self.assertTrue(other.acquire(ticket,scope,owner,lambda:[])["ok"])
        liveness["value"]=False;other._last_owner_check=0
        self.assertTrue(other.enter("worker_http"));other.leave("worker_http")

    def test_live_request_and_late_thread_hold_admission_until_actual_completion(self):
        gate,_=self.gate();owner=barrier.ProcessIdentity(200,"900")
        async def exercise():
            started=asyncio.Event();finished=asyncio.Event()
            async def handler(scope,receive,send):
                started.set();await finished.wait()
                await send({"type":"http.response.start","status":200,"headers":[]})
                await send({"type":"http.response.body","body":b"done"})
            app=barrier.WorkerAdmissionMiddleware(handler,gate=gate)
            async def send(message):pass
            call=asyncio.create_task(app({"type":"http","method":"POST","path":"/work"},None,send))
            await started.wait()
            self.assertEqual(gate.acquire("a","b",owner,lambda:[])["blockers"][0]["component"],"worker_http")
            finished.set();await call
        asyncio.run(exercise())
        begun=threading.Event();stop=threading.Event()
        def effect():begun.set();stop.wait(2)
        worker=threading.Thread(target=lambda:gate.call("stream_input",effect));worker.start()
        self.assertTrue(begun.wait(2))
        self.assertFalse(gate.acquire("a","b",owner,lambda:[])["ok"])
        stop.set();worker.join(2)
        held=gate.acquire("a","b",owner,lambda:[])
        self.assertTrue(held["ok"])
        reinvestigation=gate.commit("a","b",owner,held["lease"],
            lambda:[{"component":"durable_transfer","state":"unknown"}])
        self.assertFalse(reinvestigation["ok"])
        self.assertTrue(gate.enter("worker_http"));gate.leave("worker_http")

    def test_actual_worker_activity_probe_blocks_real_durable_receipts_and_live_registries(self):
        from asterion_remote import app,durable_commands,native_transfer,native_transfer_batch,folder_operations,interaction_sessions
        from asterion_remote import session_journal,skill_studio,workflow_automation,service_skills,windows_security_scan
        with tempfile.TemporaryDirectory() as temp:
            root=Path(temp)
            with patch.dict(os.environ,ASTERION_DIAGNOSTIC_ROOT=str(root/"diagnostics"),ASTERION_SKILL_STUDIO_ROOT=str(root/"skills")),                 patch.object(app,"RUNTIME",root/"jobs"),patch.object(app,"COMMANDS",{}),                 patch.object(native_transfer,"_cancels",{}),patch.object(native_transfer,"_active_sources",{}),                 patch.object(native_transfer_batch,"_active",{}),patch.object(native_transfer_batch,"_reconciling",{}),                 patch.object(folder_operations,"_active",{}),patch.object(folder_operations,"_recovering",set()),                 patch.object(interaction_sessions,"_cancels",{}):
                self.assertEqual(barrier.activity_probe(),[])
                native_transfer._cancels["file"]=threading.Event()
                native_transfer_batch._active["batch"]=object()
                folder_operations._active["folder"]=threading.Event()
                interaction_sessions._cancels["session"]=threading.Event()
                found={r["component"] for r in barrier.activity_probe()}
                self.assertTrue({"native_transfers","native_batches","folder_operations","native_sessions"}<=found)
                native_transfer._cancels.clear();native_transfer_batch._active.clear();folder_operations._active.clear();interaction_sessions._cancels.clear()
                jobs=durable_commands.DurableJobs(app.RUNTIME)
                scans=windows_security_scan.store_for(app.RUNTIME)
                for store,ident in ((jobs,"a"*32),(scans,"b"*32)):
                    with store.transaction() as db:store.insert(db,ident,"c"*64,{},"claimed")
                db=session_journal._connection()
                try:
                    session_journal._transfer_table(db)
                    session_journal._transfer_batch_table(db)
                    folder_operations._table(db)
                    db.execute("INSERT INTO transfer_receipts VALUES(?,?,?)",("a"*32,"old",json.dumps({"state":"outcome_unknown"})))
                    db.execute("INSERT INTO folder_operations VALUES(?,?,?,?)",("c"*32,"old",0,json.dumps({"state":"completed","publication_intent":{"pending":True}})))
                    db.execute("INSERT INTO transfer_batches VALUES(?,?,?,?)",("b"*32,"old",0,json.dumps({"state":"failed","children":[{"state":"outcome_unknown"}]})))
                finally:db.close()
                db=workflow_automation._db()
                try:
                    db.execute("INSERT INTO workflow_automations VALUES(?,?,?,?,?,?,?,?)",("d"*32,"f",0,"running",0,1,"{}","{}"))
                    service_skills._ensure_table(db)
                    db.execute("INSERT INTO service_skill_runs VALUES(?,?,?,?,?,?,?)",("run","i","running",json.dumps({"state":"running","activeStep":{"step":"x"}}),0,"s","claim"))
                finally:db.close()
                found={r["component"]:r for r in barrier.activity_probe()}
                self.assertEqual(found["durable_managed_commands"]["count"],1)
                self.assertEqual(found["durable_security_scans"]["count"],1)
                self.assertGreaterEqual(found["durable_native_and_folder_receipts"]["count"],3)
                self.assertGreaterEqual(found["durable_skills_automation_and_lab"]["count"],2)
                # Malformed retained evidence is an UNKNOWN blocker, never
                # interpreted as zero live jobs.
                db=session_journal._connection()
                try:db.execute("UPDATE transfer_receipts SET receipt='broken'")
                finally:db.close()
                found={r["component"]:r for r in barrier.activity_probe()}
                self.assertEqual(found["durable_native_and_folder_receipts"]["state"],"unknown")


if __name__=="__main__":unittest.main()
