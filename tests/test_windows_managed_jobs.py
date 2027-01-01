"""Scoped native Windows job review exercises the original durable recorder."""
from pathlib import Path
import sys
import time
from fastapi.testclient import TestClient
from asterion_remote import app as desktop
from asterion_remote import windows_reverse_rpc
from asterion_remote.durable_commands import DurableJobs


def test_native_managed_jobs_exact_stop_and_paginated_receipts(tmp_path,monkeypatch):
    store=DurableJobs(tmp_path/"runtime")
    monkeypatch.setattr(desktop,"_command_store",lambda:store)
    token="native-job-test-"+("a"*40)
    monkeypatch.setenv("ASTERION_API_TOKEN",token)
    headers={"Authorization":"Bearer "+token}
    client=TestClient(desktop.app)
    api="/api/v1/phone/managed-jobs"
    # Create synthetic historical receipts solely to verify exact keyset
    # coverage; actual job execution below uses the real recorder/host.
    with store.transaction() as db:
        from asterion_remote.durable_commands import fingerprint
        for n in range(27):
            ident=f"{n+10:032x}"
            spec={"kind":"argv","command":["fixture"],"cwd":str(tmp_path)}
            store.insert(db,ident,fingerprint(spec),spec,"finished")
            db.execute("UPDATE jobs SET exit_code=0 WHERE id=?",(ident,))
    first=client.get(api+"?scope=history",headers=headers).json()
    assert len(first["items"])==24 and first["next_before"]==first["items"][-1]["id"]
    later=client.get(api+"?scope=history&before="+first["next_before"],headers=headers).json()
    assert len(later["items"])==3 and later["next_before"] is None
    assert len({r["id"] for r in first["items"]+later["items"]})==27
    assert all("spec" not in row and "output" not in row for row in first["items"])
    ident="a"*32
    original=store.submit({"kind":"argv","command":[sys.executable,"-c",
        "import time; print('owned fixture',flush=True); time.sleep(8)"],"cwd":str(tmp_path)},ident)
    deadline=time.monotonic()+5
    while time.monotonic()<deadline:
        status=client.get(api+"/"+ident+"?output=1",headers=headers).json()
        if status["phase"]=="running" and "owned fixture" in status.get("output",""):break
        time.sleep(.05)
    assert status["id"]==ident and "owned fixture" in status["output"]
    active=client.get(api+"?scope=active",headers=headers).json()
    assert [row["id"] for row in active["items"]]==[ident]
    hidden=client.get(api+"/"+ident,headers=headers).json()
    assert "output" not in hidden and hidden["request_fingerprint"]==original["request_fingerprint"]
    assert client.get(api+"/"+ident).status_code==401
    assert client.post(api+"/"+ident+"/stop",json={"request_fingerprint":"0"*64},headers=headers).status_code==409
    assert not store.status(ident)["stop_requested"]
    stop=client.post(api+"/"+ident+"/stop",json={"request_fingerprint":original["request_fingerprint"]},headers=headers).json()
    assert stop["id"]==ident and stop["phase"]=="cancelled" and stop["stop_requested"] and stop["ok"]
    assert "output" not in stop
    repeat=client.post(api+"/"+ident+"/stop",json={"request_fingerprint":original["request_fingerprint"]},headers=headers).json()
    assert repeat["phase"]=="cancelled" and repeat["request_fingerprint"]==stop["request_fingerprint"]
    assert not windows_reverse_rpc.allowed("POST","/api/v1/commands")
    assert windows_reverse_rpc.allowed("GET",api+"?scope=history")
    assert windows_reverse_rpc.allowed("GET",api+"/"+ident+"?output=1")
    assert windows_reverse_rpc.allowed("POST",api+"/"+ident+"/stop")
    assert windows_reverse_rpc.allowed("POST","/api/v1/performance/jobs")
