"""Offline Windows byte engines and journal rows into the read-only Android monitor.

The JVM callback and decoder checks need a local JDK 17+ and CONTROL_JSON_JAR, as for the other
native Android host probes. No dependency fetch or live service is used.
"""
import json
import os
from pathlib import Path
import shutil
import subprocess

import httpx
import pytest
from fastapi import FastAPI, HTTPException
from fastapi.testclient import TestClient as ASGIClient

from asterion_remote import native_routes, native_transfer, native_transfer_batch as batches
from test_bidirectional_native_transfer import DATA as EXPORT_BYTES, SHA as EXPORT_SHA, receiver
from test_native_transfer_batch import BATCH, DATA, Deferred, env
from test_transfer_ledger_readback import _interrupt_send, interrupted_receive
from test_v6_native_transfer_finalization import _resume_fixture

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "android/app/src/main/java/com/asterion/control"
HOST = ROOT / "tests/java/com/asterion/control"
PHASE = "android_publication_phase"


def test_batch_name_preflight_matches_the_actual_android_receiver(env, monkeypatch, tmp_path):
    java = os.environ.get("JAVA") or shutil.which("java")
    if not java:
        pytest.skip("JDK 17+ required")
    peer, safe, source, _, forward, _ = env
    boundary, too_long = ("x" * n + "🎵.ogg" for n in (174, 175))
    for name in (boundary, too_long):
        (source / name).write_bytes(DATA["one.bin"])

    # Run the real leaf check without constructing a service, storing a file
    # on Android or opening a connection. Enforce it in the in-memory peer.
    store = (SOURCE / "TransferStore.java").read_text(encoding="utf-8")
    check = store[store.index("  private static String filename("):store.index("  synchronized JSONObject start(")]
    probe = tmp_path / "WireNames.java"
    probe.write_text("class WireNames {\n" + check + """
        public static void main(String[] args) {
            for(String name:args)try{filename(name);System.out.println("ok");}
            catch(IllegalArgumentException rejected){System.out.println("refused");}
        }
    }
    """, encoding="utf-8")
    names = ("one.bin", boundary, too_long)
    subprocess.run([java, "-m", "jdk.compiler/com.sun.tools.javac.Main", "-source", "17", "-target", "17",
                    "-encoding", "UTF-8", "-proc:none", "-d", str(tmp_path), str(probe)],
                   check=True, timeout=30)
    verdict = subprocess.run([java, "-cp", str(tmp_path), "WireNames", *names], text=True,
                             stdout=subprocess.PIPE, check=True, timeout=30).stdout.splitlines()
    assert verdict == ["ok", "ok", "refused"]
    accepted = {name for name, result in zip(names, verdict) if result == "ok"}
    original = type(peer).__call__
    starts = []

    def receiver(self, request):
        if request.url.path == "/transfer/start":
            name = json.loads(request.content)["name"]
            starts.append(name)
            if name not in accepted:
                return httpx.Response(400, json={"error": "Unsafe filename"})
        return original(self, request)

    monkeypatch.setattr(type(peer), "__call__", receiver)
    refusal = None
    try:
        batches.start(forward("one.bin", too_long), safe)
    except HTTPException as exc:
        refusal = exc.status_code
    assert refusal == 422 and not starts, (refusal, len(starts), len(peer.finished))
    assert batches.status(BATCH) is None and not peer.finished
    batches.start(forward(boundary), safe)
    assert starts == [boundary] and batches.status(BATCH)["files_verified"] == 1
    assert bytes(peer.received[peer.finished[0]]) == DATA["one.bin"]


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


