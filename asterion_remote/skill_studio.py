"""Asterion Skill Studio: signed-by-content skill library using existing Control steps.

A skill is a validated *deterministic* workflow. An owner-approved skill can be
executed via the existing session engine; no arbitrary shell/Python eval, no
automatic activation of model-generated commands, no fake tool invocations.
"""
from __future__ import annotations

import hashlib
import json
import os
import re
import shutil
import sqlite3
import threading
import time
import uuid
from pathlib import Path

from pydantic import ValidationError

from .interaction_sessions import SessionRequest

_LOCK=threading.RLock()
_ID=re.compile(r"^[a-z][a-z0-9_:-]{3,71}$")
_SHA=re.compile(r"^[0-9a-f]{64}$")
_LIMIT=100


def _db():
    root=Path(os.getenv("ASTERION_SKILL_STUDIO_ROOT",str(
        Path(os.getenv("LOCALAPPDATA",str(Path.home())))/
        "AsterionControl"/"skill-studio")))
    root.mkdir(parents=True,exist_ok=True)
    db=sqlite3.connect(str(root/"skills.sqlite3"),timeout=5,isolation_level=None)
    db.execute("PRAGMA journal_mode=WAL")
    db.execute("PRAGMA busy_timeout=5000")
    db.execute("PRAGMA synchronous=FULL")
    db.execute("""CREATE TABLE IF NOT EXISTS skills(
      id TEXT PRIMARY KEY,version INTEGER NOT NULL,
      sha256 TEXT NOT NULL, definition TEXT NOT NULL,
      state TEXT NOT NULL,
      created_ms INTEGER NOT NULL,approved_ms INTEGER NOT NULL DEFAULT 0,
      executions INTEGER NOT NULL DEFAULT 0)""")
    db.execute("""CREATE TABLE IF NOT EXISTS skill_versions(
      id TEXT NOT NULL,version INTEGER NOT NULL,sha256 TEXT NOT NULL,
      definition TEXT NOT NULL,created_ms INTEGER NOT NULL,
      PRIMARY KEY(id,version))""")
    db.execute("""CREATE TABLE IF NOT EXISTS skill_runs(
      request_id TEXT PRIMARY KEY,skill_id TEXT NOT NULL,sha256 TEXT NOT NULL,
      version INTEGER NOT NULL,session_request_id TEXT NOT NULL UNIQUE,
      session_id TEXT,created_ms INTEGER NOT NULL,approval_ms INTEGER NOT NULL DEFAULT 0)""")
    if "approval_ms" not in {row[1] for row in db.execute("PRAGMA table_info(skill_runs)")}:
        try:db.execute("ALTER TABLE skill_runs ADD COLUMN approval_ms INTEGER NOT NULL DEFAULT 0")
        except sqlite3.OperationalError:
            if "approval_ms" not in {row[1] for row in db.execute("PRAGMA table_info(skill_runs)")}:raise
    db.row_factory=sqlite3.Row
    return db


def _canonical(doc:dict)->str:
    return json.dumps(doc,sort_keys=True,separators=(",",":"),ensure_ascii=True)


def _valid_id(skill_id:str):
    if not isinstance(skill_id,str) or not _ID.fullmatch(skill_id):
        raise ValueError("invalid_skill_identifier")


def create(skill_id:str, description:str, device:str,
           steps:list[dict],timeout_s:int=120,expected_version:int|None=None,
           stop_on_error:bool=True)->dict:
    _valid_id(skill_id)
    if not isinstance(description,str) or not 4<=len(description)<=180:
        raise ValueError("invalid_skill_description")
    if not isinstance(steps,list) or not 1<=len(steps)<=80:
        raise ValueError("invalid_skill_steps")
    try:
        req=SessionRequest(device=device,steps=steps,timeout_s=timeout_s,stop_on_error=stop_on_error)
    except ValidationError as exc:
        raise ValueError("invalid_native_workflow") from exc
    clean=req.model_dump(mode="json",exclude_none=True)
    # Skills may operate across both owner devices, but only previously
    # supported step types. Free-text inputs are stored locally, never exported
    # to a model registry or UI index.
    doc={"schema_version":1,"description":description,**clean}
    return _save_definition(skill_id,doc,expected_version)


