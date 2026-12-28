"""Exact local source-derived reactive draft lifecycle.
Only the explicitly selected draft is persisted; partial source outputs are
previews and are never published as a completed original computation.
"""
import argparse, copy, hashlib, json, pathlib, sqlite3, sys, threading
from contextlib import closing
from interfaces import shape
from reactive_kernel import solve
from system import run
BYTES=pathlib.Path(__file__).with_name('reactive_source_architecture.json').read_bytes()
PLAN=json.loads(BYTES);PIN=hashlib.sha256(BYTES).hexdigest()
INPUT=PLAN['actualOriginalInputShape'];OUTPUT=PLAN['actualOriginalOutputShape'];COMPONENTS=PLAN['actualSourceResultComponents']
def wire(v):return json.dumps(v,ensure_ascii=False,allow_nan=False,sort_keys=True,separators=(',',':'))
def exact(text):
    def pairs(rows):
        out={}
        for k,v in rows:
            if k in out:raise ValueError('duplicate original draft field')
            out[k]=v
        return out
    return json.loads(text,object_pairs_hook=pairs,parse_constant=lambda _:(_ for _ in ()).throw(ValueError('finite original draft value required')))
def required_missing(draft):return [k for k in INPUT['fields'] if k not in INPUT.get('optionalFields',[]) and k not in draft]
def validate_patch(draft,changes,remove):
    if not isinstance(changes,dict) or not isinstance(remove,list) or any(not isinstance(k,str) for k in remove) or len(set(remove))!=len(remove) or set(changes).intersection(remove):raise ValueError('explicit nonoverlapping typed draft updates required')
    candidate=copy.deepcopy(draft)
    for k,v in changes.items():
        spec=INPUT['fields'].get(k)
        if spec is None and not INPUT.get('additional',False):raise ValueError('unknown original input role: '+k)
        if spec is not None and not shape(spec,v):raise ValueError('original typed input role mismatch: '+k)
        candidate[k]=copy.deepcopy(v)
    for k in remove:
        if k not in INPUT['fields'] and k not in candidate:raise ValueError('unknown original draft removal role')
        candidate.pop(k,None)
    changed={k for k in set(candidate)|set(draft) if k not in candidate or k not in draft or wire(candidate[k])!=wire(draft[k])}
    return candidate,changed
def evaluate(draft,previous=None,changed=None):
    complete_input=shape(INPUT,draft);preview={};executed=[]
    for spec in COMPONENTS:
        ident=spec['id'];roles=set(spec['actualSourceDependencyInputRoles']);full=spec['actualRequiresCompleteInput']
        missing=required_missing(draft) if full else sorted(roles-set(draft))
        if (full and not complete_input) or missing:
            preview[ident]={'status':'missing-original-input','missingRoles':missing};continue
        if previous is not None and ident in previous and changed is not None and (not changed if full else roles.isdisjoint(changed)):
            preview[ident]=previous[ident];continue
        component_input=draft if full else {k:draft[k] for k in roles}
        executed.append(ident)
        try:
            result=solve({'component':ident,'input':component_input})
            if not shape(spec['actualOriginalResultShape'],result):raise ValueError('original source component result type mismatch')
            preview[ident]={'status':'available-preview','value':result}
        except Exception as error:preview[ident]={'status':'source-preview-unresolved','error':str(error)}
    final=None;full_error=None
    if complete_input:
        try:final=run(draft)
        except Exception as error:full_error=str(error)
        if final is not None:
            if not shape(OUTPUT,final):raise ValueError('original whole source result shape mismatch')
            for spec in COMPONENTS:
                ident=spec['id'];field=spec['actualOriginalResultField'];current=preview[ident]
                if field not in final:raise ValueError('original guaranteed result role missing')
                if current['status']=='available-preview' and wire(current['value'])!=wire(final[field]):raise ValueError('independent source preview contradicted original complete output')
                if current['status']=='source-preview-unresolved':raise ValueError('source preview failed while exact original whole source succeeded')
                preview[ident]={'status':'original-whole-source-confirmed' if current['status']=='available-preview' else 'whole-source-only','value':final[field]}
    return {'components':preview,'computedComponentsThisRevision':executed,'sourceInputComplete':complete_input,'originalWholeComputationComplete':final is not None,'originalCompleteOutput':final,'originalWholeSourceError':full_error,'applicationStateCommitted':False,'externalEffectsAuthorized':False}
