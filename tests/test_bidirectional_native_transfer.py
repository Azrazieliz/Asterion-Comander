"""Real Windows/Linux filesystem receive with immutable Android export protocol.

No owner file or physical-device side effects. Android peer is a test-only
HTTP/WSS envelope fixture; emulator tests separately exercise its actual store.
"""
from __future__ import annotations

import base64
import hashlib
import json
import os
import threading
from pathlib import Path

import httpx
import pytest
from fastapi import HTTPException

from asterion_remote import native_transfer as t
from asterion_remote import native_phone_rpc as rpc
from asterion_remote import session_journal as journal

ID="1"*32
DATA=bytes(range(256))*4099+b"tail"
SHA=hashlib.sha256(DATA).hexdigest()
META={"id":ID,"name":"fixture.bin","size":len(DATA),"sha256":SHA,
      "state":"ready","expires_at_ms":9_000_000_000_000,"chunk_max":512*1024}
PAIR={"base_url":"http://192.168.10.8:8973","token":"x"*64}

class Immediate:
    def submit(self,fn,*args):fn(*args)

class Peer:
    def __init__(self):
        self.offsets=[]
        self.routes=[]
        self.fail_at=None
        self.transient_attempts={}
        self.after_transient=None
        self.after_list=None
        self.corrupt=False
        self.revoked=False
        self.no_wss=False
        self.deny_wss=False
    def __call__(self,req):
        body=json.loads(req.content)
        native=req.url.host=="127.0.0.1"
        path=body["path"] if native else req.url.path
        args=body.get("payload") if native else body
        self.routes.append((native,path))
        assert req.headers["authorization"]=="Bearer "+PAIR["token"]
        if native and self.no_wss:return httpx.Response(503,json={"detail":{"state":"no_session"}})
        if native and self.deny_wss:return httpx.Response(403,json={"detail":"denied"})
        if path=="/transfer/export/list":
            assert args=={}
            value={"ok":True,"exports":[] if self.revoked else [META]}
            if self.after_list:self.after_list()
        else:
            assert path=="/transfer/export/chunk"
            assert args["export_id"]==ID
            offset,length=args["offset"],args["length"]
            self.offsets.append(offset)
            if self.fail_at==offset:raise httpx.ReadTimeout("test interruption",request=req)
            remaining=self.transient_attempts.get(offset,0)
            if remaining:
                self.transient_attempts[offset]=remaining-1
                if self.after_transient:self.after_transient(offset,native)
                if native:return httpx.Response(503,json={"detail":{"state":"no_session"}})
                raise httpx.ConnectError("test route unavailable",request=req)
            chunk=DATA[offset:offset+length]
            assert len(chunk)==length
            value={**META,"offset":offset,"length":length,
                "chunk_sha256":hashlib.sha256(chunk).hexdigest(),
                "data":base64.b64encode(chunk).decode()}
            if self.corrupt:value["chunk_sha256"]="0"*64
        return httpx.Response(200,json={"kind":"json","value":value} if native else value)

@pytest.fixture
def receiver(monkeypatch,tmp_path):
    peer=Peer()
    real_client=httpx.Client
    monkeypatch.setattr(t.httpx,"Client",lambda **kwargs:real_client(transport=httpx.MockTransport(peer),**kwargs))
    monkeypatch.setattr(t,"phone_pairing",lambda:dict(PAIR))
    monkeypatch.setattr(t,"_jobs",{})
    monkeypatch.setattr(t,"_cancels",{})
    monkeypatch.setattr(t,"_active_sources",{})
    monkeypatch.setattr(t,"_workers",Immediate())
    monkeypatch.setattr(t,"_EXPORT_RECOVERY_DELAYS",(0,0,0))
    # Use the actual durable SQLite transfer ledger in a disposable directory.
    monkeypatch.setattr(journal,"_connection",_isolated_connection(tmp_path/"journal.db"))
    def safe(value):
        p=Path(value).resolve()
        if not p.is_relative_to(tmp_path.resolve()):raise HTTPException(403,"outside authorized root")
        return p
    def receive(dest,expected_id=None,export_id=ID):
        result=t.start_export_receive(t.ExportReceiveRequest(export_id=export_id,pc_path=str(dest)),safe,expected_id=expected_id)
        return t.transfer_status(result["id"])
    return peer,receive

def _isolated_connection(path):
    import sqlite3
    def open_db():
        db=sqlite3.connect(path)
        db.execute("PRAGMA journal_mode=WAL")
        return db
    return open_db

def test_reverse_native_wss_real_multichunk_publication(receiver,tmp_path):
    peer,receive=receiver
    dest=tmp_path/"received.bin"
    row=receive(dest)
    assert row["state"]=="completed",row
    assert row["result"]["direction"]=="phone_to_pc"
    assert row["result"]["sha256"]==SHA
    assert dest.read_bytes()==DATA
    assert peer.offsets==[0,512*1024,1024*1024]
    assert all(native for native,path in peer.routes)
    assert not list(tmp_path.glob(".asterion-export-*.part"))
    # Duplicate receive of the same identity and path is historical, no new writes.
    assert receive(dest)["id"]==row["id"]
    assert len(peer.offsets)==3