def monitor_blocks(main):
    """Select only transfer code; the real request and lifecycle services stay out of the JVM."""
    def through(start, end, after=None):
        assert main.count(start) == 1, f"Transfer source anchor changed: {start}"
        begin = main.index(start)
        anchor = main.index(after, begin) if after else begin
        return main[begin:main.index(end, anchor) + len(end)]

    # Stop at the closing brace at the original indentation. Do not rely on
    # neighboring UI elements, comments or unrelated lifecycle handlers.
    return {
        "TRANSFER_FIELDS": through("  private String activeTransferId=", "private boolean transferSubmitting=false;"),
        "TRANSFER_METHODS": (
            through("  private static final class TransferRequestFailure", "\n  }\n")
            + through("  private void releaseTransferMonitor()", "\n  }\n", "  private boolean transferPollCurrent(")
            + through("  private void pollWifiTransfer(", "\n  }\n")),
        "TRANSFER_RESTORE": through('    String savedTransfer=prefs.getString("active_transfer_id",', "\n    }\n"),
        "TRANSFER_SAVE": through("    if(transferWindow!=null&&activeTransferId!=null&&retainedReadAllowed(", "\n    }\n"),
    }


def test_retained_monitor_source_stays_read_only_and_connected_to_foreground():
    # Keep these checks executable even on runners without an Android JSON jar.
    main = (SOURCE / "MainActivity.java").read_text(encoding="utf-8")
    blocks = monitor_blocks(main)
    monitor = "".join(blocks["TRANSFER_METHODS"].split())
    assert monitor.count("pcTransferRequest(") == 1
    assert 'pcTransferRequest("/api/v1/phone/transfers/"+id,"GET",null)' in monitor
    assert 'if(readOnly&&!retainedReadAllowed(id))return;' in monitor
    assert 'file.awaitingPublication&&retained&&retainedReadAllowed(id)' in monitor
    assert 'if(!readOnly)offerVerifiedControlUpdate(receipt)' in monitor
    assert 'beginTransferPolling(savedTransfer,true,evidence)' in blocks["TRANSFER_RESTORE"]
    assert 'transferWindow.checkpoint(prefs.getString("last_transfer_id",""))' in blocks["TRANSFER_SAVE"]
    resume = main.split("@Override protected void onResume()", 1)[1].split(
        "@Override public void onRequestPermissionsResult", 1)[0]
    assert resume.index("AgentService.PREF_REMOTE_ENABLED") < resume.index("recheckPausedTransfer();")
    assert resume.index("visibleActivity =") < resume.index("recheckPausedTransfer();")
    pause = main.split("@Override protected void onPause()", 1)[1].split(
        "@Override protected void onDestroy()", 1)[0]
    assert "if(visibleActivity.get()==this)" in pause and "WeakReference<>(null)" in pause


@pytest.fixture(scope="module")
def host_classes(tmp_path_factory):
    java = os.environ.get("JAVA") or shutil.which("java")
    jar = os.environ.get("CONTROL_JSON_JAR")
    if not java or not jar or not Path(jar).is_file():
        pytest.skip("JDK and CONTROL_JSON_JAR required")
    out = tmp_path_factory.mktemp("transfer_monitor")
    activity = (HOST / "TransferMonitorLifecycleTest.java.in").read_text(encoding="utf-8")
    for marker, body in monitor_blocks((SOURCE / "MainActivity.java").read_text(encoding="utf-8")).items():
        placeholder = f"/* {marker} */"
        assert activity.count(placeholder) == 1
        activity = activity.replace(placeholder, body)
    generated = out / "TransferMonitorLifecycleTest.java"
    generated.write_text(activity, encoding="utf-8")
    subprocess.run([java, "-m", "jdk.compiler/com.sun.tools.javac.Main", "-source", "17",
                    "-target", "17", "-encoding", "UTF-8", "-proc:none", "-cp", jar, "-d", str(out),
                    str(SOURCE / "TransferCapacityPolicy.java"), str(SOURCE / "TransferReceiptCodec.java"),
                    str(HOST / "TransferPublicationContinuityTest.java"), str(generated)], check=True, timeout=30)
    return java, str(out) + os.pathsep + jar


def _run_host(host_classes, harness, ident, payload):
    java, classpath = host_classes
    subprocess.run([java, "-cp", classpath, "com.asterion.control." + harness, ident],
                   input=json.dumps(payload), text=True, check=True, timeout=30)


