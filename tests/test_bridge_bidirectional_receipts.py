"""Use the existing bridge dispatcher and receipt reconciliation in both directions."""
from pathlib import Path

import pytest

from asterion_remote import github_bridge as bridge
from asterion_remote import github_bridge_git as worker

ID="a"*32
EXPORT="b"*32
DIGEST="c"*64
DEST=r"D:\approved\example.bin"


def test_bridge_routes_reverse_receive_and_both_resumes(monkeypatch):
    calls=[]
    def pc(path,key,method="GET",body=None,binary=False):
        calls.append((path,method,body,binary))
        return {"id":ID,"status":"queued"}
    monkeypatch.setattr(bridge,"pc",pc)
    bridge.run({"op":"phone_export_list","params":{}},"local")
    bridge.run({"op":"phone_export_receive","params":{"pc_path":DEST,"export_id":EXPORT}},"local")
    bridge.run({"op":"phone_export_resume","params":{"pc_path":DEST,"transfer_id":ID,"export_id":EXPORT}},"local")
    bridge.run({"op":"phone_transfer_resume","params":{"pc_path":DEST,"transfer_id":ID}},"local")
    assert calls==[
        ("/api/v1/phone/exports","GET",None,False),
        ("/api/v1/phone/exports/receive","POST",{"pc_path":DEST,"export_id":EXPORT},False),
        (f"/api/v1/phone/exports/{ID}/resume","POST",{"pc_path":DEST,"export_id":EXPORT},False),
        (f"/api/v1/phone/transfers/{ID}/resume","POST",{"pc_path":DEST},False)]
    for params in ({"pc_path":DEST,"export_id":"../path"},
                   {"pc_path":DEST,"export_id":EXPORT,"phone_path":"/sdcard/private"},
                   {"pc_path":"bad\npath","export_id":EXPORT}):
        with pytest.raises(ValueError):
            bridge.run({"op":"phone_export_receive","params":params},"local")
    assert len(calls)==4


def test_reverse_receipt_requires_verified_actual_destination_and_hash(monkeypatch):
    result={"name":"example.bin","size":500,"sha256":DIGEST,
            "verified":True,"direction":"phone_to_pc"}
    job={"id":ID,"state":"completed","size":500,"bytes_sent":500,"sha256":DIGEST,
         "pc_name":"example.bin","direction":"phone_to_pc","result":result}
    dispatched=[]
    written=[]
    def run(request,key):
        dispatched.append(request)
        return job
    def write(identity,response,**kwargs):
        written.append(response)
        return True
    monkeypatch.setattr(worker,"run",run)
    monkeypatch.setattr(worker,"write_result",write)
    receipt={"id":"receive-request","status":"accepted","operation":"phone_export_resume","result":{"id":ID}}
    worker.reconcile_jobs("local",[(Path("receive-request.json"),receipt)],publish_now=False)
    assert written[-1]["status"]=="complete" and written[-1]["ok"]
    assert written[-1]["result"]["receipt"]==result
    for changes in ({"sha256":"d"*64},{"name":"wrong.bin"},{"verified":False},
                    {"size":499},{"direction":"pc_to_phone"}):
        job["result"]={**result,**changes}
        worker.reconcile_jobs("local",[(Path("receive-request.json"),receipt)],publish_now=False)
        assert not written[-1]["ok"] and written[-1]["status"]=="uncertain"
    assert all(r=={"op":"phone_transfer_status","params":{"transfer_id":ID}} for r in dispatched)


def test_reverse_running_not_completed_or_replayed(monkeypatch):
    calls=[]
    monkeypatch.setattr(worker,"run",lambda request,key: calls.append(request) or {
        "id":ID,"state":"transferring","worker_active":True})
    monkeypatch.setattr(worker,"write_result",lambda *a,**k:pytest.fail("Premature terminal receipt"))
    receipt={"id":"receive-request","status":"accepted","operation":"phone_export_receive","result":{"id":ID}}
    assert worker.reconcile_jobs("local",[(Path("receive-request.json"),receipt)])==[]
    assert calls==[{"op":"phone_transfer_status","params":{"transfer_id":ID}}]


def test_forward_private_queue_identity_is_stable_and_not_caller_rebound(monkeypatch):
    calls=[]
    monkeypatch.setattr(bridge,"pc",lambda *a,**kw:calls.append(a) or {"status":"queued"})
    task={"id":"stable-owner-transfer","op":"phone_transfer_start","params":{"pc_path":DEST}}
    expected=bridge.forward_transfer_request_id(task)
    bridge.run(task,"local")
    bridge.run(task,"local")
    assert calls[0][3]["request_id"]==calls[1][3]["request_id"]==expected
    with pytest.raises(ValueError):
        bridge.run(dict(task,params={"pc_path":DEST,"request_id":"f"*32}),"local")
    assert len(calls)==2


