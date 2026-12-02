import io
import json
import os
import time
import urllib.error
from unittest.mock import patch

import pytest
from fastapi.testclient import TestClient

from asterion_remote import github_bridge, storage_maintenance
from asterion_remote import app as control
from asterion_remote.interaction_sessions import SessionRequest, Step, perform


def create_cache_entry(root, digest="a" * 56, payload=b"regenerable download"):
    data = root.joinpath(*digest[:5], digest + ".body")
    data.parent.mkdir(parents=True, exist_ok=True)
    data.write_bytes(payload)
    old = time.time() - 10 * 86400
    os.utime(data, (old, old))
    return data


def test_upload_cache_plan_never_touches_installed_files(tmp_path):
    root = tmp_path / "Cache" / "http-v2"
    disposable = create_cache_entry(root)
    original = disposable.parent / "owner-model.gguf"
    original.write_bytes(b"retained model")
    recent = create_cache_entry(root, "b" * 56)
    os.utime(recent, None)

    plan = storage_maintenance.cache_plan(root, 7)
    assert plan["files"] == 1
    assert plan["candidate_bytes"] == disposable.stat().st_size
    receipt = storage_maintenance.clean_cache(root, 7, plan["plan_id"])
    assert receipt["ok"] and receipt["removed_files"] == 1
    assert receipt["removed_file_bytes"] == plan["candidate_bytes"]
    assert not disposable.exists()
    assert original.read_bytes() == b"retained model"
    assert recent.is_file()
    with pytest.raises(storage_maintenance.StorageFailure, match="contents changed"):
        storage_maintenance.clean_cache(root, 7, plan["plan_id"])


def test_replaced_cache_data_is_not_removed(tmp_path):
    data = create_cache_entry(tmp_path)
    plan = storage_maintenance.cache_plan(tmp_path, 7)
    data.write_bytes(b"changed")
    with pytest.raises(storage_maintenance.StorageFailure, match="contents changed"):
        storage_maintenance.clean_cache(tmp_path, 7, plan["plan_id"])
    assert data.read_bytes() == b"changed"


def test_storage_routes_distinguish_authentication_scope_and_maintenance(tmp_path, monkeypatch):
    token = "test-local-owner-" * 4
    monkeypatch.setenv("ASTERION_API_TOKEN", token)
    monkeypatch.setattr(control, "ROOT", tmp_path / "allowed")
    monkeypatch.setattr(control, "EXTRA_ROOTS", [])
    monkeypatch.setattr(control, "ALLOW_SHELL", True)
    control.ROOT.mkdir()
    auth = {"Authorization": "Bearer " + token}
    client = TestClient(control.app)
    assert client.get("/api/v1/maintenance/storage").status_code == 401
    assert client.get("/api/v1/maintenance/storage", headers=auth).json()["ok"]
    bad = client.post("/api/v1/commands", headers=auth,
                      json={"cwd": str(tmp_path), "command": "echo probe"})
    assert bad.status_code == 403
    assert bad.json()["detail"] == "Working directory is outside configured Control roots"

    root = tmp_path / "pip" / "Cache" / "http-v2"
    data = create_cache_entry(root)
    monkeypatch.setattr(storage_maintenance, "cache_directory", lambda: root)
    plan = client.post("/api/v1/maintenance/storage/cache/plan", headers=auth, json={}).json()
    bad = client.post("/api/v1/maintenance/storage/cache/clean", headers=auth,
                      json={"plan_id": plan["plan_id"], "path": str(tmp_path)})
    assert bad.status_code == 422 and data.is_file()
    cleaned = client.post("/api/v1/maintenance/storage/cache/clean", headers=auth,
                          json={"plan_id": plan["plan_id"]})
    assert cleaned.json()["removed_files"] == 1 and not data.exists()


def test_bridge_uses_typed_storage_route_and_preserves_safe_error_code():
    with patch.object(github_bridge, "pc", return_value={"ok": True}) as pc:
        github_bridge.run({"op": "pc_storage_inventory"}, "token")
        pc.assert_called_once_with("/api/v1/maintenance/storage", "token", "GET", None)
    with pytest.raises(ValueError, match="Unsupported"):
        github_bridge.run({"op": "pc_storage_cache_clean", "params": {"path": "C:\\"}}, "token")

    content = json.dumps({"detail": "Path outside configured roots"}).encode()
    failure = urllib.error.HTTPError("http://worker/api/v1/commands", 403, "Forbidden",
                                     None, io.BytesIO(content))
    receipt = github_bridge.native_http_failure(failure)
    assert receipt["error_code"] == "path_outside_configured_roots"
    assert receipt["http_status"] == 403


def test_task_storage_steps_use_direct_policy_and_verified_plan(tmp_path, monkeypatch):
    with pytest.raises(ValueError, match="Windows target"):
        SessionRequest(device="phone", steps=[Step(kind="storage_inventory")])

    cache = tmp_path / "cache"
    disposable = create_cache_entry(cache)
    monkeypatch.setattr(storage_maintenance, "cache_directory", lambda: cache)
    monkeypatch.setattr(control, "ROOT", cache)
    monkeypatch.setattr(control, "EXTRA_ROOTS", [])
    monkeypatch.setattr(control, "ALLOW_SHELL", True)

    analyzed = perform(Step(kind="storage_analyze"), "pc")
    assert analyzed["total_bytes_scanned"] == disposable.stat().st_size
    plan = perform(Step(kind="storage_cache_plan"), "pc")
    with pytest.raises(ValueError, match="plan_id"):
        perform(Step(kind="storage_cache_clean"), "pc")
    assert disposable.is_file()
    result = perform(Step(kind="storage_cache_clean",
                          payload={"plan_id": plan["plan_id"]}), "pc")
    assert result["removed_files"] == 1
    assert not disposable.exists()
