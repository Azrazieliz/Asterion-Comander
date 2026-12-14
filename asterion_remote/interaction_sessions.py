"""Persistent authorized Asterion Control-side multi-step interaction sessions.

One ChatGPT request starts a bounded worker on Windows; subsequent UI actions,
waits, assertions and captures run without a per-gesture ChatGPT or GitHub turn.
The operator can inspect progress, cancel and stop. This is deterministic
execution of an explicit plan, not an autonomous screen-reading AI.
"""
from __future__ import annotations
import hashlib
import hmac
import json
import re
import threading
import time
import uuid
from concurrent.futures import ThreadPoolExecutor
from typing import Any, Literal
from fastapi import HTTPException
from pydantic import BaseModel, Field, model_validator

from .phone_bridge import PhoneInput, load, require_current_pairing, request as phone_request
from . import session_journal
from .replay_policy import exact_view_postconditions
from .diagnostic_core import try_record

_PARTNER_PACKAGE=re.compile(r"[A-Za-z][A-Za-z0-9_]*(?:\.[A-Za-z][A-Za-z0-9_]*){1,12}")
_PARTNER_ACTION=re.compile(r"[a-z][a-z0-9_.-]{0,79}")
_PARTNER_REQUEST=re.compile(r"[A-Za-z0-9][A-Za-z0-9_.:-]{7,99}")
_PARTNER_PENDING={"accepted","queued","running","in_progress","paused","ready","cancel_requested"}


class WorkflowOccurrenceCancelled(PermissionError):
    """The owner retired this scheduled occurrence, not its completed work."""


class PartnerOutcomeUnknown(RuntimeError):
    """The original operation may have been submitted. Never send it again."""


class PartnerDisposition(ValueError):
    def __init__(self,state):
        super().__init__("Partner operation "+state.replace("_"," "))
        self.state=state


def _valid_partner_package(value):
    return isinstance(value,str) and len(value)<=180 and _PARTNER_PACKAGE.fullmatch(value) is not None


class Step(BaseModel):
    kind: Literal["input","wait","assert_text","capture","health","window","assert_window","assert_package","await_package","assert_view",
                  "partner_invoke","await_partner_operation","assert_partner_capability"]
    device: Literal["phone","pc"] | None = None
    payload: dict[str,Any] = Field(default_factory=dict)
    wait_ms: int = Field(default=0,ge=0,le=10000)
    text: str | None = Field(default=None,max_length=300)
    depends_on: list[int] | None = Field(default=None,max_length=79)

    @model_validator(mode="after")
    def check(self):
        if self.kind in ("assert_text","assert_window","assert_package","await_package") and not self.text:raise ValueError("Expected text required")
        if self.kind=="input" and not self.payload:raise ValueError("Input payload required")
        if self.kind=="assert_view":
            if self.payload.get("action")!="observe_view":raise ValueError("Exact visible view assertion required")
            PhoneInput(**self.payload)
        elif self.kind=="input" and self.payload.get("action") in ("click_view","observe_view"):
            if self.payload.get("action")!="click_view":raise ValueError("Use assert_view for observation")
            PhoneInput(**self.payload)
        if self.kind=="partner_invoke":
            pkg,action,data=(self.payload.get(name) for name in ("package","action","arguments"))
            preflight=self.payload.get("capability_step")
            supported_keys=({"package","action","arguments"},{"package","action","arguments","capability_step"})
            if (set(self.payload) not in supported_keys or not _valid_partner_package(pkg) or
                ("capability_step" in self.payload and
                 (type(preflight) is not int or preflight<0 or preflight not in (self.depends_on or []))) or
                not isinstance(action,str) or not _PARTNER_ACTION.fullmatch(action) or not isinstance(data,dict) or
                len(json.dumps(data,ensure_ascii=False,separators=(",",":"),allow_nan=False).encode("utf-8"))>4096 or
                self.wait_ms or self.text is not None):
                raise ValueError("Exact signed partner action and arguments required")
        elif self.kind=="assert_partner_capability":
            p=self.payload
            if (set(p)!={"package","action","intent","module","authority_revision"} or
                not _valid_partner_package(p.get("package")) or
                any(not isinstance(p.get(k),str) or not _PARTNER_ACTION.fullmatch(p[k]) for k in ("action","intent")) or
                not isinstance(p.get("module"),str) or (p["module"] and not _PARTNER_ACTION.fullmatch(p["module"])) or
                not isinstance(p.get("authority_revision"),str) or not re.fullmatch(r"[a-f0-9]{64}",p["authority_revision"]) or
                self.wait_ms or self.text is not None):
                raise ValueError("Exact reviewed partner capability and authority revision required")
        elif self.kind=="await_partner_operation":
            p=self.payload
            explicit=(set(p)=={"package","request_id"} and _valid_partner_package(p.get("package")) and
                      isinstance(p.get("request_id"),str) and _PARTNER_REQUEST.fullmatch(p["request_id"]))
            dependent=(set(p)=={"from_step"} and type(p["from_step"]) is int and
                       p["from_step"]>=0 and p["from_step"] in (self.depends_on or []))
            if not (explicit or dependent) or self.wait_ms<100 or self.text is not None:
                raise ValueError("Exact operation, declared dependency or bounded wait required")
        if self.kind=="wait" and not self.wait_ms:raise ValueError("Wait duration required")
        return self

