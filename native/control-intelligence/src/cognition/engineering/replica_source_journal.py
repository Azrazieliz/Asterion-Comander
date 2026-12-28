"""Local causal replica journal for the exact generated original reducer.
Peer bytes are explicitly provided, never fetched; merge is a separately
reviewed, revision-fenced operation after exhaustive native source replay.
"""
import argparse, contextlib, hashlib, json, math, pathlib, sqlite3, struct, sys, uuid
from interfaces import shape
from system import run
from replica_source_kernel import solve
PLAN=json.loads(pathlib.Path(__file__).with_name('replica_source_contract.json').read_text(encoding='utf-8'))
def wire(v):return json.dumps(v,ensure_ascii=False,allow_nan=False,sort_keys=True,separators=(',',':'))
def exact(text):
    def pairs(rows):
        out={}
        for k,v in rows:
            if k in out:raise ValueError('duplicate original replica JSON field')
            out[k]=v
        return out
    return json.loads(text,object_pairs_hook=pairs,parse_constant=lambda _:(_ for _ in ()).throw(ValueError('finite source JSON required')))
def tagged(v):
    if v is None:return 'n'
    if type(v) is bool:return 'b1' if v else 'b0'
    if type(v) is int:return 'i'+str(v)+';'
    if type(v) is float:
        if not math.isfinite(v):raise ValueError('finite original source value required')
        return 'f'+struct.pack('>d',v).hex()+';'
    if type(v) is str:return 's'+v.encode('utf-8').hex()+';'
    if type(v) is list:return 'a'+str(len(v))+'['+''.join(tagged(x) for x in v)+']'
    if type(v) is dict:
        if any(type(k) is not str for k in v):raise ValueError('original source record keys required')
        return 'o'+str(len(v))+'{'+''.join(tagged(k)+tagged(v[k]) for k in sorted(v,key=lambda k:k.encode('utf-8')))+'}'
    raise ValueError('original exact JSON source value required')
def pin(v):return hashlib.sha256(tagged(v).encode('ascii')).hexdigest()
PIN=pin({'reducer':PLAN['actualOriginalStateReducerDigest'],'merge':PLAN['actualNativeReplicaSearchProgramDigest'],'stateShape':PLAN['actualSourceStateShape'],'commands':PLAN['actualOriginalCommandInterfaces'],'normalization':PLAN['actualObservableSourceResultNormalization']})
COMMANDS={r['actualCommandIdentity']:r for r in PLAN['actualOriginalCommandInterfaces']}
NORMAL={r['operation']:r for r in PLAN['actualObservableSourceResultNormalization']}
def named(v):
    if type(v) is not str or not v.strip():raise ValueError('explicit original replica identity required')
    v.encode('utf-8');return v
def integer(v):
    if type(v) is not int or not 0<=v<2**63:raise ValueError('exact local replica revision required')
    return v
def grants(work,pending):
    if not 1<=integer(work) or not 2<=integer(pending):raise ValueError('positive inverse causal work and combined frontier/seen extent required')
def event_valid(e):
    if not isinstance(e,dict) or set(e)!={'operation','arguments'} or e['operation'] not in COMMANDS or not shape(COMMANDS[e['operation']]['actualOriginalTypedArguments'],e['arguments']):raise ValueError('original typed source replica event mismatch')
def pointer(v,p):
    if not p:return v
    for k in p[1:].split('/'):
        key=k.replace('~1','/').replace('~0','~');v=v[int(key)] if isinstance(v,list) else v[key]
    return v
def observable(event,result):
    row=NORMAL[event['operation']];mode=row['actualObservableResultMode']
    if mode=='state-only-result':return None
    if mode=='exact-nonstate-result-projections':return {p:pointer(result,p) for p in row['actualObservableSourceResultPaths']}
    return result
def event_id(initial,node):
    return pin({'contract':PIN,'genesis':pin(initial),'replica':node['replica'],'identity':node['identity'],'parents':node['parents'],'event':node['event'],'originalReceipt':node['originalReceipt']})
def heads(events):
    parents={p for n in events for p in n['parents']};return sorted(n['id'] for n in events if n['id'] not in parents)
