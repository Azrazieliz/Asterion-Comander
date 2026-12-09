"""Real primary WSS adapter and deterministic mixed-session validation."""
import unittest
from pathlib import Path
from unittest.mock import patch
import httpx
import pytest
from fastapi import HTTPException
from pydantic import ValidationError
from asterion_remote.interaction_sessions import SessionRequest, Step, perform


class MixedSessionTests(unittest.TestCase):
    def test_mixed_requires_explicit_target_for_every_step(self):
        with self.assertRaises(ValidationError):
            SessionRequest(device="mixed",steps=[Step(kind="health")])
        with self.assertRaises(ValidationError):
            SessionRequest(device="phone",steps=[Step(kind="health",device="pc")])
        with self.assertRaises(ValidationError):
            SessionRequest(device="mixed",steps=[Step(kind="assert_package",
                device="pc",text="com.openai.chatgpt")])

    def test_verified_mixed_session_is_valid(self):
        request=SessionRequest(device="mixed",steps=[
            Step(kind="window",device="pc"),
            Step(kind="assert_package",device="phone",text="com.asterion.control"),
            Step(kind="health",device="pc")])
        self.assertEqual(len(request.steps),3)
        self.assertEqual(request.steps[1].device,"phone")

    def test_assert_package_uses_primary_phone_bridge_not_lan(self):
        calls=[]
        def wss(path,method="GET",payload=None,timeout=5.0):
            calls.append((path,method))
            return httpx.Response(200,json={"foreground_package":"com.asterion.control"})
        with patch("asterion_remote.interaction_sessions.phone_request",side_effect=wss):
            result=perform(Step(kind="assert_package",text="com.asterion.control"),"phone")
        self.assertTrue(result["verified"])
        self.assertEqual(calls,[("/ui","GET")])

    def test_wait_package_checks_actual_transition(self):
        count=[0]
        def wss(path,method="GET",payload=None,timeout=5.0):
            count[0]+=1
            return httpx.Response(200,json={"foreground_package":
                "com.asterion.control" if count[0]>=2 else "com.android.launcher"})
        with patch("asterion_remote.interaction_sessions.phone_request",side_effect=wss):
            result=perform(Step(kind="await_package",
                text="com.asterion.control",wait_ms=750),"phone")
        self.assertTrue(result["verified"])
        self.assertGreaterEqual(count[0],2)

    def test_mismatch_does_not_fake_success(self):
        with patch("asterion_remote.interaction_sessions.phone_request",
                   return_value=httpx.Response(200,json={"foreground_package":"com.other"})):
            with self.assertRaises(AssertionError):
                perform(Step(kind="assert_package",
                             text="com.asterion.control"),"phone")

    def test_phone_mutation_uses_primary_adapter_exactly_once(self):
        events=[]
        def wss(path,method="GET",payload=None,timeout=5.0):
            events.append((path,method,payload))
            return httpx.Response(200,json={"ok":True})
        with patch("asterion_remote.interaction_sessions.phone_request",side_effect=wss):
            r=perform(Step(kind="input",payload={"action":"back"}),"phone")
        self.assertEqual(r,{"ok":True,"action":"back"})
        self.assertEqual(events,[("/input","POST",{"action":"back"})])

    def test_unknown_wss_post_outcome_never_replayed(self):
        events=[]
        def uncertain(path,method="GET",payload=None,timeout=5.0):
            events.append((path,method))
            raise HTTPException(503,"native phone outcome unknown")
        with patch("asterion_remote.interaction_sessions.phone_request",side_effect=uncertain):
            with self.assertRaises(HTTPException):
                perform(Step(kind="input",payload={"action":"back"}),"phone")
        self.assertEqual(events,[("/input","POST")])

    def test_session_does_not_build_second_private_lan_client(self):
        source=(Path(__file__).resolve().parents[1]/
                "asterion_remote"/"interaction_sessions.py").read_text("utf8")
        self.assertIn("request as phone_request",source)
        self.assertNotIn("httpx.Client(",source)
        self.assertNotIn("pairing['base_url']+path",source)


if __name__=="__main__":
    unittest.main()