class ReactiveSession:
    def __init__(self,db=None,identity=None):
        self._lock=threading.RLock();self._db=db;self._identity=identity;self._revision=0;self._draft={};self._view=None
        if db is not None:
            if not isinstance(identity,str) or not identity.strip():raise ValueError('explicit original draft identity required for persistence')
            with closing(self._connect()) as con:
                con.execute('CREATE TABLE IF NOT EXISTS reactive_source_drafts(plan TEXT NOT NULL,identity TEXT NOT NULL,revision INTEGER NOT NULL,draft TEXT NOT NULL,PRIMARY KEY(plan,identity))')
                con.execute('INSERT OR IGNORE INTO reactive_source_drafts VALUES(?,?,0,?)',(PIN,identity,'{}'))
    def _connect(self):
        con=sqlite3.connect(self._db,timeout=30,isolation_level=None);con.row_factory=sqlite3.Row;return con
    def _read(self,con=None):
        if con is None:return self._revision,self._draft
        row=con.execute('SELECT revision,draft FROM reactive_source_drafts WHERE plan=? AND identity=?',(PIN,self._identity)).fetchone()
        if row is None:raise ValueError('unknown exact original source draft')
        return row['revision'],exact(row['draft'])
    def _snapshot(self,revision,draft,view):
        return copy.deepcopy({'revision':revision,'draft':draft,**view,'draftPersisted':self._db is not None})
    def _refresh(self,revision,draft):
        if self._view is None or revision!=self._revision or wire(draft)!=wire(self._draft):
            self._view=evaluate(draft);self._revision=revision;self._draft=copy.deepcopy(draft)
        return self._snapshot(revision,draft,self._view)
    def inspect(self):
        with self._lock:
            if self._db is None:return self._refresh(self._revision,self._draft)
            with closing(self._connect()) as con:return self._refresh(*self._read(con))
    def _patch(self,revision,draft,request):
        if not isinstance(request,dict) or set(request)!={'expectedRevision','set','remove'} or type(request['expectedRevision']) is not int or request['expectedRevision']!=revision:raise ValueError('original draft revision changed; reopen before editing')
        candidate,changed=validate_patch(draft,request['set'],request['remove'])
        if not changed and self._view is not None and self._revision==revision and wire(self._draft)==wire(draft):return revision,candidate,{**self._view,"computedComponentsThisRevision":[]}
        if not changed:return revision,candidate,evaluate(candidate)
        if revision>=2**63-1:raise ValueError('start a new original source draft revision')
        previous=self._view['components'] if self._view is not None and self._revision==revision and wire(self._draft)==wire(draft) else None
        # A completed current source view is still a valid previous partial
        # computation only for unchanged exact dependency roles.
        if previous is not None:
            previous={k:({'status':'available-preview','value':v['value']} if v['status']=='original-whole-source-confirmed' else v) for k,v in previous.items() if v['status']!='whole-source-only'}
        return revision+1,candidate,evaluate(candidate,previous,changed)
    def patch(self,request):
        with self._lock:
            if self._db is None:
                revision,draft,view=self._patch(self._revision,self._draft,request)
            else:
                with closing(self._connect()) as con:
                    con.execute('BEGIN IMMEDIATE')
                    try:
                        base,draft=self._read(con);revision,draft,view=self._patch(base,draft,request)
                        if revision!=base and con.execute('UPDATE reactive_source_drafts SET revision=?,draft=? WHERE plan=? AND identity=? AND revision=?',(revision,wire(draft),PIN,self._identity,base)).rowcount!=1:raise ValueError('original draft changed concurrently')
                        con.execute('COMMIT')
                    except BaseException:con.execute('ROLLBACK');raise
            self._revision=revision;self._draft=copy.deepcopy(draft);self._view=view
            return self._snapshot(revision,draft,view)
def main():
    parser=argparse.ArgumentParser();parser.add_argument('--db');parser.add_argument('--session');args=parser.parse_args();session=ReactiveSession(args.db,args.session)
    for line in sys.stdin:
        try:
            request=exact(line);result=session.inspect() if request=={'operation':'inspect'} else session.patch(request)
        except Exception as error:result={'error':str(error),'draftUpdateCommitted':False}
        print(wire(result),flush=True)
if __name__=='__main__':main()
