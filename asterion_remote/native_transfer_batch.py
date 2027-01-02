"""Durable multi-file transfer plans using the original paired byte transport.

A parent receipt contains a bounded manifest and per-file outcomes. Absolute
paths remain in the active worker only; a restart never replays submissions.
Every started child has its own ordinary resumable transfer receipt.
"""
from __future__ import annotations

import hashlib
import hmac
import json
import os
import re
import threading
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import PureWindowsPath
from typing import Annotated, Literal

from fastapi import HTTPException
from pydantic import BaseModel, ConfigDict, Field, ValidationError, model_validator

from . import folder_operations, native_transfer as transfer, session_journal as journal

MAX_FILES=64
MAX_TOTAL=(1<<53)-1
_TERMINAL={"completed","failed","cancelled","outcome_unknown","not_submitted"}
_guard=threading.RLock()


class _BatchStop:
    """One-way signal to this batch's current worker, never a lookup by ID."""
    def __init__(self):
        self.requested=threading.Event()
        self.current: threading.Event | None=None


_active: dict[str,_BatchStop]={}
_reconciling: set[str]=set()
_worker=ThreadPoolExecutor(max_workers=1,thread_name_prefix="asterion-transfer-batch")
PathString=Annotated[str,Field(min_length=1,max_length=2048)]
ExportId=Annotated[str,Field(pattern=r"^[a-f0-9]{32}$")]


class BatchRequest(BaseModel):
    model_config=ConfigDict(extra="forbid")
    request_id: ExportId
    direction: Literal["pc_to_phone","phone_to_pc"]
    # Optional only for existing clients. New owner-reviewed Android batches
    # carry the original phone/worker scope, not the current successor pair.
    scope_pin: str | None=Field(default=None,pattern=r"^[a-f0-9]{64}$")
    paths: list[PathString] | None=Field(default=None,min_length=1,max_length=MAX_FILES)
    export_ids: list[ExportId] | None=Field(default=None,min_length=1,max_length=MAX_FILES)
    destination_folder: PathString | None=None

    @model_validator(mode="after")
    def exact_direction(self):
        if self.direction=="pc_to_phone":
            if self.paths is None or self.export_ids is not None or self.destination_folder is not None:
                raise ValueError("Select Windows files only for a send")
        elif self.paths is not None or self.export_ids is None or self.destination_folder is None:
            raise ValueError("Select prepared export IDs and one Windows destination folder")
        return self


def _fingerprint(data):
    return hashlib.sha256(json.dumps(data.model_dump(exclude_none=True),sort_keys=True,
        separators=(",",":"),ensure_ascii=False).encode("utf-8")).hexdigest()


def _batch_scope_pin(request_id,direction,pairing_key,worker_key):
    # Like the canonical single receive scope, this is an equality witness
    # for the original admission, not a credential or execution authority.
    return hashlib.sha256(("phone-transfer-batch-scope/1\0"+request_id+"\0"+direction+
                           "\0"+pairing_key+"\0"+worker_key).encode()).hexdigest()


def _require_admission_scope(data,pairing_key,worker_key):
    if data.scope_pin is not None and (worker_key is None or not hmac.compare_digest(
            data.scope_pin,_batch_scope_pin(data.request_id,data.direction,pairing_key,worker_key))):
        raise HTTPException(409,"Original reviewed transfer batch pairing changed; nothing submitted")


def _pair_key():
    paired=transfer.phone_pairing()
    if not paired:
        raise HTTPException(503,"Phone not paired")
    return transfer._pairing_key(paired)


def _path(safe_path,value):
    try:return safe_path(value)
    except PermissionError as exc:
        raise HTTPException(403,"Batch path access denied") from exc


def _child_id(parent,index):
    return hashlib.sha256(("asterion-batch:"+parent+":"+str(index)).encode()).hexdigest()[:32]


def _windows_filename(name):
    transfer._name(name)
    if name[-1] in ". " or any(c in name for c in '<>"|?*') or PureWindowsPath(name).is_reserved():
        raise HTTPException(422,"Prepared name requires an individual Windows destination")
    return name


