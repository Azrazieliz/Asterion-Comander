"""Exercise the actual batch coordinator, receipt journal and child byte engines.

The peer is an isolated authenticated protocol fixture; no owner's phone,
Windows files, release artifact or external upload is used.
"""
from __future__ import annotations

import base64
import hashlib
import json
from pathlib import Path

import httpx
from httpx import Client as BaseHttpClient
import pytest
from fastapi import HTTPException
from pydantic import ValidationError

from asterion_remote import folder_operations as folders, native_transfer as t, native_transfer_batch as b, session_journal as j

BATCH="a"*32
DATA={"one.bin":b"one"*5000,"two.bin":bytes(range(256))*3000,"empty.bin":b""}
PAIR={"base_url":"http://192.168.3.8:8973","token":"x"*64}


class Immediate:
    def submit(self,fn,*args):fn(*args)


class Deferred:
    def __init__(self):self.pending=[]
    def submit(self,fn,*args):self.pending.append((fn,args))
    def run(self):
        fn,args=self.pending.pop(0);fn(*args)


class Peer:
    def __init__(self):
        self.pair=dict(PAIR)
        self.started=[];self.finished=[];self.received={};self.plans={}
        self.reads=[];self.list_calls=0;self.lose_start=False;self.change_export=False
        self.exports={}
        self.unavailable_count=None
        self.export_bytes={}
        for i,(name,data) in enumerate(DATA.items()):
            self.offer(str(i+1)*32,name,data)
    def offer(self,ident,name,data):
        self.export_bytes[ident]=data
        self.exports[ident]={"id":ident,"name":name,"size":len(data),
            "sha256":hashlib.sha256(data).hexdigest(),"state":"ready",
            "expires_at_ms":9_000_000_000_000,"chunk_max":512*1024}
    def __call__(self,req):
        assert req.headers["authorization"]=="Bearer "+self.pair["token"]
        if req.url.host=="127.0.0.1" or req.url.path.startswith("/transfer/export/"):
            native=req.url.host=="127.0.0.1"
            body=json.loads(req.content)
            path=body["path"] if native else req.url.path
            args=body.get("payload") if native else body
            if path=="/transfer/export/list":
                self.list_calls+=1
                exports=[dict(row) for row in self.exports.values()]
                if self.change_export and self.list_calls>1:exports[0]["sha256"]="f"*64
                value={"ok":True,"exports":exports}
                if self.unavailable_count is not None:value["unavailable_count"]=self.unavailable_count
            else:
                assert path=="/transfer/export/chunk"
                ident=args["export_id"];meta=self.exports[ident]
                offset,length=args["offset"],args["length"]
                self.reads.append((ident,offset))
                data=self.export_bytes[ident][offset:offset+length]
                assert len(data)==length
                value={**meta,"offset":offset,"length":length,
                    "chunk_sha256":hashlib.sha256(data).hexdigest(),
                    "data":base64.b64encode(data).decode()}
            return httpx.Response(200,json={"kind":"json","value":value} if native else value)
        path=req.url.path
        if path=="/health":
            return httpx.Response(200,json={"ok":True,"transfer_client_identity_v2":True})
        if path=="/transfer/start":
            plan=json.loads(req.content);ident=plan["request_id"]
            assert ident not in self.plans
            # The batch intent and child identity both exist before dispatch.
            parent=j.read_transfer_batch(BATCH)[1]
            assert any(row["id"]==ident and row["state"]=="dispatching" for row in parent["children"])
            assert j.get_transfer_receipt(ident)["phone_transfer_id"]==ident
            self.started.append(ident);self.plans[ident]=plan;self.received[ident]=bytearray()
            if self.lose_start:raise httpx.ReadTimeout("Lost start acknowledgement",request=req)
            return httpx.Response(200,json={**plan,"id":ident,"received":0,"phase":"receiving","chunk_max":512*1024})
        ident=path.rsplit("/",1)[1]
        plan=self.plans[ident];data=self.received[ident]
        if path.startswith("/transfer/chunk/"):
            assert int(req.headers["x-transfer-offset"])==len(data)
            data.extend(req.content)
            return httpx.Response(200,json={"id":ident,"received":len(data)})
        if path.startswith("/transfer/status/"):
            return httpx.Response(200,json={**plan,"id":ident,"received":len(data),
                "phase":"receiving","chunk_max":512*1024})
        assert path.startswith("/transfer/finish/")
        assert len(data)==plan["size"] and hashlib.sha256(data).hexdigest()==plan["sha256"]
        self.finished.append(ident)
        return httpx.Response(200,json={"ok":True,"size":len(data),"sha256":plan["sha256"],
            "name":plan["name"],"location":"Downloads/Asterion Control/"+plan["name"],
            "uri":"content://media/"+str(len(self.finished))})


