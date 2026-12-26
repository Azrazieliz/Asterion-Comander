"""Transactional local task journal; stages are independently emitted pure source."""
import json
import sqlite3
import time
import uuid
from contextlib import contextmanager
from .application import PLAN, INPUT, validate, execute_stage

def encode(value):
    return json.dumps(value, allow_nan=False, separators=(',', ':'), sort_keys=True)

class Journal:
    def __init__(self, path):
        self.db = sqlite3.connect(path, timeout=15, isolation_level=None)
        self.db.row_factory = sqlite3.Row
        self.db.execute('PRAGMA journal_mode=WAL')
        self.db.execute('PRAGMA synchronous=FULL')
        self.db.execute("""CREATE TABLE IF NOT EXISTS jobs (
            id TEXT PRIMARY KEY, plan TEXT NOT NULL, payload TEXT NOT NULL,
            progress INTEGER NOT NULL DEFAULT 0, outputs TEXT NOT NULL DEFAULT '[]',
            status TEXT NOT NULL DEFAULT 'queued', owner TEXT, lease REAL,
            failures INTEGER NOT NULL DEFAULT 0, max_retries INTEGER NOT NULL,
            error TEXT, ready REAL NOT NULL, changed REAL NOT NULL
        )""")
        self.db.execute("""CREATE TABLE IF NOT EXISTS history (
            seq INTEGER PRIMARY KEY AUTOINCREMENT, job TEXT NOT NULL, event TEXT NOT NULL,
            stage INTEGER NOT NULL, time REAL NOT NULL, detail TEXT
        )""")
        self.db.execute('CREATE INDEX IF NOT EXISTS pending_jobs ON jobs(plan,status,ready,lease)')
    @contextmanager
    def transaction(self):
        self.db.execute('BEGIN IMMEDIATE')
        try:
            yield
        except BaseException:
            self.db.execute('ROLLBACK')
            raise
        else:
            self.db.execute('COMMIT')
    def event(self, job, event, stage, now, detail=None):
        self.db.execute('INSERT INTO history(job,event,stage,time,detail) VALUES (?,?,?,?,?)',
                        (job,event,stage,now,detail))
    def submit(self, payload, retries):
        validate(INPUT, payload)
        if type(retries) is not int or retries < 0 or retries > 20:
            raise ValueError('retries must be an integer from 0 to 20')
        now, job = time.time(), uuid.uuid4().hex
        with self.transaction():
            self.db.execute('INSERT INTO jobs(id,plan,payload,max_retries,ready,changed) VALUES (?,?,?,?,?,?)',
                            (job,PLAN,encode(payload),retries,now,now))
            self.event(job,'submitted',0,now)
        return job
    def cancel(self, job):
        now = time.time()
        with self.transaction():
            row = self.status(job)
            if row['status'] in ('succeeded','failed','cancelled'):
                return False
            self.db.execute("UPDATE jobs SET status='cancelled',owner=NULL,lease=NULL,changed=? WHERE id=?",
                            (now,job))
            self.event(job,'cancelled',row['progress'],now)
        return True
    def status(self, job):
        row = self.db.execute('SELECT * FROM jobs WHERE id=? AND plan=?',(job,PLAN)).fetchone()
        if row is None:
            raise ValueError('unknown job for this source plan')
        out = dict(row)
        for key in ('payload','outputs'):
            out[key] = json.loads(out[key])
        return out
    def history(self, job):
        self.status(job)
        return [dict(row) for row in self.db.execute('SELECT * FROM history WHERE job=? ORDER BY seq',(job,))]
    def claim(self, lease_seconds):
        now, owner = time.time(), uuid.uuid4().hex
        with self.transaction():
            row = self.db.execute("""SELECT * FROM jobs WHERE plan=? AND
                ((status='queued' AND ready<=?) OR (status='running' AND lease<=?))
                ORDER BY ready,id LIMIT 1""",(PLAN,now,now)).fetchone()
            if row is None:
                return None
            self.db.execute("UPDATE jobs SET status='running',owner=?,lease=?,changed=? WHERE id=?",
                            (owner,now+lease_seconds,now,row['id']))
            self.event(row['id'],'reclaimed' if row['status']=='running' else 'claimed',row['progress'],now)
            return self.status(row['id'])
    def finish(self, row, output, error, done):
        now = time.time()
        with self.transaction():
            current = self.status(row['id'])
            if current['status']!='running' or current['owner']!=row['owner'] or current['progress']!=row['progress'] or current['lease']<=now:
                return False
            job = row['id']
            if error is not None:
                failures = current['failures']+1
                retry = failures <= current['max_retries']
                self.db.execute("""UPDATE jobs SET status=?, owner=NULL, lease=NULL, failures=?,
                    error=?, ready=?, changed=? WHERE id=?""",
                    ('queued' if retry else 'failed',failures,error,now+min(60,2**min(failures,6)),now,job))
                self.event(job,'retry' if retry else 'failed',row['progress'],now,error)
            else:
                outputs = current['outputs']+[output]
                self.db.execute("""UPDATE jobs SET status=?, progress=?, outputs=?, owner=NULL,
                    lease=NULL, failures=0, error=NULL, ready=?, changed=? WHERE id=?""",
                    ('succeeded' if done else 'queued',row['progress']+1,encode(outputs),now,now,job))
                self.event(job,'completed' if done else 'stage-completed',row['progress'],now)
        return True
    def work_one(self, lease_seconds):
        if not 1 <= lease_seconds <= 86400:
            raise ValueError('lease must be from 1 to 86400 seconds')
        row = self.claim(lease_seconds)
        if row is None:
            return False
        try:
            output, done = execute_stage(row['progress'],row['payload'],row['outputs'])
            encode(output)
        except Exception as exc:
            self.finish(row,None,type(exc).__name__+': '+str(exc)[:2048],False)
        else:
            self.finish(row,output,None,done)
        return True
