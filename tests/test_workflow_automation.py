"""Actual conditional workflow execution through the existing skill/session engine."""
from __future__ import annotations

import time
import threading
from pathlib import Path
from unittest.mock import patch

import pytest
from fastapi import HTTPException
from asterion_remote import workflow_automation as auto, skill_studio as studio
from asterion_remote import interaction_sessions as sessions, session_journal as journal


@pytest.fixture
def env(tmp_path,monkeypatch):
    monkeypatch.setenv("ASTERION_SKILL_STUDIO_ROOT",str(tmp_path/"skills"))
    monkeypatch.setenv("ASTERION_DIAGNOSTIC_ROOT",str(tmp_path/"receipts"))
    monkeypatch.setattr(auto,"_STOP",__import__("threading").Event())
    root=tmp_path/"allowed";root.mkdir()
    def safe(value):
        path=Path(value).resolve()
        if not path.is_relative_to(root):raise HTTPException(403,"outside allowed root")
        return path
    def skill(ident="scheduled-check",steps=None):
        saved=studio.create(ident,"Actual deterministic delayed workflow","pc",
            steps or [{"kind":"wait","wait_ms":10}],5,0)
        studio.approve(saved["id"],saved["sha256"])
        return studio.details(ident)
    def request(entry,ident="a"*32,**kw):
        fields={"id":ident,"skill_id":entry["id"],"sha256":entry["sha256"],
            "version":entry["version"],"approval_ms":entry["approved_ms"],
            "delay_seconds":1,"lifetime_seconds":600,"check_seconds":15,"condition":"time"}
        fields.update(kw)
        return auto.ScheduleRequest(**fields)
    return root,safe,skill,request


def finish(ident,safe):
    for _ in range(400):
        auto.tick(safe)
        row=auto.status(ident)
        if row["state"] in auto.TERMINAL:return row
        time.sleep(.01)
    pytest.fail("native workflow did not reach a durable terminal state")


def test_actual_wait_worker_after_observed_file_and_prerequisite(env):
    root,safe,skill,request=env
    entry=skill()
    # A real durable prerequisite exists but has not completed.
    parent="b"*32
    journal.reserve(parent,"pc",1,"prerequisite-run")
    target=root/"ready"
    plan=request(entry,condition="path_present",path=str(target),prerequisite_session=parent)
    admitted=auto.create(plan,safe)
    auto.tick(safe,now=admitted["next_ms"]-1)
    assert auto.status(plan.id)["receipt"]["observation"]=="not_observed"
    auto.tick(safe,now=admitted["next_ms"])
    observed=auto.status(plan.id)
    assert observed["receipt"]["observation"]=="false"
    target.write_bytes(b"actual ready")
    auto.tick(safe,now=observed["next_ms"])
    waiting=auto.status(plan.id)
    assert waiting["receipt"]["observation"]=="true"
    assert waiting["receipt"]["prerequisite"]=="waiting"
    assert studio.details(entry["id"])["executions"]==0
    journal.progress(parent,state="completed",current_step=1,completed_steps=1,failed_steps=0)
    auto.tick(safe,now=waiting["next_ms"])
    done=finish(plan.id,safe)
    assert done["state"]=="completed",done
    assert done["receipt"]["prerequisite"]=="satisfied"
    run=done["receipt"]["session"]
    assert run["completed_steps"]==1 and run["failed_steps"]==0
    assert sessions.status(run["id"])["results"][0]["observation"]["wait_ms"]==10
    assert auto.create(plan,safe)["state"]=="completed"
    auto.tick(safe,now=waiting["next_ms"]+30000)
    assert studio.details(entry["id"])["executions"]==1