@pytest.fixture
def env(tmp_path,monkeypatch):
    peer=Peer()
    root=tmp_path/"authorized";root.mkdir()
    source=root/"source";source.mkdir()
    destination=root/"received";destination.mkdir()
    for name,data in DATA.items():(source/name).write_bytes(data)
    monkeypatch.setenv("ASTERION_DIAGNOSTIC_ROOT",str(tmp_path/"journal"))
    for name in ("_jobs","_cancels","_active_sources"):monkeypatch.setattr(t,name,{})
    monkeypatch.setattr(b,"_active",{})
    monkeypatch.setattr(b,"_worker",Immediate())
    monkeypatch.setattr(t,"_workers",Immediate())
    monkeypatch.setattr(t,"phone_pairing",lambda:dict(peer.pair))
    factory=httpx.Client
    monkeypatch.setattr(t.httpx,"Client",lambda **kw:factory(transport=httpx.MockTransport(peer),**kw))
    def safe(value):
        path=Path(value).resolve()
        if not path.is_relative_to(root):raise HTTPException(403,"outside authorized root")
        return path
    def forward(*names):
        return b.BatchRequest(request_id=BATCH,direction="pc_to_phone",
            paths=[str(source/name) for name in (names or tuple(DATA))])
    def reverse(*ids):
        return b.BatchRequest(request_id=BATCH,direction="phone_to_pc",
            export_ids=list(ids or tuple(peer.exports)),destination_folder=str(destination))
    return peer,safe,source,destination,forward,reverse


def test_forward_batch_actual_bytes_and_durable_replay(env):
    peer,safe,source,dest,forward,_=env
    data=forward()
    assert b.start(data,safe)["id"]==BATCH
    row=b.status(BATCH)
    assert row["state"]=="completed" and row["files_verified"]==3
    assert row["bytes_sent"]==sum(map(len,DATA.values()))
    assert not row["worker_active"]
    assert len(peer.started)==len(peer.finished)==3
    for child in row["children"]:
        assert bytes(peer.received[child["id"]])==DATA[child["name"]]
        assert child["sha256"]==hashlib.sha256(DATA[child["name"]]).hexdigest()
        assert j.get_transfer_receipt(child["id"])["state"]=="completed"
        assert "source_key" not in child
    raw=json.dumps(j.read_transfer_batch(BATCH)[1])
    assert str(source) not in raw and peer.pair["token"] not in raw
    # A retry cannot re-open sources or replay completed children.
    for file in source.iterdir():file.unlink()
    assert b.start(data,safe)["status"]=="completed"
    assert len(peer.started)==3


def test_forward_batch_sends_exact_prepared_archive_and_retains_its_binding(env,monkeypatch):
    peer,safe,source,dest,forward,_=env
    monkeypatch.setattr(folders,"_worker",Immediate())
    ident="e"*32
    prepared=folders.start(folders.FolderRequest(request_id=ident,action="prepare",source_path=str(source),
                                                  destination_folder=str(dest)),safe)["result"]
    archive=Path(prepared["bundle_path"])
    data=b.BatchRequest(request_id=BATCH,direction="pc_to_phone",paths=[str(archive),str(source/"one.bin")])
    assert b.start(data,safe)["id"]==BATCH
    finished=b.status(BATCH)
    assert finished["state"]=="completed" and finished["files_verified"]==2
    child=finished["children"][0]
    saved=j.get_transfer_receipt(child["id"])
    assert child["sha256"]==saved["prepared_bundle_sha256"]==prepared["bundle_sha256"]
    assert bytes(peer.received[child["id"]])==archive.read_bytes()


def test_stale_prepared_archive_refuses_transactional_batch_preflight(env,monkeypatch):
    peer,safe,source,dest,forward,_=env
    monkeypatch.setattr(folders,"_worker",Immediate())
    prepared=folders.start(folders.FolderRequest(request_id="e"*32,action="prepare",source_path=str(source),
                                                  destination_folder=str(dest)),safe)["result"]
    archive=Path(prepared["bundle_path"])
    with archive.open("r+b") as output:output.write(b"changed")
    data=b.BatchRequest(request_id=BATCH,direction="pc_to_phone",paths=[str(source/"one.bin"),str(archive)])
    with pytest.raises(HTTPException) as exc:b.start(data,safe)
    assert exc.value.status_code==409
    assert not peer.started and j.read_transfer_batch(BATCH) is None


def test_reverse_batch_refuses_same_path_replacement_after_durable_admission(env,monkeypatch):
    peer,safe,source,dest,_,reverse=env
    worker=Deferred()
    monkeypatch.setattr(b,"_worker",worker)
    b.start(reverse(),safe)
    original=dest.with_name("original-destination")
    dest.rename(original);dest.mkdir()
    worker.run()
    row=b.status(BATCH)
    assert row["state"]=="failed" and row["files_verified"]==0
    assert row["children"][0]["error"]=="destination_directory_changed"
    assert all(child["state"]=="not_submitted" for child in row["children"])
    assert all(j.get_transfer_receipt(child["id"]) is None for child in row["children"])
    assert "destination_parent_key" not in row["children"][0]
    assert peer.list_calls==1 and not peer.reads
    assert list(dest.iterdir())==list(original.iterdir())==[]


@pytest.mark.parametrize("count", [None, 0], ids=["legacy", "complete"])
def test_phone_inventory_preserves_only_an_explicit_unavailable_count(env, count):
    peer, *_ = env
    peer.unavailable_count = count
    result = t.list_phone_exports()
    assert result["exports"] == list(peer.exports.values())
    if count is None:
        assert "unavailable_count" not in result
    else:
        assert result["unavailable_count"] == 0
    assert peer.list_calls == 1 and not peer.reads


@pytest.mark.parametrize("count", [True, -1, "1", 1 << 31])
def test_phone_inventory_does_not_infer_a_count_from_invalid_metadata(env, count):
    peer, *_ = env
    peer.unavailable_count = count
    with pytest.raises(HTTPException) as exc:
        t.list_phone_exports()
    assert exc.value.status_code == 503 and peer.list_calls == 1 and not peer.reads


