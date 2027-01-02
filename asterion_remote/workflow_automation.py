"""Durable, owner-authorized conditional execution of existing Control workflows.

No inference, new device authority, arbitrary code execution, or automatic
replay after an uncertain dispatch. Each expiring grant binds one exact
approved workflow version and a finite, explicit occurrence budget. No
overlap, missed-occurrence replay or continuation after failed execution.
"""
from __future__ import annotations

import hashlib
import json
import logging
import os
import re
import shutil
import sqlite3
import stat
import threading
import time
from pathlib import Path
from typing import Literal

from pydantic import BaseModel, ConfigDict, Field, StrictInt, model_validator

from . import skill_studio
from .interaction_sessions import WorkflowOccurrenceCancelled
from .phone_bridge import PhoneInput,TARGET_IDENTITY_FIELDS,load as load_phone_pairing

LOG = logging.getLogger(__name__)
_LOCK = threading.RLock()
_STOP = threading.Event()
_THREAD = None
MAX_SCHEDULES = 10000
MAX_PENDING = 32
MAX_LIST = 100
TERMINAL = frozenset(("completed","failed","cancelled","timed_out","outcome_unknown","expired","revoked"))
ACTIVE = frozenset(("queued","running","cancelling"))
_HEX = re.compile(r"^[a-f0-9]{32}$")


class ScheduleRequest(BaseModel):
    model_config = ConfigDict(extra="forbid")
    id: str = Field(pattern=r"^[a-f0-9]{32}$")
    skill_id: str = Field(pattern=r"^[a-z][a-z0-9_:-]{3,71}$")
    sha256: str = Field(pattern=r"^[a-f0-9]{64}$")
    version: StrictInt = Field(ge=1)
    approval_ms: StrictInt = Field(gt=0)
    delay_seconds: StrictInt = Field(ge=1,le=2592000)
    lifetime_seconds: StrictInt = Field(ge=2,le=2592000)
    check_seconds: StrictInt = Field(default=30,ge=15,le=3600)
    max_runs: StrictInt = Field(default=1,ge=1,le=32)
    repeat_seconds: StrictInt | None = Field(default=None,ge=60,le=2592000)
    condition: Literal["time","disk_free_at_or_below","path_present","path_absent"]
    path: str | None = Field(default=None,min_length=1,max_length=2048)
    free_bytes: StrictInt | None = Field(default=None,ge=0,le=(1<<53)-1)
    prerequisite_session: str | None = Field(default=None,pattern=r"^[a-f0-9]{32}$")

    @model_validator(mode="after")
    def check(self):
        if self.delay_seconds>=self.lifetime_seconds:
            raise ValueError("first_check_must_precede_expiry")
        if (self.max_runs>1)!=(self.repeat_seconds is not None):
            raise ValueError("recurrence_requires_explicit_interval_and_run_budget")
        if self.repeat_seconds is not None and self.delay_seconds+self.repeat_seconds>=self.lifetime_seconds:
            raise ValueError("recurrence_cannot_fit_within_authorization")
        if self.condition=="time":
            if self.path is not None or self.free_bytes is not None:
                raise ValueError("unexpected_condition_parameters")
        elif self.path is None or any(ord(c)<32 or ord(c)==127 for c in self.path):
            raise ValueError("authorized_path_required")
        if (self.condition=="disk_free_at_or_below")!=(self.free_bytes is not None):
            raise ValueError("exact_disk_threshold_required")
        return self


def _db():
    db=skill_studio._db()
    db.execute("""CREATE TABLE IF NOT EXISTS workflow_automations(
        id TEXT PRIMARY KEY, fingerprint TEXT NOT NULL, revision INTEGER NOT NULL,
        state TEXT NOT NULL, next_ms INTEGER NOT NULL, expires_ms INTEGER NOT NULL,
        definition TEXT NOT NULL, receipt TEXT NOT NULL)""")
    return db


