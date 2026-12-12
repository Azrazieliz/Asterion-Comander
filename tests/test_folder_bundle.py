"""Real recursive folder bytes and destination verification on Windows/Linux.

Use temporary authorized roots only. No owner's data, phone or deployment.
"""
from __future__ import annotations

import hashlib
import json
import os
import threading
import zipfile
from pathlib import Path

import pytest
from fastapi import HTTPException

from asterion_remote import folder_bundle as b, folder_operations as ops, native_transfer as t

ID = "a"*32


def tree(tmp_path):
    source = tmp_path/"source"
    source.mkdir()
    (source/"nested").mkdir()
    (source/"nested"/"empty-dir").mkdir()
    (source/"empty").mkdir()
    (source/"same.bin").write_bytes(b"root")
    (source/"nested"/"same.bin").write_bytes(bytes(range(256))*3000)
    (source/"nested"/"zero.bin").write_bytes(b"")
    (source/"caf\u00e9.txt").write_bytes(b"unicode")
    staging = tmp_path/"staging"
    staging.mkdir()
    destination = tmp_path/"destination"
    destination.mkdir()
    def safe(value):
        p = Path(value).resolve()
        if not p.is_relative_to(tmp_path.resolve()):
            raise HTTPException(403,"outside authorized root")
        return p
    return source, staging, destination, safe


def snapshot(root):
    return {entry.relative_to(root).as_posix(): None if entry.is_dir() else entry.read_bytes()
            for entry in root.rglob("*")}


def test_recursive_roundtrip_preserves_every_original_and_empty_directory(tmp_path):
    source, staging, destination, safe = tree(tmp_path)
    bundle = staging/("fixture"+b.SUFFIX)
    original = snapshot(source)
    summary = b.prepare(source,bundle,safe)
    assert summary["verified"] is True
    assert summary["files"] == 4 and summary["directories"] == 4
    assert summary["bundle_path"] == str(bundle)
    assert b.inspect(bundle) == {k:summary[k] for k in ("root","files","directories","bytes")}
    restored = b.restore(bundle,destination,safe)
    assert restored["verified"] is True
    assert snapshot(destination/source.name) == original == snapshot(source)
    assert bundle.is_file()


def test_empty_root_and_existing_destination_are_distinct(tmp_path):
    source, staging, destination, safe = tree(tmp_path)
    empty=staging/"entirely-empty"
    empty.mkdir()
    bundle=staging/("empty"+b.SUFFIX)
    summary=b.prepare(empty,bundle,safe)
    assert summary["files"]==0 and summary["directories"]==1 and summary["bytes"]==0
    restored=b.restore(bundle,destination,safe)
    assert restored["verified"] and list((destination/empty.name).iterdir())==[]
    with pytest.raises((b.FolderError,FileExistsError)):
        b.restore(bundle,destination,safe)
    assert list((destination/empty.name).iterdir())==[]


def test_zip64_archive_with_early_zip64_end_record(tmp_path,monkeypatch):
    source, staging, destination, safe=tree(tmp_path)
    monkeypatch.setattr(zipfile,"ZIP64_LIMIT",128)
    bundle=staging/("zip64"+b.SUFFIX)
    assert b.prepare(source,bundle,safe)["verified"]
    assert b"PK\x06\x06" in bundle.read_bytes()[-200:]
    assert b.restore(bundle,destination,safe)["verified"]
    assert snapshot(destination/source.name)==snapshot(source)


def fixture(path, entries, files, *, compression=zipfile.ZIP_STORED, level=None, extra=()):
    manifest={"format":b.FORMAT,"root":"fixture","entries":entries}
    with zipfile.ZipFile(path,"w",compression=compression,compresslevel=level) as zip:
        zip.writestr("fixture/",b"")
        for row in entries:
            if row["kind"]=="directory":
                zip.writestr("fixture/"+row["path"]+"/",b"")
            elif row["path"] in files:
                zip.writestr("fixture/"+row["path"],files[row["path"]])
        for name, data in extra:zip.writestr(name,data)
        zip.writestr(b.MANIFEST,json.dumps(manifest,ensure_ascii=False).encode("utf-8"))


def entry(name,data):
    return {"path":name,"kind":"file","size":len(data),"sha256":hashlib.sha256(data).hexdigest()}


