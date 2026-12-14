"""Crash-safe deterministic native session receipts and replay protection.

The journal never persists input text, screenshots, filenames, authorization
headers or freeform UI observations. Following a worker restart, an in-flight
command is flagged OUTCOME_UNKNOWN; mutating operations are NEVER replayed.
"""
from __future__ import annotations

import json
import hashlib
import hmac
import os
import re
import sqlite3
import threading
import time
import uuid
from pathlib import Path

_GUARD = threading.RLock()
_EPOCH = uuid.uuid4().hex
_SAFE = re.compile(r"^[A-Za-z0-9][A-Za-z0-9_.:-]{7,99}$")
_TERMINAL = {"completed", "cancelled", "failed", "timed_out", "outcome_unknown"}


def _db_path() -> Path:
    default = Path(os.getenv("LOCALAPPDATA", str(Path.home()))) / "AsterionControl" / "diagnostics"
    path = Path(os.getenv("ASTERION_DIAGNOSTIC_ROOT", str(default)))
    path.mkdir(parents=True, exist_ok=True)
    return path / "sessions.sqlite3"


def _connection():
    db = sqlite3.connect(str(_db_path()), timeout=5, isolation_level=None)
    db.execute("PRAGMA journal_mode=WAL")
    db.execute("PRAGMA busy_timeout=5000")
    db.execute("PRAGMA synchronous=FULL")
    db.execute("""CREATE TABLE IF NOT EXISTS sessions(
        id TEXT PRIMARY KEY,
        client_request_id TEXT UNIQUE,
        worker_epoch TEXT NOT NULL,
        device TEXT NOT NULL,
        state TEXT NOT NULL,
        steps_total INTEGER NOT NULL,
        current_step INTEGER NOT NULL,
        completed_steps INTEGER NOT NULL,
        failed_steps INTEGER NOT NULL,
        created_at_ms INTEGER NOT NULL,
        updated_at_ms INTEGER NOT NULL,
        elapsed_ms REAL,
        failure_class TEXT NOT NULL DEFAULT ''
    )""")
    db.execute("CREATE INDEX IF NOT EXISTS idx_session_recent ON sessions(updated_at_ms)")
    db.execute("""CREATE TABLE IF NOT EXISTS session_request_bindings(
        session_id TEXT PRIMARY KEY NOT NULL,
        plan_mac TEXT NOT NULL,
        FOREIGN KEY(session_id) REFERENCES sessions(id)
    )""")
    db.execute("""CREATE TABLE IF NOT EXISTS session_partner_operations(
        session_id TEXT NOT NULL,step_index INTEGER NOT NULL,
        package TEXT NOT NULL,request_id TEXT NOT NULL,state TEXT NOT NULL,
        updated_at_ms INTEGER NOT NULL,PRIMARY KEY(session_id,step_index),
        FOREIGN KEY(session_id) REFERENCES sessions(id)
    )""")
    db.execute("""CREATE TABLE IF NOT EXISTS session_partner_pairings(
        session_id TEXT NOT NULL,step_index INTEGER NOT NULL,pairing_digest TEXT NOT NULL,
        PRIMARY KEY(session_id,step_index)
    )""")
    db.execute("""CREATE TABLE IF NOT EXISTS session_input_receipts(
        session_id TEXT NOT NULL,step_index INTEGER NOT NULL,
        device TEXT NOT NULL,postcondition_step INTEGER,state TEXT NOT NULL,
        updated_at_ms INTEGER NOT NULL,PRIMARY KEY(session_id,step_index),
        FOREIGN KEY(session_id) REFERENCES sessions(id)
    )""")
    db.execute("""CREATE TABLE IF NOT EXISTS session_input_pairings(
        session_id TEXT NOT NULL,step_index INTEGER NOT NULL,pairing_key TEXT NOT NULL,
        PRIMARY KEY(session_id,step_index))""")
    db.execute("CREATE INDEX IF NOT EXISTS idx_input_effect ON session_input_receipts(state,updated_at_ms)")
    return db