def _now():
    return time.time_ns()//1000000


def _json(value):
    return json.dumps(value,ensure_ascii=True,sort_keys=True,separators=(",",":"),allow_nan=False)


def _row(raw):
    record=dict(raw)
    record["definition"]=json.loads(record["definition"])
    record["receipt"]=json.loads(record["receipt"])
    return record


def _public(row):
    result={k:v for k,v in row.items() if k not in ("fingerprint","revision")}
    result["definition"]={k:v for k,v in row["definition"].items() if k not in ("phone_pairing_digest","condition_anchor")}
    return result


def _get(db,ident):
    row=db.execute("SELECT * FROM workflow_automations WHERE id=?",(ident,)).fetchone()
    if row is None:raise KeyError(ident)
    return _row(row)


def _change(db,row,state=None,next_ms=None,**receipt):
    updated={**row["receipt"],**receipt,"updated_ms":_now()}
    state=row["state"] if state is None else state
    next_ms=row["next_ms"] if next_ms is None else next_ms
    result=db.execute("""UPDATE workflow_automations SET state=?,next_ms=?,receipt=?,revision=revision+1
        WHERE id=? AND revision=?""",(state,next_ms,_json(updated),row["id"],row["revision"]))
    if result.rowcount!=1:return None
    return {**row,"state":state,"next_ms":next_ms,"receipt":updated,"revision":row["revision"]+1}


def _approved(entry,definition):
    return (entry["state"]=="approved" and entry["sha256"]==definition["sha256"] and
            entry["version"]==definition["version"] and entry["approved_ms"]==definition["approval_ms"])


def _needs_exact_phone_pairing(entry):
    return any(s.get("kind") in ("input","await_partner_operation","assert_partner_capability") for s in entry["definition"]["steps"])

def _pairing_digest(pairing):
    if not isinstance(pairing,dict) or not isinstance(pairing.get("token"),str) or len(pairing["token"])<32:
        return None
    return hashlib.sha256(("Asterion exact scheduled phone pairing v1\n"+pairing["token"]).encode()).hexdigest()

def _workflow_allowed(entry):
    # Only the exact semantic view click can be scheduled. Its native
    # dispatch binds the signed installed app and unique visible resource.
    # A different verified view in the same app must follow before another
    # mutation. No automatic arbitrary gestures, typing, system actions or
    # coordinate fallback. The owner approves the exact ordered definition.
    doc=entry["definition"];steps=doc["steps"]
    read_only=("health","wait","capture","assert_text","window",
               "assert_window","assert_package","await_package","assert_view","await_partner_operation","assert_partner_capability")
    for i,step in enumerate(steps):
        if step.get("kind") in read_only:continue
        if step.get("kind")!="input" or not doc.get("stop_on_error",True):
            return False
        if (step.get("device") or doc["device"])!="phone":return False
        try:
            target=PhoneInput(**step.get("payload",{}))
            if target.action!="click_view":return False
            bound=False
            for after in steps[i+1:]:
                if after.get("kind")=="input":break
                if after.get("kind")!="assert_view" or i not in (after.get("depends_on") or []):continue
                if (after.get("device") or doc["device"])!="phone":continue
                seen=PhoneInput(**after.get("payload",{}))
                if (seen.action=="observe_view" and
                    all(getattr(seen,k)==getattr(target,k) for k in TARGET_IDENTITY_FIELDS) and
                    (seen.view_id,seen.text)!=(target.view_id,target.text)):
                    bound=True;break
            if not bound:return False
        except (ValueError,TypeError):return False
    return True


def _bound_path(path,safe_path):
    p=safe_path(path)
    return str(p)


def _directory_identity(path):
    admitted=path.stat(follow_symlinks=False)
    if not stat.S_ISDIR(admitted.st_mode) or not admitted.st_ino:
        return None
    return [admitted.st_dev,admitted.st_ino]


