"""Owner-selected actual Windows process and service inventory.

Read-only OS observation. CPU is measured between two observations of the
same PID/creation identity, not psutil's unprimed percentage. No command line,
credentials, file contents, arbitrary process/SCM effects or shell route.
"""
from __future__ import annotations

from dataclasses import dataclass
import hmac
import json
import math
import os
import secrets
import threading
import time
from typing import Literal

from fastapi import HTTPException
from pydantic import BaseModel, ConfigDict, Field

from . import windows_desktop_windows as desktop

PAGE=20
PAGE_BYTES=155*1024
TTL=180.0
LIMIT=8
_guard=threading.RLock()


class Selection(BaseModel):
    model_config=ConfigDict(extra="forbid")
    scope_pin:str=Field(pattern=r"^[a-f0-9]{64}$")
    view:Literal["processes","services"]="processes"
    sort:Literal["cpu","memory","name","state"]="cpu"
    query:str=Field(default="",max_length=120)


class Page(Selection):
    snapshot:str=Field(pattern=r"^[a-f0-9]{32}$")
    offset:int=Field(default=0,ge=0,le=(1<<31)-1,strict=True)
    pid:int|None=Field(default=None,ge=0,le=(1<<32)-1,strict=True)
    started_us:int|None=Field(default=None,ge=0,le=(1<<53)-1,strict=True)


@dataclass(frozen=True)
class Process:
    pid:int
    started_us:int|None
    name:str|None
    status:str|None
    memory:int|None
    cpu_seconds:float|None
    at:float


@dataclass(frozen=True)
class Service:
    name:str
    display_name:str|None
    status:str|None
    start_type:str|None
    pid:int|None
    at_ms:int


@dataclass(frozen=True)
class Snapshot:
    scope:str
    observed_ms:int
    duration_ms:int
    logical_cpus:int|None
    process_count:int
    process_unavailable:int
    services_available:bool
    service_unavailable:int
    processes:tuple[dict,...]
    services:tuple[dict,...]
    issued:float


_snapshots:dict[str,Snapshot]={}


def _scope(data,authorization,authority):
    authority();scope=desktop._scope(authorization)
    if not hmac.compare_digest(scope,data.scope_pin):
        raise HTTPException(409,"Original Windows and phone pairing required")
    return scope


def _safe_text(value):
    if not isinstance(value,str) or not value or len(value)>512 or "\0" in value:return None
    try:value.encode("utf-8")
    except UnicodeError:return None
    return value


def _observed(fn,errors):
    try:return fn()
    except errors:return None


def _number(value,maximum=(1<<53)-1):
    if type(value) is int and 0<=value<=maximum:return value
    return None


def _seconds(value):
    return float(value) if isinstance(value,(int,float)) and not isinstance(value,bool) and math.isfinite(value) and value>=0 else None


def _identity_seconds(value):
    observed=_seconds(value)
    if observed is None:return None
    return _number(round(observed*1_000_000))


def _processes(psutil,authorize,clock=time.monotonic):
    result=[];unavailable=0
    errors=(psutil.Error,OSError,ValueError,TypeError,AttributeError)
    pids=psutil.pids()
    for i,pid in enumerate(pids):
        if i%32==0:authorize()
        if _number(pid,(1<<32)-1) is None:unavailable+=1;continue
        try:
            proc=psutil.Process(pid)
            with proc.oneshot():
                started=_identity_seconds(_observed(proc.create_time,errors))
                name=_safe_text(_observed(proc.name,errors))
                status=_safe_text(_observed(proc.status,errors))
                memory=_observed(lambda:proc.memory_info().rss,errors)
                times=_observed(proc.cpu_times,errors)
                cpu=(times.user+times.system) if times is not None else None
                at=clock()
            # A vanished/reused PID is not an observation of its replacement.
            # If identity is unavailable retain only explicitly partial data.
            if started is not None:
                current=_identity_seconds(_observed(lambda:psutil.Process(pid).create_time(),errors))
                if current!=started:unavailable+=1;continue
            if started is None or name is None or status is None or memory is None or cpu is None:unavailable+=1
            result.append(Process(pid,started,name,status,_number(memory),_seconds(cpu),at))
        except errors:unavailable+=1
    return result,len(pids),unavailable