def test_reverse_batch_actual_multichunk_and_zero_byte_publication(env):
    peer,safe,source,dest,_,reverse=env
    data=reverse()
    b.start(data,safe)
    row=b.status(BATCH)
    assert row["state"]=="completed" and row["files_verified"]==3,row
    assert {file.name:file.read_bytes() for file in dest.iterdir()}==DATA
    assert len([r for r in peer.reads if r[0]=="2"*32])==2
    assert not list(dest.glob(".asterion-export-*.part"))
    previous=list(peer.reads)
    b.start(data,safe)
    assert peer.reads==previous


@pytest.mark.parametrize("save", ["in-place", "new-copy"])
def test_windows_edit_before_receive_acknowledgement_stops_batch_without_replay(env, monkeypatch, save):
    """An editor saves during the final destination check, after published SHA readback."""
    import os

    peer, safe, _, dest, _, reverse = env
    target = dest / "two.bin"
    incoming = DATA[target.name]
    saved = incoming[::-1] if save == "in-place" else incoming
    checked, edits = [], []
    digest = t._digest_file

    def observe_readback(path, *args, **kwargs):
        result = digest(path, *args, **kwargs)
        if path == target:
            checked.append(result)
        return result

    def during_destination_check(value):
        path = safe(value)
        if path == target and checked and not edits:
            before = path.stat()
            if save == "in-place":
                with path.open("r+b") as editor:
                    editor.write(saved)
                os.utime(path, ns=(before.st_atime_ns, before.st_mtime_ns + 2_000_000_000))
            else:
                # A normal save-as can replace the file even with identical bytes.
                copy = dest / "editor-save.tmp"
                copy.write_bytes(saved)
                copy.replace(path)
            edits.append(path.stat().st_ino != before.st_ino)
        return path

    monkeypatch.setattr(t, "_digest_file", observe_readback)
    b.start(reverse(), during_destination_check)
    assert checked == [hashlib.sha256(incoming).hexdigest()] and edits == [save == "new-copy"]
    assert target.read_bytes() == saved and (dest / "one.bin").read_bytes() == DATA["one.bin"]
    t._jobs.clear()
    result = b.status(BATCH)
    first, changed, last = result["children"]
    child = t.transfer_status(changed["id"])
    assert child["state"] == "outcome_unknown", (save, child["state"], child.get("result"))
    assert not child.get("result") and not child["worker_active"] and child["publication_pending"]
    assert child["bytes_sent"] == len(incoming) and child["prefix_sha256"] == checked[0]
    assert result["state"] == "outcome_unknown" and result["files_verified"] == 1
    assert first["verified"] and not changed["verified"] and not result["replay_allowed"]
    assert changed["state"] == "outcome_unknown" and changed["bytes_sent"] == len(incoming)
    assert last["state"] == "not_submitted" and not (dest / last["name"]).exists()
    assert peer.reads == [("1" * 32, 0), ("2" * 32, 0), ("2" * 32, t.CHUNK)]


@pytest.mark.parametrize("hold_receive", [False, True], ids=["send-last", "receive-last"])
def test_opposite_directions_keep_same_name_and_size_receipts_independent(env, monkeypatch, hold_receive):
    """Both inline workers share the real queue/ledger. Hold one before publication."""
    import threading
    from concurrent.futures import ThreadPoolExecutor

    peer, safe, source, dest, forward, _ = env
    name, export_id = "two.bin", "2" * 32
    incoming = DATA[name]
    outgoing = incoming[::-1]
    (source / name).write_bytes(outgoing)
    send_id, receive_id = b._child_id(BATCH, 0), t.export_receive_id(export_id, dest / name)
    held, other = (receive_id, send_id) if hold_receive else (send_id, receive_id)
    jobs = {
        send_id: lambda: b.start(forward(name), safe),
        receive_id: lambda: t.start_export_receive(
            t.ExportReceiveRequest(export_id=export_id, pc_path=str(dest / name)), safe),
    }
    waiting, release = threading.Event(), threading.Event()
    update = t._update

    def observe(key, **changes):
        update(key, **changes)
        if key == held and changes.get("state") == "verifying":
            waiting.set()
            assert release.wait(10), "Opposite transfer did not settle"

    monkeypatch.setattr(t, "_update", observe)
    with ThreadPoolExecutor(max_workers=1) as callers:
        pending = callers.submit(jobs[held])
        try:
            assert waiting.wait(5), "Transfer never reached verification"
            jobs[other]()
            active, done = t.transfer_status(held), t.transfer_status(other)
            assert active["state"] == "verifying" and active["worker_active"] and not active["result"]
            assert done["state"] == "completed" and not done["worker_active"] and done["result"]["verified"]
            assert active["bytes_sent"] == done["bytes_sent"] == len(incoming)
            assert active["sha256"] != done["sha256"]
            if hold_receive:
                assert not (dest / name).exists() and peer.finished == [send_id]
                assert b.status(BATCH)["files_verified"] == 1
            else:
                assert (dest / name).read_bytes() == incoming and not peer.finished
                assert b.status(BATCH)["files_verified"] == 0
        finally:
            release.set()
        pending.result(timeout=5)

    assert not t._cancels and not t._active_sources
    t._jobs.clear()
    for ident, direction, payload in [(send_id, "pc_to_phone", outgoing), (receive_id, "phone_to_pc", incoming)]:
        row = t.transfer_status(ident)
        assert row["source"] == "durable_transfer_receipt" and row["state"] == "completed"
        assert row["direction"] == direction and row["result"]["sha256"] == hashlib.sha256(payload).hexdigest()
    assert b.status(BATCH)["files_verified"] == 1
    assert peer.started == peer.finished == [send_id] and bytes(peer.received[send_id]) == outgoing
    assert peer.list_calls == 1 and peer.reads == [(export_id, 0), (export_id, t.CHUNK)]
    assert (source / name).read_bytes() == outgoing and (dest / name).read_bytes() == incoming