def _public(row: sqlite3.Row) -> dict:
    state = row["state"]
    if state not in _TERMINAL and row["worker_epoch"] != _EPOCH:
        state = "outcome_unknown"
    return {
        "id": row["id"],
        "client_request_id": row["client_request_id"],
        "device": row["device"],
        "state": state,
        "steps_total": row["steps_total"],
        "current_step": row["current_step"],
        "completed_steps": row["completed_steps"],
        "failed_steps": row["failed_steps"],
        "created_at_ms": row["created_at_ms"],
        "updated_at_ms": row["updated_at_ms"],
        "elapsed_ms": row["elapsed_ms"],
        "failure_class": row["failure_class"],
        "source": "durable_worker_receipt",
        "inputs_persisted": False,
        "replay_allowed": False,
    }


def _row(db, clause, key):
    db.row_factory = sqlite3.Row
    value = db.execute("SELECT * FROM sessions WHERE "+clause, (key,)).fetchone()
    return _public(value) if value else None


class SessionIdentityConflict(ValueError):
    pass


def _check_binding(db,row,plan_mac):
    if row is None:return
    retained=db.execute("SELECT plan_mac FROM session_request_bindings WHERE session_id=?",
                        (row["id"],)).fetchone()
    if plan_mac is None and retained is None:return
    if plan_mac is None or retained is None or not hmac.compare_digest(retained[0],plan_mac):
        raise SessionIdentityConflict("Request ID belongs to an unverified or different session plan; consult its original receipt")


def reserve(ident: str, device: str, steps_total: int, request_id: str | None = None, *, plan_mac: str | None = None) -> tuple[dict, bool]:
    """Atomically reserve a unique request, returning prior receipt on replay."""
    if not _SAFE.fullmatch(ident):
        raise ValueError("Invalid internal session ID")
    if request_id is not None and not _SAFE.fullmatch(request_id):
        raise ValueError("Invalid caller idempotency key")
    if plan_mac is not None and (request_id is None or not re.fullmatch(r"[a-f0-9]{64}",plan_mac)):
        raise ValueError("Invalid session request binding")
    if device not in {"phone", "pc", "mixed"} or not 1 <= steps_total <= 80:
        raise ValueError("Invalid requested session")
    now = time.time_ns() // 1_000_000
    with _GUARD:
        db = _connection()
        try:
            db.execute("BEGIN IMMEDIATE")
            if request_id:
                old = _row(db, "client_request_id=?", request_id)
                if old:
                    _check_binding(db,old,plan_mac)
                    db.execute("COMMIT")
                    return old, True
            db.execute("""INSERT INTO sessions(id,client_request_id,worker_epoch,device,state,
                steps_total,current_step,completed_steps,failed_steps,created_at_ms,updated_at_ms)
                VALUES(?,?,?,?,?,?,?,?,?,?,?)""",
                (ident,request_id,_EPOCH,device,"queued",steps_total,0,0,0,now,now))
            if plan_mac is not None:
                db.execute("INSERT INTO session_request_bindings(session_id,plan_mac) VALUES(?,?)",(ident,plan_mac))
            result = _row(db, "id=?", ident)
            db.execute("COMMIT")
            return result, False
        except BaseException:
            db.execute("ROLLBACK")
            raise
        finally:
            db.close()


