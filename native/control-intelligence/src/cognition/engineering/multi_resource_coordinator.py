import hashlib
import json
import sqlite3
import time
import uuid
from concurrent.futures import ThreadPoolExecutor
from contextlib import contextmanager, closing
from .contract import CONTRACT, PLAN_DIGEST, STAGES
from .resources import REQUESTS, RESPONSES
from .transport import get_exact, project

MAX_ATTEMPTS = 3
LEASE_SECONDS = 120
MAX_WORKERS = 4

def canonical(value):
    return json.dumps(value, sort_keys=True, ensure_ascii=False, separators=(",", ":"), allow_nan=False)

def approval_digest(job, stage, request):
    return hashlib.sha256(canonical({"job": job, "stage": stage, "sourcePlan": PLAN_DIGEST, "request": request}).encode("utf-8")).hexdigest()

class Coordinator:
    def __init__(self, path):
        self.path = path
        with self.transaction() as db:
            db.execute("CREATE TABLE IF NOT EXISTS jobs(id TEXT PRIMARY KEY, source_plan TEXT NOT NULL, input TEXT NOT NULL, cancelled INTEGER NOT NULL DEFAULT 0)")
            db.execute("CREATE TABLE IF NOT EXISTS stages(job TEXT NOT NULL REFERENCES jobs(id), stage TEXT NOT NULL, status TEXT NOT NULL, request TEXT, digest TEXT, output TEXT, attempts INTEGER NOT NULL DEFAULT 0, lease TEXT, expires REAL, error TEXT, PRIMARY KEY(job,stage))")

    @contextmanager
    def transaction(self):
        with closing(sqlite3.connect(self.path, timeout=10)) as db:
            db.row_factory = sqlite3.Row
            db.execute("PRAGMA foreign_keys=ON")
            db.execute("BEGIN IMMEDIATE")
            try:
                yield db
                db.commit()
            except BaseException:
                db.rollback()
                raise

    def _job(self, db, job):
        row = db.execute("SELECT * FROM jobs WHERE id=?", (job,)).fetchone()
        if row is None or row["source_plan"] != PLAN_DIGEST:
            raise ValueError("unknown job or changed source plan")
        return row

    def _stages(self, db, job):
        return {row["stage"]: row for row in db.execute("SELECT * FROM stages WHERE job=?", (job,))}

    def enqueue(self, data):
        schema = {"kind": "record", "fields": CONTRACT["publicInputFields"]}
        if not isinstance(data, dict) or set(data) != set(schema["fields"]):
            raise ValueError("exact original public input fields required")
        data = project(data, schema)
        job = uuid.uuid4().hex
        with self.transaction() as db:
            db.execute("INSERT INTO jobs(id,source_plan,input) VALUES(?,?,?)", (job, PLAN_DIGEST, canonical(data)))
            db.executemany("INSERT INTO stages(job,stage,status) VALUES(?,?,'blocked')", [(job, stage) for stage in STAGES])
            self._refresh(db, job)
        return self.status(job)

    def _refresh(self, db, job):
        original = self._job(db, job)
        if original["cancelled"]:
            return
        data = json.loads(original["input"])
        for stage, contract in STAGES.items():
            rows = self._stages(db, job)
            row = rows[stage]
            if row["status"] != "blocked":
                continue
            dependencies = [rows[name] for name in contract["dependencies"]]
            if any(v["status"] in ("failed", "cancelled") for v in dependencies):
                db.execute("UPDATE stages SET status='failed',error='dependency failed or cancelled' WHERE job=? AND stage=?", (job, stage))
                continue
            if any(v["status"] != "done" for v in dependencies):
                continue
            complete = {name: json.loads(v["output"]) for name, v in rows.items() if v["status"] == "done"}
            try:
                request = REQUESTS[stage](data, complete)
            except (ValueError, KeyError) as error:
                db.execute("UPDATE stages SET status='failed',error=? WHERE job=? AND stage=?", (str(error)[:512], job, stage))
                continue
            pin = approval_digest(job, stage, request)
            db.execute("UPDATE stages SET status='awaiting-review',request=?,digest=? WHERE job=? AND stage=?", (canonical(request), pin, job, stage))

    def status(self, job):
        with self.transaction() as db:
            row = self._job(db, job)
            self._refresh(db, job)
            stages = self._stages(db, job)
            return {"job": job, "cancelled": bool(row["cancelled"]), "sourcePlan": PLAN_DIGEST,
                    "complete": all(v["status"] == "done" for v in stages.values()),
                    "resources": {name: {"status": v["status"], "request": json.loads(v["request"]) if v["request"] else None,
                    "exactApprovalDigest": v["digest"] if v["status"] == "awaiting-review" else None,
                    "attempts": v["attempts"], "error": v["error"], "output": json.loads(v["output"]) if v["output"] else None}
                    for name, v in stages.items()}}

    def approve(self, job, stage, digest):
        with self.transaction() as db:
            if self._job(db, job)["cancelled"]:
                raise ValueError("job cancelled")
            row = self._stages(db, job).get(stage)
            if row is None or row["status"] != "awaiting-review" or row["digest"] != digest or approval_digest(job, stage, json.loads(row["request"])) != digest:
                raise ValueError("review requires current exact concrete request digest")
            db.execute("UPDATE stages SET status='approved',error=NULL WHERE job=? AND stage=?", (job, stage))
        return self.status(job)

    def cancel(self, job):
        with self.transaction() as db:
            self._job(db, job)
            db.execute("UPDATE jobs SET cancelled=1 WHERE id=?", (job,))
            db.execute("UPDATE stages SET status='cancelled',lease=NULL,expires=NULL WHERE job=? AND status NOT IN ('done','failed')", (job,))
        return self.status(job)

    def recover(self, job):
        """Expired lease never restarts a request automatically. New approval."""
        with self.transaction() as db:
            self._job(db, job)
            db.execute("""UPDATE stages SET status=CASE WHEN attempts>=? THEN 'failed' ELSE 'awaiting-review' END,
                       lease=NULL,expires=NULL,error='interrupted source request requires a new review'
                       WHERE job=? AND status='running' AND expires<=?""", (MAX_ATTEMPTS, job, time.time()))
            self._refresh(db, job)
        return self.status(job)

    def _claim(self, job, stage):
        with self.transaction() as db:
            if self._job(db, job)["cancelled"]:
                return None
            row = self._stages(db, job).get(stage)
            if row is None or row["status"] != "approved" or row["attempts"] >= MAX_ATTEMPTS:
                return None
            request = json.loads(row["request"])
            digest = approval_digest(job, stage, request)
            if digest != row["digest"]:
                raise ValueError("approved source request changed")
            lease = uuid.uuid4().hex
            db.execute("UPDATE stages SET status='running',attempts=attempts+1,lease=?,expires=? WHERE job=? AND stage=?", (lease, time.time()+LEASE_SECONDS, job, stage))
            return request, digest, lease

    def _execute(self, job, stage, transport):
        claim = self._claim(job, stage)
        if claim is None:
            return
        request, digest, lease = claim
        try:
            output = RESPONSES[stage](transport(STAGES[stage], request))
            error = None
        except Exception as failure:
            # Do not store arbitrary remote response text or credentials.
            output = None
            error = type(failure).__name__
        with self.transaction() as db:
            row = self._stages(db, job)[stage]
            if self._job(db, job)["cancelled"] or row["status"] != "running" or row["lease"] != lease or row["digest"] != digest:
                return
            if error is None:
                db.execute("UPDATE stages SET status='done',output=?,lease=NULL,expires=NULL,error=NULL WHERE job=? AND stage=?", (canonical(output), job, stage))
            else:
                status = "failed" if row["attempts"] >= MAX_ATTEMPTS else "awaiting-review"
                db.execute("UPDATE stages SET status=?,error=?,lease=NULL,expires=NULL WHERE job=? AND stage=?", (status, error, job, stage))
            self._refresh(db, job)

    def run_approved(self, job, transport=get_exact):
        # No request enters the pool unless its concrete digest was already
        # reviewed. Dependent requests become awaiting-review, never start here.
        with self.transaction() as db:
            self._job(db, job)
            names = [name for name, row in self._stages(db, job).items() if row["status"] == "approved"]
        with ThreadPoolExecutor(max_workers=MAX_WORKERS) as pool:
            futures = [pool.submit(self._execute, job, name, transport) for name in names]
            for future in futures:
                future.result()
        return self.status(job)
