"""Only mocked status GETs: exact Windows journal rows into the Android monitor policy.

The JVM check needs a local JDK 17+ and CONTROL_JSON_JAR, as for the other
native Android host probes. No dependency fetch or live service is used.
"""
import json
import os
from pathlib import Path
import shutil
import subprocess

import httpx
import pytest

from test_v6_native_transfer_finalization import _resume_fixture

ROOT = Path(__file__).resolve().parents[1]
PHASE = "android_publication_phase"


@pytest.fixture
def status_rows(tmp_path, monkeypatch):
    transfer, journal, _, ident, digest = _resume_fixture(tmp_path, monkeypatch)
    current = {"id": "phone-identifier", "name": "test.txt", "size": 4,
               "received": 4, "sha256": digest}
    done = {"ok": True, "size": 4, "sha256": digest, "name": "test (1).txt",
            "location": "Downloads/Asterion Control/test (1).txt", "uri": "content://media/1"}
    calls = []

    def serve(request):
        if request.method != "GET" or request.url.path != "/transfer/status/phone-identifier":
            pytest.fail("Only the existing Android status GET is permitted")
        calls.append(request.url.path)
        return httpx.Response(404 if current["phase"] == "absent" else 200, json=current)

    factory = httpx.Client
    monkeypatch.setattr(transfer.httpx, "Client",
                        lambda **kw: factory(transport=httpx.MockTransport(serve), **kw))

    def read(phase, **changes):
        current.update(phase=phase, **changes)
        if phase == "completed":
            current["result"] = done
        before = len(calls)
        row = transfer.transfer_status(ident)
        assert len(calls) == before + 1
        assert row["id"] == ident and row["worker_active"] is False
        assert PHASE not in journal.get_transfer_receipt(ident)
        assert PHASE not in transfer._jobs.get(ident, {})
        return row

    return read, transfer, journal, ident


@pytest.mark.parametrize("cached", [False, True])
def test_pending_android_publication_is_a_fresh_read_not_a_durable_success(status_rows, cached):
    read, transfer, journal, ident = status_rows
    if cached:
        transfer._jobs[ident] = journal.get_transfer_receipt(ident)
    for phase in ("verifying", "publishing"):
        row = read(phase)
        assert row["state"] == "outcome_unknown" and not row.get("result")
        assert row[PHASE] == phase and row["bytes_sent"] == row["size"] == 4
        assert row["error"] == "Transfer requires status review"
        assert PHASE not in read("absent")
    result = read("completed")
    assert result["state"] == "completed" and result["result"]["verified"] is True
    assert PHASE not in result


@pytest.mark.parametrize("phase,change", [
    ("receiving", {}), ("outcome_unknown", {}), ("failed", {}), ("cancelled", {}),
    ("verifying", {"received": 3}), ("verifying", {"received": 4.0}),
    ("publishing", {"name": "wrong.txt"}), ("publishing", {"id": "wrong-id"}),
    ("publishing", {"sha256": "b" * 64}), ("publishing", {"verified": True}),
    ("publishing", {"result": {}}), ("publishing", {"cancellation_requested": True}),
    ("publishing", {"cancellation_requested": "false"}),
])
def test_no_pending_observation_from_unrelated_or_inconsistent_status(status_rows, phase, change):
    read, *_ = status_rows
    assert PHASE not in read(phase, **change)


def test_retained_cancellation_cannot_be_overridden_by_a_publication_hint(status_rows):
    read, _, journal, ident = status_rows
    journal.save_transfer_receipt(dict(journal.get_transfer_receipt(ident), cancellation_requested=True))
    row = read("publishing")
    assert PHASE not in row and row["cancellation_requested"] is True


def test_a_terminal_journal_observation_wins_a_race_with_a_publication_hint(status_rows, monkeypatch):
    read, _, journal, _ = status_rows
    save = journal.save_transfer_receipt

    def finish_first(row):
        save(dict(row, state="cancelled"))
        return save(row)

    monkeypatch.setattr(journal, "save_transfer_receipt", finish_first)
    row = read("verifying")
    assert row["state"] == "cancelled" and PHASE not in row


def test_normalized_worker_receipts_reach_android_finality_in_order(status_rows, tmp_path):
    java = os.environ.get("JAVA") or shutil.which("java")
    jar = os.environ.get("CONTROL_JSON_JAR")
    if not java or not jar or not Path(jar).is_file():
        pytest.skip("JDK and CONTROL_JSON_JAR required")
    read, _, _, ident = status_rows
    rows = [read(phase) for phase in ("verifying", "publishing", "completed")]
    for row in rows:
        row.pop("pairing_key", None)
    source = ROOT / "android/app/src/main/java/com/asterion/control"
    test = ROOT / "tests/java/com/asterion/control/TransferPublicationContinuityTest.java"
    subprocess.run([java, "-m", "jdk.compiler/com.sun.tools.javac.Main", "-source", "17",
                    "-target", "17", "-proc:none", "-cp", jar, "-d", str(tmp_path),
                    str(source / "TransferCapacityPolicy.java"), str(source / "TransferReceiptCodec.java"),
                    str(test)], check=True, timeout=30)
    subprocess.run([java, "-cp", str(tmp_path) + os.pathsep + jar,
                    "com.asterion.control.TransferPublicationContinuityTest", ident],
                   input=json.dumps({"rows": rows}), text=True, check=True, timeout=30)
