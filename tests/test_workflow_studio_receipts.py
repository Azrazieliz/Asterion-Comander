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
    def lost(_):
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
    def held(data):
        entered.set()
        if not release.wait(5):raise RuntimeError("test admission timeout")
        return actual(data)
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