def _service_definition_capacity()->int:
    # The service workflow is a declarative, exact-approved read program.
    # Admit its actual physical extent, not a fixed number of clauses or
    # operations. Reserve headroom for canonical copies and version storage.
    root=Path(os.getenv("ASTERION_SKILL_STUDIO_ROOT",str(Path(os.getenv("LOCALAPPDATA",str(Path.home())))/"AsterionControl"/"skill-studio")))
    root.mkdir(parents=True,exist_ok=True)
    disk=shutil.disk_usage(root).free
    memory=None
    try:memory=int(os.sysconf("SC_AVPHYS_PAGES"))*int(os.sysconf("SC_PAGE_SIZE"))
    except (AttributeError,ValueError,OSError):
        if os.name=="nt":
            try:
                import ctypes
                class Status(ctypes.Structure):
                    _fields_=[("length",ctypes.c_ulong),("load",ctypes.c_ulong),("total",ctypes.c_ulonglong),("available",ctypes.c_ulonglong),("page_total",ctypes.c_ulonglong),("page_available",ctypes.c_ulonglong),("virtual_total",ctypes.c_ulonglong),("virtual_available",ctypes.c_ulonglong),("extended_available",ctypes.c_ulonglong)]
                state=Status();state.length=ctypes.sizeof(state)
                if ctypes.windll.kernel32.GlobalMemoryStatusEx(ctypes.byref(state)):memory=int(state.available)
            except (AttributeError,OSError,ValueError):pass
    # Linux containers must respect their actual cgroup budget as well as
    # machine memory. Not all installations expose this metric.
    try:
        limit=Path("/sys/fs/cgroup/memory.max").read_text().strip();used=Path("/sys/fs/cgroup/memory.current").read_text().strip()
        if limit.isdigit() and used.isdigit():
            remaining=max(0,int(limit)-int(used));memory=remaining if memory is None else min(memory,remaining)
    except (OSError,ValueError):pass
    if memory is None:memory=32*1024*1024
    return max(0,min(disk//16,memory//32))

def _save_definition(skill_id:str,doc:dict,expected_version:int|None=None)->dict:
    _valid_id(skill_id)
    serialized=_canonical(doc)
    if len(serialized.encode("utf8"))>(_service_definition_capacity() if doc.get("kind")=="service-workflow" else 32_000):raise ValueError("skill_definition_exceeds_available_storage_or_memory")
    digest=hashlib.sha256(serialized.encode("utf8")).hexdigest()
    with _LOCK:
        db=_db()
        try:
            db.execute("BEGIN IMMEDIATE")
            old=db.execute("SELECT * FROM skills WHERE id=?",(skill_id,)).fetchone()
            if expected_version is not None and (old["version"] if old else 0)!=expected_version:
                raise ValueError("definition_changed_before_save")
            if old:
                db.execute("INSERT OR IGNORE INTO skill_versions VALUES(?,?,?,?,?)",
                           (skill_id,old["version"],old["sha256"],old["definition"],old["created_ms"]))
            ver=old["version"]+1 if old else 1
            db.execute("""INSERT INTO skills(id,version,sha256,definition,state,
              created_ms,approved_ms,executions) VALUES(?,?,?,?,?,?,0,0)
              ON CONFLICT(id) DO UPDATE SET version=excluded.version,
              sha256=excluded.sha256,definition=excluded.definition,
              state='draft',created_ms=excluded.created_ms,approved_ms=0""",
              (skill_id,ver,digest,serialized,"draft",time.time_ns()//1000000))
            db.execute("INSERT INTO skill_versions SELECT id,version,sha256,definition,created_ms FROM skills WHERE id=?",(skill_id,))
            db.commit()
        finally:db.close()
    return {"ok":True,"id":skill_id,"version":ver,
            "sha256":digest,"state":"draft","owner_approval_required":True}


def index(limit:int=40)->dict:
    if not 1<=limit<=_LIMIT:raise ValueError("invalid_limit")
    with _LOCK:
        db=_db()
        try:
            rows=db.execute("""SELECT id,version,sha256,state,created_ms,
                approved_ms,executions FROM skills ORDER BY created_ms DESC LIMIT ?""",
                (limit,)).fetchall()
            items=[dict(x) for x in rows]
        finally:db.close()
    return {"ok":True,"items":items}


def details(skill_id:str)->dict:
    _valid_id(skill_id)
    with _LOCK:
        db=_db()
        try:
            x=db.execute("SELECT * FROM skills WHERE id=?",(skill_id,)).fetchone()
            if not x:raise KeyError(skill_id)
            row=dict(x)
        finally:db.close()
    row["definition"]=json.loads(row["definition"])
    return {"ok":True,**row,"manual_execution_contract":"exact_version_approval_v1"}


def versions(skill_id:str)->dict:
    _valid_id(skill_id)
    with _LOCK:
        db=_db()
        try:
            current=db.execute("SELECT version FROM skills WHERE id=?",(skill_id,)).fetchone()
            if current is None:raise KeyError(skill_id)
            db.execute("INSERT OR IGNORE INTO skill_versions SELECT id,version,sha256,definition,created_ms FROM skills WHERE id=?",(skill_id,))
            rows=db.execute("SELECT version,sha256,created_ms FROM skill_versions WHERE id=? ORDER BY version DESC",(skill_id,)).fetchall()
            return {"ok":True,"id":skill_id,"current_version":current["version"],"versions":[dict(x) for x in rows]}
        finally:db.close()


def historical_definition(skill_id:str,version:int)->dict:
    """Return the exact stored historical definition for an owner review.

    This is a read, not rollback, approval, activation or execution. Return
    the original canonical bytes rather than reserializing the definition.
    """
    _valid_id(skill_id)
    if type(version) is not int or version<1:raise ValueError("invalid_skill_version")
    with _LOCK:
        db=_db()
        try:
            # Pin the current and historical rows to one SQLite snapshot.
            db.execute("BEGIN")
            current=db.execute("SELECT * FROM skills WHERE id=?",(skill_id,)).fetchone()
            if current is None:raise KeyError(skill_id)
            if hashlib.sha256(current["definition"].encode("utf8")).hexdigest()!=current["sha256"]:
                raise ValueError("current_definition_integrity_failed")
            prior=current if current["version"]==version else db.execute("SELECT * FROM skill_versions WHERE id=? AND version=?",(skill_id,version)).fetchone()
            if prior is None:raise KeyError(version)
            raw=prior["definition"]
            if hashlib.sha256(raw.encode("utf8")).hexdigest()!=prior["sha256"]:raise ValueError("historical_definition_integrity_failed")
            return {"ok":True,"id":skill_id,"version":version,"sha256":prior["sha256"],"created_ms":prior["created_ms"],
                    "definition_json":raw,"current_version":current["version"],"current_sha256":current["sha256"],
                    "review_contract":"exact_historical_definition_v1"}
        finally:db.close()


def rollback(skill_id:str,target_version:int,expected_current_sha256:str,*,
             expected_current_version:int|None=None,expected_target_sha256:str|None=None)->dict:
    """Copy an intact historical definition into a NEW unapproved draft."""
    _valid_id(skill_id)
    if not isinstance(target_version,int) or target_version<1 or not _SHA.fullmatch(expected_current_sha256):
        raise ValueError("invalid_rollback_request")
    # Existing owner clients may retain their original SHA-only contract.
    # The reviewed definition UI always supplies both exact version pins.
    if (expected_current_version is None)!=(expected_target_sha256 is None) or (expected_current_version is not None and
        (type(expected_current_version) is not int or expected_current_version<1 or not isinstance(expected_target_sha256,str) or not _SHA.fullmatch(expected_target_sha256))):
        raise ValueError("invalid_exact_rollback_review")
    with _LOCK:
        db=_db()
        try:
            db.execute("BEGIN IMMEDIATE")
            current=db.execute("SELECT * FROM skills WHERE id=?",(skill_id,)).fetchone()
            if current is None:raise KeyError(skill_id)
            if current["sha256"]!=expected_current_sha256 or (expected_current_version is not None and current["version"]!=expected_current_version):
                raise ValueError("current_definition_changed")
            if expected_current_version is not None and hashlib.sha256(current["definition"].encode("utf8")).hexdigest()!=current["sha256"]:
                raise ValueError("current_definition_integrity_failed")
            db.execute("INSERT OR IGNORE INTO skill_versions SELECT id,version,sha256,definition,created_ms FROM skills WHERE id=?",(skill_id,))
            prior=db.execute("SELECT * FROM skill_versions WHERE id=? AND version=?",(skill_id,target_version)).fetchone()
            if prior is None:raise KeyError(target_version)
            digest=hashlib.sha256(prior["definition"].encode("utf8")).hexdigest()
            if digest!=prior["sha256"]:raise ValueError("historical_definition_integrity_failed")
            if expected_target_sha256 is not None and digest!=expected_target_sha256:raise ValueError("historical_definition_changed")
            doc=json.loads(prior["definition"])
            if doc.get("schema_version")==2 and doc.get("kind")=="service-workflow":
                from .service_skills import _validate_workflow
                _validate_workflow(doc["workflow"])
            elif doc.get("schema_version")==3 and doc.get("kind")=="native-computation-capsule":
                from .native_computation_skills import _validate_definition
                _validate_definition(doc,db)
            else:
                SessionRequest(device=doc["device"],steps=doc["steps"],timeout_s=doc["timeout_s"],
                               stop_on_error=doc.get("stop_on_error",True))
            ver=current["version"]+1
            now=time.time_ns()//1000000
            db.execute("UPDATE skills SET version=?,sha256=?,definition=?,state='draft',created_ms=?,approved_ms=0 WHERE id=?",
                       (ver,digest,prior["definition"],now,skill_id))
            db.execute("INSERT INTO skill_versions VALUES(?,?,?,?,?)",(skill_id,ver,digest,prior["definition"],now))
            db.commit()
            return {"ok":True,"id":skill_id,"version":ver,"restored_from":target_version,
                    "sha256":digest,"state":"draft","owner_approval_required":True}
        finally:db.close()


def approve(skill_id:str,expected_sha256:str,*,expected_version:int|None=None)->dict:
    """Requires an owner-authorized authenticated Control operation."""
    _valid_id(skill_id)
    if not _SHA.fullmatch(expected_sha256):raise ValueError("invalid_sha256")
    if expected_version is not None and (type(expected_version) is not int or expected_version<1):raise ValueError("invalid_skill_version")
    with _LOCK:
        db=_db()
        try:
            db.execute("BEGIN IMMEDIATE")
            entry=db.execute("SELECT sha256,approved_ms,version,definition FROM skills WHERE id=?",
                             (skill_id,)).fetchone()
            if not entry:raise KeyError(skill_id)
            if entry["sha256"]!=expected_sha256 or (expected_version is not None and entry["version"]!=expected_version):
                raise ValueError("definition_changed_before_approval")
            if expected_version is not None and hashlib.sha256(entry["definition"].encode("utf8")).hexdigest()!=entry["sha256"]:
                raise ValueError("skill_definition_integrity_failed")
            db.execute("""UPDATE skills SET state='approved',approved_ms=?
              WHERE id=?""",(max(time.time_ns()//1000000,entry["approved_ms"]+1),skill_id))
            db.commit()
            return {"ok":True,"id":skill_id,"state":"approved","version":entry["version"],"sha256":expected_sha256}
        finally:db.close()


def revoke(skill_id:str)->dict:
    _valid_id(skill_id)
    with _LOCK:
        db=_db()
        try:
            updated=db.execute("UPDATE skills SET state='revoked' WHERE id=?",
                               (skill_id,))
            if updated.rowcount==0:raise KeyError(skill_id)
        finally:db.close()
    return {"ok":True,"id":skill_id,"state":"revoked"}


class WorkflowRunReceiptConflict(ValueError):
    """The skill admission and its native receipt disagree on identity."""


def _bound_session_receipt(row):
    from . import session_journal
    receipt=session_journal.reserve_if_new(row["session_request_id"])
    if receipt is not None and (receipt.get("client_request_id")!=row["session_request_id"] or
            row["session_id"] is not None and receipt.get("id")!=row["session_id"]):
        raise WorkflowRunReceiptConflict("workflow_session_identity_conflict")
    return receipt


def _run_receipt(row,*,strict=False):
    try:
        receipt=_bound_session_receipt(row)
    except WorkflowRunReceiptConflict:
        if strict:raise
        return {"id":None,"state":"outcome_unknown","source":"durable_skill_admission",
                "replay_allowed":False,"reason":"Native receipt conflicts with the original workflow admission"}
    if receipt is not None:
        return receipt
    return {"id":row["session_id"],"state":"outcome_unknown","source":"durable_skill_admission",
            "replay_allowed":False,"reason":"Session admission not established; review before starting a new run"}


def runs(skill_id:str,limit:int=40,request_id:str|None=None)->dict:
    _valid_id(skill_id)
    if not 1<=limit<=100:raise ValueError("invalid_limit")
    if request_id is not None and (not isinstance(request_id,str) or not re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9_.:-]{7,99}",request_id)):
        raise ValueError("invalid_request_id")
    with _LOCK:
        db=_db()
        try:
            if db.execute("SELECT 1 FROM skills WHERE id=?",(skill_id,)).fetchone() is None:raise KeyError(skill_id)
            if request_id is None:
                rows=db.execute("SELECT * FROM skill_runs WHERE skill_id=? ORDER BY created_ms DESC LIMIT ?",(skill_id,limit))
            else:
                # A retained admission must remain recoverable after later
                # occurrences have displaced it from the bounded history view.
                rows=db.execute("SELECT * FROM skill_runs WHERE skill_id=? AND request_id=?",(skill_id,request_id))
            records=[dict(row) for row in rows]
        finally:db.close()
        return {"ok":True,"id":skill_id,"items":[{"request_id":row["request_id"],"version":row["version"],
            "sha256":row["sha256"],"approval_ms":row["approval_ms"],"created_ms":row["created_ms"],
            "session":_run_receipt(row)} for row in records]}


def cancel_exact_run(skill_id:str,request_id:str,sha256:str,version:int,approval_ms:int,session_id:str)->dict:
    """Stop only the admitted run whose complete identity was reviewed."""
    _valid_id(skill_id)
    if (not re.fullmatch(r"phone-workflow-[a-f0-9]{32}",request_id) or not _SHA.fullmatch(sha256)
            or not re.fullmatch(r"[a-f0-9]{32}",session_id) or type(version) is not int or version<1
            or type(approval_ms) is not int or approval_ms<1):
        raise ValueError("invalid_workflow_stop_identity")
    with _LOCK:
        db=_db()
        try:
            row=db.execute("SELECT * FROM skill_runs WHERE skill_id=? AND request_id=?",(skill_id,request_id)).fetchone()
            if row is None:raise KeyError(request_id)
            if ((row["sha256"],row["version"],row["approval_ms"])!=(sha256,version,approval_ms) or
                    row["session_id"] is not None and row["session_id"]!=session_id):
                raise ValueError("workflow_stop_binding_changed")
            # Losing the skill-to-session link write doesn't erase a native
            # admission. Recover only by the unique internal key reserved
            # before launch, never by the client-supplied session ID alone.
            retained=_bound_session_receipt(row)
            if retained is None or retained.get("id")!=session_id:
                raise ValueError("workflow_session_identity_unverified")
        finally:db.close()
    # A workflow cannot inherit a different session ID; no current version
    # or current approval can redirect the already admitted cancellation.
    from .interaction_sessions import cancel
    result=cancel(session_id)
    return {"ok":True,"skill":skill_id,"request_id":request_id,"sha256":sha256,"version":version,
            "approval_ms":approval_ms,"session_id":session_id,"cancellation":result}


def execution_receipt(skill_id:str,expected_sha256:str,request_id:str,*,expected_version:int|None=None,
                      expected_approval_ms:int|None=None)->dict|None:
    """Read an existing admission only; never reserve or dispatch a new run."""
    _valid_id(skill_id)
    with _LOCK:
        db=_db()
        try:
            row=db.execute("SELECT * FROM skill_runs WHERE request_id=?",(request_id,)).fetchone()
            if row is None:return None
            if (row["skill_id"]!=skill_id or row["sha256"]!=expected_sha256 or
                    expected_version is not None and row["version"]!=expected_version or
                    expected_approval_ms is not None and row["approval_ms"]!=expected_approval_ms):
                raise WorkflowRunReceiptConflict("request_identity_conflict")
            return dict(_run_receipt(row,strict=True))
        finally:db.close()


def execute(skill_id:str,expected_sha256:str,request_id:str,*,expected_version:int|None=None,
            expected_approval_ms:int|None=None,expected_phone_pairing:dict|None=None,
            authority_expires_ms:int|None=None,occurrence_authority=None)->dict:
    """Reserve one exact approved version before submitting its native session.

    An uncertain admission is retained, not replayed. A repeated request for a
    different skill or definition must not inherit another operation's receipt.
    """
    _valid_id(skill_id)
    if not _SHA.fullmatch(expected_sha256):raise ValueError("invalid_sha256")
    if not isinstance(request_id,str) or not re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9_.:-]{7,99}",request_id):
        raise ValueError("invalid_request_id")
    if request_id.startswith("automation-") and (expected_version is None or expected_approval_ms is None or
            type(authority_expires_ms) is not int):
        raise PermissionError("reserved_automation_identity")
    from .interaction_sessions import start
    from . import session_journal
    with _LOCK:
        db=_db()
        try:
            prior=db.execute("SELECT * FROM skill_runs WHERE request_id=?",(request_id,)).fetchone()
            if prior:
                if (prior["skill_id"]!=skill_id or prior["sha256"]!=expected_sha256 or
                    expected_version is not None and prior["version"]!=expected_version or
                    expected_approval_ms is not None and prior["approval_ms"]!=expected_approval_ms):
                    raise ValueError("request_identity_conflict")
                return {"ok":True,"skill":skill_id,"sha256":expected_sha256,
                        "request_id":request_id,"approval_ms":prior["approval_ms"],
                        "version":prior["version"],"session":dict(_run_receipt(prior),reused=True),"reused":True,
                        "verification":"session_receipt_only"}
            entry=details(skill_id)
            if (entry["state"]!="approved" or entry["sha256"]!=expected_sha256 or
                (expected_version is not None and entry["version"]!=expected_version) or
                (expected_approval_ms is not None and entry["approved_ms"]!=expected_approval_ms)):
                raise PermissionError("skill_not_approved_or_changed")
            request=entry["definition"]
            if request.get("schema_version")!=1:raise PermissionError("use_exact_service_workflow_executor")
            if hashlib.sha256(_canonical(request).encode("utf8")).hexdigest()!=expected_sha256:
                raise PermissionError("skill_definition_integrity_failed")
            pinned_version,pinned_approval=entry["version"],entry["approved_ms"]

            def authorize_step():
                if authority_expires_ms is not None and time.time_ns()//1000000>=authority_expires_ms:
                    raise TimeoutError("WorkflowAuthorizationExpired")
                # Defer to the same authority as initial admission. A reapprove
                # of the same content is a different approval, not a renewal.
                current=details(skill_id)
                if (current["state"]!="approved" or current["version"]!=pinned_version or
                    current["sha256"]!=expected_sha256 or current["approved_ms"]!=pinned_approval):
                    raise PermissionError("WorkflowApprovalChanged")
                if request_id.startswith("automation-") and not callable(occurrence_authority):
                    raise PermissionError("WorkflowOccurrenceAuthorityRequired")
                if occurrence_authority is not None:occurrence_authority()
                if authority_expires_ms is not None and time.time_ns()//1000000>=authority_expires_ms:
                    raise TimeoutError("WorkflowAuthorizationExpired")

            authorize_step()
            internal="skill-"+uuid.uuid4().hex
            # Do not silently repeat legacy runs that used unscoped request IDs.
            if session_journal.reserve_if_new(request_id) or session_journal.reserve_if_new(internal):
                raise ValueError("prior_unbound_session_review_required")
            session=SessionRequest(device=request["device"],steps=request["steps"],timeout_s=request["timeout_s"],
                stop_on_error=request.get("stop_on_error",True),request_id=internal)
            db.execute("""INSERT INTO skill_runs(request_id,skill_id,sha256,version,session_request_id,session_id,created_ms,approval_ms)
                VALUES(?,?,?,?,?,?,?,?)""",
                (request_id,skill_id,expected_sha256,entry["version"],internal,None,time.time_ns()//1000000,entry["approved_ms"]))
            # The durable admission precedes execution. Approval, edit, revoke
            # and dispatch are serialized under the existing skill lock.
            result=start(session,expected_phone_pairing=expected_phone_pairing,authority_check=authorize_step)
            db.execute("UPDATE skill_runs SET session_id=? WHERE request_id=?",(result["id"],request_id))
            if not result.get("reused",False):
                db.execute("UPDATE skills SET executions=executions+1 WHERE id=?",(skill_id,))
            return {"ok":True,"skill":skill_id,"sha256":expected_sha256,"version":entry["version"],
                "request_id":request_id,"approval_ms":entry["approved_ms"],
                "session":result,"verification":"session_outcome_pending"}
        finally:db.close()
