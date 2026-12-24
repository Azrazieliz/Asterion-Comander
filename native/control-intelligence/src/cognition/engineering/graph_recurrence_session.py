# Reusable dependency index, incremental evaluation and durable publication.
import hashlib,heapq,json,os,tempfile
from pathlib import Path
from recurrence import combine, CONTRACT_DIGEST
LOCAL=__LOCAL__
DEPS=__DEPS__
RESULT=__RESULT__
def sha(s):return hashlib.sha256(s.encode('utf-8')).hexdigest()
def typed(nodes):
    result={}
    if not isinstance(nodes,list):raise ValueError('original graph needs a list of nodes')
    for r in nodes:
        if not isinstance(r,dict) or not isinstance(r.get('id'),str) or not r['id'] or r['id'] in result:raise ValueError('distinct original node identity required')
        value=r.get(LOCAL);dependencies=r.get(DEPS)
        if isinstance(value,bool) or not isinstance(value,int) or value<-(1<<63) or value>=(1<<63):raise ValueError('original exact signed integer required')
        if not isinstance(dependencies,list) or any(not isinstance(d,str) or not d for d in dependencies) or len(set(dependencies))!=len(dependencies):raise ValueError('distinct dependency identities required')
        result[r['id']]={'id':r['id'],LOCAL:value,DEPS:list(dependencies)}
    return result
def _evaluate(nodes,prior=None):
    records=typed(nodes);reverse={key:[] for key in records};waiting={}
    for key,r in records.items():
        waiting[key]=len(r[DEPS])
        for dep in r[DEPS]:
            if dep not in records:raise ValueError('unknown original dependency '+dep)
            reverse[dep].append(key)
    changed=set(records)
    old_values={}
    if prior is not None:
        old=typed(prior['nodes']);old_values=prior['values'];changed={k for k,r in records.items() if old.get(k)!=r}
        frontier=list(changed)
        while frontier:
            for affected in reverse[frontier.pop()]:
                if affected not in changed:changed.add(affected);frontier.append(affected)
    ready=[key for key,remaining in waiting.items()if remaining==0];heapq.heapify(ready);values={};order=[];recomputed=[]
    while ready:
        key=heapq.heappop(ready);r=records[key];order.append(key)
        if key in changed or key not in old_values:
            value=combine({'local':r[LOCAL],'dependencyValues':[values[d]for d in r[DEPS]]})
            if isinstance(value,bool) or not isinstance(value,int) or value<-(1<<63) or value>=(1<<63):raise ValueError('original signed result overflow')
            values[key]=value;recomputed.append(key)
        else:values[key]=old_values[key]
        for child in reverse[key]:
            waiting[child]-=1
            if waiting[child]==0:heapq.heappush(ready,child)
    if len(values)!=len(records):raise ValueError('cyclic original dependencies')
    return {'nodes':[records[k]for k in sorted(records)],'values':values,'order':order,'recomputed':recomputed,'resultField':RESULT}
def evaluate(nodes):return _evaluate(nodes)
class GraphSession:
    def __init__(self,path):
        self.path=Path(path);self.state=None
        if self.path.exists():
            envelope=json.loads(self.path.read_text(encoding='utf-8'));payload=envelope['payload']
            if envelope['contract']!=CONTRACT_DIGEST or sha(payload)!=envelope['sha256']:raise ValueError('original graph journal identity changed')
            prior=json.loads(payload);recomputed=_evaluate(prior['nodes'])
            if recomputed['values']!=prior['values'] or prior['resultField']!=RESULT:raise ValueError('original persisted recurrence values invalid')
            self.state=prior
    def _commit(self,state):
        self.path.parent.mkdir(parents=True,exist_ok=True);payload=json.dumps(state,ensure_ascii=False,sort_keys=True,separators=(',',':'))
        data=json.dumps({'contract':CONTRACT_DIGEST,'payload':payload,'sha256':sha(payload)},ensure_ascii=False).encode()
        fd,tmp=tempfile.mkstemp(prefix='.graph-',dir=self.path.parent)
        try:
            with os.fdopen(fd,'wb')as out:out.write(data);out.flush();os.fsync(out.fileno())
            os.replace(tmp,self.path)
            if hasattr(os,'O_DIRECTORY'):
                directory=os.open(self.path.parent,os.O_RDONLY|os.O_DIRECTORY)
                try:os.fsync(directory)
                finally:os.close(directory)
        finally:
            if os.path.exists(tmp):os.unlink(tmp)
    def replace(self,nodes):
        candidate=_evaluate(nodes,self.state);self._commit(candidate);self.state=candidate;return self.snapshot()
    def snapshot(self):return json.loads(json.dumps(self.state)) if self.state is not None else None
