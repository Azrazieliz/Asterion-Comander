"""Persistent ordered command queue over the exact native revision dispatcher.

The application state and job metadata are different records. If a worker
stops after the actual transition commits but before recording its job result,
the original command receipt makes its next execution idempotent.
"""
import json
import sqlite3
import threading
import time
import uuid

class CommandQueue:
    def __init__(self, path, run, step, request):
        self.path, self.run, self.step, self.request = path, run, step, request
        self.stop_event = threading.Event()
        self.worker = None
        conn = self.connect()
        try:
            conn.execute("""CREATE TABLE IF NOT EXISTS control_command_jobs (
                seq INTEGER PRIMARY KEY AUTOINCREMENT,
                job_id TEXT UNIQUE NOT NULL, command_id TEXT UNIQUE NOT NULL,
                body TEXT NOT NULL, status TEXT NOT NULL,
                lease_token TEXT, lease_until REAL, response TEXT,
                error TEXT)""")
        finally:
            conn.close()

    def connect(self):
        conn = sqlite3.connect(self.path, timeout=30, isolation_level=None)
        conn.execute("PRAGMA synchronous=FULL")
        return conn

    def submit(self, body):
        if not isinstance(body, dict) or set(body) - {"command", "initialState", "selectedStatePin"}:
            raise ValueError("exact original queued command required")
        command = body.get("command")
        if not isinstance(command, dict) or not isinstance(command.get("id"),str) or not command["id"]:
            raise ValueError("original nonempty command identity required")
        encoded = json.dumps(body, ensure_ascii=False, allow_nan=False, sort_keys=True, separators=(",",":"))
        conn = self.connect()
        try:
            conn.execute("BEGIN IMMEDIATE")
            row = conn.execute("SELECT job_id,body,status FROM control_command_jobs WHERE command_id=?",(command["id"],)).fetchone()
            if row:
                prior = json.loads(row[1])
                # The exact original command is the identity. Initial-state
                # or explicit row-selection assertions may be omitted on a
                # later review of the already queued original command, but
                # a changed supplied assertion cannot replace its payload.
                canonical = lambda value: json.dumps(value, ensure_ascii=False, allow_nan=False, sort_keys=True, separators=(",",":"))
                if canonical(prior.get("command")) != canonical(body.get("command")) or any(key in body and canonical(body[key]) != canonical(prior.get(key)) for key in ("initialState","selectedStatePin")):
                    raise ValueError("original queued command identity conflict")
                conn.execute("COMMIT")
                return {"jobId":row[0],"status":row[2]}
            job = uuid.uuid4().hex
            conn.execute("INSERT INTO control_command_jobs(job_id,command_id,body,status) VALUES(?,?,?,'pending')",(job,command["id"],encoded))
            conn.execute("COMMIT")
            return {"jobId":job,"status":"pending"}
        except BaseException:
            if conn.in_transaction:
                conn.execute("ROLLBACK")
            raise
        finally:
            conn.close()

    def observe(self, job):
        conn = self.connect()
        try:
            row = conn.execute("SELECT status,response,error FROM control_command_jobs WHERE job_id=?",(job,)).fetchone()
            if row is None:
                raise ValueError("original queued command not found")
            return {"jobId":job,"status":row[0],"response":json.loads(row[1]) if row[1] else None,"error":row[2]}
        finally:
            conn.close()

    def claim(self):
        conn = self.connect()
        try:
            conn.execute("BEGIN IMMEDIATE")
            row = conn.execute("SELECT job_id,body,status,lease_until FROM control_command_jobs WHERE status IN ('pending','running') ORDER BY seq LIMIT 1").fetchone()
            if row is None or row[2] == "running" and row[3] is not None and row[3] > time.time():
                conn.execute("COMMIT")
                return None
            lease = uuid.uuid4().hex
            conn.execute("UPDATE control_command_jobs SET status='running',lease_token=?,lease_until=? WHERE job_id=?",(lease,time.time()+90,row[0]))
            conn.execute("COMMIT")
            return row[0], row[1], lease
        except BaseException:
            if conn.in_transaction:
                conn.execute("ROLLBACK")
            raise
        finally:
            conn.close()

    def finish(self, job, lease, result=None, error=None):
        response = json.dumps(result,ensure_ascii=False,allow_nan=False) if result is not None else None
        conn = self.connect()
        try:
            conn.execute("BEGIN IMMEDIATE")
            conn.execute("UPDATE control_command_jobs SET status=?,response=?,error=?,lease_token=NULL,lease_until=NULL WHERE job_id=? AND lease_token=? AND status='running'",
                         ("failed" if error is not None else "complete",response,error,job,lease))
            conn.execute("COMMIT")
        finally:
            conn.close()

    def loop(self):
        while not self.stop_event.is_set():
            try:
                claimed = self.claim()
                if claimed is None:
                    self.stop_event.wait(.2)
                    continue
                job, raw, lease = claimed
                try:
                    body = json.loads(raw)
                    actual_request = self.request(self.path,body)
                    result = self.step(self.path,actual_request,self.run,"state")
                except sqlite3.OperationalError:
                    # Storage contention is not a transition failure. Leave
                    # the durable lease recoverable and retry in FIFO order.
                    self.stop_event.wait(.5)
                    continue
                except Exception as error:
                    self.finish(job,lease,error=str(error))
                else:
                    self.finish(job,lease,result=result)
            except sqlite3.Error:
                self.stop_event.wait(.5)

    def start(self):
        if self.worker is None:
            self.worker = threading.Thread(target=self.loop,daemon=True,name="original-state-command-worker")
            self.worker.start()

    def stop(self):
        self.stop_event.set()
