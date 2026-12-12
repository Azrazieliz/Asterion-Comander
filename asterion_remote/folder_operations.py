"""Authorized local folder preparation/restoration jobs on the paired PC.

These jobs create or restore local bundles; file bytes use the existing native
transfer engine separately. Receipts survive worker restart. No automatic replay.
"""
from __future__ import annotations

import hashlib
import json
import os
import re
import sqlite3
import threading
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from typing import Literal

from fastapi import HTTPException
from pydantic import BaseModel, ConfigDict, Field

from . import folder_bundle as bundle, session_journal as journal

_guard = threading.RLock()
_active = {}
_recovering = set()
_worker = ThreadPoolExecutor(max_workers=1, thread_name_prefix="asterion-folder-operation")
_TERMINAL = {"completed", "failed", "cancelled", "outcome_unknown"}
_PREPARED_NAME=re.compile(r"Control-([a-f0-9]{32})\.control-folder\.zip",re.IGNORECASE)


class FolderRequest(BaseModel):
    model_config = ConfigDict(extra="forbid")
    request_id: str = Field(pattern=r"^[a-f0-9]{32}$")
    action: Literal["prepare", "restore"]
    source_path: str = Field(min_length=1, max_length=2048)
    destination_folder: str = Field(min_length=1, max_length=2048)


def _table(db):
    db.execute("""CREATE TABLE IF NOT EXISTS folder_operations(
        id TEXT PRIMARY KEY, worker_epoch TEXT NOT NULL, revision INTEGER NOT NULL,
        receipt TEXT NOT NULL)""")


def _get(ident):
    if not isinstance(ident, str) or not re.fullmatch(r"[a-f0-9]{32}", ident):
        return None
    with journal._GUARD:
        db = journal._connection()
        try:
            _table(db)
            row = db.execute("SELECT revision,receipt FROM folder_operations WHERE id=?", (ident,)).fetchone()
            return (row[0], json.loads(row[1])) if row else None
        finally:
            db.close()


def _encoded(row):
    raw = json.dumps(row, ensure_ascii=False, separators=(",", ":"), allow_nan=False)
    if len(raw.encode("utf-8")) > 16384:
        raise ValueError("Folder receipt exceeds metadata budget")
    return raw


def _reserve(row):
    with journal._GUARD:
        db = journal._connection()
        try:
            _table(db)
            db.execute("BEGIN IMMEDIATE")
            try:
                old = db.execute("SELECT revision,receipt FROM folder_operations WHERE id=?", (row["id"],)).fetchone()
                if old:
                    db.execute("COMMIT")
                    return old[0], json.loads(old[1]), False
                db.execute("INSERT INTO folder_operations VALUES(?,?,?,?)",
                           (row["id"], journal._EPOCH, 0, _encoded(row)))
                db.execute("COMMIT")
                return 0, row, True
            except BaseException:
                db.execute("ROLLBACK")
                raise
        finally:
            db.close()


def _update(row, revision):
    with journal._GUARD:
        db = journal._connection()
        try:
            _table(db)
            changed = db.execute("UPDATE folder_operations SET receipt=?,revision=revision+1 "
                                 "WHERE id=? AND worker_epoch=? AND revision=?",
                                 (_encoded(row), row["id"], journal._EPOCH, revision))
            if changed.rowcount != 1:
                raise RuntimeError("Folder receipt ownership changed")
            return revision+1
        finally:
            db.close()


def _adopt_verified_publication(row,revision):
    # Unlike a writer update, readback can follow a previous worker epoch.
    # Compare the exact receipt revision and never replace a newer outcome.
    with journal._GUARD:
        db=journal._connection()
        try:
            _table(db)
            changed=db.execute("UPDATE folder_operations SET receipt=?,worker_epoch=?,revision=revision+1 "
                               "WHERE id=? AND revision=?",
                               (_encoded(row),journal._EPOCH,row["id"],revision))
            return changed.rowcount==1
        finally:
            db.close()


def _verified_prepared_source(evidence,source):
    digest=evidence.get("bundle_sha256")
    signature=evidence.get("bundle_signature")
    if (evidence.get("verified") is not True or not isinstance(digest,str) or not re.fullmatch(r"[a-f0-9]{64}",digest)
        or not isinstance(signature,list) or len(signature)!=6 or any(type(v) is not int for v in signature)
        or type(evidence.get("bundle_bytes")) is not int or signature[3]!=evidence["bundle_bytes"]):
        raise bundle.FolderError("Prepare this folder again to bind its exact verified archive")
    if bundle._signature(bundle._safe_info(source,False))!=tuple(signature):
        raise bundle.FolderError("Prepared folder bundle changed; prepare it again")
    return digest