def ledger(initial,events):
    if not shape(PLAN['actualSourceStateShape'],initial) or not isinstance(events,list):raise ValueError('original typed replica genesis or ledger mismatch')
    nodes={};identities=set()
    for n in events:
        if not isinstance(n,dict) or set(n)!={'id','replica','identity','parents','event','originalReceipt'}:raise ValueError('exact original replica event envelope required')
        named(n['replica']);named(n['identity']);event_valid(n['event']);parents=n['parents']
        if not isinstance(parents,list) or any(type(p)is not str for p in parents) or parents!=sorted(set(parents)):raise ValueError('exact original causal parents required')
        if not isinstance(n['originalReceipt'],dict) or set(n['originalReceipt'])!={'result','stateAfterDigest'} or type(n['originalReceipt']['stateAfterDigest']) is not str:raise ValueError('original historical receipt claim required')
        if n['id']!=event_id(initial,n) or n['id'] in nodes or (n['replica'],n['identity']) in identities:raise ValueError('original replica event identity conflict')
        nodes[n['id']]=n;identities.add((n['replica'],n['identity']))
    done=set();pending=set(nodes)
    while pending:
        ready={i for i in pending if set(nodes[i]['parents'])<=done}
        if not ready:raise ValueError('original replica causal graph missing parent or cyclic')
        done.update(ready);pending-=ready
    return [nodes[k] for k in sorted(nodes)]
def union(initial,left,right):
    merged={n['id']:n for n in ledger(initial,left)}
    for n in ledger(initial,right):
        if n['id'] in merged and pin(merged[n['id']])!=pin(n):raise ValueError('original replica event content changed')
        merged[n['id']]=n
    return ledger(initial,list(merged.values()))
def evaluate(frozen,cursor,work,pending):
    grants(work,pending)
    if cursor and len(cursor['frontier'])+len(cursor['seen'])>pending:raise ValueError('renew exact causal frontier/seen extent without discarding work')
    rows=[{'id':n['id'],'parents':n['parents'],'event':n['event']} for n in frozen['events']]
    r=solve({'initial':frozen['initial'],'events':rows,'cursor':cursor,'maxExpansions':work,'maxPendingStates':pending})
    if r['stateModified'] is not False or r['executionAuthorized'] is not False:raise ValueError('source replay cannot authorize state modification')
    if r['status']=='converged':
        candidate=r['convergedCandidate']
        if not shape(PLAN['actualSourceStateShape'],candidate['state']):raise ValueError('source replica converged state shape mismatch')
        for n in frozen['events']:
            actual=candidate['observableOutcomes'].get(n['id']);claimed=observable(n['event'],n['originalReceipt']['result'])
            if n['id'] not in candidate['observableOutcomes'] or pin(actual)!=pin(claimed):
                r={**r,'status':'historical-receipt-conflict','conflictWitness':{'event':n['id'],'actualSourceObservableOutcome':actual,'originalHistoricalClaim':claimed}};break
    return r
def replay_candidate(frozen,candidate):
    state=frozen['initial'];nodes={n['id']:n for n in frozen['events']};done=set();outcomes={}
    for identity in candidate['schedule']:
        n=nodes.get(identity)
        if n is None or identity in done or not set(n['parents'])<=done:raise ValueError('reviewed original causal schedule changed')
        actual=run({'state':state,'event':n['event']});state=actual['state'];outcomes[identity]=observable(n['event'],actual['result']);done.add(identity)
    if len(done)!=len(nodes) or pin(state)!=pin(candidate['state']) or pin(outcomes)!=pin(candidate['observableOutcomes']):raise ValueError('reviewed original causal proposal did not independently replay')