def progress(ident: str, *, state: str, current_step: int = 0,
             completed_steps: int = 0, failed_steps: int = 0,
             elapsed_ms: float | None = None, failure_class: str = "") -> dict:
    if state not in {"queued","running","cancelling",*_TERMINAL}:
        raise ValueError("Unsupported session state")
    if not _SAFE.fullmatch(ident):
        raise ValueError("Invalid session ID")
    if not re.fullmatch(r"[A-Za-z0-9_]{0,64}", failure_class):
        failure_class = "RedactedFailure"
    with _GUARD:
        db = _connection()
        try:
            now=time.time_ns() // 1_000_000
            db.execute("""UPDATE sessions SET state=?,current_step=?,completed_steps=?,
                failed_steps=?,elapsed_ms=?,failure_class=?,updated_at_ms=?
                WHERE id=? AND worker_epoch=?
                AND state NOT IN ('completed','cancelled','failed','timed_out','outcome_unknown')
                AND current_step<=?
                AND NOT (state='cancelling' AND ? IN ('queued','running','completed'))""",
                (state,current_step,completed_steps,failed_steps,elapsed_ms,failure_class,
                 now,ident,_EPOCH,current_step,state))
            result = _row(db, "id=?", ident)
            if result is None:
                raise KeyError(ident)
            return result
        finally:
            db.close()


def record_partner_reference(ident,index,package,operation_id,state,*,pairing_digest=None):
    admitted={"reserved","accepted","queued","running","in_progress","paused","ready",
              "cancel_requested","completed","failed","rejected","cancelled","outcome_unknown","not_dispatched"}
    if (not _SAFE.fullmatch(ident) or type(index) is not int or not 0<=index<80 or
        not isinstance(package,str) or len(package)>180 or
        not re.fullmatch(r"[A-Za-z][A-Za-z0-9_]*(?:\.[A-Za-z][A-Za-z0-9_]*){1,12}",package) or
        operation_id!="ctl-"+ident+"-"+str(index+1) or state not in admitted):
        raise ValueError("Invalid signed workflow operation reference")
    if state=="reserved" and (not isinstance(pairing_digest,str) or not re.fullmatch(r"[a-f0-9]{64}",pairing_digest)):
        raise ValueError("Original phone pairing commitment required")
    with _GUARD:
        db=_connection()
        try:
            db.execute("BEGIN IMMEDIATE")
            existing=db.execute("SELECT package,request_id,state FROM session_partner_operations WHERE session_id=? AND step_index=?",
                                (ident,index)).fetchone()
            now=time.time_ns()//1000000
            retained=state
            if state=="reserved":
                # Never reacquire a previously published claim from another
                # worker epoch or a repeated native callback.
                if existing or not db.execute("SELECT 1 FROM sessions WHERE id=? AND worker_epoch=? AND state='running'",
                                               (ident,_EPOCH)).fetchone():
                    raise ValueError("Partner operation already reserved or session no longer running")
                db.execute("INSERT INTO session_partner_operations VALUES(?,?,?,?,?,?)",
                           (ident,index,package,operation_id,state,now))
                db.execute("INSERT INTO session_partner_pairings VALUES(?,?,?)",(ident,index,pairing_digest))
            else:
                if not existing or existing[:2]!=(package,operation_id):
                    raise ValueError("Original partner operation does not match")
                if existing[2] in ("completed","failed","rejected","cancelled","not_dispatched"):
                    retained=existing[2]
                elif existing[2]!=state:
                    db.execute("UPDATE session_partner_operations SET state=?,updated_at_ms=? WHERE session_id=? AND step_index=?",
                               (state,now,ident,index))
            db.commit()
            return retained
        except BaseException:
            db.rollback()
            raise
        finally:db.close()


def partner_references(ident):
    if not _SAFE.fullmatch(ident):return []
    with _GUARD:
        db=_connection()
        try:
            db.row_factory=sqlite3.Row
            return [dict(row) for row in db.execute("""SELECT step_index,package,request_id,state,updated_at_ms
                FROM session_partner_operations WHERE session_id=? ORDER BY step_index""",(ident,))]
        finally:db.close()


def partner_reference_authority(ident,index):
    if (not _SAFE.fullmatch(ident) or type(index) is not int or not 0<=index<80):return None
    with _GUARD:
        db=_connection()
        try:
            db.row_factory=sqlite3.Row
            row=db.execute("""SELECT a.package,a.request_id,a.state,b.pairing_digest
                FROM session_partner_operations a LEFT JOIN session_partner_pairings b
                USING(session_id,step_index) WHERE a.session_id=? AND a.step_index=?""",(ident,index)).fetchone()
            return dict(row) if row is not None else None
        finally:db.close()