def _services(psutil,authorize):
    result=[];unavailable=0
    errors=(psutil.Error,OSError,ValueError,TypeError,NotImplementedError,AttributeError)
    try:services=psutil.win_service_iter()
    except errors:return result,False,0
    try:
        for i,service in enumerate(services):
            if i%16==0:authorize()
            try:
                name=_safe_text(service.name())
                if name is None:unavailable+=1;continue
                display=_safe_text(_observed(service.display_name,errors))
                status=_safe_text(_observed(service.status,errors))
                start_type=_safe_text(_observed(service.start_type,errors))
                pid=_number(_observed(service.pid,errors),(1<<32)-1)
                if display is None or status is None or start_type is None or pid is None:unavailable+=1
                result.append(Service(name,display,status,start_type,pid,time.time_ns()//1_000_000))
            except errors:unavailable+=1
    except errors:return result,False,unavailable+1
    return result,True,unavailable


def _join(first,second,services,logical):
    previous={(x.pid,x.started_us):x for x in first if x.started_us is not None}
    current={(x.pid,x.started_us):x for x in second if x.started_us is not None}
    stable={x.pid:x for key,x in current.items() if key in previous}
    linked={};service_rows=[]
    for service in services:
        running=stable.get(service.pid) if service.pid else None
        if running is not None:linked[running.pid,running.started_us]=linked.get((running.pid,running.started_us),0)+1
        service_rows.append({"name":service.name,"display_name":service.display_name,"status":service.status,
            "start_type":service.start_type,"pid":service.pid,"observed_ms":service.at_ms,
            "process_started_us":running.started_us if running is not None else None,
            "process_name":running.name if running is not None else None})
    process_rows=[]
    for sample in second:
        before=previous.get((sample.pid,sample.started_us))
        core=total=duration=None
        if before is not None and before.cpu_seconds is not None and sample.cpu_seconds is not None:
            elapsed=sample.at-before.at;delta=sample.cpu_seconds-before.cpu_seconds
            if elapsed>0 and delta>=0 and math.isfinite(elapsed) and math.isfinite(delta):
                measured=100*delta/elapsed
                if math.isfinite(measured):
                    duration=max(1,round(elapsed*1000));core=round(measured,3)
                    total=round(measured/logical,3) if logical else None
        process_rows.append({"pid":sample.pid,"started_us":sample.started_us,"name":sample.name,"status":sample.status,
            "memory":sample.memory,"cpu_core_percent":core,"cpu_total_percent":total,"cpu_sample_ms":duration,
            "linked_service_count":linked.get((sample.pid,sample.started_us),0)})
    return tuple(process_rows),tuple(service_rows)


def observe(scope,authorize):
    if os.name!="nt":raise HTTPException(503,"Actual Windows system inventory unavailable")
    try:import psutil
    except ImportError:raise HTTPException(503,"Installed Windows process observation unavailable") from None
    started=time.monotonic()
    first,_,_= _processes(psutil,authorize)
    services,available,service_unavailable=_services(psutil,authorize)
    authorize();time.sleep(.25);authorize()
    second,count,unavailable=_processes(psutil,authorize)
    logical=_number(psutil.cpu_count(logical=True),(1<<31)-1)
    if not logical:logical=None
    processes,service_rows=_join(first,second,services,logical)
    authorize()
    return Snapshot(scope,time.time_ns()//1_000_000,round((time.monotonic()-started)*1000),logical,
                    count,unavailable,available,service_unavailable,processes,service_rows,time.monotonic())


def _prune(now):
    for key,snapshot in list(_snapshots.items()):
        if now-snapshot.issued>TTL:_snapshots.pop(key,None)


def _validate(data):
    if data.view=="services" and data.sort not in ("name","state"):
        raise HTTPException(422,"Choose a supported service sort")
    if data.view=="processes" and data.sort not in ("cpu","memory","name"):
        raise HTTPException(422,"Choose a supported process sort")
    try:
        if "\0" in data.query:raise ValueError()
        data.query.encode("utf-8")
    except (ValueError,UnicodeError):raise HTTPException(422,"Invalid literal filter") from None
    pid=getattr(data,"pid",None);started=getattr(data,"started_us",None)
    if (pid is None)!=(started is None):raise HTTPException(422,"Exact observed process identity required")


def _rows(snapshot,data):
    _validate(data)
    query=data.query.casefold()
    pid=getattr(data,"pid",None);started=getattr(data,"started_us",None)
    selected=[]
    for row in snapshot.processes if data.view=="processes" else snapshot.services:
        if pid is not None:
            identity=row["started_us"] if data.view=="processes" else row["process_started_us"]
            if row["pid"]!=pid or identity!=started:continue
        names=(row["name"],) if data.view=="processes" else (row["name"],row["display_name"])
        if query and not any(query in value.casefold() for value in names if value is not None):continue
        selected.append(row)
    if data.view=="processes":
        def order(row):
            key=row["cpu_core_percent"] if data.sort=="cpu" else row["memory"] if data.sort=="memory" else None
            if data.sort=="name":return (row["name"] is None,(row["name"] or "").casefold(),row["pid"])
            return (key is None,-key if key is not None else 0,row["pid"])
    else:
        def order(row):
            return ((row["status"] is None,(row["status"] or "").casefold()) if data.sort=="state" else (False,""),
                    (row["display_name"] or row["name"]).casefold(),row["name"])
    return sorted(selected,key=order)


def _page(ticket,snapshot,data):
    rows=_rows(snapshot,data);offset=getattr(data,"offset",0)
    if offset>len(rows):raise HTTPException(409,"Original inventory page unavailable")
    output=[]
    for row in rows[offset:offset+PAGE]:
        if len(json.dumps(output+[row],ensure_ascii=False).encode("utf-8"))>PAGE_BYTES:break
        output.append(row)
    if not output and offset<len(rows):raise HTTPException(422,"Observed inventory row exceeds transport extent")
    end=offset+len(output)
    return {"snapshot":ticket,"observed_ms":snapshot.observed_ms,"duration_ms":snapshot.duration_ms,
            "logical_cpus":snapshot.logical_cpus,"process_count":snapshot.process_count,
            "process_unavailable":snapshot.process_unavailable,"services_available":snapshot.services_available,
            "service_count":len(snapshot.services),"service_unavailable":snapshot.service_unavailable,
            "view":data.view,"sort":data.sort,"query":data.query,"offset":offset,"matched":len(rows),
            "pid":getattr(data,"pid",None),"started_us":getattr(data,"started_us",None),
            "items":output,"next":end if end<len(rows) else None,"read_only":True}


def start(data,authorization,authority):
    scope=_scope(data,authorization,authority);_validate(data)
    def authorize():
        if _scope(data,authorization,authority)!=scope:raise HTTPException(409,"Original pairing changed")
    snapshot=observe(scope,authorize)
    ticket=secrets.token_hex(16);row=_page(ticket,snapshot,data);authorize()
    with _guard:
        _prune(time.monotonic())
        if len(_snapshots)>=LIMIT:_snapshots.pop(min(_snapshots,key=lambda key:_snapshots[key].issued),None)
        _snapshots[ticket]=snapshot
    return row


def page(data,authorization,authority):
    scope=_scope(data,authorization,authority)
    with _guard:
        _prune(time.monotonic());snapshot=_snapshots.get(data.snapshot)
    if snapshot is None or snapshot.scope!=scope:raise HTTPException(409,"Original Windows inventory expired; refresh")
    row=_page(data.snapshot,snapshot,data)
    if _scope(data,authorization,authority)!=scope:raise HTTPException(409,"Original pairing changed")
    return row