def _prepare(data,safe_path,pairing,max_upload):
    plans=[];names=set();identities=set();total=0
    if data.direction=="pc_to_phone":
        for index,raw in enumerate(data.paths):
            path=_path(safe_path,raw)
            signature=transfer._admit_source(path)
            prepared=folder_operations.prepared_bundle_binding(path,raw,safe_path,signature)
            name=transfer._name(path.name)
            transfer._require_android_name_extent(name)
            if name.casefold() in names:
                raise HTTPException(409,"Duplicate destination filename in batch")
            names.add(name.casefold())
            plans.append({"raw":raw,"path":path,"signature":signature,
                "id":_child_id(data.request_id,index),"name":name,"size":signature[2],
                "source_key":transfer._source_key(path,name),"expected_sha256":prepared})
    else:
        folder=_path(safe_path,data.destination_folder)
        try:parent_key=transfer._receive_parent_key(folder)
        except (OSError,ValueError) as exc:
            raise HTTPException(422,"Choose an existing authorized Windows directory") from exc
        if len(set(data.export_ids))!=len(data.export_ids):
            raise HTTPException(409,"Duplicate prepared export in batch")
        inventory=transfer.list_phone_exports()
        offers={item["id"]:item for item in inventory["exports"]}
        for export_id in data.export_ids:
            meta=offers.get(export_id)
            if meta is None:
                raise HTTPException(409,transfer._missing_export_detail(inventory))
            name=_windows_filename(meta["name"])
            path=folder/name
            # A valid folder and filename may exceed the single-file contract
            # when joined. Validate every child before reserving the batch or
            # letting a shorter sibling publish. Keep paths out of receipts.
            try:receive=transfer.ExportReceiveRequest(pc_path=str(path),export_id=export_id)
            except ValidationError:
                raise HTTPException(422,"Choose a shorter batch destination folder") from None
            if _path(safe_path,receive.pc_path)!=path or path.exists() or path.is_symlink():
                raise HTTPException(409,"Batch destination exists or is not authorized")
            if name.casefold() in names:
                raise HTTPException(409,"Duplicate Windows destination filename in batch")
            if max_upload and meta["size"]>max_upload:
                raise HTTPException(422,"A selected export exceeds the Windows upload limit")
            names.add(name.casefold())
            plans.append({"raw":receive.pc_path,"path":path,"export_id":export_id,"receive":receive,
                "export":(meta["name"],meta["size"],meta["sha256"]),
                "expected_sha256":meta["sha256"],
                "destination_parent_key":parent_key,
                "destination_key":hashlib.sha256(os.path.normcase(str(path)).encode()).hexdigest(),
                "id":transfer.export_receive_id(export_id,path),"name":name,"size":meta["size"]})
    for plan in plans:
        ident=plan["id"]
        total+=plan["size"]
        if ident==data.request_id or ident in identities or journal.get_transfer_receipt(ident) is not None or journal.read_transfer_batch(ident) is not None:
            raise HTTPException(409,"A planned child identity already exists")
        identities.add(ident)
    if total>MAX_TOTAL:
        raise HTTPException(422,"Combined batch size exceeds exact progress range")
    if _pair_key()!=pairing:
        raise HTTPException(409,"Phone authorization changed during batch admission")
    return plans,total


def _verified(row,plan,direction,pairing,worker_key=None):
    result=row.get("result")
    digest=row.get("sha256")
    if not (row.get("state")=="completed" and row.get("worker_active") is False
        and row.get("id")==plan["id"] and row.get("direction")==direction and row.get("pairing_key")==pairing
        and type(row.get("size")) is int and type(row.get("bytes_sent")) is int
        and row["size"]==row["bytes_sent"]==plan["size"]
        and isinstance(digest,str) and len(digest)==64 and all(c in "0123456789abcdef" for c in digest)
        and isinstance(result,dict) and result.get("verified") is True
        and type(result.get("size")) is int and result["size"]==plan["size"] and result.get("sha256")==digest):
        return False
    if direction=="phone_to_pc":
        return ((worker_key is None or row.get("receive_worker_key")==worker_key)
            and row.get("export_id")==plan["export_id"] and digest==plan["expected_sha256"]
            and row.get("destination_key")==plan["destination_key"]
            and ("destination_parent_key" not in plan or
                 row.get("destination_parent_key")==plan["destination_parent_key"])
            and result.get("direction")==direction and result.get("name")==plan["name"])
    name=result.get("name")
    return (row.get("source_key")==plan["source_key"] and row.get("android_name")==plan["name"]
        and (plan.get("expected_sha256") is None or digest==plan["expected_sha256"]==row.get("prepared_bundle_sha256"))
        and isinstance(name,str) and name not in ("",".","..")
        and "/" not in name and "\\" not in name
        and result.get("location")=="Downloads/Asterion Control/"+name
        and isinstance(result.get("android_uri"),str) and result["android_uri"].startswith("content://"))


