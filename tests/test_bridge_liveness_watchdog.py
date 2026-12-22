"""Regression: private Control queue supervision is based on progress, never
mere process existence. No real phone, owner credentials or Windows tasks touched.
"""
from __future__ import annotations

import json
from pathlib import Path
import pytest
from asterion_remote import github_bridge_git as worker

ROOT=Path(__file__).resolve().parents[1]
WATCHDOG=(ROOT/"scripts/control_repair_watchdog.ps1").read_text("utf8")
LEGACY=(ROOT/"asterion_remote/github_bridge.py").read_text("utf8")
GIT_WORKER=(ROOT/"asterion_remote/github_bridge_git.py").read_text("utf8")


def prepare(tmp_path, monkeypatch):
    monkeypatch.setattr(worker, "ROOT", tmp_path)
    monkeypatch.setattr(worker, "HEALTH", tmp_path/"control-git-bridge-health.json")
    monkeypatch.setattr(worker, "HEALTH_STATE", {
        "phase":"starting", "last_sync_utc":None,
        "last_publish_utc":None, "inflight_id":None,
        "pending_count":None, "consecutive_errors":0})
    # Exercise the actual publication/health boundary. Simulate only
    # local staging and an acknowledged fast-forward, not the heartbeat.
    staged=[]
    def git(*args, **kwargs):
        if args[0]=="add":
            staged[:]=[Path(path).as_posix() for path in args[2:]]
        if args[0] in ("diff","log"):
            return "\n".join(staged)
        if args[0]=="rev-list":
            return "1" if staged and args[-1]=="origin/main..HEAD" else "0"
        if args[0]=="push":
            staged.clear()
        return ""
    monkeypatch.setattr(worker, "git", git)
    monkeypatch.setattr(worker, "preserve_dirty_receipts", lambda: 0)
    # Cycle tests use temporary file fixtures, not a Git worktree. The
    # production unpublished-journal recovery is covered independently.
    monkeypatch.setattr(worker, "recover_unpublished", lambda: 0)
    monkeypatch.setattr(worker, "ensure_agent", lambda key: {"ok":True})
    (tmp_path/"commands"/"active").mkdir(parents=True)


def test_atomic_heartbeat_does_not_leak_command_arguments(tmp_path, monkeypatch):
    prepare(tmp_path,monkeypatch)
    worker.health("idle",pending_count=27,last_sync_utc="2026-11-16T13:00:00+00:00")
    file=tmp_path/"control-git-bridge-health.json"
    value=json.loads(file.read_text("utf8"))
    assert value["transport"]=="private_git"
    assert value["pending_count"]==27
    assert value["inflight_id"] is None
    assert value["schema"]==1
    assert value["pid"]>0
    assert "heartbeat_utc" in value
    with pytest.raises(ValueError):
        worker.health("idle",token="DO_NOT_WRITE_SECRETS")
    with pytest.raises(ValueError):
        worker.health("unsupported")


def test_active_command_emits_sync_and_final_receipt_without_replay(tmp_path,monkeypatch):
    prepare(tmp_path,monkeypatch)
    command=tmp_path/"commands"/"active"/"live-readonly-status.json"
    command.write_text(json.dumps({
        "id":"live-readonly-status",
        "op":"pc_status","params":{}}),encoding="utf8")
    calls=[]
    def invoke(request,key):
        calls.append(request["id"])
        return {"ok":True}
    monkeypatch.setattr(worker, "run", invoke)
    assert worker.cycle("redacted-key")==1
    record=json.loads((tmp_path/"results"/command.name).read_text("utf8"))
    assert record["status"]=="complete"
    assert record["ok"] is True
    health=json.loads((tmp_path/"control-git-bridge-health.json").read_text("utf8"))
    assert health["phase"]=="idle"
    assert health["last_sync_utc"] is not None
    assert health["last_publish_utc"] is not None
    assert health["inflight_id"] is None
    assert health["pending_count"]==0
    assert worker.cycle("redacted-key")==0
    assert calls==["live-readonly-status"]