def test_single_send_refuses_a_name_over_android_utf16_budget_before_queueing(env, monkeypatch):
    peer, safe, source, _, _, _ = env
    worker = Deferred()
    monkeypatch.setattr(t, "_workers", worker)
    ident = "7" * 32
    # 180 code points but 181 Java String code units.
    request = t.TransferRequest(request_id=ident, pc_path=str(source / "one.bin"), name="x" * 175 + "🎵.ogg")
    with pytest.raises(HTTPException) as exc:
        t.start_transfer(request, safe)
    assert exc.value.status_code == 422
    assert j.get_transfer_receipt(ident) is None and not worker.pending and not peer.started

    # A previously admitted ID is still a receipt lookup, never new work.
    j.save_transfer_receipt({"id": ident, "state": "outcome_unknown", "direction": "pc_to_phone",
                             "source_key": t._source_key(source / "one.bin", request.name),
                             "pairing_key": t._pairing_key(peer.pair), "android_name": request.name})
    assert t.start_transfer(request, safe)["status"] == "outcome_unknown"
    assert not worker.pending and not peer.started


def test_batch_preflight_refuses_invalid_file_before_any_dispatch(env):
    peer,safe,source,_,forward,_=env
    with pytest.raises(HTTPException) as exc:b.start(forward("one.bin","missing.bin"),safe)
    assert exc.value.status_code==404
    assert peer.started==[] and j.read_transfer_batch(BATCH) is None


def test_batch_reverse_refuses_existing_destination_before_any_read(env):
    peer,safe,_,dest,_,reverse=env
    (dest/"two.bin").write_bytes(b"owner")
    with pytest.raises(HTTPException) as exc:b.start(reverse(),safe)
    assert exc.value.status_code==409
    assert (dest/"two.bin").read_bytes()==b"owner"
    assert not (dest/"one.bin").exists() and peer.reads==[]


@pytest.mark.parametrize("joined_length", [2048, 2049], ids=["exact-limit", "over-limit"])
def test_reverse_batch_preflights_every_joined_child_request_before_dispatch(env, joined_length):
    peer, safe, _, folder, _, _ = env
    # Valid nested folders, each component under 160 characters. The parent
    # selector fits in both cases; only its second joined filename may not.
    folder = folder.resolve()
    while 1980 - len(str(folder)) > 160:
        folder /= "d" * 99
    folder /= "d" * (1980 - len(str(folder)) - 1)
    folder.mkdir(parents=True)
    name = "b" * (joined_length - len(str(folder)) - 5) + ".bin"
    assert len(str(folder / name)) == joined_length
    first, second = "1" * 32, "4" * 32
    peer.offer(second, name, DATA["two.bin"])
    request = b.BatchRequest(request_id=BATCH, direction="phone_to_pc", export_ids=[first, second],
                             destination_folder=str(folder))
    if joined_length > 2048:
        with pytest.raises(HTTPException) as exc:
            b.start(request, safe)
        assert exc.value.status_code == 422 and str(folder) not in exc.value.detail
        assert peer.list_calls == 1 and j.read_transfer_batch(BATCH) is None
        assert not peer.reads and not list(folder.iterdir()), (peer.reads, [f.name for f in folder.iterdir()])
        for ident, leaf in [(first, "one.bin"), (second, name)]:
            assert j.get_transfer_receipt(t.export_receive_id(ident, folder / leaf)) is None
        # A refused preflight must not consume the request ID.
        folder = folder.parent
        request = b.BatchRequest(request_id=BATCH, direction="phone_to_pc", export_ids=[first, second],
                                 destination_folder=str(folder))
    b.start(request, safe)
    assert b.status(BATCH)["files_verified"] == 2
    assert (folder / "one.bin").read_bytes() == DATA["one.bin"]
    assert (folder / name).read_bytes() == DATA["two.bin"]
    assert str(folder) not in json.dumps(j.read_transfer_batch(BATCH)[1])


def test_cancel_before_dispatch_leaves_all_children_not_submitted(env,monkeypatch):
    peer,safe,_,_,forward,_=env
    queued=Deferred();monkeypatch.setattr(b,"_worker",queued)
    b.start(forward(),safe)
    assert b.cancel(BATCH)["ok"]
    queued.run()
    row=b.status(BATCH)
    assert row["state"]=="cancelled" and row["files_verified"]==0
    assert {c["state"] for c in row["children"]}=={"not_submitted"}
    assert peer.started==[]


@pytest.mark.parametrize("direction",["forward","reverse"])
def test_cancel_while_dispatch_marker_is_saved_prevents_child_request(env,monkeypatch,direction):
    peer,safe,_,_,forward,reverse=env
    update=j.update_transfer_batch
    def pause_at_durable_dispatch(record,revision):
        retained=update(record,revision)
        if any(c["state"]=="dispatching" for c in record["children"]):
            assert b.cancel(BATCH)["ok"]
        return retained
    monkeypatch.setattr(j,"update_transfer_batch",pause_at_durable_dispatch)
    b.start((forward if direction=="forward" else reverse)(),safe)
    parent=b.status(BATCH)
    assert parent["state"]=="cancelled" and parent["files_verified"]==0
    assert {c["state"] for c in parent["children"]}=={"not_submitted"}
    assert all(j.get_transfer_receipt(c["id"]) is None for c in parent["children"])
    assert peer.started==[] and peer.reads==[]


