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
