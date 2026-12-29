import argparse
import hmac
import json
import math
import secrets
import sqlite3
import threading
from collections import OrderedDict
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from interfaces import shape

BASE = Path(__file__).resolve().parent
PLAN = json.loads((BASE / "application_ui_plan.json").read_text(encoding="utf-8"))
MODE = PLAN["runtimeMode"]
if MODE == "state" and PLAN["stateContract"] != json.loads((BASE / "event_journal_contract.json").read_text(encoding="utf-8")):
    raise ValueError("exact state UI contract identity mismatch")
if MODE == "reactive" and PLAN["reactiveContract"] != json.loads((BASE / "reactive_source_architecture.json").read_text(encoding="utf-8")):
    raise ValueError("exact reactive source UI contract identity mismatch")
if PLAN.get("inverseContract") and PLAN["inverseContract"] != json.loads((BASE / "source_inverse_architecture.json").read_text(encoding="utf-8")):
    raise ValueError("exact inverse source UI contract identity mismatch")

def exact_json(text):
    if not isinstance(text, str): raise ValueError("exact JSON text required")
    def unique(rows):
        result={}
        for key,value in rows:
            if key in result: raise ValueError("duplicate exact JSON field")
            result[key]=value
        return result
    def finite(text):
        n=float(text)
        if not math.isfinite(n):raise ValueError("finite JSON number required")
        return n
    def integer(text):
        n=int(text)
        if not -(1<<63)<=n<(1<<64):raise ValueError("original JSON integer extent")
        return n
    return json.loads(text,object_pairs_hook=unique,parse_float=finite,parse_int=integer,parse_constant=lambda x: (_ for _ in ()).throw(ValueError("finite JSON number required")))

def typed(spec, value):
    k = spec["kind"]
    if k in ("integer", "unsignedInteger"):
        if not isinstance(value, str) or not value.lstrip("-").isdigit():
            raise ValueError("exact decimal integer required")
        n = int(value)
        lo=spec.get("minimum",0 if k=="unsignedInteger" else -(1<<63))
        hi=spec.get("maximum",(1<<64)-1 if k=="unsignedInteger" else (1<<63)-1)
        if not lo<=n<=hi: raise ValueError("original integer extent")
        return n
    if k == "number":
        n=exact_json(value)
        if type(n) not in (int,float): raise ValueError("exact JSON number required")
        return n
    if k == "union":
        if not isinstance(value,dict) or set(value)!={"branch","value"} or type(value["branch"]) is not int:
            raise ValueError("explicit original representation alternative required")
        i=value["branch"]
        if not 0<=i<len(spec["options"]):raise ValueError("unknown representation alternative")
        return typed(spec["options"][i],value["value"])
    if k == "record":
        if not isinstance(value,dict) or not isinstance(value.get("fields"),dict): raise ValueError("named record required")
        rows=value["fields"]
        if any(key not in spec["fields"] for key in rows):raise ValueError("unknown named record field")
        result={key:typed(s,rows[key]) for key,s in spec["fields"].items() if key in rows}
        if spec.get("additional"):
            extras=exact_json(value.get("additional","{}"))
            if not isinstance(extras,dict) or any(k in spec["fields"] for k in extras):raise ValueError("additional record field conflicts with declared fields")
            result.update(extras)
        return result
    if k == "array":
        if not isinstance(value, list): raise ValueError("array required")
        return [typed(spec["items"], x) for x in value]
    if k == "any":
        return exact_json(value)
    return value

def display(value):
    # JSON browser numbers cannot carry every original i64. Human-visible
    # state is exact decimal text; operation input is decoded by typed().
    if type(value) is int: return str(value)
    if type(value) is list: return [display(v) for v in value]
    if type(value) is dict: return {k: display(v) for k,v in value.items()}
    return value

REACTIVE_CACHE=OrderedDict()
REACTIVE_CACHE_LOCK=threading.Lock()
def reactive_session(args,identity):
    from reactive_session import ReactiveSession
    if not isinstance(identity,str) or not identity.strip():raise ValueError("explicit original draft identity required")
    with REACTIVE_CACHE_LOCK:
        key=(args.db,identity)
        if key not in REACTIVE_CACHE:REACTIVE_CACHE[key]=ReactiveSession(args.db,identity)
        REACTIVE_CACHE.move_to_end(key)
        while len(REACTIVE_CACHE)>args.draft_cache_sessions:REACTIVE_CACHE.popitem(last=False)
        return REACTIVE_CACHE[key]