class SessionRequest(BaseModel):
    device: Literal["phone","pc","mixed"]
    steps: list[Step] = Field(min_length=1,max_length=80)
    timeout_s: int = Field(default=120,ge=2,le=300)
    stop_on_error: bool = True
    # Exact repeated requests return the original receipt, never repeat taps.
    request_id: str | None = Field(default=None,min_length=8,max_length=100,
        pattern=r"^[A-Za-z0-9][A-Za-z0-9_.:-]{7,99}\z")

    @model_validator(mode="after")
    def check(self):
        if self.device=="mixed" and any(step.device is None for step in self.steps):
            raise ValueError("Mixed sessions require each step to name its device")
        if self.device!="mixed" and any(step.device not in (None,self.device) for step in self.steps):
            raise ValueError("Step device conflicts with session device")
        for i,step in enumerate(self.steps):
            target=step.device or self.device
            if (step.kind in ("assert_package","await_package","assert_view","partner_invoke","await_partner_operation","assert_partner_capability") or
                step.kind=="input" and step.payload.get("action")=="click_view") and target!="phone":
                raise ValueError("Android package assertion requires phone target")
            dependencies=step.depends_on or []
            if len(set(dependencies))!=len(dependencies) or any(not 0<=index<i for index in dependencies):
                raise ValueError("Step dependencies must identify distinct preceding steps")
            if step.kind=="partner_invoke" and "capability_step" in step.payload:
                check=self.steps[step.payload["capability_step"]]
                if (check.kind!="assert_partner_capability" or
                    any(step.payload[name]!=check.payload[name] for name in ("package","action"))):
                    raise ValueError("Partner invocation must depend on its own capability assertion")
            if step.kind=="await_partner_operation" and "from_step" in step.payload:
                launch=self.steps[step.payload["from_step"]]
                if launch.kind!="partner_invoke" or (launch.device or self.device)!="phone":
                    raise ValueError("Partner observation must name a preceding phone invocation")
        observed_launches={step.payload["from_step"] for step in self.steps
                           if step.kind=="await_partner_operation" and "from_step" in step.payload}
        if any(step.kind=="partner_invoke" and i not in observed_launches for i,step in enumerate(self.steps)):
            raise ValueError("A partner invocation needs an exact dependent completion check")
        return self

_guard=threading.RLock()
_pool=ThreadPoolExecutor(max_workers=3,thread_name_prefix="asterion-interaction")
_jobs: dict[str,dict] = {}
_cancels: dict[str,threading.Event] = {}

_TERMINAL=frozenset(("completed","cancelled","failed","timed_out","outcome_unknown"))