@pytest.mark.parametrize("index", [0, 1], ids=["first", "after-verified-sibling"])
def test_batch_stop_reaches_forward_worker_before_hashing_dispatches(env, monkeypatch, index):
    peer, safe, _, _, forward, _ = env
    update = t._update
    signals, stops = [], []

    def during_hash(key, **changes):
        update(key, **changes)
        if changes.get("state") == "hashing":
            # The worker may start before its submit call returns to the parent.
            signals.append(t._cancels[key])
            if len(signals) == index + 1:
                stops.append((key, b.cancel(BATCH)))

    monkeypatch.setattr(t, "_update", during_hash)
    b.start(forward(), safe)
    saved = b.status(BATCH)
    child = saved["children"][index]
    assert stops == [(child["id"], {"ok": True, "state": "cancelling", "kind": "batch"})]
    assert peer.started == peer.finished == [c["id"] for c in saved["children"][:index]]
    assert [signal.is_set() for signal in signals] == [False] * index + [True]
    assert saved["files_verified"] == index and saved["bytes_sent"] == index * len(DATA["one.bin"])
    assert saved["state"] == child["state"] == "cancelled"
    assert j.get_transfer_receipt(child["id"])["state"] == "cancelled"
    for remaining in saved["children"][index + 1:]:
        assert remaining["state"] == "not_submitted" and j.get_transfer_receipt(remaining["id"]) is None


def test_batch_stop_between_polls_reaches_the_current_receive_before_release(env, monkeypatch):
    from concurrent.futures import ThreadPoolExecutor
    from threading import Event
    from types import SimpleNamespace

    peer, safe, _, dest, _, reverse = env
    target = dest / "two.bin"
    ident = t.export_receive_id("2" * 32, target)
    held, proceed = Event(), Event()
    workers, decisions = [], []

    def final_lookup(value):
        path = safe(value)
        if path == target and not held.is_set() and (j.get_transfer_receipt(ident) or {}).get("publication_pending"):
            held.set()
            if not proceed.wait(5):
                pytest.fail("Coordinator never reached the stop window")
        return path

    def between_polls(delay):
        # The file becomes ready and the owner stops the batch during one
        # poll interval. Finish the child before the coordinator polls again.
        if not held.wait(5):
            pytest.fail("Receive did not reach the pre-release directory check")
        decisions.append(b.cancel(BATCH))
        proceed.set()
        workers[0].result(timeout=5)

    with ThreadPoolExecutor(max_workers=1) as pool:
        def dispatch(fn, *args):
            workers.append(pool.submit(fn, *args))
            return workers[-1]

        monkeypatch.setattr(t._workers, "submit", dispatch)
        monkeypatch.setattr(b, "time", SimpleNamespace(time=b.time.time, sleep=between_polls))
        try:
            b.start(reverse("2" * 32, "3" * 32), final_lookup)
        finally:
            proceed.set()
        assert len(workers) == 1
        workers[0].result(timeout=5)

    assert decisions == [{"ok": True, "state": "cancelling", "kind": "batch"}]
    t._jobs.clear()
    saved = b.status(BATCH)
    current, next_file = saved["children"]
    assert not target.exists(), (saved["state"], current["state"])
    assert current["id"] == ident and current["state"] == "outcome_unknown" and not current["verified"]
    assert saved["files_verified"] == 0 and not saved["worker_active"] and not saved["replay_allowed"]
    assert current["bytes_sent"] == len(DATA["two.bin"])
    assert (dest / (".asterion-export-" + ident + ".part")).read_bytes() == DATA["two.bin"]
    assert next_file["state"] == "not_submitted" and j.get_transfer_receipt(next_file["id"]) is None
    assert peer.reads == [("2" * 32, 0), ("2" * 32, t.CHUNK)]


def test_source_changed_after_preflight_refused_without_dispatch(env,monkeypatch):
    peer,safe,source,_,forward,_=env
    queued=Deferred();monkeypatch.setattr(b,"_worker",queued)
    b.start(forward(),safe)
    (source/"one.bin").write_bytes(b"changed length")
    queued.run()
    row=b.status(BATCH)
    assert row["state"]=="failed" and row["files_verified"]==0
    assert {c["state"] for c in row["children"]}=={"not_submitted"}
    assert peer.started==[]


def test_pairing_change_stops_after_first_verified_child(env,monkeypatch):
    peer,safe,_,_,forward,_=env
    accept=b._accept
    def rotate(child,row):
        accept(child,row);peer.pair["token"]="replacement"
    monkeypatch.setattr(b,"_accept",rotate)
    b.start(forward(),safe)
    row=b.status(BATCH)
    assert row["state"]=="failed" and row["files_verified"]==1
    assert [c["state"] for c in row["children"]]==["completed","not_submitted","not_submitted"]
    assert len(peer.started)==1
    with pytest.raises(HTTPException) as exc:b.start(forward(),safe)
    assert exc.value.status_code==409