def prepared_bundle_binding(source,requested=None,safe_path=None,admitted_signature=None):
    """Return the digest for an owned prepared source, not a filename guess."""
    paths={source}
    if requested is not None:
        selected=Path(requested).expanduser()
        if _PREPARED_NAME.fullmatch(selected.name):
            if selected.is_absolute():
                paths.add(Path(os.path.abspath(selected)))
            if safe_path is not None:
                # Resolve only the requested parent to retain the selected
                # leaf even if it is now a link to a different source.
                paths.add(safe_path(str(selected.parent))/selected.name)
    identities={match.group(1).lower() for path in paths if (match:=_PREPARED_NAME.fullmatch(path.name))}
    for ident in sorted(identities):
        try:
            found=_get(ident)
        except Exception as exc:
            raise HTTPException(503,"Prepared folder receipt unavailable; nothing submitted") from exc
        if found is None or found[1].get("action")!="prepare":
            continue
        record=found[1]
        evidence=record.get("result") or {}
        bound_path=record.get("prepared_bundle_path") or evidence.get("bundle_path")
        if not isinstance(bound_path,str) or Path(bound_path) not in paths:
            # A different filename/path remains an ordinary authorized file.
            continue
        try:
            if record.get("state")!="completed" or Path(bound_path)!=source:
                raise bundle.FolderError("Prepared folder has no exact completed verified source")
            digest=_verified_prepared_source(evidence,source)
            if admitted_signature is not None:
                # The exact filesystem snapshot granted to the asynchronous
                # send worker must also match the prepared-bundle receipt.
                dev,inode,_,size,modified,changed=evidence["bundle_signature"]
                if admitted_signature!=(dev,inode,size,modified,changed):
                    raise bundle.FolderError("Prepared archive changed during send admission")
            return digest
        except (OSError,ValueError) as exc:
            raise HTTPException(409,"Prepared folder bundle no longer matches its verified receipt; prepare it again") from exc
    return None


def _public(row, active, safe_path):
    internal=("fingerprint","prepared_bundle_path","publication_intent")
    result = {k: v for k, v in row.items() if k not in internal}
    result["worker_active"] = active
    result["replay_allowed"] = False
    if not active and result["state"] not in _TERMINAL:
        result.update(state="outcome_unknown", error="Worker stopped; inspect original destination. No operation was replayed.")
    # Local paths are returned only over the authorized local API. A changed
    # authorized root must never disclose or offer a newly disallowed path.
    if result.get("result") is not None:
        evidence = dict(result["result"])
        try:
            field = "bundle_path" if row["action"] == "prepare" else "restored_path"
            if str(safe_path(evidence[field])) != evidence[field]:
                raise ValueError("Path changed")
            if row["action"]=="prepare":
                _verified_prepared_source(evidence,Path(evidence[field]))
                evidence.pop("bundle_signature",None)
        except Exception:
            evidence = None
            if row["action"]=="prepare":
                result.update(state="outcome_unknown",error="Prepared folder bundle is unavailable or changed; prepare it again.")
        result["result"] = evidence
    return result


def status(ident, safe_path):
    with _guard:
        old = _get(ident)
        if old is None:
            raise HTTPException(404, "Unknown folder operation")
        revision,row=old
        intent=row.get("publication_intent")
        active=ident in _active
        if (active or _recovering or row["action"]!="prepare" or row["state"] not in ("verifying","outcome_unknown")
            or not isinstance(intent,dict) or intent.get("bundle_path")!=row.get("prepared_bundle_path")):
            return _public(row,active,safe_path)
        _recovering.add(ident)
    try:
        result=bundle.recover_prepared(intent,safe_path)
        completed=dict(row,state="completed",phase_bytes=result["bytes"],result=result,error=None,
                       publication_intent=None,updated_at=time.time())
        with _guard:
            if ident not in _active and _adopt_verified_publication(completed,revision):
                return _public(completed,False,safe_path)
            current=_get(ident)
            return _public(current[1] if current is not None else row,ident in _active,safe_path)
    except (OSError,ValueError,TypeError,KeyError,HTTPException,sqlite3.Error):
        return _public(row,False,safe_path)
    finally:
        with _guard:
            _recovering.discard(ident)


def cancel(ident, safe_path):
    with _guard:
        old = _get(ident)
        if old is None:
            raise HTTPException(404, "Unknown folder operation")
        event = _active.get(ident)
        if event is None:
            return {"ok": False, "state": _public(old[1], False, safe_path)["state"]}
        event.set()
        return {"ok": True, "state": "cancelling"}


def _prior(old, fingerprint, safe_path):
    if old["fingerprint"] != fingerprint:
        raise HTTPException(409, "Folder receipt belongs to a different request")
    return _public(old, old["id"] in _active, safe_path)