def test_uncertain_inflight_action_is_not_replayed_on_next_cycle(tmp_path,monkeypatch):
    prepare(tmp_path,monkeypatch)
    active=tmp_path/"commands"/"active"
    file=active/"recorded-side-effect.json"
    file.write_text(json.dumps({
        "id":"recorded-side-effect","op":"pc_command",
        "params":{"command":"echo no_replay"}}),encoding="utf8")
    result=tmp_path/"results"
    result.mkdir()
    (result/file.name).write_text(json.dumps({
        "id":"recorded-side-effect","status":"running","ok":False}),encoding="utf8")
    monkeypatch.setattr(worker, "run",
        lambda *args,**kwargs: pytest.fail("Uncertain side effect replayed"))
    assert worker.cycle("redacted-key")==0
    saved=json.loads((result/file.name).read_text("utf8"))
    assert saved["status"]=="uncertain"


def test_failed_heartbeat_keeps_last_durable_state(tmp_path, monkeypatch):
    import errno
    prepare(tmp_path, monkeypatch)
    worker.health("processing", inflight_id="owner-fixture")
    durable = json.loads(worker.HEALTH.read_text("utf8"))
    replace = worker.os.replace
    def unavailable(source, dest):
        if dest == worker.HEALTH:
            raise OSError(errno.ENOSPC, "private local storage path")
        return replace(source, dest)
    monkeypatch.setattr(worker.os, "replace", unavailable)
    with pytest.raises(OSError):
        worker.health("syncing", inflight_id=None)
    assert worker.HEALTH_STATE == durable
    assert json.loads(worker.HEALTH.read_text("utf8")) == durable
    assert not worker.HEALTH.with_suffix(".tmp").exists()


def test_worker_recovers_after_retry_heartbeat_write_also_fails(tmp_path, monkeypatch, capsys):
    import errno
    prepare(tmp_path, monkeypatch)
    for name in ("setup", "migrate"):
        monkeypatch.setattr(worker, name, lambda: None)
    monkeypatch.setattr(worker, "local_token", lambda: "offline")
    request_path = tmp_path / "commands" / "active" / "fixture-read.json"
    request_path.write_text(json.dumps({"id":"fixture-read", "op":"pc_status"}), encoding="utf8")
    writes, syncs, pauses, dispatches, publications = [], [], [], [], []
    replace = worker.os.replace
    def unavailable(source, dest):
        if dest == worker.HEALTH:
            phase = json.loads(source.read_text())["phase"]
            writes.append(phase)
            if phase in ("syncing", "retrying") and not pauses:
                raise OSError(errno.ENOSPC, "private local storage path")
        return replace(source, dest)
    def sync():
        persisted = json.loads(worker.HEALTH.read_text())
        assert pauses and pauses[0] == 5, "sync admitted before durable heartbeat recovery"
        if persisted["phase"] == "publishing":
            receipt = json.loads((tmp_path / "results" / request_path.name).read_text())
            assert receipt["status"] == "complete"
            publications.append(receipt["id"])
            return False
        assert persisted["phase"] == "syncing"
        syncs.append(1)
        if len(syncs) == 2:
            raise KeyboardInterrupt
    def invoke(request, key):
        dispatches.append(request["id"])
        return {"ok": True}
    monkeypatch.setattr(worker.os, "replace", unavailable)
    monkeypatch.setattr(worker, "sync_remote", sync)
    monkeypatch.setattr(worker, "run", invoke)
    monkeypatch.setattr(worker.time, "sleep", pauses.append)
    worker._run_owned_worker()
    assert writes[:5] == ["starting", "setup", "syncing", "retrying", "syncing"]
    assert pauses == [5, 2]
    assert len(syncs) == 2
    assert dispatches == publications == ["fixture-read"]
    receipt = json.loads((tmp_path / "results" / request_path.name).read_text())
    assert receipt["status"] == "complete"
    assert json.loads(worker.HEALTH.read_text())["phase"] == "idle"
    assert not worker.HEALTH.with_suffix(".tmp").exists()
    assert "private local storage path" not in capsys.readouterr().out


