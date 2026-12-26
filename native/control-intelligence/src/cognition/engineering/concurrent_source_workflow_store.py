"""Durable local process workflow graph. Pure stage work occurs outside transactions.
The persisted lease/fence, not a worker's in-memory state, controls commit.
"""
import json, sqlite3, time, uuid

class Journal:
    def __init__(self, path, plan, dependencies, *, max_attempts=3, retry_failures=False):
        self.db = sqlite3.connect(path, isolation_level=None, timeout=30)
        self.db.row_factory = sqlite3.Row
        self.db.execute('PRAGMA foreign_keys=ON')
        self.db.execute('PRAGMA journal_mode=WAL')
        self.db.execute('PRAGMA synchronous=FULL')
        self.plan, self.deps = plan, dependencies
        if not 1 <= max_attempts <= 16: raise ValueError('invalid attempt budget')
        self.max_attempts, self.retry_failures = max_attempts, retry_failures
        self.db.executescript('''
        CREATE TABLE IF NOT EXISTS jobs(id TEXT PRIMARY KEY, plan TEXT NOT NULL, payload TEXT NOT NULL, state TEXT NOT NULL, created REAL NOT NULL, revision INTEGER NOT NULL DEFAULT 0);
        CREATE TABLE IF NOT EXISTS stages(job TEXT NOT NULL REFERENCES jobs(id), stage TEXT NOT NULL, state TEXT NOT NULL, attempts INTEGER NOT NULL DEFAULT 0, fence INTEGER NOT NULL DEFAULT 0, owner TEXT, lease_until REAL, output TEXT, error TEXT, PRIMARY KEY(job,stage));
        CREATE TABLE IF NOT EXISTS edges(job TEXT NOT NULL, stage TEXT NOT NULL, prior TEXT NOT NULL, PRIMARY KEY(job,stage,prior), FOREIGN KEY(job,stage) REFERENCES stages(job,stage), FOREIGN KEY(job,prior) REFERENCES stages(job,stage));
        CREATE TABLE IF NOT EXISTS events(seq INTEGER PRIMARY KEY AUTOINCREMENT, job TEXT NOT NULL REFERENCES jobs(id), stage TEXT, event TEXT NOT NULL, fence INTEGER, stamp REAL NOT NULL);
        ''')
        self._validate_graph()
    def _validate_graph(self):
        pending = {s:set(priors) for s,priors in self.deps.items()}
        if not pending or any(s in p or not p.issubset(pending) for s,p in pending.items()): raise ValueError('invalid dependency graph')
        while pending:
            ready = {s for s,p in pending.items() if not p}
            if not ready: raise ValueError('dependency cycle')
            pending = {s:p-ready for s,p in pending.items() if s not in ready}
    def _transaction(self, work):
        self.db.execute('BEGIN IMMEDIATE')
        try:
            result = work(); self.db.execute('COMMIT'); return result
        except BaseException:
            self.db.execute('ROLLBACK'); raise
    def _event(self, job, stage, event, fence, now):
        self.db.execute('INSERT INTO events(job,stage,event,fence,stamp) VALUES(?,?,?,?,?)',(job,stage,event,fence,now))
    def submit(self, payload):
        wire = json.dumps(payload, allow_nan=False, ensure_ascii=False)
        ident = uuid.uuid4().hex; now = time.time()
        def write():
            self.db.execute("INSERT INTO jobs(id,plan,payload,state,created) VALUES(?,?,?,'active',?)",(ident,self.plan,wire,now))
            self.db.executemany("INSERT INTO stages(job,stage,state) VALUES(?,?,'pending')",((ident,s) for s in self.deps))
            self.db.executemany('INSERT INTO edges VALUES(?,?,?)',((ident,s,p) for s,priors in self.deps.items() for p in priors))
            self._event(ident,None,'submitted',None,now)
        self._transaction(write); return ident
    def claim(self, owner, lease_seconds=60, *, now=None):
        if not owner or lease_seconds <= 0 or lease_seconds > 86400: raise ValueError('invalid lease')
        now = time.time() if now is None else now
        def write():
            expired = self.db.execute("SELECT s.job,s.stage,s.fence FROM stages s JOIN jobs j ON s.job=j.id WHERE j.plan=? AND j.state='active' AND s.state='running' AND s.lease_until<=? AND s.attempts>=?",(self.plan,now,self.max_attempts)).fetchall()
            for row in expired:
                self.db.execute("UPDATE stages SET state='failed',error='lease attempt budget exhausted' WHERE job=? AND stage=?",(row['job'],row['stage']))
                self.db.execute("UPDATE jobs SET state='failed',revision=revision+1 WHERE id=? AND state='active'",(row['job'],))
                self._event(row['job'],row['stage'],'lease-exhausted',row['fence'],now)
            row = self.db.execute('''SELECT s.*,j.payload FROM stages s JOIN jobs j ON j.id=s.job
                WHERE j.plan=? AND j.state='active' AND s.attempts<?
                AND (s.state='pending' OR (s.state='running' AND s.lease_until<=?))
                AND NOT EXISTS(SELECT 1 FROM edges e JOIN stages p ON p.job=e.job AND p.stage=e.prior WHERE e.job=s.job AND e.stage=s.stage AND p.state!='done')
                ORDER BY j.created,s.attempts,s.stage LIMIT 1''',(self.plan,self.max_attempts,now)).fetchone()
            if row is None: return None
            fence = row['fence']+1
            self.db.execute("UPDATE stages SET state='running',attempts=attempts+1,fence=?,owner=?,lease_until=?,error=NULL WHERE job=? AND stage=?",(fence,owner,now+lease_seconds,row['job'],row['stage']))
            parents = self.db.execute('SELECT p.stage,p.output FROM edges e JOIN stages p ON p.job=e.job AND p.stage=e.prior WHERE e.job=? AND e.stage=?',(row['job'],row['stage'])).fetchall()
            self._event(row['job'],row['stage'],'claimed',fence,now)
            return {'job':row['job'],'stage':row['stage'],'owner':owner,'fence':fence,'payload':json.loads(row['payload']),'prior':{p['stage']:json.loads(p['output']) for p in parents}}
        return self._transaction(write)
    def _owns(self, token, now):
        return self.db.execute("SELECT s.attempts FROM stages s JOIN jobs j ON j.id=s.job WHERE j.plan=? AND j.state='active' AND s.job=? AND s.stage=? AND s.state='running' AND s.owner=? AND s.fence=? AND s.lease_until>?",(self.plan,token['job'],token['stage'],token['owner'],token['fence'],now)).fetchone()
    def renew(self, token, lease_seconds=60, *, now=None):
        if not 0 < lease_seconds <= 86400: raise ValueError('invalid lease')
        now=time.time() if now is None else now
        def write():
            if self._owns(token,now) is None: return False
            self.db.execute('UPDATE stages SET lease_until=? WHERE job=? AND stage=?',(now+lease_seconds,token['job'],token['stage'])); return True
        return self._transaction(write)
    def complete(self, token, value, *, now=None):
        wire=json.dumps(value,ensure_ascii=False,allow_nan=False); now=time.time() if now is None else now
        def write():
            if self._owns(token,now) is None: return False
            self.db.execute("UPDATE stages SET state='done',output=?,owner=NULL,lease_until=NULL,error=NULL WHERE job=? AND stage=?",(wire,token['job'],token['stage']))
            self._event(token['job'],token['stage'],'completed',token['fence'],now)
            if not self.db.execute("SELECT 1 FROM stages WHERE job=? AND state!='done'",(token['job'],)).fetchone():
                self.db.execute("UPDATE jobs SET state='completed',revision=revision+1 WHERE id=?",(token['job'],))
                self._event(token['job'],None,'completed',None,now)
            return True
        return self._transaction(write)
    def fail(self, token, message, *, now=None):
        now=time.time() if now is None else now
        def write():
            owned=self._owns(token,now)
            if owned is None: return False
            again=self.retry_failures and owned['attempts']<self.max_attempts
            self.db.execute('UPDATE stages SET state=?,error=?,owner=NULL,lease_until=NULL WHERE job=? AND stage=?',('pending' if again else 'failed',str(message)[:1024],token['job'],token['stage']))
            self._event(token['job'],token['stage'],'retry' if again else 'failed',token['fence'],now)
            if not again:
                self.db.execute("UPDATE jobs SET state='failed',revision=revision+1 WHERE id=?",(token['job'],)); self._event(token['job'],None,'failed',None,now)
            return True
        return self._transaction(write)
    def cancel(self, ident):
        now=time.time()
        def write():
            changed=self.db.execute("UPDATE jobs SET state='cancelled',revision=revision+1 WHERE id=? AND plan=? AND state='active'",(ident,self.plan)).rowcount
            if changed: self._event(ident,None,'cancelled',None,now)
            return bool(changed)
        return self._transaction(write)
    def status(self, ident):
        self.db.execute('BEGIN')
        try:
            job=self.db.execute('SELECT * FROM jobs WHERE id=? AND plan=?',(ident,self.plan)).fetchone()
            if job is None: raise KeyError(ident)
            stages=self.db.execute('SELECT stage,state,attempts,fence,output,error FROM stages WHERE job=? ORDER BY stage',(ident,)).fetchall()
            result={'job':dict(job),'stages':[dict(s) for s in stages]};self.db.execute('COMMIT');return result
        except BaseException:
            self.db.execute('ROLLBACK');raise
    def history(self, ident):
        if self.db.execute('SELECT 1 FROM jobs WHERE id=? AND plan=?',(ident,self.plan)).fetchone() is None: raise KeyError(ident)
        return [dict(r) for r in self.db.execute('SELECT * FROM events WHERE job=? ORDER BY seq',(ident,))]
