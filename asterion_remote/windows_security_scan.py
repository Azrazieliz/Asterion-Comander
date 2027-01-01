"""Paired, durable read-only Windows security scans over the existing worker.

Uses the same independent recorder, job object/process tree, one-shot admission
and terminal receipt engine as Control's managed jobs. A separate ledger
namespace keeps this narrowly authorized scanner out of generic shell/job
operations. No arbitrary executable, script, antivirus choice, quarantine or
restore is admitted by this interface.
"""
from __future__ import annotations

import hashlib
import hmac
import json
import os
from pathlib import Path
import re
import stat
import sys
import threading
import time
import uuid
from typing import Literal

from fastapi import HTTPException
from pydantic import BaseModel, ConfigDict, Field, field_validator

from . import security_scanner, phone_bridge, pairing
from .security import configured_token, require_token
from .durable_commands import DurableJobs, JobConflict, JobMissing, fingerprint

MODULE="asterion_remote.windows_security_scan"
SCHEMA="windows-security-scan/1"
LIMIT=128*1024
ACTIVE={"claimed","recording","running","waiting"}


class ScanRequest(BaseModel):
    model_config=ConfigDict(extra="forbid",strict=True)
    request_id:str=Field(pattern=r"^[a-f0-9]{32}$")
    path:str=Field(min_length=1,max_length=2048)
    profile:Literal["auto","quick","standard","deep"]

    @field_validator("path")
    @classmethod
    def valid_path(cls,value):
        if not value.strip() or any(ord(char)<32 or ord(char)==127 for char in value):
            raise ValueError("Invalid authorized source path")
        try:value.encode("utf-8")
        except UnicodeError as exc:raise ValueError("Invalid source path encoding") from exc
        return value


class ScanCancel(BaseModel):
    model_config=ConfigDict(extra="forbid",strict=True)
    request_fingerprint:str=Field(pattern=r"^[a-f0-9]{64}$")


def store_for(root):
    # Same durable implementation, independently scoped namespace; the
    # original generic command endpoints cannot address scanner job IDs.
    return DurableJobs(Path(root)/"security-scan-jobs")


def _hash(value):return hashlib.sha256(value.encode("utf-8")).hexdigest()


def _pair(authorization):
    require_token(authorization)
    registered=phone_bridge.load()
    if not registered:raise HTTPException(403,"Current registered phone pairing required")
    return {"windows_key":_hash(authorization[7:]),"phone_key":_hash(registered["token"])}


def _pair_current(expected):
    try:
        registered=phone_bridge.load()
        if not registered or not hmac.compare_digest(expected["phone_key"],_hash(registered["token"])):
            return False
        key=expected["windows_key"]
        hashes=pairing.authorized_hashes()
        try:hashes.append(_hash(configured_token()))
        except RuntimeError:pass
        return any(hmac.compare_digest(key,actual) for actual in hashes)
    except (OSError,ValueError,TypeError,KeyError):return False


def _signature(path):
    info=path.lstat()
    if (not stat.S_ISREG(info.st_mode) or stat.S_ISLNK(info.st_mode)
            or getattr(info,"st_file_attributes",0)&getattr(stat,"FILE_ATTRIBUTE_REPARSE_POINT",0x400)):
        raise ValueError("Regular original file required")
    return [info.st_dev,info.st_ino,info.st_mode,info.st_size,info.st_mtime_ns,info.st_ctime_ns]


def _meta(row):
    spec=json.loads(row["spec"])
    meta=spec.get("security_scan")
    if (not isinstance(meta,dict) or set(meta)!={"schema","request_id","request_path","resolved_path","signature","profile","pairing"}
            or meta.get("schema")!=SCHEMA or row["digest"]!=fingerprint(meta)
            or meta.get("request_id")!=row["id"] or spec.get("kind")!="argv"
            or not isinstance(meta.get("pairing"),dict)
            or set(meta["pairing"])!={"windows_key","phone_key"}
            or any(not isinstance(value,str) or not re.fullmatch(r"[a-f0-9]{64}",value) for value in meta["pairing"].values())
            or meta.get("profile") not in ("auto","quick","standard","deep")
            or any(not isinstance(meta.get(key),str) or not meta[key] for key in ("request_path","resolved_path"))
            or not isinstance(meta.get("signature"),list) or len(meta["signature"])!=6
            or any(type(value) is not int for value in meta["signature"])):
        raise JobConflict("Security scan receipt identity unavailable")
    return meta