def test_reapproval_and_rollback_cannot_reactivate_old_grant(env):
    root,safe,skill,request=env
    entry=skill()
    plan=request(entry)
    admitted=auto.create(plan,safe)
    studio.revoke(entry["id"])
    studio.approve(entry["id"],entry["sha256"])
    assert studio.details(entry["id"])["approved_ms"]!=entry["approved_ms"]
    auto.tick(safe,now=admitted["next_ms"])
    assert auto.status(plan.id)["state"]=="revoked"
    assert studio.details(entry["id"])["executions"]==0


def test_observation_unknown_and_expiry_do_not_dispatch(env):
    root,safe,skill,request=env
    entry=skill()
    plan=request(entry,condition="path_absent",path=str(root/"missing-parent"/"missing"))
    admitted=auto.create(plan,safe)
    auto.tick(safe,now=admitted["next_ms"])
    row=auto.status(plan.id)
    assert row["state"]=="waiting" and row["receipt"]["observation"]=="unknown"
    auto.tick(safe,now=admitted["expires_ms"])
    assert auto.status(plan.id)["state"]=="expired"
    assert studio.details(entry["id"])["executions"]==0


def test_read_only_reconciliation_after_actual_admission_ack_loss(env,monkeypatch):
    root,safe,skill,request=env
    entry=skill();plan=request(entry)
    admitted=auto.create(plan,safe)
    actual=studio.execute;calls=[]
    def lose(*args,**kwargs):
        calls.append(args)
        actual(*args,**kwargs)
        raise OSError("ack lost")
    monkeypatch.setattr(studio,"execute",lose)
    auto.tick(safe,now=admitted["next_ms"])
    assert auto.status(plan.id)["state"]=="dispatching"
    done=finish(plan.id,safe)
    assert done["state"]=="completed" and len(calls)==1
    assert studio.details(entry["id"])["executions"]==1


def test_retained_claim_without_admission_never_replays(env,monkeypatch):
    root,safe,skill,request=env
    entry=skill();plan=request(entry)
    admitted=auto.create(plan,safe)
    db=auto._db()
    try:
        row=auto._get(db,plan.id)
        claimed=auto._change(db,row,"dispatching",next_ms=0)
    finally:db.close()
    calls=[]
    monkeypatch.setattr(studio,"execute",lambda *a,**kw:calls.append(a))
    monkeypatch.setattr(auto,"_now",lambda:claimed["receipt"]["updated_ms"]+31000)
    auto.tick(safe)
    assert auto.status(plan.id)["state"]=="outcome_unknown"
    assert calls==[]
    assert auto.create(plan,safe)["state"]=="outcome_unknown"


def test_cancel_before_match_and_identity_conflict(env):
    root,safe,skill,request=env
    entry=skill();plan=request(entry)
    admitted=auto.create(plan,safe)
    assert auto.cancel(plan.id)["state"]=="cancelled"
    auto.tick(safe,now=admitted["next_ms"])
    assert studio.details(entry["id"])["executions"]==0
    with pytest.raises(ValueError,match="identity_conflict"):
        auto.create(request(entry,delay_seconds=20),safe)


def test_refuse_unattended_input_and_reserved_manual_request_id(env):
    root,safe,skill,request=env
    entry=skill("manual-only",steps=[{"kind":"input","payload":{"action":"press","key":"a"}}])
    with pytest.raises(PermissionError,match="unattended_input"):
        auto.create(request(entry),safe)
    with pytest.raises(PermissionError,match="reserved_automation"):
        studio.execute(entry["id"],entry["sha256"],"automation-"+"a"*32)


def test_bound_path_redirection_becomes_unknown(env):
    root,safe,skill,request=env
    entry=skill()
    source=root/"original";source.write_bytes(b"data")
    alternative=root/"other";alternative.write_bytes(b"other")
    plan=request(entry,condition="path_present",path=str(source))
    admitted=auto.create(plan,safe)
    def changed(value):
        if Path(value)==source:return alternative
        return safe(value)
    auto.tick(changed,now=admitted["next_ms"])
    assert auto.status(plan.id)["receipt"]["observation"]=="unknown"
    assert studio.details(entry["id"])["executions"]==0


