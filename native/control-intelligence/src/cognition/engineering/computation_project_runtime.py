"""Exact generated computation lifecycle. No external service or repository effects."""
import argparse, hashlib, hmac, json, math, secrets, sqlite3, threading, time
from contextlib import contextmanager
from pathlib import Path
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from interfaces import shape
from source_program import solve

BASE=Path(__file__).resolve().parent
def strict(text):
    def pairs(rows):
        out={}
        for k,v in rows:
            if k in out: raise ValueError("Duplicate original input field")
            out[k]=v
        return out
    def real(t):
        result=float(t)
        if not math.isfinite(result): raise ValueError("Nonfinite original number")
        return result
    return json.loads(text,object_pairs_hook=pairs,parse_float=real,parse_constant=lambda _:(_ for _ in ()).throw(ValueError("Nonfinite original number")))
def wire(x): return json.dumps(x,ensure_ascii=False,allow_nan=False,sort_keys=True,separators=(",",":"))
PLAN=strict((BASE/"computation_project_contract.json").read_text(encoding="utf-8"))
for path,pin in PLAN["actualBackendSourceFiles"].items():
    if hashlib.sha256((BASE/path).read_bytes()).hexdigest()!=pin: raise ValueError("Original generated source identity changed: "+path)
PIN=PLAN["sourceProgramDigest"]

