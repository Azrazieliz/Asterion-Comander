"""Workflow studio admission, version review and actual deterministic worker receipts."""
import time
import threading
import pytest
from asterion_remote import skill_studio as studio, interaction_sessions as sessions, session_journal

@pytest.fixture(autouse=True)
def isolated(monkeypatch,tmp_path):
    monkeypatch.setenv("ASTERION_SKILL_STUDIO_ROOT",str(tmp_path/"skills"))
    monkeypatch.setenv("ASTERION_DIAGNOSTIC_ROOT",str(tmp_path/"receipts"))

def draft(ident="health-check",expected=0,steps=None):
    return studio.create(ident,"Deterministic owner workflow","pc",
        steps or [{"kind":"wait","wait_ms":10}],5,expected)

def terminal(ident):
    for _ in range(200):
        result=sessions.status(ident)
        if result["state"] in {"completed","failed","cancelled","outcome_unknown","timed_out"}:return result
        time.sleep(.01)
    pytest.fail("native session did not finish")

def test_actual_worker_and_durable_version_history():
    saved=draft()
    with pytest.raises(PermissionError):
        studio.execute(saved["id"],saved["sha256"],"run-before-approval")
    studio.approve(saved["id"],saved["sha256"])
    first=studio.execute(saved["id"],saved["sha256"],"run-approved-once")
    result=terminal(first["session"]["id"])
    assert result["state"]=="completed"
    assert result["results"][0]["observation"]["wait_ms"]==10
    second=studio.execute(saved["id"],saved["sha256"],"run-approved-once")
    assert second["reused"] and second["session"]["id"]==first["session"]["id"]
    assert studio.details(saved["id"])["executions"]==1
    assert studio.runs(saved["id"])["items"][0]["session"]["state"]=="completed"
    edited=draft(expected=1,steps=[{"kind":"wait","wait_ms":20}])
    assert edited["version"]==2 and edited["state"]=="draft"
    with pytest.raises(ValueError,match="definition_changed"):
        draft(expected=1)
    with pytest.raises(ValueError,match="request_identity_conflict"):
        studio.execute(edited["id"],edited["sha256"],"run-approved-once")
    with pytest.raises(PermissionError):
        studio.execute(edited["id"],edited["sha256"],"run-new-unapproved")
    restored=studio.rollback(saved["id"],1,edited["sha256"])
    assert restored["version"]==3 and restored["state"]=="draft"
    assert restored["sha256"]==saved["sha256"]
    assert [r["version"] for r in studio.versions(saved["id"])["versions"]]==[3,2,1]

def test_uncertain_admission_is_not_replayed(monkeypatch):
    saved=draft()
    studio.approve(saved["id"],saved["sha256"])
    calls=[]
    def lost(_,**_authority):
        calls.append(True)
        raise OSError("simulated admission failure")
    monkeypatch.setattr(sessions,"start",lost)
    with pytest.raises(OSError):
        studio.execute(saved["id"],saved["sha256"],"lost-admission")
    recovered=studio.execute(saved["id"],saved["sha256"],"lost-admission")
    assert len(calls)==1 and recovered["session"]["state"]=="outcome_unknown"
    assert recovered["session"]["replay_allowed"] is False
    assert studio.runs(saved["id"])["items"][0]["session"]["state"]=="outcome_unknown"

def test_no_cross_skill_receipt_confusion_and_legacy_no_replay():
    one=draft("first-skill")
    two=draft("second-skill")
    for row in (one,two):studio.approve(row["id"],row["sha256"])
    admitted=studio.execute(one["id"],one["sha256"],"shared-request-id")
    terminal(admitted["session"]["id"])
    with pytest.raises(ValueError,match="request_identity_conflict"):
        studio.execute(two["id"],two["sha256"],"shared-request-id")
    session_journal.reserve("legacy-session-id","pc",1,"legacy-request-id")
    with pytest.raises(ValueError,match="prior_unbound_session"):
        studio.execute(two["id"],two["sha256"],"legacy-request-id")

def test_revoke_serializes_with_admission(monkeypatch):
    saved=draft()
    studio.approve(saved["id"],saved["sha256"])
    entered=threading.Event()
    release=threading.Event()
    revoked=threading.Event()
    actual=sessions.start
    def held(data,**authority):
        entered.set()
        if not release.wait(5):raise RuntimeError("test admission timeout")
        return actual(data,**authority)
    monkeypatch.setattr(sessions,"start",held)
    result=[]
    dispatch=threading.Thread(target=lambda:result.append(studio.execute(saved["id"],saved["sha256"],"revoke-race-run")))
    dispatch.start()
    assert entered.wait(5)
    revoke=threading.Thread(target=lambda:(studio.revoke(saved["id"]),revoked.set()))
    revoke.start()
    try:assert not revoked.wait(.05)
    finally:release.set();dispatch.join(5);revoke.join(5)
    assert revoked.is_set() and result
    terminal(result[0]["session"]["id"])
    with pytest.raises(PermissionError):
        studio.execute(saved["id"],saved["sha256"],"after-revocation")