def _condition_anchor(path,kind,safe_path):
    # The leaf of a presence check can be created or removed. Bind the
    # nearest existing authorized directory, not the current leaf inode.
    start=path if kind=="disk_free_at_or_below" else path.parent
    if start!=path:
        try:
            if _bound_path(str(start),safe_path)!=str(start):start=path
        except Exception:
            # The target can itself be an allowed mount root, but do not
            # read its parent outside the configured Control roots.
            start=path
    for candidate in (start,*start.parents):
        if _bound_path(str(candidate),safe_path)!=str(candidate):
            break
        try:identity=_directory_identity(candidate)
        except FileNotFoundError:continue
        except NotADirectoryError:continue
        if identity is not None:return {"path":str(candidate),"identity":identity}
        break
    raise ValueError("condition_directory_identity_unavailable")


def create(data,safe_path):
    definition=data.model_dump(mode="json")
    # Keep old single-run request fingerprints identical, including receipts
    # already admitted before recurrence became available.
    if data.max_runs==1:
        definition.pop("max_runs");definition.pop("repeat_seconds")
    fingerprint=hashlib.sha256(_json(definition).encode()).hexdigest()
    with _LOCK:
        db=_db()
        try:
            old=db.execute("SELECT * FROM workflow_automations WHERE id=?",(data.id,)).fetchone()
            if old:
                old=_row(old)
                if old["fingerprint"]!=fingerprint:raise ValueError("automation_identity_conflict")
                return _public(old)
            entry=skill_studio.details(data.skill_id)
            if not _approved(entry,definition):raise PermissionError("workflow_approval_changed")
            if not _workflow_allowed(entry):
                raise PermissionError("unattended_input_requires_dispatch_target_binding")
            if _needs_exact_phone_pairing(entry):
                digest=_pairing_digest(load_phone_pairing())
                if digest is None:raise PermissionError("original_phone_pairing_unavailable")
                definition["phone_pairing_digest"]=digest
            if data.path is not None:
                path=Path(_bound_path(data.path,safe_path))
                definition["resolved_path"]=str(path)
                definition["condition_anchor"]=_condition_anchor(path,data.condition,safe_path)
            if data.prerequisite_session is not None:
                from . import interaction_sessions
                prerequisite=interaction_sessions.status(data.prerequisite_session)
                if prerequisite.get("state") in TERMINAL and prerequisite["state"]!="completed":
                    raise ValueError("prerequisite_already_failed")
            now=_now()
            receipt={"created_ms":now,"updated_ms":now,"observation":"not_observed",
                     "observed_ms":0,"prerequisite":"not_required" if data.prerequisite_session is None else "waiting",
                     "execution_request_id":"automation-"+data.id,"session":None,"replay_allowed":False,
                     "occurrence":1,"occurrences":[],"cancellation_requested":False}
            db.execute("BEGIN IMMEDIATE")
            try:
                # A second host process may have admitted this ID while the
                # definition was inspected. Always check inside the transaction.
                old=db.execute("SELECT * FROM workflow_automations WHERE id=?",(data.id,)).fetchone()
                if old:
                    old=_row(old)
                    if old["fingerprint"]!=fingerprint:raise ValueError("automation_identity_conflict")
                    db.commit();return _public(old)
                if db.execute("SELECT count(*) FROM workflow_automations").fetchone()[0]>=MAX_SCHEDULES:
                    raise ValueError("automation_receipt_budget_exhausted")
                if db.execute("SELECT count(*) FROM workflow_automations WHERE state IN ('waiting','paused','dispatching','running')").fetchone()[0]>=MAX_PENDING:
                    raise ValueError("too_many_pending_automations")
                db.execute("INSERT INTO workflow_automations VALUES(?,?,?,?,?,?,?,?)",
                    (data.id,fingerprint,0,"waiting",now+data.delay_seconds*1000,
                     now+data.lifetime_seconds*1000,_json(definition),_json(receipt)))
                db.commit()
            except BaseException:
                db.rollback();raise
            return _public(_get(db,data.id))
        finally:db.close()