def test_reverse_resume_after_worker_restart(receiver,tmp_path,monkeypatch):
    peer,receive=receiver
    dest=tmp_path/"resumed.bin"
    peer.fail_at=512*1024
    first=receive(dest)
    assert first["state"]=="outcome_unknown",first
    assert first["bytes_sent"]==512*1024
    assert not dest.exists()
    partial=list(tmp_path.glob(".asterion-export-*.part"))
    assert len(partial)==1 and partial[0].read_bytes()==DATA[:512*1024]
    monkeypatch.setattr(t,"_jobs",{})  # Reload the actual durable receipt.
    peer.fail_at=None
    peer.offsets.clear()
    second=receive(dest,expected_id=first["id"])
    assert second["id"]==first["id"]
    assert second["state"]=="completed",second
    assert second["recovered_bytes"]==512*1024
    assert peer.offsets==[512*1024,1024*1024]
    assert dest.read_bytes()==DATA

def test_receive_continues_exact_checkpoint_after_both_paired_routes_interrupt(receiver,tmp_path):
    peer,receive=receiver
    peer.transient_attempts[2*t.CHUNK]=2
    dest=tmp_path/"reconnected.bin"
    row=receive(dest)
    assert row["state"]=="completed" and row["result"]["verified"] is True
    assert row["bytes_sent"]==len(DATA) and dest.read_bytes()==DATA
    # The preceding durable bytes were not redownloaded and no alternate
    # identity or byte offset was ever requested.
    assert peer.offsets==[0,t.CHUNK,2*t.CHUNK,2*t.CHUNK,2*t.CHUNK]
    assert [native for native,path in peer.routes[-3:]]==[True,False,True]


def test_receive_stops_at_exact_checkpoint_when_owner_cancels_during_route_loss(receiver,tmp_path):
    peer,receive=receiver
    peer.transient_attempts[t.CHUNK]=3
    dest=tmp_path/"owner-stopped.bin"
    key=t.export_receive_id(ID,dest)
    def cancel_during_failed_request(offset,native):
        assert offset==t.CHUNK and native
        assert t.cancel_transfer(key)["state"]=="cancelling"
    peer.after_transient=cancel_during_failed_request
    row=receive(dest)
    assert row["state"]=="outcome_unknown" and "Cancelled" in row["error"]
    assert row["bytes_sent"]==t.CHUNK and peer.offsets==[0,t.CHUNK]
    assert not dest.exists()
    assert next(tmp_path.glob(".asterion-export-*.part")).read_bytes()==DATA[:t.CHUNK]
    assert journal.get_transfer_receipt(key)["stop_requested"] is True
    t._jobs.clear()
    with pytest.raises(HTTPException) as stopped:
        receive(dest,expected_id=key)
    assert stopped.value.status_code==409
    assert peer.offsets==[0,t.CHUNK]


def test_receive_does_not_follow_replaced_pairing_during_recovery(receiver,tmp_path,monkeypatch):
    peer,receive=receiver
    pair=dict(PAIR)
    monkeypatch.setattr(t,"phone_pairing",lambda:dict(pair))
    peer.transient_attempts[t.CHUNK]=2
    def replace_before_fallback(offset,native):
        assert offset==t.CHUNK and native
        pair["token"]="replacement-token"
    peer.after_transient=replace_before_fallback
    dest=tmp_path/"pair-changed.bin"
    row=receive(dest)
    assert row["state"]=="outcome_unknown" and "authorization changed" in row["error"]
    assert row["bytes_sent"]==t.CHUNK and peer.offsets==[0,t.CHUNK] and not dest.exists()


def test_receive_never_creates_staging_in_directory_replaced_after_admission(receiver,tmp_path):
    peer,receive=receiver
    folder=tmp_path/"destination";folder.mkdir()
    original=tmp_path/"original-folder"
    dest=folder/"incoming.bin"
    def replace_before_local_write():
        folder.rename(original)
        folder.mkdir()
    peer.after_list=replace_before_local_write
    row=receive(dest)
    assert row["state"]=="outcome_unknown" and "directory changed" in row["error"]
    assert row["bytes_sent"]==0 and peer.offsets==[]
    assert list(folder.iterdir())==list(original.iterdir())==[]


def test_resume_requires_exact_original_directory_object_after_worker_restart(receiver,tmp_path,monkeypatch):
    peer,receive=receiver
    folder=tmp_path/"selected";folder.mkdir()
    original=tmp_path/"original-folder"
    dest=folder/"incoming.bin"
    peer.fail_at=t.CHUNK
    first=receive(dest)
    assert first["state"]=="outcome_unknown" and first["bytes_sent"]==t.CHUNK
    row=journal.get_transfer_receipt(first["id"])
    assert row["destination_parent_key"]==t._receive_parent_key(folder)
    with pytest.raises(ValueError,match="receipt identity changed"):
        journal.save_transfer_receipt(dict(row,destination_parent_key="f"*64))
    monkeypatch.setattr(t,"_jobs",{})
    original_routes=list(peer.routes)
    folder.rename(original);folder.mkdir()
    with pytest.raises(HTTPException) as exc:
        receive(dest,expected_id=first["id"])
    assert exc.value.status_code==409 and peer.routes==original_routes
    assert list(folder.iterdir())==[]
    assert next(original.glob(".asterion-export-*.part")).read_bytes()==DATA[:t.CHUNK]
    folder.rmdir();original.rename(folder)
    peer.fail_at=None
    resumed=receive(dest,expected_id=first["id"])
    assert resumed["state"]=="completed" and resumed["recovered_bytes"]==t.CHUNK
    assert dest.read_bytes()==DATA


def test_lan_fallback_reads_only_the_same_export(receiver,tmp_path):
    peer,receive=receiver
    peer.no_wss=True
    row=receive(tmp_path/"lan.bin")
    assert row["state"]=="completed",row
    assert row["result"]["transport"]=="private-wifi"
    assert peer.routes[0]==(True,"/transfer/export/list")
    assert all(not native for native,path in peer.routes[1:])