def test_batch_waits_for_receiving_status_after_lost_finish_reply(env, monkeypatch):
    """The first GET can reach Android before its original finish has run."""
    import threading
    from concurrent.futures import ThreadPoolExecutor
    from types import SimpleNamespace

    peer, safe, _, _, forward, _ = env
    first = b._child_id(BATCH, 0)
    blocked, sampled = threading.Event(), threading.Event()
    handle, status = Peer.__call__, t.transfer_status
    finish, reads, observed = [], [], []

    def delayed(self, req):
        if req.url.path == "/transfer/finish/" + first:
            finish.append(req)  # Hold the single original request until after the first status.
            raise httpx.ReadTimeout("lost finish reply", request=req)
        reply = handle(self, req)
        if req.url.path == "/transfer/status/" + first:
            reads.append(req.method)
            if len(reads) == 1:
                return reply  # Android's ordinary receiving row, all bytes staged.
            blocked.set()
            if not sampled.wait(5):
                raise AssertionError("Parent missed the active child")
            result = handle(self, finish[0]).json()
            return httpx.Response(200, json=dict(reply.json(), phase="completed", result=result))
        return reply

    def observe(ident):
        if ident == first and not observed:
            # Hold back the second GET until the real parent sees the first.
            assert peer.started == [first] and not peer.finished
            observed.append(status(ident))
            sampled.set()
            return observed[0]
        return status(ident)

    class Overlap(Immediate):
        def submit(self, fn, ident, *args):
            if ident != first:
                return super().submit(fn, ident, *args)
            children.submit(fn, ident, *args)
            if not blocked.wait(8):
                pytest.fail("No second status check: " + str(t._jobs[ident].get("error")))

    monkeypatch.setattr(t, "time", SimpleNamespace(
        time=t.time.time, monotonic=t.time.monotonic, sleep=lambda _: None))
    monkeypatch.setattr(Peer, "__call__", delayed)
    monkeypatch.setattr(t, "transfer_status", observe)
    with ThreadPoolExecutor(max_workers=1) as children:
        monkeypatch.setattr(t, "_workers", Overlap())
        b.start(forward("one.bin", "empty.bin"), safe)
    row = b.status(BATCH)
    assert (row["state"], row["files_verified"], observed[0]["state"]) == ("completed", 2, "transferring")
    assert observed[0]["worker_active"] and not observed[0]["result"]
    assert observed[0]["bytes_sent"] == len(DATA["one.bin"])
    assert reads == ["GET", "GET"] and len(finish) == 1
    assert peer.started == peer.finished == [c["id"] for c in row["children"]]


def test_lost_start_stops_batch_and_retains_exact_child_id(env):
    peer,safe,_,_,forward,_=env
    peer.lose_start=True
    b.start(forward(),safe)
    row=b.status(BATCH)
    assert row["state"]=="outcome_unknown" and row["files_verified"]==0
    first=row["children"][0]
    assert first["state"]=="outcome_unknown"
    assert j.get_transfer_receipt(first["id"])["phone_transfer_id"]==first["id"]
    assert [c["state"] for c in row["children"][1:]]==["not_submitted","not_submitted"]
    b.start(forward(),safe)
    assert len(peer.started)==1 and peer.finished==[]


def test_worker_loss_after_child_publication_reconciles_locally_without_replay(env,monkeypatch):
    peer,safe,_,_,forward,_=env
    original=b._accept
    def stop_after_child(*args):raise SystemExit("test worker stopped after child commit")
    monkeypatch.setattr(b,"_accept",stop_after_child)
    with pytest.raises(SystemExit):b.start(forward(),safe)
    monkeypatch.setattr(b,"_accept",original)
    t._jobs.clear()
    row=b.status(BATCH)
    assert row["state"]=="outcome_unknown" and row["files_verified"]==1
    assert [c["state"] for c in row["children"]]==["completed","not_submitted","not_submitted"]
    b.start(forward(),safe)
    assert len(peer.started)==len(peer.finished)==1


def test_changed_prepared_snapshot_stays_pinned_through_child_resume(env):
    peer,safe,_,dest,_,reverse=env
    peer.change_export=True
    b.start(reverse(),safe)
    row=b.status(BATCH)
    first=row["children"][0]
    assert row["state"]=="outcome_unknown" and first["state"]=="outcome_unknown"
    assert peer.reads==[] and not list(dest.iterdir())
    retained=j.get_transfer_receipt(first["id"])
    assert retained["expected_export_sha256"]==peer.exports["1"*32]["sha256"]
    t.start_export_receive(t.ExportReceiveRequest(export_id="1"*32,
        pc_path=str(dest/"one.bin")),safe,expected_id=first["id"])
    assert t.transfer_status(first["id"])["state"]=="outcome_unknown"
    assert peer.reads==[] and not list(dest.iterdir())


def test_identity_cannot_bind_different_manifest_or_single_file(env,monkeypatch):
    peer,safe,source,_,forward,_=env
    queued=Deferred();monkeypatch.setattr(b,"_worker",queued)
    b.start(forward(),safe)
    with pytest.raises(HTTPException) as exc:b.start(forward("one.bin"),safe)
    assert exc.value.status_code==409
    with pytest.raises(ValueError):
        j.save_transfer_receipt({"id":BATCH,"state":"queued"})
    assert len(queued.pending)==1
    assert peer.started==[]


def test_batch_request_rejects_mixed_directions_and_unbounded_lists():
    with pytest.raises(ValidationError):
        b.BatchRequest(request_id=BATCH,direction="pc_to_phone",paths=["a"],export_ids=["1"*32])
    with pytest.raises(ValidationError):
        b.BatchRequest(request_id=BATCH,direction="pc_to_phone",paths=["a"]*65)
    with pytest.raises(ValidationError):
        b.BatchRequest(request_id=BATCH,direction="phone_to_pc",export_ids=["not-an-id"],destination_folder=".")


