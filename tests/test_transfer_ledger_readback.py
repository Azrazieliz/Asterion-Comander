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
    monkeypatch.setattr(t._workers, "submit", forbidden)
    monkeypatch.setattr(batches._worker, "submit", forbidden)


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


def _isolated_ledgers(tmp_path, monkeypatch):
    monkeypatch.setenv("ASTERION_DIAGNOSTIC_ROOT", str(tmp_path / "journal"))
    for name in ("_jobs", "_cancels", "_active_sources"):
        monkeypatch.setattr(t, name, {})
    monkeypatch.setattr(batches, "_active", {})


def _seed_completed_receive(tmp_path, monkeypatch, change):
    """The child finished local validation before the parent recorded its result."""
    _isolated_ledgers(tmp_path, monkeypatch)
    content = b"abcd"
    size, digest = len(content), hashlib.sha256(content).hexdigest()
    name = "report.bin"
    plan = {"id": "b" * 32, "name": name, "size": size, "bytes_sent": size,
            "export_id": "c" * 32, "destination_key": "d" * 64, "destination_parent_key": "f" * 64,
            "state": "verifying", "verified": False, "expected_sha256": digest}
    parent = {"id": BATCH, "kind": "batch", "direction": "phone_to_pc", "pairing_key": "1" * 64,
              "state": "transferring", "size": size, "created_at": 1, "updated_at": 2, "children": [plan]}
    child = {key: plan[key] for key in ("id", "size", "bytes_sent", "export_id",
                                       "destination_key", "destination_parent_key")}
    child.update(direction=parent["direction"], pairing_key=parent["pairing_key"], state="completed",
                 pc_name=name, android_name=name, sha256=digest, publication_pending=False,
                 expected_export_size=size, expected_export_name=name, expected_export_sha256=digest,
                 staging_file_key="2" * 64, prefix_sha256=digest,
                 result={"direction": parent["direction"], "verified": True, "reconciled_local": True,
                         "name": name, "size": size, "sha256": digest, "transport": "native-wss"})
    if change in ("historical", "historical-plan-name"):
        for key in ("publication_pending", "prefix_sha256", "staging_file_key", "expected_export_size",
                    "expected_export_name", "expected_export_sha256", "android_name"):
            child.pop(key)
        child["result"].pop("reconciled_local")
        if change == "historical-plan-name":
            child.pop("pc_name")
    elif change == "different-pc-and-source-names":
        child.update(expected_export_name="original.bin", android_name="original.bin")
    elif change == "pending":
        child["publication_pending"] = True
    elif change == "different-size":
        child["expected_export_size"] = size + 1
    elif change == "non-integral":
        child["expected_export_size"] = float(size)
    elif change == "different-source":
        child["android_name"] = "previous.bin"
    elif change == "different-destination":
        child["pc_name"] = "previous.bin"
    elif change == "different-prefix":
        child["prefix_sha256"] = "3" * 64
    elif change == "different-digest":
        child["expected_export_sha256"] = "4" * 64
    else:
        assert change == "exact"
    assert ledger.reserve_transfer_batch(parent)[2] is True
    ledger.save_transfer_receipt(child)
    return child["id"]


@pytest.mark.parametrize("view", ["original", "interrupted_batch"])
@pytest.mark.parametrize("change", ["exact", "historical", "pending", "different-size", "non-integral",
                                    "different-source", "different-destination", "different-prefix", "different-digest"])
def test_windows_publication_proof_survives_child_to_parent_reconciliation(
        tmp_path, monkeypatch, view, change):
    child_id = _seed_completed_receive(tmp_path, monkeypatch, change)
    saved, parent = ledger.get_transfer_receipt(child_id), ledger.read_transfer_batch(BATCH)
    _deny_interaction(monkeypatch)
    complete = change in ("exact", "historical")
    for _ in range(2):
        if view == "original":
            observed = t.transfer_status(child_id)
        else:
            batch = batches.status(BATCH)
            assert batch["worker_active"] is False and batch["replay_allowed"] is False
            assert batch["files_verified"] == int(complete)
            assert batch["state"] == ("completed" if complete else "outcome_unknown")
            observed, = batch["children"]
            assert observed["verified"] is complete
        assert observed["id"] == child_id
        if complete:
            assert observed["state"] == "completed" and observed["result"] == saved["result"]
        else:
            assert observed["state"] == "outcome_unknown" and not observed.get("result")
    assert ledger.get_transfer_receipt(child_id) == saved
    assert ledger.read_transfer_batch(BATCH) == parent