def test_watchdog_checks_bridge_before_native_api_failure_short_circuit():
    assert WATCHDOG.index("$bridge=@(")<WATCHDOG.index("$missesFile=")
    assert WATCHDOG.index("$bridge=@(")<WATCHDOG.index("if($misses -lt 3){exit 0}")
    assert "control-git-bridge-health.json" in WATCHDOG
    assert "$ageSeconds -ge 360" in WATCHDOG
    assert "$errorCount -ge 4" in WATCHDOG
    assert "if(-not [string]::IsNullOrWhiteSpace($inflight))" in WATCHDOG
    assert "if($cooldown)" in WATCHDOG
    assert "$syncAgeSeconds -ge 600" in WATCHDOG
    assert "$jobsKnown -and -not $activeJobs" not in WATCHDOG
    assert "$bridge.Count -gt 1" in WATCHDOG
    assert "control-git-bridge-last-recovery.txt" in WATCHDOG


def test_deprecated_rest_relay_cannot_ignore_active_queue():
    assert "from .github_bridge_git import main as git_main" in LEGACY
    assert "git_main()" in LEGACY
    assert "commands/'active'" in GIT_WORKER
    assert "git('clone','--quiet','--depth','1','--single-branch'," in GIT_WORKER
    assert "health('processing',inflight_id=identity)" in GIT_WORKER
    assert "health('retrying',consecutive_errors=failures" in GIT_WORKER


def test_watchdog_process_regex_matches_actual_python_module_command():
    # PowerShell single-quoted regex must use one backslash for .NET regex
    # metacharacters. Double escaping silently matches literal backslashes.
    import re
    line=next(line for line in WATCHDOG.splitlines()
              if "github_bridge_git" in line and "-match" in line)
    match=re.search(r"'-match'\s*'([^']+)'", line)
    if not match:
        match=re.search(r"-match\s*'([^']+)'",line)
    assert match is not None
    expr=match.group(1).replace("(?i)","")
    assert re.search(expr,
        r"C:\Python311\python.exe -m asterion_remote.github_bridge_git")
    assert not re.search(expr,
        r"C:\Python311\python.exe -m asterion_remote.github_bridge_git_old")


def test_backup_and_pairing_are_not_changed_by_watchdog():
    for forbidden in ("Remove-Item $key","Remove-Item $hostFile",
                      "Remove-Item $secret","adb ","-Recurse -Force"):
        assert forbidden not in WATCHDOG
    assert "Stop-Process -Id $current.ProcessId -Force" in WATCHDOG
    assert "Stop-Process -Id $worker" not in WATCHDOG


def test_venv_launcher_delayed_child_is_one_logical_relay():
    # The real owner's Python venv launcher and its executing child were born
    # 26 seconds apart. Five-second guards leave the watchdog in a stall loop.
    import re
    match = re.search(r"if\(\$startGap -le (\d+)\)", WATCHDOG)
    assert match is not None
    assert 26 <= int(match.group(1)) <= 180
    assert "$bridge.ProcessId -contains $_.ParentProcessId" in WATCHDOG
    assert "$bridge=@($child[0])" in WATCHDOG
    assert "$bridge.Count -gt 1" in WATCHDOG  # Still reject independent relays


def test_old_job_status_failure_does_not_starve_new_requests(tmp_path,monkeypatch):
    prepare(tmp_path,monkeypatch)
    results=tmp_path/'results'; results.mkdir()
    (results/'old-job.json').write_text(json.dumps({'id':'old-job','status':'accepted','result':{'id':'a'*32}}))
    command=tmp_path/'commands'/'active'/'new-job.json'
    command.write_text(json.dumps({'id':'new-job','op':'pc_status','params':{}}))
    def run(task,key):
        if task['op']=='pc_job_status':raise TimeoutError('temporary native job failure')
        return {'ok':True}
    monkeypatch.setattr(worker,'run',run)
    assert worker.cycle('redacted')==1
    assert json.loads((results/'new-job.json').read_text())['status']=='complete'
    assert json.loads((results/'old-job.json').read_text())['status']=='accepted'