def test_exact_partner_workflow_connects_the_launch_to_its_verified_terminal_receipt(monkeypatch,tmp_path):
    import threading
    import time
    import httpx
    import asterion_remote.interaction_sessions as sessions
    package="com.asterion.nexus"
    pairing={"token":"p"*32,"base_url":"http://192.168.1.10:8973"}
    plan=SessionRequest(device="mixed",steps=[
        {"device":"phone","kind":"partner_invoke","payload":{"package":package,
            "action":"catalog.inspect","arguments":{"asset":"owner-selected"}}},
        {"device":"phone","kind":"await_partner_operation","wait_ms":600,"depends_on":[0],"payload":{"from_step":0}},
    ])
    calls=[]
    def bridge(path,method,payload,**kwargs):
        assert kwargs["expected_pairing"]==pairing
        calls.append((path,method,payload))
        status="accepted" if path.endswith("invoke") else "completed"
        return httpx.Response(200,json={"package":package,"request_id":payload["request_id"],
            "ok":True,"status":status,"result":{"request_id":payload["request_id"],"status":status}})
    monkeypatch.setattr(sessions,"phone_request",bridge)
    cancel=threading.Event()
    monkeypatch.setenv("ASTERION_DIAGNOSTIC_ROOT",str(tmp_path))
    sessions.session_journal.reserve("f"*32,"mixed",2)
    sessions.session_journal.progress("f"*32,state="running")
    started=sessions._perform_partner(plan.steps[0],"f"*32,0,[],pairing,cancel,time.monotonic()+2,None)
    assert started["status"]=="accepted" and not started["completion_verified"]
    done=sessions._perform_partner(plan.steps[1],"f"*32,1,[{"observation":started}],pairing,
                                  cancel,time.monotonic()+2,None)
    assert done["completion_verified"] and done["request_id"]==started["request_id"]
    reference=sessions.status("f"*32)["partner_operations"][0]
    assert reference["state"]=="completed" and reference["request_id"]==done["request_id"]
    assert calls[0][:2]==("/app-bridge/invoke","POST")
    assert calls[1]==("/app-bridge/operation","POST",
                     {"package":package,"request_id":started["request_id"],"cancel":False})


def test_partner_launch_without_exact_echo_is_not_retryable(monkeypatch,tmp_path):
    import threading
    import time
    import httpx
    import asterion_remote.interaction_sessions as sessions
    stage=Step(kind="partner_invoke",payload={"package":"com.asterion.nexus","action":"catalog.inspect","arguments":{}})
    def bridge(*args,**kwargs):
        return httpx.Response(200,json={"ok":True,"package":"com.asterion.nexus",
            "request_id":args[2]["request_id"],"status":"completed","result":{"status":"completed"}})
    monkeypatch.setattr(sessions,"phone_request",bridge)
    monkeypatch.setenv("ASTERION_DIAGNOSTIC_ROOT",str(tmp_path))
    sessions.session_journal.reserve("a"*32,"phone",1)
    sessions.session_journal.progress("a"*32,state="running")
    with pytest.raises(sessions.PartnerOutcomeUnknown):
        sessions._perform_partner(stage,"a"*32,0,[],{"token":"p"*32,"base_url":"http://192.168.1.10:8973"},
                                  threading.Event(),time.monotonic()+2,None)
    assert sessions.status("a"*32)["partner_operations"][0]["state"]=="outcome_unknown"


def test_partner_launch_cannot_make_a_workflow_successful_without_its_own_completion_check():
    invoke={"kind":"partner_invoke","payload":{"package":"com.asterion.nexus","action":"catalog.inspect","arguments":{}}}
    with pytest.raises(ValidationError,match="exact dependent completion"):
        SessionRequest(device="phone",steps=[invoke])
    with pytest.raises(ValidationError,match="preceding phone invocation"):
        SessionRequest(device="phone",steps=[{"kind":"health"},
            {"kind":"await_partner_operation","wait_ms":600,"depends_on":[0],"payload":{"from_step":0}}])