def test_windows_destination_and_original_export_may_have_different_names(tmp_path, monkeypatch):
    child_id = _seed_completed_receive(tmp_path, monkeypatch, "different-pc-and-source-names")
    _deny_interaction(monkeypatch)
    row = t.transfer_status(child_id)
    assert row["state"] == "completed" and row["android_name"] == "original.bin"
    assert row["result"]["name"] == row["pc_name"] == "report.bin"


def test_interrupted_legacy_batch_can_still_prove_destination_from_plan(tmp_path, monkeypatch):
    child_id = _seed_completed_receive(tmp_path, monkeypatch, "historical-plan-name")
    assert "pc_name" not in ledger.get_transfer_receipt(child_id)
    _deny_interaction(monkeypatch)
    batch = batches.status(BATCH)
    assert batch["state"] == "completed" and batch["files_verified"] == 1
    assert batch["children"][0]["id"] == child_id


@pytest.mark.parametrize("proof", ["absent", "matched", "different"])
def test_interrupted_forward_batch_cannot_drop_a_retained_bundle_digest(tmp_path, monkeypatch, proof):
    _isolated_ledgers(tmp_path, monkeypatch)
    row = dict(_legacy_record(), id="b" * 32, direction="pc_to_phone",
               source_key="c" * 64, pairing_key="1" * 64)
    if proof != "absent":
        row["prepared_bundle_sha256"] = row["sha256"] if proof == "matched" else "4" * 64
    plan = {"id": row["id"], "name": row["android_name"], "source_key": row["source_key"],
            "state": "verifying", "verified": False, "size": row["size"], "bytes_sent": row["size"]}
    parent = {"id": BATCH, "kind": "batch", "direction": row["direction"], "pairing_key": row["pairing_key"],
              "state": "transferring", "size": row["size"], "created_at": 1, "updated_at": 2, "children": [plan]}
    assert ledger.reserve_transfer_batch(parent)[2] is True
    ledger.save_transfer_receipt(row)
    _deny_interaction(monkeypatch)
    batch = batches.status(BATCH)
    assert batch["state"] == t.transfer_status(row["id"])["state"]
    assert batch["state"] == ("outcome_unknown" if proof == "different" else "completed")
    assert batch["files_verified"] == int(proof != "different")


@pytest.mark.parametrize("field", ["pairing_key", "destination_key", "destination_parent_key", "export_id"])
def test_exact_receive_cannot_resolve_a_different_batch_admission(tmp_path, monkeypatch, field):
    child_id = _seed_completed_receive(tmp_path, monkeypatch, "exact")
    revision, parent = ledger.read_transfer_batch(BATCH)
    owner = parent if field == "pairing_key" else parent["children"][0]
    owner[field] = "8" * len(owner[field])
    ledger.update_transfer_batch(parent, revision)
    _deny_interaction(monkeypatch)
    assert t.transfer_status(child_id)["state"] == "completed"
    batch = batches.status(BATCH)
    assert batch["state"] == "outcome_unknown" and batch["files_verified"] == 0
    assert batch["children"][0]["state"] == "outcome_unknown"