def list_schedules():
    # A separate WAL read must remain available while the worker is inside
    # an OS volume observation. This is a snapshot, not dispatch authority.
    db=_db()
    try:return {"items":[_public(_row(r)) for r in db.execute(
        """SELECT * FROM workflow_automations ORDER BY
            CASE WHEN state IN ('waiting','paused','dispatching','running') THEN 0 ELSE 1 END,rowid DESC LIMIT ?""",(MAX_LIST,))]}
    finally:db.close()


def status(ident):
    if not _HEX.fullmatch(ident):raise ValueError("invalid_automation_id")
    db=_db()
    try:return _public(_get(db,ident))
    finally:db.close()


def _observation(definition,safe_path):
    kind=definition["condition"]
    if kind=="time":return "true"
    try:
        # Never let a changed authorized root or redirected symlink silently
        # substitute another path. A missing parent/device is unknown.
        path=Path(_bound_path(definition["path"],safe_path))
        if str(path)!=definition["resolved_path"]:return "unknown"
        anchor=definition.get("condition_anchor")
        anchor_path=None
        if anchor is not None:
            anchor_path=Path(anchor["path"])
            if (_bound_path(str(anchor_path),safe_path)!=str(anchor_path) or
                not path.is_relative_to(anchor_path) or
                _directory_identity(anchor_path)!=anchor["identity"]):
                return "unknown"
        if kind=="disk_free_at_or_below":
            directory=_directory_identity(path)
            if directory is None:return "unknown"
            outcome=shutil.disk_usage(path).free<=definition["free_bytes"]
            if _directory_identity(path)!=directory:return "unknown"
            device=directory[0]
        elif anchor_path==path:
            # An admitted root is itself the object being watched. Its
            # disappearance/replacement is unknown, never proof of absence.
            return "true" if kind=="path_present" else "false"
        else:
            if _bound_path(str(path.parent),safe_path)!=str(path.parent):return "unknown"
            parent=_directory_identity(path.parent)
            if parent is None:return "unknown"
            try:
                observed=path.stat()
                present=True
            except FileNotFoundError:
                observed=None
                present=False
            if _directory_identity(path.parent)!=parent:return "unknown"
            device=parent[0]
            if observed is not None and observed.st_dev!=device:return "unknown"
            outcome=present==(kind=="path_present")
        if anchor_path is not None and (device!=anchor["identity"][0] or
            _directory_identity(anchor_path)!=anchor["identity"]):return "unknown"
        return "true" if outcome else "false"
    except (OSError,ValueError,RuntimeError,PermissionError):
        return "unknown"
    except Exception:
        return "unknown"


def _dependency(definition):
    ident=definition.get("prerequisite_session")
    if not ident:return "not_required"
    try:
        from . import session_journal
        receipt=session_journal.get(ident)
        if receipt is None:return "unknown"
        phase=receipt.get("state")
        if phase=="completed":
            return "satisfied" if _complete_session(receipt) else "unknown"
        if phase in TERMINAL:return "failed"
        return "waiting"
    except Exception:return "unknown"


def _complete_session(result):
    return (type(result.get("steps_total")) is int and result["steps_total"]>0 and
            type(result.get("completed_steps")) is int and result["completed_steps"]==result["steps_total"] and
            type(result.get("failed_steps")) is int and result["failed_steps"]==0)


