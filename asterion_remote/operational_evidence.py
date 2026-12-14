"""Redacted, bounded, independently sourced operational observations."""
import datetime
import hashlib
import json
import math
import time
from pathlib import Path
from . import native_transfer, phone_bridge, session_journal


def read_object(path):
    try:
        with path.open("rb") as stream:raw=stream.read(32769)
        if len(raw)>32768:return None
        value=json.loads(raw)
        return value if isinstance(value,dict) else None
    except (OSError,ValueError,TypeError):return None


def timestamp(value):
    try:
        if type(value) in (float,int):result=float(value)
        elif isinstance(value,str):
            parsed=datetime.datetime.fromisoformat(value.replace("Z","+00:00"))
            if parsed.tzinfo is None:return None
            result=parsed.timestamp()
        else:return None
        return result if math.isfinite(result) and result>0 else None
    except (ValueError,TypeError,OverflowError,OSError):return None


def collect(state,store,now=None):
    state=Path(state)
    now=time.time() if now is None else now
    rows={}
    def add(name,value,observed,ttl,source):
        at=timestamp(observed)
        if at is None or at>now+2 or type(value) is not bool:return
        rows[name]={"state":"available" if value else "unavailable",
                    "age_ms":max(0,int((now-at)*1000)),"freshness_ms":ttl,"source":source}
    if store is not None:
        try:
            with store.transaction(False) as db:
                db.execute("SELECT id,phase,execution_contract FROM jobs LIMIT 1").fetchone()
            add("WINDOWS_EXECUTOR",True,now,15000,"native command ledger readable; execution not implied")
        except Exception:add("WINDOWS_EXECUTOR",False,now,15000,"native command ledger unavailable")
    bridge=read_object(state/"control-git-bridge-health.json")
    if bridge and bridge.get("schema")==2 and bridge.get("transport")=="private_git":
        beat=bridge.get("heartbeat_utc")
        live=False
        try:
            import psutil
            if type(bridge.get("pid")) is int and type(bridge.get("process_created")) in (int,float):
                process=psutil.Process(bridge["pid"])
                live=abs(process.create_time()-bridge["process_created"])<.1 and process.is_running()
        except Exception:pass
        if live:
            add("BRIDGE_POLL",True,beat,450000,"exact Git worker heartbeat")
            sync=bridge.get("git_sync_state")
            if sync=="available":add("GIT_SYNC",True,bridge.get("last_sync_utc"),450000,"last acknowledged Git sync")
            elif sync=="unavailable":add("GIT_SYNC",False,beat,450000,"Git worker dependency failure")
            add("GIT_DISPATCH",True,bridge.get("last_dispatch_utc"),120000,"last native dispatch response; not completion")
            add("LOCAL_RECEIPT",True,bridge.get("last_local_receipt_utc"),120000,"last durable local Bridge receipt")
            add("RECEIPT_PUBLICATION",True,bridge.get("last_publish_utc"),450000,"last acknowledged Git publication")
        else:add("BRIDGE_POLL",False,now,15000,"recorded Git worker identity no longer observed")
    watchdog=read_object(state/"control-watchdog-health.json")
    if watchdog and watchdog.get("schema")==1 and watchdog.get("component")=="independent_watchdog":
        add("WATCHDOG",True,watchdog.get("observed_utc"),180000,"independent scheduled supervisor tick")
    try:
        paired=phone_bridge.load()
        if paired and isinstance(paired.get("token"),str):
            key=hashlib.sha256(paired["token"].encode()).hexdigest()
            for row in session_journal.transfer_capabilities(key):
                direction=row.get("direction")
                cap={"pc_to_phone":"TRANSFER_TO_PHONE","phone_to_pc":"TRANSFER_TO_WINDOWS"}.get(direction)
                if cap and row.get("state")=="completed" and native_transfer._retained_publication_verified(row,direction):
                    add(cap,True,row.get("updated_at"),120000,"last exact paired publication receipt; not a new transfer")
            observed=session_journal.last_paired_input_effect(key)
            if observed is not None:add("VERIFIED_INPUT",True,observed/1000,120000,"last independently verified paired session effect")
    except Exception:pass
    return {"schema":1,"capabilities":rows}