def test_no_fallback_after_explicit_denial(receiver,tmp_path):
    peer,receive=receiver
    peer.deny_wss=True
    dest=tmp_path/"denied.bin"
    row=receive(dest)
    assert row["state"]=="outcome_unknown"
    assert peer.routes==[(True,"/transfer/export/list")]
    assert not dest.exists()

def test_refuse_corrupt_chunk_and_existing_target(receiver,tmp_path):
    peer,receive=receiver
    peer.corrupt=True
    dest=tmp_path/"bad.bin"
    row=receive(dest)
    assert row["state"]=="outcome_unknown" and not dest.exists()
    assert row["bytes_sent"]==0
    existing=tmp_path/"owner.bin"
    existing.write_bytes(b"keep")
    with pytest.raises(HTTPException) as exc:receive(existing)
    assert exc.value.status_code==409 and existing.read_bytes()==b"keep"

def test_revoked_export_no_publication(receiver,tmp_path):
    peer,receive=receiver
    peer.revoked=True
    dest=tmp_path/"revoked.bin"
    assert receive(dest)["state"]=="outcome_unknown"
    assert not dest.exists() and peer.offsets==[]

def test_atomic_publication_never_overwrites(tmp_path):
    part=tmp_path/"part"
    dest=tmp_path/"target"
    part.write_bytes(b"candidate")
    dest.write_bytes(b"owner")
    with pytest.raises(FileExistsError):t._publish_export(part,dest)
    assert dest.read_bytes()==b"owner"
    assert part.read_bytes()==b"candidate"

@pytest.mark.parametrize("args",[
    {"export_id":"../escape","offset":0,"length":1},
    {"export_id":ID,"offset":True,"length":1},
    {"export_id":ID,"offset":-1,"length":1},
    {"export_id":ID,"offset":0,"length":0},
    {"export_id":ID,"offset":0,"length":512*1024+1},
    {"export_id":ID,"offset":2**53-2,"length":2},
    {"export_id":ID,"offset":0,"length":1,"path":"/sdcard/private"},
])
def test_export_rpc_rejects_unscoped_or_invalid_ranges(args):
    with pytest.raises(HTTPException) as exc:rpc.resolved_tool("POST","/transfer/export/chunk",args)
    assert exc.value.status_code==422

def test_export_rpc_preserves_read_identity_and_range():
    args={"export_id":ID,"offset":23,"length":512*1024}
    assert rpc.resolved_tool("POST","/transfer/export/chunk",args)==(
        "control_phone_transfer_export_chunk",args)
    assert rpc.resolved_tool("POST","/transfer/export/list",{})==(
        "control_phone_transfer_export_list",{})
    with pytest.raises(HTTPException):rpc.resolved_tool("POST","/transfer/export/list",{"path":"/sdcard"})

def test_reverse_resume_refuses_changed_path_or_source_before_dispatch(receiver,tmp_path):
    peer,receive=receiver
    dest=tmp_path/"original.bin"
    peer.fail_at=512*1024
    first=receive(dest)
    assert first["state"]=="outcome_unknown"
    previous=list(peer.routes)
    for wrong_path,wrong_id in [(tmp_path/"different.bin",ID),(dest,"2"*32)]:
        with pytest.raises(HTTPException) as exc:
            receive(wrong_path,expected_id=first["id"],export_id=wrong_id)
        assert exc.value.status_code==409
    assert peer.routes==previous
    assert not (tmp_path/"different.bin").exists()
    assert len(list(tmp_path.glob(".asterion-export-*.part")))==1

def test_reverse_resume_missing_receipt_never_starts_transfer(receiver,tmp_path):
    peer,receive=receiver
    dest=tmp_path/"missing.bin"
    key_hash=hashlib.sha256(t.os.path.normcase(str(dest.resolve())).encode()).hexdigest()
    missing=hashlib.sha256(("phone-export:"+ID+":"+key_hash).encode()).hexdigest()[:32]
    with pytest.raises(HTTPException) as exc:
        receive(dest,expected_id=missing)
    assert exc.value.status_code==404
    assert peer.routes==[] and not dest.exists()

def test_export_read_accepts_large_offsets_without_allowing_oversized_ranges():
    args = {"export_id":ID,"offset":5*1024**3+123,"length":512*1024}
    assert rpc.resolved_tool("POST","/transfer/export/chunk",args)[1] == args


def test_source_range_integrity_cannot_downgrade_after_legacy_snapshot_is_upgraded():
    class Peer:
        bound=True
        def export_read(self,path,args):
            assert path=="/transfer/export/chunk"
            offset,length=args["offset"],args["length"]
            payload=DATA[offset:offset+length]
            row={**META,"offset":offset,"length":length,
                 "chunk_sha256":hashlib.sha256(payload).hexdigest(),
                 "data":base64.b64encode(payload).decode("ascii")}
            if self.bound:
                row["range_integrity_bound"]=True
            return httpx.Response(200,json=row,request=httpx.Request("POST","http://127.0.0.1"))
    peer=Peer()
    legacy_offer={**META,"range_integrity_bound":False}
    assert t._read_export_chunk(peer,legacy_offer,0,9)==DATA[:9]
    assert legacy_offer["range_integrity_bound"] is True
    peer.bound=False
    with pytest.raises(ValueError,match="identity or range changed"):
        t._read_export_chunk(peer,legacy_offer,9,10)


