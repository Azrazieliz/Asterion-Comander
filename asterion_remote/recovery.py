"""Owner-authorized full-path recovery with durable identity and OS ownership."""
from __future__ import annotations

import json
import math
import os
import re
import subprocess
import threading
import time
import uuid
from pathlib import Path

from fastapi import APIRouter, Depends, HTTPException, Query
from pydantic import BaseModel, Field
from .security import require_token
from .bridge_worker_lock import worker_process_lock, WorkerAlreadyRunning

router = APIRouter(prefix="/api/v1/recovery", dependencies=[Depends(require_token)])
ROOT = Path(__file__).resolve().parent.parent
STATE = Path(os.environ.get("ASTERION_CONTROL_STATE", str(Path.home()/".asterion-control")))
REPORT = STATE / "full-repair.json"
_lock = threading.Lock()
IDENTITY = re.compile(r"^[a-f0-9]{32}$")
ACTIVE = {"running", "restarting"}
TERMINAL = {"verified", "permission_required", "link_verified", "partial", "failed"}
PHASES = ACTIVE | TERMINAL

class RepairRequest(BaseModel):
    mode: str = "auto"
    request_id: str | None = Field(default=None, pattern=r"^[a-f0-9]{32}$")
    predecessor_id: str | None = Field(default=None, pattern=r"^[a-f0-9]{32}$")
    confirm_escalation: bool = False

class RepairReconcile(BaseModel):
    expected_id: str = Field(pattern=r"^[a-f0-9]{32}$")
    confirm: bool = False

def _receipt(path: Path, expected_id: str | None = None):
    try:
        data = json.loads(path.read_text("utf-8"))
    except FileNotFoundError:
        return None
    except (OSError, ValueError, TypeError) as exc:
        raise HTTPException(503, "Recovery receipt unreadable; reconcile before retry") from exc
    if not isinstance(data, dict):
        raise HTTPException(503, "Invalid recovery receipt; reconcile before retry")
    identity, updated = data.get("id"), data.get("updated")
    predecessor = data.get("predecessor_id")
    revision = data.get("revision", 0)
    if (not isinstance(identity, str) or not IDENTITY.fullmatch(identity)
            or (expected_id is not None and identity != expected_id)
            or data.get("mode") not in ("auto", "force")
            or not isinstance(data.get("phase"),str) or data["phase"] not in PHASES
            or not isinstance(data.get("steps"), dict)
            or type(data.get("ok")) is not bool
            or (data["ok"] and data["phase"] != "verified")
            or type(updated) not in (int, float) or not math.isfinite(updated)
            or type(revision) is not int or revision < 0
            or (predecessor is not None and (not isinstance(predecessor,str)
                or not IDENTITY.fullmatch(predecessor) or predecessor == identity))
            or type(data.get("safe_to_escalate", False)) is not bool):
        raise HTTPException(503, "Invalid recovery receipt; reconcile before retry")
    return data