def update(key: str,**kw):
    # Serialize the live and durable transition. A delayed running update
    # must never overwrite an accepted cancellation or terminal receipt.
    with _guard:
        row=_jobs[key]
        if row["state"] in _TERMINAL:return
        requested=kw.get("state")
        if row["state"]=="cancelling":
            if requested in ("queued","running"):kw.pop("state",None)
            elif requested=="completed":kw["state"]="cancelled"
        row.update(kw)
        row["updated_at"]=time.time()
        results=list(row.get("results",[]))
        safe={"state":row["state"],"current_step":row.get("current_step",0),
              "completed_steps":sum(bool(r.get("ok")) for r in results),
              "failed_steps":sum(not bool(r.get("ok")) for r in results),
              "elapsed_ms":row.get("elapsed_ms"),
              "failure_class":str(row.get("error") or "").split(":",1)[0][:60]}
        # Persist in transition order; evidence failure must not replay
        # an already dispatched operation.
        try:
            session_journal.progress(key,**safe)
        except Exception:
            try_record("control_failure",component="session_receipts",severity="warning",
                       state="failed",attributes={"reason":"receipt_write_failed"})

def flatten_ui(node,found):
    if not isinstance(node,dict):return
    for field in ("text","description"):
        if isinstance(node.get(field),str) and node[field]:
            found.append(node[field])
    for child in node.get("children",[]):flatten_ui(child,found)

def perform(step: Step,device: str,*,expected_pairing=None):
    """Run one explicitly approved step through the original primary WSS bridge.

    The previous implementation used paired private-LAN HTTP directly and
    failed on cellular. Reuse the existing no-duplicate/unknown-outcome logic
    in phone_bridge.request; never make this session a second transport engine.
    """
    def paired_request(*args,**kwargs):
        if expected_pairing is not None:kwargs["expected_pairing"]=expected_pairing
        return phone_request(*args,**kwargs)
    kind=step.kind
    if kind=="wait":
        return {"wait_ms":step.wait_ms}
    if device=="phone":
        if kind in ("input","assert_view"):
            data=PhoneInput(**step.payload).model_dump(exclude_none=True)
            try:
                resp=paired_request("/input","POST",data,timeout=9.0)
                result=resp.json()
            except (ValueError,TypeError) as exc:
                if kind=="input":raise HTTPException(503,"Phone command outcome unknown: invalid acknowledgement") from exc
                raise
            if not isinstance(result,dict) or type(result.get("ok")) is not bool:
                if kind=="input":raise HTTPException(503,"Phone command outcome unknown: invalid acknowledgement")
                raise AssertionError("Exact visible view was not verified")
            if not result["ok"]:raise RuntimeError("Phone rejected the exact authorized action or observation")
            if kind=="assert_view":return {"verified":True,"package":data["expected_package"],"view_id":data["view_id"]}
            if data["action"]=="click_view":
                return {"ok":True,"action":"click_view","target_state_verified":False}
            return {"ok":True,"action":data["action"]}
        if kind=="health":
            value=paired_request("/health",timeout=8.0).json()
            return {"ok":bool(value.get("ok")),"accessible":value.get("accessible"),
                    "capture":value.get("capture"),"battery":value.get("battery")}
        if kind in ("assert_package","await_package"):
            deadline=time.monotonic()+min(8.0,max(.1,step.wait_ms/1000
                if step.wait_ms else 3.0))
            last=""
            while True:
                remaining=deadline-time.monotonic()
                if remaining<=0:
                    raise AssertionError("Android package observation deadline elapsed")
                timeout=8.0 if kind=="assert_package" else min(8.0,remaining)
                last=paired_request("/ui",timeout=timeout).json().get("foreground_package","")
                if last==step.text:
                    return {"expected_package":step.text,
                            "observed_package":last,"verified":True}
                if kind=="assert_package" or time.monotonic()>=deadline:
                    raise AssertionError("Android package mismatch; expected "
                                         +step.text+" got "+str(last)[:100])
                time.sleep(max(0,min(.08,deadline-time.monotonic())))
        if kind=="assert_text":
            contents=[]
            flatten_ui(paired_request("/ui",timeout=8.0).json().get("root"),contents)
            expected=step.text.casefold()
            if not any(expected in value.casefold() for value in contents):
                raise AssertionError("Expected text is not visible: "+step.text)
            return {"matched":step.text,"visible":True}
        if kind=="capture":
            frame=paired_request("/screen",timeout=12.0).content
            if not frame:
                raise RuntimeError("Consented native frame unavailable")
            return {"bytes":len(frame),"sha256":hashlib.sha256(frame).hexdigest()}
    else:
        from . import app as remote
        if kind in ("window","assert_window"):
            from .desktop_observe import foreground
            if kind=="window":
                state=foreground()
                return dict(state,ok=bool(state.get("available")))
            deadline=time.monotonic()+min(5.0,max(0.1,step.wait_ms/1000 if step.wait_ms else 3.0))
            state=foreground()
            while time.monotonic()<deadline and (not state.get("available") or
                    step.text.casefold() not in state.get("title","").casefold()):
                time.sleep(0.1)
                state=foreground()
            if not state.get("available") or step.text.casefold() not in state.get("title","").casefold():
                raise AssertionError("Foreground window does not contain expected title: "+step.text)
            return state
        if kind=="input":
            arg=remote.DesktopInput(**step.payload)
            result=remote.desktop_input(arg)
            if not result.get("ok"):raise RuntimeError("Windows input was not confirmed")
            return {"ok":True,"action":arg.action}
        if kind=="health":
            h=remote.health()
            return {"ok":bool(h.get("ok")),"host":h.get("host")}
        if kind=="capture":
            frame=remote.screenshot(monitor=step.payload.get("monitor",1),quality=68).body
            if not frame:raise RuntimeError("Native Windows frame unavailable")
            return {"bytes":len(frame),"sha256":hashlib.sha256(frame).hexdigest()}
        if kind=="assert_text":
            raise ValueError("Windows screen text assertions are unavailable; use capture comparison")
    raise ValueError("Unsupported step kind")

