"""Exact semantic workflow authorization, real admission and receipt reconciliation.
Device dispatch is a recorded fixture; no real phone input is performed.
"""
import json
import time
import threading
import httpx
import pytest
from asterion_remote import interaction_sessions as sessions,workflow_automation as auto,skill_studio as studio,phone_bridge
from test_targeted_input_contract import PAIR,payload,steps

def test_approved_schedule_requires_distinct_dependent_postcondition():
    good={"definition":{"device":"phone","stop_on_error":True,"steps":steps()}}
    assert auto._workflow_allowed(good)
    for change in ([steps()[0]], [{**steps()[0],"payload":{"action":"tap","x":1,"y":1}},*steps()[1:]],
                   [*steps()[:2],{**steps()[2],"depends_on":[]}],
                   [*steps()[:2],{**steps()[2],"payload":payload("observe_view")}],
                   [*steps()[:2],{**steps()[2],"payload":{**steps()[2]["payload"],"expected_update_ms":12346}}],
                   [steps()[0],steps()[0],steps()[2]]):
        assert not auto._workflow_allowed({"definition":{**good["definition"],"steps":change}})
    assert not auto._workflow_allowed({"definition":{**good["definition"],"stop_on_error":False}})

@pytest.fixture
def env(tmp_path,monkeypatch):
    monkeypatch.setenv("ASTERION_SKILL_STUDIO_ROOT",str(tmp_path/"skills"))
    monkeypatch.setenv("ASTERION_DIAGNOSTIC_ROOT",str(tmp_path/"receipts"))
    monkeypatch.setattr(phone_bridge,"STATE",tmp_path/"pair.json")
    phone_bridge.STATE.write_text(json.dumps(PAIR))
    monkeypatch.setattr(auto,"_STOP",threading.Event())
    saved=studio.create("exact-view","Approved exact Android view operation","phone",steps(),10,0)
    studio.approve(saved["id"],saved["sha256"])
    entry=studio.details(saved["id"])
    req=auto.ScheduleRequest(id="d"*32,skill_id=entry["id"],sha256=entry["sha256"],version=entry["version"],
        approval_ms=entry["approved_ms"],condition="time",delay_seconds=1,lifetime_seconds=600,check_seconds=15)
    return req

def finish(env):
    for _ in range(300):
        auto.tick(lambda p:p)
        row=auto.status(env.id)
        if row["state"] in auto.TERMINAL:return row
        time.sleep(.01)
    pytest.fail("scheduled receipt did not reach a terminal state")

def test_real_scheduled_workflow_and_postcondition_receipt(env,monkeypatch):
    calls=[]
    def dispatch(path,method,data,timeout,expected_pairing=None):
        phone_bridge.require_current_pairing(expected_pairing)
        calls.append(data["action"])
        return httpx.Response(200,json={"ok":True})
    monkeypatch.setattr(sessions,"phone_request",dispatch)
    admitted=auto.create(env,lambda p:p)
    assert "phone_pairing_digest" not in admitted["definition"]
    auto.tick(lambda p:p,now=admitted["next_ms"])
    row=finish(env)
    assert row["state"]=="completed",row
    assert calls==["click_view","observe_view"]
    receipt=sessions.status(row["receipt"]["session"]["id"])
    assert receipt["results"][0]["observation"]["target_state_verified"] is False
    assert receipt["results"][2]["observation"]["verified"] is True

def test_unverified_postcondition_stops_approved_series(env,monkeypatch):
    calls=[]
    def dispatch(path,method,data,timeout,expected_pairing=None):
        phone_bridge.require_current_pairing(expected_pairing)
        calls.append(data["action"])
        return httpx.Response(200,json={"ok":data["action"]=="click_view"})
    monkeypatch.setattr(sessions,"phone_request",dispatch)
    admitted=auto.create(env,lambda p:p)
    auto.tick(lambda p:p,now=admitted["next_ms"])
    row=finish(env)
    assert row["state"]=="failed",row
    assert calls==["click_view","observe_view"]

def test_pairing_rotation_revokes_schedule_without_dispatch(env,monkeypatch):
    admitted=auto.create(env,lambda p:p)
    phone_bridge.STATE.write_text(json.dumps({**PAIR,"token":"q"*43}))
    calls=[]
    monkeypatch.setattr(studio,"execute",lambda *a,**kw:calls.append(a))
    auto.tick(lambda p:p,now=admitted["next_ms"])
    assert auto.status(env.id)["state"]=="revoked"
    assert calls==[]
