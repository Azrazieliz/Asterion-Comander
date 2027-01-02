"""Owner-authorized full-path Control recovery; no credential rotation or generic remote shell."""
from __future__ import annotations

import json
import hashlib
import hmac
import math
import os
import re
import subprocess
import threading
import time
import uuid
from pathlib import Path

from fastapi import APIRouter, Depends, Header, HTTPException, Query
from pydantic import BaseModel, ConfigDict, Field
from .security import configured_token, require_token
from . import phone_bridge, pairing
from . import worker_restart_admission as restart_admission

router = APIRouter(prefix="/api/v1/recovery", dependencies=[Depends(require_token)])
ROOT = Path(__file__).resolve().parent.parent
_DEFAULT_STATE=(Path(os.getenv("LOCALAPPDATA",str(Path.home())))/"AsterionControl" if os.name=="nt" else Path.home()/".asterion-control")
STATE = Path(os.environ.get("ASTERION_CONTROL_STATE",str(_DEFAULT_STATE)))
REPORT = STATE / "full-repair.json"
_lock = threading.Lock()

class RepairRequest(BaseModel):
    model_config=ConfigDict(extra="forbid")
    mode: str = "auto"
    request_id: str | None = Field(default=None, pattern=r"^[a-f0-9]{32}$")
    scope_pin: str | None = Field(default=None, pattern=r"^[a-f0-9]{64}$")

def _receipt(path: Path, expected_id: str | None = None):
    """Missing is not equivalent to damaged: an uncertain repair must not replay."""
    try:
        data = json.loads(path.read_text("utf-8"))
    except FileNotFoundError:
        return None
    except (OSError, ValueError, TypeError) as exc:
        raise HTTPException(503, "Recovery receipt unreadable; reconcile before retry") from exc
    if not isinstance(data, dict):
        raise HTTPException(503, "Invalid recovery receipt; reconcile before retry")
    identity = data.get("id")
    updated = data.get("updated")
    if (not isinstance(identity, str) or not re.fullmatch(r"[a-f0-9]{32}", identity)
            or (expected_id is not None and identity != expected_id)
            or data.get("mode") not in ("auto", "force")
            or not isinstance(data.get("phase"), str)
            or not isinstance(data.get("steps"), dict)
            or not isinstance(data.get("ok"), bool)
            or type(updated) not in (int, float) or not math.isfinite(updated)):
        raise HTTPException(503, "Invalid recovery receipt; reconcile before retry")
    return data

def _read():
    data = _receipt(REPORT)
    if data is None:
        return {"phase": "never_run", "ok": False, "steps": {}}
    return data

def _write(data):
    STATE.mkdir(parents=True, exist_ok=True)
    temp = REPORT.with_suffix(".incoming")
    temp.write_text(json.dumps(data, separators=(",", ":")), encoding="utf-8")
    os.replace(temp, REPORT)

def _remember(receipt):
    history = STATE / "repair-receipts"
    history.mkdir(parents=True, exist_ok=True)
    target = history / (receipt["id"] + ".json")
    temporary = target.with_suffix(".tmp")
    with temporary.open("w", encoding="utf-8") as out:
        json.dump(receipt, out)
        out.flush()
        os.fsync(out.fileno())
    temporary.replace(target)

def _saved(ticket):
    return _receipt(STATE / "repair-receipts" / (ticket + ".json"), ticket)

def _scope_pin(ticket,mode,phone_key,worker_key):
    return hashlib.sha256(("control-full-repair-scope/1\0"+ticket+"\0"+mode+"\0"+phone_key+"\0"+worker_key).encode()).hexdigest()


def _current_keys(authorization):
    require_token(authorization)
    paired=phone_bridge.load()
    token=paired.get("token") if isinstance(paired,dict) else None
    if not isinstance(token,str) or len(token)<32:raise HTTPException(409,"Original registered phone unavailable")
    return hashlib.sha256(token.encode()).hexdigest(),hashlib.sha256(authorization[7:].encode()).hexdigest()


def _authority_path(ticket):
    return STATE/"repair-authority"/(ticket+".json")


def _authority(ticket):
    if not isinstance(ticket,str) or not re.fullmatch(r"[a-f0-9]{32}",ticket):return None
    try:row=json.loads(_authority_path(ticket).read_text("utf-8"))
    except FileNotFoundError:return None
    except (OSError,ValueError,TypeError) as exc:raise HTTPException(503,"Original repair authority unreadable; no replay") from exc
    if (not isinstance(row,dict) or set(row)!={"id","mode","phone_key","worker_key","scope_pin"} or row["id"]!=ticket
            or row["mode"] not in ("auto","force") or any(not isinstance(row[k],str) or not re.fullmatch(r"[a-f0-9]{64}",row[k]) for k in ("phone_key","worker_key","scope_pin"))
            or not hmac.compare_digest(row["scope_pin"],_scope_pin(ticket,row["mode"],row["phone_key"],row["worker_key"]))):
        raise HTTPException(503,"Original repair authority invalid; no replay")
    return row