def test_exact_manual_approval_revision_and_reserved_identity(monkeypatch):
    from fastapi import FastAPI
    from fastapi.testclient import TestClient
    from asterion_remote.control_v2_routes import router
    monkeypatch.setenv("ASTERION_API_TOKEN","fixture-owner-"+"a"*40)
    app=FastAPI();app.include_router(router)
    saved=draft()
    studio.approve(saved["id"],saved["sha256"])
    old=studio.details(saved["id"])
    studio.revoke(saved["id"])
    studio.approve(saved["id"],saved["sha256"])
    current=studio.details(saved["id"])
    assert current["manual_execution_contract"]=="exact_version_approval_v1"
    assert old["approved_ms"]!=current["approved_ms"]
    with TestClient(app,headers={"Authorization":"Bearer fixture-owner-"+"a"*40}) as client:
        url="/api/v1/v2/skills/"+saved["id"]+"/run"
        body={"sha256":saved["sha256"],"version":saved["version"],"approval_ms":old["approved_ms"],
              "request_id":"phone-workflow-"+"a"*32}
        assert client.post(url,json=body).status_code==403
        assert studio.details(saved["id"])["executions"]==0
        body["approval_ms"]=current["approved_ms"]
        assert client.post(url,json={**body,"request_id":"automation-"+"a"*32}).status_code==403
        assert client.post(url,json={**body,"approval_ms":None}).status_code==422
        result=client.post(url,json=body)
        assert result.status_code==200,result.text
        admitted=result.json()
        assert admitted["approval_ms"]==current["approved_ms"] and admitted["request_id"]==body["request_id"]
        assert terminal(admitted["session"]["id"])["state"]=="completed"
        history_response=client.get("/api/v1/v2/skills/"+saved["id"]+"/runs").json()
        assert history_response["ok"] and history_response["id"]==saved["id"]
        history=history_response["items"][0]
        assert history["approval_ms"]==body["approval_ms"] and history["request_id"]==body["request_id"]
        assert history["session"]["state"]=="completed"
        second=client.post(url,json={**body,"request_id":"phone-workflow-"+"b"*32}).json()
        assert terminal(second["session"]["id"])["state"]=="completed"
        # Force distinct recency to avoid a wall-clock resolution dependency.
        db=studio._db()
        try:
            db.execute("UPDATE skill_runs SET created_ms=0 WHERE request_id=?",(body["request_id"],))
            db.commit()
        finally:db.close()
        history_url="/api/v1/v2/skills/"+saved["id"]+"/runs"
        assert client.get(history_url,params={"limit":1}).json()["items"][0]["request_id"]!=body["request_id"]
        exact=client.get(history_url,params={"limit":1,"request_id":body["request_id"]}).json()
        assert exact["id"]==saved["id"] and len(exact["items"])==1 and exact["items"][0]["request_id"]==body["request_id"] and exact["items"][0]["session"]["id"]==history["session"]["id"]
        assert client.get(history_url,params={"request_id":"phone-workflow-"+"c"*32}).json()["items"]==[]
        assert client.get(history_url,params={"request_id":"?"}).status_code==422
        assert client.post(url,json={**body,"approval_ms":old["approved_ms"]}).status_code==422
        assert studio.details(saved["id"])["executions"]==2


def test_phone_workflow_cancel_cannot_stop_a_different_run_or_approval(monkeypatch):
    from fastapi import FastAPI
    from fastapi.testclient import TestClient
    from asterion_remote.control_v2_routes import router
    worker=[]
    class HeldPool:
        def submit(self,*job):worker.append(job)
    monkeypatch.setattr(sessions,"_pool",HeldPool())
    monkeypatch.setattr(sessions,"_jobs",{})
    monkeypatch.setattr(sessions,"_cancels",{})
    token="fixture-owner-"+"a"*40
    monkeypatch.setenv("ASTERION_API_TOKEN",token)
    app=FastAPI();app.include_router(router)
    saved=draft()
    studio.approve(saved["id"],saved["sha256"])
    approved=studio.details(saved["id"])
    body={"sha256":saved["sha256"],"version":saved["version"],"approval_ms":approved["approved_ms"]}
    first_request="phone-workflow-"+"a"*32
    other_request="phone-workflow-"+"b"*32
    prefix="/api/v1/v2/skills/"+saved["id"]
    with TestClient(app,headers={"Authorization":"Bearer "+token}) as client:
        first=client.post(prefix+"/run",json={**body,"request_id":first_request}).json()["session"]["id"]
        other=client.post(prefix+"/run",json={**body,"request_id":other_request}).json()["session"]["id"]
        target=prefix+"/runs/"+first_request+"/cancel"
        assert client.post(target,json={**body,"session_id":other}).status_code==409
        assert client.post(target,json={**body,"approval_ms":body["approval_ms"]+1,"session_id":first}).status_code==409
        assert client.post(target,json={**body,"session_id":first,"unsafe_extra":True}).status_code==422
        assert sessions.status(first)["state"]=="queued" and sessions.status(other)["state"]=="queued"
        studio.revoke(saved["id"])
        stopped=client.post(target,json={**body,"session_id":first})
        assert stopped.status_code==200,stopped.text
        assert stopped.json()["cancellation"]["state"]=="cancelling"
        assert sessions.status(other)["state"]=="queued"
        fn,*args=worker[0]
        fn(*args)
        assert sessions.status(first)["state"]=="cancelled"