INVERSE_PREVIEWS=OrderedDict()
INVERSE_LOCK=threading.RLock()
def inverse_dispatch(args,action,body):
    from source_inverse_session import InversePreview
    identity=body["session"]
    if not isinstance(identity,str) or not identity.strip():raise ValueError("explicit original inverse preview identity required")
    work=body["maxExpansions"];pending=body["maxPending"]
    if not isinstance(work,str) or not work.isdigit() or not isinstance(pending,str) or not pending.isdigit():raise ValueError("explicit inverse resource quantum required")
    draft=reactive_session(args,identity).inspect() if MODE=="reactive" else None
    with INVERSE_LOCK:
        key=(args.db,identity);existing=INVERSE_PREVIEWS.get(key)
        if action=="inverse-start":
            source=PLAN["inverseContract"];fields=source["actualOriginalInputShape"]["fields"];roles={r["id"]:r["actualOriginalOutputShape"] for r in source["actualSourceConstraintComponents"]}
            base=draft["draft"] if draft is not None else {k:typed(fields[k],v) for k,v in body["base"].items()}
            goals=[{"role":g["role"],"equals":typed(roles[g["role"]],g["equals"])} for g in body["goals"]]
            domains={k:[typed(fields[k],v) for v in rows] for k,rows in body["domains"].items()};preview=InversePreview();view=preview.start(base,goals,domains,int(work),int(pending));INVERSE_PREVIEWS[key]=(preview,draft["revision"] if draft else None)
        elif action=="inverse-resume":
            if existing is None:raise ValueError("original inverse preview no longer retained; start a new one")
            preview,revision=existing
            if draft is not None and revision!=draft["revision"]:raise ValueError("original draft changed; start a new inverse preview")
            view=preview.resume(int(work),int(pending))
        else:raise ValueError("unknown original inverse preview operation")
        INVERSE_PREVIEWS.move_to_end(key)
        while len(INVERSE_PREVIEWS)>args.draft_cache_sessions:INVERSE_PREVIEWS.popitem(last=False)
    return {"session":identity,**(draft or {}),"inversePreview":view}

