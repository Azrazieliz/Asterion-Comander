"""Foreground-only Windows UI Automation observation and one exact action.

The fixed built-in .NET UIA helper accepts only typed JSON. A scoped,
short-lived owner-context ticket identifies the observed foreground, runtime
path and action-relevant state. It is not a shell command or a permission.
"""
from __future__ import annotations

from dataclasses import dataclass
import hashlib
import json
import os
from pathlib import Path
import re
import secrets
import subprocess
import threading
import time
from typing import Literal

from fastapi import HTTPException
from pydantic import BaseModel, ConfigDict, Field, model_validator

PAGE=16
TICKET_TTL=90.0
ACTION_TTL=30.0
MAX_TICKETS=2048
RUNTIME=re.compile(r"-?[0-9]+(?:,-?[0-9]+)*\Z")
ACTIONS={"focus","invoke","toggle","set_value"}
_guard=threading.RLock()


class Observe(BaseModel):
    model_config=ConfigDict(extra="forbid")
    ticket:str|None=Field(default=None,pattern=r"^[a-f0-9]{32}$")
    after:str|None=Field(default=None,pattern=r"^[a-f0-9]{32}$")

    @model_validator(mode="after")
    def exact_cursor(self):
        if self.after is not None and self.ticket is None:
            raise ValueError("A semantic page cursor requires its parent ticket")
        return self


class Action(BaseModel):
    model_config=ConfigDict(extra="forbid")
    ticket:str=Field(pattern=r"^[a-f0-9]{32}$")
    action:Literal["focus","invoke","toggle","set_value"]
    value:str|None=Field(default=None,max_length=131072)

    @model_validator(mode="after")
    def exact_action(self):
        if (self.action=="set_value")!=(self.value is not None):
            raise ValueError("Only a value assignment accepts its explicit text")
        return self


@dataclass(frozen=True)
class _Ticket:
    scope:str
    window:dict
    path:tuple[str,...]
    pin:str
    actions:tuple[str,...]
    issued:float


_tickets:dict[str,_Ticket]={}


def _scope(authorization:str)->str:
    if not isinstance(authorization,str) or not authorization.startswith("Bearer "):
        raise HTTPException(401,"Original Windows authorization required")
    return hashlib.sha256(authorization[7:].encode("utf-8")).hexdigest()


def _runtime(value):
    return isinstance(value,str) and 1<=len(value)<=2048 and RUNTIME.fullmatch(value) is not None


def _window(row):
    if (not isinstance(row,dict) or set(row)!={"hwnd","pid","process_started","runtime"}
            or not isinstance(row["hwnd"],str) or not re.fullmatch(r"[1-9][0-9]{0,19}",row["hwnd"])
            or type(row["pid"]) is not int or row["pid"]<1
            or not isinstance(row["process_started"],str) or not re.fullmatch(r"[1-9][0-9]{0,19}",row["process_started"])
            or not _runtime(row["runtime"])):
        raise HTTPException(502,"Windows foreground identity unavailable")
    return dict(row)


def _node(row):
    keys={"runtime","pin","pid","name","automation_id","truncated","control_type",
          "enabled","offscreen","password","actions","toggle","children"}
    if (not isinstance(row,dict) or set(row)!=keys or not _runtime(row["runtime"])
            or not isinstance(row["pin"],str) or not re.fullmatch(r"[a-f0-9]{64}",row["pin"])
            or type(row["pid"]) is not int or row["pid"]<1
            or any(not isinstance(row[k],str) or len(row[k])>1024 for k in ("name","automation_id","control_type"))
            or any(type(row[k]) is not bool for k in ("truncated","enabled","offscreen","password","children"))
            or not isinstance(row["actions"],list) or any(not isinstance(a,str) or a not in ACTIONS for a in row["actions"])
            or len(set(row["actions"]))!=len(row["actions"])
            or row["toggle"] not in (None,"On","Off","Indeterminate")
            or ("toggle" in row["actions"])!=(row["toggle"] is not None)):
        raise HTTPException(502,"Windows semantic element evidence invalid")
    if row["password"] and (row["name"] or row["automation_id"] or row["actions"]):
        raise HTTPException(502,"Protected Windows semantic element refused")
    if (row["offscreen"] or not row["enabled"]) and row["actions"]:
        raise HTTPException(502,"Unavailable Windows control cannot authorize input")
    return dict(row)


def _invoke(request):
    if os.name!="nt":
        raise HTTPException(503,"Windows UI Automation requires the interactive Windows worker")
    try:
        # Windows' original fixed .NET client, not a model-selected script.
        system=Path(os.environ["SystemRoot"]).resolve(strict=True)
        executable=system/"System32/WindowsPowerShell/v1.0/powershell.exe"
        helper=Path(__file__).with_name("windows_semantic_ui.ps1").resolve(strict=True)
        if not executable.is_file() or not helper.is_file():raise OSError("UIA helper unavailable")
        result=subprocess.run([str(executable),"-NoLogo","-NoProfile","-NonInteractive","-File",str(helper)],
            input=json.dumps(request,ensure_ascii=False,allow_nan=False).encode("utf-8"),
            stdout=subprocess.PIPE,stderr=subprocess.PIPE,timeout=10,
            creationflags=getattr(subprocess,"CREATE_NO_WINDOW",0),shell=False)
        if result.returncode!=0 or len(result.stdout)>256*1024:
            raise OSError("UIA helper rejected")
        return json.loads(result.stdout.decode("utf-8-sig"))
    except (OSError,ValueError,KeyError,UnicodeError,subprocess.TimeoutExpired) as exc:
        # The helper's timeout cannot prove an already invoked pattern did not
        # run. Never automatically repeat a semantic action.
        code=409 if request.get("mode")=="action" else 503
        raise HTTPException(code,"Windows semantic operation unconfirmed; inspect foreground before retrying") from exc