def test_preexisting_skill_run_table_migrates_without_replaying(tmp_path,monkeypatch):
    import sqlite3
    root=tmp_path/"legacy";root.mkdir()
    monkeypatch.setenv("ASTERION_SKILL_STUDIO_ROOT",str(root))
    with sqlite3.connect(root/"skills.sqlite3") as db:
        db.execute("""CREATE TABLE skill_runs(request_id TEXT PRIMARY KEY,skill_id TEXT NOT NULL,
          sha256 TEXT NOT NULL,version INTEGER NOT NULL,session_request_id TEXT NOT NULL UNIQUE,
          session_id TEXT,created_ms INTEGER NOT NULL)""")
        db.execute("INSERT INTO skill_runs VALUES(?,?,?,?,?,?,?)",("old-request","legacy-skill",
            "a"*64,1,"legacy-native-request",None,0))
    db=studio._db()
    try:
        row=db.execute("SELECT * FROM skill_runs WHERE request_id='old-request'").fetchone()
        assert row["approval_ms"]==0 and row["session_request_id"]=="legacy-native-request"
    finally:db.close()


def test_exact_stop_recovers_native_admission_after_lost_skill_link(monkeypatch):
    worker=[]
    class HeldPool:
        def submit(self,*job):worker.append(job)
    monkeypatch.setattr(sessions,"_pool",HeldPool())
    monkeypatch.setattr(sessions,"_jobs",{})
    monkeypatch.setattr(sessions,"_cancels",{})
    saved=draft()
    studio.approve(saved["id"],saved["sha256"])
    approved=studio.details(saved["id"])
    req="phone-workflow-"+"a"*32
    actual=sessions.start

    def lose_link(data,**authority):
        actual(data,**authority)
        raise OSError("native admission retained, skill link acknowledgement lost")

    monkeypatch.setattr(sessions,"start",lose_link)
    with pytest.raises(OSError):
        studio.execute(saved["id"],saved["sha256"],req,expected_version=saved["version"],
            expected_approval_ms=approved["approved_ms"])
    db=studio._db()
    try:
        row=db.execute("SELECT session_id,session_request_id FROM skill_runs WHERE request_id=?",(req,)).fetchone()
        assert row["session_id"] is None
        internal=row["session_request_id"]
    finally:db.close()
    bound=studio.runs(saved["id"],request_id=req)["items"][0]["session"]
    assert bound["client_request_id"]==internal and bound["state"]=="queued"
    assert studio.execute(saved["id"],saved["sha256"],req)["session"]["id"]==bound["id"]
    assert len(worker)==1
    unrelated=actual(sessions.SessionRequest(device="pc",steps=[{"kind":"wait","wait_ms":10}],timeout_s=5))
    with pytest.raises(ValueError,match="workflow_session_identity_unverified"):
        studio.cancel_exact_run(saved["id"],req,saved["sha256"],saved["version"],approved["approved_ms"],unrelated["id"])
    result=studio.cancel_exact_run(saved["id"],req,saved["sha256"],saved["version"],approved["approved_ms"],bound["id"])
    assert result["cancellation"]=={"ok":True,"state":"cancelling"}
    fn,*args=worker[0]
    fn(*args)
    assert sessions.status(bound["id"])["state"]=="cancelled"
    assert sessions.status(unrelated["id"])["state"]=="queued"


def test_conflicting_nonempty_workflow_link_never_retargets_receipt_or_cancellation(monkeypatch):
    class HeldPool:
        def submit(self,*job):pass
    monkeypatch.setattr(sessions,"_pool",HeldPool())
    monkeypatch.setattr(sessions,"_jobs",{})
    monkeypatch.setattr(sessions,"_cancels",{})
    saved=draft()
    studio.approve(saved["id"],saved["sha256"])
    approval=studio.details(saved["id"])["approved_ms"]
    requests=["phone-workflow-"+letter*32 for letter in ("a","b")]
    ids=[studio.execute(saved["id"],saved["sha256"],req)["session"]["id"] for req in requests]
    db=studio._db()
    try:db.execute("UPDATE skill_runs SET session_id=? WHERE request_id=?",(ids[1],requests[0]))
    finally:db.close()
    receipt=studio.runs(saved["id"],request_id=requests[0])["items"][0]["session"]
    assert receipt["state"]=="outcome_unknown" and receipt["id"] is None and not receipt["replay_allowed"]
    with pytest.raises(studio.WorkflowRunReceiptConflict):
        studio.execution_receipt(saved["id"],saved["sha256"],requests[0])
    for ident in ids:
        with pytest.raises(ValueError):
            studio.cancel_exact_run(saved["id"],requests[0],saved["sha256"],saved["version"],approval,ident)
        assert sessions.status(ident)["state"]=="queued"
