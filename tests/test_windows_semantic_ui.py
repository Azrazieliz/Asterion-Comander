"""Semantic protocol tests with fixture UIA evidence, not Windows execution.

The actual Windows PowerShell/.NET helper needs interactive Windows device
qualification. These tests exercise its real paired API, validation, paging,
action ticket/withdrawal and exact one-shot behavior without device access.
"""
import asyncio
import copy
from fastapi.testclient import TestClient
from asterion_remote import app as desktop
from asterion_remote import windows_semantic_ui as semantic
from asterion_remote import windows_reverse_rpc


def element(runtime,pin,actions=(),*,children=False,name="Control",toggle=None):
    return {"runtime":runtime,"pin":pin*64,"pid":42,"name":name,
        "automation_id":"fixture","truncated":False,"control_type":"ControlType.Button",
        "enabled":True,"offscreen":False,"password":False,
        "actions":list(actions),"toggle":toggle,"children":children}


def test_paired_semantic_foreground_paging_and_exact_one_shot_operations(monkeypatch):
    window={"hwnd":"123","pid":42,"process_started":"638900000000000000","runtime":"1,2"}
    root=element("1,2","a",children=True,name="Fixture foreground")
    button=element("3,4","b",["invoke"],name="Apply")
    panel=element("5,6","c",children=True,name="Panel")
    toggle=element("7,8","d",["toggle"],toggle="Off",name="Optional setting")
    calls=[]
    changed=False
    def ui_fixture(query):
        calls.append(copy.deepcopy(query))
        if query["mode"]=="action":
            if changed:return {"kind":"error","submitted":False}
            assert query["window"]==window
            if query["action"]=="invoke":
                assert query["path"]==["3,4"] and query["pin"]=="b"*64
                return {"kind":"action","submitted":True,"effect_verified":False,"observed_toggle":None}
            assert query["path"]==["5,6","7,8"] and query["pin"]=="d"*64
            return {"kind":"action","submitted":True,"effect_verified":True,"observed_toggle":"On"}
        if query["path"]==["5,6"]:
            return {"kind":"observation","window":window,"parent":panel,"children":[toggle],"more":False}
        return {"kind":"observation","window":window,"parent":root,
                "children":[button] if query["after"] is None else [panel],"more":query["after"] is None}

    monkeypatch.setattr(semantic,"_tickets",{})
    monkeypatch.setattr(semantic,"_invoke",ui_fixture)
    token="semantic-fixture-"+("x"*40)
    monkeypatch.setenv("ASTERION_API_TOKEN",token)
    headers={"Authorization":"Bearer "+token}
    client=TestClient(desktop.app)
    observe="/api/v1/phone/windows-ui/observe"
    action="/api/v1/phone/windows-ui/action"
    assert client.post(observe,json={}).status_code==401
    first=client.post(observe,json={},headers=headers).json()
    assert first["source"]=="windows_ui_automation_control_view" and not first["pixel_fallback_used"]
    assert first["window"]["foreground_bound"]
    parent=first["parent"]["ticket"];button_id=first["children"][0]["ticket"]
    assert first["next_after"]==button_id
    assert "pin" not in first["children"][0] and "runtime" not in first["children"][0]
    assert client.post(observe,json={"after":button_id},headers=headers).status_code==422
    assert client.post(action,json={"ticket":button_id,"action":"set_value","value":"forbidden"},headers=headers).status_code==409
    # Another validly scoped identity cannot use the original opaque ticket.
    try:semantic.action(semantic.Action(ticket=button_id,action="invoke"),"Bearer other-original-pairing",engine=ui_fixture)
    except Exception as exc:assert exc.status_code==409
    else:raise AssertionError("Cross-pair ticket accepted")
    applied=client.post(action,json={"ticket":button_id,"action":"invoke"},headers=headers).json()
    assert applied["submitted"] is True and applied["effect_verified"] is False
    assert client.post(action,json={"ticket":button_id,"action":"invoke"},headers=headers).status_code==409
    assert sum(c["mode"]=="action" for c in calls)==1
    # Observe a new original page because the action consumed its exact ticket.
    first=client.post(observe,json={},headers=headers).json()
    page=client.post(observe,json={"ticket":first["parent"]["ticket"],"after":first["next_after"]},headers=headers).json()
    assert page["children"][0]["name"]=="Panel"
    drill=client.post(observe,json={"ticket":page["children"][0]["ticket"]},headers=headers).json()
    assert drill["children"][0]["toggle"]=="Off"
    selected=drill["children"][0]["ticket"]
    changed=True
    assert client.post(action,json={"ticket":selected,"action":"toggle"},headers=headers).status_code==409
    assert client.post(action,json={"ticket":selected,"action":"toggle"},headers=headers).status_code==409
    assert sum(c["mode"]=="action" for c in calls)==2
    changed=False
    drill=client.post(observe,json={"ticket":page["children"][0]["ticket"]},headers=headers).json()
    result=client.post(action,json={"ticket":drill["children"][0]["ticket"],"action":"toggle"},headers=headers).json()
    assert result["effect_verified"] is True and result["observed_toggle"]=="On"
    assert windows_reverse_rpc.allowed("POST",observe) and windows_reverse_rpc.allowed("POST",action)
    assert not windows_reverse_rpc.allowed("POST",action+"/shell")
    invalid=asyncio.run(windows_reverse_rpc.dispatch({"method":"POST","path":action,"bearer":token,
        "body":{"ticket":"a"*32,"action":"shell","command":"forbidden"}},authorized=lambda:True))
    assert invalid["status"]==400


def test_protected_semantic_content_and_mismatched_target_not_exposed(monkeypatch):
    monkeypatch.setattr(semantic,"_tickets",{})
    window={"hwnd":"123","pid":42,"process_started":"638900000000000000","runtime":"1,2"}
    root=element("1,2","a",children=True)
    protected=element("3,4","b",["set_value"],name="incorrect protected label")
    protected["password"]=True
    try:
        semantic.observe(semantic.Observe(),"Bearer local-fixture",engine=lambda _:
             {"kind":"observation","window":window,"parent":root,"children":[protected],"more":False})
    except Exception as exc:assert exc.status_code==502
    else:raise AssertionError("Protected content exposed")
    assert not semantic._tickets