def test_reverse_destination_redirection_at_child_admission_is_refused(env):
    peer,safe,source,dest,_,reverse=env
    wanted=dest/"one.bin"
    alternative=source/"unintended.bin"
    calls=0
    def changing(value):
        nonlocal calls
        resolved=safe(value)
        if resolved==wanted:
            calls+=1
            if calls>=3:return alternative
        return resolved
    b.start(reverse("1"*32),changing)
    row=b.status(BATCH)
    assert calls==3
    assert row["state"]=="failed" and row["children"][0]["state"]=="not_submitted"
    assert peer.reads==[] and not wanted.exists() and not alternative.exists()


def test_detached_batch_status_reconciles_real_android_publication_without_replay(env,monkeypatch):
    peer,safe,source,_,forward,_=env
    deferred=Deferred()
    monkeypatch.setattr(b,"_worker",deferred)
    b.start(forward("one.bin"),safe)
    # Simulate loss after the admitted child was dispatched and Android's
    # finalization began, before the Windows parent could record completion.
    revision,record=j.read_transfer_batch(BATCH)
    child=record["children"][0]
    child["state"]="dispatching"
    record["state"]="transferring"
    j.update_transfer_batch(record,revision)
    b._active.clear()
    deferred.pending.clear()
    ident=child["id"]
    payload=DATA["one.bin"]
    digest=hashlib.sha256(payload).hexdigest()
    j.save_transfer_receipt({"id":ident,"direction":"pc_to_phone","state":"verifying",
        "batch_parent_id":BATCH,"pairing_key":record["pairing_key"],
        "source_key":child["source_key"],"android_name":child["name"],"pc_name":child["name"],
        "size":child["size"],"bytes_sent":child["size"],"sha256":digest,
        "phone_transfer_id":ident,"transfer_protocol":2,"recovered_bytes":0})
    calls=[]
    def remote(req):
        calls.append((req.method,req.url.path))
        assert req.method=="GET" and req.url.path=="/transfer/status/"+ident
        return httpx.Response(200,json={"id":ident,"name":child["name"],"sha256":digest,
            "size":len(payload),"received":len(payload),"phase":"completed","verified":True,
            "result":{"ok":True,"name":child["name"],"sha256":digest,"size":len(payload),
                "location":"Downloads/Asterion Control/"+child["name"],"uri":"content://downloads/123","verified":True}})
    monkeypatch.setattr(t.httpx,"Client",lambda **kw:BaseHttpClient(transport=httpx.MockTransport(remote),**kw))
    status=b.status(BATCH)
    assert status["state"]=="completed" and status["files_verified"]==1
    assert status["children"][0]["verified"] is True
    assert j.get_transfer_receipt(ident)["state"]=="completed"
    assert b.status(BATCH)["state"]=="completed"
    assert calls==[("GET","/transfer/status/"+ident)]
    assert not peer.started and not peer.finished


def test_batch_status_does_not_read_unmatched_child_receipt(env,monkeypatch):
    peer,safe,_,_,forward,_=env
    deferred=Deferred()
    monkeypatch.setattr(b,"_worker",deferred)
    b.start(forward("one.bin"),safe)
    revision,record=j.read_transfer_batch(BATCH)
    child=record["children"][0]
    child["state"]="dispatching"
    record["state"]="transferring"
    j.update_transfer_batch(record,revision)
    b._active.clear();deferred.pending.clear()
    # Historical/orphan child receipt with the same ID but unbound parent.
    j.save_transfer_receipt({"id":child["id"],"direction":"pc_to_phone","state":"verifying",
        "pairing_key":record["pairing_key"],"source_key":child["source_key"],
        "android_name":child["name"],"pc_name":child["name"],"size":child["size"],"bytes_sent":child["size"],
        "sha256":hashlib.sha256(DATA["one.bin"]).hexdigest(),"phone_transfer_id":"other"})
    monkeypatch.setattr(t,"transfer_status",lambda _:pytest.fail("Unbound child status must not dispatch"))
    status=b.status(BATCH)
    assert status["state"]=="outcome_unknown" and status["files_verified"]==0


def test_bound_reverse_batch_child_receipt_survives_recovery_only_for_original_pair(env):
    peer,safe,_,dest,_,reverse=env
    original="a"*64; replacement="b"*64
    peer.change_export=True
    b.start(reverse(),safe,worker_key=original)
    row=b.status(BATCH,worker_key=original)
    child=row["children"][0]
    assert row["state"]=="outcome_unknown" and child["state"]=="outcome_unknown"
    assert j.read_transfer_batch(BATCH)[1]["worker_key"]==original
    assert j.get_transfer_receipt(child["id"])["receive_worker_key"]==original
    assert original not in json.dumps(row) and peer.reads==[]
    request=t.ExportReceiveRequest(export_id=child["export_id"],pc_path=str(dest/child["name"]))
    for operation in (lambda:b.status(BATCH,worker_key=replacement),
                      lambda:b.cancel(BATCH,worker_key=replacement),
                      lambda:b.start(reverse(),safe,worker_key=replacement),
                      lambda:t.verify_resolved_receive_pair(child["id"],replacement),
                      lambda:t.start_export_receive(request,safe,expected_id=child["id"],worker_key=replacement)):
        with pytest.raises(HTTPException):operation()
    assert not j.read_transfer_batch(BATCH)[1].get("stop_requested") and peer.reads==[]
    peer.pair["token"]="y"*64
    with pytest.raises(HTTPException):b.status(BATCH,worker_key=original)
    with pytest.raises(HTTPException):t.start_export_receive(request,safe,expected_id=child["id"],worker_key=original)
    peer.pair["token"]=PAIR["token"]
    # Reconnect the original worker and explicitly resume the exact child;
    # neither parent nor its unsubmitted siblings are replayed.
    t._jobs.clear();peer.change_export=False
    assert t.start_export_receive(request,safe,expected_id=child["id"],worker_key=original)["id"]==child["id"]
    row=b.status(BATCH,worker_key=original)
    assert row["files_verified"]==1 and [c["state"] for c in row["children"]]==["completed","not_submitted","not_submitted"]
    assert {f.name:f.read_bytes() for f in dest.iterdir()}=={child["name"]:DATA[child["name"]]}
    before=list(peer.reads)
    b.start(reverse(),safe,worker_key=original)
    assert peer.reads==before