def _exact_partner_receipt(response,package,operation_id):
    try:row=response.json()
    except (ValueError,TypeError) as exc:raise PartnerOutcomeUnknown("Partner returned an unreadable receipt") from exc
    if not isinstance(row,dict) or row.get("package")!=package or row.get("request_id")!=operation_id:
        raise PartnerOutcomeUnknown("Partner receipt identity could not be verified")
    status=row.get("status")
    if row.get("dispatch_attempted") is False and row.get("retry_safe") is True:
        raise PartnerDisposition("not_dispatched")
    detail=row.get("result")
    if not isinstance(status,str) or not isinstance(detail,dict) or detail.get("request_id")!=operation_id or detail.get("status")!=status:
        raise PartnerOutcomeUnknown("Partner did not confirm the exact requested operation")
    if status in ("failed","rejected","cancelled"):
        raise PartnerDisposition(status)
    if row.get("ok") is not True:
        raise PartnerOutcomeUnknown("Partner did not confirm the exact requested operation")
    return status


def _partner_pairing_digest(pairing):
    token=pairing.get("token") if isinstance(pairing,dict) else None
    if not isinstance(token,str) or not 32<=len(token)<=512:return None
    return hashlib.sha256(b"Asterion workflow partner phone v1\x00"+token.encode("utf-8")).hexdigest()


def reconcile_partner_reference(ident,index):
    reference=session_journal.partner_reference_authority(ident,index)
    if reference is None:raise HTTPException(404,"No exact workflow operation to observe")
    result={"step_index":index,"package":reference["package"],"request_id":reference["request_id"],
            "last_retained_state":reference["state"],"verification":"retained_step_receipt_only",
            "workflow_resumed":False,"replay_allowed":False}
    if reference["state"] in ("completed","failed","rejected","cancelled","not_dispatched"):
        return result
    pairing=load()
    observed=_partner_pairing_digest(pairing)
    if observed is None or not hmac.compare_digest(observed,reference["pairing_digest"] or ""):
        raise HTTPException(409,"The original paired phone is unavailable; no status request was sent")
    try:
        response=phone_request("/app-bridge/operation","POST",
            {"package":reference["package"],"request_id":reference["request_id"],"cancel":False},
            timeout=8.0,expected_pairing=pairing)
        try:state=_exact_partner_receipt(response,reference["package"],reference["request_id"])
        except PartnerDisposition as exc:
            if exc.state=="not_dispatched":return result
            state=exc.state
        if state not in _PARTNER_PENDING|{"completed","failed","rejected","cancelled"}:
            return result
        retained=session_journal.record_partner_reference(ident,index,reference["package"],reference["request_id"],state)
    except PartnerOutcomeUnknown:
        return result
    # Observe only the exact existing operation. Never resume the session,
    # even if this lookup establishes that the partner has completed.
    if retained!=state:
        return {**result,"last_retained_state":retained,
                "verification":"conflicting_partner_terminal_receipt" if state not in _PARTNER_PENDING
                else "retained_step_receipt_only"}
    return {**result,"last_retained_state":retained,"observed_state":state,
            "verification":"exact_partner_observation"}