@pytest.mark.parametrize("export_id", ["2" * 32, "3" * 32], ids=["multiple-chunks", "empty-file"])
def test_windows_batch_reloads_actual_local_final_receipt_without_the_peer(env, monkeypatch, export_id):
    peer, safe, _, destination, _, reverse = env
    # In-memory peer + temporary files. Stop after the atomic Windows release,
    # before its parent can snapshot the child. Do not retry the transfer.
    def interrupt(*args):
        raise SystemExit("child committed before parent snapshot")

    with monkeypatch.context() as interrupted:
        interrupted.setattr(batches, "_accept", interrupt)
        with pytest.raises(SystemExit, match="child committed"):
            batches.start(reverse(export_id), safe)
    t._jobs.clear()
    parent = ledger.read_transfer_batch(BATCH)
    child_id = parent[1]["children"][0]["id"]
    saved = ledger.get_transfer_receipt(child_id)
    _deny_interaction(monkeypatch)
    expected = peer.exports[export_id]
    assert saved["publication_pending"] is False
    assert saved["prefix_sha256"] == hashlib.sha256((destination / expected["name"]).read_bytes()).hexdigest()
    assert saved["prefix_sha256"] == expected["sha256"]
    assert t.transfer_status(child_id)["state"] == "completed"
    recovered = batches.status(BATCH)
    assert recovered["state"] == "completed" and recovered["files_verified"] == 1
    assert recovered["children"][0]["result"] == saved["result"]
    assert ledger.get_transfer_receipt(child_id) == saved and ledger.read_transfer_batch(BATCH) == parent


@pytest.fixture
def joined_child(env, monkeypatch):
    from concurrent.futures import ThreadPoolExecutor

    # As in production, worker exceptions stay in their future.
    def run_child(fn, *args):
        # Join before the parent takes its first snapshot, as the peer fixture expects.
        with ThreadPoolExecutor(max_workers=1) as pool:
            return pool.submit(fn, *args)

    monkeypatch.setattr(t._workers, "submit", run_child)
    return env


@pytest.mark.parametrize("direction", ["pc_to_phone", "phone_to_pc"])
@pytest.mark.parametrize("committed", [False, True], ids=["before-commit", "after-commit"])
def test_lost_terminal_ack_does_not_split_single_and_batch_receipts(
        joined_child, monkeypatch, direction, committed):
    peer, safe, source, destination, forward, reverse = joined_child
    save = ledger.save_transfer_receipt
    pairing = t.phone_pairing
    outage = []

    def lost_ack(row):
        # The journal remains readable, but further writes are unavailable.
        if not outage:
            if row["state"] != "completed":
                return save(row)
            if committed:
                save(row)
        outage.append(row["id"])
        raise OSError("Terminal receipt acknowledgement unavailable")

    monkeypatch.setattr(ledger, "save_transfer_receipt", lost_ack)
    monkeypatch.setattr(t, "phone_pairing", lambda: None if outage else pairing())
    batches.start(forward("one.bin") if direction == "pc_to_phone" else reverse("1" * 32), safe)
    ident = outage[0]
    assert set(outage) == {ident} and not t._cancels and not t._active_sources
    if committed:
        assert len(outage) == 1  # Do not try to write uncertainty over verified completion.
    expected = (source / "one.bin").read_bytes()
    if direction == "pc_to_phone":
        assert peer.started == peer.finished == [ident] and bytes(peer.received[ident]) == expected
    else:
        assert peer.reads == [("1" * 32, 0)] and (destination / "one.bin").read_bytes() == expected

    _deny_interaction(monkeypatch)
    monkeypatch.setattr(t, "phone_pairing", lambda: None)
    saved = ledger.get_transfer_receipt(ident)
    parent = batches.status(BATCH)
    live = t.transfer_status(ident)
    t._jobs.clear()
    restored = t.transfer_status(ident)
    assert restored == saved and not live["worker_active"]
    assert saved["state"] == ("completed" if committed else "outcome_unknown")
    assert parent["files_verified"] == int(committed) and not parent["replay_allowed"]
    assert live["state"] == parent["state"] == restored["state"]
    assert live.get("result") == restored.get("result")
    assert bool(live.get("result")) is committed
    assert live["bytes_sent"] == restored["bytes_sent"] == len(expected)


@pytest.mark.parametrize("conflict", ["missing", "unreadable", "other-source", "other-snapshot",
                                      "wrong-type", "invalid-publication"])