def test_accept_level_zero_deflate_container_like_android(tmp_path):
    source, staging, destination, safe=tree(tmp_path)
    bundle=staging/("android-shape"+b.SUFFIX)
    data=b"test"*10000
    entries=[{"path":"empty","kind":"directory"},entry("original.bin",data)]
    fixture(bundle,entries,{"original.bin":data},compression=zipfile.ZIP_DEFLATED,level=0)
    assert b.inspect(bundle)["directories"]==2
    assert b.restore(bundle,destination,safe)["verified"]
    assert (destination/"fixture"/"original.bin").read_bytes()==data
    assert list((destination/"fixture"/"empty").iterdir())==[]


@pytest.mark.parametrize("kind",["traversal","missing_parent","case_conflict","wrong_hash","unlisted","compressed_bomb","bad_metadata","reserved_name","nonportable_unicode"])
def test_invalid_bundles_never_create_any_destination(tmp_path,kind):
    source, staging, destination, safe=tree(tmp_path)
    bundle=staging/("invalid"+b.SUFFIX)
    data=b"original"*8192
    entries=[entry("data.bin",data)]
    files={"data.bin":data}
    extra=[];compression=zipfile.ZIP_STORED;level=None
    if kind=="traversal":
        entries=[entry("../escape.bin",data)];files={"../escape.bin":data}
    elif kind=="missing_parent":
        entries=[entry("missing/child.bin",data)];files={"missing/child.bin":data}
    elif kind=="case_conflict":
        entries=[entry("data.bin",data),entry("DATA.bin",data)];files["DATA.bin"]=data
    elif kind=="wrong_hash":
        entries[0]["sha256"]="0"*64
    elif kind=="unlisted":
        extra=[("fixture/extra.bin",b"unlisted")]
    elif kind=="compressed_bomb":
        compression=zipfile.ZIP_DEFLATED;level=9
    elif kind=="reserved_name":
        entries=[entry("CON.txt",data)];files={"CON.txt":data}
    elif kind=="nonportable_unicode":
        name="cafe\u0301.txt";entries=[entry(name,data)];files={name:data}
    fixture(bundle,entries,files,compression=compression,level=level,extra=extra)
    if kind=="bad_metadata":
        content=bytearray(bundle.read_bytes())
        content[-10:-6]=(32*1024*1024).to_bytes(4,"little")
        bundle.write_bytes(content)
    with pytest.raises((b.FolderError,zipfile.BadZipFile)):
        b.restore(bundle,destination,safe)
    assert list(destination.iterdir())==[]
    assert not (tmp_path/"escape.bin").exists()


def test_bundle_refuses_symbolic_links_without_copying_external_data(tmp_path):
    source, staging, destination, safe=tree(tmp_path)
    outside=tmp_path/"outside.bin";outside.write_bytes(b"private external data")
    try:(source/"link.bin").symlink_to(outside)
    except OSError:pytest.skip("Host has no symlink creation privilege")
    bundle=staging/("refused"+b.SUFFIX)
    with pytest.raises((b.FolderError,HTTPException)):
        b.prepare(source,bundle,safe)
    assert not bundle.exists() and list(staging.iterdir())==[]


def test_pack_source_mutation_refuses_publication(tmp_path):
    source, staging, destination, safe=tree(tmp_path)
    target=staging/("changed"+b.SUFFIX)
    changed=False
    def progress(phase,amount):
        nonlocal changed
        if phase=="packing" and not changed:
            changed=True
            (source/"nested"/"same.bin").write_bytes(b"changed")
    with pytest.raises(b.FolderError):
        b.prepare(source,target,safe,progress=progress)
    assert changed and not target.exists() and list(staging.iterdir())==[]


def test_pack_refuses_target_inside_source_and_does_not_replace(tmp_path):
    source, staging, destination, safe=tree(tmp_path)
    with pytest.raises(b.FolderError):b.prepare(source,source/("recursive"+b.SUFFIX),safe)
    target=staging/("existing"+b.SUFFIX);target.write_bytes(b"owner")
    with pytest.raises(b.FolderError):b.prepare(source,target,safe)
    assert target.read_bytes()==b"owner"