class Store:
    def __init__(self,path):
        self.path=path
        self.wake=threading.Event()
        with self.open() as db:
            db.execute("PRAGMA journal_mode=WAL")
            db.execute("CREATE TABLE IF NOT EXISTS project_identity (slot INTEGER PRIMARY KEY CHECK(slot=1), digest TEXT NOT NULL)")
            db.execute("INSERT OR IGNORE INTO project_identity VALUES (1,?)",(PIN,))
            if db.execute("SELECT digest FROM project_identity WHERE slot=1").fetchone()[0]!=PIN: raise ValueError("Stored project belongs to different generated computation")
            db.execute("""CREATE TABLE IF NOT EXISTS runs(
                id TEXT PRIMARY KEY, input TEXT NOT NULL, result TEXT, error TEXT,
                status TEXT NOT NULL, created INTEGER NOT NULL, updated INTEGER NOT NULL, prior_run TEXT REFERENCES runs(id))""")
            if not any(row["name"]=="prior_run" for row in db.execute("PRAGMA table_info(runs)")):
                db.execute("ALTER TABLE runs ADD COLUMN prior_run TEXT REFERENCES runs(id)")
            # Pure source execution has no external effects. Recovery may safely
            # retry an interrupted run, and cancellation never invents success.
            db.execute("UPDATE runs SET status='queued', updated=? WHERE status='running'",(int(time.time()),))
            db.execute("UPDATE runs SET status='cancelled', updated=? WHERE status='cancelling'",(int(time.time()),))
    @contextmanager
    def open(self):
        db=sqlite3.connect(self.path,timeout=30)
        db.row_factory=sqlite3.Row
        db.execute("PRAGMA foreign_keys=ON")
        try:
            with db: yield db
        finally: db.close()
    def row(self,row):
        if row is None: return None
        return {"id":row["id"],"input":strict(row["input"]),"status":row["status"],"result":None if row["result"] is None else strict(row["result"]),"error":row["error"],"created":row["created"],"updated":row["updated"],"priorRun":row["prior_run"]}
    def submit(self,identity,value,prior_run=None):
        if not isinstance(identity,str) or not identity or len(identity)>128: raise ValueError("Explicit run identity required")
        if not shape(PLAN["input"],value): raise ValueError("Original typed input mismatch")
        if PLAN.get("trustedPriorRunResume") and value.get("checkpoint") is not None and prior_run is None:
            raise ValueError("A resumed search must use the exact checkpoint from a stored original run")
        payload=wire(value);now=int(time.time())
        with self.open() as db:
            db.execute("BEGIN IMMEDIATE")
            existing=db.execute("SELECT * FROM runs WHERE id=?",(identity,)).fetchone()
            if existing is not None:
                if existing["input"]!=payload or existing["prior_run"]!=prior_run: raise ValueError("Existing run identity has different original input or source checkpoint lineage")
                return self.row(existing)
            db.execute("INSERT INTO runs(id,input,result,error,status,created,updated,prior_run) VALUES (?,?,NULL,NULL,'queued',?,?,?)",(identity,payload,now,now,prior_run))
        self.wake.set()
        return self.inspect(identity)
    def resume(self,previous,identity,work_limit):
        if not PLAN.get("trustedPriorRunResume"): raise ValueError("Original project has no checkpoint-resumable interface")
        if type(work_limit) is not int or work_limit<=0: raise ValueError("Positive explicit original exploration work extent required")
        prior=self.inspect(previous)
        if prior["status"]!="completed" or not isinstance(prior["result"],dict) or prior["result"].get("complete") is not False or prior["result"].get("checkpoint") is None:
            raise ValueError("Stored original run has no incomplete resumable search")
        data=dict(prior["input"]);data["checkpoint"]=prior["result"]["checkpoint"];data["workLimit"]=work_limit
        return self.submit(identity,data,prior_run=previous)
    def inspect(self,identity):
        with self.open() as db:
            row=self.row(db.execute("SELECT * FROM runs WHERE id=?",(identity,)).fetchone())
        if row is None: raise KeyError("Unknown run")
        return row
    def history(self,limit,before=None):
        with self.open() as db:
            if before is None:
                rows=db.execute("SELECT * FROM runs ORDER BY created DESC,id DESC LIMIT ?",(limit,)).fetchall()
            else:
                marker=db.execute("SELECT created,id FROM runs WHERE id=?",(before,)).fetchone()
                if marker is None: raise KeyError("Unknown history cursor")
                rows=db.execute("SELECT * FROM runs WHERE created<? OR (created=? AND id<?) ORDER BY created DESC,id DESC LIMIT ?",(marker["created"],marker["created"],marker["id"],limit)).fetchall()
        return [self.row(row) for row in rows]
    def cancel(self,identity):
        with self.open() as db:
            db.execute("BEGIN IMMEDIATE")
            changed=db.execute("UPDATE runs SET status=CASE status WHEN 'queued' THEN 'cancelled' WHEN 'running' THEN 'cancelling' ELSE status END, updated=? WHERE id=?",(int(time.time()),identity)).rowcount
            if not changed: raise KeyError("Unknown run")
        return self.inspect(identity)
    def claim(self):
        with self.open() as db:
            db.execute("BEGIN IMMEDIATE")
            row=db.execute("SELECT * FROM runs WHERE status='queued' ORDER BY created,id LIMIT 1").fetchone()
            if row is None:return None
            changed=db.execute("UPDATE runs SET status='running',updated=? WHERE id=? AND status='queued'",(int(time.time()),row["id"])).rowcount
            if changed!=1: raise RuntimeError("Run lease identity changed")
            return self.row(row)
    def finish(self,identity,result,error):
        with self.open() as db:
            db.execute("BEGIN IMMEDIATE")
            row=db.execute("SELECT status FROM runs WHERE id=?",(identity,)).fetchone()
            if row is None: raise KeyError("Unknown run")
            if row["status"]=="cancelling":
                db.execute("UPDATE runs SET status='cancelled',result=NULL,error=NULL,updated=? WHERE id=?",(int(time.time()),identity))
            elif row["status"]=="running":
                db.execute("UPDATE runs SET status=?,result=?,error=?,updated=? WHERE id=?",("failed" if error is not None else "completed",None if error is not None else wire(result),error,int(time.time()),identity))
            else: raise RuntimeError("Original run completion lease no longer held")
    def worker(self,stop):
        while not stop.is_set():
            job=self.claim()
            if job is None:
                self.wake.wait(0.5);self.wake.clear();continue
            try:
                result=solve(job["input"])
                if not shape(PLAN["output"],result): raise ValueError("Original source result interface mismatch")
                self.finish(job["id"],result,None)
            except Exception as exc:
                self.finish(job["id"],None,type(exc).__name__+": "+str(exc))