def _perform_partner(step,key,index,results,pairing,cancel,deadline,authority_check):
    # Use the current phone bridge and its original AppBridge signer, approval,
    # package version and capability checks. No shell, Android input, or fallback
    # intent can stand in for an unsupported partner action.
    def authorize():
        if cancel.is_set():raise InterruptedError("Workflow cancelled before partner request")
        if authority_check is not None:authority_check()
        if time.monotonic()>=deadline:raise TimeoutError("Partner observation deadline expired")
    p=step.payload
    if step.kind=="assert_partner_capability":
        authorize()
        reply=phone_request("/app-bridge/capabilities","POST",{"package":p["package"]},
            timeout=min(8.0,max(.5,deadline-time.monotonic())),expected_pairing=pairing).json()
        authorize()
        if (not isinstance(reply,dict) or reply.get("package")!=p["package"] or reply.get("protocol")!="asterion.v1" or
                reply.get("ok") is not True or reply.get("owner_approved") is not True or
                reply.get("capabilities_available") is not True or
                reply.get("authority_revision")!=p["authority_revision"]):
            raise PermissionError("Reviewed partner authority changed or is unavailable")
        actions=reply.get("actions")
        if not isinstance(actions,list) or len(actions)>80:
            raise PermissionError("Partner capability manifest is invalid")
        found=[item for item in actions if isinstance(item,dict) and item.get("name")==p["action"]]
        if len(found)!=1 or found[0].get("intent")!=p["intent"] or found[0].get("module","")!=p["module"]:
            raise PermissionError("Reviewed partner action is absent or ambiguous")
        return {"package":p["package"],"action":p["action"],"authority_revision":p["authority_revision"],
                "verified":True}
    if step.kind=="partner_invoke":
        package=p["package"]
        operation_id="ctl-"+key+"-"+str(index+1)
        authorize()
        digest=_partner_pairing_digest(pairing)
        if digest is None:raise PermissionError("Original paired phone identity not established")
        session_journal.record_partner_reference(key,index,package,operation_id,"reserved",pairing_digest=digest)
        # A stop after admission and before dispatch is a definite local
        # non-dispatch. A process loss after admission can never be replayed.
        try:authorize()
        except Exception:
            session_journal.record_partner_reference(key,index,package,operation_id,"not_dispatched")
            raise
        try:
            payload={"package":package,"request_id":operation_id,"action":p["action"],"payload":p["arguments"]}
            if "capability_step" in p:
                payload["expected_authority_revision"]=results[p["capability_step"]]["observation"]["authority_revision"]
            # A dedicated route cannot be interpreted as an unpinned
            # invocation by an older installed phone agent.
            route="/app-bridge/invoke-pinned" if "capability_step" in p else "/app-bridge/invoke"
            response=phone_request(route,"POST",payload,
                timeout=min(11.0,max(.5,deadline-time.monotonic())),expected_pairing=pairing)
            status=_exact_partner_receipt(response,package,operation_id)
            if status!="completed" and status not in _PARTNER_PENDING:
                raise PartnerOutcomeUnknown("Partner did not confirm an admitted action")
            retained=session_journal.record_partner_reference(key,index,package,operation_id,status)
            if retained!=status:raise PartnerOutcomeUnknown("Partner acknowledgement disagrees with the retained receipt")
        except PartnerDisposition as exc:
            try:
                retained=session_journal.record_partner_reference(key,index,package,operation_id,exc.state)
                if retained!=exc.state:raise ValueError("Conflicting original partner disposition")
            except Exception as journal_error:
                raise PartnerOutcomeUnknown("Partner disposition could not be made durable") from journal_error
            raise
        except Exception as exc:
            try:session_journal.record_partner_reference(key,index,package,operation_id,"outcome_unknown")
            except Exception:pass  # The earlier durable claim remains.
            raise PartnerOutcomeUnknown("Partner dispatch acknowledgement unavailable") from exc
        return {"package":package,"request_id":operation_id,"status":status,
                "completion_verified":status=="completed"}
    if "from_step" in p:
        previous=results[p["from_step"]]["observation"]
        package,operation_id=previous["package"],previous["request_id"]
    else:package,operation_id=p["package"],p["request_id"]
    end=min(deadline,time.monotonic()+step.wait_ms/1000)
    while True:
        authorize()
        remaining=end-time.monotonic()
        if remaining<=0:raise TimeoutError("Exact partner completion was not observed")
        # This is read-only status, not cancellation or replay of invoke.
        response=phone_request("/app-bridge/operation","POST",
            {"package":package,"request_id":operation_id,"cancel":False},
            timeout=min(6.0,max(.5,remaining)),expected_pairing=pairing)
        try:status=_exact_partner_receipt(response,package,operation_id)
        except PartnerDisposition as exc:
            if "from_step" in p and exc.state!="not_dispatched":
                retained=session_journal.record_partner_reference(key,p["from_step"],package,operation_id,exc.state)
                if retained!=exc.state:raise PartnerOutcomeUnknown("Partner failure disagrees with the retained receipt") from exc
            raise
        if status=="completed" and "from_step" in p:
            # Keep the actual terminal outcome even when a late reply cannot
            # authorize the workflow to take another step or complete.
            retained=session_journal.record_partner_reference(key,p["from_step"],package,operation_id,status)
            if retained!=status:raise PartnerOutcomeUnknown("Partner completion disagrees with the retained receipt")
        authorize()
        if time.monotonic()>=end:raise TimeoutError("Partner reply arrived after the observation deadline")
        if status=="completed":
            return {"package":package,"request_id":operation_id,"status":status,"completion_verified":True}
        if status not in _PARTNER_PENDING:raise PartnerOutcomeUnknown("Unexpected partner workflow state")
        cancel.wait(max(0,min(.35,end-time.monotonic())))