def _accept(child,row):
    child.update(state="completed",verified=True,bytes_sent=row["bytes_sent"],
                 sha256=row["sha256"],result=row["result"],error=None)


def _retained_manifest_verified(record,children):
    """Match admission invariants without recalculating historical child IDs."""
    identities=[child.get("id") for child in children]
    return (1<=len(children)<=MAX_FILES
            and all(isinstance(k,str) and len(k)==32 and all(c in "0123456789abcdef" for c in k)
                    for k in identities)
            and record["id"] not in identities and len(set(identities))==len(children)
            and type(record.get("size")) is int and 0<=record["size"]<=MAX_TOTAL
            and record["size"]==sum(child["size"] for child in children))


def _retained_child_checkpoint(row,child,record):
    """Match an interrupted child's progress or stop, never infer release."""
    direction=record["direction"]
    # Reconciliation explicitly clears the cancellation flag on a confirmed
    # Android stop. A missing flag or local interruption is not that proof.
    phase=row.get("state")
    stopped=(direction=="pc_to_phone" and phase in ("cancelled","failed")
             and row.get("cancellation_requested") is False)
    if (direction not in ("pc_to_phone","phone_to_pc") or row.get("direction")!=direction
            or row.get("source")!="durable_transfer_receipt"
            or record["state"] not in ("transferring","outcome_unknown")
            or child.get("verified") is not False or child.get("result") is not None
            or (not stopped and phase!="outcome_unknown") or row.get("worker_active") is not False
            or row.get("result") is not None or row.get("publication_pending",False) is not False
            or row.get("cancellation_requested",False) is not False):
        return False
    previous,sent,size=child.get("bytes_sent"),row.get("bytes_sent"),row.get("size")
    if (not all(transfer._byte_count(value) for value in (previous,sent,size,child.get("size")))
            or not previous<=sent<=size==child["size"]
            or (not stopped and previous==sent)):
        return False
    bindings=(("source_key",) if direction=="pc_to_phone" else
              ("export_id","destination_key","destination_parent_key","staging_file_key","prefix_sha256"))
    for field in ("id","pairing_key","sha256",*bindings):
        value=row.get(field)
        length=32 if field in ("id","export_id") else 64
        if not isinstance(value,str) or len(value)!=length or any(c not in "0123456789abcdef" for c in value):
            return False
    if not (row["id"]==child.get("id") and row["pairing_key"]==record.get("pairing_key")
            and isinstance(child.get("name"),str) and child["name"]!=""
            and row.get("pc_name")==row.get("android_name")==child["name"]
            and all(transfer._byte_count(member.get("size")) for member in record["children"])
            and _retained_manifest_verified(record,record["children"])):
        return False
    if direction=="pc_to_phone":
        # A v2 start or resumed offset alone is not a new acknowledgement.
        # Only count subsequent progress journaled for the exact phone ID.
        initial=row.get("recovered_bytes")
        expected,prepared=child.get("expected_sha256"),row.get("prepared_bundle_sha256")
        return ((stopped or sent<size)
                and type(row.get("transfer_protocol")) is int and row["transfer_protocol"]==2
                and row.get("phone_transfer_id")==row["id"] and row["source_key"]==child.get("source_key")
                and transfer._byte_count(initial) and (initial<=sent if stopped else initial<sent)
                and ((expected is None and prepared is None) or expected==prepared==row["sha256"]))
    # The receive worker syncs each prefix of a bound Windows staging file.
    # Its final prefix must match the admitted whole-file digest. Staging
    # every byte still does not verify destination publication.
    admitted=row.get("expected_export_size")
    return ((record.get("worker_key") is None or row.get("receive_worker_key")==record["worker_key"])
            and transfer._byte_count(admitted) and admitted==size
            and (sent<size or row["prefix_sha256"]==row["sha256"])
            and all(row[k]==child.get(k) for k in ("export_id","destination_key","destination_parent_key"))
            and row["sha256"]==row.get("expected_export_sha256")==child.get("expected_sha256")
            and row.get("expected_export_name")==child["name"])