def _finish_occurrence(db,row,phase,result=None,error=None):
    """Advance the occurrence and preserve its terminal receipt atomically.

    Every new occurrence has a new deterministic identity. An interrupted,
    failed, revoked or cancelled occurrence stops the entire series.
    """
    receipt=row["receipt"];definition=row["definition"]
    index=receipt.get("occurrence",1);history=list(receipt.get("occurrences",[]))
    maximum=definition.get("max_runs",1)
    if type(index) is not int or index!=len(history)+1 or not 1<=index<=maximum<=32:
        _change(db,row,"outcome_unknown",next_ms=0,error="occurrence_receipt_inconsistent")
        return
    now=_now()
    history.append({"index":index,"request_id":receipt["execution_request_id"],"state":phase,
        "observation":receipt.get("observation"),"observed_ms":receipt.get("observed_ms"),
        "prerequisite":receipt.get("prerequisite"),"claimed_ms":receipt.get("claimed_ms",0),
        "finished_ms":now,"session":result,"error":error})
    fields={"occurrences":history,"session":result,"error":error}
    if phase!="completed" or index==maximum:
        _change(db,row,phase,next_ms=0,**fields)
        return
    if receipt.get("cancellation_requested"):
        _change(db,row,"cancelled",next_ms=0,**dict(fields,error="future_occurrences_cancelled"))
        return
    # Schedule from verified completion, never from missed wall-clock slots.
    # This guarantees no overlap and no catch-up burst after worker restart.
    next_ms=now+definition["repeat_seconds"]*1000
    if next_ms>=row["expires_ms"]:
        _change(db,row,"expired",next_ms=0,**dict(fields,error="recurrence_deadline_elapsed"))
        return
    _change(db,row,"paused" if receipt.get("pause_requested") else "waiting",next_ms=next_ms,**dict(fields,
        occurrence=index+1,execution_request_id="automation-"+row["id"]+"-"+str(index+1),
        session=None,observation="not_observed",observed_ms=0,claimed_ms=0,
        prerequisite="waiting" if definition.get("prerequisite_session") else "not_required",
        cancellation_requested=False,cancel_dispatched=False,pause_requested=False))


def _occurrence_authority(claimed):
    ident=claimed["id"]
    fingerprint=claimed["fingerprint"]
    expiry=claimed["expires_ms"]
    occurrence=claimed["receipt"].get("occurrence",1)
    request_id=claimed["receipt"]["execution_request_id"]

    def validate():
        # A session worker must not wait on the scheduler lock: that
        # scheduler can be blocked on a separate observation. Read the
        # same durable binding that the owner stop commits with a CAS.
        db=_db()
        try:
            row=_get(db,ident)
        finally:db.close()
        receipt=row["receipt"]
        if (row["fingerprint"]!=fingerprint or row["expires_ms"]!=expiry or
                receipt.get("occurrence",1)!=occurrence or receipt.get("execution_request_id")!=request_id):
            raise PermissionError("WorkflowOccurrenceAuthorityChanged")
        if row["state"]=="cancelled" or receipt.get("cancellation_requested") is True:
            raise WorkflowOccurrenceCancelled("WorkflowOccurrenceCancelled")
        if row["state"] not in ("dispatching","running"):
            raise PermissionError("WorkflowOccurrenceAuthorityChanged")
        # Pausing deliberately stops future occurrences, not this run.
    return validate


def _reconcile(db,row):
    definition=row["definition"]
    request_id=row["receipt"]["execution_request_id"]
    try:
        result=skill_studio.execution_receipt(definition["skill_id"],definition["sha256"],request_id,
            expected_version=definition["version"],expected_approval_ms=definition["approval_ms"])
    except skill_studio.WorkflowRunReceiptConflict:
        _finish_occurrence(db,row,"outcome_unknown",error="workflow_receipt_binding_conflict")
        return
    if result is None:
        # Another live host may be between durable claim and admission.
        # Read only; cancellation must not extend the uncertainty window.
        if _now()-row["receipt"].get("claimed_ms",row["receipt"]["updated_ms"])<30000:return
        _finish_occurrence(db,row,"outcome_unknown",error="durable_dispatch_not_confirmed")
        return
    phase=result.get("state","outcome_unknown")
    if phase=="completed" and not _complete_session(result):
        _finish_occurrence(db,row,"outcome_unknown",error="inconsistent_completion_receipt");return
    if phase in ACTIVE:
        fields={"session":result}
        if row["receipt"].get("cancellation_requested") and not row["receipt"].get("cancel_dispatched"):
            if result.get("id"):
                from . import interaction_sessions
                cancelled=interaction_sessions.cancel(result["id"])
                fields["cancel_dispatched"]=cancelled.get("ok") is True
        _change(db,row,"running",next_ms=0,**fields)
    elif phase in TERMINAL:
        _finish_occurrence(db,row,phase,result)
    else:
        _finish_occurrence(db,row,"outcome_unknown",error="unknown_session_state")

