"""Explicit local worker for invented pure mechanism + relational state.
No network calls, hidden daemon startup or external operation permissions.
"""
import argparse,json,os,sqlite3,time,uuid
from pathlib import Path
from system import run, STATE_FIELD
from relational_store import PLAN,PIN,encode,install,persist_output,list_entity

class Journal:
    def __init__(self,path):
        self.db=sqlite3.connect(path,isolation_level=None,timeout=30);self.db.row_factory=sqlite3.Row
        self.db.execute('PRAGMA foreign_keys=ON');self.db.execute('PRAGMA journal_mode=WAL');self.db.execute('PRAGMA synchronous=FULL')
        self.db.executescript('''
        CREATE TABLE IF NOT EXISTS relation_jobs(id TEXT PRIMARY KEY,plan TEXT NOT NULL,input TEXT NOT NULL,state TEXT NOT NULL,created REAL NOT NULL,base_state_rev INTEGER NOT NULL,attempts INTEGER NOT NULL DEFAULT 0,fence INTEGER NOT NULL DEFAULT 0,owner TEXT,lease REAL,result TEXT,error TEXT);
        CREATE TABLE IF NOT EXISTS relation_state(plan TEXT PRIMARY KEY,revision INTEGER NOT NULL,value TEXT NOT NULL);
        ''');self.tx(lambda:install(self.db))
    def tx(self,f):
        self.db.execute('BEGIN IMMEDIATE')
        try:r=f();self.db.execute('COMMIT');return r
        except BaseException:self.db.execute('ROLLBACK');raise
    def submit(self,data):
        if not isinstance(data,dict):raise ValueError('original source input record required')
        ident=uuid.uuid4().hex;payload=dict(data)
        def write():
            rev=0
            if STATE_FIELD is not None:
                current=self.db.execute('SELECT * FROM relation_state WHERE plan=?',(PIN,)).fetchone()
                if current is None:
                    if STATE_FIELD not in payload:raise ValueError('initial durable state required')
                    self.db.execute('INSERT INTO relation_state VALUES(?,?,?)',(PIN,0,encode(payload[STATE_FIELD])))
                else:rev=current['revision'];payload[STATE_FIELD]=json.loads(current['value'])
            self.db.execute("INSERT INTO relation_jobs(id,plan,input,state,created,base_state_rev) VALUES(?,?,?,'pending',?,?)",(ident,PIN,encode(payload),time.time(),rev));return ident
        return self.tx(write)
    def claim(self,owner,*,now=None):
        now=time.time() if now is None else now
        def write():
            self.db.execute("UPDATE relation_jobs SET state='failed',error='expired lease attempt budget' WHERE plan=? AND state='running' AND lease<=? AND attempts>=3",(PIN,now))
            row=self.db.execute("SELECT * FROM relation_jobs WHERE plan=? AND attempts<3 AND (state='pending' OR (state='running' AND lease<=?)) ORDER BY created LIMIT 1",(PIN,now)).fetchone()
            if row is None:return None
            fence=row['fence']+1;self.db.execute("UPDATE relation_jobs SET state='running',attempts=attempts+1,fence=?,owner=?,lease=? WHERE id=?",(fence,owner,now+300,row['id']));return {'job':row['id'],'owner':owner,'fence':fence,'input':json.loads(row['input'])}
        return self.tx(write)
    def owns(self,token,now):
        return self.db.execute("SELECT * FROM relation_jobs WHERE id=? AND plan=? AND state='running' AND owner=? AND fence=? AND lease>?",(token['job'],PIN,token['owner'],token['fence'],now)).fetchone()
    def commit(self,token,result,*,now=None):
        now=time.time() if now is None else now
        def write():
            row=self.owns(token,now)
            if row is None:return {'committed':False,'state':'stale-or-cancelled'}
            if STATE_FIELD is not None:
                current=self.db.execute('SELECT revision FROM relation_state WHERE plan=?',(PIN,)).fetchone()
                if current['revision']!=row['base_state_rev']:
                    self.db.execute("UPDATE relation_jobs SET state='conflict' WHERE id=?",(token['job'],));return {'committed':False,'state':'conflict'}
            persist_output(self.db,result,token['job'])
            if STATE_FIELD is not None:self.db.execute('UPDATE relation_state SET revision=revision+1,value=? WHERE plan=?',(encode(result[STATE_FIELD]),PIN))
            self.db.execute("UPDATE relation_jobs SET state='completed',result=?,owner=NULL,lease=NULL WHERE id=?",(encode(result),token['job']));return {'committed':True,'state':'completed'}
        return self.tx(write)
    def fail(self,token):
        def write():
            if self.owns(token,time.time()) is None:return False
            self.db.execute("UPDATE relation_jobs SET state='failed',error='source computation or relational integrity failed',owner=NULL,lease=NULL WHERE id=?",(token['job'],));return True
        return self.tx(write)
    def cancel(self,ident):return self.tx(lambda:bool(self.db.execute("UPDATE relation_jobs SET state='cancelled' WHERE id=? AND plan=? AND state IN ('pending','running')",(ident,PIN)).rowcount))
    def status(self,ident):
        row=self.db.execute('SELECT id,state,attempts,fence,result,error FROM relation_jobs WHERE id=? AND plan=?',(ident,PIN)).fetchone()
        if row is None:raise KeyError('unknown relational source job')
        result=dict(row);result['result']=json.loads(result['result']) if result['result'] else None;return result

def main():
    p=argparse.ArgumentParser();p.add_argument('--db',required=True);cmd=p.add_subparsers(dest='command',required=True)
    a=cmd.add_parser('submit');a.add_argument('input')
    for name in ('status','cancel'):
        a=cmd.add_parser(name);a.add_argument('job')
    a=cmd.add_parser('list');a.add_argument('entity');a.add_argument('--limit',type=int,default=100);a.add_argument('--after-json')
    a=cmd.add_parser('worker');a.add_argument('--watch',action='store_true');args=p.parse_args();j=Journal(args.db)
    if args.command=='submit':
        if (Path(__file__).parent/'service-graph-plan.json').exists():p.error('service-backed project uses individually reviewed service graph submission')
        result={'job':j.submit(json.loads(args.input))}
    elif args.command=='status':result=j.status(args.job)
    elif args.command=='cancel':result={'cancelled':j.cancel(args.job)}
    elif args.command=='list':result=list_entity(j.db,args.entity,limit=args.limit,after=json.loads(args.after_json) if args.after_json is not None else None)
    else:
        if (Path(__file__).parent/'service-graph-plan.json').exists():p.error('service-backed project uses the reviewed read graph worker')
        owner=f'{os.getpid()}-{uuid.uuid4().hex}'
        while True:
            token=j.claim(owner)
            if token is None:
                if args.watch:time.sleep(.25);continue
                result={'claimed':False};break
            try:result=j.commit(token,run(token['input']))
            except Exception:result={'failureRecorded':j.fail(token)}
            if not args.watch:break
    print(json.dumps(result,ensure_ascii=False,allow_nan=False))
if __name__=='__main__':main()