_PAIRING_NOT_CAPTURED=object()

def needs_phone(request):
    return request.device=="phone" or any(step.device=="phone" for step in request.steps)

def worker(key: str,request: SessionRequest,cancel:threading.Event,expected_pairing=_PAIRING_NOT_CAPTURED,
           authority_check=None):
    started=time.monotonic()
    deadline=started+request.timeout_s
    try:
        if cancel.is_set():
            update(key,state="cancelled",current_step=0);return
        update(key,state="running")
        if cancel.is_set():
            update(key,state="cancelled",current_step=0);return
        pairing=None
        if needs_phone(request):
            pairing=load() if expected_pairing is _PAIRING_NOT_CAPTURED else expected_pairing
            if pairing is None:
                update(key,state="failed",error="Phone not paired at admission");return
            try:require_current_pairing(pairing)
            except HTTPException:
                update(key,state="failed",error="Phone pairing changed before execution");return
        results=[]
        first_error=None
        postconditions=exact_view_postconditions(request.model_dump(mode="json",exclude_none=True))

        def still_authorized(index):
            if authority_check is None:return True
            try:authority_check()
            except WorkflowOccurrenceCancelled:
                update(key,state="cancelled",current_step=index,error="WorkflowOccurrenceCancelled");return False
            except (PermissionError,TimeoutError) as refused:
                update(key,state="failed",current_step=index,error=str(refused));return False
            except Exception:
                update(key,state="failed",current_step=index,error="WorkflowAuthorityUnavailable");return False
            return True
        for i,step in enumerate(request.steps):
            if cancel.is_set():
                update(key,state="cancelled",current_step=i)
                return
            if time.monotonic()>=deadline:
                update(key,state="timed_out",error="Session time budget exhausted")
                return
            if not still_authorized(i):return
            step_started=time.perf_counter()
            result={"index":i,"kind":step.kind,"device":step.device or request.device,"ok":False}
            outcome_unknown=False
            input_reserved=False
            try:
                if any(not results[previous]["ok"] for previous in (step.depends_on or [])):
                    result["error"]="Required preceding step did not verify"
                    result["skipped"]=True
                else:
                    if step.kind=="wait":
                        wake_at=time.monotonic()+step.wait_ms/1000
                        while time.monotonic()<min(wake_at,deadline):
                            remaining=max(0,min(wake_at,deadline)-time.monotonic())
                            if cancel.wait(remaining if authority_check is None else min(.25,remaining)):
                                update(key,state="cancelled",current_step=i);return
                            if not still_authorized(i):return
                        if wake_at>deadline:
                            update(key,state="timed_out",current_step=i,error="Session time budget exhausted")
                            return
                        observation={"wait_ms":step.wait_ms}
                    else:
                        # Recheck at the dispatch boundary after dependency
                        # and workflow bookkeeping. Do not recall or replay a
                        # mutation once it actually crosses that boundary.
                        if authority_check is not None and not still_authorized(i):return
                        if cancel.is_set():
                            update(key,state="cancelled",current_step=i);return
                        if step.kind in ("partner_invoke","await_partner_operation","assert_partner_capability"):
                            observation=_perform_partner(step,key,i,results,pairing,cancel,deadline,authority_check)
                        else:
                            if step.kind=="input":
                                session_journal.reserve_input(key,i,result["device"],postconditions.get(i))
                                input_reserved=True
                                # SQLite reservation may block. Do not rely on
                                # authority sampled before it.
                                if not still_authorized(i):
                                    session_journal.record_input_outcome(key,i,"not_dispatched")
                                    return
                                if cancel.is_set() or time.monotonic()>=deadline:
                                    session_journal.record_input_outcome(key,i,"not_dispatched")
                                    update(key,state="cancelled" if cancel.is_set() else "timed_out",
                                           current_step=i,error="Input withheld before dispatch")
                                    return
                            if result["device"]=="phone":
                                observation=perform(step,"phone",expected_pairing=pairing)
                            else:observation=perform(step,result["device"])
                    result["observation"]=observation
                    result["ok"]=observation.get("ok",True) is not False and observation.get("verified",True) is not False
                    if input_reserved:
                        # Even a failed acknowledgement may follow execution.
                        # Never infer a negative side effect from an error.
                        session_journal.record_input_outcome(key,i,"acknowledged" if result["ok"] else "outcome_unknown")
                        input_reserved=False
                        if not result["ok"]:outcome_unknown=True
                    if step.kind=="assert_view" and result["ok"] and observation.get("verified") is True:
                        session_journal.verify_input_postcondition(key,i)
                    if not result["ok"]:
                        result["error"]="Step did not verify its expected state"
            except WorkflowOccurrenceCancelled:
                update(key,state="cancelled",current_step=i,error="WorkflowOccurrenceCancelled");return
            except Exception as e:
                result["error"]=type(e).__name__+": "+str(e)[:200]
                outcome_unknown=input_reserved or isinstance(e,PartnerOutcomeUnknown) or (
                    step.kind=="input" and isinstance(e,HTTPException) and
                    "outcome unknown" in str(e.detail).lower().replace("_"," "))
                if input_reserved:
                    try:session_journal.record_input_outcome(key,i,"outcome_unknown")
                    except Exception:pass  # retained reservation itself is uncertainty
                    result["ok"]=False
            result["elapsed_ms"]=round((time.perf_counter()-step_started)*1000,1)
            results.append(result)
            update(key,current_step=i+1,results=results.copy())
            if outcome_unknown:
                update(key,state="outcome_unknown",error=result["error"]);return
            # A stop during the last in-flight step must not turn into a
            # successful completion or rearm a recurring automation.
            # Preserve the actual step receipt, even if it completed after
            # cancellation; cancellation never implies rollback.
            if cancel.is_set():
                update(key,state="cancelled",elapsed_ms=round((time.monotonic()-started)*1000,1));return
            if not result["ok"]:
                first_error=first_error or result["error"]
                if request.stop_on_error:
                    update(key,state="failed",error=first_error);return
            if time.monotonic()>deadline:
                update(key,state="timed_out",error="Session time budget exhausted");return
        if not still_authorized(len(request.steps)):return
        if cancel.is_set():
            update(key,state="cancelled",elapsed_ms=round((time.monotonic()-started)*1000,1));return
        update(key,state="failed" if first_error else "completed",error=first_error,
               elapsed_ms=round((time.monotonic()-started)*1000,1))
    finally:
        with _guard:
            _cancels.pop(key,None)