def test_disk_condition_reads_real_volume(env):
    root,safe,skill,request=env
    entry=skill()
    # A maximal exact threshold is necessarily above the fixture volume's
    # free byte count. The real observation goes through shutil.disk_usage.
    plan=request(entry,condition="disk_free_at_or_below",path=str(root),free_bytes=(1<<53)-1)
    admitted=auto.create(plan,safe)
    auto.tick(safe,now=admitted["next_ms"])
    assert finish(plan.id,safe)["state"]=="completed"


def wait_for_series_phase(ident,safe,phase):
    for _ in range(400):
        auto.tick(safe)
        row=auto.status(ident)
        if row["state"]==phase:return row
        if row["state"] in auto.TERMINAL:pytest.fail("Unexpected terminal series state: "+row["state"])
        time.sleep(.01)
    pytest.fail("series did not reach "+phase)


def test_real_recurring_occurrences_have_exact_distinct_receipts(env):
    root,safe,skill,request=env
    entry=skill()
    plan=request(entry,max_runs=3,repeat_seconds=60)
    admitted=auto.create(plan,safe)
    auto.tick(safe,now=admitted["next_ms"])
    first=wait_for_series_phase(plan.id,safe,"waiting")
    assert len(first["receipt"]["occurrences"])==1
    assert first["receipt"]["occurrences"][0]["session"]["completed_steps"]==1
    assert first["receipt"]["occurrence"]==2
    assert first["next_ms"]>=first["receipt"]["occurrences"][0]["finished_ms"]+60000
    auto.tick(safe,now=first["next_ms"]-1)
    assert studio.details(entry["id"])["executions"]==1
    # A late poll does not create all missed intervals. Only the next
    # explicitly admitted occurrence may execute.
    auto.tick(safe,now=first["next_ms"]+120000)
    second=wait_for_series_phase(plan.id,safe,"waiting")
    assert len(second["receipt"]["occurrences"])==2 and studio.details(entry["id"])["executions"]==2
    auto.tick(safe,now=second["next_ms"])
    done=finish(plan.id,safe)
    history=done["receipt"]["occurrences"]
    assert done["state"]=="completed" and len(history)==3
    assert [r["index"] for r in history]==[1,2,3]
    assert len({r["request_id"] for r in history})==3
    assert len({r["session"]["id"] for r in history})==3
    assert all(r["state"]=="completed" and r["session"]["failed_steps"]==0 for r in history)
    assert studio.details(entry["id"])["executions"]==3
    assert auto.create(plan,safe)["receipt"]["occurrences"]==history


def test_recurrence_requires_fresh_matching_observation_and_revocation_stops(env):
    root,safe,skill,request=env
    entry=skill()
    target=root/"ready";target.write_text("first",encoding="utf-8")
    plan=request(entry,max_runs=3,repeat_seconds=60,condition="path_present",path=str(target))
    admitted=auto.create(plan,safe)
    auto.tick(safe,now=admitted["next_ms"])
    first=wait_for_series_phase(plan.id,safe,"waiting")
    target.unlink()
    auto.tick(safe,now=first["next_ms"])
    waiting=auto.status(plan.id)
    assert waiting["receipt"]["observation"]=="false"
    assert studio.details(entry["id"])["executions"]==1
    studio.revoke(entry["id"])
    studio.approve(entry["id"],entry["sha256"])
    target.write_text("second",encoding="utf-8")
    auto.tick(safe,now=waiting["next_ms"])
    stopped=auto.status(plan.id)
    assert stopped["state"]=="revoked"
    assert len(stopped["receipt"]["occurrences"])==1