def get(ident: str) -> dict | None:
    if not _SAFE.fullmatch(ident):
        return None
    with _GUARD:
        db=_connection()
        try:
            return _row(db,"id=?",ident)
        finally:
            db.close()


def recent(limit: int = 30) -> list[dict]:
    if not 1 <= limit <= 100:
        raise ValueError("Invalid receipt count")
    with _GUARD:
        db=_connection()
        try:
            db.row_factory=sqlite3.Row
            rows=db.execute("SELECT * FROM sessions ORDER BY updated_at_ms DESC LIMIT ?",(limit,))
            return [_public(row) for row in rows]
        finally:
            db.close()


def reserve_if_new(request_id: str | None, *, plan_mac: str | None = None) -> dict | None:
    if not request_id:
        return None
    if not _SAFE.fullmatch(request_id):
        raise ValueError("Invalid idempotency key")
    with _GUARD:
        db=_connection()
        try:
            row=_row(db,"client_request_id=?",request_id)
            if plan_mac is not None:_check_binding(db,row,plan_mac)
            return row
        finally:
            db.close()


# Transfer receipts share the existing private diagnostics database, not a new
# relay or source-file cache. Only transfer metadata is stored, never absolute
# source paths, payload bytes, tokens, pairing information or exception details.
def _transfer_table(db):
    db.execute("""CREATE TABLE IF NOT EXISTS transfer_receipts(
        id TEXT PRIMARY KEY, worker_epoch TEXT NOT NULL, receipt TEXT NOT NULL)""")
    db.execute("""CREATE TABLE IF NOT EXISTS transfer_capability_index(
        pairing_key TEXT NOT NULL,direction TEXT NOT NULL,id TEXT NOT NULL,observed REAL NOT NULL,
        PRIMARY KEY(pairing_key,direction))""")

def transfer_capabilities(pairing_key):
    if not isinstance(pairing_key,str) or not re.fullmatch(r"[a-f0-9]{64}",pairing_key):return []
    with _GUARD:
        db=_connection()
        try:
            _transfer_table(db)
            rows=db.execute("""SELECT r.receipt FROM transfer_capability_index i
                JOIN transfer_receipts r ON r.id=i.id WHERE i.pairing_key=?""",(pairing_key,)).fetchall()
            return [value for row in rows if isinstance(value:=json.loads(row[0]),dict)
                    and value.get("pairing_key")==pairing_key]
        finally:db.close()


