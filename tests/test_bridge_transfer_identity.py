"""Offline private queue checks: never bind delivery to another transfer."""
import json
from pathlib import Path
from urllib.error import HTTPError, URLError

import pytest
from test_bidirectional_native_transfer import receiver

from asterion_remote import github_bridge as bridge, github_bridge_git as worker

ORIGINAL = "a" * 32
OTHER = "b" * 32
RESUMES = ("phone_transfer_resume", "phone_export_resume")


@pytest.fixture
def queue(tmp_path, monkeypatch):
    commands = tmp_path / "commands" / "active"
    commands.mkdir(parents=True)
    (tmp_path / "results").mkdir()
    monkeypatch.setattr(worker, "ROOT", tmp_path)
    for name in ("sync_remote", "ensure_agent", "recover_unpublished", "health", "publish"):
        monkeypatch.setattr(worker, name, lambda *a, **kw: None)

    def prepare(operation, **overrides):
        command = "delivery-fixture"
        params = {"pc_path": r"D:\approved\fixture.bin"}
        if operation in RESUMES:
            params["transfer_id"] = ORIGINAL
        if operation == "phone_export_resume":
            params["export_id"] = "e" * 32
        params.update(overrides)
        task = {"id": command, "op": operation, "params": params}
        (commands / (command + ".json")).write_text(json.dumps(task), encoding="utf8")
        return task, tmp_path / "results" / (command + ".json")

    return prepare


def completed(ident, direction="pc_to_phone"):
    result = {"verified": True, "name": "fixture.bin", "size": 7, "sha256": "c" * 64}
    if direction == "phone_to_pc":
        result.update(direction=direction)
    else:
        result.update(location="Downloads/Asterion Control/fixture.bin",
                      android_uri="content://downloads/9")
    return {"id": ident, "direction": direction, "state": "completed", "worker_active": False,
            "size": 7, "bytes_sent": 7, "sha256": result["sha256"],
            "pc_name": "fixture.bin", "result": result}


def test_conflicting_start_ack_survives_original_lookup_404_without_rebinding(queue, monkeypatch):
    task, path = queue("phone_transfer_start")
    expected = bridge.forward_transfer_request_id(task)
    calls = []

    def pc(endpoint, key, method="GET", body=None):
        calls.append((method, endpoint))
        if method == "POST":
            assert body["request_id"] == expected
            return {"status": "queued", "id": OTHER, "detail": "not for publication"}
        raise HTTPError(endpoint, 404, "Unknown transfer", {}, None)

    monkeypatch.setattr(bridge, "pc", pc)
    assert worker.cycle("fixture") == 1
    pending = json.loads(path.read_text())
    assert pending["status"] == "accepted" and pending["ok"] is False
    assert pending["result"] == {"id": expected}
    assert worker.cycle("fixture") == worker.cycle("fixture") == 0
    final = json.loads(path.read_text())
    assert final["status"] == "uncertain" and final["ok"] is False
    assert final["result"] == {"id": expected}
    assert pending["unverified_ack_id"] == final["unverified_ack_id"] == OTHER
    assert "not for publication" not in path.read_text()
    assert calls == [("POST", "/api/v1/phone/transfers"),
                     ("GET", "/api/v1/phone/transfers/" + expected)]


@pytest.mark.parametrize("operation", RESUMES)
@pytest.mark.parametrize("reply", ["conflicting", "invalid", "lost", "timeout", "truncated", "wrong-way", "exact"])
def test_resume_never_certifies_another_native_transfer(queue, monkeypatch, operation, reply):
    _, path = queue(operation)
    direction = "phone_to_pc" if operation == "phone_export_resume" else "pc_to_phone"
    calls = []
    markers = []

    def pc(endpoint, key, method="GET", body=None):
        calls.append((method, endpoint))
        if method == "POST":
            markers.append(json.loads(path.read_text()))
            if reply == "lost":
                raise URLError("response lost")
            if reply == "timeout":
                raise HTTPError(endpoint, 504, "timeout", {}, None)
            if reply == "truncated":
                raise json.JSONDecodeError("truncated", "", 0)
            if reply == "wrong-way":
                opposite = "phone_to_pc" if direction == "pc_to_phone" else "pc_to_phone"
                return {"status": "queued", "id": ORIGINAL, "direction": opposite}
            ident = {"conflicting": OTHER, "invalid": "not for publication", "exact": ORIGINAL}[reply]
            return {"status": "queued", "id": ident, "direction": direction, "detail": "extra"}
        return completed(endpoint.rsplit("/", 1)[-1], direction)

    monkeypatch.setattr(bridge, "pc", pc)
    assert worker.cycle("fixture") == 1
    assert worker.cycle("fixture") == worker.cycle("fixture") == 0
    final = json.loads(path.read_text())
    assert final["status"] == ("complete" if reply == "exact" else "uncertain")
    assert final["ok"] is (reply == "exact")
    assert final["result"]["id"] == ORIGINAL
    assert markers[0]["status"] == "running" and markers[0]["result"]["id"] == ORIGINAL
    assert final.get("unverified_ack_id") == (OTHER if reply == "conflicting" else None)
    assert "not for publication" not in path.read_text() and "extra" not in path.read_text()
    family = "exports" if direction == "phone_to_pc" else "transfers"
    expected = [("POST", f"/api/v1/phone/{family}/{ORIGINAL}/resume")]
    if reply == "exact":
        expected.append(("GET", "/api/v1/phone/transfers/" + ORIGINAL))
    assert calls == expected


