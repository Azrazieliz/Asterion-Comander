"""Actual durable read-only scanner jobs; isolated host files and fake pairing.

No owner Windows machine, phone, antivirus installation, quarantine or device
action is involved. The real independent recorder and scanner execute.
"""
import hashlib
import json
from pathlib import Path
import time

from fastapi.testclient import TestClient
from asterion_remote import app as desktop, phone_bridge, windows_reverse_rpc
from asterion_remote import windows_security_scan as scans
from asterion_remote.durable_commands import DurableJobs


def setup_scan(tmp_path,monkeypatch):
    root=tmp_path/"authorized";root.mkdir()
    runtime=tmp_path/"runtime";runtime.mkdir()
    state=tmp_path/"pair-state";state.mkdir()
    pairing=state/"phone-pairing.json"
    registered={"base_url":"http://192.168.3.8:8973","token":"phone-fixture-"+("p"*40)}
    pairing.write_text(json.dumps(registered))
    monkeypatch.setattr(phone_bridge,"STATE",pairing)
    monkeypatch.setattr(desktop,"ROOT",root)
    monkeypatch.setattr(desktop,"EXTRA_ROOTS",[])
    monkeypatch.setattr(desktop,"RUNTIME",runtime)
    monkeypatch.setenv("ASTERION_REMOTE_ROOT",str(root))
    monkeypatch.setenv("ASTERION_REMOTE_RUNTIME",str(runtime))
    monkeypatch.setenv("ASTERION_CONTROL_STATE",str(state))
    token="scan-fixture-"+("w"*40)
    monkeypatch.setenv("ASTERION_API_TOKEN",token)
    return root,runtime,pairing,registered,TestClient(desktop.app),{"Authorization":"Bearer "+token}


def wait(client,api,ident,headers):
    deadline=time.monotonic()+12
    while time.monotonic()<deadline:
        receipt=client.get(api+"/"+ident,headers=headers)
        assert receipt.status_code==200,receipt.text
        row=receipt.json()
        if row["phase"] in ("finished","failed","cancelled","outcome_unknown"):
            return row
        time.sleep(.05)
    raise AssertionError("No durable scan terminal status")


def test_durable_scan_actual_bytes_exact_pairing_and_no_replay(tmp_path,monkeypatch):
    root,runtime,pairing,registered,client,headers=setup_scan(tmp_path,monkeypatch)
    original=b"read-only local fixture"
    source=root/"é !.txt";source.write_bytes(original)
    api="/api/v1/phone/file-safety/scans"
    ident="1"*32
    request={"request_id":ident,"path":source.name,"profile":"quick"}
    assert client.post(api,json=request).status_code==401
    issued=client.post(api,json=request,headers=headers)
    assert issued.status_code==200,issued.text
    assert issued.json()["id"]==ident and issued.json()["requested_profile"]=="quick"
    result=wait(client,api,ident,headers)
    assert result["phase"]=="finished" and result["result_verified"] is True
    assert result["replay_allowed"] is False
    assert result["result"]["file_sha256"]==hashlib.sha256(original).hexdigest()
    assert result["result"]["safe_guarantee"] is False and result["result"]["cloud_upload"] is False
    assert source.read_bytes()==original
    assert client.post(api,json=request,headers=headers).json()==result
    assert client.post(api,json={**request,"profile":"deep"},headers=headers).status_code==409
    assert client.post(api+"/"+ident+"/cancel",json={"request_fingerprint":"0"*64},headers=headers).status_code==409
    assert client.get("/api/v1/commands/"+ident,headers=headers).status_code==404
    # A replacement phone registration cannot access the original result.
    pairing.write_text(json.dumps({**registered,"token":"replacement-"+("q"*40)}))
    assert client.get(api+"/"+ident,headers=headers).status_code==404
    pairing.write_text(json.dumps(registered))
    assert client.get(api+"/"+ident,headers=headers).json()==result
    # Changing the result artifact cannot substitute for its recorded digest.
    store=scans.store_for(runtime);record=store.logs/(ident+".scan.json")
    altered=json.loads(record.read_text());altered["result"]["file_sha256"]="f"*64
    record.write_text(json.dumps(altered))
    invalid=client.get(api+"/"+ident,headers=headers).json()
    assert invalid["phase"]=="outcome_unknown" and not invalid["result_verified"] and invalid["result"] is None
    assert windows_reverse_rpc.allowed("POST",api)
    assert windows_reverse_rpc.allowed("GET",api+"/"+ident)
    assert windows_reverse_rpc.allowed("POST",api+"/"+ident+"/cancel")
    assert not windows_reverse_rpc.allowed("POST","/api/v1/v2/security/scan")
    assert not windows_reverse_rpc.allowed("POST","/api/v1/v2/security/quarantine")


def test_unsubmitted_scan_stop_and_changed_source_use_original_recorder(tmp_path,monkeypatch):
    root,runtime,_,_,client,headers=setup_scan(tmp_path,monkeypatch)
    api="/api/v1/phone/file-safety/scans"
    pending=[]
    original_spawn=DurableJobs.spawn
    monkeypatch.setattr(DurableJobs,"spawn",lambda self,kind,key:pending.append((self,kind,key)))
    source=root/"original.txt";source.write_text("before")
    ident="2"*32
    request={"request_id":ident,"path":source.name,"profile":"quick"}
    row=client.post(api,json=request,headers=headers).json()
    assert row["phase"]=="claimed" and len(pending)==1
    assert client.post(api+"/"+ident+"/cancel",json={"request_fingerprint":"0"*64},headers=headers).status_code==409
    withdrawn=client.post(api+"/"+ident+"/cancel",
        json={"request_fingerprint":row["request_fingerprint"]},headers=headers).json()
    assert withdrawn["stop_requested"] and not withdrawn["result_verified"]
    store,kind,key=pending.pop(0)
    original_spawn(store,kind,key)
    stopped=wait(client,api,ident,headers)
    assert stopped["phase"]=="cancelled" and stopped["result"] is None
    assert client.post(api,json=request,headers=headers).json()==stopped and pending==[]
    assert not (store.logs/(ident+".scan.json")).exists()
    changed_id="3"*32
    request2={**request,"request_id":changed_id}
    assert client.post(api,json=request2,headers=headers).json()["phase"]=="claimed"
    source.write_text("different bytes")
    store,kind,key=pending.pop(0)
    original_spawn(store,kind,key)
    changed=wait(client,api,changed_id,headers)
    assert changed["phase"]=="finished" and changed["result_verified"] is True
    assert changed["result"]["ok"] is False and changed["result"]["reason"]=="file_changed_during_scan"
    assert source.read_text()=="different bytes"