def save_transfer_receipt(row: dict) -> dict:
    ident=row.get("id","")
    if not _SAFE.fullmatch(ident):
        raise ValueError("Invalid transfer receipt identity")
    fields=("id","state","pc_name","android_name","bytes_sent","size",
            "created_at","updated_at","result","error","transport","recovered_bytes",
            "phone_transfer_id","sha256","direction","export_id","destination_key","destination_parent_key","pairing_key",
            "publication_pending","staging_file_key","prefix_sha256","source_key","transfer_protocol","prepared_bundle_sha256",
            "cancellation_requested","stop_requested","stop_requested_at","remote_cancel_dispatched",
            "publication_admitted","reconcile_only","batch_parent_id",
            "expected_export_name","expected_export_size","expected_export_sha256")
    record={k:row[k] for k in fields if k in row}
    if record.get("error"):
        record["error"]="Transfer requires status review"
    encoded=json.dumps(record,ensure_ascii=False,separators=(",",":"))
    if len(encoded)>16384:
        raise ValueError("Transfer receipt exceeds metadata budget")
    with _GUARD:
        db=_connection()
        try:
            _transfer_table(db)
            _transfer_batch_table(db)
            db.execute("BEGIN IMMEDIATE")
            try:
                if db.execute("SELECT 1 FROM transfer_batches WHERE id=?",(ident,)).fetchone():
                    raise ValueError("Identity belongs to a transfer batch")
                prior=db.execute("SELECT receipt FROM transfer_receipts WHERE id=?",(ident,)).fetchone()
                if prior:
                    previous=json.loads(prior[0])
                    # Preserve the admitted source and peer identity across
                    # every update; neither a restart nor a stale caller may
                    # silently replace the authorized source or phone.
                    for field in ("direction","source_key","pairing_key","destination_key","destination_parent_key","export_id",
                                  "phone_transfer_id","sha256","transfer_protocol","staging_file_key","prepared_bundle_sha256",
                                  "expected_export_name","expected_export_size","expected_export_sha256","batch_parent_id"):
                        if field in previous and previous[field]!=record.get(field):
                            raise ValueError("Transfer receipt identity changed")
                    # Stop is a durable, irreversible withdrawal of mutation authority.
                    # A late worker/status observation may prove publication, but
                    # cannot remove the stop or create new resume authority.
                    for field in ("stop_requested","remote_cancel_dispatched"):
                        if previous.get(field) is True:record[field]=True
                    if previous.get("stop_requested_at") is not None:
                        record["stop_requested_at"]=previous["stop_requested_at"]
                    if previous.get("publication_admitted") is True:record["publication_admitted"]=True
                    # An earlier status read may arrive after a later terminal
                    # observation. Never downgrade verified terminal evidence.
                    if previous["state"] in ("completed","failed","cancelled") or (
                        record.get("bytes_sent",0)<previous.get("bytes_sent",0)):
                        db.execute("COMMIT")
                        return previous
                    if ("prefix_sha256" in previous and
                        (not record.get("prefix_sha256") or
                         (record.get("bytes_sent",0)==previous.get("bytes_sent",0) and
                          record["prefix_sha256"]!=previous["prefix_sha256"]))):
                        raise ValueError("Verified transfer prefix changed")
                parent_id=record.get("batch_parent_id")
                if parent_id is not None:
                    parent=db.execute("SELECT receipt FROM transfer_batches WHERE id=?",(parent_id,)).fetchone()
                    if parent is None or not _batch_child_matches(json.loads(parent[0]),record):
                        raise ValueError("Transfer does not match the admitted batch child")
                    stopped=db.execute("SELECT requested FROM transfer_batch_stops WHERE id=?",(parent_id,)).fetchone()
                    if stopped:
                        if not prior:raise BatchStopConflict("Batch Stop retained; no child admitted")
                        record["stop_requested"]=True
                        record.setdefault("stop_requested_at",stopped[0])
                encoded=json.dumps(record,ensure_ascii=False,separators=(",",":"),allow_nan=False)
                if len(encoded.encode("utf-8"))>16384:raise ValueError("Transfer receipt exceeds metadata budget")
                db.execute("INSERT INTO transfer_receipts VALUES(?,?,?) ON CONFLICT(id) DO UPDATE SET worker_epoch=excluded.worker_epoch,receipt=excluded.receipt",
                           (ident,_EPOCH,encoded))
                pairing=record.get("pairing_key")
                direction=record.get("direction")
                stamp=record.get("updated_at")
                if (record.get("state")=="completed" and isinstance(pairing,str)
                        and re.fullmatch(r"[a-f0-9]{64}",pairing)
                        and direction in ("pc_to_phone","phone_to_pc")
                        and type(stamp) in (float,int) and stamp>0):
                    db.execute("""INSERT INTO transfer_capability_index VALUES(?,?,?,?)
                        ON CONFLICT(pairing_key,direction) DO UPDATE SET id=excluded.id,observed=excluded.observed
                        WHERE excluded.observed>=transfer_capability_index.observed""",(pairing,direction,ident,stamp))
                db.execute("COMMIT")
                return record
            except BaseException:
                db.execute("ROLLBACK")
                raise
        finally:db.close()

