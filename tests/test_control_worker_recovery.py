"""Concrete failure/restart cases for the private Asterion Control Windows worker."""
import json
from pathlib import Path
import pytest

from asterion_remote import github_bridge_git as control


def prepare(tmp_path, monkeypatch):
    monkeypatch.setattr(control, "ROOT", tmp_path)
    monkeypatch.setattr(control, "HEALTH", tmp_path / "worker-health.json")
    monkeypatch.setattr(control, "HEALTH_STATE", control.HEALTH_STATE.copy())
    monkeypatch.setattr(control, "_RECONCILE_CURSOR", None)
    monkeypatch.setattr(control, "git", lambda *args, **kwargs:
        "0" if args and args[0] == "rev-list" else "")
    monkeypatch.setattr(control, "preserve_dirty_receipts", lambda: 0)
    # Cycle tests use temporary file fixtures, not a Git worktree. The
    # production unpublished-journal recovery is covered independently.
    monkeypatch.setattr(control, "recover_unpublished", lambda: 0)
    monkeypatch.setattr(control, "publish", lambda paths: None)
    monkeypatch.setattr(control, "ensure_agent", lambda key: {"ok": True})
    active = tmp_path / "commands" / "active"
    active.mkdir(parents=True)
    return active


def test_native_private_ip_resolves_dynamically(tmp_path, monkeypatch):
    monkeypatch.setenv("LOCALAPPDATA", str(tmp_path))
    directory = tmp_path / "AsterionControl"
    directory.mkdir()
    host = directory / "agent-host.txt"
    host.write_text("http://192.168.12.48:8911", encoding="utf8")
    assert control.agent_host() == "http://192.168.12.48:8911"
    host.write_text("http://10.2.0.23:8911", encoding="utf8")
    assert control.agent_host() == "http://10.2.0.23:8911"


def test_shell_queue_rejects_native_oversized_command_before_dispatch(monkeypatch):
    from asterion_remote import github_bridge
    from asterion_remote.command_contract import PC_COMMAND_MAX_CHARS

    calls = []
    monkeypatch.setattr(github_bridge, "pc", lambda *args, **kwargs: calls.append(args[3]))
    valid = "x" * PC_COMMAND_MAX_CHARS
    github_bridge.run({"op": "pc_command", "params": {"command": valid}}, "fixture-key")
    for invalid in ("", valid + "x"):
        with pytest.raises(ValueError, match="4000 characters"):
            github_bridge.run({"op": "pc_command", "params": {"command": invalid}}, "fixture-key")
    assert calls == [{"command": valid}]


@pytest.mark.parametrize("url", [
    "http://0.0.0.0:8911", "http://1.2.3.4:8911",
    "https://192.168.1.2:8911", "http://192.168.1.2:9999",
    "http://169.254.4.5:8911", "http://127.0.0.1:8911@evil.example",
    "http://192.168.1.2:8911/control",
])
def test_native_endpoint_refuses_unauthorized_addresses(tmp_path, monkeypatch, url):
    monkeypatch.setenv("LOCALAPPDATA", str(tmp_path))
    directory = tmp_path / "AsterionControl"
    directory.mkdir()
    (directory / "agent-host.txt").write_text(url, encoding="utf8")
    with pytest.raises(RuntimeError):
        control.agent_host()


def test_agent_offline_cannot_consume_private_command(tmp_path, monkeypatch):
    active = prepare(tmp_path, monkeypatch)
    (active / "owner-build-checkpoint.json").write_text(
        '{"id":"owner-build-checkpoint","op":"pc_command","params":{"command":"echo safe"}}',
        encoding="utf8",
    )
    monkeypatch.setattr(control, "ensure_agent",
                        lambda key: (_ for _ in ()).throw(ConnectionError("Control offline")))
    with pytest.raises(ConnectionError):
        control.cycle("private-key")
    assert not (tmp_path / "results" / "owner-build-checkpoint.json").exists()