def _public(record,active):
    children=[dict(child) for child in record["children"]]
    state=record["state"]
    error=record.get("error")
    if not active:
        # A child may have finished between its durable commit and the
        # parent's last journal update. Read the actual child receipt only.
        # This also recognizes separately resumed children without replaying.
        for child in children:
            if child["state"]=="pending":
                child.update(state="not_submitted",error="worker_stopped_before_dispatch")
            elif child["state"] not in ("completed","failed","cancelled","not_submitted"):
                row=journal.get_transfer_receipt(child["id"])
                # _accept strips the original publication intent and digest
                # bindings. Check them first, as the single-file reader does.
                # Older Windows receipts can use the admitted plan name.
                if (row and _verified(row,child,record["direction"],record["pairing_key"],record.get("worker_key"))
                        and transfer._retained_publication_verified({"name":child["name"],**row},record["direction"])):
                    _accept(child,row)
                elif row and _retained_child_checkpoint(row,child,record):
                    child.update(state=row["state"],bytes_sent=row["bytes_sent"],
                                 error="inspect_retained_child_receipt" if row["state"]=="outcome_unknown"
                                 else "child_not_verified")
                else:
                    child.update(state="outcome_unknown",error="inspect_retained_child_receipt")
            # A completed parent caches the normalized child receipt. Check
            # that copy too, without resubmitting or rewriting any child.
            if child["state"]=="completed" and (child.get("verified") is not True or
                    not transfer._retained_publication_verified(child,record["direction"])):
                child.update(state="outcome_unknown",verified=False,result=None,
                             error="stored_publication_evidence_inconsistent")
                if not transfer._byte_count(child.get("bytes_sent")):child["bytes_sent"]=0
        if state not in _TERMINAL:state="outcome_unknown"
    completed=sum(child["state"]=="completed" and child.get("verified") is True for child in children)
    if completed==len(children):
        # Each retained child has already proved its own integer extent.
        if not active and not _retained_manifest_verified(record,children):
            state="outcome_unknown";error="stored_manifest_evidence_inconsistent"
        else:
            state="completed"
    elif state=="completed":
        state="outcome_unknown";error="stored_publication_evidence_inconsistent"
    for child in children:
        for field in ("source_key","destination_key","destination_parent_key","expected_sha256"):
            child.pop(field,None)
    return {"id":record["id"],"kind":"batch","direction":record["direction"],
        "state":state,"worker_active":active,"files_total":len(children),
        "files_verified":completed,"children":children,"size":record["size"],
        "bytes_sent":sum(child.get("bytes_sent",0) for child in children),
        "error":None if state=="completed" else error,"replay_allowed":False,
        "created_at":record["created_at"],"updated_at":record["updated_at"],
        **({"stop_requested":True} if record.get("stop_requested") is True else {})}