def dispatch(args, action, body):
    if action in ("inverse-start","inverse-resume") and PLAN.get("inverseContract"):return inverse_dispatch(args,action,body)
    if MODE == "reactive":
        session=body["session"];draft=reactive_session(args,session)
        if action=="inspect":return {"session":session,**draft.inspect()}
        if action=="patch-draft":
            revision=body["expectedRevision"]
            if not isinstance(revision,str) or not revision.isdigit():raise ValueError("exact original draft revision required")
            raw=body["set"];fields=PLAN["publicInput"]["fields"]
            if not isinstance(raw,dict) or any(k not in fields for k in raw):raise ValueError("unknown original reactive draft input role")
            changes={k:typed(fields[k],v) for k,v in raw.items()}
            return {"session":session,**draft.patch({"expectedRevision":int(revision),"set":changes,"remove":body["remove"]})}
        raise ValueError("unknown original reactive source operation")

    if MODE == "state":
        from event_journal import EventJournal
        session=body["session"]
        if not isinstance(session,str) or not session.strip():raise ValueError("explicit existing or new session identity required")
        journal=EventJournal(args.db)
        if action=="initialize":
            state=typed(PLAN["stateContract"]["stateShape"],body["state"])
            journal.initialize(session,state)
            return {"session":session,**journal.snapshot(session,True)}
        if action=="inspect":return {"session":session,**journal.snapshot(session,True)}
        if action in ("goal-preview-start","goal-preview-resume"):
            planner=PLAN["stateContract"].get("actualOriginalGoalPreviewSourcePlan",{})
            if planner.get("actualGeneratedSourcePlanningTransport")!="python":raise ValueError("original source goal planner unavailable")
            from state_goal_preview import start,resume
            raw=body.get("expansions")
            if not isinstance(raw,str) or not raw.isdigit():raise ValueError("explicit positive search work quantum required")
            quantum=int(raw);manifest=planner["actualSourcePlannerManifest"]
            if action=="goal-preview-start":
                paths=manifest["actualExactDeclaredGoalProjectionRoles"];ops={r["actualCommandIdentity"]:r["actualOriginalTypedArguments"] for r in manifest["actualOriginalCommandInterfaces"]}
                predicates={r["actualGoalIdentity"]:r for r in manifest.get("actualSourceBooleanGoalConditions",[])}
                goals=[{"path":r["path"],"equals":typed(paths[r["path"]],r["equals"])} if "path" in r else {"predicate":r["predicate"],"arguments":typed(predicates[r["predicate"]]["actualOriginalTypedArguments"],r["arguments"]),"equals":r["equals"]} for r in body["goal"]]
                request={"goal":goals,"events":[{"operation":r["operation"],"arguments":typed(ops[r["operation"]],r["arguments"])} for r in body["events"]]}
                preview=start(args.db,session,request,quantum)
            else:preview=resume(args.db,body["preview"],quantum,session)
            return {"session":session,**journal.snapshot(session,True),"goalPreview":preview}
        if action in ("submit-event","preview-event"):
            op=next((r for r in PLAN["stateContract"]["actualOriginalCommandInterfaces"] if r["actualCommandIdentity"]==body["operation"]),None)
            if op is None:raise ValueError("unknown original source operation")
            arguments=typed(op["actualOriginalTypedArguments"],body["arguments"])
            if not shape(op["actualOriginalTypedArguments"],arguments):raise ValueError("original command argument mismatch")
            snapshot=journal.snapshot(session,True)
            event={"operation":body["operation"],"arguments":arguments}
            if action=="preview-event":
                from system import run
                result=run({"state":snapshot["state"],"event":event})
                return {"session":session,**snapshot,"preview":{"revision":snapshot["version"],"proposedState":result["state"],"result":result["result"],"persisted":False}}
            identity=body["eventIdentity"]
            if not isinstance(identity,str) or not identity.strip():raise ValueError("explicit event identity required")
            journal.submit(session,identity,event)
            return {"session":session,**journal.snapshot(session,True)}
        if action=="process-independent":
            import asyncio
            workers=body["workers"]
            if type(workers) is not int:raise ValueError("explicit integer worker width required")
            result=asyncio.run(journal.process_independent_async(session,workers))
            return {"session":session,"lastOperation":result,**journal.snapshot(session,True)}
        if action in ("process","process-background"):
            if action=="process-background":
                import asyncio
                result=asyncio.run(journal.process_one_async(session))
            else:result=journal.process_one(session)
            return {"session":session,"lastOperation":result,**journal.snapshot(session,True)}
        raise ValueError("unknown original state lifecycle operation")
    if action == "submit":
        value = typed(PLAN["publicInput"], body["input"])
        if not shape(PLAN["publicInput"], value): raise ValueError("original input interface mismatch")
    if MODE == "pure":
        if action != "submit": raise ValueError("unknown source operation")
        from source_program import solve
        result = solve(value)
        if not shape(PLAN["publicOutput"], result): raise ValueError("original result interface mismatch")
        return {"result": result, "jobStatus": "completed"}
    if MODE == "async":
        import async_workflow as workflow
        if action == "submit":
            state = workflow.submit(args.db, value)
            return workflow.command(args.db, state["job"], workflow.make_event(state, "inspect"))
        job = body["job"]
        state = workflow.read(args.db, job)
        if action == "inspect": return workflow.command(args.db, job, workflow.make_event(state, "inspect"))
        if body.get("revision") != str(state["revision"]): raise ValueError("stale displayed revision; refresh")
        if action == "run":
            # User-initiated local pure computation, independent of any web
            # connector authorization; the scheduler commits with lease/CAS.
            return workflow.work_once(args.db, job, "ui-" + secrets.token_hex(16), args.lease_ms)
        if action == "cancel" and PLAN["cancelAvailable"]:
            return workflow.command(args.db, job, workflow.make_event(state, "cancel"))
        if action == "amend" and PLAN.get("inputAmendmentAvailable"):
            # The typed UI submits only intentionally changed original
            # fields. Unchanged values, including optional nested records
            # and exact large integers, are retained directly from the
            # persisted source input rather than round-tripped through JS.
            fields=PLAN["publicInput"]["fields"]
            changes=body.get("changes",{})
            removed=body.get("remove",[])
            optional=set(PLAN["publicInput"].get("optionalFields",[]))
            if not isinstance(changes,dict) or not isinstance(removed,list) or len(set(removed))!=len(removed) or any(k not in fields for k in changes) or any(k not in optional for k in removed) or set(changes)&set(removed):
                raise ValueError("invalid original source field amendment")
            corrected=dict(state["input"])
            for k,raw in changes.items(): corrected[k]=typed(fields[k],raw)
            for k in removed: corrected.pop(k,None)
            if not shape(PLAN["publicInput"],corrected): raise ValueError("corrected input does not match original source type")
            return workflow.command(args.db,job,workflow.make_event(state,"amend-input",replacement_input=corrected))
        raise ValueError("unknown original lifecycle operation")
    if MODE == "service":
        from service_graph_runtime import Journal
        journal = Journal(args.db)
        try:
            if action == "submit":
                ident = journal.submit(value)
                return {"job": ident, "serviceState": journal.status(ident)}
            ident = body["job"]
            if action == "inspect": return {"job": ident, "serviceState": journal.status(ident)}
            if action == "prepare":
                r = journal.prepare(ident, body["stage"])
                return {"job": ident, "review": r, "serviceState": journal.status(ident)}
            if action == "approve":
                # Exact displayed original request digest only. This action
                # records review; the service worker is a separate explicit
                # operator invocation and not available through HTTP.
                r = journal.approve(ident, body["stage"], body["digest"])
                return {"job": ident, "reviewResult": r, "serviceState": journal.status(ident)}
            if action == "finish":
                r = journal.finish(ident)
                return {"job": ident, "result": r, "serviceState": journal.status(ident)}
            if action == "cancel":
                r = journal.cancel(ident)
                return {"job": ident, "cancelResult": r, "serviceState": journal.status(ident)}
            raise ValueError("unknown service operation")
        finally: journal.db.close()
    raise ValueError("unresolved runtime mode")

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--db")
    parser.add_argument("--port", type=int, default=8765)
    parser.add_argument("--lease-ms", type=int, default=30000)
    parser.add_argument("--draft-cache-sessions", type=int, default=16)
    args = parser.parse_args()
    if MODE not in ("pure","inverse") and not args.db: parser.error("explicit local durable database path required")
    if args.lease_ms <= 0 or args.draft_cache_sessions<=0 or not 1 <= args.port <= 65535: parser.error("invalid explicit runtime settings")
    token = secrets.token_urlsafe(32)
    class Handler(BaseHTTPRequestHandler):
        def send(self, code, data, kind):
            self.send_response(code)
            self.send_header("Content-Type", kind)
            self.send_header("Cache-Control", "no-store")
            self.send_header("X-Content-Type-Options", "nosniff")
            self.send_header("Content-Security-Policy", "default-src 'self'; frame-ancestors 'none'; base-uri 'none'")
            self.send_header("Content-Length", str(len(data)))
            self.end_headers(); self.wfile.write(data)
        def json(self, code, value):
            self.send(code, json.dumps(value,ensure_ascii=False,allow_nan=False).encode(), "application/json; charset=utf-8")
        def same_host(self):
            return self.headers.get("Host") in (f"127.0.0.1:{args.port}", f"localhost:{args.port}")
        def do_GET(self):
            if not self.same_host(): return self.json(403,{"error":"local host required"})
            if self.path == "/plan": return self.json(200, {"plan":PLAN, "token":token})
            assets = {"/":("index.html","text/html"),"/ui.js":("ui.js","application/javascript"),"/style.css":("style.css","text/css")}
            if self.path not in assets: return self.json(404,{"error":"unknown route"})
            path, kind = assets[self.path]
            self.send(200,(BASE/"application_ui"/path).read_bytes(),kind+"; charset=utf-8")
        def do_POST(self):
            if not self.same_host() or not hmac.compare_digest(self.headers.get("X-Local-Application-Token",""),token):
                return self.json(403,{"error":"local application request not admitted"})
            if not self.path.startswith("/operation/"): return self.json(404,{"error":"unknown operation"})
            try:
                n=int(self.headers.get("Content-Length","0"))
                if not 0<n<=2*1024*1024: raise ValueError("request extent")
                body=json.loads(self.rfile.read(n))
                self.json(200,display(dispatch(args,self.path.removeprefix("/operation/"),body)))
            except (ValueError, KeyError, TypeError, RuntimeError, sqlite3.Error) as exc: self.json(400,{"error":str(exc)})
    ThreadingHTTPServer(("127.0.0.1",args.port),Handler).serve_forever()
if __name__ == "__main__": main()
