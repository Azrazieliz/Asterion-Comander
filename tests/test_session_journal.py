"""Crash-safe native Control session receipts: no input/payload leakage or replay."""
import os
import tempfile
import threading
import unittest
import pytest
from unittest.mock import patch

from asterion_remote import session_journal
from asterion_remote import interaction_sessions
from fastapi import HTTPException


class SessionReceiptTests(unittest.TestCase):
    def setUp(self):
        self.temp=tempfile.TemporaryDirectory()
        self.env=patch.dict(os.environ,{"ASTERION_DIAGNOSTIC_ROOT":self.temp.name})
        self.env.start()

    def tearDown(self):
        self.env.stop()
        self.temp.cleanup()

    def test_persists_terminal_receipt_without_user_data(self):
        job,reuse=session_journal.reserve("session-0001","mixed",4,"owner-request-0001")
        self.assertFalse(reuse)
        session_journal.progress(job["id"],state="running",current_step=2,completed_steps=2)
        final=session_journal.progress(job["id"],state="completed",
            current_step=4,completed_steps=4,elapsed_ms=97.4)
        self.assertEqual(final["state"],"completed")
        self.assertEqual(session_journal.get(job["id"])["completed_steps"],4)
        rows=session_journal.recent()
        self.assertEqual(len(rows),1)
        self.assertFalse(rows[0]["inputs_persisted"])
        self.assertFalse(rows[0]["replay_allowed"])

    def test_same_user_request_never_runs_twice(self):
        original,_=session_journal.reserve("session-0002","phone",2,"owner-request-0002")
        replay,reused=session_journal.reserve("session-9999","phone",2,"owner-request-0002")
        self.assertTrue(reused)
        self.assertEqual(replay["id"],original["id"])
        self.assertEqual(len(session_journal.recent()),1)

    def test_after_restart_running_job_becomes_outcome_unknown(self):
        original,_=session_journal.reserve("session-0003","pc",1,"owner-request-0003")
        session_journal.progress(original["id"],state="running")
        with patch.object(session_journal,"_EPOCH","new-worker-epoch"):
            previous=session_journal.get(original["id"])
            self.assertEqual(previous["state"],"outcome_unknown")
            self.assertFalse(previous["replay_allowed"])
            other,reused=session_journal.reserve("session-9998","pc",1,"owner-request-0003")
            self.assertTrue(reused)
            self.assertEqual(other["state"],"outcome_unknown")

    def test_concurrent_reservations_are_atomic(self):
        out=[]
        def task(i):
            out.append(session_journal.reserve("session-%04d"%(i+100),"pc",1,
                                                "owner-request-concurrent")[0]["id"])
        threads=[threading.Thread(target=task,args=(i,)) for i in range(8)]
        for t in threads:t.start()
        for t in threads:t.join(timeout=8)
        self.assertEqual(len(set(out)),1)
        self.assertEqual(len(session_journal.recent()),1)

    def test_invalid_request_id_denied(self):
        with self.assertRaises(ValueError):
            session_journal.reserve("session-0004","pc",1,"../forbidden")

    def test_receipt_filtering_by_id(self):
        session_journal.reserve("session-0005","mixed",1)
        self.assertIsNone(session_journal.get("invalid/id"))
        self.assertEqual(session_journal.get("session-0005")["device"],"mixed")

    def test_failed_postcondition_skips_dependents_and_runs_independent_steps(self):
        req=interaction_sessions.SessionRequest(device="pc",stop_on_error=False,steps=[
            {"kind":"health"},{"kind":"capture","depends_on":[0]},{"kind":"window"}])
        ident="session-task-proof"
        session_journal.reserve(ident,"pc",len(req.steps))
        with patch.object(interaction_sessions,"_jobs",{ident:{"state":"queued"}}), \
                patch.object(interaction_sessions,"perform",side_effect=[{"ok":False},{"ok":True}]) as perform:
            interaction_sessions.worker(ident,req,threading.Event())
            result=interaction_sessions.status(ident)
            self.assertTrue(result["results"][1]["skipped"])
            self.assertEqual([call.args[0].kind for call in perform.call_args_list],["health","window"])
        receipt=session_journal.get(ident)
        self.assertEqual(receipt["state"],"failed")
        self.assertEqual(receipt["completed_steps"],1)
        self.assertEqual(receipt["failed_steps"],2)

    def test_uncertain_input_is_not_replayed_or_followed_by_another_action(self):
        req=interaction_sessions.SessionRequest(device="pc",stop_on_error=False,steps=[
            {"kind":"input","payload":{"action":"click"}},{"kind":"health"}])
        ident="session-unknown-proof"
        session_journal.reserve(ident,"pc",len(req.steps))
        with patch.object(interaction_sessions,"_jobs",{ident:{"state":"queued"}}), \
                patch.object(interaction_sessions,"perform",side_effect=HTTPException(503,"outcome_unknown")) as perform:
            interaction_sessions.worker(ident,req,threading.Event())
            perform.assert_called_once()
        self.assertEqual(session_journal.get(ident)["state"],"outcome_unknown")

    def test_terminal_receipt_cannot_regress(self):
        ident="session-terminal-proof"
        session_journal.reserve(ident,"pc",1)
        session_journal.progress(ident,state="completed",current_step=1,completed_steps=1)
        late=session_journal.progress(ident,state="running",current_step=0)
        self.assertEqual((late["state"],late["completed_steps"]),("completed",1))

    def test_cancel_during_final_step_is_durable_and_retains_result(self):
        req=interaction_sessions.SessionRequest(device="pc",steps=[{"kind":"health"}])
        ident="session-cancel-last"
        session_journal.reserve(ident,"pc",1)
        entered=threading.Event()
        release=threading.Event()
        stop=threading.Event()
        def admitted(*_):
            entered.set()
            if not release.wait(5):raise RuntimeError("test release timeout")
            return {"ok":True}
        with patch.object(interaction_sessions,"_jobs",{ident:{"state":"queued"}}), \
                patch.object(interaction_sessions,"_cancels",{ident:stop}), \
                patch.object(interaction_sessions,"perform",side_effect=admitted):
            worker=threading.Thread(target=interaction_sessions.worker,args=(ident,req,stop))
            worker.start()
            try:
                self.assertTrue(entered.wait(5))
                self.assertEqual(interaction_sessions.cancel(ident)["state"],"cancelling")
                self.assertEqual(session_journal.get(ident)["state"],"cancelling")
                self.assertEqual(interaction_sessions.status(ident)["state"],"cancelling")
                self.assertEqual(interaction_sessions.cancel(ident)["state"],"cancelling")
            finally:
                release.set();worker.join(5)
            self.assertFalse(worker.is_alive())
            self.assertEqual(interaction_sessions.status(ident)["state"],"cancelled")
            receipt=session_journal.get(ident)
            self.assertEqual(receipt["state"],"cancelled")
            self.assertEqual(receipt["completed_steps"],1)

    def test_already_cancelled_session_does_not_dispatch(self):
        req=interaction_sessions.SessionRequest(device="pc",steps=[{"kind":"health"}])
        ident="session-stop-before-start"
        session_journal.reserve(ident,"pc",1)
        stop=threading.Event()
        with patch.object(interaction_sessions,"_jobs",{ident:{"state":"queued"}}), \
                patch.object(interaction_sessions,"_cancels",{ident:stop}), \
                patch.object(interaction_sessions,"perform") as perform:
            interaction_sessions.cancel(ident)
            interaction_sessions.worker(ident,req,stop)
            perform.assert_not_called()
        self.assertEqual(session_journal.get(ident)["state"],"cancelled")