def _recoverable_forward_child(record):
    """Select the original admitted remote child, never a pending member."""
    children=record.get("children")
    if (record.get("direction")!="pc_to_phone"
            or record.get("state") not in ("transferring","outcome_unknown")
            or not isinstance(children,list)
            or not all(isinstance(child,dict) and transfer._byte_count(child.get("size")) for child in children)
            or not _retained_manifest_verified(record,children)):
        return None
    paired=transfer.phone_pairing()
    if paired is None or transfer._pairing_key(paired)!=record.get("pairing_key"):
        return None
    eligible=[]
    for child in children:
        if (child.get("state") in ("pending","completed","cancelled","failed","not_submitted")
                or child.get("verified") is not False or child.get("result") is not None):
            continue
        row=journal.get_transfer_receipt(child["id"])
        if (row is None or row.get("state")!="outcome_unknown" or row.get("worker_active") is not False
                or row.get("batch_parent_id")!=record["id"] or row.get("id")!=child["id"]
                or not journal._batch_child_matches(record,row) or row.get("result") is not None
                or not transfer._byte_count(row.get("bytes_sent"))
                or not transfer._byte_count(child.get("bytes_sent"))
                or not child["bytes_sent"]<=row["bytes_sent"]<=child["size"]):
            continue
        identity,digest=row.get("phone_transfer_id"),row.get("sha256")
        if (not isinstance(identity,str) or not re.fullmatch(r"[a-zA-Z0-9_-]{1,64}",identity)
                or not isinstance(digest,str) or not re.fullmatch(r"[a-f0-9]{64}",digest)
                or ("transfer_protocol" in row and row["transfer_protocol"]==2 and identity!=row["id"])
                or (child.get("expected_sha256") is not None
                    and child["expected_sha256"]!=row.get("prepared_bundle_sha256"))
                or (child.get("expected_sha256") is not None and child["expected_sha256"]!=digest)):
            continue
        eligible.append(child["id"])
    # The coordinator executes child transfers serially. Several unresolved
    # dispatches would not be a normal interrupted batch. Do not guess which
    # child owns the original work or issue a fan-out of remote requests.
    return eligible[0] if len(eligible)==1 else None


def _require_batch_pair(record,worker_key):
    # Old receipts are not silently upgraded to a different owner. New
    # admissions bind the original authenticated Windows and phone together.
    if record.get("worker_key") is not None and (worker_key!=record["worker_key"]
            or _pair_key()!=record["pairing_key"]):
        raise HTTPException(404,"Original transfer batch pairing unavailable")


def status(ident,*,worker_key=None):
    child_id=None
    with _guard:
        row=journal.read_transfer_batch(ident)
        if row is None:return None
        _require_batch_pair(row[1],worker_key)
        active=ident in _active
        if not active and ident not in _reconciling:
            child_id=_recoverable_forward_child(row[1])
            if child_id is not None:_reconciling.add(ident)
        if child_id is None:return _public(row[1],active)
    try:
        # The single-file reader verifies current paired remote status and
        # records only proven publication, cancellation or exact progress.
        # It never invokes a start/finish/resume and needs no source path.
        transfer.transfer_status(child_id)
    except HTTPException:
        pass
    finally:
        with _guard:_reconciling.discard(ident)
    with _guard:
        latest=journal.read_transfer_batch(ident)
        if latest is None:return None
        _require_batch_pair(latest[1],worker_key)
        return _public(latest[1],ident in _active)


def cancel(ident,*,worker_key=None):
    with _guard:
        current=journal.read_transfer_batch(ident)
        if current is None:return None
        _require_batch_pair(current[1],worker_key)
        stop=_active.get(ident)
        try:
            retained=journal.request_transfer_batch_stop(ident)
        except Exception as exc:
            if stop is not None:
                stop.requested.set()
                if stop.current is not None:stop.current.set()
            raise HTTPException(503,"Batch Stop storage unavailable; local execution withdrawn") from exc
        if not retained or not retained["accepted"]:
            return {"ok":False,"state":_public(current[1],False)["state"],"kind":"batch"}
        if stop is None:
            return {"ok":True,"state":"outcome_unknown","kind":"batch","stop_requested":True}
        stop.requested.set()
        if stop.current is not None:stop.current.set()
        return {"ok":True,"state":"cancelling","kind":"batch"}


def _prior(record,data,pairing,fingerprint,worker_key=None):
    _require_batch_pair(record,worker_key)
    if record["request_fingerprint"]!=fingerprint or record["pairing_key"]!=pairing:
        raise HTTPException(409,"Batch identity belongs to another request or pairing")
    return {"id":data.request_id,"kind":"batch","direction":data.direction,
            "status":_public(record,data.request_id in _active)["state"]}


