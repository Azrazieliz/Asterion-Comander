"""Actual Windows folder engine through the existing private queue dispatcher."""
import hashlib
import json
import time
from pathlib import Path
from urllib.error import URLError

import pytest
from fastapi import HTTPException
from asterion_remote import github_bridge as bridge, github_bridge_git as worker
from asterion_remote import folder_operations as folders


@pytest.fixture
def env(tmp_path,monkeypatch):
    root=tmp_path/"allowed";root.mkdir()
    source=root/"source";source.mkdir()
    (source/"empty").mkdir();(source/"nested").mkdir()
    (source/"nested"/"bytes.bin").write_bytes(b"actual fixture\x00\xff")
    staging=root/"staging";staging.mkdir()
    destination=root/"restored";destination.mkdir()
    def safe(path):
        result=Path(path).resolve()
        if not result.is_relative_to(root):raise HTTPException(403,"outside authorized root")
        return result
    monkeypatch.setenv("ASTERION_DIAGNOSTIC_ROOT",str(tmp_path/"journal"))
    relay=tmp_path/"bridge";relay.mkdir()
    (relay/"commands"/"active").mkdir(parents=True)
    (relay/"results").mkdir()
    monkeypatch.setattr(worker,"ROOT",relay)
    for name in ("sync_remote","ensure_agent","recover_unpublished","health","publish"):
        monkeypatch.setattr(worker,name,lambda *a,**kw:None)
    calls=[];lost=set()
    def pc(path,key,method="GET",body=None,binary=False):
        calls.append((path,method,body))
        if path=="/api/v1/phone/folder-operations" and method=="POST":
            result=folders.start(folders.FolderRequest(**body),safe)
            if body["request_id"] in lost:raise URLError("ack lost")
            return result
        ident=path.split("/")[-1]
        if ident=="cancel":return folders.cancel(path.split("/")[-2],safe)
        return folders.status(ident,safe)
    monkeypatch.setattr(bridge,"pc",pc)
    monkeypatch.setattr(worker,"run",bridge.run)
    def queue(ident,action,source,dest):
        task={"id":ident,"op":"pc_folder_operation_start","params":{"action":action,
            "source_path":str(source),"destination_folder":str(dest)}}
        (relay/"commands"/"active"/(ident+".json")).write_text(json.dumps(task),encoding="utf-8")
        return task
    def receipt(ident):
        return json.loads((relay/"results"/(ident+".json")).read_text(encoding="utf8"))
    def finish(ident):
        for _ in range(500):
            worker.cycle("local")
            row=receipt(ident)
            if row["status"] in ("complete","error","uncertain"):return row
            time.sleep(.01)
        pytest.fail("folder job did not reach a durable terminal state")
    return source,staging,destination,calls,lost,queue,receipt,finish


def test_actual_folder_prepare_restore_and_lost_ack(env):
    source,staging,dest,calls,lost,queue,receipt,finish=env
    prep=queue("prepare-folder-fixture","prepare",source,staging)
    native_id=bridge.folder_operation_request_id(prep);lost.add(native_id)
    worker.cycle("local")
    marker=receipt(prep["id"])
    assert marker["status"]=="accepted" and marker["ok"] is False
    assert marker["result"]=={"id":native_id,"action":"prepare"}
    result=finish(prep["id"])
    assert result["status"]=="complete" and result["ok"] is True,result
    evidence=result["result"]["receipt"]
    archive=Path(evidence["bundle_path"])
    assert archive.is_file() and evidence["files"]==1 and evidence["directories"]==3
    assert evidence["bundle_sha256"]==hashlib.sha256(archive.read_bytes()).hexdigest()
    assert "bundle_signature" not in evidence
    restore=queue("restore-folder-fixture","restore",archive,dest)
    result=finish(restore["id"])
    assert result["ok"] and result["result"]["receipt"]["verified"]
    restored=dest/source.name
    assert (restored/"empty").is_dir()
    assert (restored/"nested"/"bytes.bin").read_bytes()==(source/"nested"/"bytes.bin").read_bytes()
    writes=[entry for entry in calls if entry[1]=="POST"]
    assert len(writes)==2
    assert writes[0][2]["request_id"]==native_id


def test_reconciliation_requires_original_action_and_actual_verified_output(monkeypatch):
    cmd="folder-mismatch-fixture"
    ident=bridge.folder_operation_request_id({"id":cmd})
    marker={"id":cmd,"status":"running","operation":"pc_folder_operation_start",
        "result":{"id":ident,"action":"prepare"},"ok":False}
    valid={"id":ident,"action":"prepare","state":"completed","worker_active":False,
        "phase_bytes":3,"result":{"root":"fixture","files":1,"directories":1,"bytes":3,
            "verified":True,"bundle_bytes":1024,"bundle_path":"D:/allowed/Control-"+ident+".control-folder.zip",
            "bundle_sha256":"a"*64}}
    written=[];calls=[]
    monkeypatch.setattr(worker,"write_result",lambda _,row,**kw:written.append(row) or True)
    monkeypatch.setattr(worker,"run",lambda req,key:calls.append(req) or valid)
    pending=[(Path(cmd+".json"),marker)]
    worker.reconcile_jobs("local",pending,publish_now=False)
    assert written[-1]["ok"]
    for change in ({"verified":False},{"files":True},{"bytes":4},{"bundle_path":"D:/wrong.zip"},
                   {"bundle_sha256":None},{"bundle_sha256":"not-a-digest"}):
        original=valid["result"]
        valid["result"]={**original,**change}
        worker.reconcile_jobs("local",pending,publish_now=False)
        assert not written[-1]["ok"] and written[-1]["status"]=="uncertain"
        valid["result"]=original
    valid["action"]="restore"
    worker.reconcile_jobs("local",pending,publish_now=False)
    assert not written[-1]["ok"]
    assert all(c=={"op":"pc_folder_operation_status","params":{"operation_id":ident}} for c in calls)


def test_folder_request_strict_fields_and_cancel_route(monkeypatch):
    calls=[]
    monkeypatch.setattr(bridge,"pc",lambda *a,**kw:calls.append(a) or {})
    ident="a"*32
    bridge.run({"op":"pc_folder_operation_cancel","params":{"operation_id":ident}},"local")
    assert calls==[("/api/v1/phone/folder-operations/"+ident+"/cancel","local","POST",{})]
    task={"id":"bounded-folder-request","op":"pc_folder_operation_start","params":{
        "action":"prepare","source_path":"D:/source","destination_folder":"D:/dest"}}
    for change in ({"source_path":"bad\npath"},{"phone_path":"/sdcard"},{"request_id":ident},{"action":"delete"}):
        with pytest.raises(ValueError):
            bridge.run({**task,"params":{**task["params"],**change}},"local")
    assert len(calls)==1