@pytest.mark.parametrize("status", ["exact", "other", "no-direction", "bad-count", "wrong-way", "missing-id"])
def test_retained_accepted_id_is_not_rederived_or_replaced(queue, monkeypatch, status):
    task, path = queue("phone_transfer_start")
    assert bridge.forward_transfer_request_id(task) != ORIGINAL
    # A previous worker already accepted a native ID. The durable acknowledgement,
    # not a later calculation using a newer worker, identifies this transfer.
    path.write_text(json.dumps({"id": task["id"], "operation": task["op"], "ok": True,
                                "status": "accepted", "result": {"id": ORIGINAL}}))
    calls = []

    def pc(endpoint, key, method="GET", body=None):
        calls.append((method, endpoint))
        observation = completed(OTHER if status == "other" else ORIGINAL)
        if status == "no-direction":
            observation.pop("direction")
        if status == "wrong-way":
            observation["result"]["direction"] = "phone_to_pc"
        if status == "missing-id":
            observation.pop("id")
        if status == "bad-count":
            observation["bytes_sent"] = 7.0
        return observation

    monkeypatch.setattr(bridge, "pc", pc)
    assert worker.cycle("fixture") == worker.cycle("fixture") == 0
    final = json.loads(path.read_text())
    assert final["status"] == ("complete" if status == "exact" else "uncertain")
    assert final["ok"] is (status == "exact")
    assert final["result"]["id"] == ORIGINAL
    assert final.get("unverified_status_id") == (OTHER if status == "other" else None)
    assert calls == [("GET", "/api/v1/phone/transfers/" + ORIGINAL)]


@pytest.mark.parametrize("operation", RESUMES)
def test_interrupted_resume_marker_never_replays_or_assumes_previous_success(queue, monkeypatch, operation):
    task, path = queue(operation)
    path.write_text(json.dumps({"id": task["id"], "operation": operation, "status": "running",
                                "ok": False, "result": {"id": ORIGINAL}}))
    monkeypatch.setattr(bridge, "pc", lambda *a, **kw: pytest.fail("No dispatch on ambiguous restart"))
    assert worker.cycle("fixture") == worker.cycle("fixture") == 0
    final = json.loads(path.read_text())
    assert final["status"] == "uncertain" and final["ok"] is False
    assert final["result"]["id"] == ORIGINAL


def test_transient_error_containing_404_is_not_a_missing_native_receipt(queue, monkeypatch):
    task, path = queue("phone_transfer_start")
    retained = "404" + "c" * 29
    path.write_text(json.dumps({"id": task["id"], "operation": task["op"], "ok": True,
                                "status": "accepted", "result": {"id": retained}}))
    history = []

    def pc(endpoint, key, method="GET", body=None):
        history.append((method, endpoint))
        if len(history) == 1:
            raise TimeoutError("Temporary timeout for " + endpoint)
        return completed(retained)

    monkeypatch.setattr(bridge, "pc", pc)
    assert worker.cycle("fixture") == 0
    assert json.loads(path.read_text())["status"] == "accepted"
    assert worker.cycle("fixture") == 0
    assert json.loads(path.read_text())["status"] == "complete"
    assert history == [("GET", "/api/v1/phone/transfers/" + retained)] * 2


def test_misfiled_ack_is_preserved_but_never_probed_or_promoted(queue, monkeypatch):
    task, path = queue("phone_transfer_start")
    original = json.dumps({"id": "different-command", "operation": task["op"], "ok": True,
                           "status": "accepted", "result": {"id": ORIGINAL}})
    path.write_text(original)
    monkeypatch.setattr(bridge, "pc", lambda *a, **kw: pytest.fail("No probe or replay"))
    assert worker.cycle("fixture") == worker.cycle("fixture") == 0
    assert path.read_text() == original


def test_reverse_resume_reloads_exact_published_digest_from_native_journal(
        receiver, tmp_path, queue, monkeypatch):
    # The companion fixture supplies an in-memory Android peer, actual
    # filesystem publication and real, isolated native SQLite journal.
    from asterion_remote import native_transfer as native
    from test_bidirectional_native_transfer import DATA, ID, SHA

    peer, receive = receiver
    dest = tmp_path / "restored.bin"
    peer.fail_at = 512 * 1024
    first = receive(dest)
    assert first["state"] == "outcome_unknown" and first["bytes_sent"] == peer.fail_at
    assert not dest.exists()
    ident = first["id"]
    peer.offsets.clear()
    peer.fail_at = None
    monkeypatch.setattr(native, "_jobs", {})
    _, receipt = queue("phone_export_resume", pc_path=str(dest), export_id=ID, transfer_id=ident)
    requests = []

    def safe_path(value):
        assert Path(value).resolve() == dest.resolve()
        return dest.resolve()

    def pc(endpoint, key, method="GET", body=None):
        requests.append((method, endpoint))
        if method == "POST":
            assert endpoint == f"/api/v1/phone/exports/{ident}/resume"
            return native.start_export_receive(native.ExportReceiveRequest(**body), safe_path,
                                               expected_id=ident)
        return native.transfer_status(endpoint.rsplit("/", 1)[-1])

    monkeypatch.setattr(bridge, "pc", pc)
    assert worker.cycle("fixture") == 1
    assert json.loads(receipt.read_text())["status"] == "accepted"
    monkeypatch.setattr(native, "_jobs", {})  # Read from disk, not the live job.
    monkeypatch.setattr(worker, "_RECEIPT_CACHE", {})
    assert worker.cycle("fixture") == worker.cycle("fixture") == 0
    final = json.loads(receipt.read_text())
    assert final["ok"] is True and final["status"] == "complete"
    assert final["result"]["id"] == ident and final["result"]["receipt"]["sha256"] == SHA
    assert peer.offsets == [512 * 1024, 1024 * 1024]
    assert dest.read_bytes() == DATA
    assert requests == [("POST", f"/api/v1/phone/exports/{ident}/resume"),
                        ("GET", f"/api/v1/phone/transfers/{ident}")]