def test_lost_terminal_ack_requires_the_exact_local_write(monkeypatch, conflict):
    row = _legacy_record()
    result = row.pop("result")
    if conflict == "invalid-publication":
        result["location"] = "Downloads/Asterion Control/another.bin"
    row.update(state="verifying", direction="pc_to_phone", source_key="1" * 64, recovered_bytes=0)
    attempted = []

    def interrupted(candidate):
        attempted.append(copy.deepcopy(candidate))
        raise OSError("Unacknowledged terminal write")

    def readback(ident):
        if conflict == "missing":
            return None
        if conflict == "unreadable":
            raise OSError("Journal unavailable")
        saved = dict(attempted[0], worker_active=False, source="durable_transfer_receipt")
        if conflict == "other-source":
            saved["source_key"] = "2" * 64
        elif conflict == "other-snapshot":
            saved["updated_at"] -= 1
        elif conflict == "wrong-type":
            saved["recovered_bytes"] = False  # False == 0, but not the same receipt.
        return saved

    monkeypatch.setattr(t, "_jobs", {row["id"]: row})
    monkeypatch.setattr(ledger, "save_transfer_receipt", interrupted)
    monkeypatch.setattr(ledger, "get_transfer_receipt", readback)
    with pytest.raises(RuntimeError, match="persistence failed"):
        t._update(row["id"], state="completed", result=result)
    assert row["state"] == "outcome_unknown" and not row.get("result") and len(attempted) == 1


@pytest.mark.parametrize("direction", ["pc_to_phone", "phone_to_pc"])
def test_lost_checkpoint_ack_uses_the_same_retained_offset_before_and_after_restart(joined_child, monkeypatch, direction):
    peer, safe, source, destination, forward, reverse = joined_child
    save = ledger.save_transfer_receipt
    pairing = t.phone_pairing
    committed = []

    def interrupted_write(row):
        durable = save(row)
        if not committed and row["state"] == "transferring" and row["bytes_sent"] == t.CHUNK:
            committed.append(durable)
            raise OSError("First durable checkpoint acknowledgement lost")
        return durable

    # Take the synthetic peer offline immediately after committing the first range.
    monkeypatch.setattr(ledger, "save_transfer_receipt", interrupted_write)
    monkeypatch.setattr(t, "phone_pairing", lambda: None if committed else pairing())

    request = forward("two.bin") if direction == "pc_to_phone" else reverse("2" * 32)
    batches.start(request, safe)
    assert len(committed) == 1 and not t._cancels and not t._active_sources
    ident = committed[0]["id"]
    saved = ledger.get_transfer_receipt(ident)
    assert saved["state"] == "outcome_unknown" and saved["bytes_sent"] == t.CHUNK
    expected = (source / "two.bin").read_bytes()[:t.CHUNK]
    if direction == "pc_to_phone":
        assert peer.started == [ident] and not peer.finished and bytes(peer.received[ident]) == expected
        assert saved["phone_transfer_id"] == ident
    else:
        assert peer.reads == [("2" * 32, 0)] and not (destination / "two.bin").exists()
        assert (destination / (".asterion-export-" + ident + ".part")).read_bytes() == expected
        assert saved["prefix_sha256"] == hashlib.sha256(expected).hexdigest()

    _deny_interaction(monkeypatch)
    monkeypatch.setattr(t, "phone_pairing", lambda: None)
    observed = t.transfer_status(ident)
    assert not observed["worker_active"] and observed["state"] == saved["state"]
    assert observed["bytes_sent"] == t.CHUNK and not observed.get("result")
    batch = batches.status(BATCH)
    assert batch["state"] == "outcome_unknown" and batch["bytes_sent"] == t.CHUNK
    assert not batch["files_verified"] and not batch["replay_allowed"]
    t._jobs.clear()
    assert t.transfer_status(ident) == observed == saved


