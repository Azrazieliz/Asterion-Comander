"""Exact target input contract and original pairing binding.
No physical phone input is performed by these tests."""
import json
import threading
import httpx
import pytest
from fastapi import HTTPException
from pydantic import ValidationError
from asterion_remote import interaction_sessions as sessions,phone_bridge,session_journal

PAIR={"base_url":"http://192.168.1.25:8973","token":"p"*43}
PACKAGE="com.example.fixture"

def payload(action="click_view",view="open",text="Open"):
    return {"action":action,"expected_package":PACKAGE,"expected_signer":"a"*64,
            "expected_version_code":42,"expected_update_ms":12345,
            "view_id":PACKAGE+":id/"+view,"text":text}

def steps():
    return [{"kind":"input","payload":payload()},
            {"kind":"wait","wait_ms":10},
            {"kind":"assert_view","payload":payload("observe_view","result","Opened"),"depends_on":[0]}]

def test_exact_target_requires_complete_identity():
    assert phone_bridge.PhoneInput(**payload()).view_id==PACKAGE+":id/open"
    for patch in ({"view_id":"com.other:id/open"},{"expected_version_code":True},
                  {"expected_update_ms":None},{"expected_signer":"a"*63},{"x":0},{"text":" "}):
        with pytest.raises(ValidationError):phone_bridge.PhoneInput(**{**payload(),**patch})
    with pytest.raises(ValidationError):sessions.SessionRequest(device="pc",steps=steps())
    with pytest.raises(ValidationError):sessions.Step(kind="assert_view",payload=payload())

def test_legacy_phone_input_wire_contract_is_unchanged():
    assert phone_bridge.PhoneInput(action="back").model_dump(exclude_none=True)=={"action":"back"}

def test_actual_session_pins_pairing_and_requires_exact_ack(monkeypatch):
    calls=[]
    def invoke(path,method,payload,timeout,expected_pairing=None):
        calls.append((path,method,payload,expected_pairing))
        return httpx.Response(200,json={"ok":True})
    monkeypatch.setattr(sessions,"phone_request",invoke)
    result=sessions.perform(sessions.Step(**steps()[0]),"phone",expected_pairing=PAIR)
    assert result=={"ok":True,"action":"click_view","target_state_verified":False}
    proof=sessions.perform(sessions.Step(**steps()[2]),"phone",expected_pairing=PAIR)
    assert proof["verified"] is True
    assert [r[2]["action"] for r in calls]==["click_view","observe_view"]
    assert all(r[3]==PAIR for r in calls)
    monkeypatch.setattr(sessions,"phone_request",lambda *a,**kw:httpx.Response(200,json={"ok":"true"}))
    with pytest.raises(HTTPException,match="outcome unknown"):
        sessions.perform(sessions.Step(**steps()[0]),"phone",expected_pairing=PAIR)

def test_original_session_pairing_rejects_replaced_phone(tmp_path,monkeypatch):
    monkeypatch.setenv("ASTERION_DIAGNOSTIC_ROOT",str(tmp_path/"receipts"))
    monkeypatch.setattr(phone_bridge,"STATE",tmp_path/"pair.json")
    phone_bridge.STATE.write_text(json.dumps({**PAIR,"token":"r"*43}))
    ident="f"*32
    req=sessions.SessionRequest(device="phone",steps=steps())
    session_journal.reserve(ident,"phone",len(req.steps))
    calls=[]
    monkeypatch.setattr(sessions,"perform",lambda *a,**kw:calls.append(a))
    monkeypatch.setattr(sessions,"_jobs",{ident:{"state":"queued"}})
    sessions.worker(ident,req,threading.Event(),PAIR)
    assert sessions.status(ident)["state"]=="failed"
    assert calls==[]

def test_dispatched_native_rpc_error_is_uncertain(monkeypatch):
    class Native:
        def post(self,*a,**kw):
            return httpx.Response(424,json={"detail":{"state":"phone_tool_error","dispatched":True}})
    monkeypatch.setattr(phone_bridge,"_phone_http",Native())
    with pytest.raises(HTTPException,match="outcome unknown"):
        phone_bridge._request_via_outbound_wss("/input","POST",payload(),9,PAIR["token"])


@pytest.mark.parametrize("code",[302,400,409,500,503,504])
def test_private_lan_input_error_stops_uncertain_session(tmp_path,monkeypatch,code):
    monkeypatch.setenv("ASTERION_DIAGNOSTIC_ROOT",str(tmp_path/"receipts"))
    monkeypatch.setattr(phone_bridge,"load",lambda:dict(PAIR))
    monkeypatch.setattr(phone_bridge,"_request_via_outbound_wss",lambda *a,**kw:None)
    calls=[]
    class Lan:
        def request(self,method,url,**kw):
            calls.append((method,url))
            return httpx.Response(code,text="reply not proving dispatch outcome")
    monkeypatch.setattr(phone_bridge,"_phone_http",Lan())
    ident="b"*32
    req=sessions.SessionRequest(device="phone",stop_on_error=False,steps=[
        steps()[0],{"kind":"health"}])
    session_journal.reserve(ident,"phone",len(req.steps))
    monkeypatch.setattr(sessions,"_jobs",{ident:{"state":"queued"}})
    sessions.worker(ident,req,threading.Event(),PAIR)
    assert sessions.status(ident)["state"]=="outcome_unknown"
    assert session_journal.get(ident)["state"]=="outcome_unknown"
    assert calls==[("POST",PAIR["base_url"]+"/input")]