def start(data, safe_path):
    fingerprint = hashlib.sha256(json.dumps(data.model_dump(), sort_keys=True,
        separators=(",", ":"), ensure_ascii=False).encode("utf-8")).hexdigest()
    with _guard:
        old = _get(data.request_id)
        if old is not None:
            return _prior(old[1], fingerprint, safe_path)
        if _active:
            raise HTTPException(429, "Another folder operation is active")
    if any(ord(c) < 32 or ord(c) == 127 for value in (data.source_path, data.destination_folder) for c in value):
        raise HTTPException(422, "Invalid local path")
    try:
        source = safe_path(data.source_path)
        parent = safe_path(data.destination_folder)
        source_info = bundle._safe_info(source, data.action == "prepare")
        parent_info = bundle._safe_info(parent, True)
        target = parent/("Control-"+data.request_id+bundle.SUFFIX)
        if data.action == "prepare":
            if safe_path(str(target)) != target or target.is_relative_to(source) or target.exists() or target.is_symlink():
                raise bundle.FolderError("Choose an existing destination outside the selected source")
    except PermissionError as exc:
        raise HTTPException(403, "Local folder access denied") from exc
    except (OSError, ValueError) as exc:
        raise HTTPException(422, "Invalid folder or bundle destination") from exc
    with _guard:
        old = _get(data.request_id)
        if old is not None:
            return _prior(old[1], fingerprint, safe_path)
        if _active:
            raise HTTPException(429, "Another folder operation is active")
        now = time.time()
        row = {"id": data.request_id, "action": data.action, "fingerprint": fingerprint,
               "state": "queued", "phase_bytes": 0, "source_name": source.name,
               "created_at": now, "updated_at": now, "result": None, "error": None}
        if data.action=="prepare":
            row["prepared_bundle_path"]=str(target)
        try:
            revision, retained, created = _reserve(row)
        except Exception as exc:
            raise HTTPException(503, "Folder receipt storage unavailable; nothing started") from exc
        if not created:
            return _prior(retained, fingerprint, safe_path)
        event = threading.Event()
        _active[data.request_id] = event
    try:
        _worker.submit(_run, row, revision, source, parent, target,
                       bundle._signature(source_info), bundle._identity(parent_info), safe_path, event)
    except Exception as exc:
        with _guard:
            _active.pop(data.request_id, None)
        raise HTTPException(503, "Folder worker unavailable; receipt retained") from exc
    return status(data.request_id, safe_path)


def _run(row, revision, source, parent, target, source_signature, parent_identity, safe_path, event):
    last = -1.0
    def persist(**changes):
        nonlocal revision
        candidate=dict(row,**changes,updated_at=time.time())
        revision = _update(candidate, revision)
        row.update(candidate)
    def progress(phase, amount):
        nonlocal last
        now = time.monotonic()
        if phase != row["state"] or now-last >= 0.5:
            persist(state=phase, phase_bytes=amount)
            last = now
    result = None
    try:
        bundle._checkpoint(event)
        if (safe_path(str(source)) != source or safe_path(str(parent)) != parent or
            bundle._signature(bundle._safe_info(source, row["action"]=="prepare")) != source_signature or
            bundle._identity(bundle._safe_info(parent, True)) != parent_identity):
            raise bundle.FolderError("Original source or destination changed before execution")
        if row["action"] == "prepare":
            persist(state="packing")
            result = bundle.prepare(source,target,safe_path,event,progress,
                publication_intent=lambda proof:persist(state="verifying",publication_intent=proof))
        else:
            persist(state="verifying")
            result = bundle.restore(source, parent, safe_path, event, progress)
        persist(state="completed", phase_bytes=result["bytes"],result=result,error=None,publication_intent=None)
    except Exception as exc:
        try:
            if result is not None:
                # The output already passed readback. A lost journal write is
                # not an operation failure or cancellation. The revision guard
                # preserves a completion that actually committed before loss.
                persist(state="outcome_unknown", phase_bytes=result["bytes"],
                        error="Final folder receipt unconfirmed. Inspect the selected destination. No operation was replayed.")
            elif isinstance(exc, InterruptedError):
                persist(state="cancelled",publication_intent=None,
                        error="Cancelled. Inspect any newly created destination; no automatic deletion or replay.")
            elif row.get("publication_intent") is not None:
                persist(state="outcome_unknown",error="Folder publication not confirmed; check its original receipt. No operation was replayed.")
            else:
                persist(state="failed",error="Folder operation refused or incomplete. Inspect the selected destination; original data is retained.")
        except Exception:
            pass
    finally:
        with _guard:
            _active.pop(row["id"], None)