def test_transfer_submission_reconciles_verified_file_not_queue_ack(tmp_path,monkeypatch):
    prepare(tmp_path,monkeypatch)
    command=tmp_path/'commands'/'active'/'transfer-job.json'
    command.write_text(json.dumps({'id':'transfer-job','op':'phone_transfer_start',
        'params':{'pc_path':'file.apk'}}))
    native_id=worker.github_bridge.forward_transfer_request_id({"id":"transfer-job"})
    calls=[]
    def invoke(task,key):
        calls.append(task['op'])
        if task['op']=='phone_transfer_start':return {'id':native_id,'status':'queued'}
        assert task['params']['transfer_id']==native_id
        return {'id':native_id,'state':'completed','direction':'pc_to_phone','size':7,'bytes_sent':7,'sha256':'b'*64,
            'result':{'verified':True,'name':'file.apk','size':7,'sha256':'b'*64,
                'location':'Downloads/Asterion Control/file.apk','android_uri':'content://downloads/9'}}
    monkeypatch.setattr(worker,'run',invoke)
    assert worker.cycle('redacted')==1
    receipt=tmp_path/'results'/'transfer-job.json'
    assert json.loads(receipt.read_text())['status']=='accepted'
    assert worker.cycle('redacted')==0
    assert json.loads(receipt.read_text())['status']=='complete'
    assert calls==['phone_transfer_start','phone_transfer_status']


def test_unverified_transfer_is_not_reported_complete(tmp_path,monkeypatch):
    prepare(tmp_path,monkeypatch)
    path=tmp_path/'results'/'transfer-job.json'
    path.parent.mkdir()
    path.write_text(json.dumps({'id':'transfer-job','status':'accepted',
        'operation':'phone_transfer_start','result':{'id':'a'*32}}))
    monkeypatch.setattr(worker,'run',lambda *a:{'id':'a'*32,'state':'completed',
        'size':7,'bytes_sent':7,'result':{'verified':False}})
    assert worker.cycle('redacted')==0
    assert json.loads(path.read_text())['status']=='uncertain'


def test_native_capacity_refusal_is_distinguished_from_connectivity(tmp_path,monkeypatch):
    import urllib.error
    prepare(tmp_path,monkeypatch)
    command=tmp_path/'commands'/'active'/'capacity-rejected.json'
    command.write_text(json.dumps({'id':'capacity-rejected','op':'pc_command',
        'params':{'command':'echo test'}}))
    def reject(*a):raise urllib.error.HTTPError('http://127.0.0.1/',429,'capacity',{},None)
    monkeypatch.setattr(worker,'run',reject)
    assert worker.cycle('redacted')==1
    receipt=json.loads((tmp_path/'results'/'capacity-rejected.json').read_text())
    assert receipt['status']=='error' and receipt['retryable'] is True
    assert receipt['http_status']==429
    assert worker.cycle('redacted')==0