def test_reconcile_forward_running_marker_reads_only_original_job(monkeypatch):
    command="lost-start-marker"
    ident=bridge.forward_transfer_request_id({"id":command})
    result={"verified":True,"name":"fixture.bin","size":4,"sha256":DIGEST,
            "location":"Downloads/Asterion Control/fixture.bin","android_uri":"content://media/1"}
    job={"id":ident,"state":"completed","size":4,"bytes_sent":4,"sha256":DIGEST,
         "direction":"pc_to_phone","worker_active":False,"result":result}
    calls=[];written=[]
    monkeypatch.setattr(worker,"run",lambda task,key:calls.append(task) or job)
    monkeypatch.setattr(worker,"write_result",lambda identity,response,**kw:written.append(response) or True)
    marker={"id":command,"status":"running","operation":"phone_transfer_start","result":{"id":ident},"ok":False}
    worker.reconcile_jobs("local",[(Path(command+".json"),marker)],publish_now=False)
    assert written[-1]["status"]=="complete" and written[-1]["ok"]
    assert calls==[{"op":"phone_transfer_status","params":{"transfer_id":ident}}]
    job["result"]=dict(result,sha256="e"*64)
    worker.reconcile_jobs("local",[(Path(command+".json"),marker)],publish_now=False)
    assert written[-1]["status"]=="uncertain" and written[-1]["ok"] is False
    # A running receipt with arbitrary substituted identity is not a probe.
    worker.reconcile_jobs("local",[(Path(command+".json"),dict(marker,result={"id":"f"*32}))],publish_now=False)
    assert len(calls)==2
    assert written[-1]["status"]=="uncertain"


def test_bridge_cycle_lost_forward_ack_keeps_receipt_for_read_only_reconciliation(tmp_path,monkeypatch):
    import json
    from urllib.error import URLError
    monkeypatch.setattr(worker,"ROOT",tmp_path)
    for name in ("sync_remote","ensure_agent","recover_unpublished","health","publish"):
        monkeypatch.setattr(worker,name,lambda *a,**kw:None)
    folder=tmp_path/"commands"/"active";folder.mkdir(parents=True)
    (tmp_path/"results").mkdir()
    command="lost-forward-submission"
    task={"id":command,"op":"phone_transfer_start","params":{"pc_path":DEST}}
    (folder/(command+".json")).write_text(json.dumps(task),encoding="utf-8")
    ident=bridge.forward_transfer_request_id(task)
    calls=[]
    def run(request,key):
        calls.append(request["op"])
        if request["op"]=="phone_transfer_start":
            marker=json.loads((tmp_path/"results"/(command+".json")).read_text())
            assert marker["status"]=="running" and marker["result"]["id"]==ident
            raise URLError("response lost")
        assert request=={"op":"phone_transfer_status","params":{"transfer_id":ident}}
        return {"id":ident,"state":"transferring","worker_active":True}
    monkeypatch.setattr(worker,"run",run)
    assert worker.cycle("local")==1
    receipt=json.loads((tmp_path/"results"/(command+".json")).read_text())
    assert receipt["status"]=="accepted" and receipt["ok"] is False
    assert receipt["result"]["id"]==ident
    assert worker.cycle("local")==0
    assert calls==["phone_transfer_start","phone_transfer_status"]


def test_batch_bridge_routes_both_directions_with_stable_identity(monkeypatch):
    calls=[]
    monkeypatch.setattr(bridge,"pc",lambda *a,**kw:calls.append(a) or {"status":"queued"})
    command="selected-files-send"
    task={"id":command,"op":"phone_transfer_batch_start","params":{"direction":"pc_to_phone","paths":[DEST,r"D:\\approved\\second.bin"]}}
    bridge.run(task,"local");bridge.run(task,"local")
    body=calls[0][3]
    assert calls[0][0]=="/api/v1/phone/transfer-batches" and calls[0][2]=="POST"
    assert body["request_id"]==calls[1][3]["request_id"]==bridge.batch_transfer_request_id(task)
    reverse={"id":"selected-files-receive","op":task["op"],"params":{"direction":"phone_to_pc",
        "export_ids":[EXPORT,"d"*32],"destination_folder":r"D:\\approved"}}
    bridge.run(reverse,"local")
    assert calls[-1][3]["export_ids"]==[EXPORT,"d"*32]
    assert calls[-1][3]["request_id"]!=body["request_id"]
    for bad in ({"direction":"pc_to_phone","paths":[DEST,DEST]},
                {"direction":"pc_to_phone","paths":[DEST],"request_id":"f"*32},
                {"direction":"phone_to_pc","export_ids":[EXPORT],"destination_folder":"bad\npath"},
                {"direction":"phone_to_pc","export_ids":[EXPORT],"destination_folder":"D:","phone_path":"/sdcard"}):
        with pytest.raises(ValueError):bridge.run(dict(task,params=bad),"local")
    assert len(calls)==3