def serve(store,port,token,body_limit):
    class Handler(BaseHTTPRequestHandler):
        def answer(self,status,value):
            raw=wire(value).encode("utf-8");self.send_response(status);self.send_header("Content-Type","application/json; charset=utf-8");self.send_header("Content-Length",str(len(raw)));self.send_header("Cache-Control","no-store");self.end_headers();self.wfile.write(raw)
        def allowed(self):
            return hmac.compare_digest(self.headers.get("X-Project-Token",""),token)
        def do_GET(self):
            static={"/":"computation_project.html","/project.js":"computation_project.js","/project.css":"computation_project.css"}
            if self.path not in static or not PLAN["web"]: self.answer(404,{"error":"Unknown local project page"});return
            path=BASE/static[self.path];raw=path.read_bytes()
            if self.path=="/": raw=raw.replace(b"__PROJECT_TOKEN__",token.encode("ascii"))
            self.send_response(200);self.send_header("Content-Type",{"html":"text/html","js":"text/javascript","css":"text/css"}[path.suffix[1:]]+"; charset=utf-8");self.send_header("Content-Length",str(len(raw)));self.send_header("Cache-Control","no-store");self.send_header("Content-Security-Policy","default-src 'self'; connect-src 'self'; style-src 'self'; script-src 'self'; frame-ancestors 'none'");self.end_headers();self.wfile.write(raw)
        def do_POST(self):
            if not self.allowed():self.answer(403,{"error":"Local project authorization required"});return
            try:
                extent=int(self.headers.get("Content-Length","-1"))
                if not 0<=extent<=body_limit:raise ValueError("Request exceeds explicit body extent")
                data=strict(self.rfile.read(extent).decode("utf-8"))
                if self.path=="/api/contract":value=PLAN
                elif self.path=="/api/submit":value=store.submit(data["id"],data["input"])
                elif self.path=="/api/inspect":value=store.inspect(data["id"])
                elif self.path=="/api/resume":value=store.resume(data["previous"],data["id"],data["workLimit"])
                elif self.path=="/api/cancel":value=store.cancel(data["id"])
                elif self.path=="/api/history":
                    count=data.get("limit",30)
                    if type(count) is not int or not 1<=count<=200:raise ValueError("Explicit history page extent")
                    value=store.history(count,data.get("before"))
                else:self.answer(404,{"error":"Unknown original project API"});return
                self.answer(200,value)
            except (ValueError,TypeError,KeyError) as exc:self.answer(400,{"error":str(exc)})
    server=ThreadingHTTPServer(("127.0.0.1",port),Handler)
    print("Local original project:",f"http://127.0.0.1:{server.server_port}","API token:",token,flush=True)
    return server

def main():
    parser=argparse.ArgumentParser()
    parser.add_argument("--db",required=True);parser.add_argument("--port",type=int,default=0);parser.add_argument("--workers",type=int,default=1);parser.add_argument("--body-limit",type=int,default=8<<20)
    args=parser.parse_args()
    if args.workers<=0 or args.body_limit<=0:parser.error("Positive explicit local resource admissions required")
    lock=open(args.db+".project-lock","a+b")
    try:
        import fcntl
        fcntl.flock(lock.fileno(),fcntl.LOCK_EX|fcntl.LOCK_NB)
    except ImportError:
        import msvcrt
        lock.seek(0);lock.write(b"0");lock.flush();lock.seek(0);msvcrt.locking(lock.fileno(),msvcrt.LK_NBLCK,1)
    store=Store(args.db);stop=threading.Event();workers=[threading.Thread(target=store.worker,args=(stop,),daemon=True) for _ in range(args.workers)]
    for thread in workers:thread.start()
    server=serve(store,args.port,secrets.token_urlsafe(32),args.body_limit)
    try:server.serve_forever()
    finally:stop.set();store.wake.set();server.server_close();[thread.join() for thread in workers];lock.close()
if __name__=="__main__":main()