def test_bound_parent_revocation_prevents_later_child_dispatch(env,monkeypatch):
    peer,safe,_,dest,_,reverse=env
    allowed=True
    def authority():
        if not allowed:raise HTTPException(401,"Original bearer revoked")
    original=b._accept
    def revoke(child,row):
        nonlocal allowed
        original(child,row)
        allowed=False
    monkeypatch.setattr(b,"_accept",revoke)
    b.start(reverse(),safe,worker_key="a"*64,authority=authority)
    row=b.status(BATCH,worker_key="a"*64)
    assert row["files_verified"]==1
    assert [c["state"] for c in row["children"]]==["completed","not_submitted","not_submitted"]
    assert {f.name:f.read_bytes() for f in dest.iterdir()}=={"one.bin":DATA["one.bin"]}
    assert {ident for ident,_ in peer.reads}=={"1"*32}


def test_original_batch_scope_refuses_successor_pair_before_any_admission(env,monkeypatch):
    peer,safe,_,dest,_,reverse=env
    worker=hashlib.sha256(("w"*48).encode()).hexdigest()
    pin=b._batch_scope_pin(BATCH,"phone_to_pc",t._pairing_key(peer.pair),worker)
    original=b.BatchRequest.model_validate({**reverse().model_dump(exclude_none=True),"scope_pin":pin})
    peer.pair["token"]="y"*64 # changed during the Android request's flight
    with pytest.raises(HTTPException) as exc:b.start(original,safe,worker_key=worker)
    assert exc.value.status_code==409 and peer.list_calls==0 and peer.reads==[]
    assert j.read_transfer_batch(BATCH) is None and not list(dest.iterdir())
    peer.pair["token"]=PAIR["token"]
    with pytest.raises(HTTPException):b.start(original,safe,worker_key="f"*64)
    with pytest.raises(HTTPException):b.start(original,safe)
    assert peer.list_calls==0 and j.read_transfer_batch(BATCH) is None
    # Change while planning, after actual read-only inventory but before the
    # durable parent admission. No child is admitted or dispatched.
    prepare=b._prepare
    def changed(*args,**kwargs):
        plans=prepare(*args,**kwargs)
        peer.pair["token"]="y"*64
        return plans
    monkeypatch.setattr(b,"_prepare",changed)
    with pytest.raises(HTTPException):b.start(original,safe,worker_key=worker)
    assert j.read_transfer_batch(BATCH) is None and peer.reads==[] and not list(dest.iterdir())
    monkeypatch.setattr(b,"_prepare",prepare);peer.pair["token"]=PAIR["token"]
    b.start(original,safe,worker_key=worker)
    assert b.status(BATCH,worker_key=worker)["files_verified"]==3
    previous=list(peer.reads)
    b.start(original,safe,worker_key=worker)
    assert peer.reads==previous
    with pytest.raises(HTTPException):b.start(reverse(),safe,worker_key=worker)
    assert peer.reads==previous


def test_android_and_worker_batch_scope_pin_match_exact_bytes(tmp_path):
    import os,shutil,subprocess
    jdk=os.environ.get("CONTROL_JDK")
    java=str(Path(jdk)/"bin/java") if jdk else shutil.which("java")
    javac=str(Path(jdk)/"bin/javac") if jdk else shutil.which("javac")
    if not java or not javac:pytest.skip("JDK required")
    base=Path(__file__).resolve().parents[1]/"android/app/src/main/java/com/asterion/control"
    main=(base/"MainActivity.java").read_text()
    protocol=(base/"NexusLibraryProtocol.java").read_text()
    helper=main[main.index("  static String batchScopePin("):main.index("  private void submitBatch(",main.index("  static String batchScopePin("))]
    hashing=protocol[protocol.index("    static String hash("):protocol.index("    static final class Grant")]
    (tmp_path/"Scope.java").write_text("import java.nio.charset.StandardCharsets;import java.security.MessageDigest;\n"+
        "class NexusLibraryProtocol{"+hashing+"}\npublic class Scope{"+helper+
        "public static void main(String[] args)throws Exception{System.out.println(batchScopePin(args[0],args[1],args[2],args[3]));}}")
    subprocess.run([javac,"-d",str(tmp_path),str(tmp_path/"Scope.java")],check=True,timeout=20)
    phone,windows="p"*48+"é","w"*48
    for direction in ("pc_to_phone","phone_to_pc"):
        observed=subprocess.check_output([java,"-cp",str(tmp_path),"Scope",BATCH,direction,phone,windows],text=True,timeout=10).strip()
        expected=b._batch_scope_pin(BATCH,direction,hashlib.sha256(phone.encode()).hexdigest(),hashlib.sha256(windows.encode()).hexdigest())
        assert observed==expected