def _prune(now):
    for key,row in list(_tickets.items()):
        if now-row.issued>TICKET_TTL:_tickets.pop(key,None)


def _lookup(key,scope,*,for_action=False):
    with _guard:
        now=time.monotonic();_prune(now)
        ticket=_tickets.get(key)
        if ticket is None or ticket.scope!=scope or (for_action and now-ticket.issued>ACTION_TTL):
            raise HTTPException(409,"Windows semantic selection expired; observe the current foreground again")
        return ticket


def _publish(scope,window,rows):
    now=time.monotonic()
    with _guard:
        _prune(now)
        # Renewable working set only: never invent a permanent tree ceiling.
        while len(_tickets)+len(rows)>MAX_TICKETS:
            oldest=min(_tickets,key=lambda key:_tickets[key].issued)
            _tickets.pop(oldest)
        result=[]
        for row,locator in rows:
            token=secrets.token_hex(16)
            _tickets[token]=_Ticket(scope,window,locator,row["pin"],tuple(row["actions"]),now)
            # No runtime locator, internal identity fingerprint or credentials
            # leak through the UI-facing receipt. The worker alone interprets
            # its opaque semantic tickets.
            public={k:v for k,v in row.items() if k not in ("runtime","pin")}
            result.append({"ticket":token,**public})
        return result


def observe(data:Observe,authorization,*,engine=None):
    engine=engine or _invoke
    scope=_scope(authorization)
    parent=_lookup(data.ticket,scope) if data.ticket else None
    after=_lookup(data.after,scope) if data.after else None
    if after is not None:
        if parent is None or after.window!=parent.window or not after.path or after.path[:-1]!=parent.path:
            raise HTTPException(409,"Windows semantic page cursor changed")
    result=engine({"mode":"observe","window":parent.window if parent else None,
                   "path":list(parent.path) if parent else [],"pin":parent.pin if parent else None,
                   "after":after.path[-1] if after else None,"page_size":PAGE})
    if not isinstance(result,dict) or result.get("kind")!="observation":
        raise HTTPException(409,"Windows foreground changed or semantic observation unavailable")
    window=_window(result.get("window"));row=_node(result.get("parent"))
    path=parent.path if parent else ()
    if (parent and (window!=parent.window or row["pin"]!=parent.pin or
                    row["runtime"]!=(path[-1] if path else window["runtime"]))) or (
            not parent and row["runtime"]!=window["runtime"]):
        raise HTTPException(409,"Windows semantic foreground or parent changed")
    items=result.get("children")
    if (not isinstance(items,list) or len(items)>PAGE or type(result.get("more")) is not bool
            or result["more"] and not items):raise HTTPException(502,"Windows semantic page invalid")
    children=[_node(item) for item in items]
    if len({r["runtime"] for r in children})!=len(children) or any(
            r["runtime"]==row["runtime"] or r["runtime"] in path for r in children):
        raise HTTPException(502,"Windows accessibility identities conflict")
    public=_publish(scope,window,[(row,path)]+[(r,path+(r["runtime"],)) for r in children])
    return {"ok":True,"window":{"pid":window["pid"],"foreground_bound":True},
            "parent":public[0],"children":public[1:],
            "next_after":public[-1]["ticket"] if result["more"] else None,
            "source":"windows_ui_automation_control_view","pixel_fallback_used":False}


def action(data:Action,authorization,*,engine=None):
    engine=engine or _invoke
    scope=_scope(authorization)
    with _guard:
        ticket=_lookup(data.ticket,scope,for_action=True)
        if data.action not in ticket.actions:
            raise HTTPException(409,"Selected Windows semantic action was not observed")
        # A potentially consequential pattern call consumes its exact ticket
        # before dispatch. A lost receipt cannot be replayed under this token.
        _tickets.pop(data.ticket,None)
    result=engine({"mode":"action","window":ticket.window,"path":list(ticket.path),
                   "pin":ticket.pin,"action":data.action,"value":data.value})
    if (not isinstance(result,dict) or result.get("kind")!="action"
            or result.get("submitted") is not True or type(result.get("effect_verified")) is not bool
            or result.get("observed_toggle") not in (None,"On","Off","Indeterminate")):
        raise HTTPException(409,"Windows semantic action refused or unconfirmed; observe again, no replay")
    if data.action=="invoke" and result["effect_verified"]:
        raise HTTPException(502,"Windows invocation cannot prove its application effect")
    return {"ok":True,"submitted":True,"effect_verified":result["effect_verified"],
            "observed_toggle":result.get("observed_toggle"),
            "source":"windows_ui_automation","pixel_fallback_used":False}
