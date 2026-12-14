"""Fault-injection regressions using the actual Bridge worker with inert routes."""
import json
import urllib.error
from pathlib import Path
import pytest
from asterion_remote import github_bridge_git as worker
from asterion_remote import github_bridge


def setup(tmp_path,monkeypatch):
    monkeypatch.setattr(worker,"ROOT",tmp_path)
    monkeypatch.setattr(worker,"HEALTH",tmp_path/"health.json")
    monkeypatch.setattr(worker,"HEALTH_STATE",{"phase":"starting"})
    monkeypatch.setattr(worker,"sync_remote",lambda:False)
    monkeypatch.setattr(worker,"recover_unpublished",lambda:0)
    monkeypatch.setattr(worker,"publish",lambda paths:False)
    (tmp_path/"commands"/"active").mkdir(parents=True)


def task(root,key,op,params):
    body={"id":key,"op":op,"params":params}
    (root/"commands"/"active"/(key+".json")).write_text(json.dumps(body))
    return body


def test_api_down_leaves_windows_queued_but_phone_native_runs(tmp_path,monkeypatch):
    setup(tmp_path,monkeypatch)
    task(tmp_path,"windows-job","pc_command",{"command":"inert"})
    task(tmp_path,"phone-read","phone_network_status",{})
    def unavailable(key):
        raise OSError("fixture API unavailable")
    monkeypatch.setattr(worker,"ensure_agent",unavailable)
    invoked=[]
    def run(request,key):
        invoked.append(request["op"])
        return {"ok":True}
    monkeypatch.setattr(worker,"run",run)
    assert worker.cycle("fixture")==1
    assert invoked==["phone_network_status"]
    assert not (tmp_path/"results"/"windows-job.json").exists()


def test_lost_command_reply_reconciles_exact_id_and_false_is_not_zero(tmp_path,monkeypatch):
    setup(tmp_path,monkeypatch)
    body=task(tmp_path,"exact-job","pc_command",{"command":"inert"})
    binding=github_bridge.pc_command_binding(body)
    monkeypatch.setattr(worker,"ensure_agent",lambda key:{"ok":True,"durable_command_contract":1})
    calls=[]
    def run(request,key):
        calls.append(request["op"])
        if request["op"]=="pc_command":
            raise TimeoutError("fixture lost acknowledgement")
        return {**binding,"durable_contract":1,"phase":"finished","status":"finished",
                "exit_code":False,"stop_requested":False}
    monkeypatch.setattr(worker,"run",run)
    worker.cycle("fixture")
    worker.cycle("fixture")
    result=json.loads((tmp_path/"results"/"exact-job.json").read_text())
    assert result["status"]=="uncertain" and result["ok"] is False
    assert calls==["pc_command","pc_job_status"]


def test_terminal_receipt_immutable(tmp_path,monkeypatch):
    setup(tmp_path,monkeypatch)
    first={"id":"stable-receipt","status":"complete","ok":True}
    assert worker.write_result(first["id"],first,publish_now=False)
    assert not worker.write_result(first["id"],dict(first,status="error",ok=False),publish_now=False)
    assert json.loads((tmp_path/"results"/"stable-receipt.json").read_text())==first


def test_git_failure_reconciles_only_existing_native_job(tmp_path,monkeypatch):
    setup(tmp_path,monkeypatch)
    body=task(tmp_path,"retained-job","pc_command",{"command":"inert"})
    task(tmp_path,"unadmitted-job","phone_network_status",{})
    binding=github_bridge.pc_command_binding(body)
    worker.write_result(body["id"],{"id":body["id"],"status":"accepted","ok":False,
        "operation":"pc_command","result":binding},publish_now=False)
    def unavailable():
        raise OSError("fixture Git unavailable")
    monkeypatch.setattr(worker,"sync_remote",unavailable)
    monkeypatch.setattr(worker,"ensure_agent",lambda key:{"ok":True,"durable_command_contract":1})
    invoked=[]
    def run(request,key):
        invoked.append(request["op"])
        return {**binding,"durable_contract":1,"phase":"finished","status":"finished",
                "exit_code":0,"stop_requested":False}
    monkeypatch.setattr(worker,"run",run)
    with pytest.raises(OSError):
        worker.cycle("fixture")
    assert invoked==["pc_job_status"]
    assert json.loads((tmp_path/"results"/"retained-job.json").read_text())["status"]=="complete"
    assert not (tmp_path/"results"/"unadmitted-job.json").exists()