def _bound(store,ident,authorization,safe_path):
    scope=_pair(authorization)
    with store.transaction(False) as db:
        row=store.row(db,ident)
        meta=_meta(row)
        if meta["pairing"]!=scope:raise JobMissing("Original security scan pairing unavailable")
    # Consult current configured roots for the exact originally selected file.
    # A missing original may still have a historical verdict, but a newly
    # disallowed or substituted path cannot reveal its receipt.
    if str(safe_path(meta["resolved_path"]))!=meta["resolved_path"]:
        raise JobConflict("Original authorized scan source changed")
    return row,meta


def submit(store,data:ScanRequest,authorization,safe_path):
    scope=_pair(authorization)
    try:
        with store.transaction(False) as db:old=store.row(db,data.request_id)
    except JobMissing:old=None
    if old is not None:
        meta=_meta(old)
        if (meta["pairing"]!=scope or meta["request_path"]!=data.path or meta["profile"]!=data.profile):
            raise JobConflict("Scan identity belongs to a different source, profile or pairing")
        # A lost acknowledgement followed by the same exact request is a
        # retained status lookup, never new execution or re-admission.
        return status(store,data.request_id,authorization,safe_path)
    try:
        path=safe_path(data.path)
        signature=_signature(path)
    except (OSError,ValueError) as exc:raise HTTPException(422,"Authorized scan source unavailable") from exc
    meta={"schema":SCHEMA,"request_id":data.request_id,"request_path":data.path,
          "resolved_path":str(path),"signature":signature,"profile":data.profile,"pairing":scope}
    command=[sys.executable,"-m",MODULE,str(store.root),data.request_id]
    spec={"kind":"argv","command":command,"cwd":str(Path(__file__).resolve().parent.parent),"security_scan":meta}
    if _pair(authorization)!=scope:raise HTTPException(409,"Original scan pairing changed before admission")
    store.submit(spec,data.request_id,fingerprint(meta))
    return status(store,data.request_id,authorization,safe_path)


def _read_result(store,row,meta):
    path=store.logs/(row["id"]+".scan.json")
    try:
        if path.is_symlink():return None
        with path.open("rb") as stream:raw=stream.read(LIMIT+1)
        if len(raw)>LIMIT:return None
        # The independent recorder's retained output commits the exact
        # result artifact digest; a different local file cannot masquerade
        # as the completed scanner receipt.
        output=store.public(row,output=True).get("output","")
        markers=[line.removeprefix("ASTERION_SECURITY_SCAN_RESULT ") for line in output.splitlines()
                 if re.fullmatch(r"ASTERION_SECURITY_SCAN_RESULT [a-f0-9]{64}",line)]
        if markers!=[hashlib.sha256(raw).hexdigest()]:return None
        record=json.loads(raw)
        if (not isinstance(record,dict) or record.get("id")!=row["id"]
                or record.get("request_fingerprint")!=row["digest"] or record.get("profile")!=meta["profile"]
                or record.get("signature")!=meta["signature"]):return None
        result=record.get("result")
        if not isinstance(result,dict) or type(result.get("ok")) is not bool:return None
        if result["ok"]:
            if (result.get("size")!=meta["signature"][3] or type(result.get("size")) is not int
                    or not isinstance(result.get("file_sha256"),str) or not re.fullmatch(r"[a-f0-9]{64}",result["file_sha256"])
                    or result.get("profile") not in ("quick","standard","deep")
                    or meta["profile"]!="auto" and result["profile"]!=meta["profile"]
                    or result.get("coverage")!="read_only_static_and_optional_local_signature"
                    or result.get("safe_guarantee") is not False or result.get("cloud_upload") is not False):return None
        elif result.get("reason") not in ("file_too_large","file_changed_during_scan"):
            return None
        return result
    except (OSError,ValueError,TypeError,KeyError):return None


def status(store,ident,authorization,safe_path):
    _bound(store,ident,authorization,safe_path)
    store.reconcile(ident)
    row,meta=_bound(store,ident,authorization,safe_path)
    phase=row["phase"]
    result=None
    if phase=="finished":
        if type(row["exit_code"]) is int and row["exit_code"]!=0:
            phase="failed"
        else:
            if row["exit_code"]==0 and not row["stop"]:
                result=_read_result(store,row,meta)
            if result is None:phase="outcome_unknown"
    try:metadata_matches=_signature(Path(meta["resolved_path"]))==meta["signature"]
    except (OSError,ValueError):metadata_matches=False
    return {"id":ident,"kind":"windows_security_scan","phase":phase,
            "request_fingerprint":row["digest"],"requested_profile":meta["profile"],
            "stop_requested":bool(row["stop"]),"replay_allowed":False,
            # A historical result is evidence about its original bytes, not
            # a new scan of the current path. Matching metadata alone is also
            # not a cryptographic reinspection.
            "source_metadata_matches":metadata_matches,
            "result_verified":result is not None,"result":result}


