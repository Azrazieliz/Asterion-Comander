"""Owner-authorized full-path Control recovery; no credential rotation or generic remote shell."""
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

router = APIRouter(prefix="/api/v1/recovery", dependencies=[Depends(require_token)])
ROOT = Path(__file__).resolve().parent.parent
STATE = Path(os.environ.get("ASTERION_CONTROL_STATE", str(Path.home()/".asterion-control")))
REPORT = STATE / "full-repair.json"
_lock = threading.Lock()

class RepairRequest(BaseModel):
    mode: str = "auto"
    request_id: str | None = Field(default=None, pattern=r"^[a-f0-9]{32}$")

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

@router.get("/status")
def recovery_status(request_id: str | None = Query(default=None, pattern=r"^[a-f0-9]{32}$")):
    result = _read()
    if request_id and result.get("id") != request_id:
        result = _saved(request_id)
        if result is None:
            raise HTTPException(404, "No receipt for this repair")
    if result.get("phase") in ("running", "restarting") and time.time()-result.get("updated", 0)>120:
        result = {**result, "phase": "stale", "ok": False,
                  "error": "Recovery process stopped without a final receipt"}
    return result

@router.post("/start", status_code=202)
def recovery_start(request: RepairRequest):
    if request.mode not in ("auto", "force"):
        raise HTTPException(422, "Mode must be auto or force")
    with _lock:
        previous = _read()
        if request.request_id:
            known = previous if previous.get("id")==request.request_id else _saved(request.request_id)
            if known:
                if known.get("mode") != request.mode:
                    raise HTTPException(409, "This repair ID belongs to another mode")
                return recovery_status(request.request_id)
        if previous.get("phase") in ("running", "restarting") and time.time()-previous.get("updated", 0)<120:
            raise HTTPException(409, "Another Control recovery is running")
        script = ROOT/"scripts"/"control_full_repair.ps1"
        if not script.is_file():
            raise HTTPException(503, "Full-path repair script not installed on Windows worker")
        if re.fullmatch(r"[a-f0-9]{32}", previous.get("id", "")):
            _remember(previous)
        ticket = request.request_id or uuid.uuid4().hex
        receipt = {"id": ticket, "phase": "running", "mode": request.mode,
                   "updated": time.time(), "steps": {}, "ok": False}
        _remember(receipt)
        _write(receipt)
        args = ["powershell.exe", "-NoProfile", "-NonInteractive",
                "-ExecutionPolicy", "Bypass", "-File", str(script),
                "-Mode", request.mode, "-RepairId", ticket]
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
        return {"id":ticket, "phase":"running", "ok":False, "mode":request.mode}