def tick(safe_path,*,now=None):
    """Observe bounded waiting schedules, reconcile claimed work read-only.

    Claims are persisted before submission. A process crash in that gap is
    explicitly uncertain. No call to execute is made for retained claims.
    """
    now=_now() if now is None else now
    with _LOCK:
        db=_db()
        try:
            # Active receipt reconciliation cannot starve the separate due
            # condition budget even if another worker has many uncertain claims.
            rows=[_row(r) for r in db.execute("""SELECT * FROM workflow_automations
                WHERE state IN ('dispatching','running') ORDER BY rowid LIMIT ?""",(MAX_PENDING,))]
            # Paused grants do not dispatch. Keep absolute expiry and revoke
            # invalid grants even while the owner has suspended scheduling.
            for paused in db.execute("SELECT * FROM workflow_automations WHERE state='paused' LIMIT ?",(MAX_PENDING,)).fetchall():
                row=_row(paused)
                if now>=row["expires_ms"]:
                    _change(db,row,"expired",next_ms=0,error="condition_deadline_elapsed");continue
                try:entry=skill_studio.details(row["definition"]["skill_id"])
                except KeyError:
                    _change(db,row,"revoked",next_ms=0,error="workflow_missing");continue
                if not _approved(entry,row["definition"]) or not _workflow_allowed(entry):
                    _change(db,row,"revoked",next_ms=0,error="workflow_approval_changed");continue
                if _needs_exact_phone_pairing(entry) and (_pairing_digest(load_phone_pairing())!=row["definition"].get("phone_pairing_digest")
                    or not row["definition"].get("phone_pairing_digest")):
                    _change(db,row,"revoked",next_ms=0,error="original_phone_pairing_changed")
            rows.extend(_row(r) for r in db.execute("""SELECT * FROM workflow_automations
                WHERE state='waiting' AND (next_ms<=? OR expires_ms<=?)
                ORDER BY next_ms LIMIT 16""",(now,now)))
            for row in rows:
                if row["state"] in ("dispatching","running"):
                    try:_reconcile(db,row)
                    except Exception:LOG.warning("Workflow automation receipt temporarily unavailable")
                    continue
                definition=row["definition"]
                if now>=row["expires_ms"]:
                    _change(db,row,"expired",next_ms=0,error="condition_deadline_elapsed");continue
                try:entry=skill_studio.details(definition["skill_id"])
                except KeyError:
                    _change(db,row,"revoked",next_ms=0,error="workflow_missing");continue
                if not _approved(entry,definition) or not _workflow_allowed(entry):
                    _change(db,row,"revoked",next_ms=0,error="workflow_approval_changed");continue
                if _needs_exact_phone_pairing(entry) and (_pairing_digest(load_phone_pairing())!=definition.get("phone_pairing_digest") or
                    not definition.get("phone_pairing_digest")):
                    _change(db,row,"revoked",next_ms=0,error="original_phone_pairing_changed");continue
                prerequisite=_dependency(definition)
                observation=_observation(definition,safe_path)
                fields={"observation":observation,"observed_ms":now,"prerequisite":prerequisite}
                if prerequisite=="failed":
                    _change(db,row,"failed",next_ms=0,error="prerequisite_failed",**fields);continue
                if observation!="true" or prerequisite not in ("not_required","satisfied"):
                    _change(db,row,next_ms=min(row["expires_ms"],now+definition["check_seconds"]*1000),**fields)
                    continue
                if _STOP.is_set():break
                if _now()>=row["expires_ms"]:
                    _change(db,row,"expired",next_ms=0,error="condition_deadline_elapsed");continue
                # Revalidate under the same skill lock used by approve/revoke
                # before calling the existing execution engine.
                with skill_studio._LOCK:
                    entry=skill_studio.details(definition["skill_id"])
                    if not _approved(entry,definition) or not _workflow_allowed(entry):
                        _change(db,row,"revoked",next_ms=0,error="workflow_approval_changed");continue
                    # The approval lock may have been contended while the
                    # condition or prerequisite changed. Never launch from a
                    # pre-lock observation or after cancellation/expiry.
                    current_now=max(now,_now())
                    if _STOP.is_set():break
                    if current_now>=row["expires_ms"]:
                        _change(db,row,"expired",next_ms=0,error="condition_deadline_elapsed");continue
                    prerequisite=_dependency(definition)
                    observation=_observation(definition,safe_path)
                    current_now=max(current_now,_now())
                    fields={"observation":observation,"observed_ms":current_now,"prerequisite":prerequisite}
                    if _STOP.is_set():break
                    if current_now>=row["expires_ms"]:
                        _change(db,row,"expired",next_ms=0,error="condition_deadline_elapsed",**fields);continue
                    if prerequisite=="failed":
                        _change(db,row,"failed",next_ms=0,error="prerequisite_failed",**fields);continue
                    if observation!="true" or prerequisite not in ("not_required","satisfied"):
                        _change(db,row,next_ms=min(row["expires_ms"],current_now+definition["check_seconds"]*1000),**fields)
                        continue
                    execution_binding={}
                    if _needs_exact_phone_pairing(entry):
                        pairing=load_phone_pairing()
                        if not definition.get("phone_pairing_digest") or _pairing_digest(pairing)!=definition["phone_pairing_digest"]:
                            _change(db,row,"revoked",next_ms=0,error="original_phone_pairing_changed",**fields);continue
                        execution_binding["expected_phone_pairing"]=dict(pairing)
                    claimed=_change(db,row,"dispatching",next_ms=0,claimed_ms=current_now,**fields)
                    if claimed is None:continue
                    try:
                        result=skill_studio.execute(definition["skill_id"],definition["sha256"],
                            claimed["receipt"]["execution_request_id"],expected_version=definition["version"],
                            expected_approval_ms=definition["approval_ms"],
                            authority_expires_ms=claimed["expires_ms"],
                            occurrence_authority=_occurrence_authority(claimed),**execution_binding)
                        # Admission is not final execution proof. Reconcile
                        # only the actual durable session receipt on next tick.
                        _change(db,claimed,"running",next_ms=0,session=result["session"])
                    except WorkflowOccurrenceCancelled:
                        # The synchronous skill guard refused before the
                        # session was admitted. A worker-side stop is instead
                        # reconciled from its own durable session receipt.
                        latest=_get(db,claimed["id"])
                        if (latest["state"]=="dispatching" and latest["fingerprint"]==claimed["fingerprint"] and
                                latest["receipt"].get("cancellation_requested") is True and
                                latest["receipt"]["execution_request_id"]==claimed["receipt"]["execution_request_id"]):
                            _finish_occurrence(db,latest,"cancelled",error="cancelled_before_session_admission")
                    except Exception:
                        # Even an exception can follow actual admission.
                        # Read the original receipt on the next tick.
                        LOG.warning("Conditional workflow submission unconfirmed")
        finally:db.close()