def test_receive_follows_authenticated_address_change_but_rejects_replaced_pairing():
    addresses = []
    token = "existing-grant"
    pair = {"base_url":"http://192.168.1.10:8973","token":token}
    def read(request):
        addresses.append(request.url.host)
        return httpx.Response(200,json={"ok":True})
    with httpx.Client(transport=httpx.MockTransport(read)) as client:
        route=t._TransferTransport(client,pair['base_url'],token,lambda:pair)
        route.export_read("/transfer/export/list",{})
        pair["base_url"]="http://192.168.1.28:8973"
        route.export_read("/transfer/export/list",{})
        pair["token"]="revoked-and-replaced"
        with pytest.raises(ValueError): route.export_read("/transfer/export/list",{})
    assert addresses==["192.168.1.10","192.168.1.28"]


def test_publication_receipt_recovers_without_phone_after_restart(receiver,tmp_path,monkeypatch):
    peer,receive=receiver
    dest=tmp_path/"published-before-receipt.bin"
    update=t._update
    def lose_completion(key,**values):
        if values.get("state")=="completed":
            raise RuntimeError("simulated process loss after atomic publication")
        return update(key,**values)
    monkeypatch.setattr(t,"_update",lose_completion)
    row=receive(dest)
    assert row["state"]=="outcome_unknown" and row["publication_pending"] is True
    assert dest.read_bytes()==DATA
    retained=journal.get_transfer_receipt(row["id"])
    assert retained["publication_pending"] is True
    monkeypatch.setattr(t,"_update",update)
    monkeypatch.setattr(t,"_jobs",{})
    peer.revoked=True
    peer.routes.clear()
    resumed=receive(dest,expected_id=row["id"])
    assert resumed["state"]=="completed",resumed
    assert resumed["result"]["verified"] is True
    assert resumed["result"]["reconciled_local"] is True
    assert resumed["publication_pending"] is False
    assert peer.routes==[] and dest.read_bytes()==DATA

def test_local_publication_recovery_never_accepts_modified_destination(receiver,tmp_path,monkeypatch):
    peer,receive=receiver
    dest=tmp_path/"modified-after-publication.bin"
    update=t._update
    def lose_completion(key,**values):
        if values.get("state")=="completed":
            raise RuntimeError("lost completion")
        return update(key,**values)
    monkeypatch.setattr(t,"_update",lose_completion)
    row=receive(dest)
    assert row["publication_pending"] is True
    dest.write_bytes(b"x"*len(DATA))
    monkeypatch.setattr(t,"_update",update)
    monkeypatch.setattr(t,"_jobs",{})
    peer.routes.clear()
    resumed=receive(dest,expected_id=row["id"])
    assert resumed["state"]=="outcome_unknown"
    assert peer.routes==[] and dest.read_bytes()==b"x"*len(DATA)

def test_local_publication_recovery_rejects_identical_external_target_after_intent(receiver,tmp_path,monkeypatch):
    peer,receive=receiver
    dest=tmp_path/"identical-external-target.bin"
    def interrupt_before_publication(part,target):
        raise OSError("lost process after recording intent, before publication")
    monkeypatch.setattr(t,"_publish_export",interrupt_before_publication)
    row=receive(dest)
    assert row["state"]=="outcome_unknown" and row["publication_pending"] is True
    assert journal.get_transfer_receipt(row["id"])["staging_file_key"]==row["staging_file_key"]
    assert not dest.exists()
    dest.write_bytes(DATA)  # Work performed independently, on a different file.
    peer.routes.clear()
    monkeypatch.setattr(t,"_jobs",{})
    resumed=receive(dest,expected_id=row["id"])
    assert resumed["state"]=="outcome_unknown"
    assert "verified staged transfer object" in resumed["error"]
    assert peer.routes==[] and dest.read_bytes()==DATA

def test_recovery_replays_flushed_but_uncommitted_suffix_from_exact_offset(receiver,tmp_path,monkeypatch):
    peer,receive=receiver
    dest=tmp_path/"receipt-lost-after-fsync.bin"
    update=t._update
    checkpoint=512*1024
    def interrupt_checkpoint(key,**values):
        if values.get("bytes_sent")==checkpoint*2:
            raise OSError("lost receipt after stage flush")
        return update(key,**values)
    monkeypatch.setattr(t,"_update",interrupt_checkpoint)
    row=receive(dest)
    part=next(tmp_path.glob(".asterion-export-*.part"))
    assert row["state"]=="outcome_unknown" and row["bytes_sent"]==checkpoint
    assert part.read_bytes()==DATA[:checkpoint*2]
    with part.open("r+b") as output:
        output.seek(checkpoint)
        output.write(b"changed uncommitted data")
    monkeypatch.setattr(t,"_update",update)
    monkeypatch.setattr(t,"_jobs",{})
    peer.offsets.clear()
    resumed=receive(dest,expected_id=row["id"])
    assert resumed["state"]=="completed" and resumed["recovered_bytes"]==checkpoint
    assert peer.offsets==[checkpoint,2*checkpoint] and dest.read_bytes()==DATA

def test_recovery_repairs_corrupt_committed_prefix_on_same_staged_object(receiver,tmp_path,monkeypatch):
    peer,receive=receiver
    dest=tmp_path/"repaired-partial.bin"
    checkpoint=512*1024
    peer.fail_at=checkpoint
    row=receive(dest)
    assert row["bytes_sent"]==checkpoint
    part=next(tmp_path.glob(".asterion-export-*.part"))
    with part.open("r+b") as output:
        output.write(b"damaged")
    monkeypatch.setattr(t,"_jobs",{})
    peer.fail_at=None
    peer.offsets.clear()
    resumed=receive(dest,expected_id=row["id"])
    assert resumed["state"]=="completed" and resumed["recovered_bytes"]==checkpoint
    assert peer.offsets==[0,checkpoint,checkpoint*2] and dest.read_bytes()==DATA