def start(data:SessionRequest,*,expected_phone_pairing=None,authority_check=None,plan_mac=None):
    try:
        previous=session_journal.reserve_if_new(data.request_id,plan_mac=plan_mac)
    except session_journal.SessionIdentityConflict as exc:
        raise HTTPException(409,str(exc)) from exc
    except ValueError as exc:
        raise HTTPException(422,str(exc)) from exc
    if previous is not None:
        return {"id":previous["id"],"state":previous["state"],
                "device":previous["device"],"steps_total":previous["steps_total"],
                "reused":True,"replay_allowed":False,
                "status_path":"/api/v1/sessions/"+previous["id"]}
    pairing=None
    if needs_phone(data):
        pairing=load() if expected_phone_pairing is None else require_current_pairing(expected_phone_pairing)
        if pairing is not None:pairing=dict(pairing)
    with _guard:
        # The durable SQLite journal preserves terminal receipts across
        # restarts. Bound live in-memory state without touching active jobs.
        if len(_jobs)>200:
            old=sorted((job for job in _jobs.values() if
                        job["state"] not in ("queued","running","cancelling")),
                       key=lambda job:job.get("updated_at",0))
            for item in old[:max(0,len(_jobs)-120)]:
                _jobs.pop(item["id"],None)
                _cancels.pop(item["id"],None)
        if sum(1 for j in _jobs.values() if j["state"] in ("queued","running","cancelling"))>=3:
            raise HTTPException(429,"Maximum concurrent control sessions reached")
        ident=uuid.uuid4().hex
        try:receipt,reused=session_journal.reserve(ident,data.device,len(data.steps),data.request_id,plan_mac=plan_mac)
        except session_journal.SessionIdentityConflict as exc:
            raise HTTPException(409,str(exc)) from exc
        if reused:
            return {"id":receipt["id"],"state":receipt["state"],
                    "device":receipt["device"],"steps_total":receipt["steps_total"],
                    "reused":True,"replay_allowed":False,
                    "status_path":"/api/v1/sessions/"+receipt["id"]}
        _jobs[ident]={"id":ident,"state":"queued","device":data.device,
                      "steps_total":len(data.steps),"current_step":0,"results":[],
                      "error":None,"created_at":time.time(),"updated_at":time.time()}
        cancel=threading.Event()
        _cancels[ident]=cancel
    try:
        _pool.submit(worker,ident,data,cancel,pairing,authority_check)
    except RuntimeError as exc:
        # The reserved command was never submitted. Do not retain an
        # apparently queued job or try to submit it a second time.
        with _guard:
            update(ident,state="failed",error="Worker unavailable before dispatch")
            _cancels.pop(ident,None)
        raise HTTPException(503,"Interaction worker unavailable; receipt retained") from exc
    try_record("session_created",component="interaction_sessions",state="queued",
               operation_id=ident,attributes={"stage":"execution","worker_limit":3})
    return {"id":ident,"state":"queued","device":data.device,
            "steps_total":len(data.steps),"reused":False,"replay_allowed":False,
            "status_path":"/api/v1/sessions/"+ident}

