"""Offline recovery of retained receipts only. No shell, Windows service, or network."""
from contextlib import nullcontext
import errno
import io
import json
import sys
from urllib.error import HTTPError

import pytest

from asterion_remote import github_bridge_git as worker


@pytest.fixture
def saved(tmp_path, monkeypatch):
    folder = tmp_path / "results"
    folder.mkdir()
    monkeypatch.setattr(worker, "ROOT", tmp_path)
    monkeypatch.setattr(worker, "_DIAGNOSTIC_REMAINING", 1 << 20, raising=False)

    def bind(kind="pc"):
        row = {"id": "retained-job", "status": "accepted", "ok": True}
        if kind == "folder":
            native = worker.github_bridge.folder_operation_request_id(row)
            row.update(operation=worker.FOLDER_OPERATION, result={"id": native, "action": "prepare"})
            lookup = {"op": "pc_folder_operation_status", "params": {"operation_id": native}}
        else:
            native = "404" + "0" * 29
            row["result"] = {"id": native}
            lookup = {"op": "pc_job_status", "params": {"job_id": native}}
        path = folder / (row["id"] + ".json")
        path.write_text(json.dumps(row), encoding="utf8")

        def observe(response):
            observed = []

            def status_only(request, key):
                observed.append(request)
                if isinstance(response, BaseException):
                    raise response
                return response

            monkeypatch.setattr(worker, "run", status_only)
            worker.reconcile_jobs("fixture", [(path, row)], publish_now=False)
            assert observed == [lookup]
            return json.loads(path.read_text(encoding="utf8"))

        return native, row, observe

    return bind


@pytest.mark.parametrize("observed_id,code", [
    ("b" * 32, 0), (None, 0), ("bad", 1), ("same", False), ("same", True),
    ("same", 0.0), ("same", "0"), ("same", None),
])
def test_unverified_finished_job_never_certifies_an_exit_or_copies_output(saved, observed_id, code):
    native, _, observe = saved()
    reply = {"status": "finished", "exit_code": code, "output": "private output"}
    if observed_id is not None:
        reply["id"] = native if observed_id == "same" else observed_id
    receipt = observe(reply)
    assert receipt["status"] == "uncertain" and receipt["ok"] is False
    assert receipt["result"] == {"id": native}
    assert "private output" not in json.dumps(receipt)
    assert worker.outstanding_jobs() == []


@pytest.mark.parametrize("code", [0, 1, -3])
def test_only_exact_job_with_integer_exit_can_finish(saved, code):
    native, _, observe = saved()
    final = observe({"id": native, "status": "finished", "exit_code": code, "output": "proof"})
    assert final["status"] == ("complete" if code == 0 else "error")
    assert final["ok"] is (code == 0)
    assert final["result"] == {"id": native, "exit_code": code, "output_tail": "proof"}


@pytest.mark.parametrize("kind", ["pc", "folder"])
@pytest.mark.parametrize("failure", [
    TimeoutError("timed out for 40400000000000000000000000000000"),
    HTTPError("fixture", 503, "Unknown job after upstream 404", {}, None),
    RuntimeError("Unknown job"),
])
def test_unrelated_error_text_does_not_permanently_retire_a_lookup(saved, kind, failure):
    native, original, observe = saved(kind)
    assert observe(failure) == original
    assert len(worker.outstanding_jobs()) == 1
    if kind == "pc":
        result = observe({"id": native, "status": "finished", "exit_code": 0})
    else:
        result = observe({"id": native, "action": "prepare", "state": "failed", "worker_active": False})
    assert result["status"] == ("complete" if kind == "pc" else "error")


@pytest.mark.parametrize("kind", ["pc", "folder"])
def test_real_not_found_remains_uncertain_no_replay(saved, kind):
    _, _, observe = saved(kind)
    result = observe(HTTPError("fixture", 404, "Not found", {}, None))
    assert result["status"] == "uncertain" and result["ok"] is False
    assert worker.outstanding_jobs() == []


def test_a_full_log_cannot_starve_receipt_observations(saved, monkeypatch):
    class Full:
        def write(self, text):
            raise OSError(errno.ENOSPC, "log volume full")

    native, original, observe = saved()
    with monkeypatch.context() as log:
        log.setattr(sys, "stdout", Full())
        assert observe(TimeoutError("temporary")) == original
        final = observe({"id": native, "status": "finished", "exit_code": 0})
    assert final["status"] == "complete"


def test_repeated_status_timeouts_do_not_grow_the_redirected_log_forever(saved, monkeypatch):
    _, original, _ = saved()
    pending = worker.outstanding_jobs()
    sink = io.StringIO()

    def timed_out(request, key):
        assert request["op"] == "pc_job_status"
        raise TimeoutError("private message")
    monkeypatch.setattr(worker, "run", timed_out)
    with monkeypatch.context() as log:
        log.setattr(sys, "stdout", sink)
        for _ in range(30_000):
            worker.reconcile_jobs("fixture", pending, publish_now=False)
    assert 0 < len(sink.getvalue().encode()) <= 1 << 20
    assert "private message" not in sink.getvalue()
    assert worker.outstanding_jobs() == [(pending[0][0], original)]