def test_cancel_after_real_completion_before_reconciliation_stops_series(env):
    root,safe,skill,request=env
    entry=skill()
    plan=request(entry,max_runs=3,repeat_seconds=60)
    admitted=auto.create(plan,safe)
    auto.tick(safe,now=admitted["next_ms"])
    # Do not let the automation reconcile the finished native session yet.
    for _ in range(400):
        result=studio.execution_receipt(entry["id"],entry["sha256"],"automation-"+plan.id)
        if result and result["state"]=="completed":break
        time.sleep(.01)
    else:pytest.fail("native occurrence did not finish")
    row=auto.cancel(plan.id)
    assert row["state"]=="cancelled"
    assert row["receipt"]["occurrences"][0]["state"]=="completed"
    assert row["receipt"]["cancellation_requested"]
    auto.tick(safe,now=admitted["expires_ms"]-1000)
    assert studio.details(entry["id"])["executions"]==1


def test_series_stops_after_failed_native_assertion(env,monkeypatch):
    root,safe,skill,request=env
    entry=skill("failed-assertion",steps=[{"kind":"assert_window","text":"fixture expected"}])
    monkeypatch.setattr(sessions,"perform",lambda *a,**kw:{"verified":False})
    plan=request(entry,max_runs=3,repeat_seconds=60)
    admitted=auto.create(plan,safe)
    auto.tick(safe,now=admitted["next_ms"])
    done=finish(plan.id,safe)
    assert done["state"]=="failed"
    assert len(done["receipt"]["occurrences"])==1
    assert done["receipt"]["occurrences"][0]["session"]["failed_steps"]==1
    auto.tick(safe,now=admitted["expires_ms"]-1000)
    assert studio.details(entry["id"])["executions"]==1


def test_legacy_single_run_fingerprint_and_recurring_bounds(env):
    root,safe,skill,request=env
    entry=skill()
    plan=request(entry)
    admitted=auto.create(plan,safe)
    assert "max_runs" not in admitted["definition"]
    assert auto.create(request(entry,max_runs=1),safe)["id"]==plan.id
    from pydantic import ValidationError
    for extra in ({"max_runs":2},{"max_runs":1,"repeat_seconds":60},
                  {"max_runs":33,"repeat_seconds":60},{"max_runs":2,"repeat_seconds":59},
                  {"max_runs":2,"repeat_seconds":600}):
        with pytest.raises(ValidationError):request(entry,**extra)


def test_condition_is_reobserved_at_actual_dispatch_boundary(env,monkeypatch):
    root,safe,skill,request=env
    entry=skill()
    target=root/"ready";target.write_text("first",encoding="utf-8")
    plan=request(entry,condition="path_present",path=str(target))
    admitted=auto.create(plan,safe)
    real=auto._observation;observations=[]
    def disappearing(definition,safe_path):
        value=real(definition,safe_path)
        observations.append(value)
        if len(observations)==1:target.unlink()
        return value
    monkeypatch.setattr(auto,"_observation",disappearing)
    auto.tick(safe,now=admitted["next_ms"])
    row=auto.status(plan.id)
    assert observations==["true","false"]
    assert row["state"]=="waiting" and row["receipt"]["observation"]=="false"
    assert studio.details(entry["id"])["executions"]==0
    target.write_text("second",encoding="utf-8")
    auto.tick(safe,now=row["next_ms"])
    assert finish(plan.id,safe)["state"]=="completed"


def test_automation_expires_during_final_observation_without_dispatch(env,monkeypatch):
    root,safe,skill,request=env
    entry=skill();plan=request(entry)
    admitted=auto.create(plan,safe)
    real=auto._observation;count=[]
    def delayed(definition,safe_path):
        value=real(definition,safe_path);count.append(value)
        if len(count)==2:monkeypatch.setattr(auto,"_now",lambda:admitted["expires_ms"])
        return value
    monkeypatch.setattr(auto,"_observation",delayed)
    auto.tick(safe,now=admitted["next_ms"])
    row=auto.status(plan.id)
    assert count==["true","true"]
    assert row["state"]=="expired" and studio.details(entry["id"])["executions"]==0