def start(data:BatchRequest,safe_path,max_upload=0,*,worker_key=None,authority=None):
    if worker_key is not None and not re.fullmatch(r"[a-f0-9]{64}",worker_key):raise HTTPException(403,"Invalid batch pairing")
    if authority is not None:authority()
    pairing=_pair_key();_require_admission_scope(data,pairing,worker_key)
    fingerprint=_fingerprint(data)
    with _guard:
        old=journal.read_transfer_batch(data.request_id)
        if old is not None:return _prior(old[1],data,pairing,fingerprint,worker_key)
        if _active:
            raise HTTPException(429,"Another multi-file transfer is active")
    plans,total=_prepare(data,safe_path,pairing,max_upload)
    with _guard:
        old=journal.read_transfer_batch(data.request_id)
        if old is not None:return _prior(old[1],data,pairing,fingerprint,worker_key)
        if _active:
            raise HTTPException(429,"Another multi-file transfer is active")
        if authority is not None:authority()
        current_pair=_pair_key()
        if current_pair!=pairing:
            raise HTTPException(409,"Phone authorization changed")
        _require_admission_scope(data,current_pair,worker_key)
        children=[]
        for plan in plans:
            child={k:plan[k] for k in ("id","name","size","source_key","destination_key","destination_parent_key",
                    "export_id","expected_sha256") if k in plan}
            child.update(bytes_sent=0,state="pending",verified=False)
            children.append(child)
        record={"id":data.request_id,"kind":"batch","state":"queued","direction":data.direction,
            "pairing_key":pairing,"request_fingerprint":fingerprint,"size":total,
            "created_at":time.time(),"updated_at":time.time(),"error":None,"children":children}
        if worker_key is not None:record["worker_key"]=worker_key
        try:revision,retained,created=journal.reserve_transfer_batch(record)
        except ValueError as exc:
            raise HTTPException(409,"Transfer batch identity or receipt invalid") from exc
        except Exception as exc:
            raise HTTPException(503,"Batch receipt storage unavailable; nothing submitted") from exc
        if not created:return _prior(retained,data,pairing,fingerprint,worker_key)
        stop=_BatchStop();_active[data.request_id]=stop
    try:_worker.submit(_run,record,revision,plans,safe_path,max_upload,stop,authority)
    except Exception as exc:
        with _guard:_active.pop(data.request_id,None)
        raise HTTPException(503,"Batch worker unavailable; no replay") from exc
    return {"id":data.request_id,"kind":"batch","direction":data.direction,"status":"queued"}


