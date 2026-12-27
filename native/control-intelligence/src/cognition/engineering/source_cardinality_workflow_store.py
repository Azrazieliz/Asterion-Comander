"""Durable occurrence graph; source computation outside transactions."""
import json, sqlite3, time, uuid
from .application import PLAN, INPUT, STAGES, execute
from .types import validate

def wire(v): return json.dumps(v,ensure_ascii=False,allow_nan=False,separators=(',',':'),sort_keys=True)
def projection(value,path,gather=False):
    if gather:return [projection(v,path) for v in value]
    for key in path.split('/')[1:]: value=value[key.replace('~1','/').replace('~0','~')]
    return value

class Journal:
    def __init__(self,path):
        self.db=sqlite3.connect(path,timeout=30,isolation_level=None)
        self.db.row_factory=sqlite3.Row
        self.db.execute('PRAGMA foreign_keys=ON')
        self.db.execute('PRAGMA journal_mode=WAL')
        self.db.execute('PRAGMA synchronous=FULL')
        self.db.executescript('''
        CREATE TABLE IF NOT EXISTS occurrence_jobs(id TEXT PRIMARY KEY,plan TEXT NOT NULL,public TEXT NOT NULL,state TEXT NOT NULL,attempt_limit INTEGER NOT NULL,retry_errors INTEGER NOT NULL,created REAL NOT NULL);
        CREATE TABLE IF NOT EXISTS occurrence_groups(job TEXT NOT NULL REFERENCES occurrence_jobs(id),stage INTEGER NOT NULL,cardinality INTEGER NOT NULL,complete INTEGER NOT NULL DEFAULT 0,output TEXT,PRIMARY KEY(job,stage));
        CREATE TABLE IF NOT EXISTS occurrence_tasks(job TEXT NOT NULL,stage INTEGER NOT NULL,ordinal INTEGER NOT NULL,input TEXT NOT NULL,state TEXT NOT NULL DEFAULT 'pending',attempts INTEGER NOT NULL DEFAULT 0,fence INTEGER NOT NULL DEFAULT 0,worker TEXT,lease REAL,output TEXT,error TEXT,PRIMARY KEY(job,stage,ordinal),FOREIGN KEY(job,stage) REFERENCES occurrence_groups(job,stage));
        CREATE TABLE IF NOT EXISTS occurrence_events(seq INTEGER PRIMARY KEY AUTOINCREMENT,job TEXT NOT NULL REFERENCES occurrence_jobs(id),stage INTEGER,ordinal INTEGER,event TEXT NOT NULL,fence INTEGER,stamp REAL NOT NULL);
        ''')
    def tx(self,f):
        self.db.execute('BEGIN IMMEDIATE')
        try: v=f();self.db.execute('COMMIT');return v
        except BaseException:self.db.execute('ROLLBACK');raise
    def job(self,ident):
        row=self.db.execute('SELECT * FROM occurrence_jobs WHERE id=? AND plan=?',(ident,PLAN)).fetchone()
        if row is None:raise KeyError('unknown source occurrence workflow')
        return row
    def event(self,ident,stage,ordinal,event,fence=None):
        self.db.execute('INSERT INTO occurrence_events(job,stage,ordinal,event,fence,stamp) VALUES(?,?,?,?,?,?)',(ident,stage,ordinal,event,fence,time.time()))
    def expand(self,ident):
        # Expansion and each group's closure share the same transaction. On a
        # crash no partially enumerated occurrence set can survive.
        j=self.job(ident)
        if j['state']!='active':return
        public=json.loads(j['public'])
        for i,spec in enumerate(STAGES):
            group=self.db.execute('SELECT * FROM occurrence_groups WHERE job=? AND stage=?',(ident,i)).fetchone()
            if group is not None:
                if not group['complete']:return
                continue
            args={};item=spec['itemRole']
            for name,b in spec['bindings'].items():
                if 'publicInput' in b:args[name]=public[b['publicInput']]
                else:
                    parent=self.db.execute('SELECT * FROM occurrence_groups WHERE job=? AND stage=? AND complete=1',(ident,b['priorStage'])).fetchone()
                    if parent is None:return
                    args[name]=projection(json.loads(parent['output']),b['outputProjection'],b['gather'])
            if item is None:rows=[args]
            else:
                values=args.pop(item)
                if type(values) is not list:raise ValueError('frozen collection source role is not a sequence')
                rows=({**args,item:v} for v in values)
            # Do not impose an intrinsic item ceiling or materialize all task
            # arguments twice; the SQLite transaction streams occurrences.
            count=1 if item is None else len(values)
            self.db.execute('INSERT INTO occurrence_groups(job,stage,cardinality) VALUES(?,?,?)',(ident,i,count))
            for ordinal,a in enumerate(rows):
                validate(spec['inputShape'],a)
                self.db.execute('INSERT INTO occurrence_tasks(job,stage,ordinal,input) VALUES(?,?,?,?)',(ident,i,ordinal,wire(a)))
            self.event(ident,i,None,'expanded')
            if count:
                return
            validate(spec['stageOutputShape'],[])
            self.db.execute('UPDATE occurrence_groups SET complete=1,output=? WHERE job=? AND stage=?',('[]',ident,i))
            self.event(ident,i,None,'group-completed')
        self.db.execute("UPDATE occurrence_jobs SET state='completed' WHERE id=?",(ident,))
        self.event(ident,None,None,'completed')
    def submit(self,public,attempt_limit,retry_errors):
        validate(INPUT,public)
        if type(attempt_limit) is not int or not 1<=attempt_limit<2**63:raise ValueError('explicit positive attempt budget required')
        ident=uuid.uuid4().hex
        def write():
            self.db.execute("INSERT INTO occurrence_jobs VALUES(?,?,?,'active',?,?,?)",(ident,PLAN,wire(public),attempt_limit,int(retry_errors),time.time()))
            self.event(ident,None,None,'submitted');self.expand(ident)
        self.tx(write);return ident
    def claim(self,worker,lease,*,now=None):
        if not worker or not 0<lease<86400:raise ValueError('explicit worker lease required')
        now=time.time() if now is None else now
        def write():
            expired=self.db.execute("""SELECT t.* FROM occurrence_tasks t JOIN occurrence_jobs j ON j.id=t.job WHERE j.plan=? AND j.state='active' AND t.state='running' AND t.lease<=? AND t.attempts>=j.attempt_limit""",(PLAN,now)).fetchall()
            for row in expired:
                self.db.execute("UPDATE occurrence_tasks SET state='failed',worker=NULL,lease=NULL,error='lease retry budget exhausted' WHERE job=? AND stage=? AND ordinal=?",(row['job'],row['stage'],row['ordinal']))
                self.db.execute("UPDATE occurrence_jobs SET state='failed' WHERE id=?",(row['job'],))
                self.event(row['job'],row['stage'],row['ordinal'],'lease-exhausted',row['fence'])
            row=self.db.execute("""SELECT t.* FROM occurrence_tasks t JOIN occurrence_jobs j ON j.id=t.job WHERE j.plan=? AND j.state='active' AND t.attempts<j.attempt_limit AND (t.state='pending' OR (t.state='running' AND t.lease<=?)) ORDER BY j.created,t.stage,t.attempts,t.ordinal LIMIT 1""",(PLAN,now)).fetchone()
            if row is None:return None
            fence=row['fence']+1
            self.db.execute("UPDATE occurrence_tasks SET state='running',worker=?,lease=?,fence=?,attempts=attempts+1,error=NULL WHERE job=? AND stage=? AND ordinal=?",(worker,now+lease,fence,row['job'],row['stage'],row['ordinal']))
            self.event(row['job'],row['stage'],row['ordinal'],'claimed',fence)
            return dict(job=row['job'],stage=row['stage'],ordinal=row['ordinal'],worker=worker,fence=fence,input=json.loads(row['input']))
        return self.tx(write)
    def owns(self,t,now):
        return self.db.execute("""SELECT o.*,j.attempt_limit,j.retry_errors FROM occurrence_tasks o JOIN occurrence_jobs j ON j.id=o.job WHERE j.plan=? AND j.state='active' AND o.job=? AND o.stage=? AND o.ordinal=? AND o.state='running' AND o.worker=? AND o.fence=? AND o.lease>?""",(PLAN,t['job'],t['stage'],t['ordinal'],t['worker'],t['fence'],now)).fetchone()
    def complete(self,t,value,*,now=None):
        validate(STAGES[t['stage']]['invocationOutputShape'],value)
        now=time.time() if now is None else now
        def write():
            if self.owns(t,now) is None:return False
            ident,i,k=t['job'],t['stage'],t['ordinal']
            self.db.execute("UPDATE occurrence_tasks SET state='done',worker=NULL,lease=NULL,output=? WHERE job=? AND stage=? AND ordinal=?",(wire(value),ident,i,k))
            self.event(ident,i,k,'committed',t['fence'])
            if self.db.execute("SELECT 1 FROM occurrence_tasks WHERE job=? AND stage=? AND state!='done'",(ident,i)).fetchone():return True
            results=[json.loads(r['output']) for r in self.db.execute("SELECT output FROM occurrence_tasks WHERE job=? AND stage=? ORDER BY ordinal",(ident,i))]
            group=self.db.execute("SELECT cardinality FROM occurrence_groups WHERE job=? AND stage=?",(ident,i)).fetchone()
            if len(results)!=group['cardinality']:raise ValueError('frozen occurrence group incomplete')
            result=results if STAGES[i]['itemRole'] is not None else results[0]
            validate(STAGES[i]['stageOutputShape'],result)
            self.db.execute('UPDATE occurrence_groups SET complete=1,output=? WHERE job=? AND stage=?',(wire(result),ident,i))
            self.event(ident,i,None,'group-completed');self.expand(ident);return True
        return self.tx(write)
    def fail(self,t,error,*,now=None):
        now=time.time() if now is None else now
        def write():
            row=self.owns(t,now)
            if row is None:return False
            retry=row['retry_errors'] and row['attempts']<row['attempt_limit']
            self.db.execute('UPDATE occurrence_tasks SET state=?,worker=NULL,lease=NULL,error=? WHERE job=? AND stage=? AND ordinal=?',('pending' if retry else 'failed',str(error)[:1024],t['job'],t['stage'],t['ordinal']))
            self.event(t['job'],t['stage'],t['ordinal'],'retry' if retry else 'failed',t['fence'])
            if not retry:self.db.execute("UPDATE occurrence_jobs SET state='failed' WHERE id=?",(t['job'],))
            return True
        return self.tx(write)
    def cancel(self,ident):
        def write():
            self.job(ident);n=self.db.execute("UPDATE occurrence_jobs SET state='cancelled' WHERE id=? AND state='active'",(ident,)).rowcount
            if n:self.event(ident,None,None,'cancelled')
            return bool(n)
        return self.tx(write)
    def status(self,ident):
        def read():
            j=self.job(ident)
            groups=[dict(r) for r in self.db.execute('SELECT stage,cardinality,complete,output FROM occurrence_groups WHERE job=? ORDER BY stage',(ident,))]
            for g in groups:g['output']=json.loads(g['output']) if g['complete'] else None
            tasks=[dict(r) for r in self.db.execute('SELECT stage,ordinal,state,attempts,fence,error FROM occurrence_tasks WHERE job=? ORDER BY stage,ordinal',(ident,))]
            return {'job':ident,'state':j['state'],'groups':groups,'tasks':tasks}
        return self.tx(read)
    def history(self,ident):
        self.job(ident)
        return [dict(r) for r in self.db.execute('SELECT * FROM occurrence_events WHERE job=? ORDER BY seq',(ident,))]
