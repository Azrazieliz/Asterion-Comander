"""Durable asynchronous job journal, exact request approval and state fencing.
SQLite transactions make result publication and state mutation atomic."""
from __future__ import annotations
import hashlib, json, sqlite3, time, uuid, contextlib
from desktop_effect_runtime import PLAN, NETWORK, build_request, next_state, resolve, EffectError
from system import run, STATE_FIELD

TERMINAL = {"completed","failed","cancelled"}
def canonical(x):
    return json.dumps(x, ensure_ascii=False, sort_keys=True, separators=(",",":"), allow_nan=False)
def pin(x):
    return hashlib.sha256(canonical(x).encode("utf-8")).hexdigest()

class Journal:
    def __init__(self, path):
        self.path = str(path)
        with self.transaction() as db:
            db.execute("CREATE TABLE IF NOT EXISTS meta(singleton INTEGER PRIMARY KEY CHECK(singleton=1), revision INTEGER NOT NULL, state TEXT)")
            db.execute("INSERT OR IGNORE INTO meta VALUES(1,0,NULL)")
            db.execute("CREATE TABLE IF NOT EXISTS jobs(id TEXT PRIMARY KEY, input TEXT NOT NULL, request TEXT NOT NULL, approval TEXT NOT NULL, plan TEXT NOT NULL, revision INTEGER NOT NULL, state TEXT NOT NULL, attempts INTEGER NOT NULL DEFAULT 0, available REAL NOT NULL, lease TEXT, expires REAL, result TEXT, error TEXT)")
    @contextlib.contextmanager
    def transaction(self):
        db = sqlite3.connect(self.path, timeout=10, isolation_level=None)
        db.row_factory = sqlite3.Row
        try:
            db.execute("PRAGMA busy_timeout=10000")
            db.execute("PRAGMA synchronous=FULL")
            db.execute("BEGIN IMMEDIATE")
            yield db
            db.commit()
        except BaseException:
            db.rollback()
            raise
        finally:
            db.close()
    def prepare(self, input_value):
        with self.transaction() as db:
            meta = db.execute("SELECT revision,state FROM meta WHERE singleton=1").fetchone()
            original = dict(input_value)
            if STATE_FIELD is not None:
                if meta["state"] is not None: original[STATE_FIELD] = json.loads(meta["state"])
                elif STATE_FIELD not in original: raise EffectError("explicit initial state required")
            request = build_request(original)
            body = {"input":original,"request":request,"revision":meta["revision"],"plan":PLAN["frozenEffectArchitectureDigest"]}
            return {**body,"approvalDigest":pin(body)}
    def enqueue(self, prepared, approved_digest):
        body = {k:prepared[k] for k in ("input","request","revision","plan")}
        if approved_digest != prepared.get("approvalDigest") or approved_digest != pin(body) or body["plan"] != PLAN["frozenEffectArchitectureDigest"] or body["request"] != build_request(body["input"]):
            raise EffectError("exact original request approval changed")
        with self.transaction() as db:
            revision = db.execute("SELECT revision FROM meta WHERE singleton=1").fetchone()["revision"]
            if revision != body["revision"]:
                raise EffectError("original state changed before approved enqueue")
            job = uuid.uuid4().hex
            db.execute("INSERT INTO jobs(id,input,request,approval,plan,revision,state,available) VALUES(?,?,?,?,?,?,?,?)",(job,canonical(body["input"]),canonical(body["request"]),approved_digest,body["plan"],revision,next_state("idle","enqueue"),time.time()))
            return job
    def snapshot(self, job):
        with self.transaction() as db:
            row = db.execute("SELECT id,state,attempts,result,error,revision FROM jobs WHERE id=?",(job,)).fetchone()
            if row is None: raise KeyError("unknown job")
            out = dict(row)
            if out["result"] is not None: out["result"] = json.loads(out["result"])
            return out
    def _retry_or_fail(self, db, row, event, message):
        state = next_state(row["state"], event)
        limit = PLAN["lifecycle"]["retryLimit"]
        if state == "retry-wait" and row["attempts"] > limit:
            state = next_state(state,"retry-limit")
        if state == "retry-wait":
            delay = min(60.0, 2.0 ** min(row["attempts"], 5))
            db.execute("UPDATE jobs SET state=?,available=?,lease=NULL,expires=NULL,error=? WHERE id=?",(state,time.time()+delay,message,row["id"]))
        else:
            db.execute("UPDATE jobs SET state='failed',lease=NULL,expires=NULL,error=? WHERE id=?",(message,row["id"]))
    def claim(self):
        with self.transaction() as db:
            now = time.time()
            for row in db.execute("SELECT * FROM jobs WHERE state='running' AND expires<=?",(now,)).fetchall():
                self._retry_or_fail(db,row,"interrupted","approved worker interrupted")
            db.execute("UPDATE jobs SET state='pending' WHERE state='retry-wait' AND available<=?",(now,))
            row = db.execute("SELECT * FROM jobs WHERE state='pending' AND available<=? ORDER BY available,id LIMIT 1",(now,)).fetchone()
            if row is None: return None
            if row["plan"] != PLAN["frozenEffectArchitectureDigest"]:
                db.execute("UPDATE jobs SET state='failed',error=? WHERE id=?",("source effect plan changed",row["id"]))
                return None
            current = db.execute("SELECT revision FROM meta WHERE singleton=1").fetchone()["revision"]
            if STATE_FIELD is not None and current != row["revision"]:
                db.execute("UPDATE jobs SET state='failed',error=? WHERE id=?",("revision conflict before network",row["id"]))
                return None
            value = json.loads(row["input"]); request = json.loads(row["request"])
            body = {"input":value,"request":request,"revision":row["revision"],"plan":row["plan"]}
            if pin(body) != row["approval"] or build_request(value) != request:
                db.execute("UPDATE jobs SET state='failed',error=? WHERE id=?",("approved request identity changed",row["id"]))
                return None
            lease = uuid.uuid4().hex
            db.execute("UPDATE jobs SET state=?,attempts=attempts+1,lease=?,expires=? WHERE id=?",(next_state("pending","start"),lease,now+90,row["id"]))
            return {"id":row["id"],"lease":lease,"input":value,"request":request}
    def cancel(self, job):
        with self.transaction() as db:
            row = db.execute("SELECT state FROM jobs WHERE id=?",(job,)).fetchone()
            if row is None: raise KeyError("unknown job")
            state = next_state(row["state"],"cancel")
            if state == "cancelled":
                db.execute("UPDATE jobs SET state=?,lease=NULL,expires=NULL WHERE id=?",(state,job))
            return state
    def finish(self, claimed, result):
        with self.transaction() as db:
            row=db.execute("SELECT * FROM jobs WHERE id=?",(claimed["id"],)).fetchone()
            if row is None or row["state"]!="running" or row["lease"]!=claimed["lease"]:
                return False
            now=db.execute("SELECT revision FROM meta WHERE singleton=1").fetchone()["revision"]
            if STATE_FIELD is not None and now!=row["revision"]:
                db.execute("UPDATE jobs SET state='failed',error=?,lease=NULL,expires=NULL WHERE id=?",("state revision conflict before commit",row["id"]))
                return False
            ready=next_state("running","response")
            complete=next_state(ready,"commit")
            if ready!="ready" or complete!="completed":
                raise EffectError("source lifecycle commit not admitted")
            if STATE_FIELD is not None:
                if STATE_FIELD not in result: raise EffectError("inferred state result missing")
                db.execute("UPDATE meta SET state=?,revision=revision+1 WHERE singleton=1",(canonical(result[STATE_FIELD]),))
            db.execute("UPDATE jobs SET state=?,result=?,lease=NULL,expires=NULL,error=NULL WHERE id=?",(complete,canonical(result),row["id"]))
            return True
    def fail(self, claimed, error):
        with self.transaction() as db:
            row=db.execute("SELECT * FROM jobs WHERE id=?",(claimed["id"],)).fetchone()
            if row is None or row["state"]!="running" or row["lease"]!=claimed["lease"]:
                return
            self._retry_or_fail(db,row,"transient-error" if isinstance(error,EffectError) and error.transient else "permanent-error",str(error)[:512])
    def execute_one(self, transport):
        claimed=self.claim()
        if claimed is None: return None
        try:
            response=transport(claimed["request"])
            result=run(resolve(claimed["input"],response))
            self.finish(claimed,result)
        except Exception as error:
            self.fail(claimed,error)
        return self.snapshot(claimed["id"])