def test_pause_waiting_preserves_deadline_and_requires_fresh_observation(env):
    root,safe,skill,request=env
    entry=skill();target=root/"ready"
    target.write_text("present")
    plan=request(entry,condition="path_present",path=str(target))
    admitted=auto.create(plan,safe)
    paused=auto.pause(plan.id)
    assert paused["state"]=="paused" and paused["expires_ms"]==admitted["expires_ms"]
    auto.tick(safe,now=admitted["next_ms"]+1000)
    assert studio.details(entry["id"])["executions"]==0
    target.unlink()
    resumed=auto.resume(plan.id)
    assert resumed["state"]=="waiting" and resumed["receipt"]["observation"]=="not_observed"
    auto.tick(safe,now=resumed["next_ms"])
    waiting=auto.status(plan.id)
    assert waiting["receipt"]["observation"]=="false"
    target.write_text("present again")
    auto.tick(safe,now=waiting["next_ms"])
    assert finish(plan.id,safe)["state"]=="completed"
    assert studio.details(entry["id"])["executions"]==1


def test_pause_after_active_occurrence_retains_receipt_and_distinct_resume(env):
    root,safe,skill,request=env
    entry=skill();plan=request(entry,max_runs=2,repeat_seconds=60)
    admitted=auto.create(plan,safe)
    auto.tick(safe,now=admitted["next_ms"])
    row=auto.pause(plan.id)
    for _ in range(400):
        auto.tick(safe)
        row=auto.status(plan.id)
        if row["state"]=="paused":break
        time.sleep(.01)
    assert row["state"]=="paused",row
    assert row["receipt"]["occurrences"][0]["state"]=="completed"
    assert row["receipt"]["occurrence"]==2
    assert row["receipt"]["execution_request_id"]=="automation-"+plan.id+"-2"
    auto.tick(safe,now=row["next_ms"]+1000)
    assert studio.details(entry["id"])["executions"]==1
    resumed=auto.resume(plan.id)
    auto.tick(safe,now=resumed["next_ms"])
    done=finish(plan.id,safe)
    assert done["state"]=="completed"
    assert len(done["receipt"]["occurrences"])==2
    assert studio.details(entry["id"])["executions"]==2


@pytest.mark.parametrize(("stop","expected"),[("pause","paused"),("cancel","cancelled")])
def test_owner_stop_retires_waiting_claim_before_slow_observation_completes(env,monkeypatch,stop,expected):
    _,safe,skill,request=env
    entry=skill();plan=request(entry)
    admitted=auto.create(plan,safe)
    waiting=threading.Event();release=threading.Event();done=threading.Event()
    real=auto._observation;count=[];errors=[];reply=[]
    def slow_observation(definition,safe_path):
        count.append(True)
        if len(count)==2:
            waiting.set()
            assert release.wait(5)
        return real(definition,safe_path)
    monkeypatch.setattr(auto,"_observation",slow_observation)
    def tick():
        try:auto.tick(safe,now=admitted["next_ms"])
        except BaseException as error:errors.append(error)
    def stop_job():
        try:reply.append(getattr(auto,stop)(plan.id))
        except BaseException as error:errors.append(error)
        finally:done.set()
    ticking=threading.Thread(target=tick);owner=threading.Thread(target=stop_job)
    ticking.start()
    try:
        assert waiting.wait(3)
        owner.start()
        assert done.wait(2), "owner stop waited behind the scheduler's OS observation"
        assert not errors and reply[0]["state"]==expected
    finally:
        release.set();ticking.join(5)
        if owner.ident is not None:owner.join(5)
    assert not errors and not ticking.is_alive() and not owner.is_alive()
    assert auto.status(plan.id)["state"]==expected
    assert studio.details(entry["id"])["executions"]==0