@pytest.fixture(params=["prefix", "last-chunk"])
def interrupted_receive(env, monkeypatch, request):
    peer, safe, _, destination, _, reverse = env
    checkpoint = t.CHUNK if request.param == "prefix" else peer.exports["2" * 32]["size"]
    update = t._update

    def stop_after_checkpoint(key, **changes):
        update(key, **changes)
        if changes.get("bytes_sent") == checkpoint and "prefix_sha256" in changes:
            raise SystemExit("child checkpoint saved before parent progress")

    with monkeypatch.context() as interrupted:
        interrupted.setattr(t, "_update", stop_after_checkpoint)
        with pytest.raises(SystemExit, match="child checkpoint saved"):
            batches.start(reverse(), safe)
    t._jobs.clear()
    parent = ledger.read_transfer_batch(BATCH)
    partial_plan = parent[1]["children"][1]
    assert partial_plan["state"] == "dispatching" and partial_plan["bytes_sent"] == 0
    child = ledger.get_transfer_receipt(partial_plan["id"])
    assert child["state"] == "outcome_unknown" and child["bytes_sent"] == checkpoint
    stage = destination / (".asterion-export-" + child["id"] + ".part")
    prefix = stage.read_bytes()
    assert len(prefix) == checkpoint and hashlib.sha256(prefix).hexdigest() == child["prefix_sha256"]
    if checkpoint == child["size"]:
        assert child["prefix_sha256"] == child["sha256"] == partial_plan["expected_sha256"]
        assert not child.get("publication_pending") and not child.get("result")
    _deny_interaction(monkeypatch)
    return peer, destination, parent, child, stage, prefix


def test_interrupted_receive_batch_shows_the_last_child_checkpoint_without_replaying(interrupted_receive):
    peer, destination, parent, child, stage, prefix = interrupted_receive
    for _ in range(2):
        observed = batches.status(BATCH)
        assert observed["state"] == "outcome_unknown" and observed["files_verified"] == 1
        assert observed["worker_active"] is False and observed["replay_allowed"] is False
        done, partial, remaining = observed["children"]
        assert done["state"] == "completed" and remaining["state"] == "not_submitted"
        assert partial["state"] == "outcome_unknown" and partial["verified"] is False
        assert partial["bytes_sent"] == child["bytes_sent"] and not partial.get("result")
        assert observed["bytes_sent"] == peer.exports["1" * 32]["size"] + len(prefix)
        assert not {"prefix_sha256", "staging_file_key", "destination_key", "pairing_key"} & partial.keys()
    assert stage.read_bytes() == prefix and not (destination / child["pc_name"]).exists()
    assert ledger.get_transfer_receipt(child["id"]) == child and ledger.read_transfer_batch(BATCH) == parent


def test_last_child_checkpoint_requires_the_original_binding_and_never_rolls_back(interrupted_receive, monkeypatch):
    _, _, parent, child, _, _ = interrupted_receive
    original = ledger.get_transfer_receipt
    # Inconsistent or absent evidence must fall back to the original batch
    # snapshot. None of these candidates are written to the journal.
    for field, value in (
        ("id", "8" * 32), ("direction", "pc_to_phone"), ("pairing_key", "8" * 64),
        ("source", None), ("worker_active", True), ("state", "cancelled"),
        ("export_id", "8" * 32), ("destination_key", "8" * 64), ("destination_parent_key", "8" * 64),
        ("pc_name", "earlier.bin"), ("android_name", "earlier.bin"), ("expected_export_name", "earlier.bin"),
        ("sha256", "8" * 64), ("expected_export_sha256", "8" * 64), ("size", child["size"] + 1),
        ("expected_export_size", float(child["size"])), ("bytes_sent", float(t.CHUNK)),
        # A partial digest cannot attest the final extent, nor can a different whole digest.
        ("bytes_sent", child["size"]) if child["bytes_sent"] < child["size"] else ("prefix_sha256", "8" * 64),
        ("publication_pending", True), ("cancellation_requested", True),
        ("staging_file_key", None), ("prefix_sha256", None), ("result", {"verified": True}),
    ):
        candidate = dict(child, **{field: value})
        with monkeypatch.context() as override:
            override.setattr(ledger, "get_transfer_receipt", lambda key: candidate if key == child["id"] else original(key))
            partial = batches.status(BATCH)["children"][1]
            assert partial["bytes_sent"] == 0 and not partial["verified"], field
    newer = copy.deepcopy(parent[1])
    newer["children"][1]["bytes_sent"] = t.CHUNK + 1
    assert batches._public(newer, False)["children"][1]["bytes_sent"] == max(t.CHUNK + 1, child["bytes_sent"])
    assert batches._public(parent[1], True)["children"][1]["bytes_sent"] == 0
    for conflict in ("duplicate", "wrong-total", "cancelled", "stale-result"):
        inconsistent = copy.deepcopy(parent[1])
        if conflict == "duplicate":
            inconsistent["children"][-1]["id"] = child["id"]
        elif conflict == "wrong-total":
            inconsistent["size"] += 1
        elif conflict == "cancelled":
            inconsistent["state"] = "cancelled"
        else:
            inconsistent["children"][1]["result"] = {"verified": True}
        assert batches._public(inconsistent, False)["children"][1]["bytes_sent"] == 0, conflict
    assert ledger.get_transfer_receipt(child["id"]) == child and ledger.read_transfer_batch(BATCH) == parent


