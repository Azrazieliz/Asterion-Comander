import argparse
import hmac
import json
import secrets
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from interfaces import shape

BASE = Path(__file__).resolve().parent
PLAN = json.loads((BASE / "application_ui_plan.json").read_text(encoding="utf-8"))
MODE = PLAN["runtimeMode"]

def typed(spec, value):
    k = spec["kind"]
    if k == "integer":
        if not isinstance(value, str) or not value.lstrip("-").isdigit():
            raise ValueError("exact decimal integer required")
        n = int(value)
        if not -(1 << 63) <= n < (1 << 63): raise ValueError("signed integer extent")
        return n
    if k == "record":
        if not isinstance(value, dict): raise ValueError("named record required")
        return {key: typed(s, value[key]) for key, s in spec["fields"].items() if key in value}
    if k == "array":
        if not isinstance(value, list): raise ValueError("array required")
        return [typed(spec["items"], x) for x in value]
    if k == "any":
        if not isinstance(value, str): raise ValueError("exact JSON text required")
        return json.loads(value)
    return value

def display(value):
    # JSON browser numbers cannot carry every original i64. Human-visible
    # state is exact decimal text; operation input is decoded by typed().
    if type(value) is int: return str(value)
    if type(value) is list: return [display(v) for v in value]
    if type(value) is dict: return {k: display(v) for k,v in value.items()}
    return value

def dispatch(args, action, body):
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
    args = parser.parse_args()
    if MODE != "pure" and not args.db: parser.error("explicit local durable database path required")
    if args.lease_ms <= 0 or not 1 <= args.port <= 65535: parser.error("invalid explicit runtime settings")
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
            except (ValueError, KeyError, TypeError, RuntimeError) as exc: self.json(400,{"error":str(exc)})
    ThreadingHTTPServer(("127.0.0.1",args.port),Handler).serve_forever()
if __name__ == "__main__": main()