def get_transfer_receipt(ident: str) -> dict | None:
    if not isinstance(ident,str) or not _SAFE.fullmatch(ident):
        return None
    with _GUARD:
        db=_connection()
        try:
            _transfer_table(db)
            row=db.execute("SELECT worker_epoch,receipt FROM transfer_receipts WHERE id=?",(ident,)).fetchone()
        finally:db.close()
    if not row:return None
    receipt=json.loads(row[1])
    if receipt["state"] not in _TERMINAL:
        receipt.update(state="outcome_unknown",error="Worker outcome not retained; recheck Android receipt")
    return dict(receipt,worker_active=False,source="durable_transfer_receipt")


def _transfer_batch_table(db):
    db.execute("""CREATE TABLE IF NOT EXISTS transfer_batches(
        id TEXT PRIMARY KEY, worker_epoch TEXT NOT NULL, revision INTEGER NOT NULL,
        receipt TEXT NOT NULL)""")


def _batch_payload(record):
    if not isinstance(record,dict) or not re.fullmatch(r"[a-f0-9]{32}",str(record.get("id",""))):
        raise ValueError("Invalid transfer batch identity")
    encoded=json.dumps(record,ensure_ascii=False,separators=(",",":"),allow_nan=False)
    if len(encoded.encode("utf-8"))>128*1024:
        raise ValueError("Batch receipt exceeds metadata budget")
    return encoded


    db.execute("""CREATE TABLE IF NOT EXISTS transfer_batch_stops(
        id TEXT PRIMARY KEY, requested REAL NOT NULL)""")


class BatchStopConflict(ValueError):
    """The retained parent withdrawal prohibits new child admission."""


def _batch_child_matches(parent,child):
    if (parent.get("pairing_key")!=child.get("pairing_key")
            or parent.get("direction")!=child.get("direction")
            or child.get("batch_parent_id",parent.get("id"))!=parent.get("id")):
        return False
    matches=[m for m in parent.get("children",[]) if m.get("id")==child.get("id")]
    if len(matches)!=1:return False
    member=matches[0]
    if parent["direction"]=="pc_to_phone":
        return (member.get("source_key") is not None and member["source_key"]==child.get("source_key")
                and member.get("name")==child.get("android_name")
                and member.get("size")==child.get("size"))
    return (parent["direction"]=="phone_to_pc"
            and all(member.get(k) is not None and member[k]==child.get(k)
                    for k in ("destination_key","destination_parent_key","export_id"))
            and member.get("name")==child.get("pc_name")
            and member.get("size")==child.get("expected_export_size")
            and member.get("expected_sha256")==child.get("expected_export_sha256"))


def request_transfer_batch_stop(ident):
    """Commit a one-way parent fence and matching child withdrawals atomically.

    The worker revision is independent of the withdrawal, so it can still
    record a terminal outcome. No transport call occurs inside this transaction.
    """
    with _GUARD:
        db=_connection()
        try:
            _transfer_table(db);_transfer_batch_table(db)
            db.execute("BEGIN IMMEDIATE")
            try:
                row=db.execute("SELECT receipt FROM transfer_batches WHERE id=?",(ident,)).fetchone()
                if not row:
                    db.execute("COMMIT");return None
                parent=json.loads(row[0])
                if parent.get("state") in ("completed","failed","cancelled"):
                    db.execute("COMMIT");return {"accepted":False,"children":[]}
                now=time.time()
                db.execute("INSERT OR IGNORE INTO transfer_batch_stops VALUES(?,?)",(ident,now))
                requested=db.execute("SELECT requested FROM transfer_batch_stops WHERE id=?",(ident,)).fetchone()[0]
                children=[]
                for member in parent["children"]:
                    child_id=member["id"]
                    saved=db.execute("SELECT receipt FROM transfer_receipts WHERE id=?",(child_id,)).fetchone()
                    if not saved:continue
                    child=json.loads(saved[0])
                    if not _batch_child_matches(parent,child) or child.get("state") in ("completed","failed","cancelled"):
                        continue
                    child["stop_requested"]=True
                    child.setdefault("stop_requested_at",requested)
                    db.execute("UPDATE transfer_receipts SET receipt=? WHERE id=?",
                               (json.dumps(child,ensure_ascii=False,separators=(",",":"),allow_nan=False),child_id))
                    children.append(child_id)
                db.execute("COMMIT")
                return {"accepted":True,"children":children}
            except BaseException:
                db.execute("ROLLBACK");raise
        finally:db.close()


