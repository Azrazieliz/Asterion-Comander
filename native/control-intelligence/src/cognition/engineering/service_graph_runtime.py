"""Generated source-review service DAG. Importing never contacts a network.
Only an explicitly approved immutable request can be claimed by a live worker.
"""
import copy, hashlib, json, os, sqlite3, ssl, time, urllib.error, urllib.parse, urllib.request, uuid
from pathlib import Path
from system import run, STATE_FIELD
from interfaces import shape
PLAN=json.loads((Path(__file__).parent/'service-graph-plan.json').read_text(encoding='utf-8'))
STAGES={r['id']:r for r in PLAN['stages']}
PIN=PLAN['frozenEffectArchitectureDigest']
INTERMEDIATE=PLAN['architecture'].get('actualLatentContextNamespace')
if PLAN.get('actualSourceDependencyReadinessProgram'):
    from service_graph_readiness import solve as native_dependency_ready
else:
    native_dependency_ready=None
if PLAN.get('actualSourceOccurrenceReadinessProgram'):
    from service_graph_occurrence_readiness import solve as native_occurrence_ready
else:
    native_occurrence_ready=None
if PLAN.get('actualSourceCardinalityProgram'):
    from service_graph_cardinality import solve as native_cardinality
else:
    native_cardinality=None
if PLAN.get('actualSourcePaginationProgram'):
    from service_graph_pagination import solve as native_pagination
else:
    native_pagination=None
_MISSING_ROW=object()
_MISSING_CURSOR=object()
MAX_BODY=2*1024*1024

def encoded(value): return json.dumps(value,ensure_ascii=False,allow_nan=False,sort_keys=True,separators=(',',':'))
def digest(value): return hashlib.sha256(encoded(value).encode('utf-8')).hexdigest()
def pointer(value,path):
    if path=='': return value
    if not path.startswith('/'): raise ValueError('invalid original role projection')
    for key in path[1:].split('/'):
        value=value[key.replace('~1','/').replace('~0','~')]
    return value

def matches(spec,value):
    k=spec['kind']
    if k=='record': return isinstance(value,dict) and (spec.get('additional',False) or set(value)==set(spec['fields'])) and all(n in value and matches(s,value[n]) for n,s in spec['fields'].items())
    if k=='array': return isinstance(value,list) and ('length' not in spec or len(value)==spec['length']) and all(matches(spec['items'],x) for x in value)
    if k=='union': return any(matches(option,value) for option in spec['options'])
    return shape(spec,value) and (k not in ('integer','number') or (value>=spec.get('minimum',value) and value<=spec.get('maximum',value)))

def project(value,spec):
    if spec['kind']=='record': value={k:project(value[k],s) for k,s in spec['fields'].items()}
    elif spec['kind']=='array': value=[project(v,spec['items']) for v in value]
    if not matches(spec,value): raise ValueError('reviewed service response projection type mismatch')
    return value

def set_role(context,path,value):
    fields=[x.replace('~1','/').replace('~0','~') for x in path[1:].split('/')];at=context
    for n in fields[:-1]: at=at.setdefault(n,{})
    if fields[-1] in at: raise ValueError('service-bound input cannot be replaced')
    at[fields[-1]]=value

def scalar(v):
    if isinstance(v,bool):return 'true' if v else 'false'
    if isinstance(v,str) or type(v) is int:return str(v)
    raise ValueError('invalid scalar original request parameter')

def stage_identity(stage):
    if stage in STAGES:return stage,None
    template,sep,ordinal=stage.rpartition('#')
    if not sep or template not in STAGES or not STAGES[template].get('cardinality') or not ordinal.isascii() or not ordinal.isdigit() or str(int(ordinal))!=ordinal:raise ValueError('unknown original source occurrence identity')
    return template,int(ordinal)

def cardinality_paths(raw,depth):
    result=[]
    def visit(value,remaining,path):
        if not remaining:result.append(path);return
        if not isinstance(value,list):raise ValueError('original hierarchical source collection shape changed')
        for index,item in enumerate(value):visit(item,remaining-1,path+[index])
    visit(raw,depth,[])
    return result

def source_at_index_path(raw,path):
    for index in path:
        if type(index) is not int or index<0 or not isinstance(raw,list) or index>=len(raw):raise ValueError('original source occurrence index path changed')
        raw=raw[index]
    return raw

def checked_paths(template,raw):
    card=STAGES[template]['cardinality'];depth=card.get('actualSourceCollectionDepth',1)
    if not matches(card['actualSourceListShape'],raw):raise ValueError('original source collection type mismatch')
    paths=cardinality_paths(raw,depth)
    if native_cardinality is not None:
        actual=native_cardinality({'stage':template,'operation':'layout','sourceList':raw,'results':[]})
        if actual!=paths:raise ValueError('native source cardinality layout disagrees with exact original source traversal')
    return paths