def _batch_job(command):
    ident=bridge.batch_transfer_request_id({"id":command})
    child={"id":"a"*32,"name":"one.bin","size":4,"bytes_sent":4,"state":"completed","verified":True,
        "sha256":DIGEST,"result":{"verified":True,"size":4,"sha256":DIGEST,"name":"one.bin",
            "location":"Downloads/Asterion Control/one.bin","android_uri":"content://media/1"}}
    second={"id":"d"*32,"name":"two.bin","size":9,"bytes_sent":9,"state":"completed","verified":True,
        "sha256":DIGEST,"result":{"verified":True,"size":9,"sha256":DIGEST,"name":"two.bin",
            "location":"Downloads/Asterion Control/two.bin","android_uri":"content://media/2"}}
    return {"id":ident,"kind":"batch","direction":"pc_to_phone","state":"completed","worker_active":False,
        "files_total":2,"files_verified":2,"size":13,"bytes_sent":13,"children":[child,second]}


def test_batch_bridge_reconciles_every_child_and_rejects_false_aggregate(monkeypatch):
    command="verified-batch-command"
    job=_batch_job(command)
    calls=[];written=[]
    monkeypatch.setattr(worker,"run",lambda req,key:calls.append(req) or job)
    monkeypatch.setattr(worker,"write_result",lambda identity,response,**kw:written.append(response) or True)
    marker={"id":command,"status":"running","operation":"phone_transfer_batch_start","ok":False,
            "result":{"id":job["id"],"kind":"batch","direction":"pc_to_phone","files_total":2}}
    pending=[(Path(command+".json"),marker)]
    worker.reconcile_jobs("local",pending,publish_now=False)
    assert written[-1]["status"]=="complete" and written[-1]["ok"] is True
    assert written[-1]["result"]["files_verified"]==2
    assert len(written[-1]["result"]["children"])==2
    # A missing/different child digest cannot produce a complete batch.
    job["children"][1]["result"]["sha256"]="f"*64
    worker.reconcile_jobs("local",pending,publish_now=False)
    assert written[-1]["status"]=="uncertain" and written[-1]["ok"] is False
    # An interrupted batch retains the actual first-file result, rather than
    # erasing successful work or pretending the remaining file was sent.
    job["children"][1].update(state="not_submitted",verified=False,bytes_sent=0,result=None)
    job.update(state="failed",files_verified=1,bytes_sent=4)
    worker.reconcile_jobs("local",pending,publish_now=False)
    assert written[-1]["status"]=="error" and written[-1]["result"]["files_verified"]==1
    assert written[-1]["result"]["children"][1]["state"]=="not_submitted"
    assert calls==[{"op":"phone_transfer_status","params":{"transfer_id":job["id"]}}]*3


def test_private_batch_lost_ack_retains_intent_and_never_resubmits(tmp_path,monkeypatch):
    import json
    from urllib.error import URLError
    monkeypatch.setattr(worker,"ROOT",tmp_path)
    for name in ("sync_remote","ensure_agent","recover_unpublished","health","publish"):
        monkeypatch.setattr(worker,name,lambda *a,**kw:None)
    folder=tmp_path/"commands"/"active";folder.mkdir(parents=True)
    (tmp_path/"results").mkdir()
    command="lost-batch-submission"
    task={"id":command,"op":"phone_transfer_batch_start","params":{"direction":"pc_to_phone",
        "paths":[DEST,r"D:\\approved\\second.bin"]}}
    (folder/(command+".json")).write_text(json.dumps(task),encoding="utf-8")
    ident=bridge.batch_transfer_request_id(task);calls=[]
    def run(request,key):
        calls.append(request["op"])
        if request["op"]=="phone_transfer_batch_start":
            marker=json.loads((tmp_path/"results"/(command+".json")).read_text())
            assert marker["status"]=="running"
            assert marker["result"]=={"id":ident,"kind":"batch","direction":"pc_to_phone","files_total":2}
            raise URLError("response lost")
        assert request=={"op":"phone_transfer_status","params":{"transfer_id":ident}}
        return _batch_job(command)
    monkeypatch.setattr(worker,"run",run)
    assert worker.cycle("local")==1
    receipt=json.loads((tmp_path/"results"/(command+".json")).read_text())
    assert receipt["status"]=="accepted" and receipt["ok"] is False
    assert receipt["result"]["id"]==ident
    worker.cycle("local")
    final=json.loads((tmp_path/"results"/(command+".json")).read_text())
    assert final["status"]=="complete" and final["result"]["files_verified"]==2
    assert calls==["phone_transfer_batch_start","phone_transfer_status"]