def test_recovery_never_writes_to_substituted_staging_file(receiver,tmp_path,monkeypatch):
    peer,receive=receiver
    dest=tmp_path/"substituted-partial.bin"
    peer.fail_at=512*1024
    row=receive(dest)
    part=next(tmp_path.glob(".asterion-export-*.part"))
    independent=tmp_path/"independent.partial"
    independent.write_bytes(part.read_bytes())
    independent.replace(part)
    monkeypatch.setattr(t,"_jobs",{})
    peer.fail_at=None
    peer.offsets.clear()
    resumed=receive(dest,expected_id=row["id"])
    assert resumed["state"]=="outcome_unknown" and "staging receipt" in resumed["error"]
    assert not dest.exists() and peer.offsets==[] and part.read_bytes()==DATA[:512*1024]

def test_legacy_partial_checks_original_prefix_before_upgrading_receipt(receiver,tmp_path,monkeypatch):
    peer,receive=receiver
    dest=tmp_path/"legacy-partial.bin"
    checkpoint=512*1024
    peer.fail_at=checkpoint
    row=receive(dest)
    db=journal._connection()
    try:
        encoded=db.execute("SELECT receipt FROM transfer_receipts WHERE id=?",(row["id"],)).fetchone()[0]
        old=json.loads(encoded)
        old.pop("staging_file_key");old.pop("prefix_sha256")
        db.execute("UPDATE transfer_receipts SET receipt=? WHERE id=?",(json.dumps(old),row["id"]))
        db.commit()
    finally:
        db.close()
    monkeypatch.setattr(t,"_jobs",{})
    peer.fail_at=None
    peer.offsets.clear()
    result=receive(dest,expected_id=row["id"])
    assert result["state"]=="completed" and dest.read_bytes()==DATA
    assert peer.offsets==[0,checkpoint,checkpoint*2]
    saved=journal.get_transfer_receipt(row["id"])
    assert saved["staging_file_key"] and saved["prefix_sha256"]==SHA


@pytest.mark.parametrize("valid_tail",[False,True])
def test_unbound_legacy_tail_must_match_original_before_any_truncation(receiver,tmp_path,monkeypatch,valid_tail):
    peer,receive=receiver
    dest=tmp_path/"legacy-uncommitted-tail.bin"
    peer.fail_at=0
    row=receive(dest)
    assert row["state"]=="outcome_unknown" and row["bytes_sent"]==0
    part=next(tmp_path.glob(".asterion-export-*.part"))
    tail=DATA[:37] if valid_tail else b"unrelated private staging bytes"
    part.write_bytes(tail)
    db=journal._connection()
    try:
        encoded=db.execute("SELECT receipt FROM transfer_receipts WHERE id=?",(row["id"],)).fetchone()[0]
        old=json.loads(encoded)
        old.pop("staging_file_key");old.pop("prefix_sha256")
        db.execute("UPDATE transfer_receipts SET receipt=? WHERE id=?",(json.dumps(old),row["id"]))
        db.commit()
    finally:
        db.close()
    monkeypatch.setattr(t,"_jobs",{})
    peer.fail_at=None
    peer.offsets.clear()
    resumed=receive(dest,expected_id=row["id"])
    if valid_tail:
        assert resumed["state"]=="completed" and resumed["recovered_bytes"]==0
        assert peer.offsets==[0,0,512*1024,1024*1024]
        assert dest.read_bytes()==DATA and not part.exists()
    else:
        assert resumed["state"]=="outcome_unknown" and "no repair attempted" in resumed["error"]
        assert peer.offsets==[0] and part.read_bytes()==tail and not dest.exists()
        assert journal.get_transfer_receipt(row["id"]).get("staging_file_key") is None

def test_repeat_receive_does_not_resume_after_uncertain_reply(receiver,tmp_path,monkeypatch):
    peer,receive=receiver
    dest=tmp_path/"interrupted.bin"
    peer.fail_at=512*1024
    first=receive(dest)
    assert first["state"]=="outcome_unknown"
    previous=list(peer.routes)
    monkeypatch.setattr(t,"_jobs",{})
    peer.fail_at=None
    duplicate=receive(dest)
    assert duplicate["id"]==first["id"] and duplicate["state"]=="outcome_unknown"
    assert peer.routes==previous and not dest.exists()
    assert receive(dest,expected_id=first["id"])["state"]=="completed"
    assert dest.read_bytes()==DATA

@pytest.mark.parametrize("requested", [0, 1, 2, 3], ids=["before-create", "first", "body", "tail"])
def test_stop_during_destination_check_preserves_last_written_range(
        receiver, tmp_path, monkeypatch, requested):
    peer, receive = receiver
    dest = tmp_path / "stop-before-write.bin"
    ident = t.export_receive_id(ID, dest)
    part = tmp_path / (".asterion-export-" + ident + ".part")
    parent_key = t._receive_parent_key
    stops = []

    def during_directory_lookup(parent):
        identity = parent_key(parent)
        # Deliver an ordinary Stop while the selected directory is being
        # checked, after the list or a valid range arrived but before disk I/O.
        if not stops and len(peer.offsets) == requested and peer.routes:
            row = t.transfer_status(ident)
            if row["state"] == "transferring":
                stops.append(t.cancel_transfer(ident))
        return identity

    monkeypatch.setattr(t, "_receive_parent_key", during_directory_lookup)
    observed = receive(dest)
    assert stops == [{"ok": True, "state": "cancelling"}]
    assert not dest.exists() and peer.offsets == [0, t.CHUNK, 2 * t.CHUNK][:requested]
    assert observed["state"] == "outcome_unknown" and "Cancelled" in observed["error"]
    t._jobs.clear()
    saved = t.transfer_status(ident)
    assert not saved["worker_active"] and not saved.get("result")
    retained = DATA[:max(requested - 1, 0) * t.CHUNK]
    assert saved["bytes_sent"] == observed["bytes_sent"] == len(retained)
    if requested:
        assert part.read_bytes() == retained
        assert saved["prefix_sha256"] == hashlib.sha256(retained).hexdigest()
    else:
        assert not part.exists()


