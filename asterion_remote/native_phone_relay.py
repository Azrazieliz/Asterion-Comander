"""Native phone-only authenticated WSS relay.

The owner-provisioned cellular TLS listener forwards the authenticated
/phone/live upgrade to this relay. Windows RPC remains loopback-only.
"""
from __future__ import annotations

import asyncio
import hmac
import json
import os
import uuid
from contextlib import asynccontextmanager, suppress
from pathlib import Path

import psutil
from fastapi import Depends, FastAPI, Header, HTTPException, Request
from pydantic import BaseModel, Field

from .bridge_worker_lock import worker_process_lock, WorkerAlreadyRunning
from .restart_guard import RestartAdmission, RestartGate, DRAIN, RELEASE

from .cellular_ingress import maintain_listener
from .native_phone_live import router as phone_router, connected
from .native_desktop_relay import router as desktop_router
from .native_phone_display import router as display_router


STATE = Path(os.getenv("ASTERION_CONTROL_STATE",str(Path.home()/".asterion-control"))).resolve()
GATE = RestartGate()
OWNER = None


def publish_owner():
    target=STATE/"native-wss-owner.json"
    temp=target.with_name(target.name+"."+uuid.uuid4().hex+".incoming")
    try:
        with temp.open("x",encoding="utf-8") as out:
            json.dump(OWNER,out,separators=(",",":"),allow_nan=False)
            out.flush()
            os.fsync(out.fileno())
        os.replace(temp,target)
    finally:
        if temp.exists():temp.unlink()


def publish_lease(lease):
    previous=OWNER["restart_lease"]
    OWNER["restart_lease"]=lease
    try:publish_owner()
    except Exception:
        OWNER["restart_lease"]=previous
        raise


@asynccontextmanager
async def lifespan(app):
    global OWNER
    # Acquire ownership before creating the TLS listener or publishing identity.
    with worker_process_lock(STATE/"native-wss-owner.lock"):
        OWNER={"schema":2,"id":uuid.uuid4().hex,"pid":os.getpid(),
               "process_created":psutil.Process(os.getpid()).create_time(),
               "state":str(STATE),"admission_started":False,"restart_lease":None}
        with worker_process_lock(STATE/"native-wss-startup.lock"):
            publish_owner()
        app.state.cellular = {"state":"starting"}
        with worker_process_lock(STATE/"native-wss-startup.lock"):
            OWNER["admission_started"]=True
            publish_owner()
        listener=asyncio.create_task(maintain_listener(app.state.cellular))
        try:
            yield
        finally:
            listener.cancel()
            with suppress(asyncio.CancelledError):
                await listener


app=FastAPI(title="Asterion native phone WSS relay",
            docs_url=None, redoc_url=None, openapi_url=None, lifespan=lifespan)
app.add_middleware(RestartAdmission,gate=GATE,exempt=("/healthz",DRAIN,RELEASE))
app.include_router(phone_router)
app.include_router(desktop_router)
app.include_router(display_router)

# Authenticated Windows-local control of the existing phone-outbound WSS.
# Not an MCP gateway; the listener still binds only to 127.0.0.1:8995.
from .native_phone_rpc import router as local_rpc_router
app.include_router(local_rpc_router)

@app.get("/healthz")
def health():
    return {"service":"asterion-native-phone-wss","ok":True,
            "phone_connected":connected(),
            "cellular":getattr(app.state, "cellular", {"state":"unprovisioned"}),
            "restart_contract":2 if OWNER is not None else None,
            "epoch":OWNER["id"] if OWNER else None,
            "pid":os.getpid(),"process_created":OWNER["process_created"] if OWNER else None}


def require_owner(request: Request,authorization: str | None=Header(default=None)):
    if request.client is None or request.client.host not in ("127.0.0.1","::1"):
        raise HTTPException(403,"Relay supervision is Windows-local")
    try:expected=(STATE/"control-token.txt").read_text("utf-8-sig").strip()
    except OSError as exc:raise HTTPException(503,"Existing owner authorization unavailable") from exc
    supplied=(authorization or "")
    supplied=supplied[7:] if supplied.startswith("Bearer ") else ""
    if len(expected)<32 or not hmac.compare_digest(supplied.encode(),expected.encode()):
        raise HTTPException(401,"Owner authorization required")


class RestartRequest(BaseModel):
    epoch: str=Field(pattern=r"^[a-f0-9]{32}$")
    lease: str=Field(pattern=r"^[a-f0-9]{32}$")


@app.post(DRAIN,dependencies=[Depends(require_owner)])
def drain(data:RestartRequest):
    if OWNER is None or data.epoch!=OWNER["id"]:
        raise HTTPException(409,"Native relay identity changed")
    result=GATE.drain(data.lease,lambda:["active_phone_session"] if connected() else [],publish_lease)
    return {"epoch":OWNER["id"],"lease":data.lease,"pid":OWNER["pid"],
            "process_created":OWNER["process_created"],**result}


@app.post(RELEASE,dependencies=[Depends(require_owner)])
def release(data:RestartRequest):
    if OWNER is None or data.epoch!=OWNER["id"]:
        raise HTTPException(409,"Native relay identity changed")
    try:
        with worker_process_lock(STATE/"native-wss-restart.lock"):
            released=GATE.release(data.lease,publish_lease)
    except WorkerAlreadyRunning as exc:
        raise HTTPException(409,"Exact relay termination is in progress") from exc
    return {"released":released,"epoch":OWNER["id"],"lease":data.lease}
