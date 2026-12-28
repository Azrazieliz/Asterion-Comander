"""Local command interface over the actual generated state transaction program."""
import argparse
import hmac
import hashlib
import json
import secrets
import sqlite3
from pathlib import Path
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from interfaces import shape
from system import run
from state_store import step

BASE = Path(__file__).resolve().parent
SCHEMA = json.loads((BASE / "state_contract_interface.json").read_text(encoding="utf-8"))
INTERACTION = None
COMPONENTS = {}
if SCHEMA.get("interactionPlanDigest"):
    raw_plan = (BASE / "state_contract_interaction_plan.json").read_bytes()
    if hashlib.sha256(raw_plan).hexdigest() != SCHEMA["interactionPlanSourceSha256"]:
        raise ValueError("exact original interaction plan source changed")
    INTERACTION = json.loads(raw_plan)
    if INTERACTION["digest"] != SCHEMA["interactionPlanDigest"] or INTERACTION["body"]["actualSourceGeneratedComponentManifest"] != SCHEMA["interactionComponentManifest"]:
        raise ValueError("original generated route manifest changed")
    for row in SCHEMA["interactionComponentManifest"]:
        name = row["path"]
        if not name.startswith("ui_views/") or name.count("/") != 1 or ".." in name:
            raise ValueError("original route module source path invalid")
        COMPONENTS["/"+name] = row["sha256"]

def exact_json(raw):
    def pairs(items):
        result = {}
        for key, value in items:
            if key in result:
                raise ValueError("duplicate exact JSON key")
            result[key] = value
        return result
    def reject(_):
        raise ValueError("nonfinite JSON value")
    return json.loads(raw, object_pairs_hook=pairs, parse_constant=reject)

def current(path):
    if not Path(path).exists():
        return None
    if SCHEMA["storage"] == "json":
        return exact_json(Path(path).read_text(encoding="utf-8"))
    conn = sqlite3.connect(Path(path).resolve().as_uri() + "?mode=ro", uri=True)
    try:
        table = conn.execute("SELECT 1 FROM sqlite_master WHERE type='table' AND name='control_workflow_state'").fetchone()
        if table is None:
            return None
        row = conn.execute("SELECT revision,state_json FROM control_workflow_state WHERE id=1").fetchone()
        if row is None:
            return None
        state = exact_json(row[1])
        if state["revision"] != row[0]:
            raise ValueError("durable original state revision mismatch")
        return state
    finally:
        conn.close()

def state_pin(state):
    if state is None:
        return None
    raw = json.dumps(state, ensure_ascii=False, allow_nan=False, sort_keys=True, separators=(",",":")).encode("utf-8")
    return hashlib.sha256(raw).hexdigest()

def request(path, body):
    if not isinstance(body, dict) or set(body) - {"command", "initialState", "selectedStatePin"} or "command" not in body:
        raise ValueError("exact original command and optional explicit initial state required")
    state = current(path)
    if "selectedStatePin" in body and state_pin(state) != body["selectedStatePin"]:
        raise ValueError("Selected record state changed; review the current original record again")
    if state is None:
        if "initialState" not in body or not shape(SCHEMA["stateShape"], body["initialState"]):
            raise ValueError("explicit typed initial state required")
        state = {"data": body["initialState"], "revision": 0, "receipts": []}
    return {"state": state, "command": body["command"]}

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--state", required=True, help="Explicit original durable storage path")
    parser.add_argument("--port", type=int, default=8765)
    opts = parser.parse_args()
    state_path = str(Path(opts.state).resolve())
    token = secrets.token_urlsafe(32)
    origin = f"http://127.0.0.1:{opts.port}"
    queue = None
    if SCHEMA.get("asyncCommands"):
        from state_contract_queue import CommandQueue
        queue = CommandQueue(state_path, run, step, request)
        queue.start()
    class Handler(BaseHTTPRequestHandler):
        def trusted_host(self):
            return self.headers.get("Host") in (f"127.0.0.1:{opts.port}", f"localhost:{opts.port}")
        def reply(self, body, code=200, mime="application/json; charset=utf-8"):
            raw = body if isinstance(body, bytes) else json.dumps(body, ensure_ascii=False, allow_nan=False).encode("utf-8")
            self.send_response(code)
            self.send_header("Content-Type", mime)
            self.send_header("Content-Length", str(len(raw)))
            self.send_header("Cache-Control", "no-store")
            self.send_header("X-Content-Type-Options", "nosniff")
            self.send_header("Content-Security-Policy", "default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; connect-src 'self'; object-src 'none'; base-uri 'none'")
            self.end_headers()
            self.wfile.write(raw)
        def do_GET(self):
            if not self.trusted_host():
                return self.reply({"error":"local host required"}, 403)
            try:
                if self.path == "/schema":
                    return self.reply({"schema":SCHEMA, "session":token,"interaction":INTERACTION})
                if self.path == "/state":
                    state = current(state_path)
                    return self.reply({"state":state,"statePin":state_pin(state),"revisionText":None if state is None else str(state["revision"])})
                if self.path.startswith("/jobs/") and queue is not None:
                    return self.reply(queue.observe(self.path[len("/jobs/"):]))
                if self.path in COMPONENTS:
                    raw = (BASE / self.path[1:]).read_bytes()
                    if hashlib.sha256(raw).hexdigest() != COMPONENTS[self.path]:
                        raise ValueError("exact original interaction source module changed")
                    return self.reply(raw,mime="text/javascript; charset=utf-8")
                name = {"/":"state_contract_ui.html", "/ui.js":"state_contract_ui.js"}.get(self.path)
                if name is None or INTERACTION is None:
                    return self.reply({"error":"not found"},404)
                return self.reply((BASE / name).read_bytes(),mime="text/javascript; charset=utf-8" if name.endswith(".js") else "text/html; charset=utf-8")
            except Exception as error:
                return self.reply({"error":str(error)},400)
        def do_POST(self):
            if not self.trusted_host() or self.headers.get("Origin") not in (None, origin) or not hmac.compare_digest(self.headers.get("X-Asterion-Session",""),token):
                return self.reply({"error":"exact local interface session required"},403)
            if self.path != "/command" or self.headers.get_content_type() != "application/json":
                return self.reply({"error":"original command JSON required"},400)
            try:
                length = int(self.headers.get("Content-Length","0"))
                if not 0 < length <= 16 * 1024 * 1024:
                    raise ValueError("original command transport extent exceeded")
                body = exact_json(self.rfile.read(length).decode("utf-8"))
                if queue is not None:
                    return self.reply(queue.submit(body),202)
                result = step(state_path, request(state_path,body),run,"state")
                return self.reply({"result":result,"revisionText":str(result["state"]["revision"]),"status":result["status"]})
            except Exception as error:
                return self.reply({"error":str(error)},400)
    server = ThreadingHTTPServer(("127.0.0.1",opts.port),Handler)
    print(origin,flush=True)
    try:
        server.serve_forever()
    finally:
        server.server_close()
        if queue is not None:
            queue.stop()

if __name__ == "__main__":
    main()