@pytest.mark.parametrize("repair", [False, True], ids=["uncommitted-tail", "prefix-repair"])
def test_stop_during_staging_recovery_leaves_existing_bytes_intact(
        receiver, tmp_path, monkeypatch, repair):
    peer, receive = receiver
    dest = tmp_path / "stop-during-recovery.bin"
    ident = t.export_receive_id(ID, dest)
    part = tmp_path / (".asterion-export-" + ident + ".part")
    # Seed a local worker interruption: the original staged object either
    # had an extra flushed range, or needs a repair of its committed prefix.
    original = DATA[:t.CHUNK]
    staged = (b"x" + original[1:]) if repair else DATA[:2 * t.CHUNK]
    part.write_bytes(staged)
    journal.save_transfer_receipt({
        "id": ident, "direction": "phone_to_pc", "state": "outcome_unknown", "export_id": ID,
        "pairing_key": t._pairing_key(PAIR), "destination_parent_key": t._receive_parent_key(tmp_path),
        "destination_key": hashlib.sha256(os.path.normcase(str(dest)).encode()).hexdigest(),
        "bytes_sent": t.CHUNK, "size": len(DATA), "sha256": SHA,
        "staging_file_key": t._file_object_key(part.stat()),
        "prefix_sha256": hashlib.sha256(original).hexdigest(),
    })
    stops = []
    parent_key, update = t._receive_parent_key, t._update

    def stop_before_repair(parent):
        identity = parent_key(parent)
        if repair and not stops and peer.offsets:
            stops.append(t.cancel_transfer(ident))
        return identity

    def stop_before_truncate(key, **values):
        update(key, **values)
        if not repair and not stops and "recovered_bytes" in values:
            stops.append(t.cancel_transfer(ident))

    monkeypatch.setattr(t, "_receive_parent_key", stop_before_repair)
    monkeypatch.setattr(t, "_update", stop_before_truncate)
    row = receive(dest, expected_id=ident)
    assert stops == [{"ok": True, "state": "cancelling"}]
    assert row["state"] == "outcome_unknown" and "Cancelled" in row["error"]
    assert row["bytes_sent"] == t.CHUNK and not dest.exists()
    assert peer.offsets == ([0] if repair else [])
    assert part.read_bytes() == staged


@pytest.mark.parametrize("released", [False, True], ids=["before-release", "after-release"])
def test_stop_during_destination_check_respects_local_publication_boundary(
        receiver, tmp_path, monkeypatch, released):
    peer, receive = receiver
    dest = tmp_path / "stop-at-destination.bin"
    ident = t.export_receive_id(ID, dest)
    part = tmp_path / (".asterion-export-" + ident + ".part")
    parent_key = t._receive_parent_key
    stops = []

    def during_directory_lookup(parent):
        identity = parent_key(parent)
        # A directory lookup can block on either side of the atomic release.
        # Deliver the ordinary owner stop only after durable publication intent.
        if not stops and dest.exists() is released:
            row = journal.get_transfer_receipt(ident)
            if row and row.get("publication_pending") is True:
                stops.append(t.cancel_transfer(ident))
        return identity

    monkeypatch.setattr(t, "_receive_parent_key", during_directory_lookup)
    observed = receive(dest)
    assert stops == [{"ok": True, "state": "cancelling"}]
    assert dest.exists() is released, (released, observed["state"])
    assert part.exists() is not released and (dest if released else part).read_bytes() == DATA
    t._jobs.clear()
    saved = t.transfer_status(ident)
    assert saved["state"] == observed["state"] == ("completed" if released else "outcome_unknown")
    assert saved["publication_pending"] is not released and not saved["worker_active"]
    assert saved["bytes_sent"] == len(DATA) and saved["prefix_sha256"] == SHA
    if released:
        assert saved["result"]["verified"] is True and saved["result"]["sha256"] == SHA
    else:
        assert not saved.get("result") and "Cancelled" in observed["error"]
    assert peer.offsets == [0, t.CHUNK, 2 * t.CHUNK]


def test_same_inode_edit_after_verified_intent_does_not_publish(receiver,tmp_path,monkeypatch):
    peer,receive=receiver
    dest=tmp_path/"must-stay-unpublished.bin"
    update=t._update
    def change_after_intent(key,**values):
        update(key,**values)
        if values.get("publication_pending") is True:
            part=tmp_path/(".asterion-export-"+key+".part")
            signature=part.stat()
            with part.open("r+b") as output:
                output.write(b"altered in place")
            import os
            os.utime(part,ns=(signature.st_atime_ns,signature.st_mtime_ns+2_000_000_000))
            assert part.stat().st_ino==signature.st_ino and part.stat().st_size==signature.st_size
    monkeypatch.setattr(t,"_update",change_after_intent)
    row=receive(dest)
    assert row["state"]=="outcome_unknown" and row["publication_pending"] is True
    assert "changed before publication" in row["error"] and not dest.exists()


