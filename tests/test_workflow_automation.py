"""Actual conditional workflow execution through the existing skill/session engine."""
from __future__ import annotations

import time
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