def _check_authority(row,authorization,mode=None):
    if row is None:return
    phone,worker=_current_keys(authorization)
    if (mode is not None and row["mode"]!=mode) or row["phone_key"]!=phone or row["worker_key"]!=worker:
        raise HTTPException(404,"Original repair pairing unavailable")


def _retain_authority(row):
    # Independent immutable witness. Detached scripts replace their current
    # status report, so its existence cannot carry launch authority.
    path=_authority_path(row["id"]);path.parent.mkdir(parents=True,exist_ok=True)
    try:
        with path.open("x",encoding="utf-8") as out:
            json.dump(row,out,separators=(",",":"));out.flush();os.fsync(out.fileno())
    except (OSError,ValueError) as exc:raise HTTPException(503,"Repair authority not retained; nothing submitted") from exc


def _public(result,authorization):
    row=_authority(result.get("id"));_check_authority(row,authorization,result.get("mode"))
    return {**result,"scope_bound":row is not None,"scope_protocol":"control-full-repair-scope/1","replay_allowed":False}


@router.get("/status")
def recovery_status(request_id: str | None = Query(default=None, pattern=r"^[a-f0-9]{32}$"),
                    authorization:str|None=Header(default=None)):
    if request_id:
        row=_authority(request_id);_check_authority(row,authorization)
    result = _read()
    if request_id and result.get("id") != request_id:
        result = _saved(request_id)
        if result is None:
            if row is None:raise HTTPException(404,"No receipt for this repair")
            result={"id":request_id,"mode":row["mode"],"phase":"outcome_unknown","ok":False,
                    "steps":{},"error":"Original authority retained but outcome unrecorded; no replay"}
    if not request_id and _authority(result.get("id")) is not None:
        try:_check_authority(_authority(result.get("id")),authorization,result.get("mode"))
        except HTTPException as exc:
            if exc.status_code!=404:raise
            # A different current pairing cannot inspect this receipt. Expose
            # only whether the worker can admit a new repair, never metadata.
            return {"phase":"original_receipt_unavailable","ok":False,"steps":{},
                    "scope_protocol":"control-full-repair-scope/1","scope_bound":False,"replay_allowed":False,
                    "admission_blocked":result.get("phase") in ("running","restarting")}
    if result.get("phase") in ("running", "restarting") and time.time()-result.get("updated", 0)>120:
        result = {**result, "phase": "stale", "ok": False,
                  "error": "Recovery has no fresh or final receipt; process outcome unconfirmed"}
    result=_public(result,authorization)
    fence=restart_admission.admission.status(result.get("id"))
    if fence is not None:
        result["restart_fence"]=fence
        if fence["state"]=="committed" and fence["finalizer"]!="alive":
            result.update(phase="outcome_unknown",ok=False,
                          error="Original force restart commit outcome unconfirmed; worker admissions remain closed. Separately authorized local recovery required.")
    return result

@router.post("/start", status_code=202)
def recovery_start(request: RepairRequest,authorization:str|None=Header(default=None)):
    if request.mode not in ("auto", "force"):
        raise HTTPException(422, "Mode must be auto or force")
    if request.mode=="force" and request.scope_pin is None:
        raise HTTPException(409,"Exact original owner-reviewed force repair scope required; legacy auto/status remain available")
    bound=None
    if request.scope_pin is not None:
        if request.request_id is None:raise HTTPException(422,"Reviewed recovery identity required")
        phone,worker=_current_keys(authorization)
        if not hmac.compare_digest(request.scope_pin,_scope_pin(request.request_id,request.mode,phone,worker)):
            raise HTTPException(409,"Original reviewed recovery pairing changed; nothing submitted")
        bound={"id":request.request_id,"mode":request.mode,"phone_key":phone,"worker_key":worker,"scope_pin":request.scope_pin}
    with _lock:
        previous = _read()
        if request.request_id:
            scope=_authority(request.request_id);_check_authority(scope,authorization,request.mode)
            known = previous if previous.get("id")==request.request_id else _saved(request.request_id)
            if known or scope:
                if known and known.get("mode") != request.mode:
                    raise HTTPException(409, "This repair ID belongs to another mode")
                return recovery_status(request.request_id,authorization)
        if previous.get("phase") in ("running", "restarting") and (bound is not None or
            _authority(previous.get("id")) is not None or time.time()-previous.get("updated", 0)<120):
            raise HTTPException(409, "Another Control recovery is active or unconfirmed; inspect its original receipt")
        script = ROOT/"scripts"/"control_full_repair.ps1"
        if not script.is_file():
            raise HTTPException(503, "Full-path repair script not installed on Windows worker")
        if re.fullmatch(r"[a-f0-9]{32}", previous.get("id", "")):
            _remember(previous)
        ticket = request.request_id or uuid.uuid4().hex
        receipt = {"id": ticket, "phase": "running", "mode": request.mode,
                   "updated": time.time(), "steps": {}, "ok": False}
        if bound is not None:
            _check_authority(bound,authorization,request.mode)
            _retain_authority(bound)
        _remember(receipt)
        _write(receipt)
        args = ["powershell.exe", "-NoProfile", "-NonInteractive",
                "-ExecutionPolicy", "Bypass", "-File", str(script),
                "-Mode", request.mode, "-RepairId", ticket]
        if bound is not None:
            args.extend(["-ExpectedScope",bound["scope_pin"]])
            try:_check_authority(bound,authorization,request.mode)
            except HTTPException:
                failed={**receipt,"phase":"failed","updated":time.time(),"error":"Original repair pairing withdrawn before dispatch"}
                _remember(failed);_write(failed);raise
        flags = (getattr(subprocess, "DETACHED_PROCESS", 0) |
                 getattr(subprocess, "CREATE_NEW_PROCESS_GROUP", 0)) if os.name == "nt" else 0
        try:
            subprocess.Popen(args, cwd=str(ROOT), stdin=subprocess.DEVNULL,
                             stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                             creationflags=flags)
        except (OSError, ValueError) as exc:
            failed = {"id":ticket, "phase":"failed", "mode":request.mode, "updated":time.time(),
                      "ok":False, "error":type(exc).__name__, "steps":{}}
            _remember(failed)
            _write(failed)
            raise HTTPException(503, "Could not start the Windows recovery process") from exc
        return _public({"id":ticket,"phase":"running","ok":False,"mode":request.mode},authorization)