def checked_gather(template,raw,results):
    card=STAGES[template]['cardinality'];depth=card.get('actualSourceCollectionDepth',1)
    if card.get('actualGatherMode')=='preserve-source-shape':
        iterator=iter(results)
        def visit(value,remaining):
            if not remaining:
                try:return next(iterator)
                except StopIteration:raise ValueError('missing original nested occurrence result') from None
            if not isinstance(value,list):raise ValueError('original hierarchical source collection shape changed')
            return [visit(item,remaining-1) for item in value]
        gathered=visit(raw,depth)
        try:next(iterator);raise ValueError('surplus original nested occurrence result')
        except StopIteration:pass
    else:
        if len(cardinality_paths(raw,depth))!=len(results):raise ValueError('original source occurrence count mismatch')
        gathered=results
    if native_cardinality is not None:
        actual=native_cardinality({'stage':template,'operation':'gather','sourceList':raw,'results':results})
        if encoded(actual)!=encoded(gathered):raise ValueError('native source cardinality gather disagrees with exact source traversal')
    return gathered

def request(stage,context,occurrence_row=_MISSING_ROW,continuation_cursor=_MISSING_CURSOR):
    template,ordinal=stage_identity(stage);spec=STAGES[template];card=spec.get('cardinality')
    if card:
        if ordinal is None:raise ValueError('collection group is not an external request')
        if occurrence_row is _MISSING_ROW:
            rows=pointer(context,card['actualSourceListPath']);paths=checked_paths(template,rows)
            if ordinal>=len(paths):raise ValueError('source collection occurrence no longer exists')
            occurrence_row=source_at_index_path(rows,paths[ordinal])
        if not matches(card.get('actualOccurrenceRowShape',card['actualSourceListShape']['items']),occurrence_row):raise ValueError('exact source occurrence row shape changed')
        namespace=card['actualRowContextNamespace']
        if namespace in context:raise ValueError('reserved source occurrence context')
        context={**context,namespace:occurrence_row}
    net=spec['network'];base=urllib.parse.urlsplit(net['originalServiceBaseUrl'])
    if net['method']!='GET' or base.scheme!='https' or base.netloc!=net['approvedOrigin'] or base.username or base.password or base.query or base.fragment:raise ValueError('reviewed HTTPS origin changed')
    path=net['originalPathTemplate'];query=[];pagination=spec.get('pagination')
    if continuation_cursor is not _MISSING_CURSOR and (not pagination or continuation_cursor is None):raise ValueError('invalid original cursor continuation')
    for param in net['requestParameterBindings']:
        if pagination and param['name']==pagination['actualCursorQueryParameter']:
            if continuation_cursor is not _MISSING_CURSOR:continue
            try:v=pointer(context,param['originalInputField'])
            except (KeyError,TypeError):
                if not param.get('required'):continue
                raise
        else:v=pointer(context,param['originalInputField'])
        if not matches(param['schema'],v):raise ValueError('reviewed request parameter type mismatch')
        quoted=urllib.parse.quote(scalar(v),safe='-._~')
        if param['location']=='path':path=path.replace('{'+param['name']+'}',quoted)
        else:query.append(urllib.parse.quote(param['name'],safe='-._~')+'='+quoted)
    if continuation_cursor is not _MISSING_CURSOR:
        if not matches(pagination['actualCursorParameterShape'],continuation_cursor):raise ValueError('reviewed original continuation cursor type mismatch')
        query.append(urllib.parse.quote(pagination['actualCursorQueryParameter'],safe='-._~')+'='+urllib.parse.quote(scalar(continuation_cursor),safe='-._~'))
    if '{' in path or '}' in path or '..' in path:raise ValueError('unresolved original request path')
    url=net['originalServiceBaseUrl'].rstrip('/')+path+('?'+'&'.join(query) if query else '')
    # Approval includes documented credential alias and header identity, never a secret.
    return {'method':'GET','url':url,'authentication':net['authentication']}

class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self,*args,**kwargs): raise ValueError('redirect not approved')

def live_transport(journal,token):
    if PLAN.get('complete') is not True or PLAN.get('state')!='native-independently-qualified-source-service-graph' or PLAN.get('networkExecutionAuthorized') is not False:
        raise ValueError('independent source service graph evidence is not qualified')
    prepared=journal.authorize_transport(token)
    url=prepared['url'];headers={'Accept':'application/json'};auth=prepared['authentication']
    if auth is not None:
        secret=os.environ.get(auth['operatorEnvironmentAlias'])
        if not secret or '\r' in secret or '\n' in secret:raise ValueError('reviewed credential is unavailable')
        headers[auth['headerName']]=('Bearer '+secret) if auth['credentialMode']=='bearer' else secret
    opener=urllib.request.build_opener(NoRedirect(),urllib.request.ProxyHandler({}),urllib.request.HTTPSHandler(context=ssl.create_default_context()))
    req=urllib.request.Request(url,method='GET',headers=headers)
    try:
        with opener.open(req,timeout=30) as response:
            if response.status!=200 or response.geturl()!=url:raise ValueError('unexpected reviewed response status or origin')
            raw=response.read(MAX_BODY+1)
            if len(raw)>MAX_BODY:raise ValueError('reviewed service response extent')
            return json.loads(raw,parse_constant=lambda _:(_ for _ in ()).throw(ValueError('nonfinite JSON value')))
    except urllib.error.HTTPError as error:
        # Never persist raw response/error body which may echo credentials.
        if error.code==429 or 500<=error.code<=599:raise TransientRead('reviewed service temporarily unavailable') from None
        raise ValueError('reviewed service HTTP status '+str(error.code)) from None
    except (TimeoutError,urllib.error.URLError):raise TransientRead('reviewed service transport unavailable') from None