def cancel(store,ident,data:ScanCancel,authorization,safe_path):
    _,meta=_bound(store,ident,authorization,safe_path)
    if _pair(authorization)!=meta["pairing"]:raise HTTPException(409,"Original scan pairing changed")
    with store.transaction() as db:
        row=store.row(db,ident)
        if row["digest"]!=data.request_fingerprint or _meta(row)!=meta:
            raise JobConflict("Selected security scan receipt changed")
        if row["phase"] in ACTIVE and not row["stop"]:
            db.execute("UPDATE jobs SET stop=1,updated=? WHERE id=? AND digest=? AND stop=0",
                       (time.time(),ident,row["digest"]))
    # The existing independent recorder observes this durable flag and stops
    # its exact process tree. Polling, not a blocking WSS wait, reconciles it.
    return status(store,ident,authorization,safe_path)


def _write_result(store,ident,record):
    target=store.logs/(ident+".scan.json")
    temporary=target.with_name(target.name+"."+uuid.uuid4().hex+".incoming")
    raw=json.dumps(record,ensure_ascii=False,allow_nan=False,separators=(",",":")).encode("utf-8")
    if len(raw)>LIMIT:raise ValueError("Scanner receipt exceeds budget")
    try:
        with temporary.open("xb") as stream:
            stream.write(raw);stream.flush();os.fsync(stream.fileno())
        if target.exists() or target.is_symlink():raise JobConflict("Scanner result already exists")
        os.replace(temporary,target)
    finally:temporary.unlink(missing_ok=True)
    return hashlib.sha256(raw).hexdigest()


def _worker(root,ident):
    from .app import safe_path
    store=DurableJobs(root)
    with store.transaction(False) as db:
        row=store.row(db,ident);meta=_meta(row)
        spec=json.loads(row["spec"])
        if (row["phase"]!="running" or row["stop"] or
                spec["command"][1:]!=["-m",MODULE,str(store.root),ident]):
            return 2
    if not _pair_current(meta["pairing"]):return 3
    source=safe_path(meta["resolved_path"])
    if str(source)!=meta["resolved_path"]:return 3
    changed={"ok":False,"verdict":"incomplete","reason":"file_changed_during_scan","safe_guarantee":False}
    finished=threading.Event()
    def monitor_pairing():
        while not finished.wait(.5):
            if not _pair_current(meta["pairing"]):
                # Same stop bit and exact job identity; the existing recorder
                # withdraws the process tree, including any local antivirus.
                try:
                    with store.transaction() as db:
                        db.execute("UPDATE jobs SET stop=1,updated=? WHERE id=? AND digest=? AND phase='running' AND stop=0",
                                   (time.time(),ident,row["digest"]))
                except Exception:pass
                return
    watcher=threading.Thread(target=monitor_pairing,daemon=True,name="security-scan-authority")
    watcher.start()
    try:
        try: same=_signature(source)==meta["signature"]
        except (OSError,ValueError):same=False
        if not same:result=changed
        else:
            try:result=security_scanner.scan(source,level=meta["profile"])
            except (OSError,ValueError):
                try:same=_signature(source)==meta["signature"]
                except (OSError,ValueError):same=False
                if same:raise
                result=changed
            try:
                if _signature(source)!=meta["signature"]:result=changed
            except (OSError,ValueError):result=changed
        if not _pair_current(meta["pairing"]):return 3
        with store.transaction(False) as db:
            if store.row(db,ident)["stop"]:return 3
        digest=_write_result(store,ident,{"id":ident,"request_fingerprint":row["digest"],
                     "profile":meta["profile"],"signature":meta["signature"],"result":result})
        print("ASTERION_SECURITY_SCAN_RESULT "+digest,flush=True)
        return 0
    finally:
        finished.set();watcher.join(timeout=1)


if __name__=="__main__":
    try:
        if len(sys.argv)!=3:raise ValueError("Exact scanner job identity required")
        sys.exit(_worker(sys.argv[1],sys.argv[2]))
    except Exception:
        # Keep raw selected paths and scanner subprocess details out of logs.
        sys.exit(1)