@pytest.mark.parametrize("exit_code,expected", [(0, "complete"), (1, "error")])
def test_native_async_job_requires_real_exit_receipt(tmp_path, monkeypatch, exit_code, expected):
    active = prepare(tmp_path, monkeypatch)
    command = active / "owner-approved-build.json"
    command.write_text(json.dumps({
        "id": "owner-approved-build", "op": "pc_command",
        "params": {"command": "powershell.exe -File safe.ps1"},
    }), encoding="utf8")
    binding = control.github_bridge.pc_execution_binding(json.loads(command.read_text(encoding="utf8")))
    jobid = binding["id"]
    calls = []

    def dispatch(request, key):
        calls.append(request["op"])
        if request["op"] == "pc_command":
            return {**binding, "status": "running", "phase": "running", "durable_contract": 1,
                    "stop_requested": False, "exit_code": None}
        if request["op"] == "pc_job_status":
            assert request["params"]["job_id"] == jobid
            return {**binding, "status": "finished", "phase": "finished", "exit_code": exit_code,
                    "durable_contract":1, "stop_requested":False, "output": "Execution evidence"}
        raise AssertionError(request)

    monkeypatch.setattr(control, "run", dispatch)
    assert control.cycle("private-key") == 1
    result = tmp_path / "results" / "owner-approved-build.json"
    accepted = json.loads(result.read_text(encoding="utf8"))
    assert accepted["status"] == "accepted"
    assert accepted["result"]["id"] == jobid
    assert control.cycle("private-key") == 0
    final = json.loads(result.read_text(encoding="utf8"))
    assert final["status"] == expected
    assert final["ok"] is (exit_code == 0)
    assert final["result"]["exit_code"] == exit_code
    assert calls == ["pc_command", "pc_job_status"]


def test_unreturned_job_receipt_never_replays_side_effect(tmp_path, monkeypatch):
    prepare(tmp_path, monkeypatch)
    results = tmp_path / "results"
    results.mkdir(exist_ok=True)
    pending = results / "interrupted-build.json"
    pending.write_text(
        json.dumps({"id": "interrupted-build", "status": "running", "ok": False}),
        encoding="utf8")
    monkeypatch.setattr(control, "run", lambda req, key: pytest.fail("Must not replay"))
    assert control.cycle("private-key") == 0
    record = json.loads(pending.read_text(encoding="utf8"))
    assert record["status"] == "uncertain"
    assert not record["ok"]


def test_native_batch_publishes_three_final_receipts_in_one_push(tmp_path, monkeypatch):
    active = prepare(tmp_path, monkeypatch)
    published = []
    monkeypatch.setattr(control, "publish", lambda paths: published.append(list(paths)))
    monkeypatch.setattr(control, "run", lambda req, key: {"ok": True, "source": req["id"]})
    for i in range(3):
        identity = f"read-only-batch-{i}"
        (active / f"{identity}.json").write_text(
            json.dumps({"id": identity, "op": "pc_status", "params": {}}), encoding="utf8")
    assert control.cycle("private-key") == 3
    assert len(published) == 1
    assert len(published[0]) == 3
    for i in range(3):
        identity = f"read-only-batch-{i}"
        receipt = json.loads((tmp_path / "results" / f"{identity}.json").read_text("utf8"))
        assert receipt["ok"] is True
        assert receipt["status"] == "complete"
        assert receipt["result"]["source"] == identity


def test_native_batch_has_bounded_twelve_command_window(tmp_path, monkeypatch):
    active = prepare(tmp_path, monkeypatch)
    published = []
    executed = []
    monkeypatch.setattr(control, "publish", lambda paths: published.append(list(paths)))
    monkeypatch.setattr(control, "run", lambda req, key: executed.append(req["id"]) or {"ok": True})
    for i in range(13):
        identity = f"bounded-batch-{i:02d}"
        (active / f"{identity}.json").write_text(
            json.dumps({"id": identity, "op": "pc_status", "params": {}}), encoding="utf8")
    assert control.cycle("private-key") == 12
    assert len(published) == 1 and len(published[0]) == 12
    assert len(executed) == 12
    assert control.cycle("private-key") == 1
    assert len(published) == 2 and len(published[1]) == 1
    assert len(executed) == 13