def _interrupt_send(env, monkeypatch, boundary):
    peer, safe, source, _, forward, _ = env
    update, deliver = t._update, type(peer).__call__

    def before_ack(instance, request):
        reply = deliver(instance, request)
        if request.url.path.startswith("/transfer/chunk/") and reply.json()["received"] == t.CHUNK:
            raise SystemExit("before acknowledgement")
        return reply

    def before_or_after_commit(key, **changes):
        chunk = changes.get("bytes_sent") == t.CHUNK
        if chunk and boundary == "before-commit":
            raise SystemExit("before checkpoint")
        update(key, **changes)
        if chunk:
            raise SystemExit("after checkpoint")

    with monkeypatch.context() as interrupted:
        if boundary == "before-ack":
            interrupted.setattr(type(peer), "__call__", before_ack)
        else:
            interrupted.setattr(t, "_update", before_or_after_commit)
        marker = {"before-ack": "before acknowledgement", "before-commit": "before checkpoint",
                  "committed": "after checkpoint"}[boundary]
        with pytest.raises(SystemExit, match=marker):
            batches.start(forward(), safe)
    t._jobs.clear()
    parent = ledger.read_transfer_batch(BATCH)
    plan = parent[1]["children"][1]
    assert plan["state"] == "dispatching" and plan["bytes_sent"] == 0
    child = ledger.get_transfer_receipt(plan["id"])
    assert child["state"] == "outcome_unknown" and child["transfer_protocol"] == 2
    assert child["phone_transfer_id"] == child["id"] and child["recovered_bytes"] == 0
    payload = (source / plan["name"]).read_bytes()
    assert hashlib.sha256(payload).hexdigest() == child["sha256"]
    assert bytes(peer.received[child["id"]]) == payload[:t.CHUNK]
    assert child["bytes_sent"] == (t.CHUNK if boundary == "committed" else 0)
    _deny_interaction(monkeypatch)
    return peer, parent, child


@pytest.mark.parametrize("boundary", ["before-ack", "before-commit", "committed"])
def test_forward_batch_counts_only_durably_acknowledged_partial_chunks(env, monkeypatch, boundary):
    peer, parent, child = _interrupt_send(env, monkeypatch, boundary)
    for _ in range(2):
        observed = batches.status(BATCH)
        assert observed["state"] == "outcome_unknown" and observed["files_verified"] == 1
        assert observed["worker_active"] is False and observed["replay_allowed"] is False
        done, partial, remaining = observed["children"]
        assert done["state"] == "completed" and remaining["state"] == "not_submitted"
        assert partial["state"] == "outcome_unknown" and partial["verified"] is False
        assert partial["bytes_sent"] == child["bytes_sent"] and not partial.get("result")
        assert observed["bytes_sent"] == done["size"] + child["bytes_sent"]
        assert not {"source_key", "pairing_key", "phone_transfer_id", "prepared_bundle_sha256"} & partial.keys()
    assert len(peer.started) == 2 and len(peer.finished) == 1
    assert ledger.get_transfer_receipt(child["id"]) == child and ledger.read_transfer_batch(BATCH) == parent