def test_paused_grant_revocation_expiry_and_cancellation(env):
    root,safe,skill,request=env
    entry=skill()
    a=auto.create(request(entry,ident="a"*32),safe)
    b=auto.create(request(entry,ident="b"*32),safe)
    c=auto.create(request(entry,ident="c"*32),safe)
    for row in (a,b,c):assert auto.pause(row["id"])["state"]=="paused"
    assert auto.cancel(c["id"])["state"]=="cancelled"
    auto.tick(safe,now=a["expires_ms"])
    assert auto.status(a["id"])["state"]=="expired"
    assert auto.resume(a["id"])["state"]=="expired"
    assert auto.resume(c["id"])["state"]=="cancelled"
    d=auto.create(request(entry,ident="d"*32),safe)
    auto.pause(d["id"])
    studio.revoke(entry["id"])
    assert auto.resume(d["id"])["state"]=="revoked"
    assert studio.details(entry["id"])["executions"]==0


def test_replaced_directory_cannot_satisfy_an_existing_file_condition(env):
    root,safe,skill,request=env
    folder=root/"watch"
    folder.mkdir()
    target=folder/"finished"
    entry=skill()
    plan=request(entry,condition="path_present",path=str(target))
    admitted=auto.create(plan,safe)
    old=root/"original"
    folder.rename(old)
    folder.mkdir()
    target.write_bytes(b"belongs to a different directory")
    auto.tick(safe,now=admitted["next_ms"])
    status=auto.status(plan.id)
    assert status["state"]=="waiting" and status["receipt"]["observation"]=="unknown"
    assert studio.details(entry["id"])["executions"]==0


def test_status_is_accessible_while_condition_worker_is_stalled(env,monkeypatch):
    root,safe,skill,request=env
    entry=skill()
    plan=request(entry)
    admitted=auto.create(plan,safe)
    entered=threading.Event()
    release=threading.Event()
    readback=threading.Event()
    result={}
    def wait_on_volume(*_):
        entered.set()
        release.wait(5)
        return "unknown"
    def read():
        result.update(status=auto.status(plan.id),listing=auto.list_schedules())
        readback.set()
    monkeypatch.setattr(auto,"_observation",wait_on_volume)
    worker=threading.Thread(target=auto.tick,args=(safe,),kwargs={"now":admitted["next_ms"]},daemon=True)
    reader=threading.Thread(target=read,daemon=True)
    worker.start()
    try:
        assert entered.wait(1)
        reader.start()
        assert readback.wait(1)
        assert result["status"]["state"]=="waiting"
        assert result["listing"]["items"][0]["id"]==plan.id
    finally:
        release.set()
        worker.join(2)
        if reader.ident is not None:reader.join(2)


def test_presence_condition_at_authorized_root_does_not_read_external_parent(env,monkeypatch):
    root,safe,skill,request=env
    entry=skill()
    checked=[]
    actual=auto._directory_identity
    def observe(path):
        checked.append(path)
        assert path==root
        return actual(path)
    monkeypatch.setattr(auto,"_directory_identity",observe)
    plan=request(entry,condition="path_present",path=str(root))
    admitted=auto.create(plan,safe)
    db=auto._db()
    try:bound=auto._get(db,plan.id)["definition"]
    finally:db.close()
    assert "condition_anchor" not in admitted["definition"]
    assert auto._observation(bound,safe)=="true" and checked==[root,root]


def test_revoking_saved_approval_stops_remaining_steps_without_replaying_the_first(env,monkeypatch):
    _,safe,skill,request=env
    entry=skill(steps=[{"kind":"health"},{"kind":"health"}])
    plan=request(entry)
    admitted=auto.create(plan,safe)
    began=threading.Event()
    release=threading.Event()
    calls=[]
    def real_boundary(step,device,**_):
        calls.append((step.kind,device))
        began.set()
        assert release.wait(5)
        return {"ok":True}
    monkeypatch.setattr(sessions,"perform",real_boundary)
    auto.tick(safe,now=admitted["next_ms"])
    try:
        assert began.wait(2)
        studio.revoke(entry["id"])
    finally:release.set()
    record=finish(plan.id,safe)
    assert record["state"]=="failed"
    receipt=record["receipt"]["session"]
    assert receipt["completed_steps"]==1 and receipt["failure_class"]=="WorkflowApprovalChanged"
    assert calls==[("health","pc")]