@pytest.mark.parametrize("change", [b"edit", b"locally updated"])
def test_restore_does_not_certify_an_earlier_file_edited_during_later_readback(tmp_path, change):
    source, staging, destination, safe = tree(tmp_path)
    archive = staging / ("edited" + b.SUFFIX)
    prepared = b.prepare(source, archive, safe)
    restored = destination / source.name
    note = restored / "same.bin"
    edited = False

    def progress(phase, checked):
        nonlocal edited
        # The small root files were read back before the large nested copy.
        if phase == "checking_restored_bytes" and checked > b.BLOCK and not edited:
            assert note.read_bytes() == b"root"
            before = note.stat()
            note.write_bytes(change)
            # Make the same-size save deterministic on coarse timestamp filesystems.
            os.utime(note, ns=(before.st_atime_ns, before.st_mtime_ns + 2_000_000_000))
            edited = True

    with pytest.raises(b.FolderError, match="Restored file changed"):
        b.restore(archive, destination, safe, progress=progress)
    assert edited and note.read_bytes() == change
    assert (source / "same.bin").read_bytes() == b"root"
    assert (restored / "nested" / "same.bin").read_bytes() == (source / "nested" / "same.bin").read_bytes()
    assert hashlib.sha256(archive.read_bytes()).hexdigest() == prepared["bundle_sha256"]


def test_cancelled_restore_keeps_original_and_never_merges_partial_tree(tmp_path):
    source, staging, destination, safe=tree(tmp_path)
    target=staging/("cancel"+b.SUFFIX)
    b.prepare(source,target,safe)
    original=target.read_bytes()
    cancel=threading.Event()
    def progress(phase,count):
        if phase=="restoring":cancel.set()
    with pytest.raises(InterruptedError):b.restore(target,destination,safe,cancel,progress)
    assert cancel.is_set() and (destination/source.name).is_dir()
    assert target.read_bytes()==original
    partial=snapshot(destination/source.name)
    with pytest.raises(FileExistsError):b.restore(target,destination,safe)
    assert snapshot(destination/source.name)==partial


class Immediate:
    def submit(self,fn,*args):fn(*args)


class Deferred:
    def __init__(self):self.pending=[]
    def submit(self,fn,*args):self.pending.append((fn,args))
    def run(self):
        fn,args=self.pending.pop(0);fn(*args)


@pytest.fixture
def job_env(tmp_path,monkeypatch):
    source, staging, destination, safe=tree(tmp_path)
    monkeypatch.setenv("ASTERION_DIAGNOSTIC_ROOT",str(tmp_path/"journal"))
    monkeypatch.setattr(ops,"_worker",Immediate())
    monkeypatch.setattr(ops,"_active",{})
    def request(action="prepare",ident=ID,path=source,folder=staging):
        return ops.FolderRequest(request_id=ident,action=action,source_path=str(path),destination_folder=str(folder))
    return source,staging,destination,safe,request


def test_real_durable_prepare_and_restore_jobs(job_env):
    source,staging,destination,safe,request=job_env
    row=ops.start(request(),safe)
    assert row["state"]=="completed" and not row["worker_active"],row
    bundle=Path(row["result"]["bundle_path"])
    assert bundle.is_file()
    assert row["result"]["bundle_sha256"]==hashlib.sha256(bundle.read_bytes()).hexdigest()
    assert "bundle_signature" not in row["result"]
    assert ops.start(request(),safe)["result"]==row["result"]
    with pytest.raises(HTTPException) as exc:ops.start(request(folder=destination),safe)
    assert exc.value.status_code==409
    restore=request(action="restore",ident="b"*32,path=bundle,folder=destination)
    result=ops.start(restore,safe)
    assert result["state"]=="completed",result
    assert snapshot(destination/source.name)==snapshot(source)
    assert ops.start(restore,safe)["result"]==result["result"]