def test_forward_partial_checkpoint_requires_bound_observed_progress(env, monkeypatch):
    _, parent, child = _interrupt_send(env, monkeypatch, "committed")
    original = ledger.get_transfer_receipt

    def projected(record, **changes):
        candidate = dict(child, **changes)
        with monkeypatch.context() as override:
            override.setattr(ledger, "get_transfer_receipt", lambda key: candidate if key == child["id"] else original(key))
            partial = batches._public(record, False)["children"][1]
            assert partial["state"] == "outcome_unknown" and not partial["verified"]
            return partial["bytes_sent"]

    for field, value in (
        ("id", "8" * 32), ("direction", "phone_to_pc"), ("phone_transfer_id", "8" * 32),
        ("phone_transfer_id", None), ("transfer_protocol", 2.0), ("transfer_protocol", None),
        ("pairing_key", "8" * 64), ("source_key", "8" * 64), ("source", None), ("sha256", None),
        ("android_name", "earlier.bin"), ("pc_name", "different.bin"), ("prepared_bundle_sha256", "9" * 64),
        ("bytes_sent", float(t.CHUNK)), ("bytes_sent", child["size"]), ("recovered_bytes", None),
        ("recovered_bytes", t.CHUNK), ("recovered_bytes", 0.0), ("cancellation_requested", True),
        ("result", {"verified": True}), ("worker_active", True), ("state", "failed"),
    ):
        assert projected(parent[1], **{field: value}) == 0, field
    prepared = copy.deepcopy(parent[1])
    prepared["children"][1]["expected_sha256"] = child["sha256"]
    assert projected(prepared) == projected(prepared, prepared_bundle_sha256="9" * 64) == 0
    assert projected(prepared, prepared_bundle_sha256=child["sha256"]) == t.CHUNK
    assert ledger.get_transfer_receipt(child["id"]) == child and ledger.read_transfer_batch(BATCH) == parent


@pytest.mark.parametrize("phase,extra,expected", [
    ("cancelled", {}, "cancelled"), ("failed", {}, "failed"), ("receiving", {}, "outcome_unknown"),
    ("failed", {"verified": True}, "outcome_unknown"),
    ("cancelled", {"result": {"verified": True}}, "outcome_unknown"),
    ("cancelled", {"cancellation_requested": True}, "outcome_unknown"),
    ("failed", {"id": "8" * 32}, "outcome_unknown"),
])
def test_exact_android_stop_receipt_does_not_erase_acknowledged_batch_progress(
        env, monkeypatch, phase, extra, expected):
    with monkeypatch.context() as interrupted:
        peer, parent, child = _interrupt_send(env, interrupted, "committed")
        before = batches.status(BATCH)["children"][1]
        assert before["state"] == "outcome_unknown" and before["bytes_sent"] == t.CHUNK

    # An independent inspection of the original file resolves its status.
    # This fixture never requests cancellation or dispatches another transfer.
    calls = []

    def final_status(instance, request):
        calls.append((request.method, request.url.path))
        if calls != [("GET", "/transfer/status/" + child["phone_transfer_id"])]:
            pytest.fail("Only one read of the original Android status is expected")
        status = {"id": child["phone_transfer_id"], "phase": phase, "received": child["bytes_sent"],
                  "size": child["size"], "name": child["android_name"], "sha256": child["sha256"]}
        return t.httpx.Response(200, json={**status, **extra})

    monkeypatch.setattr(type(peer), "__call__", final_status)
    assert t.transfer_status(child["id"])["state"] == expected
    assert len(calls) == 1
    saved = ledger.get_transfer_receipt(child["id"])
    _deny_interaction(monkeypatch)
    for _ in range(2):
        restored = batches.status(BATCH)
        assert restored["state"] == "outcome_unknown" and restored["files_verified"] == 1
        assert restored["replay_allowed"] is False
        done, stopped, remaining = restored["children"]
        assert stopped["state"] == expected and not stopped["verified"] and not stopped.get("result")
        assert stopped["bytes_sent"] == t.CHUNK and restored["bytes_sent"] == done["size"] + t.CHUNK
        assert remaining["state"] == "not_submitted"
    if expected in ("cancelled", "failed"):
        # A stopped file does not need to advance its count again. The same
        # observation must not apply if the parent belongs to another source.
        current = copy.deepcopy(parent[1])
        current["children"][1].update(state="transferring", bytes_sent=t.CHUNK)
        assert batches._public(current, False)["children"][1]["state"] == expected
        current["children"][1]["source_key"] = "8" * 64
        assert batches._public(current, False)["children"][1]["state"] == "outcome_unknown"
    assert ledger.get_transfer_receipt(child["id"]) == saved and ledger.read_transfer_batch(BATCH) == parent