@pytest.mark.parametrize("harness", ["TransferPublicationContinuityTest", "TransferMonitorLifecycleTest"])
def test_normalized_worker_receipts_reach_android_finality_in_order(status_rows, host_classes, harness):
    read, _, _, ident = status_rows
    rows = [read("verifying")]
    absent = read("absent")
    rows.extend([read("publishing"), read("completed")])
    for row in [*rows, absent]:
        row.pop("pairing_key", None)
    _run_host(host_classes, harness, ident, {"rows": rows, "absent": absent})


def test_interrupted_receive_batch_reaches_android_as_unverified_progress(interrupted_receive, host_classes):
    peer, _, _, _, _, prefix = interrupted_receive
    expected = peer.exports["1" * 32]["size"] + len(prefix)
    total = sum(row["size"] for row in peer.exports.values())
    _run_host(host_classes, "TransferMonitorLifecycleTest", BATCH,
              {"interruptedBatch": batches.status(BATCH), "expectedDirection": "phone_to_pc",
               "checkpoint": expected, "total": total})


@pytest.mark.parametrize("boundary", ["before-ack", "before-commit", "committed"])
def test_forward_batch_counts_the_acknowledged_checkpoint_on_android(env, monkeypatch, host_classes, boundary):
    peer, parent, child = _interrupt_send(env, monkeypatch, boundary)
    first, _, _ = parent[1]["children"]
    expected = len(peer.received[first["id"]])
    if boundary == "committed":
        expected += len(peer.received[child["id"]])
    _run_host(host_classes, "TransferMonitorLifecycleTest", BATCH,
              {"interruptedBatch": batches.status(BATCH), "expectedDirection": "pc_to_phone",
               "checkpoint": expected, "total": parent[1]["size"]})


@pytest.mark.parametrize("direction", ["pc_to_phone", "phone_to_pc"])
def test_batch_finality_across_android_recreation(env, monkeypatch, host_classes, direction):
    """Observe the worker in order, not a manually assembled 'completed' payload."""
    peer, safe, _, dest, forward, reverse = env
    worker = Deferred()
    monkeypatch.setattr(batches, "_worker", worker)
    request = forward() if direction == "pc_to_phone" else reverse()
    batches.start(request, safe)
    rows = [batches.status(BATCH)]
    update = batches.journal.update_transfer_batch

    def observe(record, revision):
        saved = update(record, revision)
        if sum(child["verified"] for child in record["children"]) == len(rows):
            rows.append(batches.status(BATCH))
        return saved

    monkeypatch.setattr(batches.journal, "update_transfer_batch", observe)
    worker.run()
    batches.transfer._jobs.clear()
    rows.append(batches.status(BATCH))
    assert [(r["files_verified"], r["worker_active"]) for r in rows] == [
        (0, True), (1, True), (2, True), (3, True), (3, False)]
    assert rows[2]["bytes_sent"] == rows[2]["size"] == sum(map(len, DATA.values()))
    assert rows[2]["children"][-1]["size"] == 0
    assert all(r["direction"] == direction and not r["replay_allowed"] for r in rows)
    if direction == "pc_to_phone":
        assert {c["name"]: bytes(peer.received[c["id"]]) for c in rows[-1]["children"]} == DATA
    else:
        assert {f.name: f.read_bytes() for f in dest.iterdir()} == DATA
    _run_host(host_classes, "TransferMonitorLifecycleTest", BATCH, {"batchRows": rows})