def test_reconciliation_observes_original_partner_without_resuming_the_session(monkeypatch,tmp_path):
    import httpx
    import asterion_remote.interaction_sessions as sessions
    journal=sessions.session_journal
    key="e"*32;operation="ctl-"+key+"-1";package="com.asterion.nexus"
    pairing={"token":"p"*32,"base_url":"http://192.168.1.10:8973"}
    monkeypatch.setenv("ASTERION_DIAGNOSTIC_ROOT",str(tmp_path))
    journal.reserve(key,"phone",2);journal.progress(key,state="running")
    journal.record_partner_reference(key,0,package,operation,"reserved",pairing_digest=sessions._partner_pairing_digest(pairing))
    journal.progress(key,state="outcome_unknown")
    monkeypatch.setattr(sessions,"load",lambda:dict(pairing))
    calls=[]
    def bridge(path,method,payload,**_):
        calls.append((path,method,payload))
        return httpx.Response(200,json={"package":package,"request_id":operation,"status":"completed",
            "ok":True,"result":{"request_id":operation,"status":"completed"}})
    monkeypatch.setattr(sessions,"phone_request",bridge)
    pairing["token"]="r"*32
    with pytest.raises(HTTPException) as err:sessions.reconcile_partner_reference(key,0)
    assert err.value.status_code==409 and calls==[]
    pairing["token"]="p"*32
    result=sessions.reconcile_partner_reference(key,0)
    assert result["last_retained_state"]=="completed" and not result["workflow_resumed"]
    assert calls==[("/app-bridge/operation","POST",{"package":package,"request_id":operation,"cancel":False})]
    assert journal.get(key)["state"]=="outcome_unknown"
    assert "pairing_digest" not in journal.partner_references(key)[0]


@pytest.mark.parametrize("stop",["cancel","revoke","conflicting_terminal"])
def test_partner_completion_cannot_advance_a_stopped_or_conflicting_workflow(monkeypatch,tmp_path,stop):
    import threading
    import time
    import asterion_remote.interaction_sessions as sessions
    journal=sessions.session_journal
    key="b"*32;operation="ctl-"+key+"-1";package="com.asterion.nexus"
    pairing={"token":"p"*32}
    monkeypatch.setenv("ASTERION_DIAGNOSTIC_ROOT",str(tmp_path))
    journal.reserve(key,"phone",2);journal.progress(key,state="running")
    journal.record_partner_reference(key,0,package,operation,"reserved",pairing_digest=sessions._partner_pairing_digest(pairing))
    journal.record_partner_reference(key,0,package,operation,"running")
    cancel=threading.Event()
    revoked=False
    def authorize():
        if revoked:raise PermissionError("Workflow authority revoked")
    def bridge(path,method,payload,**_):
        nonlocal revoked
        assert path=="/app-bridge/operation" and method=="POST"
        assert payload=={"package":package,"request_id":operation,"cancel":False}
        if stop=="cancel":cancel.set()
        if stop=="revoke":revoked=True
        if stop=="conflicting_terminal":
            journal.record_partner_reference(key,0,package,operation,"failed")
        return httpx.Response(200,json={"package":package,"request_id":operation,"status":"completed",
            "ok":True,"result":{"request_id":operation,"status":"completed"}})
    monkeypatch.setattr(sessions,"phone_request",bridge)
    observation=Step(kind="await_partner_operation",wait_ms=600,depends_on=[0],payload={"from_step":0})
    error={"cancel":InterruptedError,"revoke":PermissionError,"conflicting_terminal":sessions.PartnerOutcomeUnknown}[stop]
    with pytest.raises(error):
        sessions._perform_partner(observation,key,1,[{"observation":{"package":package,"request_id":operation}}],
            pairing,cancel,time.monotonic()+2,authorize)
    assert journal.partner_reference_authority(key,0)["state"]==("failed" if stop=="conflicting_terminal" else "completed")
    assert journal.get(key)["state"]=="running"