def test_old_accepted_jobs_cannot_starve_fresh_pc_commands(tmp_path, monkeypatch):
    """A 24-job backlog is checked fairly without replaying any job.

    If the native agent has hundreds of old accepted commands, every
    queue cycle must still accept the owner's new read-only P0 probe.
    """
    active = prepare(tmp_path, monkeypatch)
    saved = tmp_path / "results"
    saved.mkdir()
    job_ids = ["%032x" % (i + 1) for i in range(24)]
    for i, job_id in enumerate(job_ids):
        ident = "past-native-job-%02d" % i
        (saved / (ident + ".json")).write_text(
            json.dumps({"id": ident, "status": "accepted", "ok": True,
                        "result": {"id": job_id, "status": "running"}}),
            encoding="utf8")
    fresh_id = "new-live-samsung-probe"
    (active / (fresh_id + ".json")).write_text(
        json.dumps({"id": fresh_id, "op": "pc_status", "params": {}}),
        encoding="utf8")
    called = []
    def execute(request, key):
        called.append(request["op"])
        if request["op"] == "pc_job_status":
            return {"status": "running"}
        if request["op"] == "pc_status":
            return {"ok": True}
        raise AssertionError("Unexpected side effect: " + request["op"])
    monkeypatch.setattr(control, "run", execute)
    monkeypatch.setattr(control, "_RECONCILE_CURSOR", 0)
    assert control.cycle("redacted-key") == 1
    assert json.loads((saved / (fresh_id + ".json")).read_text())["status"] == "complete"
    assert called.count("pc_job_status") == control.RECONCILE_PER_CYCLE
    assert called.count("pc_status") == 1
    for _ in range(7):
        assert control.cycle("redacted-key") == 0
    assert called.count("pc_job_status") == 24
    assert called.count("pc_status") == 1
    assert "pc_command" not in called


def test_receipt_cache_reparses_only_changed_files(tmp_path,monkeypatch):
    monkeypatch.setattr(control,"ROOT",tmp_path)
    folder=tmp_path/"results";folder.mkdir()
    for i in range(100):
        (folder/f"finished-{i:03}.json").write_text(json.dumps({"id":f"finished-{i:03}","status":"complete"}))
    p=folder/"active-job.json"
    p.write_text(json.dumps({"id":"active-job","status":"accepted"}))
    original=Path.read_text
    reads=[]
    def count(self,*a,**kw):
        reads.append(self.name)
        return original(self,*a,**kw)
    monkeypatch.setattr(Path,"read_text",count)
    assert len(control.outstanding_jobs())==1
    assert len(reads)==101
    reads.clear()
    assert len(control.outstanding_jobs())==1
    assert reads==[]
    pending=folder/"changed.pending"
    pending.write_text(json.dumps({"id":"active-job","status":"complete"}))
    pending.replace(p)
    assert control.outstanding_jobs()==[]
    assert reads==["active-job.json"]


def test_reconciled_and_new_receipts_share_one_publication(tmp_path,monkeypatch):
    active=prepare(tmp_path,monkeypatch)
    saved=tmp_path/"results";saved.mkdir()
    for i in range(3):
        (saved/f"old-job-{i}.json").write_text(json.dumps({"id":f"old-job-{i}",
            "status":"accepted","result":{"id":"a"*32}}))
    (active/"fresh-read.json").write_text(json.dumps({"id":"fresh-read","op":"pc_status"}))
    published=[]
    monkeypatch.setattr(control,"publish",lambda paths:published.append(list(paths)))
    monkeypatch.setattr(control,"run",lambda task,key:{"id":task["params"]["job_id"],"status":"finished","exit_code":0}
        if task["op"]=="pc_job_status" else {"ok":True})
    assert control.cycle("redacted")==1
    assert len(published)==1 and len(published[0])==4