@pytest.mark.parametrize("lost_commit", [False, True])
def test_windows_publication_through_status_route_and_android(
        receiver, tmp_path, monkeypatch, host_classes, lost_commit):
    """Same published bytes; only a committed receipt may settle Android's monitor."""
    peer, receive = receiver
    worker = Deferred()
    monkeypatch.setattr(native_transfer, "_workers", worker)
    dest = tmp_path / "Réception 1.bin"
    ident = receive(dest)["id"]
    app = FastAPI()
    app.include_router(native_routes.router)
    token = "offline-status-fixture-" + "0" * 32
    monkeypatch.setenv("ASTERION_API_TOKEN", token)
    with ASGIClient(app, headers={"Authorization": "Bearer " + token}) as client:
        def status():
            response = client.get("/api/v1/phone/transfers/" + ident)
            assert response.status_code == 200
            row = response.json()
            assert row["id"] == ident and row["direction"] == "phone_to_pc"
            row.pop("pairing_key", None)
            return row

        rows = [status()]
        update = native_transfer._update

        def observe(key, **changes):
            if lost_commit and changes.get("state") == "completed":
                raise SystemExit("after local publication")
            update(key, **changes)
            if changes.get("bytes_sent") == native_transfer.CHUNK or changes.get("publication_pending") is True:
                rows.append(status())

        monkeypatch.setattr(native_transfer, "_update", observe)
        if lost_commit:
            with pytest.raises(SystemExit, match="after local publication"):
                worker.run()
        else:
            worker.run()
        native_transfer._jobs.clear()
        rows.append(status())

    assert dest.read_bytes() == EXPORT_BYTES
    assert peer.offsets == [0, native_transfer.CHUNK, 2 * native_transfer.CHUNK]
    assert [path for _, path in peer.routes] == ["/transfer/export/list"] + ["/transfer/export/chunk"] * 3
    assert [r["state"] for r in rows] == ["queued", "transferring", "verifying",
                                         "outcome_unknown" if lost_commit else "completed"]
    assert rows[0]["size"] == 0 and rows[2]["publication_pending"] is True
    assert rows[3]["source"] == "durable_transfer_receipt"
    assert rows[3]["bytes_sent"] == len(EXPORT_BYTES) and rows[3]["prefix_sha256"] == EXPORT_SHA
    assert rows[3]["worker_active"] is False and rows[3]["publication_pending"] is lost_commit
    assert rows[3]["android_name"] != dest.name == rows[3]["pc_name"]
    _run_host(host_classes, "TransferMonitorLifecycleTest", ident,
              {"receiveRows": rows, "lostCommit": lost_commit, "name": dest.name, "digest": EXPORT_SHA})


@pytest.mark.parametrize("direction", ["pc_to_phone", "phone_to_pc"])
@pytest.mark.parametrize("size,remaining", [(4 << 30, native_transfer.CHUNK), (native_transfer.TRANSFER_LIMIT, 1)])
def test_large_progress_does_not_round_missing_bytes_to_completion(
        host_classes, monkeypatch, direction, size, remaining):
    """Exact active counters only, not a physical multi-gigabyte transfer."""
    ident = "c" * 32
    job = dict(id=ident, direction=direction, state="transferring", size=size,
               bytes_sent=size - remaining, sha256="d" * 64)
    monkeypatch.setattr(native_transfer, "_jobs", {ident: job})
    monkeypatch.setattr(native_transfer, "_cancels", {ident: object()})
    partial = native_transfer.transfer_status(ident)
    job.update(state="verifying", bytes_sent=size)
    _run_host(host_classes, "TransferMonitorLifecycleTest", ident,
              {"partial": partial, "full": native_transfer.transfer_status(ident)})


def test_verified_transfer_text_source_uses_exact_local_receipt_and_source_bytes(tmp_path):
    javac = os.environ.get("JAVAC") or shutil.which("javac")
    java = os.environ.get("JAVA") or shutil.which("java")
    jar = os.environ.get("CONTROL_JSON_JAR")
    if not javac or not java or not jar or not Path(jar).is_file():
        pytest.skip("JDK and CONTROL_JSON_JAR required")
    sources = [SOURCE / (name + ".java") for name in
               ("TransferReceiptCodec", "TransferCapacityPolicy", "ProjectSourceText", "TransferTextPin")]
    subprocess.run([javac, "--release", "17", "-encoding", "UTF-8", "-cp", jar, "-d", str(tmp_path),
                    *map(str, sources), str(HOST / "TransferTextPinTest.java")], check=True, timeout=60)
    result = subprocess.run([java, "-cp", str(tmp_path) + os.pathsep + jar, "com.asterion.control.TransferTextPinTest"],
                            check=True, text=True, capture_output=True, timeout=60)
    assert "verified_transfer_text_source_passed" in result.stdout