def read_transfer_batch(ident):
    if not isinstance(ident,str) or not re.fullmatch(r"[a-f0-9]{32}",ident):
        return None
    with _GUARD:
        db=_connection()
        try:
            _transfer_batch_table(db)
            row=db.execute("SELECT b.revision,b.receipt,s.requested FROM transfer_batches b LEFT JOIN transfer_batch_stops s ON b.id=s.id WHERE b.id=?",(ident,)).fetchone()
            if not row:return None
            receipt=json.loads(row[1])
            if row[2] is not None:
                receipt.update(stop_requested=True,stop_requested_at=row[2])
            return row[0],receipt
        finally:db.close()


def reserve_transfer_batch(record):
    """Atomic namespace reservation; no existing receipt is rewritten."""
    encoded=_batch_payload(record)
    ident=record["id"]
    with _GUARD:
        db=_connection()
        try:
            _transfer_table(db);_transfer_batch_table(db)
            db.execute("BEGIN IMMEDIATE")
            try:
                if db.execute("SELECT 1 FROM transfer_receipts WHERE id=?",(ident,)).fetchone():
                    raise ValueError("Identity belongs to a single-file transfer")
                old=db.execute("SELECT revision,receipt FROM transfer_batches WHERE id=?",(ident,)).fetchone()
                if old:
                    db.execute("COMMIT")
                    return old[0],json.loads(old[1]),False
                db.execute("INSERT INTO transfer_batches VALUES(?,?,?,?)",(ident,_EPOCH,0,encoded))
                db.execute("COMMIT")
                return 0,record,True
            except BaseException:
                db.execute("ROLLBACK");raise
        finally:db.close()


def update_transfer_batch(record,revision):
    """Only the reserving worker and exact prior revision may advance a batch."""
    encoded=_batch_payload(record)
    with _GUARD:
        db=_connection()
        try:
            _transfer_batch_table(db)
            cursor=db.execute("UPDATE transfer_batches SET receipt=?,revision=revision+1 "
                              "WHERE id=? AND worker_epoch=? AND revision=?",
                              (encoded,record["id"],_EPOCH,revision))
            if cursor.rowcount!=1:
                raise RuntimeError("Batch receipt ownership or revision changed")
            return revision+1
        finally:db.close()