def test_expired_scheduled_authority_cannot_admit_a_fresh_session(env):
    _,_,skill,_=env
    entry=skill()
    request_id="automation-"+"f"*32
    with pytest.raises(TimeoutError,match="WorkflowAuthorizationExpired"):
        studio.execute(entry["id"],entry["sha256"],request_id,expected_version=entry["version"],
            expected_approval_ms=entry["approved_ms"],authority_expires_ms=1)
    assert studio.execution_receipt(entry["id"],entry["sha256"],request_id) is None


def test_durable_stop_blocks_next_dispatch_even_without_scheduler_reconciliation(env,monkeypatch):
    _,safe,skill,request=env
    entry=skill(steps=[{"kind":"health"},{"kind":"health"}])
    plan=request(entry,max_runs=2,repeat_seconds=60)
    admitted=auto.create(plan,safe)
    began=threading.Event()
    release_step=threading.Event()
    scheduler_occupied=threading.Event()
    release_scheduler=threading.Event()
    calls=[]
    def first_step(step,device,**_):
        calls.append((step.kind,device))
        began.set()
        assert release_step.wait(4)
        return {"ok":True}
    def occupy_scheduler():
        with auto._LOCK:
            scheduler_occupied.set()
            release_scheduler.wait(4)
    monkeypatch.setattr(sessions,"perform",first_step)
    auto.tick(safe,now=admitted["next_ms"])
    run=auto.status(plan.id)["receipt"]["session"]
    occupied=threading.Thread(target=occupy_scheduler,daemon=True)
    occupied.start()
    try:
        assert began.wait(2)
        assert scheduler_occupied.wait(2)
        stop=auto.cancel(plan.id)
        assert stop["receipt"]["cancellation_requested"] is True
        assert stop["state"]=="running"
        assert not stop["receipt"].get("cancel_dispatched")
        release_step.set()
        for _ in range(200):
            receipt=journal.get(run["id"])
            if receipt["state"] in auto.TERMINAL:break
            time.sleep(.01)
        assert receipt["state"]=="cancelled"
        assert receipt["failure_class"]=="WorkflowOccurrenceCancelled"
        assert receipt["completed_steps"]==1 and receipt["failed_steps"]==0
        assert calls==[("health","pc")]
    finally:
        release_step.set()
        release_scheduler.set()
        occupied.join(2)
    result=finish(plan.id,safe)
    assert result["state"]=="cancelled" and len(result["receipt"]["occurrences"])==1
    assert result["receipt"]["session"]["completed_steps"]==1
    assert studio.details(entry["id"])["executions"]==1


def test_stop_after_durable_claim_before_skill_admission_is_definitive(env,monkeypatch):
    _,safe,skill,request=env
    entry=skill()
    plan=request(entry)
    admitted=auto.create(plan,safe)
    actual=studio.execute
    def retire_claim(*args,**kwargs):
        stop=auto.cancel(plan.id)
        assert stop["state"]=="dispatching" and stop["receipt"]["cancellation_requested"]
        return actual(*args,**kwargs)
    monkeypatch.setattr(studio,"execute",retire_claim)
    auto.tick(safe,now=admitted["next_ms"])
    receipt=auto.status(plan.id)
    assert receipt["state"]=="cancelled"
    assert receipt["receipt"]["error"]=="cancelled_before_session_admission"
    assert studio.execution_receipt(entry["id"],entry["sha256"],
        receipt["receipt"]["execution_request_id"]) is None
    assert studio.details(entry["id"])["executions"]==0