@pytest.mark.parametrize("failure", ["write-error", "interrupted", "lost-ack"])
def test_restore_receipt_loss_does_not_report_existing_output_as_failed_or_cancelled(job_env, monkeypatch, failure):
    source, staging, destination, safe, request = job_env
    archive = staging / ("restore" + b.SUFFIX)
    prepared = b.prepare(source, archive, safe)
    restored = destination / source.name
    original = snapshot(source)
    update = ops._update
    attempts = []

    def final_write(row, revision):
        if row["state"] != "completed":
            return update(row, revision)
        attempts.append((row["result"]["verified"], snapshot(restored) == original))
        if failure == "lost-ack":
            update(row, revision)  # SQLite committed, but the caller never saw the return.
        if failure == "interrupted":
            raise InterruptedError("Interrupted receipt write")
        raise OSError("Completion write unconfirmed")

    monkeypatch.setattr(ops, "_update", final_write)
    receipt = ops.start(request(action="restore", path=archive, folder=destination), safe)
    retained = ops._get(ID)
    monkeypatch.setattr(ops.journal, "_EPOCH", "replacement-folder-worker")
    monkeypatch.setattr(b, "restore", lambda *a, **kw: pytest.fail("No restore replay"))
    assert ops.status(ID, safe) == receipt and ops._get(ID) == retained
    assert attempts == [(True, True)] and not receipt["worker_active"] and not receipt["replay_allowed"]
    assert snapshot(restored) == snapshot(source) == original
    assert hashlib.sha256(archive.read_bytes()).hexdigest() == prepared["bundle_sha256"]
    if failure == "lost-ack":
        assert receipt["state"] == "completed" and receipt["result"]["verified"] is True
    else:
        assert receipt["state"] == "outcome_unknown" and receipt["result"] is None
        assert "inspect" in receipt["error"].lower() and "destination" in receipt["error"].lower()
    assert receipt["phase_bytes"] == prepared["bytes"]


def test_folder_cancel_before_worker_writes_nothing(job_env,monkeypatch):
    source,staging,destination,safe,request=job_env
    queued=Deferred();monkeypatch.setattr(ops,"_worker",queued)
    row=ops.start(request(),safe)
    assert row["state"]=="queued" and row["worker_active"]
    assert ops.cancel(ID,safe)["ok"]
    queued.run()
    assert ops.status(ID,safe)["state"]=="cancelled"
    assert list(staging.iterdir())==[]
    assert ops.start(request(),safe)["state"]=="cancelled"
    assert queued.pending==[]


def test_worker_restart_never_replays_reserved_folder_operation(job_env,monkeypatch):
    source,staging,destination,safe,request=job_env
    queued=Deferred();monkeypatch.setattr(ops,"_worker",queued)
    ops.start(request(),safe)
    # Simulate lost worker; discard pending invocation, preserve SQLite.
    queued.pending.clear()
    ops._active.clear()
    row=ops.status(ID,safe)
    assert row["state"]=="outcome_unknown" and not row["replay_allowed"]
    assert ops.start(request(),safe)["state"]=="outcome_unknown"
    assert queued.pending==[] and list(staging.iterdir())==[]


def test_prepared_publication_receipt_recovers_after_restart_from_exact_archive(job_env,monkeypatch):
    source,staging,destination,safe,request=job_env
    queued=Deferred()
    monkeypatch.setattr(ops,"_worker",queued)
    update=ops._update
    def interrupt_completion(row,revision):
        if row["state"]=="completed":
            raise OSError("worker lost before recording completion")
        return update(row,revision)
    monkeypatch.setattr(ops,"_update",interrupt_completion)
    assert ops.start(request(),safe)["state"]=="queued"
    queued.run()
    prior=ops._get(ID)[1]
    archive=Path(prior["publication_intent"]["bundle_path"])
    assert prior["state"]=="outcome_unknown" and prior["result"] is None
    assert archive.is_file()
    digest=hashlib.sha256(archive.read_bytes()).hexdigest()
    monkeypatch.setattr(ops.journal,"_EPOCH","restarted-folder-fixture")
    monkeypatch.setattr(b,"prepare",lambda *a,**kw:pytest.fail("Status must never replay folder preparation"))
    row=ops.status(ID,safe)
    assert row["state"]=="completed" and not row["worker_active"]
    assert row["result"]["reconciled_local"] and row["result"]["bundle_sha256"]==digest
    assert "publication_intent" not in row and "bundle_signature" not in row["result"]
    assert ops._get(ID)[1]["publication_intent"] is None
    assert ops.start(request(),safe)["result"]==row["result"]
    assert queued.pending==[]