def test_matching_external_file_does_not_establish_publication(receiver,tmp_path,monkeypatch):
    peer,receive=receiver
    dest=tmp_path/"external-file.bin"
    original=t._update
    def lose_intent(key,**values):
        if values.get("publication_pending") is True:
            raise RuntimeError("interrupted before durable publication intent")
        return original(key,**values)
    monkeypatch.setattr(t,"_update",lose_intent)
    row=receive(dest)
    assert row["state"]=="outcome_unknown" and row["bytes_sent"]==len(DATA)
    assert row.get("publication_pending") is not True
    assert not dest.exists()
    dest.write_bytes(DATA)  # independently created user file, identical content
    monkeypatch.setattr(t,"_update",original)
    monkeypatch.setattr(t,"_jobs",{})
    resumed=receive(dest,expected_id=row["id"])
    assert resumed["state"]=="outcome_unknown"
    assert dest.read_bytes()==DATA
    assert len(list(tmp_path.glob(".asterion-export-*.part")))==1


def test_lookup_recovers_only_the_exact_durable_reverse_receipt(receiver,tmp_path,monkeypatch):
    peer,receive=receiver
    dest=tmp_path/"retained.bin"
    first=receive(dest)
    assert first["state"]=="completed"
    observed=list(peer.routes)
    monkeypatch.setattr(t,"_jobs",{})  # Separate process has only the same durable journal.
    class NoWorker:
        def submit(self,*args):raise AssertionError("receipt lookup dispatched work")
    monkeypatch.setattr(t,"_workers",NoWorker())
    def lookup(selected=dest,export_id=ID):
        data=t.ExportReceiptRequest(export_id=export_id,pc_path=str(selected))
        return t.lookup_export_receive(data,lambda name:Path(name).resolve())
    assert lookup()=={"id":first["id"],"status":"completed","direction":"phone_to_pc","receipt_only":True}
    for selected,export_id in [(dest,"2"*32),(tmp_path/"other.bin",ID)]:
        with pytest.raises(HTTPException) as unavailable:
            lookup(selected,export_id)
        assert unavailable.value.status_code==404
    monkeypatch.setattr(t,"phone_pairing",lambda:{**PAIR,"token":"y"*64})
    with pytest.raises(HTTPException) as unavailable:lookup()
    assert unavailable.value.status_code==404
    assert peer.routes==observed and dest.read_bytes()==DATA
    assert not (tmp_path/"other.bin").exists()


def test_missing_reverse_receipt_does_not_create_destination(receiver,tmp_path,monkeypatch):
    peer,_=receiver
    dest=tmp_path/"absent.bin"
    d=t.ExportReceiptRequest(export_id=ID,pc_path=str(dest))
    with pytest.raises(HTTPException) as missing:
        t.lookup_export_receive(d,lambda name:Path(name).resolve())
    assert missing.value.status_code==404
    with pytest.raises(HTTPException) as denied:
        def refuse(_):raise PermissionError()
        t.lookup_export_receive(d,refuse)
    assert denied.value.status_code==403
    with pytest.raises(ValueError):
        t.ExportReceiptRequest(export_id=ID,pc_path=str(dest),unexpected="start")
    assert peer.routes==[] and not dest.exists() and not t._jobs


def test_original_receive_metadata_route_is_authenticated_and_scope_bound(receiver,tmp_path,monkeypatch):
    from fastapi.testclient import TestClient
    from asterion_remote import app as application, github_bridge, windows_reverse_rpc
    peer,receive=receiver
    dest=tmp_path/"original.bin"
    row=receive(dest)
    observed=list(peer.routes)
    monkeypatch.setattr(application,"safe_path",lambda name:Path(name).resolve())
    client=TestClient(application.app)
    endpoint="/api/v1/phone/exports/receipt"
    body={"export_id":ID,"pc_path":str(dest)}
    assert client.post(endpoint,json=body).status_code in (401,403)
    response=client.post(endpoint,json=body,headers={"Authorization":"Bearer "+os.environ["ASTERION_API_TOKEN"]})
    assert response.status_code==200
    assert response.json()["id"]==row["id"] and response.json()["receipt_only"] is True
    assert client.post(endpoint,json={**body,"action":"receive"},headers={"Authorization":"Bearer "+os.environ["ASTERION_API_TOKEN"]}).status_code==422
    assert windows_reverse_rpc.allowed("POST",endpoint) and not windows_reverse_rpc.allowed("GET",endpoint)
    calls=[]
    monkeypatch.setattr(github_bridge,"pc",lambda path,key,method,data:calls.append((path,key,method,data)))
    github_bridge.run({"op":"phone_export_receipt","params":body},"local-fixture")
    with pytest.raises(ValueError):
        github_bridge.run({"op":"phone_export_receipt","params":{**body,"action":"receive"}},"local-fixture")
    assert calls==[(endpoint,"local-fixture","POST",body)]
    assert peer.routes==observed and dest.read_bytes()==DATA


