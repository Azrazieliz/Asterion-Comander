"""Durable review lifecycle for the acquired generic finite assignment contract.
Records and decisions are parameterized by the actual source roles; no domain
operation names or domain-specific optimization rules exist here.
"""
import json, sqlite3, time, uuid
from assignment_search import CONTRACT, checked, eligible, score, solve

PLAN=CONTRACT['workflowContract']
PIN=PLAN['workflowDigest']
def wire(v):return json.dumps(v,ensure_ascii=False,allow_nan=False,sort_keys=True,separators=(',',':'))
def parse(v):return json.loads(v) if v is not None else None

def require(action):
    if PLAN['capabilities'].get(action) is not True:raise ValueError('operation not established by original workflow requirement: '+action)

def validate_proposal(payload,assignments):
    left,right=checked(payload);a={v['id']:v for v in left};z={v['id']:v for v in right};seen=set();usage={};scores=[0]*len(CONTRACT['lexicographicObjectives'])
    if not isinstance(assignments,list):raise ValueError('revision requires an explicit assignment record list')
    checked_rows=[]
    for row in assignments:
        if not isinstance(row,dict) or set(row)!={'leftId','rightId'}:raise ValueError('invalid assignment role fields')
        x,y=row['leftId'],row['rightId']
        if x not in a or y not in z or x in seen:raise ValueError('unknown or multiply assigned original record')
        seen.add(x)
        if not eligible(a[x],z[y]):raise ValueError('original eligibility constraint rejected revision')
        for rule in CONTRACT['capacityConstraints']:
            key=(y,rule['demandField'],rule['capacityField']);usage[key]=usage.get(key,0)+a[x][rule['demandField']]
            if usage[key]>z[y][rule['capacityField']]:raise ValueError('original shared capacity constraint rejected revision')
        scores=[u+v for u,v in zip(scores,score(a[x],z[y]))];checked_rows.append(dict(row))
    values=[v*(1 if g['direction']=='max' else -1) for v,g in zip(scores,CONTRACT['lexicographicObjectives'])]
    return {'assignments':checked_rows,'unassigned':[row['id'] for row in left if row['id'] not in seen],'objectiveValues':values}