def test_diagnostics_limit_does_not_weaken_durable_write_failures(saved, monkeypatch):
    native, original, observe = saved()
    def no_space(_):
        raise OSError(errno.ENOSPC, "receipt volume full")
    monkeypatch.setattr(worker.os, "fsync", no_space)
    with pytest.raises(OSError, match="receipt volume full"):
        observe({"id": native, "status": "finished", "exit_code": 0})
    assert worker.outstanding_jobs()[0][1] == original


def test_startup_error_keeps_diagnostic_frames_but_not_raw_exception(tmp_path, monkeypatch):
    monkeypatch.setattr(worker, "HEALTH", tmp_path / "health.json")
    monkeypatch.setattr(worker, "HEALTH_STATE", dict(worker.HEALTH_STATE))

    def fail_setup():
        raise OSError("private startup detail")

    monkeypatch.setattr(worker, "setup", fail_setup)
    with pytest.raises(OSError):
        worker._run_owned_worker()
    content = (tmp_path / "control-git-bridge-startup-last-error.log").read_text(encoding="utf8")
    assert "private startup detail" not in content
    assert "fail_setup" in content and "OSError" in content
    assert json.loads(worker.HEALTH.read_text(encoding="utf8"))["phase"] == "startup_error"


def test_repeated_recovery_diagnostics_never_print_private_error_details(tmp_path, monkeypatch, capsys):
    monkeypatch.setattr(worker, "HEALTH", tmp_path / "health.json")
    monkeypatch.setattr(worker, "HEALTH_STATE", dict(worker.HEALTH_STATE))
    for name in ("setup", "migrate", "local_token"):
        monkeypatch.setattr(worker, name, lambda: None)
    failures = iter([TimeoutError("private retry detail"), KeyboardInterrupt()])

    def fail_cycle(_):
        raise next(failures)

    monkeypatch.setattr(worker, "cycle", fail_cycle)
    monkeypatch.setattr(worker.time, "sleep", lambda _: None)
    worker._run_owned_worker()
    output = capsys.readouterr().out
    assert "TimeoutError" in output and "private retry detail" not in output


def test_full_heartbeat_volume_pauses_then_recovers_without_restarting(
    tmp_path, monkeypatch, capsys,
):
    import errno

    monkeypatch.setattr(worker, "HEALTH", tmp_path / "health.json")
    monkeypatch.setattr(worker, "HEALTH_STATE", dict(worker.HEALTH_STATE))
    for name in ("setup", "migrate", "local_token", "recover_unpublished"):
        monkeypatch.setattr(worker, name, lambda: None)
    for name in ("entries", "outstanding_jobs"):
        monkeypatch.setattr(worker, name, lambda: [])
    monkeypatch.setattr(worker, "run", lambda *_: pytest.fail("No command may dispatch"))
    replace = worker.os.replace
    writes, syncs, pauses = [], [], []

    def interrupted_replace(source, dest):
        if dest == worker.HEALTH:
            phase = json.loads(source.read_text())["phase"]
            writes.append(phase)
            if phase in ("syncing", "retrying") and not pauses:
                raise OSError(errno.ENOSPC, "private local storage path")
        return replace(source, dest)

    def sync():
        syncs.append(1)
        if len(syncs) == 2:
            raise KeyboardInterrupt

    monkeypatch.setattr(worker.os, "replace", interrupted_replace)
    monkeypatch.setattr(worker, "sync_remote", sync)
    monkeypatch.setattr(worker.time, "sleep", pauses.append)
    worker._run_owned_worker()
    assert writes[:5] == ["starting", "setup", "syncing", "retrying", "syncing"]
    assert pauses == [5, 3]
    assert len(syncs) == 2
    assert json.loads(worker.HEALTH.read_text())["phase"] == "idle"
    assert not worker.HEALTH.with_suffix(".tmp").exists()
    assert "private local storage path" not in capsys.readouterr().out


def test_cli_exits_nonzero_instead_of_mirroring_private_errors_to_stderr(monkeypatch, capsys):
    def fail_before_setup():
        raise OSError("private startup detail")

    monkeypatch.setattr(worker, "worker_process_lock", lambda _: nullcontext())
    monkeypatch.setattr(worker, "_run_owned_worker", fail_before_setup)
    with pytest.raises(SystemExit) as failure:
        worker.main()
    assert failure.value.code == 1
    assert failure.value.__suppress_context__
    captured = capsys.readouterr()
    assert "OSError" in captured.out
    assert "private startup detail" not in captured.out + captured.err


@pytest.mark.parametrize("stage", ["write", "flush", "closed"])
def test_failed_optional_sink_is_not_retried(stage, monkeypatch):
    attempted = []

    class BrokenLog(io.StringIO):
        def write(self, text):
            attempted.append(text)
            if stage == "write":
                raise BrokenPipeError()
            return super().write(text)

        def flush(self):
            if stage == "flush":
                raise OSError(errno.ENOSPC, "log volume full")
            return super().flush()

    sink = BrokenLog()
    if stage == "closed":
        sink.close()
    monkeypatch.setattr(worker, "_DIAGNOSTIC_REMAINING", 1 << 20)
    with monkeypatch.context() as log:
        log.setattr(sys, "stdout", sink)
        worker._diagnostic("notification")
        first = list(attempted)
        worker._diagnostic("second notification")
    assert attempted == first and len(attempted) > 0