def status(key:str):
    with _guard:
        if key in _jobs:
            result=_jobs[key].copy()
            result["partner_operations"]=session_journal.partner_references(key)
            result["input_receipts"]=session_journal.input_references(key)
            return result
    persisted=session_journal.get(key)
    if persisted is not None:
        # Previous worker crashed or restarted. Its actions may have executed.
        # Never falsely present the old status as a live, re-runnable job.
        return {**persisted,"partner_operations":session_journal.partner_references(key),
                "input_receipts":session_journal.input_references(key)}
    raise HTTPException(404,"Unknown control session")

def cancel(key:str):
    with _guard:
        if key not in _jobs:
            prior=session_journal.get(key)
            if prior is None:raise HTTPException(404,"Unknown control session")
            return {"ok":False,"state":prior["state"],"reason":"not_running_in_current_worker"}
        if _jobs[key]["state"]=="cancelling":
            return {"ok":True,"state":"cancelling"}
        if _jobs[key]["state"] not in ("queued","running"):
            return {"ok":False,"state":_jobs[key]["state"]}
        event=_cancels.get(key)
        if event is None:return {"ok":False,"state":_jobs[key]["state"],"reason":"worker_not_available"}
        event.set()
        update(key,state="cancelling")
        return {"ok":True,"state":"cancelling"}
