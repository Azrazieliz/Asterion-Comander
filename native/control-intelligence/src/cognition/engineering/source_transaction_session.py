"""Explicit, revision-fenced local transactions on the existing source journal.
No external effects: stage inputs derive only from operator values/earlier
actual pure source results. Review never commits partial source outcomes.
"""
import hashlib,json,pathlib,sys
from event_journal import EventJournal
from interfaces import shape
from system import run
from source_transaction_kernel import solve
raw=pathlib.Path(__file__).with_name('source_transaction_contract.json').read_bytes()
if hashlib.sha256(raw).hexdigest()!=EXPECTED_TRANSACTION_CONTRACT_SHA:raise ValueError('original transaction contract changed')
plan=json.loads(raw);commands=plan['actualOriginalCommandInterfaces']
def wire(v):return json.dumps(v,ensure_ascii=False,allow_nan=False,sort_keys=True,separators=(',',':'))
def digest(v):return hashlib.sha256(wire(v).encode('utf-8')).hexdigest()
def pointer(v,p):
    if not isinstance(p,str) or (p and not p.startswith('/')):raise ValueError('exact prior source result JSON pointer required')
    if not p:return v
    for token in p[1:].split('/'):
        if any(token[i]=='~' and (i+1==len(token) or token[i+1] not in '01') for i in range(len(token))):raise ValueError('invalid JSON pointer escape')
        key=token.replace('~1','/').replace('~0','~')
        if isinstance(v,list):
            if not key.isascii() or not key.isdigit() or (len(key)>1 and key[0]=='0'):raise ValueError('invalid prior array index')
            v=v[int(key)]
        elif isinstance(v,dict):v=v[key]
        else:raise ValueError('prior source result path unavailable')
    return v
def direct(initial,steps):
    if not isinstance(steps,list) or not steps:raise ValueError('nonempty explicit transaction steps required')
    if not shape(plan['actualSourceStateShape'],initial):raise ValueError('original transaction state shape changed')
    state=initial;receipts=[]
    for i,step in enumerate(steps):
        if type(step) is not dict or set(step)!={'operation','bindings'} or step['operation'] not in commands or type(step['bindings']) is not list:raise ValueError('exact original typed transaction step required')
        args={}
        for binding in step['bindings']:
            if type(binding) is not dict or type(binding.get('formal')) is not str or binding['formal'] in args:raise ValueError('unique original source argument binding required')
            kind=binding.get('kind')
            if kind=='literal' and set(binding)=={'formal','kind','value'}:value=binding['value']
            elif kind=='result' and set(binding)=={'formal','kind','stage','path'} and type(binding['stage']) is int and 0<=binding['stage']<i:value=pointer(receipts[binding['stage']]['result'],binding['path'])
            else:raise ValueError('only literal or preceding actual source result binding admitted')
            args[binding['formal']]=value
        spec=commands[step['operation']]
        if not shape(spec['actualOriginalTypedArguments'],args):raise ValueError('composed arguments violate original source interface')
        event={'operation':step['operation'],'arguments':args}
        try:result=run({'state':state,'event':event})
        except (ValueError,TypeError,KeyError,IndexError,ArithmeticError):return {'status':'rejected','state':initial,'receipts':receipts,'failedStage':i}
        if not shape(plan['actualSourceStateShape'],result['state']) or not shape(spec['actualOriginalSourceReturnShape'],result['result']):raise ValueError('original source transaction result interface changed')
        state=result['state'];receipts.append({'event':event,'result':result['result']})
    return {'status':'accepted','state':state,'receipts':receipts,'failedStage':None}
def review(session,version,initial,steps):
    reference=direct(initial,steps);native=solve({'initial':initial,'steps':steps})
    if wire(reference)!=wire(native):raise ValueError('native transaction and direct original source execution disagree; no commit')
    value={'session':session,'revision':version,'initial':initial,'steps':steps,'proposal':reference,'contract':EXPECTED_TRANSACTION_CONTRACT_SHA}
    return {**value,'reviewDigest':digest(value),'stateModified':False,'requiresExplicitCommit':True}
def execute(journal,session,req):
    if req['action']=='describe':return plan
    if req['action'] not in ('preview','commit'):raise ValueError('unknown source transaction command')
    with journal._connect() as db:
        if req['action']=='commit':
            db.execute('BEGIN IMMEDIATE');db.execute('CREATE TABLE IF NOT EXISTS source_transactions(session TEXT NOT NULL, identity TEXT NOT NULL, review TEXT NOT NULL, result TEXT NOT NULL, PRIMARY KEY(session,identity), FOREIGN KEY(session) REFERENCES sessions(identity))')
            identity=req['identity'];provided=req['reviewDigest']
            if type(identity) is not str or not identity.strip() or type(provided) is not str:raise ValueError('exact reviewed transaction identity required')
            existing=db.execute('SELECT review,result FROM source_transactions WHERE session=? AND identity=?',(session,identity)).fetchone()
            if existing:
                if existing[0]!=provided:raise ValueError('transaction identity has a different reviewed plan')
                previous=json.loads(existing[1]);
                if wire(previous['steps'])!=wire(req['steps']) or previous['originalRevision']!=req['revision']:raise ValueError('transaction retry changed original reviewed request')
                return previous
        row=db.execute('SELECT version,state FROM sessions WHERE identity=?',(session,)).fetchone()
        if row is None:raise ValueError('unknown original source journal session')
        if db.execute("SELECT 1 FROM events WHERE session=? AND phase='queued' LIMIT 1",(session,)).fetchone():raise ValueError('explicitly process existing queued source events first')
        result=review(session,row[0],json.loads(row[1]),req['steps'])
        if req['action']=='preview':return result
        if type(req['revision']) is not int or row[0]!=req['revision'] or result['reviewDigest']!=provided:raise ValueError('stale or different original transaction review; no commit')
        if result['proposal']['status']!='accepted':return result
        receipts=result['proposal']['receipts'];version=row[0]+len(receipts)
        if version>2**63-1:raise ValueError('journal revision exhausted')
        if db.execute('UPDATE sessions SET version=?,state=? WHERE identity=? AND version=?',(version,wire(result['proposal']['state']),session,row[0])).rowcount!=1:raise ValueError('original source revision changed')
        for i,r in enumerate(receipts):
            event_id='transaction:'+digest([session,identity,provided,i]);db.execute("INSERT INTO events(session,identity,argument,phase,result) VALUES(?,?,?,'completed',?)",(session,event_id,wire(r['event']),wire(r['result'])))
        output={'identity':identity,'reviewDigest':provided,'originalRevision':row[0],'revision':version,'steps':req['steps'],'receipts':receipts,'state':result['proposal']['state'],'stateModified':True}
        db.execute('INSERT INTO source_transactions VALUES(?,?,?,?)',(session,identity,provided,wire(output)));return output
if __name__=='__main__':
    if len(sys.argv)!=3:raise ValueError('usage: source_transaction_session.py JOURNAL SESSION')
    def unique(rows):
        out={}
        for k,v in rows:
            if k in out:raise ValueError('duplicate original source JSON key')
            out[k]=v
        return out
    req=json.load(sys.stdin,object_pairs_hook=unique,parse_constant=lambda _:(_ for _ in ()).throw(ValueError('finite source JSON required')))
    if req.get('action')=='describe':answer=plan
    else:answer=execute(EventJournal(sys.argv[1]),sys.argv[2],req)
    print(wire(answer))