class ReplicaJournal:
    def __init__(self,path):
        self.path=path
        with self.tx() as db:
            db.execute('CREATE TABLE IF NOT EXISTS source_replica_sessions(contract TEXT NOT NULL,identity TEXT NOT NULL,replica TEXT NOT NULL,initial TEXT NOT NULL,state TEXT NOT NULL,events TEXT NOT NULL,revision INTEGER NOT NULL,PRIMARY KEY(contract,identity))')
            db.execute('CREATE TABLE IF NOT EXISTS source_replica_previews(id TEXT PRIMARY KEY,contract TEXT NOT NULL,session TEXT NOT NULL,base_revision INTEGER NOT NULL,request TEXT NOT NULL,cursor TEXT,result TEXT,version INTEGER NOT NULL DEFAULT 0,applied INTEGER NOT NULL DEFAULT 0)')
    @contextlib.contextmanager
    def tx(self):
        db=sqlite3.connect(self.path,timeout=30,isolation_level=None);db.row_factory=sqlite3.Row
        db.execute('BEGIN IMMEDIATE')
        try:yield db;db.execute('COMMIT')
        except BaseException:db.execute('ROLLBACK');raise
        finally:db.close()
    def row(self,db,session):
        r=db.execute('SELECT * FROM source_replica_sessions WHERE contract=? AND identity=?',(PIN,named(session))).fetchone()
        if r is None:raise ValueError('unknown original source replica session')
        return r
    def initialize(self,session,replica,initial):
        named(replica);ledger(initial,[])
        with self.tx() as db:
            db.execute('INSERT OR IGNORE INTO source_replica_sessions VALUES(?,?,?,?,?,?,0)',(PIN,named(session),replica,wire(initial),wire(initial),'[]'));r=self.row(db,session)
            if r['replica']!=replica or pin(exact(r['initial']))!=pin(initial):raise ValueError('existing original source replica genesis differs')
        return self.status(session)
    def status(self,session):
        with self.tx() as db:r=self.row(db,session);return {'session':session,'replica':r['replica'],'revision':r['revision'],'state':exact(r['state']),'eventCount':len(exact(r['events'])),'externalEffectsAuthorized':False}
    def append(self,session,revision,identity,event):
        integer(revision);named(identity);event_valid(event)
        with self.tx() as db:
            r=self.row(db,session)
            initial=exact(r['initial']);events=ledger(initial,exact(r['events']))
            for n in events:
                if n['replica']==r['replica'] and n['identity']==identity:
                    if pin(n['event'])!=pin(event):raise ValueError('original local event identity reused')
                    return {'alreadyCommitted':True,'event':n,'revision':r['revision']}
            if r['revision']!=revision:raise ValueError('original replica revision changed')
            actual=run({'state':exact(r['state']),'event':event})
            if not shape(PLAN['actualSourceStateShape'],actual['state']):raise ValueError('original source transition state shape mismatch')
            n={'replica':r['replica'],'identity':identity,'parents':heads(events),'event':event,'originalReceipt':{'result':actual['result'],'stateAfterDigest':pin(actual['state'])}}
            n['id']=event_id(initial,n);events=ledger(initial,events+[n])
            if revision>=2**63-1:raise ValueError('original replica revision exhausted')
            changed=db.execute('UPDATE source_replica_sessions SET state=?,events=?,revision=? WHERE contract=? AND identity=? AND revision=?',(wire(actual['state']),wire(events),revision+1,PIN,session,revision)).rowcount
            if changed!=1:raise ValueError('original replica local event revision conflict')
            return {'event':n,'revision':revision+1,'state':actual['state']}
    def export(self,session):
        with self.tx() as db:
            r=self.row(db,session);return {'contract':PIN,'initial':exact(r['initial']),'events':ledger(exact(r['initial']),exact(r['events'])),'replica':r['replica'],'claimedCurrentStateDigest':pin(exact(r['state'])),'revision':r['revision']}
    def preview(self,session,revision,peer,work,pending):
        integer(revision);grants(work,pending)
        with self.tx() as db:
            r=self.row(db,session)
            if r['revision']!=revision:raise ValueError('original replica revision changed')
            initial=exact(r['initial'])
            if not isinstance(peer,dict) or peer.get('contract')!=PIN or pin(peer.get('initial'))!=pin(initial):raise ValueError('original peer replica contract/genesis mismatch')
            frozen={'initial':initial,'events':union(initial,exact(r['events']),peer['events'])};ident=uuid.uuid4().hex
            db.execute('INSERT INTO source_replica_previews(id,contract,session,base_revision,request) VALUES(?,?,?,?,?)',(ident,PIN,session,revision,wire(frozen)))
        return self.resume(session,ident,work,pending)
    def preview_row(self,db,session,ident):
        r=db.execute('SELECT * FROM source_replica_previews WHERE id=? AND contract=? AND session=?',(named(ident),PIN,session)).fetchone()
        if r is None:raise ValueError('unknown original causal merge preview')
        return r
    def review(self,session,ident,row,result):
        if result['status']!='converged':return None
        candidate=result['convergedCandidate']
        return pin({'contract':PIN,'session':session,'preview':ident,'baseRevision':row['base_revision'],'frozenRequest':pin(exact(row['request'])),'candidate':candidate})
    def summarize(self,session,ident,row,result):
        return {'preview':ident,'baseRevision':row['base_revision'],'status':result['status'],'reviewDigest':self.review(session,ident,row,result),'convergedCandidate':result['convergedCandidate'] if result['status']=='converged' else None,'conflictWitness':result['conflictWitness'],'failureWitness':result['failureWitness'],'pendingStates':len(result['cursor']['frontier']),'seenStates':len(result['cursor']['seen']),'stateModified':False,'externalEffectsAuthorized':False}
    def resume(self,session,ident,work,pending):
        grants(work,pending)
        with self.tx() as db:
            r=self.row(db,session);saved=self.preview_row(db,session,ident)
            if r['revision']!=saved['base_revision'] or saved['applied']:raise ValueError('original replica changed or preview already applied')
            prior=exact(saved['result']) if saved['result'] else None
            if prior and prior['status']!='resource-frontier-pending':return self.summarize(session,ident,saved,prior)
            frozen=exact(saved['request']);cursor=exact(saved['cursor']) if saved['cursor'] else None
        actual=evaluate(frozen,cursor,work,pending)
        with self.tx() as db:
            current=self.row(db,session)
            if current['revision']!=saved['base_revision']:raise ValueError('original replica changed during merge preview')
            changed=db.execute('UPDATE source_replica_previews SET cursor=?,result=?,version=version+1 WHERE id=? AND version=? AND applied=0',(wire(actual['cursor']),wire(actual),ident,saved['version'])).rowcount
            if changed!=1:raise ValueError('original merge preview cursor changed concurrently')
        return self.summarize(session,ident,saved,actual)
    def apply(self,session,ident,revision,review_digest):
        integer(revision)
        with self.tx() as db:
            current=self.row(db,session);saved=self.preview_row(db,session,ident)
            if current['revision']!=revision or saved['base_revision']!=revision or saved['applied'] or not saved['result']:raise ValueError('original reviewed replica revision changed')
            result=exact(saved['result']);expected=self.review(session,ident,saved,result)
            if expected is None or expected!=review_digest:raise ValueError('exact converged causal merge review required')
            frozen=exact(saved['request']);candidate=result['convergedCandidate'];ledger(frozen['initial'],frozen['events']);replay_candidate(frozen,candidate)
            if pin(exact(current['events']))==pin(frozen['events']) and pin(exact(current['state']))==pin(candidate['state']):
                db.execute('UPDATE source_replica_previews SET applied=1 WHERE id=?',(ident,));return {'session':session,'revision':revision,'state':candidate['state'],'alreadyMerged':True,'reviewDigest':review_digest,'externalEffectsAuthorized':False}
            if revision>=2**63-1:raise ValueError('original replica revision exhausted')
            changed=db.execute('UPDATE source_replica_sessions SET state=?,events=?,revision=? WHERE contract=? AND identity=? AND revision=?',(wire(candidate['state']),wire(frozen['events']),revision+1,PIN,session,revision)).rowcount
            if changed!=1:raise ValueError('original reviewed merge revision conflict')
            db.execute('UPDATE source_replica_previews SET applied=1 WHERE id=?',(ident,))
        return {'session':session,'revision':revision+1,'state':candidate['state'],'mergedEventCount':len(frozen['events']),'reviewDigest':review_digest,'externalEffectsAuthorized':False}
def main():
    parser=argparse.ArgumentParser();parser.add_argument('--db',required=True);args=parser.parse_args();j=ReplicaJournal(args.db)
    for line in sys.stdin:
        try:
            r=exact(line);op=r['operation'];s=r['session']
            if op=='initialize':result=j.initialize(s,r['replica'],r['initial'])
            elif op=='status':result=j.status(s)
            elif op=='append':result=j.append(s,r['revision'],r['identity'],r['event'])
            elif op=='export':result=j.export(s)
            elif op=='preview':result=j.preview(s,r['revision'],r['peer'],r['maxExpansions'],r['maxPendingStates'])
            elif op=='resume':result=j.resume(s,r['preview'],r['maxExpansions'],r['maxPendingStates'])
            elif op=='apply':result=j.apply(s,r['preview'],r['revision'],r['reviewDigest'])
            else:raise ValueError('unknown original source replica operation')
        except Exception as error:result={'error':str(error),'stateModified':False}
        print(wire(result),flush=True)
if __name__=='__main__':main()