def test_reconciliation_does_not_report_conflicting_exact_receipt_as_verified(monkeypatch,tmp_path):
    import asterion_remote.interaction_sessions as sessions
    journal=sessions.session_journal
    key="c"*32;operation="ctl-"+key+"-1";package="com.asterion.nexus"
    pairing={"token":"p"*32}
    monkeypatch.setenv("ASTERION_DIAGNOSTIC_ROOT",str(tmp_path))
    journal.reserve(key,"phone",2);journal.progress(key,state="running")
    journal.record_partner_reference(key,0,package,operation,"reserved",pairing_digest=sessions._partner_pairing_digest(pairing))
    monkeypatch.setattr(sessions,"load",lambda:pairing)
    def bridge(*args,**kwargs):
        journal.record_partner_reference(key,0,package,operation,"failed")
        return httpx.Response(200,json={"ok":True,"package":package,"request_id":operation,"status":"completed",
            "result":{"request_id":operation,"status":"completed"}})
    monkeypatch.setattr(sessions,"phone_request",bridge)
    evidence=sessions.reconcile_partner_reference(key,0)
    assert evidence["last_retained_state"]=="failed"
    assert evidence["verification"]=="conflicting_partner_terminal_receipt" and "observed_state" not in evidence
    assert evidence["workflow_resumed"] is False


def test_exact_partner_capability_is_read_only_and_pins_later_manual_invocation(monkeypatch,tmp_path):
    import threading
    import time
    import asterion_remote.interaction_sessions as sessions
    from asterion_remote import workflow_automation as automation, phone_bridge
    pkg="com.asterion.nexus";revision="a"*64;key="d"*32
    capability={"package":pkg,"action":"catalog.inspect","intent":"catalog.read","module":"","authority_revision":revision}
    preflight={"kind":"assert_partner_capability","payload":capability}
    operation={"kind":"partner_invoke","depends_on":[0],
        "payload":{"package":pkg,"action":"catalog.inspect","arguments":{},"capability_step":0}}
    wait={"kind":"await_partner_operation","wait_ms":600,"depends_on":[1],"payload":{"from_step":1}}
    plan=SessionRequest(device="phone",steps=[preflight,operation,wait])
    assert automation._workflow_allowed({"definition":{"device":"phone","steps":[preflight]}})
    assert not automation._workflow_allowed({"definition":plan.model_dump()})
    assert automation._needs_exact_phone_pairing({"definition":plan.model_dump()})
    assert phone_bridge._read_only_phone_operation("/app-bridge/capabilities","POST",{"package":pkg})
    assert not phone_bridge._read_only_phone_operation("/app-bridge/capabilities","POST",{"package":pkg,"action":"write"})
    assert not phone_bridge._read_only_phone_operation("/app-bridge/invoke-pinned","POST",{})
    with pytest.raises(ValidationError,match="own capability assertion"):
        SessionRequest(device="phone",steps=[preflight,{**operation,
            "payload":{**operation["payload"],"action":"catalog.other"}},wait])
    calls=[]
    changed=False
    def bridge(path,method,payload,**_):
        calls.append((path,method,payload))
        if path=="/app-bridge/capabilities":
            return httpx.Response(200,json={"package":pkg,"protocol":"asterion.v1",
                "ok":True,"owner_approved":True,"capabilities_available":True,
                "authority_revision":"b"*64 if changed else revision,
                "actions":[{"name":"catalog.inspect","intent":"catalog.read"}]})
        assert path=="/app-bridge/invoke-pinned"
        assert payload["expected_authority_revision"]==revision
        op=payload["request_id"]
        return httpx.Response(200,json={"package":pkg,"request_id":op,"status":"completed","ok":True,
            "result":{"request_id":op,"status":"completed"}})
    monkeypatch.setattr(sessions,"phone_request",bridge)
    monkeypatch.setenv("ASTERION_DIAGNOSTIC_ROOT",str(tmp_path))
    sessions.session_journal.reserve(key,"phone",3)
    sessions.session_journal.progress(key,state="running")
    cancel=threading.Event()
    pair={"token":"p"*32}
    deadline=time.monotonic()+3
    observation=sessions._perform_partner(plan.steps[0],key,0,[],pair,cancel,deadline,None)
    assert observation["verified"] and observation["authority_revision"]==revision
    assert sessions._perform_partner(plan.steps[1],key,1,[{"observation":observation}],pair,cancel,deadline,None)["completion_verified"]
    changed=True
    with pytest.raises(PermissionError,match="authority changed"):
        sessions._perform_partner(plan.steps[0],key,0,[],pair,cancel,deadline,None)
    assert [row[0] for row in calls]==["/app-bridge/capabilities","/app-bridge/invoke-pinned","/app-bridge/capabilities"]
