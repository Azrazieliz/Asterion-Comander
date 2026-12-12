"""Read-only proof for historical Control transfer receipts.

Use real disposable SQLite journals, never a deployed bridge or paired device.
The short row forms below are the original publication and batch fixtures
(test_v6_native_transfer_finalization.LEGACY and test_native_transfer_batch.Peer).
TransferIdentityProbe.java uses the full external Downloads row. An older
Android ID can differ from the native job ID; no ID is derived on readback.
"""
import copy
import hashlib

import pytest

from asterion_remote import native_transfer as t, native_transfer_batch as batches, session_journal as ledger
from test_native_transfer_batch import BATCH, env


def _deny_interaction(monkeypatch):
    def forbidden(*args, **kwargs):
        pytest.fail("Historical completion inspection must not probe, replay or rewrite")

    monkeypatch.setattr(t, "phone_pairing", forbidden)
    monkeypatch.setattr(t.httpx, "Client", forbidden)
    monkeypatch.setattr(ledger, "save_transfer_receipt", forbidden)
    monkeypatch.setattr(ledger, "update_transfer_batch", forbidden)


def _legacy_record():
    digest = hashlib.sha256(b"abcd").hexdigest()
    result = {"name": "sample (1).bin", "size": 4, "sha256": digest, "verified": True,
              "transport": "private-wifi", "location": "Downloads/Asterion Control/sample (1).bin",
              "android_uri": "content://downloads/857"}
    # Direction, transfer_protocol and verified_before_release were not
    # required by older forward receipts. A collision suffix is legitimate.
    return {"id": "a" * 32, "phone_transfer_id": "legacy-phone-identifier", "state": "completed",
            "android_name": "sample.bin", "size": 4, "bytes_sent": 4, "sha256": digest, "result": result}


@pytest.mark.parametrize("uri", ["content://downloads/857", "content://media/1",
                                 "content://media/external/downloads/42"])
def test_historical_rows_remain_visible_without_a_probe_or_rewrite(tmp_path, monkeypatch, uri):
    monkeypatch.setenv("ASTERION_DIAGNOSTIC_ROOT", str(tmp_path / "journal"))
    monkeypatch.setattr(t, "_jobs", {})
    row = _legacy_record()
    row["result"]["android_uri"] = uri
    ledger.save_transfer_receipt(row)
    saved = ledger.get_transfer_receipt(row["id"])
    _deny_interaction(monkeypatch)
    assert t.transfer_status(row["id"]) == saved
    assert ledger.get_transfer_receipt(row["id"]) == saved


@pytest.mark.parametrize("conflict", ["uri", "location", "extent", "digest", "verified", "direction"])
def test_inconsistent_completed_row_is_not_verified_and_is_not_rewritten(tmp_path, monkeypatch, conflict):
    monkeypatch.setenv("ASTERION_DIAGNOSTIC_ROOT", str(tmp_path / "journal"))
    monkeypatch.setattr(t, "_jobs", {})
    row = _legacy_record()
    if conflict == "uri":
        row["result"]["android_uri"] = "content://"
    elif conflict == "location":
        row["result"]["location"] = "Downloads/Asterion Control/not-the-reported-name.bin"
    elif conflict == "extent":
        row["result"]["size"] = 4.9
    elif conflict == "digest":
        row["result"]["sha256"] = "e" * 64
    elif conflict == "verified":
        row["result"]["verified"] = False
    else:
        row["result"]["direction"] = "phone_to_pc"
    ledger.save_transfer_receipt(row)
    saved = ledger.get_transfer_receipt(row["id"])
    _deny_interaction(monkeypatch)
    for _ in range(2):
        inspected = t.transfer_status(row["id"])
        assert inspected["state"] == "outcome_unknown" and inspected["result"] is None
        assert inspected["phone_transfer_id"] == saved["phone_transfer_id"]
    assert ledger.get_transfer_receipt(row["id"]) == saved


@pytest.mark.parametrize("direction", ["pc_to_phone", "phone_to_pc"])
@pytest.mark.parametrize("conflict", ["destination", "bytes", "digest", "proof"])
def test_historical_batch_preserves_good_siblings_without_promoting_a_bad_child(
        env, monkeypatch, direction, conflict):
    _, safe, _, _, forward, reverse = env
    request = forward() if direction == "pc_to_phone" else reverse()
    batches.start(request, safe)
    verified = batches.status(BATCH)
    assert verified["state"] == "completed" and verified["files_verified"] == 3
    revision, retained = ledger.read_transfer_batch(BATCH)
    # Model a previously accepted inconsistent snapshot in this test's
    # disposable ledger, then forbid any further writes or live operations.
    child = retained["children"][0]
    if conflict == "destination":
        if direction == "pc_to_phone":
            child["result"]["android_uri"] = "content://media/external/images/1"
        else:
            child["result"]["name"] = "another.bin"
    elif conflict == "bytes":
        child["bytes_sent"] = child["size"] - 1
    elif conflict == "digest":
        child["result"]["sha256"] = "e" * 64
    else:
        child["verified"] = False
    ledger.update_transfer_batch(retained, revision)
    saved = copy.deepcopy(ledger.read_transfer_batch(BATCH))
    _deny_interaction(monkeypatch)
    inspected = batches.status(BATCH)
    assert inspected["state"] == "outcome_unknown" and inspected["files_verified"] == 2
    assert inspected["replay_allowed"] is False
    disputed, *other = inspected["children"]
    assert disputed["state"] == "outcome_unknown" and disputed["verified"] is False
    assert not disputed.get("result") and disputed["id"] == child["id"]
    assert other == verified["children"][1:]
    assert ledger.read_transfer_batch(BATCH) == saved


@pytest.mark.parametrize("conflict", ["size", "duplicate", "empty", "wrong-parent"])
def test_historical_batch_requires_a_consistent_manifest_for_aggregate_success(env, monkeypatch, conflict):
    _, safe, _, _, forward, _ = env
    batches.start(forward(), safe)
    _, retained = ledger.read_transfer_batch(BATCH)
    if conflict == "size":
        retained["size"] += 1
    elif conflict == "duplicate":
        retained["children"][0]["id"] = retained["children"][1]["id"]
    elif conflict == "wrong-parent":
        retained["children"][0]["id"] = BATCH
    else:
        retained.update(children=[], size=0)
    before = copy.deepcopy(retained)
    _deny_interaction(monkeypatch)
    inspected = batches._public(retained, False)
    assert inspected["state"] == "outcome_unknown" and inspected["replay_allowed"] is False
    assert inspected["error"] == "stored_manifest_evidence_inconsistent"
    assert retained == before