def _atomic(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    temporary = path.with_name(path.name + "." + uuid.uuid4().hex + ".incoming")
    try:
        with temporary.open("x", encoding="utf-8") as out:
            json.dump(data, out, separators=(",", ":"), allow_nan=False)
            out.flush()
            os.fsync(out.fileno())
        os.replace(temporary, path)
        if os.name != "nt":
            fd = os.open(path.parent, os.O_RDONLY)
            try:
                os.fsync(fd)
            finally:
                os.close(fd)
    finally:
        if temporary.exists():
            temporary.unlink()

def _remember(receipt):
    _atomic(STATE / "repair-receipts" / (receipt["id"] + ".json"), receipt)

def _saved(ticket):
    return _receipt(STATE / "repair-receipts" / (ticket + ".json"), ticket)

def _read():
    pointer = _receipt(REPORT)
    if pointer is None:
        history = STATE / "repair-receipts"
        if history.exists() and any(history.iterdir()):
            raise HTTPException(503, "Current recovery pointer missing; explicit reconciliation required")
        return {"phase": "never_run", "ok": False, "steps": {}}
    retained = _saved(pointer["id"])
    if retained is None:
        if pointer.get("revision", 0):
            raise HTTPException(503, "Current recovery receipt missing from journal")
        return pointer  # Legacy pointer, preserved during next authorized admission.
    if retained["mode"] != pointer["mode"] or retained.get("predecessor_id") != pointer.get("predecessor_id"):
        raise HTTPException(503, "Conflicting recovery identity; reconcile before retry")
    if retained.get("revision", 0) > pointer.get("revision", 0):
        return retained  # Journal commit preceded interrupted pointer update.
    if pointer.get("revision", 0) > retained.get("revision", 0):
        raise HTTPException(503, "Current pointer ahead of durable journal")
    if retained != pointer:
        if pointer.get("revision", 0):
            raise HTTPException(503, "Conflicting recovery revision")
        # Old scripts wrote only the pointer. Retain the latest legacy evidence.
        if pointer["updated"] >= retained["updated"]:
            return pointer
    return retained

def _write(data):
    # Journal first; pointer is only the selected view.
    _remember(data)
    _atomic(REPORT, data)

def _view(result):
    if result.get("phase") in ACTIVE and time.time()-result.get("updated", 0)>120:
        return {**result, "phase":"stale", "ok":False, "safe_to_escalate":False,
                "error":"Recovery final receipt unavailable; outcome uncertain, no automatic replay"}
    return result

def _exact(ticket):
    retained = _saved(ticket)
    try:
        current = _read()
    except HTTPException:
        if retained is not None:
            return retained
        raise
    return current if current.get("id") == ticket else retained

def _receipt_age(result):
    stamp=result.get("updated")
    age=time.time()-stamp if type(stamp) in (float,int) else None
    if age is None or not math.isfinite(age) or age<0:return None
    return int(age*1000) if age<=(1<<53)/1000 else None


@router.get("/status")
def recovery_status(request_id: str | None = Query(default=None, pattern=r"^[a-f0-9]{32}$"),
                    include_age: bool = Query(default=False)):
    result = _exact(request_id) if isinstance(request_id,str) else _read()
    if result is None:
        raise HTTPException(404, "No receipt for this repair")
    view=_view(result)
    return {**view,"observation_age_ms":_receipt_age(result)} if include_age is True else view

def _chain_leaf():
    directory = STATE / "repair-receipts"
    if not directory.is_dir():
        raise HTTPException(503, "No recoverable repair history")
    rows = {}
    for entry in directory.glob("*.json"):
        if not IDENTITY.fullmatch(entry.stem):
            raise HTTPException(503, "Unrecognized repair journal entry")
        rows[entry.stem] = _receipt(entry, entry.stem)
    if not rows or any(row is None for row in rows.values()):
        raise HTTPException(503, "Incomplete repair history")
    ancestors = {row.get("predecessor_id") for row in rows.values() if row.get("predecessor_id")}
    leaves = set(rows)-ancestors
    if len(leaves)!=1 or not ancestors.issubset(rows):
        raise HTTPException(503, "Repair history does not prove a unique current identity")
    leaf = rows[next(iter(leaves))]
    visited=set()
    row=leaf
    while row:
        if row["id"] in visited:
            raise HTTPException(503, "Cyclic repair history")
        visited.add(row["id"])
        row=rows.get(row.get("predecessor_id"))
    if visited != set(rows):
        raise HTTPException(503, "Disconnected repair histories require operator review")
    return leaf

@router.get("/reconcile-candidate")
def recovery_reconcile_candidate():
    """Read-only operator review; never repairs a pointer or starts work."""
    try:
        with _lock, worker_process_lock(STATE/"repair-admission.lock"), worker_process_lock(STATE/"repair-execution.lock"):
            leaf=_chain_leaf()
            if leaf["phase"] not in TERMINAL:
                raise HTTPException(409,"Final repair outcome unproven; operator review required")
            pointer_state="consistent"
            try:
                current=_read()
                if current!=leaf:pointer_state="reconciliation_required"
            except HTTPException:
                pointer_state="reconciliation_required"
            return {"id":leaf["id"],"phase":leaf["phase"],"mode":leaf["mode"],
                    "revision":leaf.get("revision",0),"pointer_state":pointer_state,
                    "observation_age_ms":_receipt_age(leaf),
                    "requires_explicit_confirmation":True,"mutation_performed":False}
    except WorkerAlreadyRunning as exc:
        raise HTTPException(409,"Repair ownership is active") from exc


@router.post("/reconcile")
def recovery_reconcile(request: RepairReconcile):
    if not request.confirm:
        raise HTTPException(409, "Explicit owner confirmation required")
    try:
        with _lock, worker_process_lock(STATE/"repair-admission.lock"), worker_process_lock(STATE/"repair-execution.lock"):
            leaf = _chain_leaf()
            if leaf["id"] != request.expected_id or leaf["phase"] not in TERMINAL:
                raise HTTPException(409, "No proven terminal current repair; operator review required")
            # Preserve even malformed pointer bytes as evidence, never erase.
            if REPORT.exists():
                archive = STATE / ("full-repair-preserved-" + uuid.uuid4().hex + ".json")
                with archive.open("xb") as out:
                    out.write(REPORT.read_bytes())
                    out.flush()
                    os.fsync(out.fileno())
            _atomic(REPORT, leaf)
            return _view(leaf)
    except WorkerAlreadyRunning as exc:
        raise HTTPException(409, "Repair ownership is active") from exc

@router.post("/start", status_code=202)
def recovery_start(request: RepairRequest):
    if request.mode not in ("auto", "force"):
        raise HTTPException(422, "Mode must be auto or force")
    try:
        with _lock, worker_process_lock(STATE/"repair-admission.lock"):
            if request.request_id:
                known = _exact(request.request_id)
                if known:
                    if (known["mode"] != request.mode or
                        (request.predecessor_id is not None and request.predecessor_id != known.get("predecessor_id"))):
                        raise HTTPException(409, "This repair ID belongs to another operation")
                    return _view(known)
            previous = _read()
            if previous.get("phase") in ACTIVE:
                raise HTTPException(409, "Prior recovery still active or uncertain; no replacement")
            predecessor = previous.get("id")
            if request.predecessor_id is not None and request.predecessor_id != predecessor:
                raise HTTPException(409, "Repair predecessor changed")
            if request.mode == "force":
                if not request.confirm_escalation:
                    raise HTTPException(409, "Force recovery requires explicit confirmation")
                if predecessor and (request.predecessor_id != predecessor or previous.get("safe_to_escalate") is not True):
                    raise HTTPException(409, "No affirmative safe escalation receipt for exact predecessor")
            # Test actual kernel execution ownership, not a stale timestamp.
            with worker_process_lock(STATE/"repair-execution.lock"):
                script = ROOT/"scripts"/"control_full_repair.ps1"
                if not script.is_file():
                    raise HTTPException(503, "Full-path repair script not installed on Windows worker")
                if predecessor:
                    _remember(previous)
                ticket = request.request_id or uuid.uuid4().hex
                receipt = {"id":ticket,"phase":"running","mode":request.mode,
                           "updated":time.time(),"steps":{},"ok":False,
                           "predecessor_id":predecessor,"revision":1,"safe_to_escalate":False}
                _write(receipt)
            args = ["powershell.exe","-NoProfile","-NonInteractive",
                    "-ExecutionPolicy","Bypass","-File",str(script),
                    "-StateDirectory",str(STATE.resolve()),"-Mode",request.mode,"-RepairId",ticket]
            flags = (getattr(subprocess,"DETACHED_PROCESS",0) |
                     getattr(subprocess,"CREATE_NEW_PROCESS_GROUP",0)) if os.name == "nt" else 0
            try:
                subprocess.Popen(args,cwd=str(ROOT),stdin=subprocess.DEVNULL,
                                 stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL,
                                 creationflags=flags)
            except (OSError,ValueError) as exc:
                _write({**receipt,"phase":"failed","updated":time.time(),"revision":2,
                        "error":type(exc).__name__})
                raise HTTPException(503,"Could not start the Windows recovery process") from exc
            return receipt
    except WorkerAlreadyRunning as exc:
        raise HTTPException(409,"Repair ownership is active") from exc