def test_precommitted_command_lost_ack_reconciles_exact_job_without_replay(tmp_path,monkeypatch):
    active=prepare(tmp_path,monkeypatch)
    request={"id":"exact-owner-command","op":"pc_command","params":{"command":"echo safe"}}
    (active/"exact-owner-command.json").write_text(json.dumps(request),encoding="utf8")
    binding=control.github_bridge.pc_execution_binding(request)
    calls=[]
    def dispatch(item,key):
        calls.append(item["op"])
        if item["op"]=="pc_command":raise TimeoutError("Lost acknowledgement")
        assert item["op"]=="pc_job_status" and item["params"]["job_id"]==binding["id"]
        return {**binding,"status":"finished","phase":"finished","durable_contract":1,
                "stop_requested":False,"exit_code":0,"output":"fixture"}
    monkeypatch.setattr(control,"run",dispatch)
    assert control.cycle("private-key")==1
    assert control.cycle("private-key")==0
    receipt=json.loads((tmp_path/"results"/"exact-owner-command.json").read_text())
    assert receipt["status"]=="complete" and receipt["ok"] is True
    assert calls==["pc_command","pc_job_status"]


def test_precommitted_command_rejects_mismatched_fingerprint(tmp_path,monkeypatch):
    active=prepare(tmp_path,monkeypatch)
    request={"id":"different-receipt","op":"pc_command","params":{"command":"echo safe"}}
    (active/"different-receipt.json").write_text(json.dumps(request),encoding="utf8")
    binding=control.github_bridge.pc_execution_binding(request)
    calls=[]
    def dispatch(item,key):
        calls.append(item["op"])
        return {**binding,"request_fingerprint":"0"*64,"status":"finished","phase":"finished",
                "durable_contract":1,"stop_requested":False,"exit_code":0}
    monkeypatch.setattr(control,"run",dispatch)
    control.cycle("private-key");control.cycle("private-key")
    receipt=json.loads((tmp_path/"results"/"different-receipt.json").read_text())
    assert receipt["status"]=="uncertain" and receipt["ok"] is False
    assert calls==["pc_command","pc_job_status"]


def test_saved_script_batch_waits_for_exact_child_receipts(tmp_path,monkeypatch):
    from asterion_remote.durable_commands import fingerprint
    active=prepare(tmp_path,monkeypatch)
    request={"id":"owner-sequential-scripts","op":"pc_script_parallel",
             "params":{"mode":"sequential","jobs":[{"script_id":"first"},{"script_id":"second"}]}}
    (active/"owner-sequential-scripts.json").write_text(json.dumps(request),encoding="utf8")
    binding=control.github_bridge.pc_execution_binding(request)
    calls=[]
    def dispatch(item,key):
        calls.append(item["op"])
        complete=item["op"]=="pc_script_batch_status"
        jobs=[{"id":fingerprint({"batch":binding["id"],"ordinal":i})[:32],
               "durable_contract":1,"phase":"finished" if complete else "waiting",
               "exit_code":0 if complete else None,"stop_requested":False} for i in range(2)]
        if complete:assert item["params"]["batch_id"]==binding["id"]
        return {**binding,"kind":"command_batch","durable_contract":1,
                "phase":"finished" if complete else "claimed","stop_requested":False,"jobs":jobs}
    monkeypatch.setattr(control,"run",dispatch)
    control.cycle("private-key")
    path=tmp_path/"results"/"owner-sequential-scripts.json"
    assert json.loads(path.read_text())["status"]=="accepted"
    control.cycle("private-key")
    receipt=json.loads(path.read_text())
    assert receipt["status"]=="complete" and len(receipt["result"]["children"])==2
    assert calls==["pc_script_parallel","pc_script_batch_status"]