class TransientRead(Exception):pass

class Journal:
    def __init__(self,path):
        self.db=sqlite3.connect(path,timeout=30,isolation_level=None);self.db.row_factory=sqlite3.Row
        self.db.execute('PRAGMA foreign_keys=ON');self.db.execute('PRAGMA journal_mode=WAL');self.db.execute('PRAGMA synchronous=FULL')
        self.db.executescript('''
        CREATE TABLE IF NOT EXISTS graph_jobs(id TEXT PRIMARY KEY,plan TEXT NOT NULL,context TEXT NOT NULL,state TEXT NOT NULL,rev INTEGER NOT NULL DEFAULT 0,base_state_rev INTEGER NOT NULL,created REAL NOT NULL,result TEXT);
        CREATE TABLE IF NOT EXISTS graph_stages(job TEXT NOT NULL REFERENCES graph_jobs(id),stage TEXT NOT NULL,state TEXT NOT NULL,fence INTEGER NOT NULL DEFAULT 0,attempts INTEGER NOT NULL DEFAULT 0,request TEXT,approval TEXT,lease REAL,owner TEXT,error TEXT,PRIMARY KEY(job,stage));
        CREATE TABLE IF NOT EXISTS graph_state(plan TEXT PRIMARY KEY,revision INTEGER NOT NULL,value TEXT NOT NULL);
        CREATE TABLE IF NOT EXISTS graph_occurrence_results(job TEXT NOT NULL REFERENCES graph_jobs(id),template TEXT NOT NULL,ordinal INTEGER NOT NULL,value TEXT NOT NULL,PRIMARY KEY(job,template,ordinal));
        CREATE TABLE IF NOT EXISTS graph_occurrence_groups(job TEXT NOT NULL REFERENCES graph_jobs(id),template TEXT NOT NULL,extent INTEGER NOT NULL,received INTEGER NOT NULL DEFAULT 0,PRIMARY KEY(job,template));
        CREATE TABLE IF NOT EXISTS graph_occurrence_paths(job TEXT NOT NULL REFERENCES graph_jobs(id),template TEXT NOT NULL,ordinal INTEGER NOT NULL,index_path TEXT NOT NULL,PRIMARY KEY(job,template,ordinal));
        CREATE TABLE IF NOT EXISTS graph_page_progress(job TEXT NOT NULL REFERENCES graph_jobs(id),stage TEXT NOT NULL,ordinal INTEGER NOT NULL,cursor TEXT,lineage_digest TEXT NOT NULL,terminal INTEGER NOT NULL DEFAULT 0,PRIMARY KEY(job,stage));
        CREATE TABLE IF NOT EXISTS graph_page_results(job TEXT NOT NULL REFERENCES graph_jobs(id),stage TEXT NOT NULL,ordinal INTEGER NOT NULL,value TEXT NOT NULL,value_digest TEXT NOT NULL,PRIMARY KEY(job,stage,ordinal));
        CREATE TABLE IF NOT EXISTS graph_page_cursor_pins(job TEXT NOT NULL REFERENCES graph_jobs(id),stage TEXT NOT NULL,cursor_digest TEXT NOT NULL,PRIMARY KEY(job,stage,cursor_digest));
        CREATE TABLE IF NOT EXISTS graph_events(seq INTEGER PRIMARY KEY AUTOINCREMENT,job TEXT NOT NULL,stage TEXT,event TEXT NOT NULL,stamp REAL NOT NULL);
        ''')
    def tx(self,f):
        self.db.execute('BEGIN IMMEDIATE')
        try:r=f();self.db.execute('COMMIT');return r
        except BaseException:self.db.execute('ROLLBACK');raise
    def event(self,job,stage,event):self.db.execute('INSERT INTO graph_events(job,stage,event,stamp) VALUES(?,?,?,?)',(job,stage,event,time.time()))
    def clear_intermediate(self,ident):
        self.db.execute('DELETE FROM graph_occurrence_results WHERE job=?',(ident,))
        self.db.execute('DELETE FROM graph_page_progress WHERE job=?',(ident,))
        self.db.execute('DELETE FROM graph_page_results WHERE job=?',(ident,))
        self.db.execute('DELETE FROM graph_page_cursor_pins WHERE job=?',(ident,))
        if INTERMEDIATE is None:return
        context=json.loads(self.job(ident)['context'])
        if INTERMEDIATE in context:
            context.pop(INTERMEDIATE,None)
            self.db.execute('UPDATE graph_jobs SET context=? WHERE id=?',(encoded(context),ident))
    def job(self,ident):
        row=self.db.execute('SELECT * FROM graph_jobs WHERE id=? AND plan=?',(ident,PIN)).fetchone()
        if row is None:raise KeyError('unknown source graph job')
        return row
    def submit(self,data):
        if not isinstance(data,dict):raise ValueError('original request input record required')
        context=copy.deepcopy(data);ident=uuid.uuid4().hex
        if (INTERMEDIATE is not None and INTERMEDIATE in context) or PLAN['architecture'].get('actualSourceOccurrenceContextNamespace') in context:raise ValueError('source-derived intermediate context cannot be submitted by the caller')
        def insert():
            revision=0
            if STATE_FIELD is not None:
                current=self.db.execute('SELECT * FROM graph_state WHERE plan=?',(PIN,)).fetchone()
                if current is None:
                    if STATE_FIELD not in context:raise ValueError('initial durable state required')
                    self.db.execute('INSERT INTO graph_state VALUES(?,?,?)',(PIN,0,encoded(context[STATE_FIELD])))
                else:revision=current['revision'];context[STATE_FIELD]=json.loads(current['value'])
            for path in PLAN['architecture']['boundSourceInputPaths']:
                try:pointer(context,path)
                except (KeyError,TypeError):continue
                raise ValueError('service-bound input field must be absent')
            self.db.execute("INSERT INTO graph_jobs(id,plan,context,state,base_state_rev,created) VALUES(?,?,?,'active',?,?)",(ident,PIN,encoded(context),revision,time.time()))
            self.db.executemany("INSERT INTO graph_stages(job,stage,state) VALUES(?,?,'pending')",((ident,stage) for stage in STAGES));self.event(ident,None,'submitted');self.expand_ready_groups(ident);return ident
        return self.tx(insert)
    def _states(self,ident):
        return {row['stage']:row['state'] for row in self.db.execute('SELECT stage,state FROM graph_stages WHERE job=?',(ident,))}
    def _template_states(self,ident):
        return {row['stage']:row['state'] for row in self.db.execute("SELECT stage,state FROM graph_stages WHERE job=? AND instr(stage,'#')=0",(ident,))}
    def _extent(self,ident,template):
        row=self.db.execute('SELECT extent FROM graph_occurrence_groups WHERE job=? AND template=?',(ident,template)).fetchone()
        return row['extent'] if row else None
    def ready(self,ident,stage,states=None):
        template,ordinal=stage_identity(stage);spec=STAGES[template];card=spec.get('cardinality') or {};parent=card.get('actualPerOccurrencePredecessor')
        if states is None:
            states=self._template_states(ident)
            if ordinal is not None:
                for key in [stage]+([f'{parent}#{ordinal}'] if parent is not None else []):
                    row=self.db.execute('SELECT state FROM graph_stages WHERE job=? AND stage=?',(ident,key)).fetchone()
                    if row is not None:states[key]=row['state']
        if parent is not None and ordinal is not None:
            predecessor=f'{parent}#{ordinal}';predecessor_state=states.get(predecessor,'pending')
            expected=states.get(parent) in ('expanded','completed') and predecessor_state=='completed' and all(states.get(prior)=='completed' for prior in spec['dependencies'] if prior!=parent)
            if native_occurrence_ready is None:raise ValueError('original source same-ordinal readiness program missing')
            actual=native_occurrence_ready({'stage':template,'states':{key:states[key] for key in STAGES},'predecessorOccurrenceState':predecessor_state})
            if type(actual) is not bool or actual!=expected:raise ValueError('native source occurrence readiness disagrees with durable predecessor')
        else:
            expected=all(states.get(prior)=='completed' for prior in spec['dependencies'])
            if native_dependency_ready is not None:
                actual=native_dependency_ready({'stage':template,'states':{key:states[key] for key in STAGES}})
                if type(actual) is not bool or actual!=expected:raise ValueError('generated native source readiness disagrees with exact original dependency graph')
        return expected and (ordinal is None or states.get(template)=='expanded' and stage in states)
    def _page_progress(self,ident,stage,context):
        spec=STAGES[stage]['pagination'];row=self.db.execute('SELECT * FROM graph_page_progress WHERE job=? AND stage=?',(ident,stage)).fetchone()
        if row is not None:
            if row['terminal']:raise ValueError('original pagination already complete')
            ordinal=row['ordinal'];cursor=json.loads(row['cursor']);chain=row['lineage_digest']
            if type(ordinal) is not int or ordinal<1 or cursor is None or self.db.execute('SELECT 1 FROM graph_page_cursor_pins WHERE job=? AND stage=? AND cursor_digest=?',(ident,stage,digest(cursor))).fetchone() is None:raise ValueError('durable original pagination cursor lineage changed')
            return ordinal,cursor,chain,None
        initial_pin=None;initial=spec.get('actualInitialCursorInputPath')
        if initial is not None:
            try:initial_pin=digest(pointer(context,initial))
            except (KeyError,TypeError):pass
        chain=digest({'plan':PIN,'job':ident,'stage':stage,'actualInitialSourceCursorDigest':initial_pin})
        return 0,_MISSING_CURSOR,chain,initial_pin
    def exact_request_parts(self,ident,stage,context):
        template,ordinal=stage_identity(stage);card=STAGES[template].get('cardinality') or {};parent=card.get('actualPerOccurrencePredecessor')
        if ordinal is None:
            if STAGES[template].get('pagination'):
                page,cursor,chain,_=self._page_progress(ident,template,context)
                lineage={'kind':'original-source-pagination','sourceTemplate':template,'sourcePageOrdinal':page,'sourceContinuationDigest':None if cursor is _MISSING_CURSOR else digest(cursor),'priorOrderedGatherDigest':chain}
                return request(stage,context,continuation_cursor=cursor),lineage
            return request(stage,context),None
        source_row=_MISSING_ROW
        index_row=self.db.execute('SELECT index_path FROM graph_occurrence_paths WHERE job=? AND template=? AND ordinal=?',(ident,template,ordinal)).fetchone()
        if index_row is None:raise ValueError('original durable occurrence index path unavailable')
        index_path=json.loads(index_row['index_path'])
        if parent is not None:
            predecessor=self.db.execute('SELECT state FROM graph_stages WHERE job=? AND stage=?',(ident,f'{parent}#{ordinal}')).fetchone()
            if predecessor is None or predecessor['state']!='completed':raise ValueError('original same-ordinal source response not admitted')
            # Before full gather, bind the individually admitted durable
            # predecessor value. After gather it moves to the exact same
            # collection ordinal; this cannot change the approved identity.
            partial=self.db.execute('SELECT value FROM graph_occurrence_results WHERE job=? AND template=? AND ordinal=?',(ident,parent,ordinal)).fetchone()
            if partial is not None:source_row=json.loads(partial['value'])
            elif self._template_states(ident).get(parent)!='completed':raise ValueError('original source occurrence result unavailable')
        if source_row is _MISSING_ROW:
            rows=pointer(context,card['actualSourceListPath'])
            source_row=source_at_index_path(rows,index_path)
        lineage={'sourceTemplate':template,'sourceOrdinal':ordinal,'originalSourceIndexPath':index_path,'originalSourceListPath':card['actualSourceListPath'],'sameOrdinalPredecessorTemplate':parent,'originalSourceRowDigest':digest(source_row)}
        return request(stage,context,source_row),lineage
    def exact_request(self,ident,stage,context):
        return self.exact_request_parts(ident,stage,context)[0]
    def request_still_matches(self,ident,stage,context,packet):
        fresh,lineage=self.exact_request_parts(ident,stage,context)
        actual_lineage=packet.get('sourcePageIdentity') if lineage and lineage.get('kind')=='original-source-pagination' else packet.get('sourceOccurrenceIdentity')
        if actual_lineage!=lineage or packet.get('exactRequest')!=fresh:raise ValueError('exact reviewed source occurrence, page or request changed')
        return fresh
    def expand_ready_groups(self,ident):
        # Caller holds the transaction that admits source responses. Eager
        # layers inherit exact cardinality once their predecessor opens,
        # but each row waits for its own actual predecessor response.
        context=json.loads(self.job(ident)['context'])
        for template,spec in STAGES.items():
            card=spec.get('cardinality')
            if not card:continue
            states=self._template_states(ident)
            if states.get(template)!='pending':continue
            parent=card.get('actualPerOccurrencePredecessor')
            if parent is not None:
                if states.get(parent) not in ('expanded','completed') or not all(states.get(prior)=='completed' for prior in spec['dependencies'] if prior!=parent):continue
                count=self._extent(ident,parent)
                if count is None:raise ValueError('source predecessor cardinality not durably admitted')
                paths=[[n] for n in range(count)]
            else:
                if not self.ready(ident,template):continue
                rows=pointer(context,card['actualSourceListPath']);paths=checked_paths(template,rows);count=len(paths)
            self.db.execute('INSERT INTO graph_occurrence_groups(job,template,extent) VALUES(?,?,?)',(ident,template,count))
            self.db.executemany('INSERT INTO graph_occurrence_paths(job,template,ordinal,index_path) VALUES(?,?,?,?)',((ident,template,n,encoded(path)) for n,path in enumerate(paths)))
            self.db.executemany("INSERT INTO graph_stages(job,stage,state) VALUES(?,?,'pending')",((ident,f'{template}#{ordinal}') for ordinal in range(count)))
            self.db.execute("UPDATE graph_stages SET state='expanded' WHERE job=? AND stage=?",(ident,template));self.event(ident,template,'expanded-occurrences')
            if count==0:
                raw=pointer(context,card['actualSourceListPath']);set_role(context,card['actualTargetGatherPath'],checked_gather(template,raw,[]))
                self.db.execute("UPDATE graph_stages SET state='completed' WHERE job=? AND stage=?",(ident,template));self.event(ident,template,'empty-gather')
                self.db.execute('UPDATE graph_jobs SET context=?,rev=rev+1 WHERE id=?',(encoded(context),ident))
    def complete_occurrence(self,ident,template,ordinal,response,context):
        card=STAGES[template]['cardinality'];count=self._extent(ident,template)
        if count is None or ordinal>=count:raise ValueError('original source occurrence extent changed')
        item=project(pointer(response,card['actualResponseItemPath']),card['actualResponseItemProjection'])
        self.db.execute('INSERT INTO graph_occurrence_results(job,template,ordinal,value) VALUES(?,?,?,?)',(ident,template,ordinal,encoded(item)))
        changed=self.db.execute('UPDATE graph_occurrence_groups SET received=received+1 WHERE job=? AND template=? AND received<extent',(ident,template)).rowcount
        if changed!=1:raise ValueError('original occurrence completion count changed')
        received=self.db.execute('SELECT received FROM graph_occurrence_groups WHERE job=? AND template=?',(ident,template)).fetchone()['received']
        if received==count:
            gathered=self.db.execute('SELECT ordinal,value FROM graph_occurrence_results WHERE job=? AND template=? ORDER BY ordinal',(ident,template)).fetchall()
            if [r['ordinal'] for r in gathered]!=list(range(count)):raise ValueError('source occurrence ordering integrity mismatch')
            raw=pointer(context,card['actualSourceListPath']);results=[json.loads(r['value']) for r in gathered];set_role(context,card['actualTargetGatherPath'],checked_gather(template,raw,results))
            self.db.execute("UPDATE graph_stages SET state='completed' WHERE job=? AND stage=? AND state='expanded'",(ident,template));self.event(ident,template,'ordered-gather')
            self.db.execute('DELETE FROM graph_occurrence_results WHERE job=? AND template=?',(ident,template))
    def prepare(self,ident,stage):
        template,ordinal=stage_identity(stage)
        if STAGES[template].get('cardinality') and ordinal is None:raise ValueError('review each original source occurrence, not the collection group')
        def write():
            j=self.job(ident);row=self.db.execute('SELECT * FROM graph_stages WHERE job=? AND stage=?',(ident,stage)).fetchone()
            if j['state']!='active' or row is None or row['state'] not in ('pending','awaiting-approval') or not self.ready(ident,stage):raise ValueError('source stage not ready for separate review')
            r,lineage=self.exact_request_parts(ident,stage,json.loads(j['context']));packet={'plan':PIN,'job':ident,'stage':stage,'fence':row['fence'],'exactRequest':r}
            if lineage is not None:packet['sourcePageIdentity' if lineage.get('kind')=='original-source-pagination' else 'sourceOccurrenceIdentity']=lineage
            pin=digest(packet)
            self.db.execute("UPDATE graph_stages SET state='awaiting-approval',request=?,approval=? WHERE job=? AND stage=?",(encoded(packet),pin,ident,stage));self.event(ident,stage,'prepared');return {'review':packet,'approvalDigest':pin,'networkExecuted':False}
        return self.tx(write)
    def approve(self,ident,stage,pin):
        def write():
            j=self.job(ident);row=self.db.execute('SELECT * FROM graph_stages WHERE job=? AND stage=?',(ident,stage)).fetchone()
            if j['state']!='active' or row is None or row['state']!='awaiting-approval' or row['approval']!=pin or not self.ready(ident,stage):raise ValueError('exact reviewed request changed')
            packet=json.loads(row['request']);self.request_still_matches(ident,stage,json.loads(j['context']),packet)
            if digest(packet)!=pin:raise ValueError('exact reviewed request no longer matches source input')
            self.db.execute("UPDATE graph_stages SET state='queued' WHERE job=? AND stage=?",(ident,stage));self.event(ident,stage,'approved');return True
        return self.tx(write)
    def claim(self,owner,*,now=None):
        now=time.time() if now is None else now
        def write():
            expired=self.db.execute("SELECT s.* FROM graph_stages s JOIN graph_jobs j ON j.id=s.job WHERE j.plan=? AND j.state='active' AND s.state='running' AND s.lease<=?",(PIN,now)).fetchall()
            for row in expired:
                state='failed' if row['attempts']>=3 else 'pending'
                self.db.execute('UPDATE graph_stages SET state=?,fence=fence+1,request=NULL,approval=NULL,owner=NULL,lease=NULL WHERE job=? AND stage=?',(state,row['job'],row['stage']));self.event(row['job'],row['stage'],'interrupted')
                if state=='failed':self.db.execute("UPDATE graph_jobs SET state='failed' WHERE id=?",(row['job'],));self.clear_intermediate(row['job'])
            row=self.db.execute("SELECT s.* FROM graph_stages s JOIN graph_jobs j ON j.id=s.job WHERE j.plan=? AND j.state='active' AND s.state='queued' ORDER BY j.created,s.stage LIMIT 1",(PIN,)).fetchone()
            if row is None:return None
            j=self.job(row['job']);packet=json.loads(row['request'])
            self.request_still_matches(row['job'],row['stage'],json.loads(j['context']),packet)
            if not self.ready(row['job'],row['stage']) or digest(packet)!=row['approval']:raise ValueError('approved source request changed before execution')
            fence=row['fence']+1;self.db.execute("UPDATE graph_stages SET state='running',fence=?,owner=?,lease=?,attempts=attempts+1 WHERE job=? AND stage=?",(fence,owner,now+90,row['job'],row['stage']));self.event(row['job'],row['stage'],'started');return {'job':row['job'],'stage':row['stage'],'fence':fence,'owner':owner,'request':packet['exactRequest']}
        return self.tx(write)
    def owns(self,token,now):
        j=self.job(token['job']);s=self.db.execute('SELECT * FROM graph_stages WHERE job=? AND stage=?',(token['job'],token['stage'])).fetchone()
        return s if j['state']=='active' and s['state']=='running' and s['fence']==token['fence'] and s['owner']==token['owner'] and s['lease']>now else None
    def authorize_transport(self,token):
        def read():
            row=self.owns(token,time.time())
            if row is None or row['request'] is None or row['approval'] is None:raise ValueError('reviewed source request lease expired or withdrawn')
            packet=json.loads(row['request']);context=json.loads(self.job(token['job'])['context']);fresh=self.request_still_matches(token['job'],token['stage'],context,packet)
            if token['request']!=fresh or digest(packet)!=row['approval']:raise ValueError('approved immutable source request changed')
            return fresh
        return self.tx(read)
    def _admit_page(self,ident,stage,response,context):
        spec=STAGES[stage]['pagination'];ordinal,prior_cursor,chain,initial_pin=self._page_progress(ident,stage,context)
        if native_pagination is None:raise ValueError('original source pagination program missing')
        # Admit one ordered source page as a durable segment. Do not copy,
        # reparse or rewrite the entire accumulated collection at every
        # continuation. Final gathering reopens the exact ordered segments.
        empty={r['targetInputPath']:[] for r in spec['actualOriginalOrderedGatherBindings']}
        actual=native_pagination({'stage':stage,'response':response,'accumulated':empty})
        next_cursor=pointer(response,spec['actualOriginalResponseCursorPointer']);terminal=next_cursor is None
        segment={}
        for binding in spec['actualOriginalOrderedGatherBindings']:
            target=binding['targetInputPath'];page=project(pointer(response,binding['responsePath']),binding['targetProjection'])
            if not isinstance(page,list):raise ValueError('original ordered pagination binding changed')
            segment[target]=page
        expected={'terminal':terminal,'nextCursor':next_cursor,'accumulated':segment}
        if encoded(actual)!=encoded(expected):raise ValueError('native source pagination disagrees with original page relation')
        value_digest=digest(segment);next_pin=None if terminal else digest(next_cursor)
        chain=digest({'prior':chain,'ordinal':ordinal,'pageValueDigest':value_digest,'nextCursorDigest':next_pin})
        self.db.execute('INSERT INTO graph_page_results(job,stage,ordinal,value,value_digest) VALUES(?,?,?,?,?)',(ident,stage,ordinal,encoded(segment),value_digest))
        if initial_pin is not None:self.db.execute('INSERT INTO graph_page_cursor_pins(job,stage,cursor_digest) VALUES(?,?,?)',(ident,stage,initial_pin))
        if terminal:
            gathered={key:[] for key in empty};expected_ordinal=0
            for row in self.db.execute('SELECT ordinal,value,value_digest FROM graph_page_results WHERE job=? AND stage=? ORDER BY ordinal',(ident,stage)):
                value=json.loads(row['value'])
                if row['ordinal']!=expected_ordinal or digest(value)!=row['value_digest'] or set(value)!=set(gathered):raise ValueError('original ordered page segment identity mismatch')
                for key in gathered:
                    if not isinstance(value[key],list):raise ValueError('original ordered page segment changed type')
                    gathered[key].extend(value[key])
                expected_ordinal+=1
            if expected_ordinal!=ordinal+1:raise ValueError('original ordered page segment count changed')
            for binding in spec['actualOriginalOrderedGatherBindings']:
                target=binding['targetInputPath'];value=gathered[target]
                if not matches(binding['targetProjection'],value):raise ValueError('final ordered pagination projection violates original source type')
                set_role(context,target,value)
            self.db.execute('INSERT INTO graph_page_progress(job,stage,ordinal,cursor,lineage_digest,terminal) VALUES(?,?,?,NULL,?,1) ON CONFLICT(job,stage) DO UPDATE SET ordinal=excluded.ordinal,cursor=NULL,lineage_digest=excluded.lineage_digest,terminal=1',(ident,stage,ordinal+1,chain))
            self.db.execute('DELETE FROM graph_page_results WHERE job=? AND stage=?',(ident,stage));self.db.execute('DELETE FROM graph_page_cursor_pins WHERE job=? AND stage=?',(ident,stage))
            self.event(ident,stage,'terminal-page-admitted');return True
        if not matches(spec['actualCursorParameterShape'],next_cursor):raise ValueError('original pagination continuation type mismatch')
        if self.db.execute('SELECT 1 FROM graph_page_cursor_pins WHERE job=? AND stage=? AND cursor_digest=?',(ident,stage,next_pin)).fetchone() is not None:raise ValueError('original pagination cursor repeated without termination')
        self.db.execute('INSERT INTO graph_page_cursor_pins(job,stage,cursor_digest) VALUES(?,?,?)',(ident,stage,next_pin))
        self.db.execute('INSERT INTO graph_page_progress(job,stage,ordinal,cursor,lineage_digest,terminal) VALUES(?,?,?,?,?,0) ON CONFLICT(job,stage) DO UPDATE SET ordinal=excluded.ordinal,cursor=excluded.cursor,lineage_digest=excluded.lineage_digest,terminal=0',(ident,stage,ordinal+1,encoded(next_cursor),chain))
        self.event(ident,stage,'response-next-page');return False
    def receive(self,token,response,*,now=None):
        now=time.time() if now is None else now;template,ordinal=stage_identity(token['stage']);stage=STAGES[template]
        if not matches(stage['network']['responseSchema'],response):raise ValueError('reviewed service response schema mismatch')
        def write():
            if self.owns(token,now) is None:return False
            j=self.job(token['job']);context=json.loads(j['context'])
            if stage.get('pagination'):
                if ordinal is not None:raise ValueError('original page and occurrence composition unavailable')
                if not self._admit_page(token['job'],template,response,context):
                    # No next-page transport approval is inherited. A
                    # durable response advances the cursor, resets the page
                    # retry cohort and fences the just-completed worker.
                    self.db.execute('UPDATE graph_jobs SET rev=rev+1 WHERE id=?',(token['job'],))
                    self.db.execute("UPDATE graph_stages SET state='pending',fence=fence+1,attempts=0,owner=NULL,lease=NULL,request=NULL,approval=NULL,error=NULL WHERE job=? AND stage=?",(token['job'],token['stage']))
                    return True
            elif ordinal is not None:self.complete_occurrence(token['job'],template,ordinal,response,context)
            else:
                for binding in stage['responseBindings']:set_role(context,binding['targetInputPath'],project(pointer(response,binding['responsePath']),binding['targetProjection']))
            self.db.execute('UPDATE graph_jobs SET context=?,rev=rev+1 WHERE id=?',(encoded(context),token['job']));self.db.execute("UPDATE graph_stages SET state='completed',owner=NULL,lease=NULL,request=NULL,approval=NULL WHERE job=? AND stage=?",(token['job'],token['stage']));self.event(token['job'],token['stage'],'response');self.expand_ready_groups(token['job']);return True
        return self.tx(write)
    def fail(self,token,transient=False,*,now=None):
        now=time.time() if now is None else now
        def write():
            row=self.owns(token,now)
            if row is None:return False
            retry=transient and row['attempts']<3;self.db.execute('UPDATE graph_stages SET state=?,request=NULL,approval=NULL,owner=NULL,lease=NULL,error=? WHERE job=? AND stage=?',('pending' if retry else 'failed','temporary read failure' if transient else 'reviewed read failed',token['job'],token['stage']));self.event(token['job'],token['stage'],'transient-error' if retry else 'permanent-error')
            if not retry:self.db.execute("UPDATE graph_jobs SET state='failed' WHERE id=?",(token['job'],));self.clear_intermediate(token['job'])
            return True
        return self.tx(write)
    def finish(self,ident):
        def write():
            j=self.job(ident)
            if j['state']=='completed':return json.loads(j['result'])
            if j['state']!='active' or self.db.execute("SELECT 1 FROM graph_stages WHERE job=? AND state!='completed'",(ident,)).fetchone():raise ValueError('all approved read stages must complete before final source computation')
            if STATE_FIELD is not None:
                row=self.db.execute('SELECT revision FROM graph_state WHERE plan=?',(PIN,)).fetchone()
                if row['revision']!=j['base_state_rev']:self.db.execute("UPDATE graph_jobs SET state='conflict' WHERE id=?",(ident,));self.clear_intermediate(ident);return {'state':'conflict'}
            context=json.loads(j['context'])
            if INTERMEDIATE is not None:context.pop(INTERMEDIATE,None)
            result=run(context)
            if (Path(__file__).parent/'relational-plan.json').exists():
                from relational_store import persist_output
                persist_output(self.db,result,ident)
            if STATE_FIELD is not None:self.db.execute('UPDATE graph_state SET revision=revision+1,value=? WHERE plan=?',(encoded(result[STATE_FIELD]),PIN))
            self.db.execute("UPDATE graph_jobs SET state='completed',result=?,context=? WHERE id=?",(encoded(result),encoded(context),ident));self.event(ident,None,'committed');return result
        return self.tx(write)
    def cancel(self,ident):
        def write():
            self.job(ident);changed=self.db.execute("UPDATE graph_jobs SET state='cancelled' WHERE id=? AND state='active'",(ident,)).rowcount
            if changed:self.event(ident,None,'cancelled');self.clear_intermediate(ident)
            return bool(changed)
        return self.tx(write)
    def status(self,ident):
        j=self.job(ident);stages=[];states=self._states(ident);paths={(r['template'],r['ordinal']):json.loads(r['index_path']) for r in self.db.execute('SELECT template,ordinal,index_path FROM graph_occurrence_paths WHERE job=?',(ident,))}
        for row in self.db.execute('SELECT stage,state,attempts,fence,error FROM graph_stages WHERE job=?',(ident,)):
            item=dict(row);template,ordinal=stage_identity(item['stage']);item['sourceStageTemplate']=template;item['occurrenceOrdinal']=ordinal;item['originalOccurrenceIndexPath']=paths.get((template,ordinal));item['isOccurrenceGroup']=ordinal is None and bool(STAGES[template].get('cardinality'));item['actualReadyForSeparateReview']=j['state']=='active' and not item['isOccurrenceGroup'] and item['state'] in ('pending','awaiting-approval') and self.ready(ident,item['stage'],states)
            if ordinal is None and STAGES[template].get('pagination'):
                page=self.db.execute('SELECT ordinal,terminal FROM graph_page_progress WHERE job=? AND stage=?',(ident,template)).fetchone()
                item['actualSourcePagination']=True;item['actualAdmittedPageCount']=page['ordinal'] if page else 0;item['actualTerminalPageAdmitted']=bool(page and page['terminal']);item['actualNextPageRequiresSeparateReview']=item['actualReadyForSeparateReview']
            stages.append(item)
        stages.sort(key=lambda r:(list(STAGES).index(r['sourceStageTemplate']),-1 if r['occurrenceOrdinal'] is None else r['occurrenceOrdinal']))
        return {'job':ident,'state':j['state'],'stages':stages,'result':json.loads(j['result']) if j['result'] else None}