def _record_owner_stop(db,ident,*,cancelled):
    # The scheduler can be inside an unbounded OS observation on a slow
    # volume. Persist owner intent via the same revision CAS used by claim;
    # never wait behind that observation before retiring a waiting occurrence.
    for _ in range(8):
        row=_get(db,ident)
        if row["state"] in ("waiting","paused"):
            if not cancelled and row["state"]=="paused":return row
            if cancelled:
                updated=_change(db,row,"cancelled",next_ms=0)
            else:
                updated=_change(db,row,"paused",paused_ms=_now())
        elif row["state"] in ("dispatching","running"):
            receipt=row["receipt"]
            if cancelled:
                if receipt.get("cancellation_requested"):return row
                updated=_change(db,row,cancellation_requested=True)
            else:
                if receipt.get("cancellation_requested") or receipt.get("pause_requested"):return row
                updated=_change(db,row,pause_requested=True,paused_ms=_now())
        else:return row
        if updated is not None:return updated
    raise ValueError("automation_state_changed")


def _owner_stop(ident,*,cancelled):
    if not _HEX.fullmatch(ident):raise ValueError("invalid_automation_id")
    db=_db()
    try:
        row=_record_owner_stop(db,ident,cancelled=cancelled)
        if row["state"] not in ("dispatching","running"):return _public(row)
        # Dispatch may already own the claim. Capture the durable intent now,
        # reconcile that exact receipt only when the worker is not occupied.
        if not _LOCK.acquire(blocking=False):return _public(row)
        try:
            row=_get(db,ident)
            if row["state"] in ("dispatching","running"):_reconcile(db,row)
            return _public(_get(db,ident))
        finally:_LOCK.release()
    finally:db.close()