def test_unexpired_reserved_skill_run_requires_live_occurrence_authority(env):
    _,_,skill,_=env
    entry=skill()
    request_id="automation-"+"e"*32
    with pytest.raises(PermissionError,match="WorkflowOccurrenceAuthorityRequired"):
        studio.execute(entry["id"],entry["sha256"],request_id,expected_version=entry["version"],
            expected_approval_ms=entry["approved_ms"],authority_expires_ms=auto._now()+60000)
    assert studio.execution_receipt(entry["id"],entry["sha256"],request_id) is None


def test_recurring_automation_cannot_adopt_receipt_from_different_approval(env,monkeypatch):
    _,safe,skill,request=env
    entry=skill()
    plan=request(entry,max_runs=2,repeat_seconds=60)
    admitted=auto.create(plan,safe)
    auto.tick(safe,now=admitted["next_ms"])
    run=auto.status(plan.id)["receipt"]
    assert run["session"] is not None
    db=studio._db()
    try:db.execute("UPDATE skill_runs SET approval_ms=approval_ms+1 WHERE request_id=?",(run["execution_request_id"],))
    finally:db.close()
    stopped=finish(plan.id,safe)
    assert stopped["state"]=="outcome_unknown" and stopped["receipt"]["session"] is None
    assert stopped["receipt"]["error"]=="workflow_receipt_binding_conflict"
    assert len(stopped["receipt"]["occurrences"])==1
    assert studio.details(entry["id"])["executions"]==1


@pytest.mark.parametrize(("exit_after", "expected", "count"), [
    ("completed", "completed", 2),
    ("first_step", "outcome_unknown", 1),
])
def test_worker_process_loss_reconciles_exact_execution_without_replay(env, exit_after, expected, count):
    """Stop only a disposable test worker; the replacement uses the real SQLite receipts."""
    import json
    import subprocess
    import sys

    _, safe, skill, request = env
    # Native wait steps only: this PC fixture must not send input or access any device.
    entry = skill("restart-probe", steps=[
        {"kind": "wait", "wait_ms": 10},
        {"kind": "wait", "wait_ms": 3000 if exit_after == "first_step" else 10},
    ])
    plan = request(entry)
    admitted = auto.create(plan, safe)
    worker = """
import json, os, sys, time
from asterion_remote import workflow_automation as auto, skill_studio as studio
plan, due, skill, moment = sys.argv[1:]
def no_path(_):
    raise AssertionError('time-only occurrence must not observe a filesystem path')
auto.tick(no_path, now=int(due))
deadline = time.monotonic() + 8
while time.monotonic() < deadline:
    items = studio.runs(skill)['items']
    if items:
        run = items[0]['session']
        if (moment == 'completed' and run['state'] == 'completed') or (
            moment == 'first_step' and run['state'] == 'running' and run['completed_steps'] == 1
        ):
            print(json.dumps({'id': run['id'], 'count': run['completed_steps']}), flush=True)
            os._exit(73)
    time.sleep(.005)
raise AssertionError('requested real journal transition not witnessed')
"""
    witness = subprocess.run(
        [sys.executable, "-c", worker, plan.id, str(admitted["next_ms"]), entry["id"], exit_after],
        cwd=Path(__file__).resolve().parents[1], capture_output=True, text=True, timeout=15,
    )
    assert witness.returncode == 73, witness.stderr
    before = json.loads(witness.stdout)
    assert before["count"] == count
    for _ in range(3):
        auto.tick(safe)
        restored = auto.status(plan.id)
        assert restored["state"] == expected
        receipt = restored["receipt"]["session"]
        assert receipt["id"] == before["id"] and receipt["completed_steps"] == count
        assert receipt["source"] == "durable_worker_receipt" and receipt["replay_allowed"] is False
    assert len(studio.runs(entry["id"])["items"]) == 1 and studio.details(entry["id"])["executions"] == 1