def _run(record,revision,plans,safe_path,max_upload,stop,authority=None):
    event=stop.requested
    direction=record["direction"];pairing=record["pairing_key"];worker_key=record.get("worker_key")
    def persist(**changes):
        nonlocal revision
        record.update(changes,updated_at=time.time())
        revision=journal.update_transfer_batch(record,revision)
    failure=None
    current=None
    try:
        persist(state="transferring")
        for child,plan in zip(record["children"],plans):
            current=child
            if authority is not None:authority()
            retained=journal.read_transfer_batch(record["id"])
            if event.is_set() or retained is None or retained[1].get("stop_requested") is True:
                event.set();failure="cancelled";break
            if _pair_key()!=pairing or _path(safe_path,plan["raw"])!=plan["path"]:
                child.update(state="not_submitted",error="source_or_pairing_changed")
                failure="failed";break
            if direction=="phone_to_pc":
                try: same_parent=transfer._receive_parent_key(plan["path"].parent)==plan["destination_parent_key"]
                except (OSError,ValueError):same_parent=False
                if not same_parent:
                    child.update(state="not_submitted",error="destination_directory_changed")
                    failure="failed";break
            # This write is the crash boundary. No exception after it may
            # cause a new automatic submission of this child or the rest.
            child["state"]="dispatching";persist()
            # Bind a fresh worker event under the same lock as cancel().
            # A stop during marker persistence still prevents dispatch; a
            # later stop reaches this worker without waiting for a poll.
            with _guard:
                if event.is_set():
                    child.update(state="not_submitted",error="cancelled_before_child_dispatch")
                    failure="cancelled";break
                worker_stop=stop.current=threading.Event()
            try:
                if authority is not None:authority()
                if direction=="pc_to_phone":
                    ack=transfer.start_transfer(transfer.TransferRequest(pc_path=plan["raw"],
                        name=plan["name"],request_id=plan["id"]),safe_path,
                        expected_signature=plan["signature"],expected_pairing_key=pairing,
                        expected_source_key=plan["source_key"],expected_bundle_sha256=plan["expected_sha256"],
                        require_new=True,worker_stop=worker_stop,batch_parent_id=record["id"])
                else:
                    receive=plan["receive"]
                    if worker_key is not None:
                        receive=transfer.ExportReceiveAdmissionRequest(
                            pc_path=receive.pc_path,export_id=receive.export_id,expected_id=plan["id"],
                            destination_parent_key=plan["destination_parent_key"],
                            scope_pin=transfer._export_scope_pin(plan["id"],plan["destination_parent_key"],pairing,worker_key))
                    ack=transfer.start_export_receive(receive,safe_path,max_upload,
                        expected_pairing_key=pairing,expected_export=plan["export"],
                        expected_destination_key=plan["destination_key"],
                        expected_destination_parent_key=plan["destination_parent_key"],
                        require_new=True,worker_stop=worker_stop,batch_parent_id=record["id"],worker_key=worker_key)
            except HTTPException as exc:
                # Read only; even a server error may follow durable admission.
                if journal.get_transfer_receipt(plan["id"]) is None and exc.status_code in (400,403,404,409,422,429):
                    latest=journal.read_transfer_batch(record["id"])
                    stopped=event.is_set() or (latest is not None and latest[1].get("stop_requested") is True)
                    child.update(state="not_submitted",error="cancelled_before_child_dispatch" if stopped else "admission_refused_"+str(exc.status_code))
                    failure="cancelled" if stopped else "failed"
                else:
                    child.update(state="outcome_unknown",error="submission_not_confirmed")
                    failure="outcome_unknown"
                break
            if ack.get("id")!=plan["id"]:
                child.update(state="outcome_unknown",error="child_identity_mismatch")
                failure="outcome_unknown";break
            child["state"]="queued";persist()
            while True:
                if authority is not None:
                    try:authority()
                    except HTTPException:
                        # Withdraw ongoing worker on loss of the original
                        # authorization. Its receipt remains independently inspectable.
                        event.set();worker_stop.set()
                row=transfer.transfer_status(plan["id"])
                if row.get("id")!=plan["id"]:
                    raise ValueError("Unexpected child receipt")
                received=row.get("bytes_sent")
                if type(received) is not int or not 0<=received<=plan["size"]:
                    raise ValueError("Invalid child byte progress")
                if row.get("worker_active") is True:
                    phase=row.get("state")
                    if phase not in {"queued","hashing","starting","transferring","verifying","publishing","cancelling","completed","cancelled","failed","outcome_unknown"}:
                        raise ValueError("Invalid child phase")
                    visible=phase if phase not in _TERMINAL else "verifying"
                    if child["bytes_sent"]!=received or child["state"]!=visible:
                        child.update(state=visible,bytes_sent=received);persist()
                    time.sleep(0.5)
                    continue
                if _verified(row,plan,direction,pairing,worker_key):
                    _accept(child,row);persist()
                    break
                phase=row.get("state")
                child.update(state=phase if phase in ("failed","cancelled") else "outcome_unknown",
                             bytes_sent=received,error="child_not_verified")
                failure="cancelled" if phase=="cancelled" and event.is_set() else (
                    "failed" if phase=="failed" else "outcome_unknown")
                break
            if failure:break
            current=None
        if failure is None and all(c["verified"] for c in record["children"]):
            persist(state="completed",error=None)
        else:
            for child in record["children"]:
                if child["state"]=="pending":child.update(state="not_submitted",error="batch_stopped_before_dispatch")
            persist(state=failure or "cancelled",error="batch_not_fully_verified")
    except Exception:
        if current is not None and current["state"] not in _TERMINAL:
            current.update(state="outcome_unknown" if current["state"]!="pending" else "not_submitted",
                           error="worker_interrupted")
        for child in record["children"]:
            if child["state"]=="pending":child.update(state="not_submitted",error="batch_stopped_before_dispatch")
        try:persist(state="outcome_unknown",error="batch_worker_interrupted")
        except Exception:pass # retained dispatch marker remains authoritative
    finally:
        with _guard:_active.pop(record["id"],None)