class Workflow:
    def __init__(self,path):
        self.db=sqlite3.connect(path,isolation_level=None,timeout=30);self.db.row_factory=sqlite3.Row
        self.db.execute('PRAGMA foreign_keys=ON');self.db.execute('PRAGMA journal_mode=WAL');self.db.execute('PRAGMA synchronous=FULL')
        self.db.executescript('''
        CREATE TABLE IF NOT EXISTS workflow_datasets(id INTEGER PRIMARY KEY AUTOINCREMENT,plan TEXT NOT NULL,payload TEXT NOT NULL,created REAL NOT NULL);
        CREATE TABLE IF NOT EXISTS workflow_entities(dataset INTEGER NOT NULL REFERENCES workflow_datasets(id),role TEXT NOT NULL,identity TEXT NOT NULL,exact_record TEXT NOT NULL,PRIMARY KEY(dataset,role,identity));
        CREATE TABLE IF NOT EXISTS workflow_jobs(id TEXT PRIMARY KEY,plan TEXT NOT NULL,dataset INTEGER NOT NULL REFERENCES workflow_datasets(id),state TEXT NOT NULL,created REAL NOT NULL,proposal TEXT,proposal_version INTEGER NOT NULL DEFAULT 0,original_optimum TEXT,worker TEXT,lease REAL,fence INTEGER NOT NULL DEFAULT 0,attempts INTEGER NOT NULL DEFAULT 0,error TEXT);
        CREATE TABLE IF NOT EXISTS workflow_proposals(job TEXT NOT NULL REFERENCES workflow_jobs(id),version INTEGER NOT NULL,origin TEXT NOT NULL,proposal TEXT NOT NULL,created REAL NOT NULL,PRIMARY KEY(job,version));
        CREATE TABLE IF NOT EXISTS workflow_approved(job TEXT NOT NULL REFERENCES workflow_jobs(id),left_identity TEXT NOT NULL,right_identity TEXT NOT NULL,approval_version INTEGER NOT NULL,state TEXT NOT NULL,completed_at REAL,PRIMARY KEY(job,left_identity));
        CREATE TABLE IF NOT EXISTS workflow_events(seq INTEGER PRIMARY KEY AUTOINCREMENT,job TEXT NOT NULL REFERENCES workflow_jobs(id),event TEXT NOT NULL,version INTEGER,fence INTEGER,stamp REAL NOT NULL);
        ''')
    def close(self):self.db.close()
    def tx(self,f):
        self.db.execute('BEGIN IMMEDIATE')
        try:r=f();self.db.execute('COMMIT');return r
        except BaseException:self.db.execute('ROLLBACK');raise
    def event(self,job,event,version=None,fence=None):self.db.execute('INSERT INTO workflow_events(job,event,version,fence,stamp) VALUES(?,?,?,?,?)',(job,event,version,fence,time.time()))
    def job(self,ident):
        row=self.db.execute('SELECT * FROM workflow_jobs WHERE id=? AND plan=?',(ident,PIN)).fetchone()
        if row is None:raise KeyError('unknown original workflow job')
        return row
    def latest(self):
        row=self.db.execute('SELECT * FROM workflow_datasets WHERE plan=? ORDER BY id DESC LIMIT 1',(PIN,)).fetchone()
        return None if row is None else {'id':row['id'],'payload':parse(row['payload'])}
    def dataset(self,ident):
        row=self.db.execute('SELECT payload FROM workflow_datasets WHERE id=? AND plan=?',(ident,PIN)).fetchone()
        if row is None:raise KeyError('unknown original dataset revision')
        return parse(row['payload'])
    def save(self,payload):
        require('maintain_records');left,right=checked(payload);raw=wire(payload)
        def write():
            prev=self.latest()
            if prev is not None and wire(prev['payload'])==raw:return prev['id']
            cur=self.db.execute('INSERT INTO workflow_datasets(plan,payload,created) VALUES(?,?,?)',(PIN,raw,time.time()));ident=cur.lastrowid
            rows=[(ident,CONTRACT['leftEntity'],r['id'],wire(r)) for r in left]+[(ident,CONTRACT['rightEntity'],r['id'],wire(r)) for r in right]
            self.db.executemany('INSERT INTO workflow_entities VALUES(?,?,?,?)',rows);return ident
        return self.tx(write)
    def enqueue(self,dataset):
        require('background_calculation');ident=uuid.uuid4().hex
        def write():
            self.dataset(dataset);self.db.execute("INSERT INTO workflow_jobs(id,plan,dataset,state,created) VALUES(?,?,?,'pending',?)",(ident,PIN,dataset,time.time()));self.event(ident,'queued');return ident
        return self.tx(write)
    def claim(self,owner,lease_seconds=300,*,now=None):
        require('background_calculation');now=time.time() if now is None else now
        if not owner or not 0<lease_seconds<=86400:raise ValueError('invalid worker lease')
        def write():
            expired=self.db.execute("SELECT id,fence FROM workflow_jobs WHERE plan=? AND state='running' AND lease<=? AND attempts>=3",(PIN,now)).fetchall()
            for row in expired:
                self.db.execute("UPDATE workflow_jobs SET state='failed',error='expired calculation attempt budget' WHERE id=?",(row['id'],));self.event(row['id'],'lease-exhausted',fence=row['fence'])
            row=self.db.execute("SELECT * FROM workflow_jobs WHERE plan=? AND attempts<3 AND (state='pending' OR (state='running' AND lease<=?)) ORDER BY created LIMIT 1",(PIN,now)).fetchone()
            if row is None:return None
            fence=row['fence']+1;self.db.execute("UPDATE workflow_jobs SET state='running',worker=?,lease=?,fence=?,attempts=attempts+1 WHERE id=?",(owner,now+lease_seconds,fence,row['id']));self.event(row['id'],'claimed',fence=fence)
            return {'job':row['id'],'owner':owner,'fence':fence,'payload':self.dataset(row['dataset'])}
        return self.tx(write)
    def owns(self,token,now):
        row=self.job(token['job']);return row if row['state']=='running' and row['worker']==token['owner'] and row['fence']==token['fence'] and row['lease']>now else None
    def publish(self,token,proposal,*,now=None):
        now=time.time() if now is None else now
        def write():
            row=self.owns(token,now)
            if row is None:return False
            payload=self.dataset(row['dataset'])
            if wire(payload)!=wire(token['payload']):raise ValueError('immutable dataset changed before publication')
            if proposal.get('state') not in ('optimal','bounded') or proposal.get('objectiveValues') is None:raise ValueError('no executable source proposal found')
            checked=validate_proposal(payload,proposal['assignments'])
            if checked['objectiveValues']!=proposal['objectiveValues'] or set(checked['unassigned'])!=set(proposal['unassigned']):raise ValueError('actual optimizer proposal witness changed')
            version=1;value={**proposal,'origin':'native-acquired-optimizer','proposalVersion':version}
            self.db.execute("UPDATE workflow_jobs SET state='proposed',proposal=?,proposal_version=?,original_optimum=?,worker=NULL,lease=NULL,error=NULL WHERE id=?",(wire(value),version,wire(value),token['job']))
            self.db.execute('INSERT INTO workflow_proposals VALUES(?,?,?,?,?)',(token['job'],version,'optimizer',wire(value),time.time()));self.event(token['job'],'proposed',version,token['fence']);return True
        return self.tx(write)
    def fail(self,token,*,now=None):
        now=time.time() if now is None else now
        def write():
            if self.owns(token,now) is None:return False
            self.db.execute("UPDATE workflow_jobs SET state='failed',error='original calculation failed',worker=NULL,lease=NULL WHERE id=?",(token['job'],));self.event(token['job'],'failed',fence=token['fence']);return True
        return self.tx(write)
    def work_one(self,owner=None):
        token=self.claim(owner or uuid.uuid4().hex)
        if token is None:return {'claimed':False}
        try:return {'claimed':True,'job':token['job'],'published':self.publish(token,solve(token['payload']))}
        except Exception:return {'claimed':True,'job':token['job'],'failureRecorded':self.fail(token)}
    def revise(self,ident,expected_version,assignments):
        require('revise_proposal')
        def write():
            row=self.job(ident)
            if row['state']!='proposed' or row['proposal_version']!=expected_version:raise ValueError('reviewed proposal revision changed')
            validated=validate_proposal(self.dataset(row['dataset']),assignments);original=parse(row['original_optimum']);optimal=bool(original.get('optimalityEstablished')) and validated['objectiveValues']==original['objectiveValues'];version=expected_version+1
            value={**validated,'state':'manual-revision','optimalityEstablished':optimal,'origin':'explicit operator revision','proposalVersion':version}
            self.db.execute('UPDATE workflow_jobs SET proposal=?,proposal_version=? WHERE id=?',(wire(value),version,ident));self.db.execute('INSERT INTO workflow_proposals VALUES(?,?,?,?,?)',(ident,version,'operator',wire(value),time.time()));self.event(ident,'revised',version);return value
        return self.tx(write)
    def approve(self,ident,expected_version):
        require('approve_proposal')
        def write():
            row=self.job(ident);latest=self.latest()
            if row['state']!='proposed' or row['proposal_version']!=expected_version or latest is None or latest['id']!=row['dataset']:raise ValueError('reviewed proposal or original dataset revision changed')
            p=parse(row['proposal']);validated=validate_proposal(self.dataset(row['dataset']),p['assignments'])
            if validated['objectiveValues']!=p['objectiveValues']:raise ValueError('proposal score changed')
            for item in validated['assignments']:
                old=self.db.execute("SELECT 1 FROM workflow_approved a JOIN workflow_jobs j ON j.id=a.job WHERE j.plan=? AND a.left_identity=? AND j.state IN ('approved','completed')",(PIN,item['leftId'])).fetchone()
                if old is not None:raise ValueError('original record already has a committed assignment')
            self.db.executemany("INSERT INTO workflow_approved(job,left_identity,right_identity,approval_version,state) VALUES(?,?,?,?,'assigned')",((ident,a['leftId'],a['rightId'],expected_version) for a in validated['assignments']))
            state='approved' if validated['assignments'] else 'completed';self.db.execute('UPDATE workflow_jobs SET state=? WHERE id=?',(state,ident));self.event(ident,'approved',expected_version);return {'approved':True,'version':expected_version,'state':state}
        return self.tx(write)
    def complete(self,ident,left_identity,expected_version):
        require('track_completion')
        def write():
            row=self.job(ident)
            if row['state']!='approved' or row['proposal_version']!=expected_version:raise ValueError('original approved assignment version changed')
            changed=self.db.execute("UPDATE workflow_approved SET state='completed',completed_at=? WHERE job=? AND left_identity=? AND approval_version=? AND state='assigned'",(time.time(),ident,left_identity,expected_version)).rowcount
            if not changed:raise ValueError('original approved unfinished assignment absent')
            self.event(ident,'assignment-completed',expected_version)
            if not self.db.execute("SELECT 1 FROM workflow_approved WHERE job=? AND state='assigned'",(ident,)).fetchone():self.db.execute("UPDATE workflow_jobs SET state='completed' WHERE id=?",(ident,));self.event(ident,'all-assignments-completed',expected_version)
            return True
        return self.tx(write)
    def cancel(self,ident):
        def write():
            self.job(ident);changed=self.db.execute("UPDATE workflow_jobs SET state='cancelled',worker=NULL,lease=NULL WHERE id=? AND state IN ('pending','running','proposed')",(ident,)).rowcount
            if changed:self.event(ident,'cancelled')
            return bool(changed)
        return self.tx(write)
    def status(self,ident):
        require('inspect_proposal');row=self.job(ident)
        return {'job':ident,'dataset':row['dataset'],'state':row['state'],'version':row['proposal_version'],'proposal':parse(row['proposal']),'attempts':row['attempts'],'error':row['error'],'approvedAssignments':[dict(r) for r in self.db.execute('SELECT left_identity,right_identity,state,approval_version,completed_at FROM workflow_approved WHERE job=? ORDER BY left_identity',(ident,))]}
    def jobs(self):
        require('inspect_proposal');return [dict(r) for r in self.db.execute('SELECT id,dataset,state,proposal_version,created FROM workflow_jobs WHERE plan=? ORDER BY created DESC',(PIN,))]
    def history(self,ident):
        self.job(ident);return {'events':[dict(r) for r in self.db.execute('SELECT event,version,fence,stamp FROM workflow_events WHERE job=? ORDER BY seq',(ident,))],'proposals':[{'version':r['version'],'origin':r['origin'],'proposal':parse(r['proposal'])} for r in self.db.execute('SELECT version,origin,proposal FROM workflow_proposals WHERE job=? ORDER BY version',(ident,))]}