def cancel(ident):
    return _owner_stop(ident,cancelled=True)


def pause(ident):
    """Stop future admission, never pretend an in-flight action was halted."""
    return _owner_stop(ident,cancelled=False)

def resume(ident):
    """Resume only the unchanged grant within its original expiry.
    The next dispatch must still independently observe its condition."""
    if not _HEX.fullmatch(ident):raise ValueError("invalid_automation_id")
    with _LOCK,skill_studio._LOCK:
        db=_db()
        try:
            row=_get(db,ident);definition=row["definition"];now=_now()
            if row["state"]!="paused":return _public(row)
            if now>=row["expires_ms"]:
                row=_change(db,row,"expired",next_ms=0,error="condition_deadline_elapsed")
            else:
                try:entry=skill_studio.details(definition["skill_id"])
                except KeyError:entry=None
                if entry is None or not _approved(entry,definition) or not _workflow_allowed(entry):
                    row=_change(db,row,"revoked",next_ms=0,error="workflow_approval_changed")
                elif _needs_exact_phone_pairing(entry) and (not definition.get("phone_pairing_digest") or
                    _pairing_digest(load_phone_pairing())!=definition["phone_pairing_digest"]):
                    row=_change(db,row,"revoked",next_ms=0,error="original_phone_pairing_changed")
                else:
                    row=_change(db,row,"waiting",next_ms=max(now,row["next_ms"]),
                        pause_requested=False,resumed_ms=now,observation="not_observed",observed_ms=0)
            if row is None:raise ValueError("automation_state_changed")
            return _public(row)
        finally:db.close()


def start_worker(safe_path):
    global _THREAD
    with _LOCK:
        if _THREAD is not None and _THREAD.is_alive():return
        _STOP.clear()
        def loop():
            from .worker_restart_admission import admission
            while not _STOP.is_set():
                try:
                    if admission.enter("workflow_tick"):
                        try:tick(safe_path)
                        finally:admission.leave("workflow_tick")
                except Exception:LOG.warning("Conditional workflow checks deferred")
                _STOP.wait(5)
        _THREAD=threading.Thread(target=loop,name="asterion-workflow-automation",daemon=True)
        _THREAD.start()


def stop_worker():
    _STOP.set()
    worker=_THREAD
    if worker is not None and worker is not threading.current_thread():
        worker.join(timeout=5)