def reserve_input(ident,index,device,postcondition_step=None):
    """Commit the exact input reservation before crossing native dispatch.

    An in-flight reservation can never be acquired twice. No text, coordinates,
    application name, screenshot or token is persisted.
    """
    if (not _SAFE.fullmatch(ident) or type(index) is not int or not 0<=index<80 or
        device not in ("phone","pc") or (postcondition_step is not None and
        (type(postcondition_step) is not int or not index<postcondition_step<80 or device!="phone"))):
        raise ValueError("Invalid input reservation")
    with _GUARD:
        db=_connection()
        try:
            db.execute("BEGIN IMMEDIATE")
            session=db.execute("SELECT steps_total,current_step,device FROM sessions WHERE id=? AND worker_epoch=? AND state='running'",
                               (ident,_EPOCH)).fetchone()
            if (session is None or index>=session[0] or index!=session[1] or
                session[2] not in (device,"mixed") or
                postcondition_step is not None and postcondition_step>=session[0]):
                raise ValueError("Input reservation has no active session authority")
            if db.execute("SELECT 1 FROM session_input_receipts WHERE session_id=? AND step_index=?",(ident,index)).fetchone():
                raise ValueError("Input already reserved; inspect original outcome")
            db.execute("INSERT INTO session_input_receipts VALUES(?,?,?,?,?,?)",
                       (ident,index,device,postcondition_step,"dispatching",time.time_ns()//1000000))
            if device=="phone" and postcondition_step is not None:
                try:
                    from . import phone_bridge
                    paired=phone_bridge.load()
                    if paired and isinstance(paired.get("token"),str):
                        pairing=hashlib.sha256(paired["token"].encode()).hexdigest()
                        db.execute("INSERT INTO session_input_pairings VALUES(?,?,?)",(ident,index,pairing))
                except (OSError,ValueError,KeyError):pass
            db.commit()
        except BaseException:
            db.rollback()
            raise
        finally:db.close()


def record_input_outcome(ident,index,state):
    """Record actual dispatch acknowledgement, known refusal, or uncertainty.

    not_dispatched is supplied only before calling the input transport.
    An exception from that transport is never proof of refusal.
    """
    if state not in ("acknowledged","outcome_unknown","not_dispatched") or not _SAFE.fullmatch(ident) or type(index) is not int or not 0<=index<80:
        raise ValueError("Invalid input outcome")
    with _GUARD:
        db=_connection()
        try:
            row=db.execute("""UPDATE session_input_receipts SET state=?,updated_at_ms=?
                WHERE session_id=? AND step_index=? AND state='dispatching'
                AND EXISTS (SELECT 1 FROM sessions WHERE id=? AND worker_epoch=?)""",
                (state,time.time_ns()//1000000,ident,index,ident,_EPOCH))
            if row.rowcount!=1:
                raise ValueError("Input reservation changed; no new dispatch permitted")
        finally:db.close()


def verify_input_postcondition(ident,assertion_index):
    """A successful exact assertion advances only its pinned acknowledged input."""
    if not _SAFE.fullmatch(ident) or type(assertion_index) is not int or not 0<=assertion_index<80:
        raise ValueError("Invalid postcondition step")
    with _GUARD:
        db=_connection()
        try:
            return db.execute("""UPDATE session_input_receipts SET state='verified',updated_at_ms=?
                WHERE session_id=? AND postcondition_step=? AND state='acknowledged'
                AND EXISTS (SELECT 1 FROM sessions WHERE id=? AND worker_epoch=?
                    AND state IN ('running','cancelling') AND current_step=?)""",
                (time.time_ns()//1000000,ident,assertion_index,ident,_EPOCH,assertion_index)).rowcount
        finally:db.close()


def last_paired_input_effect(pairing_key):
    if not isinstance(pairing_key,str) or not re.fullmatch(r"[a-f0-9]{64}",pairing_key):return None
    with _GUARD:
        db=_connection()
        try:
            value=db.execute("""SELECT MAX(r.updated_at_ms) FROM session_input_receipts r
                JOIN session_input_pairings p ON r.session_id=p.session_id AND r.step_index=p.step_index
                JOIN sessions s ON s.id=r.session_id
                WHERE p.pairing_key=? AND r.state='verified' AND s.worker_epoch=?""",(pairing_key,_EPOCH)).fetchone()
            return value[0] if value else None
        finally:db.close()


def input_references(ident):
    if not _SAFE.fullmatch(ident):return []
    with _GUARD:
        db=_connection()
        try:
            db.row_factory=sqlite3.Row
            rows=db.execute("""SELECT a.step_index,a.device,a.postcondition_step,
                CASE WHEN a.state='dispatching' AND (s.worker_epoch!=? OR s.state IN
                ('completed','cancelled','failed','timed_out','outcome_unknown'))
                THEN 'outcome_unknown' ELSE a.state END AS state,a.updated_at_ms
                FROM session_input_receipts a JOIN sessions s ON s.id=a.session_id
                WHERE a.session_id=? ORDER BY a.step_index""",(_EPOCH,ident))
            return [dict(row) for row in rows]
        finally:db.close()