def test_fresh_receive_canonical_identity_precedes_durable_work_and_never_replays(receiver,tmp_path,monkeypatch):
    peer,_=receiver
    folder=tmp_path/"selected";folder.mkdir();dest=folder/"résumé.bin"
    safe=lambda name:Path(name).resolve()
    worker="a"*64
    original=t.ExportReceiptRequest(export_id=ID,pc_path=str(dest))
    identity=t.resolve_export_receive_identity(original,safe,worker)
    assert identity["id"]==t.export_receive_id(ID,dest) and identity["identity_only"] is True
    assert not dest.exists() and not t._jobs and not peer.routes and not (tmp_path/"journal.db").exists()
    def admission(identity=identity):
        return t.ExportReceiveAdmissionRequest(export_id=ID,pc_path=str(dest),expected_id=identity["id"],
            destination_parent_key=identity["destination_parent_key"],scope_pin=identity["scope_pin"])
    with pytest.raises(HTTPException) as changed_worker:
        t.start_export_receive(admission(),safe,worker_key="b"*64)
    assert changed_worker.value.status_code==409
    monkeypatch.setattr(t,"phone_pairing",lambda:{**PAIR,"token":"y"*64})
    with pytest.raises(HTTPException) as changed_phone:
        t.start_export_receive(admission(),safe,worker_key=worker)
    assert changed_phone.value.status_code==409
    monkeypatch.setattr(t,"phone_pairing",lambda:dict(PAIR))
    folder.rename(tmp_path/"original-selected");folder.mkdir()
    with pytest.raises(HTTPException) as changed_parent:
        t.start_export_receive(admission(),safe,worker_key=worker)
    assert changed_parent.value.status_code==409
    new_identity=t.resolve_export_receive_identity(original,safe,worker)
    assert new_identity["id"]==identity["id"] and new_identity["scope_pin"]!=identity["scope_pin"]
    assert not dest.exists() and not t._jobs and not peer.routes
    ack=t.start_export_receive(admission(new_identity),safe,worker_key=worker)
    assert ack["id"]==new_identity["id"] and dest.read_bytes()==DATA
    routes=list(peer.routes);t._jobs.clear() # process restart with only the durable receipt
    row=t.transfer_status(ack["id"])
    assert row["state"]=="completed" and row["result"]["sha256"]==SHA
    assert t.start_export_receive(admission(new_identity),safe,worker_key=worker)["status"]=="completed"
    assert peer.routes==routes and dest.read_bytes()==DATA
    completed_dir=tmp_path/"original-published";folder.rename(completed_dir);folder.mkdir()
    with pytest.raises(HTTPException) as replaced_after_completion:
        t.start_export_receive(t.ExportReceiveRequest(export_id=ID,pc_path=str(dest)),safe,expected_id=ack["id"],worker_key=worker)
    assert replaced_after_completion.value.status_code==409
    assert peer.routes==routes and not dest.exists() and (completed_dir/dest.name).read_bytes()==DATA


def test_fresh_receive_identity_route_is_exact_authenticated_read_only(receiver,tmp_path,monkeypatch):
    from fastapi.testclient import TestClient
    from asterion_remote import app as application, windows_reverse_rpc
    peer,_=receiver;dest=tmp_path/"planned.bin"
    monkeypatch.setattr(application,"safe_path",lambda name:Path(name).resolve())
    client=TestClient(application.app);route="/api/v1/phone/exports/identity"
    body={"export_id":ID,"pc_path":str(dest)}
    headers={"Authorization":"Bearer "+os.environ["ASTERION_API_TOKEN"]}
    assert client.post(route,json=body).status_code in (401,403)
    identity=client.post(route,json=body,headers=headers)
    assert identity.status_code==200 and identity.json()["identity_only"] is True
    assert identity.json()["id"]==t.export_receive_id(ID,dest)
    assert client.post(route,json={**body,"action":"receive"},headers=headers).status_code==422
    assert windows_reverse_rpc.allowed("POST",route) and not windows_reverse_rpc.allowed("GET",route)
    assert not dest.exists() and not peer.routes and not t._jobs and not (tmp_path/"journal.db").exists()


def test_resolved_receive_receipt_recovery_remains_bound_after_worker_restart(receiver,tmp_path,monkeypatch):
    from fastapi.testclient import TestClient
    from asterion_remote import app as application, pairing
    peer,_=receiver;dest=tmp_path/"exact-receive.bin"
    monkeypatch.setattr(application,"safe_path",lambda name:Path(name).resolve())
    client=TestClient(application.app);root="/api/v1/phone/exports"
    body={"export_id":ID,"pc_path":str(dest)}
    first=os.environ["ASTERION_API_TOKEN"];alternate="another-authorized-fixture-"+"b"*32
    monkeypatch.setattr(pairing,"is_authorized",lambda value:value==alternate)
    headers={"Authorization":"Bearer "+first};other={"Authorization":"Bearer "+alternate}
    resolved=client.post(root+"/identity",json=body,headers=headers).json();ident=resolved["id"]
    admitted={**body,"expected_id":ident,"destination_parent_key":resolved["destination_parent_key"],"scope_pin":resolved["scope_pin"]}
    assert client.post(root+"/receive",json=admitted,headers=other).status_code==409
    assert client.post(root+"/receive",json=admitted,headers=headers).status_code==200
    assert dest.read_bytes()==DATA
    original=journal.get_transfer_receipt(ident)
    assert original["receive_worker_key"]==hashlib.sha256(first.encode()).hexdigest()
    assert first not in json.dumps(original) and alternate not in json.dumps(original)
    finished_routes=list(peer.routes);t._jobs.clear();status="/api/v1/phone/transfers/"+ident
    response=client.get(status,headers=headers)
    assert response.status_code==200 and response.json()["state"]=="completed"
    assert "receive_worker_key" not in response.json()
    assert client.get(status,headers=other).status_code==404
    assert client.post(status+"/cancel",json={},headers=other).status_code==404
    assert client.post(root+"/"+ident+"/resume",json=body,headers=other).status_code==404
    assert client.post(root+"/receipt",json=body,headers=other).status_code==404
    monkeypatch.setattr(t,"phone_pairing",lambda:{**PAIR,"token":"y"*64})
    assert client.get(status,headers=headers).status_code==404
    assert client.post(status+"/cancel",json={},headers=headers).status_code==404
    assert client.post(root+"/"+ident+"/resume",json=body,headers=headers).status_code==404
    assert client.post(root+"/receipt",json=body,headers=headers).status_code==404
    assert peer.routes==finished_routes and dest.read_bytes()==DATA
