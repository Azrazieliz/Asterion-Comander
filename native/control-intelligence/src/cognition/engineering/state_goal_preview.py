"""Local source workflow preview; never submits or commits source events."""
import argparse, hashlib, json, sqlite3, uuid
from contextlib import closing
from pathlib import Path
from interfaces import shape
from event_journal import EventJournal
from state_goal_planner import solve

CONTRACT_BYTES=Path(__file__).with_name('state_goal_planner_contract.json').read_bytes()
if hashlib.sha256(CONTRACT_BYTES).hexdigest()!=EXPECTED_PLANNER_CONTRACT_SHA:raise ValueError('original source planner contract changed')
CONTRACT=json.loads(CONTRACT_BYTES)
def wire(v):return json.dumps(v,ensure_ascii=False,allow_nan=False,sort_keys=True,separators=(',',':'))
def exact(text):
    def pairs(rows):
        result={}
        for k,v in rows:
            if k in result:raise ValueError('duplicate original source JSON field')
            result[k]=v
        return result
    return json.loads(text,object_pairs_hook=pairs,parse_constant=lambda _:(_ for _ in ()).throw(ValueError('finite source JSON required')))
def validate(request):
    if not isinstance(request,dict) or set(request)!={'goal','events'} or not isinstance(request['goal'],list) or not request['goal'] or not isinstance(request['events'],list):raise ValueError('explicit original goal projection and action domain required')
    fields=CONTRACT['actualExactDeclaredGoalProjectionRoles'];seen=set()
    predicates={r['actualGoalIdentity']:r for r in CONTRACT.get('actualSourceBooleanGoalConditions',[])}
    for r in request['goal']:
        if not isinstance(r,dict):raise ValueError('original typed goal required')
        if set(r)=={'path','equals'}:
            if not isinstance(r['path'],str) or r['path'] not in fields or not shape(fields[r['path']],r['equals']):raise ValueError('original typed target projection mismatch')
            key=('projection',r['path'])
        elif set(r)=={'predicate','arguments','equals'}:
            if not isinstance(r['predicate'],str) or r['predicate'] not in predicates or type(r['equals']) is not bool or not shape(predicates[r['predicate']]['actualOriginalTypedArguments'],r['arguments']):raise ValueError('original typed Boolean source predicate mismatch')
            key=('source-predicate',r['predicate'],wire(r['arguments']))
        else:raise ValueError('unrecognized source goal condition')
        if key in seen:raise ValueError('duplicate original source goal condition')
        seen.add(key)
    ops={r['actualCommandIdentity']:r['actualOriginalTypedArguments'] for r in CONTRACT['actualOriginalCommandInterfaces']}
    for r in request['events']:
        if not isinstance(r,dict) or set(r)!={'operation','arguments'} or r['operation'] not in ops or not shape(ops[r['operation']],r['arguments']):raise ValueError('explicit original typed source event mismatch')
def db(path):
    con=sqlite3.connect(path,timeout=30,isolation_level=None);con.row_factory=sqlite3.Row
    con.execute('CREATE TABLE IF NOT EXISTS source_goal_preview(id TEXT PRIMARY KEY, contract TEXT NOT NULL, session TEXT NOT NULL, base_revision INTEGER NOT NULL, initial TEXT NOT NULL, request TEXT NOT NULL, cursor TEXT, revision INTEGER NOT NULL DEFAULT 0, status TEXT NOT NULL)')
    return con
def snapshot(path,session):
    s=EventJournal(path).snapshot(session)
    if not shape(CONTRACT['actualSourceStateShape'],s['state']):raise ValueError('original source state contract mismatch')
    return s
def start(path,session,request,expansions):
    validate(request);s=snapshot(path,session);ident=uuid.uuid4().hex
    with closing(db(path)) as con:con.execute("INSERT INTO source_goal_preview(id,contract,session,base_revision,initial,request,status) VALUES(?,?,?,?,?,?,'pending')",(ident,EXPECTED_PLANNER_CONTRACT_SHA,session,s['version'],wire(s['state']),wire(request)))
    return resume(path,ident,expansions)
def resume(path,ident,expansions,session=None):
    if type(expansions) is not int or not 1<=expansions<2**63:raise ValueError('explicit positive search work quantum required')
    with closing(db(path)) as con:row=con.execute('SELECT * FROM source_goal_preview WHERE id=? AND contract=?',(ident,EXPECTED_PLANNER_CONTRACT_SHA)).fetchone()
    if row is None or session is not None and row['session']!=session:raise KeyError('unknown source goal preview in this session')
    s=snapshot(path,row['session'])
    if s['version']!=row['base_revision'] or wire(s['state'])!=row['initial']:raise ValueError('original application state changed; create a new preview')
    request=exact(row['request']);validate(request);cursor=exact(row['cursor']) if row['cursor'] else None
    if row['status']!='pending':
        return summary(ident,row['base_revision'],row['status'],cursor)
    goals=[{'kind':'projection' if 'path' in r else 'source-predicate',**r} for r in request['goal']]
    result=solve({'initial':s['state'],'goal':goals,'events':request['events'],'cursor':cursor,'maxExpansions':expansions})
    if result['executionAuthorized'] is not False:raise ValueError('planner cannot authorize event execution')
    state=result['cursor']
    s=snapshot(path,row['session'])
    if s['version']!=row['base_revision'] or wire(s['state'])!=row['initial']:raise ValueError('application state changed during planning; preview was not committed')
    status=result['status']
    with closing(db(path)) as con:
        con.execute('BEGIN IMMEDIATE')
        try:
            # Same transaction checks current application state and preview CAS.
            live=con.execute('SELECT version,state FROM sessions WHERE identity=?',(row['session'],)).fetchone()
            if live is None or live['version']!=row['base_revision'] or wire(exact(live['state']))!=row['initial']:raise ValueError('application state changed before preview publication')
            changed=con.execute('UPDATE source_goal_preview SET cursor=?,revision=revision+1,status=? WHERE id=? AND revision=?',(wire(state),status if status!='resource-frontier-pending' else 'pending',ident,row['revision'])).rowcount
            if changed!=1:raise ValueError('preview cursor changed; reopen current preview')
            con.execute('COMMIT')
        except BaseException:con.execute('ROLLBACK');raise
    return summary(ident,row['base_revision'],status,state)
def summary(ident,revision,status,state):
    return {'preview':ident,'originalStateRevision':revision,'status':status,'actions':state['solution'] if state else None,'goalState':state['goalState'] if state else None,'frontierCount':len(state['frontier']) if state else 0,'expanded':state['expanded'] if state else 0,'eventSubmissionAuthorized':False,'applicationStateModified':False}
def main():
    p=argparse.ArgumentParser();p.add_argument('--db',required=True);ops=p.add_subparsers(dest='operation',required=True)
    s=ops.add_parser('start');s.add_argument('session');s.add_argument('request');s.add_argument('--expansions',type=int,required=True)
    r=ops.add_parser('resume');r.add_argument('preview');r.add_argument('--expansions',type=int,required=True)
    a=p.parse_args();result=start(a.db,a.session,exact(a.request),a.expansions) if a.operation=='start' else resume(a.db,a.preview,a.expansions)
    print(wire(result))
if __name__=='__main__':main()