# Only the fixed, already authorized local finalizer can withdraw worker
# admission. No general paired caller receives an executable or a restart verb.
class RestartFenceRequest(BaseModel):
    model_config=ConfigDict(extra="forbid",strict=True)
    request_id:str=Field(pattern=r"^[a-f0-9]{32}$")
    scope_pin:str=Field(pattern=r"^[a-f0-9]{64}$")
    supervisor_pid:int=Field(gt=0,le=2**31-1)


class RestartFenceLease(RestartFenceRequest):
    lease:str=Field(pattern=r"^[a-f0-9]{32}$")


def _master_authority(authorization):
    if not isinstance(authorization,str) or not authorization.startswith("Bearer ") or not hmac.compare_digest(
            authorization[7:].encode(),configured_token().encode()):
        raise HTTPException(403,"Original local worker master authorization required")


def _force_current(data):
    row=_authority(data.request_id);receipt=_read()
    if (row is None or row["mode"]!="force" or not hmac.compare_digest(row["scope_pin"],data.scope_pin)
            or receipt.get("id")!=data.request_id or receipt.get("mode")!="force" or receipt.get("phase")!="restarting"):
        raise HTTPException(403,"Exact original owner force repair not in restart phase")
    registered=phone_bridge.load()
    token=registered.get("token") if isinstance(registered,dict) else None
    authorized_keys=pairing.authorized_hashes()+[hashlib.sha256(configured_token().encode()).hexdigest()]
    if (not isinstance(token,str) or not hmac.compare_digest(hashlib.sha256(token.encode()).hexdigest(),row["phone_key"])
            or not any(hmac.compare_digest(key,row["worker_key"]) for key in authorized_keys)):
        raise HTTPException(403,"Original force repair pairing withdrawn")


@router.post("/restart-fence/acquire")
def acquire_restart_fence(data:RestartFenceRequest,authorization:str|None=Header(default=None)):
    _master_authority(authorization);_force_current(data)
    owner=restart_admission.supervisor_identity(data.supervisor_pid,data.request_id,data.scope_pin,ROOT)
    def inspect():
        _force_current(data)
        return restart_admission.activity_probe()
    return restart_admission.admission.acquire(data.request_id,data.scope_pin,owner,inspect)


@router.post("/restart-fence/commit")
def commit_restart_fence(data:RestartFenceLease,authorization:str|None=Header(default=None)):
    _master_authority(authorization);_force_current(data)
    owner=restart_admission.supervisor_identity(data.supervisor_pid,data.request_id,data.scope_pin,ROOT)
    def inspect():
        _force_current(data)
        return restart_admission.activity_probe()
    return restart_admission.admission.commit(data.request_id,data.scope_pin,owner,data.lease,inspect)


@router.post("/restart-fence/release")
def release_restart_fence(data:RestartFenceLease,authorization:str|None=Header(default=None)):
    _master_authority(authorization)
    # Release cannot make an effect, and must remain usable after the original
    # pairing was revoked. Still require the exact actual finalizer and lease.
    owner=restart_admission.supervisor_identity(data.supervisor_pid,data.request_id,data.scope_pin,ROOT)
    return restart_admission.admission.release(data.request_id,data.scope_pin,owner,data.lease)