if __name__=="__main__":
    unittest.main()


def test_exact_session_plan_binding_is_atomic_and_legacy_receipts_are_read_only(tmp_path,monkeypatch):
    monkeypatch.setenv("ASTERION_DIAGNOSTIC_ROOT",str(tmp_path))
    request="owner-exact-session"
    first,_=session_journal.reserve("session-hmac-original","pc",1,request,plan_mac="a"*64)
    same,reused=session_journal.reserve("session-hmac-repeat","pc",1,request,plan_mac="a"*64)
    assert reused and same["id"]==first["id"]
    assert session_journal.reserve_if_new(request)["id"]==first["id"]
    with pytest.raises(session_journal.SessionIdentityConflict):
        session_journal.reserve_if_new(request,plan_mac="b"*64)
    with pytest.raises(session_journal.SessionIdentityConflict):
        session_journal.reserve("session-hmac-wrong","pc",1,request,plan_mac="b"*64)
    legacy,_=session_journal.reserve("session-hmac-legacy","pc",1,"owner-legacy-session")
    with pytest.raises(session_journal.SessionIdentityConflict):
        session_journal.reserve_if_new("owner-legacy-session",plan_mac="a"*64)
    assert session_journal.get(legacy["id"])["state"]=="queued"
    assert "plan_mac" not in first


def test_http_session_repeat_does_not_confuse_distinct_action_plans(tmp_path,monkeypatch):
    from fastapi import FastAPI
    from fastapi.testclient import TestClient
    from asterion_remote.native_routes import router
    monkeypatch.setenv("ASTERION_DIAGNOSTIC_ROOT",str(tmp_path))
    auth="owner-private-"+"a"*32
    monkeypatch.setenv("ASTERION_API_TOKEN",auth)
    app=FastAPI();app.include_router(router)
    with TestClient(app,headers={"Authorization":"Bearer "+auth}) as client:
        body={"device":"pc","request_id":"caller-session-exact","steps":[{"kind":"wait","wait_ms":10}]}
        first=client.post("/api/v1/sessions",json=body)
        assert first.status_code==200,first.text
        same=client.post("/api/v1/sessions",json=body)
        assert same.json()["id"]==first.json()["id"] and same.json()["reused"]
        changed=client.post("/api/v1/sessions",json={**body,"steps":[{"kind":"wait","wait_ms":11}]})
        assert changed.status_code==409
        reserved=client.post("/api/v1/sessions",json={**body,"request_id":"skill-"+"a"*32})
        assert reserved.status_code==403