def test_turn_survives_new_earlier_receipts_while_status_reads_keep_timing_out(tmp_path, monkeypatch):
    """A fresh heartbeat and working submissions do not prove receipt progress."""
    from datetime import datetime, timedelta, timezone

    prepare(tmp_path, monkeypatch)
    monkeypatch.setattr(worker, "_RECONCILE_CURSOR", 0)
    active = tmp_path / "commands" / "active"
    results = tmp_path / "results"
    results.mkdir()
    target = "z-ready-transfer"
    native = worker.github_bridge.forward_transfer_request_id({"id": target})
    target_path = results / (target + ".json")
    target_path.write_text(json.dumps({"id": target, "status": "accepted", "ok": True,
        "operation": "phone_transfer_start", "result": {"id": native}}))
    for index in range(worker.RECONCILE_PER_CYCLE):
        ident = f"mid-stalled-{index}"
        (results / (ident + ".json")).write_text(json.dumps({"id": ident, "status": "accepted",
            "ok": True, "result": {"id": f"{index:032x}"}}))

    # Each timed-out historical read spends a simulated 20 seconds; no
    # actual shell, Git, HTTP, device, timer or watchdog operation is used.
    now = datetime(2026, 12, 12, tzinfo=timezone.utc)
    monkeypatch.setattr(worker, "_utc_now", lambda: now.isoformat(timespec="seconds"))
    probes, starts, fresh, reached = [], [], [], []

    def dispatch(task, key):
        nonlocal now
        if task["op"] == "pc_status":
            fresh.append(task["id"])
            return {"ok": True}
        if task["op"] == "phone_transfer_start":
            starts.append(task["id"])
            return {"id": worker.github_bridge.forward_transfer_request_id(task), "status": "queued"}
        assert task["op"] in ("phone_transfer_status", "pc_job_status")
        ident = task["params"].get("transfer_id") or task["params"]["job_id"]
        probes.append(ident)
        if ident != native:
            now += timedelta(seconds=20)
            raise TimeoutError("private diagnostic detail")
        reached.append(turn)
        return {"id": ident, "state": "completed", "direction": "pc_to_phone",
                "size": 1, "bytes_sent": 1, "sha256": "a" * 64, "result": {
                    "verified": True, "size": 1, "sha256": "a" * 64, "name": "one.bin",
                    "location": "Downloads/Asterion Control/one.bin", "android_uri": "content://media/1"}}

    monkeypatch.setattr(worker, "run", dispatch)
    for turn in range(1, 9):
        # Insert exactly one window of lexically earlier receipts per poll.
        for index in range(worker.RECONCILE_PER_CYCLE):
            ident = f"early-{turn}-{index}"
            (active / (ident + ".json")).write_text(json.dumps({"id": ident,
                "op": "phone_transfer_start", "params": {"pc_path": ident + ".bin"}}))
        name = f"read-{turn}"
        (active / (name + ".json")).write_text(json.dumps({"id": name, "op": "pc_status"}))
        before = len(probes)
        assert worker.cycle("fixture") == worker.RECONCILE_PER_CYCLE + 1
        window = probes[before:]
        assert len(window) == len(set(window)) == worker.RECONCILE_PER_CYCLE
        assert json.loads((results / (name + ".json")).read_text())["status"] == "complete"
        health = json.loads(worker.HEALTH.read_text())
        assert health["heartbeat_utc"] == now.isoformat(timespec="seconds")
        assert health["consecutive_errors"] == 0 and health["inflight_id"] is None
        assert "private diagnostic detail" not in worker.HEALTH.read_text()
    assert len(set(fresh)) == len(fresh) == 8
    assert len(set(starts)) == len(starts) == 8 * worker.RECONCILE_PER_CYCLE
    assert reached == [2], (reached, len(probes), len(set(probes)), now)
    assert health["pending_count"] == len(worker.outstanding_jobs()) == 27
    assert json.loads(target_path.read_text())["status"] == "complete"


def test_reconciliation_rotation_uses_only_current_receipts(monkeypatch):
    monkeypatch.setattr(worker, "_RECONCILE_CURSOR", 0)

    def snapshots(names, generation):
        return [(Path(name + ".json"), {"generation": generation}) for name in names]

    first = worker.reconcile_slice(snapshots(["a", "b", "c", "d", "e"], 1))
    assert [path.stem for path, _ in first] == ["a", "b", "c"]
    # d already finished; e's receipt was atomically replaced. New entries
    # cannot consume e's place, nor may the relay probe the old receipt.
    second = worker.reconcile_slice(snapshots(["a", "aa", "ab", "ac", "b", "c", "e"], 2))
    assert second[0] == (Path("e.json"), {"generation": 2})
    assert all(path.stem != "d" and item["generation"] == 2 for path, item in second)
    assert worker.reconcile_slice([]) == []
    assert worker.reconcile_slice(snapshots(["x"], 3)) == snapshots(["x"], 3)


def test_published_acknowledgements_stay_in_heartbeat_backlog(tmp_path, monkeypatch):
    prepare(tmp_path, monkeypatch)
    active = tmp_path / "commands" / "active"
    for name in ("accepted-transfer", "ambiguous-transfer", "fresh-status"):
        transfer = name.endswith("-transfer")
        (active / (name + ".json")).write_text(json.dumps({"id": name,
            "op": "phone_transfer_start" if transfer else "pc_status",
            "params": {"pc_path": name + ".bin"} if transfer else {}}))

    def dispatch(task, key):
        if task["op"] == "pc_status":
            return {"ok": True}
        assert task["op"] == "phone_transfer_start"
        if task["id"] == "ambiguous-transfer":
            raise TimeoutError("acknowledgement lost")
        return {"id": worker.github_bridge.forward_transfer_request_id(task), "status": "queued"}

    monkeypatch.setattr(worker, "run", dispatch)
    assert worker.cycle("fixture") == 3
    health = json.loads(worker.HEALTH.read_text())
    assert health["last_publish_utc"] is not None
    assert health["pending_count"] == len(worker.outstanding_jobs()) == 2