def test_prepublication_failure_does_not_accept_independently_created_identical_archive(job_env,monkeypatch):
    source,staging,destination,safe,request=job_env
    queued=Deferred()
    monkeypatch.setattr(ops,"_worker",queued)
    independent=destination/"same-bytes.zip"
    def interrupt_before_publication(stage,target):
        assert ops._get(ID)[1]["publication_intent"]["bundle_path"]==str(target)
        independent.write_bytes(stage.read_bytes())  # different object, same contents
        raise OSError("lost after intent but before no-clobber publication")
    monkeypatch.setattr(b,"_publish_prepared",interrupt_before_publication)
    assert ops.start(request(),safe)["state"]=="queued"
    queued.run()
    intent=ops._get(ID)[1]["publication_intent"]
    archive=Path(intent["bundle_path"])
    assert not archive.exists() and independent.is_file()
    independent.replace(archive)
    digest=hashlib.sha256(archive.read_bytes()).hexdigest()
    assert digest==intent["bundle_sha256"]
    row=ops.status(ID,safe)
    assert row["state"]=="outcome_unknown" and row["result"] is None
    assert hashlib.sha256(archive.read_bytes()).hexdigest()==digest
    assert queued.pending==[]


def test_prepared_publication_requires_durable_intent_before_any_destination_write(job_env,monkeypatch):
    source,staging,destination,safe,request=job_env
    update=ops._update
    def fail_intent(row,revision):
        if row.get("publication_intent") is not None:
            raise OSError("cannot commit verified intent")
        return update(row,revision)
    monkeypatch.setattr(ops,"_update",fail_intent)
    row=ops.start(request(),safe)
    assert row["state"]=="failed" and row["result"] is None
    assert not list(staging.iterdir())
    assert ops._get(ID)[1].get("publication_intent") is None


@pytest.mark.parametrize("substitute",["in_place","replacement","redirect"])
def test_stale_prepared_bundle_cannot_advertise_verified_source_or_dispatch(job_env,monkeypatch,substitute):
    source,staging,destination,safe,request=job_env
    expected=ops.start(request(),safe)["result"]
    path=Path(expected["bundle_path"])
    original=path.read_bytes()
    if substitute=="in_place":
        with path.open("r+b") as output:
            output.write(b"changed")
    elif substitute=="replacement":
        other=destination/"identical-copy.zip"
        other.write_bytes(original)
        other.replace(path)
    else:
        other=destination/"different-owner-file.bin"
        other.write_bytes(b"not the prepared archive")
        path.unlink()
        try:path.symlink_to(other)
        except OSError:pytest.skip("Creating symlinks requires an unavailable Windows privilege")
    row=ops.status(ID,safe)
    assert row["state"]=="outcome_unknown" and row["result"] is None
    assert "prepare it again" in row["error"].lower()
    monkeypatch.setattr(t,"phone_pairing",lambda:pytest.fail("Stale prepared files must not be sent"))
    with pytest.raises(HTTPException) as exc:
        t.start_transfer(t.TransferRequest(pc_path=str(path)),safe)
    assert exc.value.status_code==409
    assert path.exists()


def test_prepared_source_hash_checked_before_any_peer_request_even_with_matching_metadata(job_env,monkeypatch):
    source,staging,destination,safe,request=job_env
    expected=ops.start(request(),safe)["result"]
    path=Path(expected["bundle_path"])
    with path.open("r+b") as output:output.write(b"changed")
    # Model a provider/path race whose cheap identity comparison appears
    # valid. The send worker must still recompute the admitted full digest.
    saved=ops._get(ID)
    admitted=t._admit_source(path)
    evidence=saved[1]["result"]
    evidence["bundle_signature"]=list(b._signature(b._safe_info(path,False)))
    monkeypatch.setattr(ops,"_get",lambda ident:saved)
    assert ops.prepared_bundle_binding(path,str(path),safe,admitted)==expected["bundle_sha256"]
    for key in ("_jobs","_cancels","_active_sources"):monkeypatch.setattr(t,key,{})
    monkeypatch.setattr(t,"_workers",Immediate())
    monkeypatch.setattr(t,"phone_pairing",lambda:{"token":"test-pairing","base_url":"http://127.0.0.1:8973"})
    monkeypatch.setattr(t.httpx,"Client",lambda **kw:pytest.fail("Changed bytes must not reach peer"))
    accepted=t.start_transfer(t.TransferRequest(pc_path=str(path)),safe)
    row=t.transfer_status(accepted["id"])
    assert row["state"]=="failed" and row["bytes_sent"]==0 and not row["worker_active"]
    assert row["prepared_bundle_sha256"]==expected["bundle_sha256"] and row.get("phone_transfer_id") is None
